//! `app.call`, `app.inspect`, `app.screenshot`: requests to a running app through its
//! control channel. Each call is recorded as events of a task (an `app_command` task of its own
//! unless the caller names one) and pushed to subscribers.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use craftcrew_core::db::now_ms;
use craftcrew_core::paths::Dir;
use craftcrew_core::repo::{NewTask, TaskOutcome, finish_task, get_task, insert_event, insert_task, set_task_state};
use craftcrew_core::time::utc_stamp;
use craftcrew_craft::catalog::{entry, follow};
use craftcrew_craft::control::{ControlClient, ControlError, JobProgress, base64_decode, png_size};
use craftcrew_proto::ipc::{AppState, AppStatus, ChannelState, Push};
use craftcrew_proto::{AgentEvent, CraftApp, PermissionMode, TaskKind, TaskState};
use serde_json::{Value, json};

use crate::Daemon;

/// How long an app's status is good for. Reading it costs a process list (`ps`), the app's
/// `Info.plist`, a connection with `ui.inspect` on the app's UI thread and a look at who listens
/// on the port; one hub call asked for it up to four times.
const STATUS_FRESH: Duration = Duration::from_millis(1500);

/// `app`'s status, read now or within the last [`STATUS_FRESH`]. What CraftCrew does to an app
/// itself (start, stop, restart, install) and a request that did not reach it drop the kept
/// status ([`forget_status`]), so only an app the user quit by hand can look alive for that long,
/// and the request to it then says so.
pub(crate) fn status(d: &Daemon, app: CraftApp) -> Result<AppStatus, String> {
    let kept = d.statuses.lock().unwrap_or_else(PoisonError::into_inner).get(&app).filter(|(at, _)| at.elapsed() < STATUS_FRESH).cloned();
    if let Some((_, status)) = kept {
        return Ok(status);
    }
    let cfg = crate::methods::manage_config(d)?;
    let status = craftcrew_craft::status_of(&cfg.scan, app);
    d.statuses.lock().unwrap_or_else(PoisonError::into_inner).insert(app, (std::time::Instant::now(), status.clone()));
    Ok(status)
}

/// Drop the kept status of `app` (`None`: of every app): it changed, or may have.
pub(crate) fn forget_status(d: &Daemon, app: Option<CraftApp>) {
    let mut statuses = d.statuses.lock().unwrap_or_else(PoisonError::into_inner);
    match app {
        Some(app) => drop(statuses.remove(&app)),
        None => statuses.clear(),
    }
}

/// The client for `app`, made from its current status when there is none (or `fresh`). The
/// status is read without holding the map, so calls to other apps never wait for the probe.
fn client(d: &Daemon, app: CraftApp, fresh: bool) -> Result<Arc<Mutex<ControlClient>>, String> {
    {
        let mut clients = d.clients.lock().unwrap_or_else(PoisonError::into_inner);
        if fresh {
            clients.remove(&app);
            forget_status(d, Some(app));
        } else if let Some(c) = clients.get(&app) {
            return Ok(Arc::clone(c));
        }
    }
    let client = Arc::new(Mutex::new(new_client(d, app)?));
    let mut clients = d.clients.lock().unwrap_or_else(PoisonError::into_inner);
    // Another call may have made one meanwhile: one connection per app.
    Ok(Arc::clone(clients.entry(app).or_insert(client)))
}

/// A client for `app` as its current status says it is reached (not connected yet).
fn new_client(d: &Daemon, app: CraftApp) -> Result<ControlClient, String> {
    let cfg = crate::methods::manage_config(d)?;
    let status = status(d, app)?;
    let name = app.display_name();
    match status.state {
        AppState::NotInstalled => return Err(format!("{name} is not installed")),
        AppState::NotRunning => return Err(format!("{name} is not running; start it with `craftcrew apps start {app}`")),
        AppState::RunningWithoutChannel => {
            return Err(format!("{name} is running without the control channel; `craftcrew apps restart {app}` starts it with the channel"));
        }
        AppState::RunningWithChannel => {}
    }
    match status.channel {
        ChannelState::TokenMissing => {
            return Err(format!("{name} requires a token, and CraftCrew does not have it ({:?})", cfg.scan.token_file(app)));
        }
        ChannelState::TokenRejected => return Err(format!("{name} rejects CraftCrew's token")),
        ChannelState::Responds | ChannelState::NoAnswer => {}
    }
    let port = status.control_port.unwrap_or_else(|| cfg.scan.port(app));
    Ok(ControlClient::new(app, port, cfg.scan.token(app).flatten()))
}

/// Run `f` on a connection of its own to `app`, with `limit` as the time a job is followed.
/// Long work is followed there, so the app's shared client stays free meanwhile: another task's
/// calls, the commands that ask about the job or cancel it, a screenshot. As in [`with_client`],
/// a request that was not sent is tried once more from the app's current status.
fn apart<T>(
    d: &Daemon,
    app: CraftApp,
    limit: Duration,
    f: impl Fn(&mut ControlClient) -> Result<T, ControlError>,
) -> Result<Result<T, ControlError>, String> {
    let once = || -> Result<Result<T, ControlError>, String> {
        let mut client = new_client(d, app)?;
        client.set_job_timeout(limit);
        Ok(f(&mut client))
    };
    let first = once()?;
    if !matches!(first, Err(ControlError::NotSent { .. })) {
        return Ok(first);
    }
    once()
}

/// How long a long job of `app` is followed (`[hub] job_minutes`).
fn job_limit(d: &Daemon) -> Duration {
    craftcrew_core::config::load_config(&d.paths).map(|c| c.hub.job_limit()).unwrap_or(craftcrew_craft::control::LONG_JOB_TIMEOUT)
}

/// One look at a job that still runs, told to its task as a progress event. `false` (stop
/// following) once the task was cancelled or has ended: nobody waits for the answer any more.
fn progress(d: &Daemon, task_id: &str, p: &JobProgress) -> bool {
    let done = p.percent();
    record_event(d, task_id, AgentEvent::Progress { text: p.text(), done, total: done.map(|_| 100) });
    let ended = d.db.with(|c| get_task(c, task_id)).ok().flatten().is_some_and(|t| t.state.is_terminal());
    !ended && !crate::runner::cancelled(d, task_id)
}

/// A request on `app`'s channel for the task `task_id`, not recorded (the caller records it).
/// Long work is followed to its end ([`ControlClient::call_following`]) and reported to the task
/// as progress events; a long command of the video and audio apps on a connection of its own.
pub(crate) fn task_call(d: &Daemon, task_id: &str, app: CraftApp, method: &str, params: Value, read: bool) -> Result<Value, String> {
    if read {
        return channel_call(d, app, method, params, true);
    }
    let on = |p: &JobProgress| progress(d, task_id, p);
    let command = if method == "engine.execute" { params.get("command").and_then(Value::as_str) } else { None };
    if command.is_some_and(|c| follow(app, c).is_some()) {
        return text(apart(d, app, job_limit(d), |c| c.call_following(method, params.clone(), &on))?);
    }
    text(with_client(d, app, |c| c.call_following(method, params.clone(), &on))?)
}

/// Follow work that already runs in `app` for the task `task_id` (`app_wait`): its job `job`,
/// its render queue, and the file `path`, for `limit` at most (`None`: as long as a job is
/// followed). Only reads.
pub(crate) fn task_wait(
    d: &Daemon,
    task_id: &str,
    app: CraftApp,
    job: Option<&Value>,
    path: Option<&Path>,
    limit: Option<Duration>,
) -> Result<Value, String> {
    let on = |p: &JobProgress| progress(d, task_id, p);
    let limit = limit.unwrap_or_else(|| job_limit(d)).min(job_limit(d));
    text(apart(d, app, limit, |c| c.wait(job, path, limit, &on))?)
}

/// [`task_wait`] for a file alone, where the app has no channel to ask (it works headless).
pub(crate) fn file_wait(d: &Daemon, task_id: &str, app: CraftApp, path: &Path, limit: Option<Duration>) -> Result<Value, String> {
    let on = |p: &JobProgress| progress(d, task_id, p);
    let limit = limit.unwrap_or_else(|| job_limit(d)).min(job_limit(d));
    // Nothing is sent: a file is only looked at.
    text(ControlClient::new(app, 0, None).wait(None, Some(path), limit, &on))
}

/// Run `f` on `app`'s client. A request that was not sent (the app was restarted, maybe on
/// another port) is tried once more with a client made from the app's current status: nothing
/// reached the app, so that is safe even for edits. The outer error: the app has no channel.
///
/// When the call connected anew, the app's commands are read if its version has none stored
/// (`commands::on_connect`): that is how an update is noticed.
fn with_client<T>(d: &Daemon, app: CraftApp, f: impl Fn(&mut ControlClient) -> Result<T, ControlError>) -> Result<Result<T, ControlError>, String> {
    run(d, app, true, f)
}

/// [`with_client`] without reading the commands on a new connection: for reading them.
pub fn with_client_quietly<T>(
    d: &Daemon,
    app: CraftApp,
    f: impl Fn(&mut ControlClient) -> Result<T, ControlError>,
) -> Result<Result<T, ControlError>, String> {
    run(d, app, false, f)
}

fn run<T>(
    d: &Daemon,
    app: CraftApp,
    remember: bool,
    f: impl Fn(&mut ControlClient) -> Result<T, ControlError>,
) -> Result<Result<T, ControlError>, String> {
    let once = |c: Arc<Mutex<ControlClient>>| {
        let mut client = c.lock().unwrap_or_else(PoisonError::into_inner);
        let before = client.connections();
        let result = f(&mut client);
        if remember && client.connections() != before {
            crate::commands::on_connect(d, app, &mut client);
        }
        result
    };
    let first = once(client(d, app, false)?);
    // The app is not where its status said: the next look is a new one.
    if first.as_ref().is_err_and(ControlError::is_transport) {
        forget_status(d, Some(app));
    }
    if !matches!(first, Err(ControlError::NotSent { .. })) {
        return Ok(first);
    }
    Ok(once(client(d, app, true)?))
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
            d.db.with(|c| get_task(c, &id)).map_err(|e| e.to_string())?.ok_or_else(|| format!("no task \"{id}\""))?;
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
                permission_source: Some("craftcrew app".into()),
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
    record_event(d, &rec.task_id, event);
}

/// Store an event of `task_id` and push it to subscribers (a failure is only logged). It is a
/// sign of life of the task's run (`crate::watch`): one that was marked as stalled is not any
/// more, and its session is told.
pub(crate) fn record_event(d: &Daemon, task_id: &str, event: AgentEvent) {
    let woke = d.runner.sign(task_id, &event);
    store_event(d, task_id, event);
    if woke {
        log::info!("task {task_id}: a sign of life again, no longer marked as stalled");
        crate::runner::push_task(d, task_id);
    }
}

/// [`record_event`] for what CraftCrew says about the task itself: it is no sign of life.
pub(crate) fn store_event(d: &Daemon, task_id: &str, event: AgentEvent) {
    let kind = serde_json::to_value(&event).ok().and_then(|v| v.get("type").and_then(Value::as_str).map(str::to_owned)).unwrap_or_default();
    if let Err(e) = d.db.with(|c| insert_event(c, task_id, &kind, &event)) {
        log::warn!("event for task {task_id}: {e}");
    }
    d.server.push(&Push::Event { task_id: task_id.to_owned(), event });
}

/// A request on `app`'s channel, not recorded (the caller records it).
pub(crate) fn channel_call(d: &Daemon, app: CraftApp, method: &str, params: Value, read: bool) -> Result<Value, String> {
    text(with_client(d, app, |c| if read { c.call_read(method, params.clone()) } else { c.call(method, params.clone()) })?)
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
            log::warn!("task {}: {e}", rec.task_id);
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
    run: impl FnOnce(&str) -> Result<Value, String>,
) -> Result<Value, String> {
    client(d, app, false)?;
    let rec = begin(d, app, method, params, task_id)?;
    let outcome = run(&rec.task_id);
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
    recorded(d, app, method, &params, task_id, |task| task_call(d, task, app, method, params.clone(), read))
}

/// `app.inspect`: `ui.inspect`.
pub fn inspect(d: &Daemon, app: CraftApp, task_id: Option<String>) -> Result<Value, String> {
    recorded(d, app, "ui.inspect", &json!({}), task_id, |_| text(with_client(d, app, |c| c.call_read("ui.inspect", json!({})))?))
}

/// `app.screenshot`: a PNG of the app's window in `~/CraftCrew/screenshots/<app>-<time>.png`, or at
/// `out`. The app writes into `~/CraftCrew` (inside its write root); a file for `out` is moved
/// there afterwards. If the app refuses the path (another write root in the config), the PNG is
/// asked for as base64 instead.
///
/// The window is not raised unless `focus`: a covered or minimized window then gives no
/// picture, but the user's work in front is never interrupted.
pub fn screenshot(d: &Daemon, app: CraftApp, out: Option<PathBuf>, focus: bool, task_id: Option<String>) -> Result<Value, String> {
    let dir = d.paths.ensure(Dir::Screenshots).map_err(|e| e.to_string())?;
    let target = reserve(&dir, &format!("{app}-{}", utc_stamp(now_ms())))?;
    let with_focus = |mut params: Value| {
        if entry(app).screenshot_focus {
            params["focus"] = Value::Bool(focus);
        }
        params
    };
    let params = with_focus(json!({"path": target}));
    let shot = recorded(d, app, "ui.screenshot", &params, task_id, |_| {
        let png = shoot(d, app, &target, focus)?;
        let path = match out {
            Some(out) => {
                move_file(&target, &out)?;
                out
            }
            None => target.clone(),
        };
        Ok(json!({"path": path, "width": png["width"], "height": png["height"], "bytes": png["bytes"]}))
    });
    if shot.is_err() {
        let _ = std::fs::remove_file(&target);
    }
    shot
}

/// A PNG of `app`'s window into `target` (an empty file made for it): `{path, width, height,
/// bytes}`, not recorded. If the app refuses the path (another write root in the config), the
/// PNG is asked for as base64. The window is raised only with `focus`.
pub(crate) fn shoot(d: &Daemon, app: CraftApp, target: &Path, focus: bool) -> Result<Value, String> {
    let with_focus = |mut params: Value| {
        if entry(app).screenshot_focus {
            params["focus"] = Value::Bool(focus);
        }
        params
    };
    let params = with_focus(json!({"path": target}));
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
    if std::fs::metadata(target).map_or(true, |m| m.len() == 0) {
        // TextureCraft and MaterialCraft take no path and answer `{width, height, png}`.
        let data = ["base64", "pngBase64", "dataBase64", "png"].iter().find_map(|k| reply.get(*k).and_then(Value::as_str));
        let bytes = data.and_then(base64_decode).ok_or_else(|| format!("{} did not take a screenshot: {reply}", app.display_name()))?;
        std::fs::write(target, bytes).map_err(|e| format!("{}: {e}", target.display()))?;
    }
    let png = std::fs::read(target).map_err(|e| format!("{}: {e}", target.display()))?;
    let (width, height) = png_size(&png).ok_or_else(|| format!("{} is not a PNG", target.display()))?;
    Ok(json!({"path": target, "width": width, "height": height, "bytes": png.len()}))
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
    Err(format!("{}: no free name for screenshot {stem}", dir.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reserved_names() {
        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(reserve(tmp.path(), "a").unwrap(), tmp.path().join("a.png"));
        assert_eq!(reserve(tmp.path(), "a").unwrap(), tmp.path().join("a-2.png"));
        std::fs::write(tmp.path().join("a-3.png"), "x").unwrap();
        assert_eq!(reserve(tmp.path(), "a").unwrap(), tmp.path().join("a-4.png"));
        assert!(reserve(&tmp.path().join("missing"), "a").is_err());
    }
}
