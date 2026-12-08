//! The media engine: the tool pack's MCP server (`ffmpeg-skill`'s `mcp/server.py`) behind the
//! hub's `media_tools` and `media_run` (`craftcrew_core::media`).
//!
//! - One server per task, started on first use as `<python> -B <tool pack>/mcp/server.py` in the
//!   task's (in a session: the session's) folder, and stopped with the task.
//! - Its environment is the one the agents get (no API keys, no billing switches), with `PATH`
//!   from the dependency registry first (so the pack takes the FFmpeg the registry found),
//!   `FFMPEG_SKILL_ROOTS` (the folders it may touch; none in the Dangerous mode),
//!   `FFMPEG_SKILL_TIMEOUT`, `FFMPEG_SKILL_MCP_FULL=1` and `PYTHONDONTWRITEBYTECODE=1`.
//! - [`SERVER_ENV`] names a program to start instead (the tests' `fake-ffmpeg-skill`): nothing is
//!   looked for then, so no test needs Python or FFmpeg.
//! - A dependency that is missing is a sentence for the agent and, once per task, an `Error`
//!   event of the task for the user.
//! - **Background jobs** (`media_run {background: true}`, read with `media_job`): a job is one
//!   call on a server of its own, which may take `[media] job_minutes`. Its progress is the
//!   task's `Progress` events; when it ends, what it wrote is the task's `FileWritten` events
//!   and an audit record, whether or not the agent asks again. Jobs are stopped with their task
//!   and with the daemon.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError, Weak};
use std::time::{Duration, Instant, SystemTime};

use craftcrew_core::deps as rules;
use craftcrew_core::media::{Job, JobReport, JobState, Server};
use craftcrew_mcp::{CallOptions, McpError, McpProcess, Progress, ServerSpec, ToolResult};
use craftcrew_proto::AgentEvent;
use craftcrew_proto::deps::{DepId, DepState};
use serde_json::Value;

use crate::{Daemon, deps};

/// A program started in place of `<python> <tool pack>/mcp/server.py`.
pub const SERVER_ENV: &str = "CRAFTCREW_MEDIA_SERVER";

/// For tests: how many milliseconds one media call may take, in place of [`CALL_TIMEOUT`].
pub const CALL_TIMEOUT_ENV: &str = "CRAFTCREW_MEDIA_CALL_TIMEOUT_MS";

/// How long one media call may take; longer work is for background jobs.
const CALL_TIMEOUT: Duration = Duration::from_secs(10 * 60);
/// How many background jobs of one task may run at once: each is a server and an FFmpeg.
const JOBS_AT_ONCE: usize = 2;
/// How often a job's progress becomes an event of the task.
const JOB_PROGRESS_EVERY: Duration = Duration::from_secs(2);
/// `FFMPEG_SKILL_TIMEOUT`: how long the pack lets one FFmpeg run take, so it ends a run itself
/// (and removes the partial file) before the call is given up.
const TOOL_TIMEOUT_S: u64 = 9 * 60;
/// How long the pack's contract may take to answer about one tool.
const CONTRACT_TIMEOUT: Duration = Duration::from_secs(20);
/// Variables of the pack that decide what it may touch or list: never taken from outside.
const OWN_VARS: &[&str] =
    &["FFMPEG_SKILL_ROOTS", "FFMPEG_SKILL_READ_ONLY", "FFMPEG_SKILL_MCP_TOOLS", "FFMPEG_SKILL_MCP_LEAN", "FFMPEG_SKILL_USAGE_LOG"];

/// The Python and the tool pack a server runs from.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Pack {
    python: PathBuf,
    dir: PathBuf,
}

/// A task's server.
pub struct Engine {
    process: McpProcess,
    /// Its `tools/list`, asked once.
    tools: Option<Vec<Value>>,
    /// `None` for a stand-in ([`SERVER_ENV`]).
    pack: Option<Pack>,
}

/// What [`Daemon`] keeps for the media engine.
#[derive(Default)]
pub struct State {
    engines: Mutex<HashMap<String, Arc<Mutex<Engine>>>>,
    /// Tasks whose user was told that a dependency is missing.
    noticed: Mutex<HashSet<String>>,
    /// The folders each task's server may touch: the task's own, and those of the outputs the
    /// user allowed outside them. They are only added to, so a server is not started again for
    /// every call after such an approval.
    roots: Mutex<HashMap<String, Vec<PathBuf>>>,
    /// Each task's background jobs, in the order they were started.
    jobs: Mutex<HashMap<String, Vec<Arc<JobSlot>>>>,
}

/// A background job: one call of a media tool on a server of its own.
struct JobSlot {
    id: String,
    tool: String,
    started: Instant,
    now: Mutex<JobNow>,
    /// Told when the job ends.
    ended: Condvar,
}

struct JobNow {
    /// Its server's process (and group) while the call runs.
    pid: Option<u32>,
    /// The last the server said about how far it is.
    progress: Option<String>,
    /// Asked to stop (its task ended, the daemon stops).
    stopped: bool,
    /// How it ended, and how long it took.
    outcome: Option<(JobState, Duration)>,
}

impl JobSlot {
    fn now(&self) -> MutexGuard<'_, JobNow> {
        self.now.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The Python and the pack to run, or the sentence for the agent that says what is missing.
fn pack(d: &Daemon, task_id: &str) -> Result<Pack, String> {
    let needed = [DepId::Ffmpeg, DepId::Python, DepId::FfmpegSkill];
    let found: Vec<Option<deps::Found>> = needed.iter().map(|id| deps::find(d, *id)).collect();
    if let [Some(_), Some(python), Some(skill)] = found.as_slice() {
        return Ok(Pack { python: python.path.clone(), dir: skill.path.clone() });
    }
    let problems: Vec<String> = needed
        .iter()
        .zip(&found)
        .filter(|(_, found)| found.is_none())
        .map(|(id, _)| match deps::status(d, *id) {
            Some(row) => {
                let how = match row.state {
                    DepState::TooOld => format!("is too old{}", row.version.map(|v| format!(" ({v})")).unwrap_or_default()),
                    DepState::Unknown => "could not be checked".to_owned(),
                    _ => "is missing".to_owned(),
                };
                format!("{} {how}", row.title)
            }
            None => format!("{id} is missing"),
        })
        .collect();
    let what = problems.join("; ");
    // The user hears it once per task, in the task's own events.
    if d.media.noticed.lock().unwrap_or_else(PoisonError::into_inner).insert(task_id.to_owned()) {
        let message = format!(
            "The media tools are not ready: {what}. Install what is missing in Settings › Media tools, or with `craftcrew deps install --missing`."
        );
        crate::app_calls::record_event(d, task_id, AgentEvent::Error { message });
    }
    Err(format!(
        "The media tools are not ready on this computer: {what}. They cannot be used in this task, and nothing was done. Tell the user: Settings › Media tools (or `craftcrew deps install --missing`) installs what is missing. Do not try to do this work another way."
    ))
}

/// How long one call may take ([`CALL_TIMEOUT`], or what a test set).
fn call_timeout() -> Duration {
    std::env::var(CALL_TIMEOUT_ENV).ok().and_then(|v| v.trim().parse().ok()).map_or(CALL_TIMEOUT, Duration::from_millis)
}

/// The server for a task that works as `server` says. `job`: a server for one background job,
/// which may take that long.
fn spec(d: &Daemon, task_id: &str, server: &Server<'_>, job: Option<Duration>) -> Result<(ServerSpec, Option<Pack>), String> {
    // The pack ends an FFmpeg run itself (and removes the partial file) a little before the
    // call is given up.
    let tool_timeout_s = job.map_or(TOOL_TIMEOUT_S, |limit| limit.as_secs().saturating_sub(60).max(60));
    let mut extra: Vec<(String, String)> = vec![
        ("PYTHONDONTWRITEBYTECODE".into(), "1".into()),
        ("FFMPEG_SKILL_TIMEOUT".into(), tool_timeout_s.to_string()),
        ("FFMPEG_SKILL_MCP_FULL".into(), "1".into()),
    ];
    if let Some(asked) = server.roots {
        let roots = {
            let mut kept = d.media.roots.lock().unwrap_or_else(PoisonError::into_inner);
            let roots = kept.entry(task_id.to_owned()).or_default();
            for root in asked {
                if !roots.contains(root) {
                    roots.push(root.clone());
                }
            }
            roots.clone()
        };
        let joined = std::env::join_paths(&roots).map_err(|e| format!("media tools: the task's folders cannot be named to the tool pack: {e}"))?;
        extra.push(("FFMPEG_SKILL_ROOTS".into(), joined.to_string_lossy().into_owned()));
    }
    let stand_in = std::env::var_os(SERVER_ENV).filter(|v| !v.is_empty());
    let (command, args, pack) = match stand_in {
        Some(program) => (PathBuf::from(program), Vec::new(), None),
        None => {
            let pack = pack(d, task_id)?;
            extra.push(("PATH".into(), deps::media_path(d).to_string_lossy().into_owned()));
            if let Some(model) = deps::find(d, DepId::WhisperModel) {
                extra.push(("FFMPEG_SKILL_ASR_MODEL".into(), model.path.display().to_string()));
            }
            let script = pack.dir.join(rules::FFMPEG_SKILL_SERVER).display().to_string();
            (pack.python.clone(), vec!["-B".to_owned(), script], Some(pack))
        }
    };
    // What the agents get: this process's variables without the ones that would bill an API.
    let base = craftcrew_agents::env::process_env().into_iter().filter(|(name, _)| !OWN_VARS.contains(&name.as_str()));
    let (envs, _) = craftcrew_agents::env::build_agent_env(base, &extra);
    let timeout = job.unwrap_or_else(call_timeout);
    Ok((ServerSpec { command, args, envs, timeout, cwd: Some(server.home.to_path_buf()), clean_env: true }, pack))
}

/// Whether `task_id` has ended (or is not there): nothing would stop what is started for it.
fn ended(d: &Daemon, task_id: &str) -> bool {
    d.db.with(|c| craftcrew_core::repo::get_task(c, task_id)).ok().flatten().is_none_or(|t| t.state.is_terminal())
}

/// The task's server, made on first use (and again when what it may touch changed).
fn engine(d: &Daemon, task_id: &str, server: &Server<'_>) -> Result<Arc<Mutex<Engine>>, String> {
    let (spec, pack) = spec(d, task_id, server, None)?;
    std::fs::create_dir_all(server.home).map_err(|e| format!("{}: {e}", server.home.display()))?;
    let mut engines = d.media.engines.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(engine) = engines.get(task_id) {
        // Checked without waiting for a call that runs: a server busy with one is the task's.
        let same = engine.try_lock().map_or(true, |e| e.process.spec() == &spec);
        if same {
            return Ok(Arc::clone(engine));
        }
    }
    // No server is started for a task that has ended: nothing would stop it.
    if ended(d, task_id) {
        d.media.roots.lock().unwrap_or_else(PoisonError::into_inner).remove(task_id);
        return Err("This task has ended: the media tools are closed for it.".to_owned());
    }
    log::info!("task {task_id}: media engine: {} {} in {}", spec.command.display(), spec.args.join(" "), server.home.display());
    let fresh = Arc::new(Mutex::new(Engine { process: McpProcess::new(spec), tools: None, pack }));
    engines.insert(task_id.to_owned(), Arc::clone(&fresh));
    Ok(fresh)
}

fn describe(tool: &str, error: McpError) -> String {
    match error {
        McpError::Cancelled => "The task was cancelled; the media tool was stopped.".to_owned(),
        McpError::Timeout(t) => format!(
            "`{tool}` did not finish within {} and was stopped. For work this long, call media_run with `background: true` and read the result with media_job; or do it in shorter parts (a shorter range, a faster preset).",
            minutes(t)
        ),
        McpError::Start(e) => format!("The media tools could not be started: {e}. Tell the user (`craftcrew deps check --deep` says what is wrong)."),
        other => format!("media tools: {other}"),
    }
}

/// "10 minutes", "1 minute", "40 seconds".
fn minutes(t: Duration) -> String {
    match t.as_secs() {
        1 => "1 second".to_owned(),
        s if s < 60 => format!("{s} seconds"),
        s if s < 120 => "1 minute".to_owned(),
        s => format!("{} minutes", s / 60),
    }
}

/// The media tools (the server's `tools/list`), for `task_id`.
pub fn tools(d: &Daemon, task_id: &str, server: &Server<'_>) -> Result<Vec<Value>, String> {
    let engine = engine(d, task_id, server)?;
    let mut engine = engine.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(tools) = &engine.tools {
        return Ok(tools.clone());
    }
    let tools = engine.process.list_tools().map_err(|e| describe("tools/list", e))?;
    engine.tools = Some(tools.clone());
    Ok(tools)
}

/// Examples of `tool` from the pack's contract (`scripts/_contract.py --json --static --tool
/// <tool>`); `None` for a stand-in server or when the contract does not answer.
pub fn examples(d: &Daemon, task_id: &str, tool: &str) -> Option<Value> {
    let pack = {
        let engines = d.media.engines.lock().unwrap_or_else(PoisonError::into_inner);
        let engine = engines.get(task_id)?.lock().unwrap_or_else(PoisonError::into_inner);
        engine.pack.clone()?
    };
    let script = pack.dir.join("scripts").join("_contract.py").display().to_string();
    let path = deps::media_path(d);
    let envs: [(&str, &std::ffi::OsStr); 2] = [("PYTHONDONTWRITEBYTECODE", "1".as_ref()), ("PATH", path.as_os_str())];
    let out = deps::output_of(&pack.python, &["-B", &script, "--json", "--static", "--tool", tool], &envs, CONTRACT_TIMEOUT)?;
    let contract: Value = serde_json::from_str(&out).ok()?;
    contract.pointer("/tools/0/examples").filter(|e| e.as_array().is_some_and(|a| !a.is_empty())).cloned()
}

/// One call of a media tool, given up when the task is cancelled.
pub fn call(d: &Daemon, task_id: &str, server: &Server<'_>, tool: &str, arguments: &Value) -> Result<ToolResult, String> {
    let engine = engine(d, task_id, server)?;
    let mut engine = engine.lock().unwrap_or_else(PoisonError::into_inner);
    crate::official::watched_call(d, task_id, &format!("media {tool}"), &mut engine.process, tool, arguments, None).map_err(|e| describe(tool, e))
}

/// Start `job` for `task_id` in the background, on a server of its own: the job's id.
pub fn start(d: &Daemon, task_id: &str, server: &Server<'_>, job: &Job) -> Result<String, String> {
    let limit = craftcrew_core::config::load_config(&d.paths)
        .map(|c| c.media.job_limit())
        .unwrap_or_else(|_| craftcrew_core::config::Media::default().job_limit());
    let (spec, _) = spec(d, task_id, server, Some(limit))?;
    std::fs::create_dir_all(server.home).map_err(|e| format!("{}: {e}", server.home.display()))?;
    let Some(daemon) = d.shared() else { return Err("media jobs cannot be started here: the daemon is not running as a service.".to_owned()) };
    if ended(d, task_id) {
        return Err("This task has ended: the media tools are closed for it.".to_owned());
    }
    {
        let jobs = d.media.jobs.lock().unwrap_or_else(PoisonError::into_inner);
        let mine = jobs.get(task_id).map(Vec::as_slice).unwrap_or_default();
        let running: Vec<&str> = mine.iter().filter(|j| j.now().outcome.is_none()).map(|j| j.id.as_str()).collect();
        if running.len() >= JOBS_AT_ONCE {
            return Err(format!(
                "{} media jobs of this task are running already ({}): wait for one with media_job, then start this one. Nothing was started.",
                running.len(),
                running.join(", ")
            ));
        }
    }
    // The server is started here, so that what stops it has its process before the call begins
    // and a server that cannot start is told in this call.
    let mut process = McpProcess::new(spec);
    process.list_tools().map_err(|e| describe("tools/list", e))?;
    let slot = {
        let mut jobs = d.media.jobs.lock().unwrap_or_else(PoisonError::into_inner);
        let mine = jobs.entry(task_id.to_owned()).or_default();
        let slot = Arc::new(JobSlot {
            id: format!("m{}", mine.len() + 1),
            tool: job.tool.clone(),
            started: Instant::now(),
            now: Mutex::new(JobNow { pid: process.pid(), progress: None, stopped: false, outcome: None }),
            ended: Condvar::new(),
        });
        mine.push(Arc::clone(&slot));
        slot
    };
    let what = format!("media {} (job {})", job.tool, slot.id);
    log::info!("task {task_id}: {what}: started in the background, at most {}", minutes(limit));
    crate::app_calls::record_event(d, task_id, AgentEvent::Progress { text: format!("{what}: started in the background"), done: None, total: None });
    let run = Running { daemon: Arc::downgrade(&daemon), task_id: task_id.to_owned(), slot: Arc::clone(&slot), job: job.clone(), limit, what };
    let spawned = std::thread::Builder::new().name(format!("media-job-{task_id}-{}", slot.id)).spawn(move || run.work(process));
    if let Err(e) = spawned {
        // The server went with the closure; the job is told as failed to whoever asks.
        finish(&slot, JobState::Failed(format!("it could not be started: {e}")));
        return Err(format!("The media job could not be started: {e}. Nothing was done."));
    }
    Ok(slot.id.clone())
}

/// A job's end, told to whoever waits for it.
fn finish(slot: &JobSlot, state: JobState) {
    let mut now = slot.now();
    now.pid = None;
    now.outcome = Some((state, slot.started.elapsed()));
    drop(now);
    slot.ended.notify_all();
}

/// What a job's thread works with. It holds the daemon only while it uses it.
struct Running {
    daemon: Weak<Daemon>,
    task_id: String,
    slot: Arc<JobSlot>,
    job: Job,
    limit: Duration,
    /// "media export (job m1)".
    what: String,
}

impl Running {
    /// The one call, to its end; then what it wrote, its audit record and its last line.
    fn work(self, mut process: McpProcess) {
        let asked = std::cell::Cell::new(0);
        let cancelled = || {
            if self.slot.now().stopped {
                return true;
            }
            self.daemon.upgrade().is_none_or(|d| d.server.is_stopping() || crate::official::task_cancelled(&d, &self.task_id, &asked))
        };
        let mut last: Option<Instant> = None;
        let mut progress = |p: Progress| {
            let event = crate::official::progress_event(&self.what, &p);
            if let AgentEvent::Progress { text, .. } = &event {
                self.slot.now().progress = Some(text.clone());
            }
            if last.is_none_or(|at| at.elapsed() >= JOB_PROGRESS_EVERY) {
                last = Some(Instant::now());
                if let Some(d) = self.daemon.upgrade() {
                    crate::app_calls::record_event(&d, &self.task_id, event);
                }
            }
        };
        let since = SystemTime::now();
        let options = CallOptions { timeout: Some(self.limit), cancelled: Some(&cancelled), progress: Some(&mut progress) };
        let result = process.call_tool_with(&self.job.tool, self.job.arguments.clone(), options);
        let stopped = {
            let mut now = self.slot.now();
            now.pid = None;
            now.stopped
        };
        // The server was this job's alone.
        if result.is_ok() {
            process.stop()
        } else {
            process.kill()
        }
        let daemon = self.daemon.upgrade();
        let (state, line) = match result {
            Ok(result) => {
                let files = craftcrew_core::media::written(&result, &self.job.outputs, &self.job.inputs, since);
                if let Some(d) = &daemon {
                    for file in &files {
                        crate::app_calls::record_event(d, &self.task_id, AgentEvent::FileWritten { path: file.display().to_string() });
                    }
                    let mut details = self.job.audit.clone();
                    if let Some(map) = details.as_object_mut() {
                        map.insert("job".to_owned(), Value::String(self.slot.id.clone()));
                        map.insert("ok".to_owned(), Value::Bool(!result.is_error));
                        map.insert("files".to_owned(), serde_json::json!(files));
                    }
                    if let Err(e) = d.db.with(|c| craftcrew_core::repo::insert_audit(c, "media_run", Some(&self.task_id), &details)) {
                        log::warn!("task {}: the audit record of {} was not written: {e}", self.task_id, self.what);
                    }
                }
                let line = if result.is_error { "failed" } else { "finished" }.to_owned();
                (JobState::Ended { result, files }, line)
            }
            Err(McpError::Timeout(_)) => {
                let why = format!(
                    "it did not finish within {} and was stopped (`[media] job_minutes`). Do the work in shorter parts, or tell the user.",
                    minutes(self.limit)
                );
                (JobState::Failed(why), format!("stopped after {}", minutes(self.limit)))
            }
            Err(McpError::Cancelled) if stopped => {
                (JobState::Failed("it was stopped: its task ended before it finished.".to_owned()), "stopped with the task".to_owned())
            }
            Err(e) if stopped => (JobState::Failed(format!("it was stopped with its task ({e}).")), "stopped with the task".to_owned()),
            Err(e) => {
                let why = describe(&self.job.tool, e);
                (JobState::Failed(why.clone()), format!("failed: {why}"))
            }
        };
        log::info!("task {}: {}: {line} after {} s", self.task_id, self.what, self.slot.started.elapsed().as_secs());
        if let Some(d) = &daemon {
            // A task that was cancelled says so itself; one that ended while its job still ran
            // would otherwise leave the user waiting for a file that is not coming.
            let task = d.db.with(|c| craftcrew_core::repo::get_task(c, &self.task_id)).ok().flatten();
            let cancelled = task.as_ref().is_none_or(|t| t.state == craftcrew_proto::TaskState::Cancelled);
            let event = if !stopped {
                Some(AgentEvent::Progress { text: format!("{}: {line}", self.what), done: None, total: None })
            } else if cancelled || d.server.is_stopping() {
                None
            } else {
                Some(AgentEvent::Error {
                    message: format!("{} was stopped: the task ended before it finished, so its file was not made. Ask for it again.", self.what),
                })
            };
            if let Some(event) = event {
                crate::app_calls::record_event(d, &self.task_id, event);
            }
        }
        finish(&self.slot, state);
    }
}

/// Where the background job `id` of `task_id` is, after waiting up to `wait` for its end.
pub fn job(d: &Daemon, task_id: &str, id: &str, wait: Duration) -> Result<JobReport, String> {
    let found = {
        let jobs = d.media.jobs.lock().unwrap_or_else(PoisonError::into_inner);
        let mine = jobs.get(task_id).map(Vec::as_slice).unwrap_or_default();
        mine.iter().find(|j| j.id == id).map(Arc::clone).ok_or_else(|| mine.iter().map(|j| j.id.clone()).collect::<Vec<_>>())
    };
    let slot = match found {
        Ok(slot) => slot,
        // Its jobs went with it.
        Err(_) if ended(d, task_id) => return Err("This task has ended: its media jobs were stopped with it.".to_owned()),
        Err(known) if known.is_empty() => {
            return Err(format!("no media job \"{id}\" in this task: none was started (media_run with `background: true` starts one)."));
        }
        Err(known) => return Err(format!("no media job \"{id}\" in this task; its jobs: {}.", known.join(", "))),
    };
    let deadline = Instant::now() + wait;
    let mut now = slot.now();
    while now.outcome.is_none() {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            break;
        }
        now = slot.ended.wait_timeout(now, left).unwrap_or_else(PoisonError::into_inner).0;
    }
    let (state, elapsed) = now.outcome.clone().unwrap_or_else(|| (JobState::Running, slot.started.elapsed()));
    Ok(JobReport { id: slot.id.clone(), tool: slot.tool.clone(), state, elapsed, progress: now.progress.clone() })
}

/// Stop the jobs in `jobs` that still run: each one's server goes at once, with everything it
/// started; its thread then says how it ended.
fn stop_jobs(task_id: &str, jobs: &[Arc<JobSlot>]) {
    for slot in jobs {
        let mut now = slot.now();
        if now.outcome.is_some() {
            continue;
        }
        now.stopped = true;
        if let Some(pid) = now.pid.take() {
            log::info!("task {task_id}: media {} (job {}) is stopped with its task", slot.tool, slot.id);
            let _ = craftcrew_agents::spawn::signal_process_group(pid, craftcrew_agents::spawn::GroupSignal::Kill);
        }
    }
}

/// The daemon stops: every job goes with it.
pub fn stop_all(d: &Daemon) {
    let all: Vec<(String, Vec<Arc<JobSlot>>)> = d.media.jobs.lock().unwrap_or_else(PoisonError::into_inner).drain().collect();
    for (task_id, jobs) in &all {
        stop_jobs(task_id, jobs);
    }
}

/// The task ended: its server and its background jobs go, with everything they started.
pub fn end(d: &Daemon, task_id: &str) {
    d.media.noticed.lock().unwrap_or_else(PoisonError::into_inner).remove(task_id);
    d.media.roots.lock().unwrap_or_else(PoisonError::into_inner).remove(task_id);
    let jobs = d.media.jobs.lock().unwrap_or_else(PoisonError::into_inner).remove(task_id);
    stop_jobs(task_id, &jobs.unwrap_or_default());
    let Some(engine) = d.media.engines.lock().unwrap_or_else(PoisonError::into_inner).remove(task_id) else { return };
    // A call still running holds the server; it ends by itself when it sees the task's state.
    if let Ok(mut engine) = engine.try_lock() {
        engine.process.kill();
    }
    log::info!("task {task_id}: media engine closed");
}
