//! Long work in the fake apps: an export, a render, a bounce that takes `FAKE_JOB_MS`
//! milliseconds (default 0), as the video and audio apps run theirs (`docs/APPS.md`).
//!
//! - **FilmCraft** `file.exportMedia` (and the other job commands, when the fixture has them):
//!   without `"wait": true` among its parameters it answers `{job, path, poll: "jobs.list",
//!   cancel: "jobs.cancel"}` at once; the commands `jobs.list` (`{jobs: [{id, command, state:
//!   running|done|failed|cancelled, progress, path, result|error}]}`) and `jobs.cancel {job}`
//!   follow it. With `"wait": true` the request blocks until the job ends.
//! - **EffectCraft** `renderQueue.add {output}` queues an item; `renderQueue.render` renders the
//!   queued items one after another, blocking unless `"wait": false`; `renderQueue.list` answers
//!   `{rendering, items: [{index, output, status: queued|rendering|done|failed|userStopped,
//!   progress}]}` and `renderQueue.stop` stops the render.
//! - **SoundCraft** `file.bounce_mix` / `file.bounce_stems` always block.
//!
//! The file of a job is there from its start and grows while the work runs, as an encoder's
//! output does; it is whole only at the end. A blocking request answers the error `timeout` after
//! `FAKE_REPLY_DEADLINE_MS` (unset: never), and the work goes on, as behind the apps' own reply
//! deadline. `FAKE_JOB_FAIL=<message>`: the work fails at its end with that message.

use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use craftcrew_proto::CraftApp;
use serde_json::{Value, json};

#[derive(Debug, Clone, PartialEq)]
enum State {
    Queued,
    Running,
    Done,
    Failed(String),
    Stopped,
}

#[derive(Debug, Clone)]
struct Work {
    id: u64,
    command: String,
    path: Option<String>,
    /// The whole file, written when the work ends.
    content: Vec<u8>,
    started: Option<Instant>,
    state: State,
    result: Value,
}

#[derive(Default)]
struct All {
    /// FilmCraft's jobs and SoundCraft's bounces.
    jobs: Vec<Work>,
    /// EffectCraft's render queue.
    queue: Vec<Work>,
    rendering: bool,
}

fn all() -> MutexGuard<'static, All> {
    static ALL: OnceLock<Mutex<All>> = OnceLock::new();
    ALL.get_or_init(Mutex::default).lock().unwrap_or_else(PoisonError::into_inner)
}

fn millis(var: &str) -> Option<Duration> {
    std::env::var(var).ok()?.trim().parse().ok().map(Duration::from_millis)
}

fn duration() -> Duration {
    millis("FAKE_JOB_MS").unwrap_or_default()
}

fn failure() -> Option<String> {
    std::env::var("FAKE_JOB_FAIL").ok().filter(|m| !m.is_empty())
}

/// FilmCraft's commands that run as jobs.
const FILM_JOBS: &[&str] = &["file.exportMedia", "export.queue.add", "export.quick", "media.createProxies", "clip.sceneEditDetection", "tts.render"];
const SOUND_BOUNCES: &[&str] = &["file.bounce_mix", "file.bounce_stems", "track.bounce"];

/// Is `command` of `app` long work here (or one of the commands that follow it)?
pub fn handles(app: CraftApp, command: &str) -> bool {
    match app {
        CraftApp::FilmCraft => FILM_JOBS.contains(&command) || matches!(command, "jobs.list" | "jobs.cancel"),
        CraftApp::EffectCraft => matches!(command, "renderQueue.add" | "renderQueue.render" | "renderQueue.list" | "renderQueue.stop"),
        CraftApp::SoundCraft => SOUND_BOUNCES.contains(&command),
        _ => false,
    }
}

/// The commands that only ask or steer, which need not be in the app's fixture.
pub fn steers(command: &str) -> bool {
    matches!(command, "jobs.list" | "jobs.cancel" | "renderQueue.list" | "renderQueue.stop")
}

fn progress(work: &Work) -> f64 {
    match (&work.state, work.started) {
        (State::Done, _) => 1.0,
        (State::Running, Some(started)) if !duration().is_zero() => (started.elapsed().as_secs_f64() / duration().as_secs_f64()).min(0.99),
        _ => 0.0,
    }
}

/// How often a running job writes more of its file.
const GROWS_EVERY: Duration = Duration::from_millis(100);

/// The first bytes of the file of work that started.
fn begin(path: Option<&str>) {
    if let Some(path) = path {
        // Best effort: a path that cannot be written fails the work at its end.
        let _ = std::fs::write(path, b"partial");
    }
}

/// A little more of the file of work that runs.
fn grow(path: Option<&str>) {
    use std::io::Write as _;
    if let Some(path) = path
        && let Ok(mut file) = std::fs::OpenOptions::new().append(true).open(path)
    {
        let _ = file.write_all(b".");
    }
}

/// The work `id` in `list` ends now: its file whole, or the failure asked for.
fn finish(list: &mut [Work], id: u64) {
    let Some(work) = list.iter_mut().find(|w| w.id == id && w.state == State::Running) else { return };
    if let Some(message) = failure() {
        work.state = State::Failed(message);
        return;
    }
    if let Some(path) = &work.path
        && let Err(e) = std::fs::write(path, &work.content)
    {
        work.state = State::Failed(format!("cannot write {path}: {e}"));
        return;
    }
    work.state = State::Done;
}

/// Start `work` as a job: its file begins, and a thread ends it after the job time.
fn start_job(mut work: Work) -> u64 {
    let mut state = all();
    work.id = state.jobs.len() as u64 + 1;
    work.started = Some(Instant::now());
    work.state = State::Running;
    let id = work.id;
    let path = work.path.clone();
    begin(path.as_deref());
    state.jobs.push(work);
    if duration().is_zero() {
        finish(&mut state.jobs, id);
    } else {
        std::thread::spawn(move || {
            let began = Instant::now();
            while began.elapsed() < duration() {
                std::thread::sleep(GROWS_EVERY.min(duration().saturating_sub(began.elapsed())));
                if all().jobs.iter().any(|w| w.id == id && w.state != State::Running) {
                    return;
                }
                grow(path.as_deref());
            }
            finish(&mut all().jobs, id);
        });
    }
    id
}

/// Wait for the job `id` as a blocking request does: its result, or `timeout` at the reply
/// deadline while the job goes on.
fn block_on_job(id: u64) -> Result<Value, String> {
    let began = Instant::now();
    let deadline = millis("FAKE_REPLY_DEADLINE_MS");
    loop {
        if let Some(work) = all().jobs.iter().find(|w| w.id == id) {
            match &work.state {
                State::Done => return Ok(work.result.clone()),
                State::Failed(message) => return Err(message.clone()),
                State::Stopped => return Err("cancelled".into()),
                State::Running | State::Queued => {}
            }
        }
        if deadline.is_some_and(|d| began.elapsed() >= d) {
            return Err("timeout".into());
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn job_json(work: &Work) -> Value {
    let mut job = json!({"id": work.id, "command": work.command, "progress": progress(work), "path": work.path});
    match &work.state {
        State::Queued | State::Running => job["state"] = json!("running"),
        State::Done => {
            job["state"] = json!("done");
            job["result"] = work.result.clone();
        }
        State::Failed(message) => {
            job["state"] = json!("failed");
            job["error"] = json!(message);
        }
        State::Stopped => job["state"] = json!("cancelled"),
    }
    job
}

/// Render the queued items one after another until none is left or the render is stopped.
fn render() {
    loop {
        let (id, path) = {
            let mut state = all();
            if !state.rendering {
                return;
            }
            let Some(next) = state.queue.iter_mut().find(|w| w.state == State::Queued) else {
                state.rendering = false;
                return;
            };
            next.state = State::Running;
            next.started = Some(Instant::now());
            begin(next.path.as_deref());
            (next.id, next.path.clone())
        };
        let began = Instant::now();
        let mut grown = Instant::now();
        while began.elapsed() < duration() {
            if !all().rendering {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
            if grown.elapsed() >= GROWS_EVERY {
                grow(path.as_deref());
                grown = Instant::now();
            }
        }
        let mut state = all();
        if !state.rendering {
            return;
        }
        finish(&mut state.queue, id);
        if state.queue.iter().any(|w| w.id == id && matches!(w.state, State::Failed(_))) {
            state.rendering = false;
            return;
        }
    }
}

fn queue_json(state: &All) -> Value {
    let items: Vec<Value> = state
        .queue
        .iter()
        .map(|w| {
            let status = match &w.state {
                State::Queued => "queued",
                State::Running => "rendering",
                State::Done => "done",
                State::Failed(_) => "failed",
                State::Stopped => "userStopped",
            };
            let mut item = json!({"index": w.id, "output": w.path, "status": status, "progress": progress(w)});
            if let State::Failed(message) = &w.state {
                item["error"] = json!(message);
            }
            item
        })
        .collect();
    json!({"rendering": state.rendering, "items": items})
}

/// Run `command` (one that [`handles`] takes). `content`: the file the work writes at its end;
/// `result`: what the command answers when it is done.
pub fn run(app: CraftApp, command: &str, params: &Value, content: Vec<u8>, result: Value) -> Result<Value, String> {
    let text = |key: &str| params.get(key).and_then(Value::as_str).map(str::to_owned);
    let wait = params.get("wait").and_then(Value::as_bool);
    let work = |path: Option<String>| Work { id: 0, command: command.to_owned(), path, content, started: None, state: State::Queued, result };
    match (app, command) {
        (CraftApp::FilmCraft, "jobs.list") => Ok(json!({"jobs": all().jobs.iter().map(job_json).collect::<Vec<_>>()})),
        (CraftApp::FilmCraft, "jobs.cancel") => {
            let id = params.get("job").and_then(Value::as_u64).ok_or("need `job`")?;
            let mut state = all();
            let job = state.jobs.iter_mut().find(|w| w.id == id).ok_or("no such job")?;
            if job.state == State::Running {
                job.state = State::Stopped;
            }
            Ok(json!({"job": id, "cancelled": true}))
        }
        (CraftApp::FilmCraft, _) => {
            let path = text("path");
            let id = start_job(work(path.clone()));
            if wait == Some(true) { block_on_job(id) } else { Ok(json!({"job": id, "path": path, "poll": "jobs.list", "cancel": "jobs.cancel"})) }
        }
        (CraftApp::SoundCraft, _) => block_on_job(start_job(work(text("path")))),
        (CraftApp::EffectCraft, "renderQueue.add") => {
            let mut state = all();
            let mut item = work(text("output"));
            item.id = state.queue.len() as u64 + 1;
            let answer = json!({"index": item.id, "output": item.path, "status": "queued"});
            state.queue.push(item);
            Ok(answer)
        }
        (CraftApp::EffectCraft, "renderQueue.list") => Ok(queue_json(&all())),
        (CraftApp::EffectCraft, "renderQueue.stop") => {
            let mut state = all();
            state.rendering = false;
            for item in state.queue.iter_mut().filter(|w| w.state == State::Running) {
                item.state = State::Stopped;
            }
            Ok(json!({"stopped": true}))
        }
        (CraftApp::EffectCraft, _) => {
            let queued = {
                let mut state = all();
                if state.rendering {
                    return Err("a render is already running".into());
                }
                let queued = state.queue.iter().filter(|w| w.state == State::Queued).count();
                if queued == 0 {
                    return Err("nothing to render: the queue has no queued items".into());
                }
                state.rendering = true;
                queued
            };
            if wait == Some(false) {
                std::thread::spawn(render);
                return Ok(json!({"started": true, "items": queued}));
            }
            // Blocking, the default: the render goes on behind the reply deadline too.
            let deadline = millis("FAKE_REPLY_DEADLINE_MS");
            let began = Instant::now();
            let worker = std::thread::spawn(render);
            while !worker.is_finished() {
                if deadline.is_some_and(|d| began.elapsed() >= d) {
                    return Err("timeout".into());
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            let state = all();
            match state.queue.iter().find_map(|w| if let State::Failed(m) = &w.state { Some(m.clone()) } else { None }) {
                Some(message) => Err(message),
                None => Ok(queue_json(&state)),
            }
        }
        _ => Err(format!("unknown command `{command}`")),
    }
}
