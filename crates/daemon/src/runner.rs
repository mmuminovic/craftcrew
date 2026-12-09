//! The task queue in the daemon: a scheduler thread that starts waiting tasks as the limits allow
//! (`craftcrew_core::runner::pick`), and one thread per running task.
//!
//! A task's thread:
//! 1. checks the subscription (`assert_subscription`);
//! 2. starts no app: the hub starts an app with CraftCrew's channel the first time the agent uses
//!    it (and asks the user to approve restarting one opened without the channel), so only the
//!    apps the task needs are opened;
//! 3. makes `~/CraftCrew/tasks/<id>/` (with `screenshots/`), the instructions
//!    (`~/.craftcrew/prompts/<id>.system.md`, from `prompts/agent.md`) and the MCP configuration
//!    with the CraftCrew hub as the only server (`~/.craftcrew/prompts/<id>.mcp.json` for Claude,
//!    `-c mcp_servers.craftcrew…` for Codex, `<folder>/.agents/mcp_config.json` and
//!    `.agents/settings.json` for Gemini);
//! 4. runs the agent (`run_adapter`), storing and pushing every event; a dangerous run is written
//!    to the audit log first (`record_dangerous_run`), every time it starts;
//! 5. ends the task `Done`, `Failed`, `Cancelled` or `Limited` (a message of a session gets its
//!    entry in the session's journal, `crew.md`, first). A `Limited` task goes on by itself
//!    (resuming its session) once its agent's limit resets; the other agents work meanwhile.
//!
//! A daemon that stops takes its agents with it and writes no end for their tasks: they stay
//! `running`. At the next start ([`recover`]) a part of a session found so goes back in the queue
//! and goes on in its conversation, once (`end_reason = interrupted`); any other task becomes
//! `Failed` ("interrupted"), and `tasks.resume` puts it back in the queue, to resume its session.
//! A task the user had asked to stop ends as cancelled.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Duration;

use craftcrew_agents::adapter::{AgentRunOptions, McpHub, get_adapter};
use craftcrew_agents::claude::write_mcp_config;
use craftcrew_agents::limits::{LimitInfo, LimitTracker};
use craftcrew_agents::run::{CancelTimings, Canceller, run_adapter};
use craftcrew_core::config::load_config;
use craftcrew_core::paths::Dir;
use craftcrew_core::permissions::record_dangerous_run;
use craftcrew_core::repo::{
    NewTask, OPEN_STATES, Task, TaskFilter, TaskOutcome, claim_task, continue_task_later, finish_task, finish_task_as, get_task, insert_task,
    list_events, list_tasks, mark_cancelling, requeue_interrupted, requeue_task, resolve_task_id, session_tasks, set_task_folders, set_task_options,
    set_task_session, set_task_usage,
};
use craftcrew_core::runner::{Limits, RESUME_PROMPT, TaskSpec, enqueue, held_by, instructions, is_active, pick, task_dir};
use craftcrew_proto::ending::EndReason;
use craftcrew_proto::ipc::{Push, TaskInfo, TaskSummary, TaskUsage, TransferRequest};
use craftcrew_proto::{AgentEvent, AgentKind, TaskKind, TaskState};
use serde_json::{Value, json};

use crate::Daemon;
use crate::watch::{Activity, Watch};

/// How often the scheduler looks again without being woken (a limit resetting, a task finishing
/// in another process).
const TICK: Duration = Duration::from_millis(500);

/// What the daemon keeps for the queue.
#[derive(Default)]
pub struct Runner {
    wake: (Mutex<bool>, Condvar),
    running: Mutex<HashMap<String, Running>>,
    /// Held while a waiting task is taken to run, and while one that does not run is ended: a
    /// task cancelled in the queue is never started, and one just started is stopped, not only
    /// marked.
    claim: Mutex<()>,
    limits: LimitTracker,
    /// Work made and not yet started on a thread of its own.
    jobs: Mutex<Vec<Job>>,
    /// Recipe runs asked to stop.
    pub(crate) cancelled_runs: Mutex<std::collections::HashSet<String>>,
    /// When something last ran (a task, a job, an app started); `None`: not since the daemon
    /// started. `apps_lifecycle.idle_quit_minutes` counts from here.
    last_busy: Mutex<Option<std::time::Instant>>,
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
    /// Its signs of life and how long it runs (`crate::watch`).
    watch: Watch,
}

impl Runner {
    /// Something runs now: the idle time starts again.
    pub(crate) fn touch(&self) {
        *self.last_busy.lock().unwrap_or_else(PoisonError::into_inner) = Some(std::time::Instant::now());
    }

    /// How long nothing has run, counted from `since` (the daemon's start) when nothing ran yet.
    pub(crate) fn idle_for(&self, since: std::time::Instant) -> Duration {
        self.last_busy.lock().unwrap_or_else(PoisonError::into_inner).unwrap_or(since).elapsed()
    }

    /// An event of `task`: a sign of life of its run, if it runs here. `true`: it had been marked
    /// as stalled and is not any more.
    pub(crate) fn sign(&self, task: &str, event: &AgentEvent) -> bool {
        let mut running = self.running.lock().unwrap_or_else(PoisonError::into_inner);
        running.get_mut(task).is_some_and(|r| r.watch.sign(event, std::time::Instant::now()))
    }

    /// What the task `task` does now, if it runs here: its last tool call, how long it has been
    /// silent, whether it is marked as stalled.
    pub(crate) fn activity(&self, task: &str) -> Option<Activity> {
        self.running.lock().unwrap_or_else(PoisonError::into_inner).get(task).map(|r| r.watch.activity(std::time::Instant::now()))
    }

    /// An agent task or a job (transfer, recipe) runs in this daemon.
    pub(crate) fn busy(&self) -> bool {
        !self.running.lock().unwrap_or_else(PoisonError::into_inner).is_empty()
            || !self.jobs.lock().unwrap_or_else(PoisonError::into_inner).is_empty()
    }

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
        session: t.crew_session.clone(),
        fresh_reason: t.fresh_reason.clone(),
        crew_role: t.crew_role.clone(),
        crew_step: t.crew_step.clone(),
        intent: t.intent.clone(),
        phase: t.phase.as_deref().and_then(craftcrew_proto::ipc::PhasePart::decode),
        template: t.template.clone(),
        end_reason: t.end_reason,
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
        effort: t.effort.clone(),
        max_turns: t.max_turns,
        parent: t.parent_task_id.clone(),
        folders: t.folders.iter().map(|f| f.display().to_string()).collect(),
    }
}

/// Push the task's current state to subscribers.
pub(crate) fn push_task(d: &Daemon, id: &str) {
    if let Ok(Some(t)) = d.db.with(|c| get_task(c, id)) {
        d.server.push(&Push::Task(summary(&t)));
        // The session shows the state of its last message.
        if let Some(session) = &t.crew_session {
            crate::sessions::push(d, session);
        }
    }
}

/// `tasks.enqueue`.
pub fn submit(d: &Daemon, spec: &TaskSpec) -> Result<Vec<TaskSummary>, String> {
    submit_for(d, spec, None)
}

/// [`submit`]; with `step`, for that step of a recipe run (`crate::recipes`).
pub(crate) fn submit_for(d: &Daemon, spec: &TaskSpec, step: Option<&craftcrew_core::runner::StepOrigin<'_>>) -> Result<Vec<TaskSummary>, String> {
    let config = load_config(&d.paths).map_err(|e| e.to_string())?;
    let folders = material(d, spec)?;
    let spec = &TaskSpec { folders: folders.clone(), ..spec.clone() };
    // Headless sessions need each app's official CLI; the input must be a file.
    if spec.both || spec.headless {
        for app in &spec.apps {
            crate::official::headless_ready(d, *app)?;
        }
    }
    if let Some(input) = &spec.input
        && !input.is_file()
    {
        return Err(format!("{}: not a file", input.display()));
    }
    let tasks =
        d.db.with(|c| {
            Ok(match step {
                Some(origin) => craftcrew_core::runner::enqueue_for_step(c, spec, &config, origin),
                None => enqueue(c, spec, &config),
            })
        })
        .map_err(|e| e.to_string())??;
    // Each task works on its own copy of the input, in its folder.
    if let Some(input) = &spec.input {
        for t in &tasks {
            let dir = task_dir(t, d.paths.workspace());
            let name = input.file_name().map_or_else(|| "input".into(), std::ffi::OsStr::to_os_string);
            let copied = std::fs::create_dir_all(&dir).and_then(|()| std::fs::copy(input, dir.join(&name)));
            if let Err(e) = copied {
                log::warn!("task {}: input {}: {e}", t.id, input.display());
            }
        }
    }
    // A headless task's apps see only its folder: it gets copies of the material.
    if spec.headless || spec.both {
        for t in &tasks {
            let dir = task_dir(t, d.paths.workspace()).join("material");
            for folder in &folders {
                let Some(name) = folder.file_name() else { continue };
                let copied = if folder.is_file() {
                    std::fs::create_dir_all(&dir).and_then(|()| std::fs::copy(folder, dir.join(name)).map(drop))
                } else {
                    copy_dir(folder, &dir.join(name))
                };
                if let Err(e) = copied {
                    log::warn!("task {}: material {}: {e}", t.id, folder.display());
                }
            }
        }
    }
    for t in &tasks {
        log::info!("task {} queued: {} {:?}", t.id, spec.agent, t.apps);
        d.server.push(&Push::Task(summary(t)));
    }
    d.runner.wake();
    Ok(tasks.iter().map(summary).collect())
}

/// The material of `spec` (folders and files), checked: absolute, existing, each readable by the
/// apps of the task that read files only below their read root (VectorCraft, PhotoCraft).
pub(crate) fn material(d: &Daemon, spec: &TaskSpec) -> Result<Vec<PathBuf>, String> {
    if spec.folders.is_empty() {
        return Ok(Vec::new());
    }
    let manage = crate::methods::manage_config(d)?;
    let mut out: Vec<PathBuf> = Vec::new();
    for folder in &spec.folders {
        let path = std::fs::canonicalize(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        if !path.is_dir() && !path.is_file() {
            return Err(format!("{}: not a file or folder", folder.display()));
        }
        if spec.headless || spec.both {
            // The apps read the copies in the task folder.
        } else {
            for app in spec.apps.iter().filter(|a| craftcrew_craft::catalog::entry(**a).automation_roots) {
                let settings = manage.scan.settings(*app);
                let root = settings.automation_read_roots.first().cloned().unwrap_or_else(|| manage.default_read_root.clone());
                let root = std::fs::canonicalize(&root).unwrap_or(root);
                if !path.starts_with(&root) {
                    return Err(format!(
                        "{} reads files only below {}, and {} is not there; add the folder to `apps.{}.automation_read_roots` in Settings, or move the material",
                        app.display_name(),
                        root.display(),
                        path.display(),
                        app.as_str()
                    ));
                }
            }
        }
        if !out.contains(&path) {
            out.push(path);
        }
    }
    Ok(out)
}

/// `cp -R from to` (symlinks are left out: the copy must not reach outside).
fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let target = to.join(entry.file_name());
        if kind.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else if kind.is_file() {
            std::fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

/// Why a task the daemon stopped under ended, and how to go on with it.
fn interrupted(id: &str, has_session: bool) -> String {
    let resumable = if has_session { format!(" The agent's session is saved: `craftcrew resume {id}` goes on with it.") } else { String::new() };
    format!("interrupted: the CraftCrew daemon stopped while the task was running.{resumable}")
}

/// Whether a task found working at the daemon's start goes on by itself: a part of a session (a
/// message, a step of a crew, a plan, a phase) whose agent has a conversation to go on with, or
/// had not started at all (it starts with its prompt, as if it had waited). One whose agent worked
/// without a conversation of its own is not run a second time over what it did.
fn goes_on_after_a_restart(d: &Daemon, t: &Task) -> bool {
    t.crew_session.is_some() && (t.session_id.is_some() || d.db.with(|c| list_events(c, &t.id, 0, Some(1))).is_ok_and(|events| events.is_empty()))
}

/// Tasks found running when the daemon starts: the daemon went down under them (it writes no end
/// for a task when it stops, `run_task`). The user had asked to stop it: cancelled. A part of a
/// session goes back in the queue, once, and goes on in its conversation; its message, its crew
/// and its work in phases stay as they are, since it has not ended. Any other task, and a part
/// the daemon stopped under a second time, fails as interrupted.
pub fn recover(d: &Daemon) {
    let mut found = Vec::new();
    for state in [TaskState::Running, TaskState::WaitingApproval] {
        found.extend(d.db.with(|c| list_tasks(c, &TaskFilter { state: Some(state), ..TaskFilter::default() })).unwrap_or_default());
    }
    for t in found {
        let stopped_by_user = t.end_reason == Some(EndReason::Cancelled);
        if !stopped_by_user && goes_on_after_a_restart(d, &t) {
            match d.db.with(|c| requeue_interrupted(c, &t.id)) {
                Ok(true) => {
                    log::warn!("task {} was running when the daemon stopped: back in the queue, it goes on", t.id);
                    let text = "CraftCrew stopped while this was working: it goes on from where it was.".to_owned();
                    crate::app_calls::record_event(d, &t.id, AgentEvent::Progress { text, done: None, total: None });
                    continue;
                }
                // Sent on once already: it fails now.
                Ok(false) => {}
                Err(e) => log::warn!("task {}: {e}", t.id),
            }
        }
        let (outcome, reason) = if stopped_by_user {
            (
                TaskOutcome { state: TaskState::Cancelled, final_text: None, error: Some("cancelled".into()), usage: t.usage.clone() },
                EndReason::Cancelled,
            )
        } else {
            let error = Some(interrupted(&t.id, t.session_id.is_some()));
            (TaskOutcome { state: TaskState::Failed, final_text: None, error, usage: t.usage.clone() }, EndReason::Interrupted)
        };
        crate::sessions::journal(d, &t.id, &outcome);
        match d.db.with(|c| finish_task_as(c, &t.id, &OPEN_STATES, &outcome, Some(reason))) {
            Ok(_) => log::warn!("task {} was running when the daemon stopped: {}", t.id, reason.as_str()),
            Err(e) => log::warn!("task {}: {e}", t.id),
        }
        // A part of a crew's message: the steps that need it are skipped, the answer comes.
        crate::crew::advance(d, &t.id);
        // Work in phases: its plan or its phase failed.
        crate::phases::advance(d, &t.id);
    }
    // A message whose crew or whose work in phases was between two moves when the daemon stopped
    // (a task ended, the next was not made yet) takes that move now.
    crate::crew::reconcile(d);
    crate::phases::reconcile(d);
    // Whoever asked for an approval is gone with the daemon that stopped: none is left waiting.
    crate::approvals::deny_unowned(d);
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
        let since = std::time::Instant::now();
        while !d.server.is_stopping() {
            schedule(&d);
            crate::started::quit_when_idle(&d, since);
            crate::history::tick(&d);
            d.runner.sleep();
        }
        stop_all(&d);
    });
    spawned.map_err(|e| log::error!("task scheduler was not started: {e}")).ok()
}

/// Agent tasks in `state`, in the order they were added.
/// How many agent tasks wait to start.
pub(crate) fn waiting(d: &Daemon) -> u32 {
    u32::try_from(agent_tasks(d, TaskState::Queued).len() + agent_tasks(d, TaskState::Limited).len()).unwrap_or(u32::MAX)
}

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

/// Why the waiting task `t` has not started: what the scheduler would say of it now
/// ([`held_by`]); `None`: nothing holds it but its turn.
pub(crate) fn why_waits(d: &Daemon, t: &Task) -> Option<craftcrew_proto::progress::Waits> {
    let config = load_config(&d.paths).ok()?;
    let mut active = agent_tasks(d, TaskState::Running);
    active.extend(agent_tasks(d, TaskState::WaitingApproval));
    let active: Vec<&Task> = active.iter().collect();
    held_by(t, &active, Limits::from(&config.concurrency), &|agent| d.runner.limits.limited_until(agent))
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
                    finish(d, &id, TaskState::Failed, None, Some(format!("transfer thread was not started: {e}")), None, None);
                }
            }
            Job::Recipe(run_id) => {
                let id = run_id.clone();
                let spawned = std::thread::Builder::new().name(format!("recipe-{run_id}")).spawn(move || crate::recipes::run(&d2, &id));
                if let Err(e) = spawned {
                    crate::recipes::fail_run(d, &run_id, &format!("recipe thread was not started: {e}"));
                }
            }
        }
    }
    // A file that cannot be used starts nothing; `settings::load` says so (log, push, `doctor`)
    // instead of the tasks waiting without a word, and they start when the file is fixed.
    let Some(config) = crate::settings::load(d) else { return };
    let mut waiting = agent_tasks(d, TaskState::Queued);
    waiting.extend(agent_tasks(d, TaskState::Limited));
    let mut active = agent_tasks(d, TaskState::Running);
    active.extend(agent_tasks(d, TaskState::WaitingApproval));
    let active: Vec<&Task> = active.iter().filter(|t| is_active(t.state)).collect();
    watch(d, &active, &config);
    let waiting: Vec<&Task> = waiting.iter().collect();
    let limited = |agent: AgentKind| d.runner.limits.is_limited(agent);
    for id in pick(&waiting, &active, Limits::from(&config.concurrency), &limited) {
        let resumed = waiting.iter().any(|t| t.id == id && t.state == TaskState::Limited);
        if resumed {
            log::info!("task {id}: the plan limit has passed, resuming");
        }
        // Taken only while it still waits: one cancelled since the queue was read is not started.
        let claimed = {
            let _claim = d.runner.claim.lock().unwrap_or_else(PoisonError::into_inner);
            // The list of what runs here is held over the claim: whoever reads the task as
            // `running` finds it in the list too (its signs of life, `Runner::activity`), never
            // a running task this runner knows nothing of yet.
            let mut running = d.runner.running.lock().unwrap_or_else(PoisonError::into_inner);
            let claimed = d.db.with(|c| claim_task(c, &id)).unwrap_or_else(|e| {
                log::warn!("task {id}: {e}");
                false
            });
            if claimed {
                running.insert(id.clone(), Running::default());
            }
            claimed
        };
        if !claimed {
            log::info!("task {id}: no longer waiting, not started");
            continue;
        }
        push_task(d, &id);
        let d2 = Arc::clone(d);
        let task_id = id.clone();
        let spawned = std::thread::Builder::new().name(format!("task-{id}")).spawn(move || run_task(&d2, &task_id));
        if let Err(e) = spawned {
            finish(d, &id, TaskState::Failed, None, Some(format!("task thread was not started: {e}")), None, None);
        }
    }
}

/// A limit in milliseconds from the environment, for tests: the settings count in minutes.
fn test_limit(name: &str) -> Option<Duration> {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).map(Duration::from_millis)
}

/// How long a running part of a session may be silent and may run, from the settings.
/// `CRAFTCREW_STALL_MS` and `CRAFTCREW_MAX_RUN_MS` stand for `sessions.stall_minutes` and
/// `sessions.max_minutes` in tests.
fn watch_limits(config: &craftcrew_core::config::Config) -> crate::watch::Limits {
    static TEST: std::sync::OnceLock<(Option<Duration>, Option<Duration>)> = std::sync::OnceLock::new();
    let (stall, run) = *TEST.get_or_init(|| (test_limit("CRAFTCREW_STALL_MS"), test_limit("CRAFTCREW_MAX_RUN_MS")));
    crate::watch::Limits { stall: stall.or(config.sessions.stall_after()), job: config.hub.job_limit(), run: run.or(config.sessions.run_limit()) }
}

/// The scheduler's look at the parts of sessions that run (`crate::watch`): one that has been
/// silent for too long is marked as stalled and told so (an event, the log, the session's
/// progress); one whose run takes longer than `sessions.max_minutes` is stopped, and its thread
/// ends it as timed out.
fn watch(d: &Daemon, active: &[&Task], config: &craftcrew_core::config::Config) {
    let limits = watch_limits(config);
    if limits.stall.is_none() && limits.run.is_none() {
        return;
    }
    let now = std::time::Instant::now();
    let mut stalled = Vec::new();
    let mut over = Vec::new();
    {
        let mut running = d.runner.running.lock().unwrap_or_else(PoisonError::into_inner);
        for t in active.iter().filter(|t| t.crew_session.is_some()) {
            let Some(r) = running.get_mut(&t.id) else { continue };
            let look = r.watch.look(t.state == TaskState::WaitingApproval, &limits, now);
            if let Some(idle) = look.stalled {
                stalled.push((t.id.clone(), idle, r.watch.activity(now).tool));
            }
            if look.over {
                // As a cancel stops it; its thread sees why (`Watch::timed_out`).
                r.cancel.store(true, Ordering::SeqCst);
                if let Some(c) = &r.canceller {
                    c.cancel();
                }
                over.push(t.id.clone());
            }
        }
    }
    for (id, idle, tool) in stalled {
        let text = crate::watch::stalled_text(idle, tool.as_deref());
        log::warn!("task {id}: {text}");
        // Told to the task without being a sign of life itself.
        crate::app_calls::store_event(d, &id, AgentEvent::Progress { text, done: None, total: None });
        push_task(d, &id);
    }
    for id in over {
        log::warn!("task {id}: its run took longer than `sessions.max_minutes`; stopping it");
    }
}

/// What a task used, as kept in `tasks.usage_json`: the CLI's own numbers (`input_tokens` is
/// everything read, cached or not); the cache and the context only when the agent reported them.
fn usage_json(event: &AgentEvent) -> Option<Value> {
    let AgentEvent::Usage { input_tokens, output_tokens, turns, cache_read_tokens, cache_write_tokens, context_tokens } = event else {
        return None;
    };
    serde_json::to_value(TaskUsage {
        input_tokens: *input_tokens,
        output_tokens: *output_tokens,
        turns: *turns,
        cache_read_tokens: *cache_read_tokens,
        cache_write_tokens: *cache_write_tokens,
        context_tokens: *context_tokens,
    })
    .ok()
}

/// What a task used over all its runs: one that went on (after its turns ran out, after a limit,
/// resumed) adds what the run before used; the context is the last request's.
fn total_usage(before: Option<&Value>, now: Option<Value>) -> Option<Value> {
    let read = |v: &Value| serde_json::from_value::<TaskUsage>(v.clone()).ok();
    let (Some(before), Some(now_usage)) = (before.and_then(read), now.as_ref().and_then(read)) else {
        return now.or_else(|| before.cloned());
    };
    let sum = |a: Option<u64>, b: Option<u64>| match (a, b) {
        (None, None) => None,
        (a, b) => Some(a.unwrap_or(0).saturating_add(b.unwrap_or(0))),
    };
    let total = TaskUsage {
        input_tokens: sum(before.input_tokens, now_usage.input_tokens),
        output_tokens: sum(before.output_tokens, now_usage.output_tokens),
        turns: sum(before.turns.map(u64::from), now_usage.turns.map(u64::from)).map(|t| u32::try_from(t).unwrap_or(u32::MAX)),
        cache_read_tokens: sum(before.cache_read_tokens, now_usage.cache_read_tokens),
        cache_write_tokens: sum(before.cache_write_tokens, now_usage.cache_write_tokens),
        context_tokens: now_usage.context_tokens.or(before.context_tokens),
    };
    serde_json::to_value(total).ok().or(now)
}

/// `reason`: why the run ended when the state does not say it all (`out_of_turns`, `interrupted`);
/// `None`: the state's own (`error`, `cancelled`, `limit`, none for `done`).
fn finish(
    d: &Daemon,
    id: &str,
    state: TaskState,
    final_text: Option<String>,
    error: Option<String>,
    usage: Option<Value>,
    reason: Option<EndReason>,
) {
    let reason = reason.or(EndReason::of_state(state));
    let outcome = TaskOutcome { state, final_text, error, usage };
    // How a task ended is written once: one that ended meanwhile (its message was cancelled as a
    // whole) stays as it ended, with the entry and the next move it got then.
    let open = d.db.with(|c| get_task(c, id)).ok().flatten().is_none_or(|t| crate::sessions::busy(t.state));
    if open {
        crate::sessions::journal(d, id, &outcome);
    }
    let ended = open
        && d.db.with(|c| finish_task_as(c, id, &OPEN_STATES, &outcome, reason)).unwrap_or_else(|e| {
            log::warn!("task {id}: finish: {e}");
            false
        });
    d.runner.running.lock().unwrap_or_else(PoisonError::into_inner).remove(id);
    crate::official::end_headless(d, id);
    crate::media::end(d, id);
    // Nothing it asked for happens later, and none of its requests is left waiting.
    crate::approvals::deny_for_ended(d, id, "the task ended");
    push_task(d, id);
    if !ended {
        log::warn!("task {id}: it had ended already; \"{state}\" is not stored over that");
        d.runner.wake();
        return;
    }
    log::info!("task {id}: {state}");
    // A part of a crew's message: the message goes on.
    crate::crew::advance(d, id);
    // Work in phases: the plan is checked, a phase gets its report.
    crate::phases::advance(d, id);
    d.runner.wake();
}

pub(crate) fn cancelled(d: &Daemon, id: &str) -> bool {
    d.runner.running.lock().unwrap_or_else(PoisonError::into_inner).get(id).is_some_and(|r| r.cancel.load(Ordering::SeqCst))
}

/// The run of task `id` was stopped for taking longer than `sessions.max_minutes` (`watch`).
fn timed_out(d: &Daemon, id: &str) -> bool {
    d.runner.running.lock().unwrap_or_else(PoisonError::into_inner).get(id).is_some_and(|r| r.watch.timed_out())
}

fn run_task(d: &Daemon, id: &str) {
    let task = match d.db.with(|c| get_task(c, id)) {
        Ok(Some(t)) => t,
        other => {
            // Not left `running` with nothing that runs it.
            log::warn!("task {id}: could not be read ({other:?})");
            finish(d, id, TaskState::Failed, None, Some("the task could not be read when it was started".into()), None, None);
            return;
        }
    };
    let mut ended = execute(d, &task);
    // What the task used is counted over all its runs.
    let usage = match &mut ended {
        Ended::Done { usage, .. }
        | Ended::Failed(_, usage)
        | Ended::Limited(_, usage)
        | Ended::Cancelled(usage)
        | Ended::OutOfTurns { usage, .. } => usage,
    };
    *usage = total_usage(task.usage.as_ref(), usage.take());
    // The daemon stops and takes its agents with it (`stop_all`): nobody cancelled the task, so
    // no end is written for it and nothing moves on (its crew, its phase). It stays `running`, and
    // the next start decides (`recover`): a part of a session goes on, any other is interrupted.
    if let Ended::Cancelled(usage) = &ended
        && d.server.is_stopping()
        && !cancelled(d, id)
    {
        if let Some(usage) = usage
            && let Err(e) = d.db.with(|c| set_task_usage(c, id, usage))
        {
            log::warn!("task {id}: what it used was not kept: {e}");
        }
        d.runner.running.lock().unwrap_or_else(PoisonError::into_inner).remove(id);
        crate::official::end_headless(d, id);
        log::info!("task {id}: stopped with the daemon; the next start goes on with it");
        return;
    }
    // Out of turns is not a failure yet for a part of a session: it goes on by itself.
    let mut went_on = 0;
    if let Ended::OutOfTurns { usage, .. } = &ended {
        match go_on(d, &task, usage.as_ref()) {
            GoOn::Queued => return,
            GoOn::Cancelled => ended = Ended::Cancelled(usage.clone()),
            GoOn::No(times) => went_on = times,
        }
    }
    let mut reason = None;
    let (mut state, final_text, mut error, usage) = match ended {
        Ended::Done { final_text, usage } => (TaskState::Done, final_text, None, usage),
        Ended::Failed(error, usage) => (TaskState::Failed, None, Some(error), usage),
        Ended::Limited(raw, usage) => (TaskState::Limited, None, Some(raw), usage),
        // Stopped for running too long: nobody cancelled it, and it can go on where it was.
        Ended::Cancelled(usage) if timed_out(d, id) => {
            reason = Some(EndReason::TimedOut);
            let limit = load_config(&d.paths).ok().and_then(|c| watch_limits(&c).run).unwrap_or_default();
            (TaskState::Failed, None, Some(crate::watch::timed_out_text(id, limit)), usage)
        }
        Ended::Cancelled(usage) => (TaskState::Cancelled, None, Some("cancelled".into()), usage),
        // It does not go on by itself (any more): it fails, and says how to go on.
        Ended::OutOfTurns { max, usage } => {
            reason = Some(EndReason::OutOfTurns);
            (TaskState::Failed, None, Some(out_of_turns(id, task.crew_session.is_some(), max, went_on)), usage)
        }
    };
    // A coordinator's plan that is still not valid fails its message.
    crate::crew::check_plan(d, &task, &mut state, final_text.as_deref(), &mut error);
    if let Some(e) = &error
        && state == TaskState::Failed
    {
        crate::app_calls::record_event(d, id, AgentEvent::Error { message: e.clone() });
    }
    finish(d, id, state, final_text, error, usage, reason);
}

/// What became of a run that ended out of turns.
enum GoOn {
    /// Back in the queue: the scheduler starts it again, in the same conversation.
    Queued,
    /// The user stopped it in that moment.
    Cancelled,
    /// It fails; it had gone on by itself this many times.
    No(u32),
}

/// A part of a session (a message, a step of a crew, a phase) that ran out of its turns goes back
/// in the queue to go on by itself, in the same conversation, at most `sessions.auto_continue`
/// times since the user last started it. Nothing is journalled and nothing moves on (its crew, its
/// phase): the part has not ended. A task outside a session fails as it always did.
fn go_on(d: &Daemon, task: &Task, usage: Option<&Value>) -> GoOn {
    let times = task.auto_continued;
    let allowed = load_config(&d.paths).map_or(0, |c| c.sessions.auto_continue);
    // The conversation to go on with: the run that just ended wrote it.
    let conversation = d.db.with(|c| get_task(c, &task.id)).ok().flatten().and_then(|t| t.session_id);
    if task.crew_session.is_none() || times >= allowed || conversation.is_none() {
        return GoOn::No(times);
    }
    // Under the lock a cancel takes: one that came in this moment is not lost, and none comes
    // between the check and the queue.
    let claim = d.runner.claim.lock().unwrap_or_else(PoisonError::into_inner);
    if cancelled(d, &task.id) {
        return GoOn::Cancelled;
    }
    match d.db.with(|c| continue_task_later(c, &task.id, EndReason::OutOfTurns, usage)) {
        Ok(true) => {}
        // It ended meanwhile (its message was cancelled as a whole): `finish` leaves it so.
        Ok(false) => return GoOn::Cancelled,
        Err(e) => {
            log::warn!("task {}: could not be sent back to go on: {e}", task.id);
            return GoOn::No(times);
        }
    }
    d.runner.running.lock().unwrap_or_else(PoisonError::into_inner).remove(&task.id);
    drop(claim);
    log::info!("task {}: out of turns, going on by itself ({} of {allowed})", task.id, times + 1);
    // Said in the task's own events, so whoever reads them sees why a second run follows.
    let text = format!("Out of turns: it goes on by itself in the same conversation ({} of {allowed}).", times + 1);
    crate::app_calls::record_event(d, &task.id, AgentEvent::Progress { text, done: None, total: None });
    // Whoever asked for an approval was the run that ended.
    crate::approvals::deny_for_ended(d, &task.id, "the agent's run ended");
    push_task(d, &task.id);
    d.runner.wake();
    GoOn::Queued
}

/// Why a task that ran out of its turns failed, for the user: what is done stays, how to go on,
/// and which setting gives it more. `times`: how often it had gone on by itself.
fn out_of_turns(id: &str, part_of_session: bool, max: Option<u32>, times: u32) -> String {
    if !part_of_session {
        return craftcrew_agents::adapter::turns_exceeded(max);
    }
    let each = max.map(|m| format!(" ({m})")).unwrap_or_default();
    let went_on = match times {
        0 => String::new(),
        1 => " CraftCrew let it go on by itself once, and it ran out again.".to_owned(),
        n => format!(" CraftCrew let it go on by itself {n} times, and it ran out again."),
    };
    format!(
        "The agent used up its maximum number of turns{each} before finishing.{went_on} What it did so far stays: \"Continue\" (or `craftcrew resume {id}`) \
         goes on in the same conversation. For bigger work in one go, raise `sessions.max_turns` (`craftcrew config set sessions.max_turns 120`) or \
         `sessions.auto_continue`, or ask for less in one message."
    )
}

/// What a task whose agent already got its prompt is told when it goes on (the limit passed, it
/// ran out of turns, the daemon stopped under it, the user resumed it). A part whose answer
/// CraftCrew reads is reminded how that answer ends: the conversation was cut in the middle, and
/// "a short summary" is not a plan or a report.
fn resume_prompt(task: &Task, phase_role: Option<&crate::phases::Role>) -> String {
    use craftcrew_proto::phases::{PLAN_FENCE, REPORT_FENCE};

    use crate::phases::Role;
    let crew = task.crew_role.as_deref();
    let ends = match (crew, phase_role) {
        (_, Some(Role::Plan { .. })) => {
            format!("the plan in its ```{PLAN_FENCE} block (or your questions for the user), as your instructions say")
        }
        (Some(crate::crew::COORDINATOR), _) => "the plan in one ```json block, or your answer to the user, as your instructions say".to_owned(),
        // One agent does the phase, or a crew's answer closes it: the report is theirs.
        (None | Some(crate::crew::MERGE), Some(Role::Phase)) => {
            format!("the phase's report in its ```{REPORT_FENCE} block, as you were told when it started")
        }
        _ => return RESUME_PROMPT.to_owned(),
    };
    format!("Continue where you left off. End with {ends}.")
}

enum Ended {
    Done {
        final_text: Option<String>,
        usage: Option<Value>,
    },
    Failed(String, Option<Value>),
    Limited(String, Option<Value>),
    /// With what it read so far, when the agent had started: the next message's fresh-start
    /// check goes by it.
    Cancelled(Option<Value>),
    /// The agent used up its turns (`max`, when known): what it did stays, its conversation is
    /// whole.
    OutOfTurns {
        max: Option<u32>,
        usage: Option<Value>,
    },
}

/// `path`, and where it really is when a link leads to it (`/var/…` is `/private/var/…` on macOS):
/// a permission rule is written for both, since a CLI may compare either.
/// A path that is not there yet (the tokens before the first one is made) is real as far as its
/// folders are.
fn with_real_path(path: PathBuf) -> Vec<PathBuf> {
    let real = path.ancestors().find_map(|known| {
        let rest = path.strip_prefix(known).ok()?;
        let real = known.canonicalize().ok()?;
        Some(if rest.as_os_str().is_empty() { real } else { real.join(rest) })
    });
    match real {
        Some(real) if real != path => vec![path, real],
        _ => vec![path],
    }
}

/// What no agent reaches outside the dangerous mode, as (folders, files): the tokens (the
/// narrator's key, the control tokens) and the settings, where the default permission mode is.
pub(crate) fn secrets(d: &Daemon) -> (Vec<PathBuf>, Vec<PathBuf>) {
    (with_real_path(d.paths.dir(Dir::Tokens)), with_real_path(d.paths.config_file()))
}

/// The longest the hub may take over one answer: the wait for the user's approval, then the
/// longest work a tool waits for (an export or a transcription the hub follows for `[hub]
/// job_minutes`, one wait of `media_job`, one picture of `generate_image`). A media job in the
/// background may run for `[media] job_minutes`, but no single call waits for it that long.
pub(crate) fn longest_hub_answer(config: &craftcrew_core::config::Config) -> std::time::Duration {
    let work = config.hub.job_limit().max(craftcrew_core::media::JOB_WAIT_MAX).max(crate::generate::TIMEOUT);
    std::time::Duration::from_secs(config.approval_timeout_s) + work
}

fn execute(d: &Daemon, task: &Task) -> Ended {
    let fail = |e: String| Ended::Failed(e, None);
    let Some(agent) = task.agent else { return fail("the task has no agent".into()) };
    if cancelled(d, &task.id) {
        return Ended::Cancelled(None);
    }
    // 1. Only on the subscription.
    if let Err(e) = craftcrew_agents::auth::assert_subscription(agent) {
        return fail(e);
    }
    // 2. No app is started here: the hub starts each one the first time the agent uses it, so
    // only the apps the task needs open (a headless task has its own sessions instead).
    // 3. The folder, the instructions, the MCP configuration.
    let config = match load_config(&d.paths) {
        Ok(c) => c,
        Err(e) => return fail(e.to_string()),
    };
    let workspace = d.paths.workspace().to_owned();
    let dir = task_dir(task, &workspace);
    if let Err(e) = std::fs::create_dir_all(dir.join("screenshots")) {
        return fail(format!("{}: {e}", dir.display()));
    }
    let prompts = match d.paths.ensure(Dir::Prompts) {
        Ok(p) => p,
        Err(e) => return fail(e.to_string()),
    };
    // Work in a session is bigger than a single task: its parts have their own limit.
    let max_turns = task.max_turns.unwrap_or(if task.crew_session.is_some() { config.sessions.max_turns } else { config.max_turns });
    // A crew's coordinator (and its answer) plans, with no app: instructions of its own.
    let coordinating = matches!(task.crew_role.as_deref(), Some(crate::crew::COORDINATOR | crate::crew::MERGE));
    // Work in phases: its plan is written with no app, and only the plan may ask the user.
    let phase_role = crate::phases::role(d, task);
    let text = match &phase_role {
        _ if coordinating => crate::crew::instructions(d, task),
        Some(crate::phases::Role::Plan { apps, .. }) => {
            craftcrew_core::runner::planner_instructions(task, &workspace, apps, &task.workdir.clone().unwrap_or_else(|| dir.clone()))
        }
        _ => instructions(task, &workspace, max_turns),
    };
    // A planner and a coordinator are told how much fits in one phase or step: the turns each gets.
    let mut text = text.replace("{max_turns}", &max_turns.to_string());
    if !coordinating && let Some(context) = crate::sessions::context(d, task) {
        text.push_str(&context);
    }
    let in_session = task.crew_session.is_some();
    let own_message = in_session && matches!(task.crew_role.as_deref(), None | Some(crate::crew::COORDINATOR));
    let planning = matches!(phase_role, Some(crate::phases::Role::Plan { .. }));
    // A conversation keeps the instructions it starts with for all its messages (the CLIs record
    // them), and a lane's conversation gets every kind of message: the user's own words today, a
    // step of a crew's plan or a phase tomorrow. So the instructions of a session's conversation
    // say all a message may need — how talk is told from work, how to ask before working — and
    // what holds for one message comes with that message (its note, below). A plain task has
    // nobody to answer it; the plan of work in phases has instructions of its own.
    match &phase_role {
        Some(crate::phases::Role::Plan { auto_accept, .. }) => {
            text.push_str(craftcrew_core::runner::questions_section(config.sessions.ask_first && !auto_accept, false));
            if *auto_accept {
                text.push_str(crate::phases::AUTO_ACCEPT_NOTE);
            }
        }
        _ if in_session => {
            text.push_str(craftcrew_core::runner::talk_section(coordinating));
            text.push_str(craftcrew_core::runner::questions_section(config.sessions.ask_first, coordinating));
        }
        _ => text.push_str(craftcrew_core::runner::questions_section(false, false)),
    }
    // The skills, in the folder this agent looks in by itself: `.claude/skills` for Claude Code,
    // `.agents/skills` for Codex and Gemini. Claude and Codex list them themselves (Codex is told
    // where they are); Gemini is told of each. A coordinator gets them too: it is who the user
    // talks to.
    let chosen = selected_skills(d, task, &config);
    // Who speaks its voice-overs (a coordinator and a planner have no tools for it): told with
    // the message, in its note below, since the user may change the narrator between two messages
    // of one conversation. A skill that only came along with another does not make the message
    // one with a voice-over.
    let own: Vec<_> = chosen.skills.iter().filter(|s| !chosen.added.iter().any(|(name, _)| *name == s.name)).cloned().collect();
    let narrator = if coordinating || planning { None } else { crate::narration::note_line(d, task, &own) };
    let skills = chosen.skills;
    let skills_dir = match agent {
        AgentKind::Claude => craftcrew_core::skills::SKILLS_DIR,
        AgentKind::Codex | AgentKind::Gemini => craftcrew_core::skills::AGENTS_SKILLS_DIR,
    };
    // Held until this task ends: another task of the session, given other skills in the same
    // folder, does not remove these meanwhile.
    let _skills_held = match craftcrew_core::skills::install_held(&dir, skills_dir, &skills) {
        Ok(held) => {
            let given: Vec<_> = skills.iter().filter(|s| held.copied.contains(&s.name)).cloned().collect();
            match agent {
                AgentKind::Claude => {}
                AgentKind::Codex => text.push_str(&craftcrew_core::skills::pointer_text_in(&dir, skills_dir, &given)),
                AgentKind::Gemini => text.push_str(&craftcrew_core::skills::index_text_in(&dir, skills_dir, &given)),
            }
            Some(held)
        }
        // A task works without them.
        Err(e) => {
            log::warn!("task {}: skills in {}: {e}", task.id, dir.join(skills_dir).display());
            None
        }
    };
    let system_file = prompts.join(format!("{}.system.md", task.id));
    if let Err(e) = std::fs::write(&system_file, &text) {
        return fail(format!("{}: {e}", system_file.display()));
    }
    let craftcrew = craftcrew_binary();
    // The agent's CLI waits for one answer of the hub a little longer than the hub can take.
    let tool_deadline = craftcrew_agents::adapter::tool_deadline(longest_hub_answer(&config));
    let mcp_config = match write_mcp_config(&prompts, &task.id, &craftcrew, tool_deadline) {
        Ok(p) => p,
        Err(e) => return fail(format!("MCP configuration: {e}")),
    };
    // The material: read in place (a headless task has copies in its own folder); a file's folder.
    let read_dirs = if task.headless { Vec::new() } else { craftcrew_core::runner::material_dirs(&task.folders) };
    let (secret_dirs, secret_files) = secrets(d);
    // `agy` reads its MCP servers and settings from the folder it works in.
    let protected = craftcrew_agents::permissions::Protected { read_only: &read_dirs, secret_dirs: &secret_dirs, secret_files: &secret_files };
    if agent == AgentKind::Gemini
        && let Err(e) = craftcrew_agents::gemini::write_workspace_files(&dir, &craftcrew, &task.id, task.permission, &protected, tool_deadline)
    {
        return fail(format!("Gemini's MCP configuration: {e}"));
    }
    // 4. The agent.
    // A task whose agent already got its prompt (it hit the limit, or the daemon stopped under
    // it) is told to go on; one that ended before its agent started (not signed in, the CLI
    // missing) still has its prompt to say. A continuation (`craftcrew continue`: a new task with
    // its parent's session) brings its own prompt.
    let ran_before = d.db.with(|c| list_events(c, &task.id, 0, Some(40))).is_ok_and(|events| events.iter().any(|e| e.kind == "session_started"));
    let prompt = if task.session_id.is_some() && ran_before { resume_prompt(task, phase_role.as_ref()) } else { task.prompt.clone() };
    // What holds for this message only goes under its prompt (`sessions::note`): its number, apps,
    // mode and folders, the material, what was done meanwhile, and whether it is the user's own
    // words (talk or work), talk only, or work nobody waits on. Not for a crew's retry or answer,
    // nor for the plan of work in phases: their prompts are CraftCrew's own.
    let part_of_crew = coordinating && task.batch_id.as_deref().is_some_and(|b| b != task.id);
    let note = if ran_before || part_of_crew {
        None
    } else if planning {
        // The planner's prompt is the user's request; only a template's brief is told with it.
        crate::templates::note_of(d, task, craftcrew_core::templates::NoteFor::Planner)
            .map(|note| format!("{}\n{}", craftcrew_core::runner::NOTE_HEAD, note))
    } else if let Some(note) = crate::phases::talk_note(d, task) {
        // Talk while a plan or a phase waits for the user's decision: what waits, and that
        // nothing is to be changed.
        Some(note)
    } else {
        use craftcrew_core::runner::MessageKind;
        use craftcrew_core::templates::NoteFor;
        let kind = match task.intent.as_deref() {
            Some(crate::sessions::INTENT_TALK) => MessageKind::Talk,
            _ if own_message && phase_role.is_none() => MessageKind::Own { ask: config.sessions.ask_first },
            _ => MessageKind::Work,
        };
        let apps = if coordinating { crate::crew::message_apps(d, task) } else { task.apps.clone() };
        // The template the message was sent with: where its brief is and how to use it.
        let who = if coordinating { NoteFor::Coordinator } else { NoteFor::Agent };
        let template = crate::templates::note_of(d, task, who);
        crate::sessions::note(d, task, &apps, kind, coordinating, narrator.as_deref()).map(|note| note + template.as_deref().unwrap_or_default())
    };
    let prompt = match note {
        Some(note) => craftcrew_core::runner::with_note(&prompt, &note),
        None => prompt,
    };
    let mut opts = AgentRunOptions::new(&dir, &workspace, prompt, task.permission);
    // The pictures of the message's material go with its own prompt; what is not sent is said in
    // the stream. Not again to a conversation that has them: a task that only goes on, and a
    // continuation (`craftcrew continue`), which keeps its parent's material and resumes its
    // conversation.
    let continuation = task.parent_task_id.is_some() && task.crew_session.is_none() && task.session_id.is_some();
    if !ran_before && !continuation {
        let pictures = crate::attachments::prepare(&task.folders, &dir, &task.id);
        if let Some(notice) = pictures.notice() {
            crate::app_calls::record_event(d, &task.id, AgentEvent::Error { message: notice });
        }
        opts.images = pictures.images;
    }
    opts.resume_session_id = task.session_id.clone();
    opts.max_turns = Some(max_turns);
    // The task's own choice, else `[agents.<agent>]` as it is now; nothing: no flag.
    let (model, effort) = craftcrew_core::runner::agent_choice(task, &config);
    opts.model = model;
    opts.effort = effort;
    opts.mcp_config_path = Some(mcp_config);
    opts.mcp_hub = Some(McpHub { craftcrew, task_id: task.id.clone() });
    opts.mcp_tool_deadline = tool_deadline;
    opts.append_system_prompt_file = Some(system_file);
    opts.instructions = Some(text);
    opts.isolate_mcp = config.isolate_mcp;
    opts.isolate_skills = config.isolate_skills;
    // Codex has no "only these" switch: what the user has is read now and turned off by name.
    if agent == AgentKind::Codex
        && (config.isolate_mcp || config.isolate_skills)
        && let Some(home) = std::env::home_dir()
    {
        let codex_home = craftcrew_agents::codex::codex_home(&home, std::env::var_os("CODEX_HOME").as_deref());
        let user = craftcrew_agents::codex::user_extras(&home, &codex_home);
        opts.codex_user_skills = user.skills;
        opts.codex_user_mcp_servers = user.mcp_servers;
    }
    opts.read_dirs = read_dirs;
    // Whose the agent is, for what it starts (`craftcrew` run by it says so in `hello`).
    opts.extra_env.push((craftcrew_agents::spawn::TASK_VAR.to_owned(), task.id.clone()));
    // The FFmpeg the registry found (the full build) before any other: an agent that runs `ffmpeg`
    // itself gets the one with drawtext, libass and the rest, not a smaller one earlier on `PATH`.
    opts.extra_env.push(("PATH".to_owned(), crate::deps::media_path(d).to_string_lossy().into_owned()));
    // Room in Claude Code's listing for every skill the task was given.
    opts.extra_env.extend(craftcrew_agents::env::skill_listing_budget(agent, &craftcrew_agents::env::process_env()));
    opts.secret_dirs = secret_dirs;
    opts.secret_files = secret_files;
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
    // What the agent said last, should its run end without a final text (it ended on a tool call).
    let mut said = None;
    for event in run.events.iter() {
        match &event {
            AgentEvent::Text { text } if !text.trim().is_empty() => said = Some(text.clone()),
            AgentEvent::SessionStarted { session_id } => {
                if let Err(e) = d.db.with(|c| set_task_session(c, &task.id, session_id)) {
                    log::warn!("task {}: session: {e}", task.id);
                }
            }
            AgentEvent::Usage { .. } => usage = usage_json(&event),
            AgentEvent::LimitReached { resets_at_ms, raw } => {
                let until = d.runner.limits.record(&LimitInfo { agent, resets_at_ms: *resets_at_ms, raw: raw.clone(), pattern: "agent" });
                log::warn!("{agent}: plan limit until {} (task {})", craftcrew_core::time::utc_minute(until), task.id);
            }
            _ => {}
        }
        crate::app_calls::record_event(d, &task.id, event);
    }
    let result = run.wait();
    // 5. How it ended.
    if result.cancelled || cancelled(d, &task.id) {
        return Ended::Cancelled(usage);
    }
    if let Some(limit) = result.limit {
        return Ended::Limited(limit.raw, usage);
    }
    if result.ok {
        let final_text = result.final_text.filter(|t| !t.trim().is_empty()).or(said);
        return Ended::Done { final_text, usage };
    }
    if result.out_of_turns {
        return Ended::OutOfTurns { max: Some(max_turns), usage };
    }
    let why = result
        .final_text
        .or_else(|| result.stderr_tail.iter().rev().find(|l| !l.trim().is_empty()).cloned())
        .unwrap_or_else(|| format!("the agent exited with code {}", result.exit_code.map_or_else(|| "?".into(), |c| c.to_string())));
    Ended::Failed(why, usage)
}

/// The skills `task` gets (`craftcrew_core::skills::choose`): its session's choice, or by default
/// the basics, the user's own and the ones for its apps and its words; the skills of the template
/// its message was sent with; and what those name. Not every skill: an agent reads the description
/// of each one it is given before it opens any.
pub(crate) fn selected_skills(d: &Daemon, task: &Task, config: &craftcrew_core::config::Config) -> craftcrew_core::skills::Chosen {
    let session =
        task.crew_session.as_deref().and_then(|id| d.db.with(|c| craftcrew_core::repo::get_session(c, id)).ok().flatten()).and_then(|s| s.skills);
    // A recipe's agent step names its skills as a session does.
    let session = session.or_else(|| crate::recipes::step_skills(d, task));
    // A message sent with a template gets the template's skills, whatever the session chose.
    let mut template = crate::templates::skills_of(d, task);
    // A brief with prompts for an AI tool: the skill that says how a picture is generated here,
    // and what to do when it cannot be.
    const GENERATING: &str = "image-generation";
    if crate::templates::of_task(d, task).is_some_and(|t| t.generator)
        && !template.iter().any(|s| s == GENERATING)
        && !config.skills.disabled.iter().any(|s| s == GENERATING)
    {
        template.push(GENERATING.to_owned());
    }
    // A session with a narrator has voice-overs to make.
    let wanted: Vec<String> = crate::narration::task_narrator(d, task).map(|_| "voice-over".to_owned()).into_iter().collect();
    let picked = crate::skills::pick(
        d,
        config,
        &crate::skills::Ask { session: session.as_deref(), template: &template, wanted: &wanted, apps: &task.apps, prompt: &task.prompt },
    );
    for problem in &picked.left_out {
        log::warn!("task {}: a chosen skill is left out: {problem}", task.id);
    }
    let (chosen, of) = (picked.chosen, picked.of);
    for (companion, by) in &chosen.added {
        log::info!("task {}: skill {companion} added for {by}", task.id);
    }
    let names: Vec<&str> = chosen.skills.iter().map(|s| s.name.as_str()).collect();
    log::info!(
        "task {}: {} of {} skills, {} characters of descriptions: {}",
        task.id,
        names.len(),
        of,
        craftcrew_core::skills::listing(&chosen.skills),
        names.join(", ")
    );
    chosen
}

/// `skills.list`: every skill, built-in and the user's, and whether agents get it.
pub fn skills_list(d: &Daemon) -> Result<Vec<craftcrew_proto::ipc::SkillInfo>, String> {
    let config = load_config(&d.paths).map_err(|e| e.to_string())?;
    let (skills, _) = craftcrew_core::skills::load(&d.paths.dir(Dir::Skills));
    Ok(skills
        .into_iter()
        .map(|s| craftcrew_proto::ipc::SkillInfo {
            enabled: !config.skills.disabled.contains(&s.name),
            name: s.name,
            description: s.description,
            builtin: s.builtin,
        })
        .collect())
}

/// `skills.problems`: the folders of `~/.craftcrew/skills` that were left out, each with why.
pub fn skills_problems(d: &Daemon) -> Vec<String> {
    craftcrew_core::skills::load(&d.paths.dir(Dir::Skills)).1
}

/// `craftcrew`: the daemon runs inside it, so the hub's bridge is this very binary.
fn craftcrew_binary() -> PathBuf {
    std::env::current_exe().unwrap_or_else(|_| PathBuf::from("craftcrew"))
}

/// The full id of the task `id` is a unique prefix of.
pub fn resolve(d: &Daemon, id: &str) -> Result<String, String> {
    d.db.with(|c| resolve_task_id(c, id)).map_err(|e| e.to_string())
}

/// `tasks.continue`: the same agent session goes on with `prompt`, in the same task folder, as a
/// new task (its parent is the task continued), with the parent's model and effort unless
/// `model` / `effort` choose others.
pub fn continue_task(d: &Daemon, id: &str, prompt: &str, model: Option<&str>, effort: Option<&str>) -> Result<TaskSummary, String> {
    if prompt.trim().is_empty() {
        return Err("the prompt is empty".into());
    }
    let parent = d.db.with(|c| get_task(c, id)).map_err(|e| e.to_string())?.ok_or_else(|| format!("no task \"{id}\""))?;
    if !parent.state.is_terminal() {
        return Err(format!("task {id} is still running ({}); wait for it or cancel it", parent.state));
    }
    let session =
        parent.session_id.clone().ok_or_else(|| format!("task {id} has no agent session (the agent never started), so it cannot be continued"))?;
    // A message of a session goes on in its session: as the session's next message, in the same
    // conversation, so it is in the chat and the journal, saves into the session's folders, and
    // waits its turn like any message.
    if let Some(crew_session) = &parent.crew_session {
        let params = serde_json::json!({"id": crew_session, "prompt": prompt, "reply_to": parent.id, "model": model, "effort": effort});
        let params = serde_json::from_value(params).map_err(|e| e.to_string())?;
        return crate::sessions::send(d, params).map(|sent| sent.task);
    }
    let model = model.map(str::to_owned).or_else(|| parent.model.clone());
    let effort = effort.map(str::to_owned).or_else(|| parent.effort.clone());
    if let Some(agent) = parent.agent {
        let config = load_config(&d.paths).map_err(|e| e.to_string())?;
        for w in crate::agent_models::check_choice(d, &config, agent, model.as_deref(), effort.as_deref())? {
            log::warn!("task {id}: {w}");
        }
    }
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
            set_task_options(tx, &child.id, model.as_deref(), effort.as_deref(), parent.max_turns)?;
            if !parent.folders.is_empty() {
                set_task_folders(tx, &child.id, &parent.folders)?;
            }
            get_task(tx, &child.id)?.ok_or_else(|| craftcrew_core::db::DbError::TaskNotFound(child.id.clone()))
        })
        .map_err(|e| e.to_string())?;
    log::info!("task {}: continues task {} (session {session})", child.id, parent.id);
    d.server.push(&Push::Task(summary(&child)));
    d.runner.wake();
    Ok(summary(&child))
}

/// `tasks.cancel`: a waiting task ends at once, a running one stops its agent (and every approval
/// it waits for is refused). A crew's coordinator: its whole message (`crew::cancel_message`).
pub fn cancel(d: &Daemon, id: &str) -> Result<TaskSummary, String> {
    let task = d.db.with(|c| get_task(c, id)).map_err(|e| e.to_string())?.ok_or_else(|| format!("no task \"{id}\""))?;
    if task.crew_role.as_deref() == Some(crate::crew::COORDINATOR) && crate::crew::cancel_message(d, &task)? {
        let now = d.db.with(|c| get_task(c, id)).map_err(|e| e.to_string())?.ok_or_else(|| format!("no task \"{id}\""))?;
        return Ok(summary(&now));
    }
    cancel_one(d, id)
}

/// [`cancel`] of one task.
pub(crate) fn cancel_one(d: &Daemon, id: &str) -> Result<TaskSummary, String> {
    let task = d.db.with(|c| get_task(c, id)).map_err(|e| e.to_string())?.ok_or_else(|| format!("no task \"{id}\""))?;
    if task.state.is_terminal() && task.state != TaskState::Limited {
        return Err(format!("task {id} has already ended ({})", task.state));
    }
    let running = {
        // With the scheduler kept from taking it meanwhile: a task that runs is stopped, one that
        // does not is ended here and never starts.
        let _claim = d.runner.claim.lock().unwrap_or_else(PoisonError::into_inner);
        let flagged = flag_cancel(d, id);
        // Kept with the task at once: a daemon that goes down before its agent has stopped ends
        // it as cancelled at the next start (`recover`) instead of sending it on.
        if flagged && let Err(e) = d.db.with(|c| mark_cancelling(c, id)) {
            log::warn!("task {id}: the cancel was not kept: {e}");
        }
        if !flagged {
            let outcome = TaskOutcome { state: TaskState::Cancelled, final_text: None, error: Some("cancelled".into()), usage: task.usage };
            crate::sessions::journal(d, id, &outcome);
            if !d.db.with(|c| finish_task(c, id, &outcome)).map_err(|e| e.to_string())? {
                let now = d.db.with(|c| get_task(c, id)).ok().flatten().map_or(task.state, |t| t.state);
                return Err(format!("task {id} has already ended ({now})"));
            }
        }
        flagged
    };
    crate::approvals::deny_for_ended(d, id, "the task was cancelled");
    if !running {
        // A task whose agent does not run here may still have a media server (`craftcrew mcp`).
        crate::media::end(d, id);
        push_task(d, id);
        crate::crew::advance(d, id);
        crate::phases::advance(d, id);
    }
    log::info!("task {id}: cancelling");
    let now = d.db.with(|c| get_task(c, id)).map_err(|e| e.to_string())?.ok_or_else(|| format!("no task \"{id}\""))?;
    Ok(summary(&now))
}

/// Tell the agent of task `id` to stop, if it runs here (its thread ends it as cancelled).
pub(crate) fn flag_cancel(d: &Daemon, id: &str) -> bool {
    let mut map = d.runner.running.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(r) = map.get_mut(id) else { return false };
    r.cancel.store(true, Ordering::SeqCst);
    if let Some(c) = &r.canceller {
        c.cancel();
    }
    true
}

/// `tasks.cancel_all`: every task that has not ended. A crew's message is cancelled as a whole,
/// through its coordinator: its steps cancelled one by one would have the crew write an answer
/// over them. One task that cannot be cancelled does not keep the others running.
pub fn cancel_all(d: &Daemon) -> Result<Vec<TaskSummary>, String> {
    let mut open = Vec::new();
    for state in [TaskState::Queued, TaskState::Limited, TaskState::Running, TaskState::WaitingApproval] {
        open.extend(agent_tasks(d, state));
    }
    let mut messages = std::collections::BTreeSet::new();
    for t in open.iter().filter(|t| t.crew_role.is_some()) {
        let Some(batch) = t.batch_id.as_deref() else { continue };
        if !messages.insert(batch.to_owned()) {
            continue;
        }
        match d.db.with(|c| get_task(c, batch)) {
            Ok(Some(coordinator)) => {
                if let Err(e) = crate::crew::cancel_message(d, &coordinator) {
                    log::warn!("cancel all: message {batch}: {e}");
                }
            }
            other => log::warn!("cancel all: message {batch}: its coordinator could not be read ({other:?})"),
        }
    }
    let mut out = Vec::new();
    for t in &open {
        let Ok(Some(now)) = d.db.with(|c| get_task(c, &t.id)) else { continue };
        // What its message's cancelling did not end or stop already.
        let cancelled = if crate::sessions::busy(now.state) && !cancelled(d, &t.id) { cancel(d, &t.id) } else { Ok(summary(&now)) };
        match cancelled {
            Ok(s) => out.push(s),
            Err(e) => {
                // Ended in between, most likely; it is in the answer as it is now.
                log::info!("cancel all: task {}: {e}", t.id);
                out.extend(d.db.with(|c| get_task(c, &t.id)).ok().flatten().map(|now| summary(&now)));
            }
        }
    }
    Ok(out)
}

/// What works now, for `shutdown {if_idle}`: the agent tasks that are queued, running or waiting
/// for an approval, and the recipe runs in those states. `stopping` says that there are none.
pub fn working(d: &Daemon) -> craftcrew_proto::ipc::ShutdownReply {
    let mut running = Vec::new();
    let mut recipes = Vec::new();
    for state in [TaskState::Running, TaskState::WaitingApproval, TaskState::Queued] {
        running.extend(agent_tasks(d, state).iter().map(summary));
        recipes.extend(d.db.with(|c| craftcrew_core::repo::runs_in(c, state)).unwrap_or_default().into_iter().map(|r| r.summary.id));
    }
    craftcrew_proto::ipc::ShutdownReply { stopping: running.is_empty() && recipes.is_empty(), running, recipes }
}

/// `tasks.resume`: back in the queue, to resume its session. A message of a session goes back
/// only while the session works on nothing else: its conversations go one message at a time. What
/// had moved on when the task ended goes back with it: a crew's message is open again from its
/// step (`crew::reopen`), work in phases is planning or working again (`phases::resumed`). A task
/// whose message cannot go on any more is refused, and the error names what does it instead.
pub fn resume(d: &Daemon, id: &str) -> Result<TaskSummary, String> {
    let read = || d.db.with(|c| get_task(c, id)).map_err(|e| e.to_string())?.ok_or_else(|| format!("no task \"{id}\""));
    let lock = read()?.crew_session.as_deref().map(|session| d.session_lock(session));
    let _guard = lock.as_ref().map(|l| l.lock().unwrap_or_else(PoisonError::into_inner));
    let task = read()?;
    let refused = |state: TaskState| format!("task {id} is {state}; only an interrupted, cancelled or limited task can be resumed");
    if !matches!(task.state, TaskState::Failed | TaskState::Cancelled | TaskState::Limited) {
        return Err(refused(task.state));
    }
    if task.session_id.is_none() {
        return Err(format!("task {id} has no agent session to resume"));
    }
    if let Some(session) = &task.crew_session {
        let tasks = d.db.with(|c| session_tasks(c, session)).map_err(|e| e.to_string())?;
        if let Some(other) = tasks.iter().find(|t| t.id != task.id && crate::sessions::busy(t.state)) {
            return Err(format!(
                "the session is still working on a message (task {}, {}); wait for it or cancel it, then resume task {id}",
                other.id,
                other.state.label()
            ));
        }
    }
    // A part of a message that has moved on since: the message goes back to where this task's end
    // took it from (a crew's step, a plan, a phase), or the resume is refused with what works.
    let mut reopened = false;
    if let Some(session) = &task.crew_session {
        let tasks = d.db.with(|c| session_tasks(c, session)).map_err(|e| e.to_string())?;
        crate::crew::can_reopen(&tasks, &task)?;
        crate::phases::resumed(d, &task)?;
        reopened = true;
    }
    let requeued = if task.crew_role.as_deref() == Some(crate::crew::STEP) {
        crate::crew::reopen(d, &task)
    } else {
        d.db.with(|c| requeue_task(c, id)).map_err(|e| e.to_string())
    };
    if !matches!(requeued, Ok(true)) {
        // The task stays ended: its work in phases is told so again.
        if reopened {
            crate::phases::advance_in_session(d, id);
        }
        return Err(requeued.err().unwrap_or_else(|| refused(read().map_or(task.state, |t| t.state))));
    }
    crate::crew::resumed(d, &task);
    push_task(d, id);
    d.runner.wake();
    Ok(summary(&read()?))
}

/// The daemon is stopping: its agents stop too. Their tasks are not ended (`run_task`): they stay
/// `running` for the next start (`recover`).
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_usage_kept_for_a_task() {
        let usage = |cache_read_tokens, cache_write_tokens, context_tokens| AgentEvent::Usage {
            input_tokens: Some(25_633),
            output_tokens: Some(56),
            turns: Some(1),
            cache_read_tokens,
            cache_write_tokens,
            context_tokens,
        };
        assert_eq!(
            usage_json(&usage(Some(10_469), Some(15_162), Some(25_633))),
            Some(json!({"input_tokens": 25_633, "output_tokens": 56, "turns": 1,
                "cache_read_tokens": 10_469, "cache_write_tokens": 15_162, "context_tokens": 25_633}))
        );
        // Codex: the cache, no context; an agent that says nothing of the cache: as before.
        assert_eq!(
            usage_json(&usage(Some(12_288), Some(0), None)),
            Some(json!({"input_tokens": 25_633, "output_tokens": 56, "turns": 1, "cache_read_tokens": 12_288, "cache_write_tokens": 0}))
        );
        assert_eq!(usage_json(&usage(None, None, None)), Some(json!({"input_tokens": 25_633, "output_tokens": 56, "turns": 1})));
        assert_eq!(usage_json(&AgentEvent::Text { text: "x".into() }), None);
    }

    #[test]
    fn what_a_task_used_is_counted_over_its_runs() {
        let first = json!({"input_tokens": 1000, "output_tokens": 50, "turns": 80, "cache_read_tokens": 900, "context_tokens": 700});
        let second = json!({"input_tokens": 300, "output_tokens": 20, "turns": 12, "context_tokens": 950});
        assert_eq!(
            total_usage(Some(&first), Some(second.clone())),
            Some(json!({"input_tokens": 1300, "output_tokens": 70, "turns": 92, "cache_read_tokens": 900, "context_tokens": 950}))
        );
        // A first run, and a run that reported nothing (Codex stopped at its turns).
        assert_eq!(total_usage(None, Some(second.clone())), Some(second));
        assert_eq!(total_usage(Some(&first), None), Some(first));
        assert_eq!(total_usage(None, None), None);
    }

    #[test]
    fn out_of_turns_says_how_to_go_on() {
        // Outside a session: the adapter's own words, as before.
        assert_eq!(out_of_turns("abc123", false, Some(40), 0), craftcrew_agents::adapter::turns_exceeded(Some(40)));
        let once = out_of_turns("abc123", true, Some(80), 0);
        assert!(once.starts_with("The agent used up its maximum number of turns (80) before finishing. What it did so far stays"), "{once}");
        assert!(
            once.contains("`craftcrew resume abc123`") && once.contains("`sessions.max_turns`") && once.contains("`sessions.auto_continue`"),
            "{once}"
        );
        assert!(out_of_turns("abc123", true, Some(80), 1).contains("let it go on by itself once, and it ran out again."));
        assert!(out_of_turns("abc123", true, None, 2).contains("number of turns before finishing. CraftCrew let it go on by itself 2 times"));
    }
}
