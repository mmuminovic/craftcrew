//! `app.call`, `app.inspect`, `app.screenshot`: requests to a running app through its
//! control channel. Each call is recorded as events of a task (an `app_command` task of its own
//! unless the caller names one) and pushed to subscribers.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use orkestar_core::paths::Dir;
use orkestar_core::repo::{NewTask, TaskOutcome, finish_task, get_task, insert_event, insert_task, set_task_state};
use orkestar_craft::catalog::entry;
use orkestar_craft::control::{ControlClient, ControlError, base64_decode, png_size};
use orkestar_proto::ipc::{AppState, ChannelState, Push};
use orkestar_proto::{AgentEvent, CraftApp, PermissionMode, TaskKind, TaskState};
use serde_json::{Value, json};

use crate::Daemon;

/// The client for `app`, made from its current status when there is none (or `fresh`). The
/// status is read without holding the map, so calls to other apps never wait for the probe.
fn client(d: &Daemon, app: CraftApp, fresh: bool) -> Result<Arc<Mutex<ControlClient>>, String> {
    {
        let mut clients = d.clients.lock().unwrap_or_else(PoisonError::into_inner);
        if fresh {
            clients.remove(&app);
        } else if let Some(c) = clients.get(&app) {
            return Ok(Arc::clone(c));
        }
    }
    let cfg = crate::methods::manage_config(d)?;
    let status = orkestar_craft::status_of(&cfg.scan, app);
    let name = app.display_name();
    match status.state {
        AppState::NotInstalled => return Err(format!("{name} nije instaliran")),
        AppState::NotRunning => return Err(format!("{name} ne radi; pokreni ga sa `ork apps start {app}`")),
        AppState::RunningWithoutChannel => {
            return Err(format!("{name} radi bez kontrolnog kanala; `ork apps restart {app}` ga pokreće sa kanalom"));
        }
        AppState::RunningWithChannel => {}
    }
    match status.channel {
        ChannelState::TokenMissing => return Err(format!("{name} traži token, a Orkestar ga nema ({:?})", cfg.scan.token_file(app))),
        ChannelState::TokenRejected => return Err(format!("{name} odbija Orkestrov token")),
        ChannelState::Responds | ChannelState::NoAnswer => {}
    }
    let port = status.control_port.unwrap_or_else(|| cfg.scan.port(app));
    let client = Arc::new(Mutex::new(ControlClient::new(app, port, cfg.scan.token(app).flatten())));
    let mut clients = d.clients.lock().unwrap_or_else(PoisonError::into_inner);
    // Another call may have made one meanwhile: one connection per app.
    Ok(Arc::clone(clients.entry(app).or_insert(client)))
}

/// Run `f` on `app`'s client. A request that was not sent (the app was restarted, maybe on
/// another port) is tried once more with a client made from the app's current status: nothing
/// reached the app, so that is safe even for edits. The outer error: the app has no channel.
fn with_client(
    d: &Daemon,
    app: CraftApp,
    f: impl Fn(&mut ControlClient) -> Result<Value, ControlError>,
) -> Result<Result<Value, ControlError>, String> {
    let c = client(d, app, false)?;
    let first = f(&mut c.lock().unwrap_or_else(PoisonError::into_inner));
    if !matches!(first, Err(ControlError::NotSent { .. })) {
        return Ok(first);
    }
    let c = client(d, app, true)?;
    let second = f(&mut c.lock().unwrap_or_else(PoisonError::into_inner));
    Ok(second)
}

fn text(result: Result<Value, ControlError>) -> Result<Value, String> {
    result.map_err(|e| e.to_string())
}

/// The task the call is recorded under: `task_id`, or a new `app_command` task.
struct Recorded {
    task_id: String,
    own: bool,
    name: String,
}

fn begin(d: &Daemon, app: CraftApp, method: &str, params: &Value, task_id: Option<String>) -> Result<Recorded, String> {
    let name = format!("{app}:{method}");
    let (task_id, own) = match task_id {
        Some(id) => {
            d.db.with(|c| get_task(c, &id)).map_err(|e| e.to_string())?.ok_or_else(|| format!("nema zadatka „{id}“"))?;
            (id, false)
        }
        None => {
            let prompt: String = format!("{name} {params}").chars().take(500).collect();
            let task = NewTask {
                batch_id: None,
                kind: TaskKind::AppCommand,
                mode: None,
                apps: vec![app],
                agent: None,
                permission: PermissionMode::Standard,
                permission_source: Some("ork app".into()),
                prompt,
                workdir: None,
                parent_task_id: None,
            };
            let task =
                d.db.transaction(|tx| {
                    let t = insert_task(tx, &task)?;
                    set_task_state(tx, &t.id, TaskState::Running)?;
                    Ok(t)
                })
                .map_err(|e| e.to_string())?;
            (task.id, true)
        }
    };
    let recorded = Recorded { task_id, own, name };
    event(d, &recorded, AgentEvent::ToolCall { name: recorded.name.clone(), input: params.clone() });
    Ok(recorded)
}

/// Store an event and push it to subscribers; a failure to record never fails the call.
fn event(d: &Daemon, rec: &Recorded, event: AgentEvent) {
    let kind = serde_json::to_value(&event).ok().and_then(|v| v.get("type").and_then(Value::as_str).map(str::to_owned)).unwrap_or_default();
    if let Err(e) = d.db.with(|c| insert_event(c, &rec.task_id, &kind, &event)) {
        log::warn!("događaj za zadatak {}: {e}", rec.task_id);
    }
    d.server.push(&Push::Event { task_id: rec.task_id.clone(), event });
}

fn end(d: &Daemon, rec: &Recorded, outcome: &Result<Value, String>) {
    let summary = match outcome {
        Ok(v) => short(&v.to_string()),
        Err(e) => e.clone(),
    };
    event(d, rec, AgentEvent::ToolResult { name: Some(rec.name.clone()), ok: outcome.is_ok(), summary: summary.clone() });
    if rec.own {
        let done = TaskOutcome {
            state: if outcome.is_ok() { TaskState::Done } else { TaskState::Failed },
            final_text: outcome.is_ok().then(|| summary.clone()),
            error: outcome.as_ref().err().cloned(),
            usage: None,
        };
        if let Err(e) = d.db.with(|c| finish_task(c, &rec.task_id, &done)) {
            log::warn!("zadatak {}: {e}", rec.task_id);
        }
    }
}

fn short(text: &str) -> String {
    const MAX: usize = 300;
    if text.chars().count() <= MAX { text.to_owned() } else { format!("{}…", text.chars().take(MAX).collect::<String>()) }
}

/// Record, run, record. An app without a channel is refused first, unrecorded: nothing was
/// asked of it.
fn recorded(
    d: &Daemon,
    app: CraftApp,
    method: &str,
    params: &Value,
    task_id: Option<String>,
    run: impl FnOnce() -> Result<Value, String>,
) -> Result<Value, String> {
    client(d, app, false)?;
    let rec = begin(d, app, method, params, task_id)?;
    let outcome = run();
    end(d, &rec, &outcome);
    if let (Ok(v), "ui.screenshot") = (&outcome, method)
        && let Some(path) = v.get("path").and_then(Value::as_str)
    {
        event(d, &rec, AgentEvent::Screenshot { app, path: path.to_owned() });
    }
    outcome
}

/// `app.call`: any method; `read` allows one automatic retry (only for methods that read).
pub fn call(d: &Daemon, app: CraftApp, method: &str, params: Value, read: bool, task_id: Option<String>) -> Result<Value, String> {
    recorded(d, app, method, &params, task_id, || {
        text(with_client(d, app, |c| if read { c.call_read(method, params.clone()) } else { c.call(method, params.clone()) })?)
    })
}

/// `app.inspect`: `ui.inspect`.
pub fn inspect(d: &Daemon, app: CraftApp, task_id: Option<String>) -> Result<Value, String> {
    recorded(d, app, "ui.inspect", &json!({}), task_id, || text(with_client(d, app, |c| c.call_read("ui.inspect", json!({})))?))
}

/// `app.screenshot`: a PNG of the app's window in `~/Orkestar/snimci/<app>-<time>.png`, or at
/// `out`. The app writes into `~/Orkestar` (inside its write root); a file for `out` is moved
/// there afterwards. If the app refuses the path (another write root in the config), the PNG is
/// asked for as base64 instead.
///
/// The window is not raised unless `focus`: a covered or minimized window then gives no
/// picture, but the user's work in front is never interrupted.
pub fn screenshot(d: &Daemon, app: CraftApp, out: Option<PathBuf>, focus: bool, task_id: Option<String>) -> Result<Value, String> {
    let dir = d.paths.ensure(Dir::Screenshots).map_err(|e| e.to_string())?;
    let target = reserve(&dir, &format!("{app}-{}", utc_stamp()))?;
    let with_focus = |mut params: Value| {
        if entry(app).screenshot_focus {
            params["focus"] = Value::Bool(focus);
        }
        params
    };
    let params = with_focus(json!({"path": target}));
    let shot = recorded(d, app, "ui.screenshot", &params, task_id, || {
        if focus && !entry(app).screenshot_focus {
            // Apps whose screenshot has no `focus` raise the window with `ui.focus`; a failure
            // shows up in the screenshot that follows.
            let _ = with_client(d, app, |c| c.call_read("ui.focus", json!({})));
        }
        let reply = match with_client(d, app, |c| c.call_read("ui.screenshot", params.clone()))? {
            Ok(r) => r,
            // No frame (covered or minimized window, locked screen) fails without a path too.
            Err(refused @ ControlError::AppError { .. }) if !refused.to_string().contains("frame") => {
                // VectorCraft sends the PNG back only with `data: true`.
                let without_path = with_focus(json!({"data": true}));
                with_client(d, app, |c| c.call_read("ui.screenshot", without_path.clone()))?.map_err(|_| refused.to_string())?
            }
            Err(e) => return Err(e.to_string()),
        };
        // Still the empty reservation: the app answered with the PNG itself.
        if std::fs::metadata(&target).map_or(true, |m| m.len() == 0) {
            let data = ["base64", "pngBase64", "dataBase64"].iter().find_map(|k| reply.get(*k).and_then(Value::as_str));
            let bytes = data.and_then(base64_decode).ok_or_else(|| format!("{} nije napravio snimak: {reply}", app.display_name()))?;
            std::fs::write(&target, bytes).map_err(|e| format!("{}: {e}", target.display()))?;
        }
        let png = std::fs::read(&target).map_err(|e| format!("{}: {e}", target.display()))?;
        let (width, height) = png_size(&png).ok_or_else(|| format!("{} nije PNG", target.display()))?;
        let path = match out {
            Some(out) => {
                move_file(&target, &out)?;
                out
            }
            None => target.clone(),
        };
        Ok(json!({"path": path, "width": width, "height": height, "bytes": png.len()}))
    });
    if shot.is_err() {
        let _ = std::fs::remove_file(&target);
    }
    shot
}

fn move_file(from: &Path, to: &Path) -> Result<(), String> {
    if std::fs::rename(from, to).is_ok() {
        return Ok(());
    }
    std::fs::copy(from, to).map_err(|e| format!("{}: {e}", to.display()))?;
    let _ = std::fs::remove_file(from);
    Ok(())
}

/// A new, empty `<dir>/<stem>.png`, or `<stem>-2.png`, … if taken. Created rather than just
/// named, so two screenshots in the same second never get the same file.
fn reserve(dir: &Path, stem: &str) -> Result<PathBuf, String> {
    for n in 1..1000 {
        let path = if n == 1 { dir.join(format!("{stem}.png")) } else { dir.join(format!("{stem}-{n}.png")) };
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(_) => return Ok(path),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(format!("{}: {e}", path.display())),
        }
    }
    Err(format!("{}: nema slobodnog imena za snimak {stem}", dir.display()))
}

/// `YYYYMMDD-HHMMSS` in UTC.
fn utc_stamp() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let (days, rem) = (secs / 86_400, secs % 86_400);
    let (y, m, d) = civil_from_days(days as i64);
    format!("{y:04}{m:02}{d:02}-{:02}{:02}{:02}", rem / 3600, rem % 3600 / 60, rem % 60)
}

/// Days since 1970-01-01 to (year, month, day) in the proleptic Gregorian calendar
/// (H. Hinnant's `civil_from_days`).
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i64::from(month <= 2), month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(20_373), (2025, 10, 12));
        assert_eq!(civil_from_days(11_016), (2000, 2, 29));
        assert_eq!(civil_from_days(-1), (1969, 12, 31));
        let stamp = utc_stamp();
        assert_eq!(stamp.len(), 15);
        assert_eq!(stamp.as_bytes()[8], b'-');
    }

    #[test]
    fn reserved_names() {
        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(reserve(tmp.path(), "a").unwrap(), tmp.path().join("a.png"));
        assert_eq!(reserve(tmp.path(), "a").unwrap(), tmp.path().join("a-2.png"));
        std::fs::write(tmp.path().join("a-3.png"), "x").unwrap();
        assert_eq!(reserve(tmp.path(), "a").unwrap(), tmp.path().join("a-4.png"));
        assert!(reserve(&tmp.path().join("nema"), "a").is_err());
    }
}
