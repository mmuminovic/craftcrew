//! The app processes CraftCrew started itself (`started_apps`), so it can quit just those
//! (`apps.stop_started`) and leave alone what the user opened. A row holds only while its pid
//! still runs the app's executable: pids are reused, so a row whose pid is gone or now runs
//! something else is dropped when read.

use std::sync::PoisonError;
use std::time::{Duration, Instant};

use craftcrew_core::db::now_ms;
use craftcrew_core::repo::{StartedApp, TaskFilter, delete_started_app, insert_audit, list_started_apps, list_tasks, put_started_app};
use craftcrew_craft::manage::{self, ManageError};
use craftcrew_proto::ipc::{AppStatus, StartedStopped, StopOutcome};
use craftcrew_proto::{CraftApp, TaskState};
use serde_json::json;

use crate::Daemon;

/// Overrides `apps_lifecycle.idle_quit_minutes` in milliseconds (tests).
pub const IDLE_QUIT_MS_ENV: &str = "CRAFTCREW_IDLE_QUIT_MS";

/// CraftCrew just started `status.app` (its pid is in `status`).
pub(crate) fn remember(d: &Daemon, status: &AppStatus) {
    d.runner.touch();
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

/// `apps.stop_started`: quit every app CraftCrew started that still runs, the regular way
/// (`force`: SIGTERM). They are asked at the same time, so it takes at most `STOP_TIMEOUT` however
/// many there are; one still asking about unsaved changes after that stays open and is reported,
/// never killed.
pub(crate) fn stop_started(d: &Daemon, force: bool) -> Result<Vec<StartedStopped>, String> {
    let _busy = d.apps_lock.lock().unwrap_or_else(PoisonError::into_inner);
    let cfg = crate::methods::manage_config(d)?;
    let rows = d.db.with(list_started_apps).map_err(|e| e.to_string())?;
    let ours: Vec<StartedApp> = rows
        .into_iter()
        .filter(|row| {
            let mut status = [craftcrew_craft::status_of(&cfg.scan, row.app)];
            mark(d, &mut status);
            status[0].started_by_craftcrew
        })
        .collect();
    let results: Vec<StartedStopped> = std::thread::scope(|scope| {
        let quitting: Vec<_> = ours.iter().map(|row| (row, scope.spawn(|| manage::stop(&cfg, row.app, force)))).collect();
        quitting
            .into_iter()
            .map(|(row, quit)| {
                let (outcome, message) = match quit.join() {
                    Ok(Ok(_)) => {
                        forget(d, row.app);
                        (StopOutcome::Stopped, None)
                    }
                    Ok(Err(e @ ManageError::StillRunning { .. })) => (StopOutcome::StillRunning, Some(e.to_string())),
                    Ok(Err(e)) => (StopOutcome::Failed, Some(e.to_string())),
                    Err(_) => (StopOutcome::Failed, Some("the quit request crashed".to_owned())),
                };
                match outcome {
                    StopOutcome::Stopped => log::info!("{}: quit as started by CraftCrew (pid {})", row.app, row.pid),
                    _ => log::warn!("{}: started by CraftCrew (pid {}), still open: {}", row.app, row.pid, message.as_deref().unwrap_or("")),
                }
                let details =
                    json!({"app": row.app, "pid": row.pid, "reason": "started_by_craftcrew", "force": force, "outcome": outcome, "message": message});
                if let Err(e) = d.db.with(|c| insert_audit(c, "app_stop", None, &details)) {
                    log::warn!("audit: {e}");
                }
                crate::methods::push_app(d, row.app);
                StartedStopped { app: row.app, pid: row.pid, outcome, message }
            })
            .collect()
    });
    Ok(results)
}

/// The daemon stops: quit the apps CraftCrew started, unless `apps_lifecycle.quit_on_daemon_stop`
/// is off.
pub(crate) fn quit_on_daemon_stop(d: &Daemon) {
    let config = match craftcrew_core::config::load_config(&d.paths) {
        Ok(c) => c,
        Err(e) => return log::warn!("apps started by CraftCrew are left open: {e}"),
    };
    if !config.apps_lifecycle.quit_on_daemon_stop {
        return;
    }
    if d.db.with(list_started_apps).is_ok_and(|rows| rows.is_empty()) {
        return;
    }
    log::info!("the daemon stops: quitting the apps CraftCrew started");
    if let Err(e) = stop_started(d, false) {
        log::warn!("apps started by CraftCrew: {e}");
    }
}

/// How long nothing may run before the apps CraftCrew started are quit; `None`: never.
fn idle_limit(d: &Daemon) -> Option<Duration> {
    if let Some(ms) = std::env::var(IDLE_QUIT_MS_ENV).ok().and_then(|v| v.trim().parse::<u64>().ok()) {
        return (ms > 0).then(|| Duration::from_millis(ms));
    }
    let minutes = craftcrew_core::config::load_config(&d.paths).ok()?.apps_lifecycle.idle_quit_minutes;
    (minutes > 0).then(|| Duration::from_secs(u64::from(minutes) * 60))
}

/// From the scheduler, every tick: when nothing has run for `idle_quit_minutes` (no task queued,
/// running or waiting for an approval, no job), quit the apps CraftCrew started. The next task
/// starts them again through the hub.
pub(crate) fn quit_when_idle(d: &Daemon, since: Instant) {
    if d.runner.busy() {
        d.runner.touch();
        return;
    }
    if d.db.with(list_started_apps).map_or(true, |rows| rows.is_empty()) {
        return;
    }
    let Some(limit) = idle_limit(d) else { return };
    if d.runner.idle_for(since) < limit {
        return;
    }
    let active = [TaskState::Queued, TaskState::Running, TaskState::WaitingApproval]
        .iter()
        .any(|state| d.db.with(|c| list_tasks(c, &TaskFilter { state: Some(*state), ..TaskFilter::default() })).is_ok_and(|tasks| !tasks.is_empty()));
    d.runner.touch();
    if active {
        return;
    }
    log::info!("nothing ran for {} s: quitting the apps CraftCrew started", limit.as_secs());
    if let Err(e) = stop_started(d, false) {
        log::warn!("apps started by CraftCrew: {e}");
    }
}
