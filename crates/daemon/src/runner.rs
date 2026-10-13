//! The task queue in the daemon: a scheduler thread that starts waiting tasks as the limits allow
//! (`orkestar_core::runner::pick`), and one thread per running task.
//!
//! A task's thread:
//! 1. checks the subscription (`assert_subscription`);
//! 2. gets its apps running with Orkestar's channel: starts one that does not run, and asks the
//!    user to approve restarting one opened without the channel;
//! 3. makes `~/Orkestar/zadaci/<id>/` (with `snimci/`), the instructions
//!    (`~/.orkestar/prompts/<id>.system.md`, from `prompts/agent.md`) and the MCP configuration
//!    with the Orkestar hub as the only server (`~/.orkestar/prompts/<id>.mcp.json` for Claude,
//!    `-c mcp_servers.orkestar…` for Codex);
//! 4. runs the agent (`run_adapter`), storing and pushing every event; a dangerous run is written
//!    to the audit log first (`record_dangerous_run`), every time it starts;
//! 5. ends the task `Done`, `Failed`, `Cancelled` or `Limited`. A `Limited` task goes on by itself
//!    (resuming its session) once its agent's limit resets; the other agent works meanwhile.
//!
//! At start, tasks found running (the daemon went down under them) become `Failed`
//! („prekinuto“); `tasks.resume` puts one back in the queue, to resume its session.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Duration;

use orkestar_agents::adapter::{AgentRunOptions, McpHub, get_adapter};
use orkestar_agents::claude::write_mcp_config;
use orkestar_agents::limits::{LimitInfo, LimitTracker};
use orkestar_agents::run::{CancelTimings, Canceller, run_adapter};
use orkestar_core::config::load_config;
use orkestar_core::hub::ApprovalAsk;
use orkestar_core::paths::Dir;
use orkestar_core::permissions::record_dangerous_run;
use orkestar_core::repo::{
    NewTask, Task, TaskFilter, TaskOutcome, finish_task, get_task, insert_task, list_events, list_tasks, requeue_task, resolve_task_id,
    set_task_options, set_task_session, set_task_state,
};
use orkestar_core::runner::{Limits, RESUME_PROMPT, TaskSpec, enqueue, instructions, is_active, pick, task_dir};
use orkestar_proto::ipc::{AppState, Push, TaskInfo, TaskSummary, TransferRequest};
use orkestar_proto::{AgentEvent, AgentKind, ApprovalDecision, TaskKind, TaskState};
use serde_json::{Value, json};

use crate::Daemon;

/// How often the scheduler looks again without being woken (a limit resetting, a task finishing
/// in another process).
const TICK: Duration = Duration::from_millis(500);

/// What the daemon keeps for the queue.
#[derive(Default)]
pub struct Runner {
    wake: (Mutex<bool>, Condvar),
    running: Mutex<HashMap<String, Running>>,
    limits: LimitTracker,
    /// Work made and not yet started on a thread of its own.
    jobs: Mutex<Vec<Job>>,
    /// Recipe runs asked to stop.
    pub(crate) cancelled_runs: Mutex<std::collections::HashSet<String>>,
}

/// Work the scheduler starts on a thread of its own (it holds the daemon for it).
#[derive(Debug, Clone)]
pub enum Job {
    /// A transfer task made `Running` (`crate::transfer`).
    Transfer { id: String, request: TransferRequest, origin: crate::transfer::Origin },
    /// A recipe run (`crate::recipes`).
    Recipe(String),
}

#[derive(Default)]
struct Running {
    canceller: Option<Canceller>,
    cancel: Arc<AtomicBool>,
}

impl Runner {
    /// Look at the queue now.
    pub fn wake(&self) {
        let (lock, cv) = &self.wake;
        *lock.lock().unwrap_or_else(PoisonError::into_inner) = true;
        cv.notify_all();
    }

    fn sleep(&self) {
        let (lock, cv) = &self.wake;
        let mut woken = lock.lock().unwrap_or_else(PoisonError::into_inner);
        if !*woken {
            woken = cv.wait_timeout(woken, TICK).map_or_else(|e| e.into_inner().0, |(g, _)| g);
        }
        *woken = false;
    }
}

/// Each agent's subscription limit: `limited_until` (unix ms) while its tasks wait.
pub fn limits(d: &Daemon) -> Value {
    Value::Array(AgentKind::ALL.iter().map(|&agent| json!({"agent": agent, "limited_until": d.runner.limits.limited_until(agent)})).collect())
}

pub fn summary(t: &Task) -> TaskSummary {
    TaskSummary {
        id: t.id.clone(),
        kind: t.kind,
        state: t.state,
        apps: t.apps.clone(),
        agent: t.agent,
        permission: t.permission,
        title: t.prompt.chars().take(80).collect(),
        created_at: t.created_at,
        started_at: t.started_at,
        finished_at: t.finished_at,
    }
}

pub fn info(d: &Daemon, t: &Task) -> TaskInfo {
    TaskInfo {
        summary: summary(t),
        batch_id: t.batch_id.clone(),
        prompt: t.prompt.clone(),
        permission_source: t.permission_source.clone(),
        session_id: t.session_id.clone(),
        workdir: task_dir(t, d.paths.workspace()).display().to_string(),
        final_text: t.final_text.clone(),
        error: t.error.clone(),
        usage: t.usage.clone(),
        model: t.model.clone(),
        max_turns: t.max_turns,
        parent: t.parent_task_id.clone(),
    }
}

/// Push the task's current state to subscribers.
pub(crate) fn push_task(d: &Daemon, id: &str) {
    if let Ok(Some(t)) = d.db.with(|c| get_task(c, id)) {
        d.server.push(&Push::Task(summary(&t)));
    }
}

fn set_state(d: &Daemon, id: &str, state: TaskState) {
    if let Err(e) = d.db.with(|c| set_task_state(c, id, state)) {
        log::warn!("zadatak {id}: {state}: {e}");
    }
    push_task(d, id);
}

/// `tasks.enqueue`.
pub fn submit(d: &Daemon, spec: &TaskSpec) -> Result<Vec<TaskSummary>, String> {
    let config = load_config(&d.paths).map_err(|e| e.to_string())?;
    // Headless sessions need each app's official CLI; the input must be a file.
    if spec.both || spec.headless {
        for app in &spec.apps {
            crate::official::headless_ready(d, *app)?;
        }
    }
    if let Some(input) = &spec.input
        && !input.is_file()
    {
        return Err(format!("{}: nije fajl", input.display()));
    }
    let tasks = d.db.with(|c| Ok(enqueue(c, spec, &config))).map_err(|e| e.to_string())??;
    // Each task works on its own copy of the input, in its folder.
    if let Some(input) = &spec.input {
        for t in &tasks {
            let dir = task_dir(t, d.paths.workspace());
            let name = input.file_name().map_or_else(|| "ulaz".into(), std::ffi::OsStr::to_os_string);
            let copied = std::fs::create_dir_all(&dir).and_then(|()| std::fs::copy(input, dir.join(&name)));
            if let Err(e) = copied {
                log::warn!("zadatak {}: ulaz {}: {e}", t.id, input.display());
            }
        }
    }
    for t in &tasks {
        log::info!("zadatak {} u redu: {} {:?}", t.id, spec.agent, t.apps);
        d.server.push(&Push::Task(summary(t)));
    }
    d.runner.wake();
    Ok(tasks.iter().map(summary).collect())
}

/// Tasks found running when the daemon starts: the daemon went down under them.
pub fn recover(d: &Daemon) {
    let mut found = Vec::new();
    for state in [TaskState::Running, TaskState::WaitingApproval] {
        found.extend(d.db.with(|c| list_tasks(c, &TaskFilter { state: Some(state), ..TaskFilter::default() })).unwrap_or_default());
    }
    for t in found {
        let resumable = if t.session_id.is_some() { " Sesija agenta je sačuvana: `tasks.resume` ga nastavlja." } else { "" };
        let outcome = TaskOutcome {
            state: TaskState::Failed,
            final_text: None,
            error: Some(format!("prekinuto: Orkestar daemon je stao dok je zadatak radio.{resumable}")),
            usage: t.usage.clone(),
        };
        match d.db.with(|c| finish_task(c, &t.id, &outcome)) {
            Ok(()) => log::warn!("zadatak {} je bio u toku kad je daemon stao: prekinut", t.id),
            Err(e) => log::warn!("zadatak {}: {e}", t.id),
        }
    }
    // A Limited task waits until its agent's limit resets: the time is in its last event.
    let limited = d.db.with(|c| list_tasks(c, &TaskFilter { state: Some(TaskState::Limited), ..TaskFilter::default() })).unwrap_or_default();
    for t in limited {
        let Some(agent) = t.agent else { continue };
        let events = d.db.with(|c| list_events(c, &t.id, 0, None)).unwrap_or_default();
        if let Some(e) = events.iter().rev().find(|e| e.kind == "limit_reached") {
            let info = LimitInfo { agent, resets_at_ms: e.payload["resets_at_ms"].as_i64(), raw: String::new(), pattern: "recover" };
            d.runner.limits.record_at(&info, e.ts);
        }
    }
}

/// The scheduler: runs until the daemon stops, then stops the agents still running. Join it
/// after the server stopped (wake it first with [`Runner::wake`]).
pub fn spawn_scheduler(d: Arc<Daemon>) -> Option<std::thread::JoinHandle<()>> {
    let spawned = std::thread::Builder::new().name("scheduler".into()).spawn(move || {
        while !d.server.is_stopping() {
            schedule(&d);
            d.runner.sleep();
        }
        stop_all(&d);
    });
    spawned.map_err(|e| log::error!("planer zadataka nije pokrenut: {e}")).ok()
}

/// Agent tasks in `state`, in the order they were added.
fn agent_tasks(d: &Daemon, state: TaskState) -> Vec<Task> {
    let mut tasks: Vec<Task> =
        d.db.with(|c| list_tasks(c, &TaskFilter { state: Some(state), ..TaskFilter::default() }))
            .unwrap_or_default()
            .into_iter()
            .filter(|t| t.kind == TaskKind::Agent)
            .collect();
    tasks.reverse(); // the list is newest first
    tasks
}

/// Run the transfer task `id` (made `Running`) on a thread of its own.
pub fn start_job(d: &Daemon, job: Job) {
    d.runner.jobs.lock().unwrap_or_else(PoisonError::into_inner).push(job);
    d.runner.wake();
}

fn schedule(d: &Arc<Daemon>) {
    let jobs = std::mem::take(&mut *d.runner.jobs.lock().unwrap_or_else(PoisonError::into_inner));
    for job in jobs {
        let d2 = Arc::clone(d);
        match job {
            Job::Transfer { id, request, origin } => {
                let task_id = id.clone();
                let spawned = std::thread::Builder::new()
                    .name(format!("transfer-{id}"))
                    .spawn(move || crate::transfer::run_task(&d2, &task_id, &request, &origin));
                if let Err(e) = spawned {
                    finish(d, &id, TaskState::Failed, None, Some(format!("nit prenosa nije pokrenuta: {e}")), None);
                }
            }
            Job::Recipe(run_id) => {
                let id = run_id.clone();
                let spawned = std::thread::Builder::new().name(format!("recipe-{run_id}")).spawn(move || crate::recipes::run(&d2, &id));
                if let Err(e) = spawned {
                    crate::recipes::fail_run(d, &run_id, &format!("nit recepta nije pokrenuta: {e}"));
                }
            }
        }
    }
    let Ok(config) = load_config(&d.paths) else { return };
    let mut waiting = agent_tasks(d, TaskState::Queued);
    waiting.extend(agent_tasks(d, TaskState::Limited));
    let mut active = agent_tasks(d, TaskState::Running);
    active.extend(agent_tasks(d, TaskState::WaitingApproval));
    let active: Vec<&Task> = active.iter().filter(|t| is_active(t.state)).collect();
    let waiting: Vec<&Task> = waiting.iter().collect();
    let limited = |agent: AgentKind| d.runner.limits.is_limited(agent);
    for id in pick(&waiting, &active, Limits::from(&config.concurrency), &limited) {
        let resumed = waiting.iter().any(|t| t.id == id && t.state == TaskState::Limited);
        if resumed {
            log::info!("zadatak {id}: limit pretplate je prošao, nastavljam");
        }
        set_state(d, &id, TaskState::Running);
        d.runner.running.lock().unwrap_or_else(PoisonError::into_inner).insert(id.clone(), Running::default());
        let d2 = Arc::clone(d);
        let task_id = id.clone();
        let spawned = std::thread::Builder::new().name(format!("task-{id}")).spawn(move || run_task(&d2, &task_id));
        if let Err(e) = spawned {
            finish(d, &id, TaskState::Failed, None, Some(format!("nit zadatka nije pokrenuta: {e}")), None);
        }
    }
}

fn finish(d: &Daemon, id: &str, state: TaskState, final_text: Option<String>, error: Option<String>, usage: Option<Value>) {
    let outcome = TaskOutcome { state, final_text, error, usage };
    if let Err(e) = d.db.with(|c| finish_task(c, id, &outcome)) {
        log::warn!("zadatak {id}: kraj: {e}");
    }
    d.runner.running.lock().unwrap_or_else(PoisonError::into_inner).remove(id);
    crate::official::end_headless(d, id);
    push_task(d, id);
    log::info!("zadatak {id}: {state}");
    d.runner.wake();
}

fn cancelled(d: &Daemon, id: &str) -> bool {
    d.runner.running.lock().unwrap_or_else(PoisonError::into_inner).get(id).is_some_and(|r| r.cancel.load(Ordering::SeqCst))
}

fn run_task(d: &Daemon, id: &str) {
    let task = match d.db.with(|c| get_task(c, id)) {
        Ok(Some(t)) => t,
        other => {
            log::warn!("zadatak {id}: nije pročitan ({other:?})");
            d.runner.running.lock().unwrap_or_else(PoisonError::into_inner).remove(id);
            return;
        }
    };
    let ended = execute(d, &task);
    let (state, final_text, error, usage) = match ended {
        Ended::Done { final_text, usage } => (TaskState::Done, final_text, None, usage),
        Ended::Failed(error, usage) => (TaskState::Failed, None, Some(error), usage),
        Ended::Limited(raw, usage) => (TaskState::Limited, None, Some(raw), usage),
        Ended::Cancelled => (TaskState::Cancelled, None, Some("otkazano".into()), None),
    };
    if let Some(e) = &error
        && state == TaskState::Failed
    {
        crate::app_calls::record_event(d, id, AgentEvent::Error { message: e.clone() });
    }
    finish(d, id, state, final_text, error, usage);
}

enum Ended {
    Done { final_text: Option<String>, usage: Option<Value> },
    Failed(String, Option<Value>),
    Limited(String, Option<Value>),
    Cancelled,
}

fn execute(d: &Daemon, task: &Task) -> Ended {
    let fail = |e: String| Ended::Failed(e, None);
    let Some(agent) = task.agent else { return fail("zadatak nema agenta".into()) };
    if cancelled(d, &task.id) {
        return Ended::Cancelled;
    }
    // 1. Only on the subscription.
    if let Err(e) = orkestar_agents::auth::assert_subscription(agent) {
        return fail(e);
    }
    // 2. The apps, with Orkestar's channel; a headless task has its own sessions instead.
    for app in task.apps.iter().filter(|_| !task.headless) {
        if let Err(e) = ready(d, task, *app) {
            return fail(e);
        }
        if cancelled(d, &task.id) {
            return Ended::Cancelled;
        }
    }
    // 3. The folder, the instructions, the MCP configuration.
    let config = match load_config(&d.paths) {
        Ok(c) => c,
        Err(e) => return fail(e.to_string()),
    };
    let workspace = d.paths.workspace().to_owned();
    let dir = task_dir(task, &workspace);
    if let Err(e) = std::fs::create_dir_all(dir.join("snimci")) {
        return fail(format!("{}: {e}", dir.display()));
    }
    let prompts = match d.paths.ensure(Dir::Prompts) {
        Ok(p) => p,
        Err(e) => return fail(e.to_string()),
    };
    let text = instructions(task, &workspace);
    let system_file = prompts.join(format!("{}.system.md", task.id));
    if let Err(e) = std::fs::write(&system_file, &text) {
        return fail(format!("{}: {e}", system_file.display()));
    }
    let ork = ork_binary();
    let mcp_config = match write_mcp_config(&prompts, &task.id, &ork) {
        Ok(p) => p,
        Err(e) => return fail(format!("MCP konfiguracija: {e}")),
    };
    // 4. The agent.
    // A task that ran before (limit, interrupted: it has events) is told to go on; a
    // continuation (`ork continue`: a new task with its parent's session) brings its own prompt.
    let ran_before = d.db.with(|c| list_events(c, &task.id, 0, Some(1))).is_ok_and(|e| !e.is_empty());
    let prompt = if task.session_id.is_some() && ran_before { RESUME_PROMPT.to_owned() } else { task.prompt.clone() };
    let mut opts = AgentRunOptions::new(&dir, &workspace, prompt, task.permission);
    opts.resume_session_id = task.session_id.clone();
    opts.max_turns = task.max_turns.or(Some(config.max_turns));
    opts.model = task.model.clone();
    opts.mcp_config_path = Some(mcp_config);
    opts.mcp_hub = Some(McpHub { ork, task_id: task.id.clone() });
    opts.append_system_prompt_file = Some(system_file);
    opts.instructions = Some(text);
    opts.isolate_mcp = config.isolate_mcp;
    // A dangerous run is in the audit log before the agent starts, or it does not start.
    if let Err(e) = d.db.with(|c| record_dangerous_run(c, task)) {
        return fail(format!("audit: {e}"));
    }
    let adapter = get_adapter(agent);
    let run = match run_adapter(adapter.as_ref(), &opts) {
        Ok(run) => run,
        Err(e) => return fail(e.to_string()),
    };
    {
        let mut running = d.runner.running.lock().unwrap_or_else(PoisonError::into_inner);
        let entry = running.entry(task.id.clone()).or_default();
        entry.canceller = Some(run.canceller());
        if entry.cancel.load(Ordering::SeqCst) {
            run.cancel();
        }
    }
    let mut usage = None;
    for event in run.events.iter() {
        match &event {
            AgentEvent::SessionStarted { session_id } => {
                if let Err(e) = d.db.with(|c| set_task_session(c, &task.id, session_id)) {
                    log::warn!("zadatak {}: sesija: {e}", task.id);
                }
            }
            AgentEvent::Usage { input_tokens, output_tokens, turns } => {
                usage = Some(json!({"input_tokens": input_tokens, "output_tokens": output_tokens, "turns": turns}));
            }
            AgentEvent::LimitReached { resets_at_ms, raw } => {
                let until = d.runner.limits.record(&LimitInfo { agent, resets_at_ms: *resets_at_ms, raw: raw.clone(), pattern: "agent" });
                log::warn!("{agent}: limit pretplate do {} (zadatak {})", orkestar_core::time::utc_minute(until), task.id);
            }
            _ => {}
        }
        crate::app_calls::record_event(d, &task.id, event);
    }
    let result = run.wait();
    // 5. How it ended.
    if result.cancelled || cancelled(d, &task.id) {
        return Ended::Cancelled;
    }
    if let Some(limit) = result.limit {
        return Ended::Limited(limit.raw, usage);
    }
    if result.ok {
        return Ended::Done { final_text: result.final_text, usage };
    }
    let why = result
        .final_text
        .or_else(|| result.stderr_tail.iter().rev().find(|l| !l.trim().is_empty()).cloned())
        .unwrap_or_else(|| format!("agent je završio sa kodom {}", result.exit_code.map_or_else(|| "?".into(), |c| c.to_string())));
    Ended::Failed(why, usage)
}

/// `ork`: the daemon runs inside it, so the hub's bridge is this very binary.
fn ork_binary() -> PathBuf {
    std::env::current_exe().unwrap_or_else(|_| PathBuf::from("ork"))
}

/// `app` running with Orkestar's channel before the agent starts.
fn ready(d: &Daemon, task: &Task, app: orkestar_proto::CraftApp) -> Result<(), String> {
    let scan = crate::methods::manage_config(d)?.scan;
    let name = app.display_name();
    match orkestar_craft::status_of(&scan, app).state {
        AppState::RunningWithChannel => Ok(()),
        AppState::NotInstalled => Err(format!("{name} nije instaliran (`ork install {app}`)")),
        AppState::NotRunning => crate::methods::start_app(d, app).map(drop),
        AppState::RunningWithoutChannel => {
            let ask = ApprovalAsk {
                app,
                action: "apps.restart".into(),
                params: json!({"app": app}),
                question:
                    "ponovo pokreni aplikaciju sa kontrolnim kanalom (otvorena je bez njega; zatvara se regularno, pa pita za nesačuvane izmene)"
                        .into(),
            };
            match crate::approvals::ask(d, &task.id, &ask)? {
                (_, ApprovalDecision::Approved | ApprovalDecision::Always) => crate::methods::restart_app(d, app).map(drop),
                (id, ApprovalDecision::Denied) => Err(format!("{name} radi bez kontrolnog kanala, a ponovno pokretanje nije dozvoljeno (#{id})")),
                (id, ApprovalDecision::TimedOut) => {
                    Err(format!("{name} radi bez kontrolnog kanala; odobrenje za ponovno pokretanje nije stiglo na vreme (#{id})"))
                }
            }
        }
    }
}

/// The full id of the task `id` is a unique prefix of.
pub fn resolve(d: &Daemon, id: &str) -> Result<String, String> {
    d.db.with(|c| resolve_task_id(c, id)).map_err(|e| e.to_string())
}

/// `tasks.continue`: the same agent session goes on with `prompt`, in the same task folder, as a
/// new task (its parent is the task continued).
pub fn continue_task(d: &Daemon, id: &str, prompt: &str) -> Result<TaskSummary, String> {
    if prompt.trim().is_empty() {
        return Err("prompt je prazan".into());
    }
    let parent = d.db.with(|c| get_task(c, id)).map_err(|e| e.to_string())?.ok_or_else(|| format!("nema zadatka „{id}“"))?;
    if !parent.state.is_terminal() {
        return Err(format!("zadatak {id} još radi ({}); sačekaj ga ili ga otkaži", parent.state));
    }
    let session =
        parent.session_id.clone().ok_or_else(|| format!("zadatak {id} nema sesiju agenta (agent nije ni počeo), pa se ne može nastaviti"))?;
    let workdir = task_dir(&parent, d.paths.workspace());
    let child =
        d.db.transaction(|tx| {
            let new = NewTask {
                batch_id: None,
                kind: TaskKind::Agent,
                mode: parent.mode,
                apps: parent.apps.clone(),
                agent: parent.agent,
                permission: parent.permission,
                permission_source: parent.permission_source.clone(),
                prompt: prompt.to_owned(),
                workdir: Some(workdir.clone()),
                parent_task_id: Some(parent.id.clone()),
            };
            let child = insert_task(tx, &new)?;
            set_task_session(tx, &child.id, &session)?;
            set_task_options(tx, &child.id, parent.model.as_deref(), parent.max_turns)?;
            get_task(tx, &child.id)?.ok_or_else(|| orkestar_core::db::DbError::TaskNotFound(child.id.clone()))
        })
        .map_err(|e| e.to_string())?;
    log::info!("zadatak {}: nastavak zadatka {} (sesija {session})", child.id, parent.id);
    d.server.push(&Push::Task(summary(&child)));
    d.runner.wake();
    Ok(summary(&child))
}

/// `tasks.cancel`: a waiting task ends at once, a running one stops its agent (and every approval
/// it waits for is refused).
pub fn cancel(d: &Daemon, id: &str) -> Result<TaskSummary, String> {
    let task = d.db.with(|c| get_task(c, id)).map_err(|e| e.to_string())?.ok_or_else(|| format!("nema zadatka „{id}“"))?;
    if task.state.is_terminal() && task.state != TaskState::Limited {
        return Err(format!("zadatak {id} je već završen ({})", task.state));
    }
    let running = {
        let mut map = d.runner.running.lock().unwrap_or_else(PoisonError::into_inner);
        match map.get_mut(id) {
            Some(r) => {
                r.cancel.store(true, Ordering::SeqCst);
                if let Some(c) = &r.canceller {
                    c.cancel();
                }
                true
            }
            None => false,
        }
    };
    crate::approvals::deny_for_cancelled(d, id);
    if !running {
        let outcome = TaskOutcome { state: TaskState::Cancelled, final_text: None, error: Some("otkazano".into()), usage: task.usage };
        d.db.with(|c| finish_task(c, id, &outcome)).map_err(|e| e.to_string())?;
        push_task(d, id);
    }
    log::info!("zadatak {id}: otkazivanje");
    let now = d.db.with(|c| get_task(c, id)).map_err(|e| e.to_string())?.ok_or_else(|| format!("nema zadatka „{id}“"))?;
    Ok(summary(&now))
}

/// `tasks.cancel_all`: every task that has not ended.
pub fn cancel_all(d: &Daemon) -> Result<Vec<TaskSummary>, String> {
    let mut open = Vec::new();
    for state in [TaskState::Queued, TaskState::Limited, TaskState::Running, TaskState::WaitingApproval] {
        open.extend(agent_tasks(d, state));
    }
    open.iter().map(|t| cancel(d, &t.id)).collect()
}

/// `tasks.resume`: back in the queue, to resume its session.
pub fn resume(d: &Daemon, id: &str) -> Result<TaskSummary, String> {
    let task = d.db.with(|c| get_task(c, id)).map_err(|e| e.to_string())?.ok_or_else(|| format!("nema zadatka „{id}“"))?;
    if !matches!(task.state, TaskState::Failed | TaskState::Cancelled | TaskState::Limited) {
        return Err(format!("zadatak {id} je {}; nastaviti se može samo prekinut, otkazan ili ograničen", task.state));
    }
    if task.session_id.is_none() {
        return Err(format!("zadatak {id} nema sesiju agenta za nastavak"));
    }
    d.db.with(|c| requeue_task(c, id)).map_err(|e| e.to_string())?;
    push_task(d, id);
    d.runner.wake();
    let now = d.db.with(|c| get_task(c, id)).map_err(|e| e.to_string())?.ok_or_else(|| format!("nema zadatka „{id}“"))?;
    Ok(summary(&now))
}

/// The daemon is stopping: its agents stop too (the tasks are marked at the next start).
fn stop_all(d: &Daemon) {
    let cancellers: Vec<Canceller> =
        d.runner.running.lock().unwrap_or_else(PoisonError::into_inner).values().filter_map(|r| r.canceller.clone()).collect();
    for c in &cancellers {
        c.cancel_with(CancelTimings { term_after: Duration::from_millis(500), kill_after: Duration::from_millis(500) });
    }
    if !cancellers.is_empty() {
        std::thread::sleep(Duration::from_millis(1200));
    }
}
