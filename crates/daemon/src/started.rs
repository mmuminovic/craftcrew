//! The app processes CraftCrew started itself (`started_apps`), so it can quit just those
//! (`apps.stop_started`) and leave alone what the user opened. A row holds only while its pid
//! still runs the app's executable: pids are reused, so a row whose pid is gone or now runs
//! something else is dropped when read.

use std::sync::PoisonError;

use craftcrew_core::db::now_ms;
use craftcrew_core::repo::{StartedApp, delete_started_app, insert_audit, list_started_apps, put_started_app};
use craftcrew_craft::manage::{self, ManageError};
use craftcrew_proto::CraftApp;
use craftcrew_proto::ipc::{AppStatus, StartedStopped, StopOutcome};
use serde_json::json;

use crate::Daemon;

/// CraftCrew just started `status.app` (its pid is in `status`).
pub(crate) fn remember(d: &Daemon, status: &AppStatus) {
    let Some(pid) = status.pid else {
        log::warn!("{}: started, but no pid to remember", status.app);
        return;
    };
    let row = StartedApp { app: status.app, pid, port: status.control_port, started_at: now_ms() };
    if let Err(e) = d.db.with(|c| put_started_app(c, &row)) {
        log::warn!("{}: not remembered as started by CraftCrew: {e}", status.app);
    }
}

/// Whether a row says CraftCrew started `app` (not checked against the processes).
pub(crate) fn recorded(d: &Daemon, app: CraftApp) -> bool {
    d.db.with(list_started_apps).is_ok_and(|rows| rows.iter().any(|r| r.app == app))
}

/// Forget `app` (it was quit).
pub(crate) fn forget(d: &Daemon, app: CraftApp) {
    if let Err(e) = d.db.with(|c| delete_started_app(c, app)) {
        log::warn!("{app}: {e}");
    }
}

/// Set `started_by_craftcrew` on `statuses` from the rows, and drop the rows of these apps whose
/// pid no longer runs the app (`status.pid` is the process running its executable).
pub(crate) fn mark(d: &Daemon, statuses: &mut [AppStatus]) {
    let rows = match d.db.with(list_started_apps) {
        Ok(rows) => rows,
        Err(e) => return log::warn!("started apps: {e}"),
    };
    for row in rows {
        let Some(status) = statuses.iter_mut().find(|s| s.app == row.app) else { continue };
        if status.running && status.pid == Some(row.pid) {
            status.started_by_craftcrew = true;
        } else {
            log::info!("{}: pid {} is no longer the app CraftCrew started; forgotten", row.app, row.pid);
            forget(d, row.app);
        }
    }
}

/// `apps.stop_started`: quit, one by one and the regular way (`force`: SIGTERM), every app
/// CraftCrew started that still runs.
pub(crate) fn stop_started(d: &Daemon, force: bool) -> Result<Vec<StartedStopped>, String> {
    let _busy = d.apps_lock.lock().unwrap_or_else(PoisonError::into_inner);
    let cfg = crate::methods::manage_config(d)?;
    let rows = d.db.with(list_started_apps).map_err(|e| e.to_string())?;
    let mut results = Vec::new();
    for row in rows {
        let mut status = [craftcrew_craft::status_of(&cfg.scan, row.app)];
        mark(d, &mut status);
        let [status] = status;
        if !status.started_by_craftcrew {
            continue;
        }
        let (outcome, message) = match manage::stop(&cfg, row.app, force) {
            Ok(_) => {
                forget(d, row.app);
                (StopOutcome::Stopped, None)
            }
            Err(e @ ManageError::StillRunning { .. }) => (StopOutcome::StillRunning, Some(e.to_string())),
            Err(e) => (StopOutcome::Failed, Some(e.to_string())),
        };
        log::info!("{}: quit as started by CraftCrew (pid {}): {outcome:?}", row.app, row.pid);
        let details =
            json!({"app": row.app, "pid": row.pid, "reason": "started_by_craftcrew", "force": force, "outcome": outcome, "message": message});
        if let Err(e) = d.db.with(|c| insert_audit(c, "app_stop", None, &details)) {
            log::warn!("audit: {e}");
        }
        crate::methods::push_app(d, row.app);
        results.push(StartedStopped { app: row.app, pid: row.pid, outcome, message });
    }
    Ok(results)
}
