//! Work in phases ("Plan first"): a big request of a session done phase by phase, each waiting
//! for the user.
//!
//! 1. `sessions.send {plan_first}` makes a project (`projects`, migration 17) and its plan task: a
//!    message with no app (permission `read`, the hub gives it no app's tools) and the planner's
//!    instructions (`prompts/planner.md`). Its answer ends with a ```craftcrew-plan block
//!    ([`craftcrew_proto::phases`]); CraftCrew saves it as `plan.md` in the session's folder. The
//!    planner may ask a quick quiz first (not with Auto-accept): the session's next message answers
//!    it, in the plan's conversation.
//! 2. The plan is read and checked when its task ends ([`advance`]); one that is not valid is sent
//!    back once ("The plan was not valid: …"), a second fails the project. A valid one waits for
//!    the user (`plan_review`): `phases.decide {target: "plan"}` approves it (phase 1 starts),
//!    improves it (a new version, in the plan's conversation) or declines it (`plan.md` goes to
//!    `_declined/plan-v<K>.md`; the project ends).
//! 3. Each phase is a message of its own (`prompts/phase.md`: the plan, the phase, the reports of
//!    the approved phases it builds on, the locked files), by default in a fresh conversation
//!    (`sessions.phase_fresh`): in a session with one agent, that agent; with an agent per app, the
//!    lane of its one app, or a crew (`crate::crew`) for several. Its apps are the phase's
//!    (`apps` of the plan; none: the message's).
//! 4. When the phase's message ends, its ```craftcrew-phase report (none: one that says the agent
//!    did not report) is written to `phases/NN-<id>/report-v<K>.md`, with a note for every locked
//!    file that changed; the phase waits for the user (`review`; a task that failed or was
//!    cancelled: `failed`). Approve locks it (the SHA-256 of every file of its run), Improve runs it
//!    again with the user's comment (the next version folders: `<app>/v<K+1>/`), Decline moves its
//!    version folders to `_declined/<app>/v<K>/` (nothing is deleted; the numbers stay taken).
//!    The next phase starts with `phases.start_next`.
//! 5. While a project is open, the session's plain messages are refused; `phases.cancel` closes it.
//!    Every plan and phase run has its entry in `crew.md` (`## Phase 02 voice (v1) · …`), and so has
//!    every decision.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};
use std::sync::{MutexGuard, PoisonError};

use craftcrew_core::config::{Config, load_config};
use craftcrew_core::permissions::resolve_permission;
use craftcrew_core::repo::{
    PhaseRow, Project, Session, Task, get_task, insert_project, latest_project, list_phases, session_tasks, set_phases, update_phase, update_project,
};
use craftcrew_proto::ipc::{PhaseInfo, ProjectInfo};
use craftcrew_proto::phases::{
    PLAN_FENCE, PhaseReport, PhaseSpec, Plan, REPORT_FENCE, needs_of, parse_plan, parse_report, plain_text_plan, validate_plan,
};
use craftcrew_proto::{AgentKind, CraftApp, PermissionMode, PermissionSource, PhaseDecision, PhaseState, ProjectState, SessionMode, TaskState};
use serde::{Deserialize, Serialize};

use crate::Daemon;
use crate::sessions::{CrewPart, FRESH_PHASE, Lane, NewMessage, busy, insert_message, message_number, session};

/// The plan, in the session's folder.
pub const PLAN_FILE: &str = "plan.md";
/// The phases' reports, in the session's folder: `phases/NN-<id>/report-v<K>.md`.
pub const PHASES_DIR: &str = "phases";
/// The report of a phase whose agent wrote none.
pub const NO_REPORT: &str = "The agent did not report";
/// The note in a report for a file of an approved phase that changed.
pub const LOCKED_CHANGED: &str = "Locked file changed";
/// The locked files a phase's prompt lists, at most.
const LOCKED_LISTED: usize = 60;
/// The files of one run that are locked, at most.
const LOCK_MAX: usize = 2000;
/// How deep the files of a version folder are looked for.
const WALK_DEPTH: usize = 8;
/// The characters of an answer without a report kept as its summary.
const SUMMARY_MAX: usize = 600;

/// When a phase's report is written: by its agent at the end, or by a crew's answer.
const REPORT_AT_THE_END: &str = "End your answer with a short summary for the user and then one block, nothing after it.";
const REPORT_IN_THE_ANSWER: &str = "First plan the steps as your instructions say (one ```json block). The answer you write when the steps \
                                    have ended ends with a short summary for the user and then this block, nothing after it.";

/// The journal's word for an approval by Auto-accept.
const AUTO_APPROVED: &str = "approved automatically (Auto-accept)";

/// Added to the planner's instructions with Auto-accept.
pub const AUTO_ACCEPT_NOTE: &str = "
## Auto-accept

The user turned Auto-accept on: the plan runs without anyone reviewing it first. Do not ask
questions; decide yourself and write your assumptions in plan.md (`assumptions` of the block).
";

/// What the phases need of the message that made the project (`projects.brief_json`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Brief {
    /// The apps the plan may use: the message's, or every installed one.
    apps: Vec<CraftApp>,
    agent: AgentKind,
    #[serde(default)]
    permission: Option<PermissionMode>,
    #[serde(default)]
    model: Option<String>,
    #[serde(default)]
    effort: Option<String>,
    #[serde(default)]
    max_turns: Option<u32>,
    #[serde(default)]
    folders: Vec<PathBuf>,
}

/// A message with `plan_first` (`sessions.send`), checked.
pub(crate) struct Start<'a> {
    pub s: &'a Session,
    pub earlier: &'a [Task],
    pub agent: AgentKind,
    pub apps: Vec<CraftApp>,
    pub prompt: String,
    pub permission: Option<PermissionMode>,
    pub model: Option<String>,
    pub effort: Option<String>,
    pub max_turns: Option<u32>,
    pub folders: Vec<PathBuf>,
    pub parent: Option<String>,
    pub auto_accept: bool,
    pub auto_next: bool,
}

/// What a task of a session working in phases does (its instructions follow).
pub(crate) enum Role {
    /// Writes the plan, with no app; it may ask the user only without Auto-accept.
    Plan { auto_accept: bool, apps: Vec<CraftApp> },
    /// Works on a phase: it may not ask.
    Phase,
}

/// The target of `phases.decide`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Plan,
    Phase(u32),
}

impl Target {
    /// `"plan"`, a phase's number (`3` or `"3"`).
    pub fn from_value(v: &serde_json::Value) -> Result<Self, String> {
        let bad = || format!("`target` is \"plan\" or a phase's number, not {v}");
        match v {
            serde_json::Value::String(s) if s.trim().eq_ignore_ascii_case("plan") => Ok(Self::Plan),
            serde_json::Value::String(s) => s.trim().parse().map(Self::Phase).map_err(|_| bad()),
            serde_json::Value::Number(n) => n.as_u64().and_then(|n| u32::try_from(n).ok()).map(Self::Phase).ok_or_else(bad),
            _ => Err(bad()),
        }
    }
}

fn lock(d: &Daemon) -> MutexGuard<'_, ()> {
    d.phases_lock.lock().unwrap_or_else(PoisonError::into_inner)
}

fn db<T>(r: Result<T, craftcrew_core::db::DbError>) -> Result<T, String> {
    r.map_err(|e| e.to_string())
}

fn brief_of(p: &Project) -> Result<Brief, String> {
    serde_json::from_str(p.brief_json.as_deref().unwrap_or_default()).map_err(|e| format!("project {}: its brief: {e}", p.id))
}

fn plan_of(p: &Project) -> Result<Plan, String> {
    serde_json::from_str(p.plan_json.as_deref().ok_or_else(|| format!("project {} has no plan yet", p.id))?).map_err(|e| e.to_string())
}

fn report_of(row: &PhaseRow) -> Option<PhaseReport> {
    serde_json::from_str(row.report_json.as_deref()?).ok()
}

fn locked_of(row: &PhaseRow) -> BTreeMap<String, String> {
    row.locked_json.as_deref().and_then(|j| serde_json::from_str(j).ok()).unwrap_or_default()
}

fn index(n: u32) -> usize {
    usize::try_from(n).unwrap_or(usize::MAX).saturating_sub(1)
}

/// `Phase 02 voice (v1)`: a phase's run in the journal.
fn label(n: u32, id: &str, iteration: u32) -> String {
    format!("Phase {n:02} {id} (v{iteration})")
}

/// `phases/02-voice`.
fn phase_dir(n: u32, id: &str) -> String {
    format!("{PHASES_DIR}/{n:02}-{id}")
}

/// The session's newest project, while it is not over.
pub(crate) fn open_project(d: &Daemon, session_id: &str) -> Option<Project> {
    d.db.with(|c| latest_project(c, session_id)).ok().flatten().filter(|p| p.state.is_open())
}

/// Its plan's task ended with questions for the user (and may: no Auto-accept): the session's
/// next message answers them.
pub(crate) fn asking(d: &Daemon, p: &Project) -> bool {
    if p.state != ProjectState::Planning || p.auto_accept {
        return false;
    }
    let Some(task) = p.task_id.as_deref().and_then(|id| d.db.with(|c| get_task(c, id)).ok().flatten()) else { return false };
    task.state == TaskState::Done && task.final_text.as_deref().and_then(craftcrew_proto::questions::parse).is_some()
}

/// What `task` does in its session's work in phases, if the session has one going: while the
/// project plans, every task of the session is its plan's; while it runs, a phase's.
pub(crate) fn role(d: &Daemon, task: &Task) -> Option<Role> {
    let p = open_project(d, task.crew_session.as_deref()?)?;
    match p.state {
        ProjectState::Planning => Some(Role::Plan { auto_accept: p.auto_accept, apps: brief_of(&p).map(|b| b.apps).unwrap_or_default() }),
        ProjectState::Running => Some(Role::Phase),
        _ => None,
    }
}

/// The name of the journal entry of a task of the session now: the plan's (`Plan (v1)`) or the
/// running phase's (`Phase 02 voice (v1)`); `None`: a plain message.
pub(crate) fn journal_label(d: &Daemon, session_id: &str) -> Option<String> {
    let p = open_project(d, session_id)?;
    match p.state {
        ProjectState::Planning => Some(format!("Plan (v{})", p.plan_version)),
        ProjectState::Running => {
            let rows = d.db.with(|c| list_phases(c, &p.id)).ok()?;
            let row = rows.iter().find(|r| r.state == PhaseState::Running)?;
            Some(label(row.n, &row.phase_id, row.iteration))
        }
        _ => None,
    }
}

/// Added to the answer's prompt of a crew that does a phase: it ends with the report.
pub(crate) fn merge_note(d: &Daemon, session_id: &str) -> Option<String> {
    let p = open_project(d, session_id)?;
    (p.state == ProjectState::Running).then(|| {
        format!(
            "\n\nThis message is a phase of work in phases. After the answer, end with the phase's report as one ```{REPORT_FENCE} block, \
             exactly as the phase's instructions said (summary, done, not_done, files, previews, notes), nothing after it."
        )
    })
}

/// A phase that waits for the user's decision (a stale one only waits to run again).
fn waits_for_user(state: PhaseState) -> bool {
    matches!(state, PhaseState::Review | PhaseState::Failed | PhaseState::Declined)
}

/// The phase that may run next: none while one runs or waits for the user; else the first, in the
/// plan's order, that has to run (again) and whose phases it builds on are all approved.
fn next_runnable(plan: &Plan, rows: &[PhaseRow]) -> Option<u32> {
    if rows.iter().any(|r| r.state == PhaseState::Running || waits_for_user(r.state)) {
        return None;
    }
    let approved = |id: &str| rows.iter().any(|r| r.phase_id == id && r.state == PhaseState::Approved);
    rows.iter()
        .filter(|r| matches!(r.state, PhaseState::Pending | PhaseState::Stale))
        .find(|r| needs_of(plan, &r.phase_id).iter().all(|need| approved(need)))
        .map(|r| r.n)
}

/// Why the session refuses a plain message while `p` is open.
pub(crate) fn busy_message(d: &Daemon, p: &Project) -> String {
    let rows = d.db.with(|c| list_phases(c, &p.id)).unwrap_or_default();
    let current = rows.iter().find(|r| waits_for_user(r.state));
    match p.state {
        ProjectState::Planning => "the session is working in phases and its plan is being written; wait for it, or cancel the project".into(),
        ProjectState::PlanReview => "the session is working in phases; approve, improve or decline the plan, or cancel the project".into(),
        ProjectState::Running => {
            let n = rows.iter().find(|r| r.state == PhaseState::Running).map_or(0, |r| r.n);
            format!("the session is working in phases (phase {n} is running); wait for it, or cancel the project")
        }
        _ => match (current, plan_of(p).ok().and_then(|plan| next_runnable(&plan, &rows))) {
            (Some(r), _) => format!("the session is working in phases; approve, improve or decline phase {}, or cancel the project", r.n),
            (None, Some(next)) => format!("the session is working in phases; start phase {next} (`phases.start_next`), or cancel the project"),
            (None, None) => "the session is working in phases; cancel the project".into(),
        },
    }
}

/// `plan.md` and `phases/` of an earlier project go aside (`plan-<id>.md`, `phases-<id>/`), so the
/// new one starts clean and nothing is lost.
fn put_aside(d: &Daemon, s: &Session) {
    let previous = d.db.with(|c| latest_project(c, &s.id)).ok().flatten().map_or_else(|| "before".to_owned(), |p| p.id);
    for (name, aside) in [(PLAN_FILE.to_owned(), format!("plan-{previous}.md")), (PHASES_DIR.to_owned(), format!("{PHASES_DIR}-{previous}"))] {
        let from = s.workdir.join(&name);
        if from.exists() {
            let to = free_name(&s.workdir.join(aside));
            match std::fs::rename(&from, &to) {
                Ok(()) => log::info!("session {}: {} → {}", s.id, from.display(), to.display()),
                Err(e) => log::warn!("session {}: {}: {e}", s.id, from.display()),
            }
        }
    }
}

/// `path`, or `path-2`, `path-3`… when it is taken.
fn free_name(path: &Path) -> PathBuf {
    let mut out = path.to_path_buf();
    let mut k = 2;
    while out.exists() {
        let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let name = match path.extension() {
            Some(ext) => format!("{stem}-{k}.{}", ext.to_string_lossy()),
            None => format!("{stem}-{k}"),
        };
        out = path.with_file_name(name);
        k += 1;
    }
    out
}

/// `sessions.send {plan_first}`: a new project and its plan's task (no app, permission `read`).
pub(crate) fn start(d: &Daemon, config: &Config, st: Start<'_>) -> Result<Task, String> {
    let _guard = lock(d);
    put_aside(d, st.s);
    let brief = Brief {
        apps: st.apps.clone(),
        agent: st.agent,
        permission: st.permission,
        model: st.model.clone(),
        effort: st.effort.clone(),
        max_turns: st.max_turns,
        folders: st.folders.clone(),
    };
    let json = serde_json::to_string(&brief).map_err(|e| e.to_string())?;
    // The project is planning before its task exists, so the task gets the planner's instructions.
    let mut project = db(d.db.with(|c| insert_project(c, &st.s.id, st.auto_accept, st.auto_next, &json)))?;
    let task = insert_message(
        d,
        config,
        NewMessage {
            s: st.s,
            earlier: st.earlier,
            agent: st.agent,
            apps: Vec::new(),
            prompt: st.prompt,
            lane: Lane::Exact(None),
            fresh: None,
            permission: PermissionMode::Read,
            source: PermissionSource::Explicit.as_str().to_owned(),
            model: st.model,
            effort: st.effort,
            max_turns: st.max_turns,
            folders: st.folders,
            crew: None,
            parent: st.parent,
        },
    )?;
    project.task_id = Some(task.id.clone());
    db(d.db.with(|c| update_project(c, &project)))?;
    log::info!("session {}: work in phases {} — the plan: task {}", st.s.id, project.id, task.id);
    crate::sessions::push(d, &st.s.id);
    Ok(task)
}

/// The user's answers to the planner's questions: the plan goes on in its conversation.
pub(crate) fn answer_questions(d: &Daemon, config: &Config, s: &Session, earlier: &[Task], p: &Project, prompt: &str) -> Result<Task, String> {
    let _guard = lock(d);
    let mut p = p.clone();
    let asked = p.task_id.as_deref().and_then(|id| d.db.with(|c| get_task(c, id)).ok().flatten()).ok_or("the plan has no task")?;
    let task = plan_task(d, config, s, earlier, &asked, prompt.to_owned())?;
    p.task_id = Some(task.id.clone());
    db(d.db.with(|c| update_project(c, &p)))?;
    log::info!("session {}: the answers to the plan's questions → task {}", s.id, task.id);
    Ok(task)
}

/// A next task of the plan, in the conversation of `before` (its retry, an answer, an Improve).
fn plan_task(d: &Daemon, config: &Config, s: &Session, earlier: &[Task], before: &Task, prompt: String) -> Result<Task, String> {
    insert_message(
        d,
        config,
        NewMessage {
            s,
            earlier,
            agent: before.agent.unwrap_or(AgentKind::Claude),
            apps: Vec::new(),
            prompt,
            lane: Lane::Exact(before.session_id.clone()),
            fresh: None,
            permission: PermissionMode::Read,
            source: PermissionSource::Explicit.as_str().to_owned(),
            model: before.model.clone(),
            effort: before.effort.clone(),
            max_turns: before.max_turns,
            folders: before.folders.clone(),
            crew: None,
            parent: earlier.last().map(|t| t.id.clone()),
        },
    )
}

/// A task of a session ended: its work in phases takes the next move — the plan checked (or sent
/// back once), a phase's report written.
pub(crate) fn advance(d: &Daemon, task_id: &str) {
    let Ok(Some(task)) = d.db.with(|c| get_task(c, task_id)) else { return };
    let Some(session_id) = task.crew_session.clone() else { return };
    // A limited task goes on by itself.
    if busy(task.state) {
        return;
    }
    let _guard = lock(d);
    let Some(mut project) = open_project(d, &session_id) else { return };
    let result = match project.state {
        ProjectState::Planning => plan_ended(d, &mut project, &task),
        ProjectState::Running => phase_ended(d, &mut project),
        _ => Ok(()),
    };
    if let Err(e) = result {
        log::warn!("session {session_id}: work in phases {}: {e}", project.id);
    }
    crate::sessions::push(d, &session_id);
}

fn plan_ended(d: &Daemon, p: &mut Project, task: &Task) -> Result<(), String> {
    // An older task of the plan (its latest is another one).
    if p.task_id.as_deref().is_some_and(|id| id != task.id) {
        return Ok(());
    }
    match task.state {
        TaskState::Done => {}
        TaskState::Cancelled => {
            p.state = ProjectState::Cancelled;
            p.error = Some("The plan was cancelled.".into());
            return db(d.db.with(|c| update_project(c, p)));
        }
        _ => {
            p.state = ProjectState::Failed;
            p.error = Some(format!("The plan could not be made: {}", task.error.as_deref().unwrap_or("its task failed")));
            return db(d.db.with(|c| update_project(c, p)));
        }
    }
    let text = task.final_text.clone().unwrap_or_default();
    if asking(d, p) {
        log::info!("session {}: the plan asks the user first", p.session_id);
        return Ok(());
    }
    let brief = brief_of(p)?;
    let checked = parse_plan(&text).and_then(|plan| validate_plan(&plan, &brief.apps).map(|()| plan));
    match checked {
        Ok(plan) => {
            let s = session(d, &p.session_id)?;
            write_plan(&s.workdir, &text, &plan)?;
            p.plan_json = Some(serde_json::to_string(&plan).map_err(|e| e.to_string())?);
            // With Auto-accept it goes straight on: a reader never sees a plan waiting that is not.
            if !p.auto_accept {
                p.state = ProjectState::PlanReview;
            }
            p.plan_tries = 0;
            p.error = None;
            let ids: Vec<String> = plan.phases.iter().map(|ph| ph.id.clone()).collect();
            db(d.db.transaction(|tx| {
                set_phases(tx, &p.id, &ids)?;
                update_project(tx, p)
            }))?;
            if !p.auto_accept {
                log::info!("session {}: the plan has {} phases; it waits for the user", p.session_id, ids.len());
                return Ok(());
            }
            // Auto-accept: approved as by the user, so its first phase starts.
            log::info!("session {}: the plan has {} phases; approved automatically", p.session_id, ids.len());
            journal_decision(&s, p.task_id.as_deref(), &format!("Plan (v{})", p.plan_version), AUTO_APPROVED, None, &[]);
            let config = load_config(&d.paths).map_err(|e| e.to_string())?;
            run_phase(d, &config, &s, p, 1, None)
        }
        Err(why) if p.plan_tries == 0 => {
            log::info!("session {}: the plan is not valid ({why}); asking once more", p.session_id);
            let config = load_config(&d.paths).map_err(|e| e.to_string())?;
            let s = session(d, &p.session_id)?;
            let earlier = db(d.db.with(|c| session_tasks(c, &s.id)))?;
            let prompt = format!("The plan was not valid: {why}. Answer with the corrected block only.");
            p.plan_tries = 1;
            let retry = plan_task(d, &config, &s, &earlier, task, prompt)?;
            p.task_id = Some(retry.id);
            db(d.db.with(|c| update_project(c, p)))
        }
        Err(why) => {
            log::warn!("session {}: the plan is still not valid: {why}", p.session_id);
            p.state = ProjectState::Failed;
            p.error = Some(format!("The plan was not valid twice, so nothing was done: {why}"));
            p.stopped_reason = p.error.clone();
            db(d.db.with(|c| update_project(c, p)))
        }
    }
}

/// `plan.md`: the agent's answer, or (an answer that was only the block) the plan for people with
/// the block.
fn write_plan(folder: &Path, answer: &str, plan: &Plan) -> Result<(), String> {
    let prose = answer.rfind(&format!("```{PLAN_FENCE}")).and_then(|i| answer.get(..i)).unwrap_or_default().trim();
    let text = if prose.is_empty() {
        let json = serde_json::to_string_pretty(plan).map_err(|e| e.to_string())?;
        format!("# Plan\n\n{}\n```{PLAN_FENCE}\n{json}\n```\n", plain_text_plan(plan))
    } else {
        format!("{}\n", answer.trim_end())
    };
    std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let file = folder.join(PLAN_FILE);
    std::fs::write(&file, text).map_err(|e| format!("{}: {e}", file.display()))
}

fn phase_ended(d: &Daemon, p: &mut Project) -> Result<(), String> {
    let rows = db(d.db.with(|c| list_phases(c, &p.id)))?;
    let Some(mut row) = rows.iter().find(|r| r.state == PhaseState::Running).cloned() else { return Ok(()) };
    let Some(key) = row.task_id.clone() else { return Ok(()) };
    let s = session(d, &p.session_id)?;
    let tasks = db(d.db.with(|c| session_tasks(c, &s.id)))?;
    // The phase's message: its task, or a crew's coordinator and every part of it.
    let message: Vec<Task> = tasks.iter().filter(|t| t.id == key || t.batch_id.as_deref() == Some(key.as_str())).cloned().collect();
    if message.is_empty() || message.iter().any(|t| busy(t.state)) || crate::crew::open_message(&message).is_some() {
        return Ok(());
    }
    let Some(lead) = message.iter().find(|t| t.id == key) else { return Ok(()) };
    // A crew's answer is its merge; otherwise the task itself.
    let answer = message.iter().rev().find(|t| t.crew_role.as_deref() == Some(crate::crew::MERGE)).unwrap_or(lead);
    let text = answer.final_text.clone().unwrap_or_default();
    // What stops an automatic run (Auto-accept) at this phase.
    let mut stop = None;
    let mut report = if answer.state == TaskState::Done {
        if let Some(q) = craftcrew_proto::questions::parse(&text) {
            let first = q.questions.first().map_or("", |x| x.question.as_str());
            stop = Some(format!("phase {} ({}) asked questions: {first}", row.n, row.phase_id));
        }
        parse_report(&text).unwrap_or_else(|why| {
            stop.get_or_insert_with(|| format!("phase {} ({}) has no valid report: {why}", row.n, row.phase_id));
            PhaseReport { summary: cut(&text, SUMMARY_MAX), not_done: vec![NO_REPORT.to_owned()], ..PhaseReport::default() }
        })
    } else {
        stop = Some(format!(
            "phase {} ({}) {}: {}",
            row.n,
            row.phase_id,
            answer.state.label(),
            cut(answer.error.as_deref().unwrap_or("no answer"), 200)
        ));
        let why = answer.error.as_deref().unwrap_or("no answer");
        PhaseReport {
            summary: format!("The phase did not finish ({}): {}", answer.state.label(), cut(why, 300)),
            not_done: vec!["The phase did not finish".to_owned()],
            ..PhaseReport::default()
        }
    };
    for path in changed_locks(&s.workdir, &rows) {
        stop.get_or_insert_with(|| format!("phase {} ({}) found a locked file changed: {path}", row.n, row.phase_id));
        report.notes.push(format!("{LOCKED_CHANGED}: {path}"));
    }
    row.state = if answer.state == TaskState::Done { PhaseState::Review } else { PhaseState::Failed };
    let title = plan_of(p).ok().and_then(|plan| plan.phases.get(index(row.n)).map(|ph| ph.title.clone())).unwrap_or_default();
    write_report(&s.workdir, &row, &title, &report)?;
    row.report_json = Some(serde_json::to_string(&report).map_err(|e| e.to_string())?);
    // A phase Auto-accept approves at once does not wait for anyone, not even for a moment.
    let goes_on = p.auto_accept && stop.is_none() && row.state == PhaseState::Review;
    if !goes_on {
        p.state = ProjectState::PhaseReview;
    }
    db(d.db.transaction(|tx| {
        update_phase(tx, &row)?;
        update_project(tx, p)
    }))?;
    if !p.auto_accept {
        log::info!("session {}: phase {} ({}) v{}: {}; it waits for the user", s.id, row.n, row.phase_id, row.iteration, row.state);
        return Ok(());
    }
    if let Some(why) = stop {
        log::info!("session {}: the automatic run stops: {why}", s.id);
        p.stopped_reason = Some(why);
        return db(d.db.with(|c| update_project(c, p)));
    }
    // Auto-accept: approved as by the user (locked the same way), marked for a later look.
    let config = load_config(&d.paths).map_err(|e| e.to_string())?;
    approve(d, &config, &s, p, row, true, None)
}

/// Approve phase `row` (by the user, or by Auto-accept with `auto`): its files are locked, and the
/// work goes on as the settings say ([`after_approval`]).
fn approve(d: &Daemon, config: &Config, s: &Session, p: &mut Project, mut row: PhaseRow, auto: bool, comment: Option<&str>) -> Result<(), String> {
    let run_label = label(row.n, &row.phase_id, row.iteration);
    let m = run_message(d, s, &row)?;
    let locked = lock_files(&s.workdir, m, report_of(&row).as_ref());
    let paths: Vec<String> = locked.keys().cloned().collect();
    row.locked_json = Some(serde_json::to_string(&locked).map_err(|e| e.to_string())?);
    row.state = PhaseState::Approved;
    row.auto_approved = auto;
    db(d.db.with(|c| update_phase(c, &row)))?;
    journal_decision(s, row.task_id.as_deref(), &run_label, if auto { AUTO_APPROVED } else { "approved" }, comment, &paths);
    log::info!(
        "session {}: phase {} ({}) approved{} ({} files locked)",
        s.id,
        row.n,
        row.phase_id,
        if auto { " automatically" } else { "" },
        paths.len()
    );
    after_approval(d, config, s, p)
}

/// After an approval: done when every phase is approved; with Auto-next the next phase that may
/// run starts (a stale one again, on the new results); else the project waits for the user.
fn after_approval(d: &Daemon, config: &Config, s: &Session, p: &mut Project) -> Result<(), String> {
    let rows = db(d.db.with(|c| list_phases(c, &p.id)))?;
    if !rows.is_empty() && rows.iter().all(|r| r.state == PhaseState::Approved) {
        p.state = ProjectState::Done;
        p.stopped_reason = None;
        log::info!("session {}: every phase is approved; the work in phases is done", s.id);
        return db(d.db.with(|c| update_project(c, p)));
    }
    let plan = plan_of(p)?;
    match next_runnable(&plan, &rows) {
        Some(n) if p.auto_next => {
            let again = rows.get(index(n)).filter(|r| r.state == PhaseState::Stale).map(|r| rebuild(&plan, &rows, r));
            run_phase(d, config, s, p, n, again)
        }
        _ => {
            p.state = ProjectState::PhaseReview;
            db(d.db.with(|c| update_project(c, p)))
        }
    }
}

/// A stale phase runs again: the phases it builds on changed.
fn rebuild(plan: &Plan, rows: &[PhaseRow], row: &PhaseRow) -> Again {
    let changed: Vec<String> = needs_of(plan, &row.phase_id)
        .into_iter()
        .filter_map(|need| rows.iter().find(|r| r.phase_id == need))
        .map(|r| format!("phase {:02} `{}` (now v{})", r.n, r.phase_id, r.iteration))
        .collect();
    Again {
        comment: format!("It builds on {}, which changed and was approved again.", changed.join(", ")),
        previous: report_of(row),
        why: Why::Rebuild,
    }
}

/// An approved phase runs again (Improve) or is declined: it and the phases that depend on it are
/// unlocked, and those become stale (each runs again once it may); the others stay as they are.
fn reopen(d: &Daemon, p: &Project, rows: &[PhaseRow], k: &PhaseRow) -> Result<Vec<u32>, String> {
    let plan = plan_of(p)?;
    let deps = craftcrew_proto::phases::dependents(&plan, &k.phase_id);
    let mut stale = Vec::new();
    db(d.db.transaction(|tx| {
        for r in rows.iter().filter(|r| deps.contains(&r.phase_id)) {
            let mut r = r.clone();
            if r.state != PhaseState::Pending {
                r.state = PhaseState::Stale;
                stale.push(r.n);
            }
            r.locked_json = None;
            r.auto_approved = false;
            update_phase(tx, &r)?;
        }
        Ok(())
    }))?;
    Ok(stale)
}

/// The report of `row`'s latest run, for people: `phases/NN-<id>/report-v<K>.md`.
fn write_report(folder: &Path, row: &PhaseRow, title: &str, r: &PhaseReport) -> Result<(), String> {
    let dir = folder.join(phase_dir(row.n, &row.phase_id));
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let file = dir.join(format!("report-v{}.md", row.iteration));
    std::fs::write(&file, report_markdown(row, title, r)).map_err(|e| format!("{}: {e}", file.display()))
}

fn report_markdown(row: &PhaseRow, title: &str, r: &PhaseReport) -> String {
    let title = if title.is_empty() { String::new() } else { format!(" — {title}") };
    let mut out = format!("# Phase {:02} · {}{title} (v{})\n\n", row.n, row.phase_id, row.iteration);
    if !r.summary.is_empty() {
        out.push_str(&format!("{}\n", r.summary));
    }
    let list = |out: &mut String, heading: &str, items: &[String], empty: Option<&str>| {
        if items.is_empty() {
            if let Some(empty) = empty {
                out.push_str(&format!("\n## {heading}\n\n{empty}\n"));
            }
            return;
        }
        out.push_str(&format!("\n## {heading}\n\n"));
        for item in items {
            out.push_str(&format!("- {item}\n"));
        }
    };
    list(&mut out, "Done", &r.done, None);
    list(&mut out, "Not done", &r.not_done, Some("Nothing."));
    list(&mut out, "Files", &r.files, None);
    list(&mut out, "Previews", &r.previews, None);
    list(&mut out, "Notes", &r.notes, None);
    out
}

/// The phase's message number of its latest run (for its version folders).
fn run_message(d: &Daemon, s: &Session, row: &PhaseRow) -> Result<usize, String> {
    let id = row.task_id.as_deref().ok_or_else(|| format!("phase {} has not run", row.n))?;
    let task = db(d.db.with(|c| get_task(c, id)))?.ok_or_else(|| format!("no task \"{id}\""))?;
    let tasks = db(d.db.with(|c| session_tasks(c, &s.id)))?;
    Ok(message_number(&tasks, &task))
}

/// `phases.get {session}`: its newest work in phases, with every phase and its report.
pub fn get(d: &Daemon, session_id: &str) -> Result<Option<ProjectInfo>, String> {
    let s = session(d, session_id)?;
    Ok(project_info(d, &s.id))
}

/// The session's newest project, for `SessionSummary.project`.
pub(crate) fn project_info(d: &Daemon, session_id: &str) -> Option<ProjectInfo> {
    let p = d.db.with(|c| latest_project(c, session_id)).ok().flatten()?;
    Some(info(d, &p))
}

fn info(d: &Daemon, p: &Project) -> ProjectInfo {
    let rows = d.db.with(|c| list_phases(c, &p.id)).unwrap_or_default();
    let plan = plan_of(p).ok();
    let folder = d.db.with(|c| craftcrew_core::repo::get_session(c, &p.session_id)).ok().flatten().map(|s| s.workdir);
    let phases: Vec<PhaseInfo> = rows
        .iter()
        .map(|r| {
            let file = format!("{}/report-v{}.md", phase_dir(r.n, &r.phase_id), r.iteration);
            let has_file = r.iteration > 0 && folder.as_ref().is_some_and(|f| f.join(&file).is_file());
            PhaseInfo {
                n: r.n,
                id: r.phase_id.clone(),
                title: plan.as_ref().and_then(|pl| pl.phases.get(index(r.n))).map(|ph| ph.title.clone()).unwrap_or_default(),
                state: r.state,
                iteration: r.iteration,
                task: r.task_id.clone(),
                report: report_of(r),
                report_file: has_file.then_some(file),
                locked: locked_of(r).into_keys().collect(),
                auto_approved: r.auto_approved,
                updated_at: r.updated_at,
            }
        })
        .collect();
    let current = rows.iter().find(|r| r.state == PhaseState::Running || waits_for_user(r.state)).map(|r| r.n);
    let next = (p.state == ProjectState::PhaseReview).then(|| plan.as_ref().and_then(|pl| next_runnable(pl, &rows))).flatten();
    let auto_approved_count = u32::try_from(rows.iter().filter(|r| r.auto_approved && r.state == PhaseState::Approved).count()).unwrap_or(u32::MAX);
    ProjectInfo {
        id: p.id.clone(),
        session: p.session_id.clone(),
        state: p.state,
        plan_task: p.task_id.clone(),
        plan_version: p.plan_version,
        plan,
        asking: asking(d, p),
        auto_accept: p.auto_accept,
        auto_next: p.auto_next,
        error: p.error.clone(),
        stopped_reason: p.stopped_reason.clone(),
        auto_approved_count,
        current,
        next,
        phases,
        created_at: p.created_at,
        updated_at: p.updated_at,
    }
}

/// `phases.decide {session, target, decision, comment}`: the user's decision on the plan or on the
/// phase that waits for it.
pub fn decide(d: &Daemon, session_id: &str, target: Target, decision: PhaseDecision, comment: Option<&str>) -> Result<ProjectInfo, String> {
    let comment = comment.map(str::trim).filter(|c| !c.is_empty());
    if decision == PhaseDecision::Improve && comment.is_none() {
        return Err("improve needs a comment: what should change".into());
    }
    let s = session(d, session_id)?;
    let info = {
        let _guard = lock(d);
        let mut p = db(d.db.with(|c| latest_project(c, &s.id)))?.ok_or_else(|| format!("session \"{}\" is not working in phases", s.title))?;
        // A done project's phases can still be reviewed: improved or declined.
        if !p.state.is_open() && p.state != ProjectState::Done {
            return Err(format!("the work in phases of session \"{}\" is over ({})", s.title, p.state));
        }
        let config = load_config(&d.paths).map_err(|e| e.to_string())?;
        // The user decides: an automatic run that stopped goes on from here.
        p.stopped_reason = None;
        match target {
            Target::Plan => decide_plan(d, &config, &s, &mut p, decision, comment)?,
            Target::Phase(n) => decide_phase(d, &config, &s, &mut p, n, decision, comment)?,
        }
        info(d, &p)
    };
    crate::sessions::push(d, &s.id);
    Ok(info)
}

/// A decision in the journal, under the decided task's marker.
fn journal_decision(s: &Session, task_id: Option<&str>, label: &str, decision: &str, comment: Option<&str>, files: &[String]) {
    let when = crate::methods::local_time(craftcrew_core::db::now_ms());
    // Auto-accept's own decisions say so; every other is the user's.
    let decision = if decision == AUTO_APPROVED { decision.to_owned() } else { format!("{decision} by the user") };
    let entry = craftcrew_core::journal::decision_entry(task_id.unwrap_or("-"), label, &decision, &when, comment, files);
    if let Err(e) = craftcrew_core::journal::append(&s.workdir, &entry) {
        log::warn!("session {}: {}: {e}", s.id, s.workdir.join(craftcrew_core::journal::FILE).display());
    }
}

fn decide_plan(d: &Daemon, config: &Config, s: &Session, p: &mut Project, decision: PhaseDecision, comment: Option<&str>) -> Result<(), String> {
    match p.state {
        ProjectState::PlanReview => {}
        ProjectState::Planning => return Err("the plan is still being written; wait for it".into()),
        _ => return Err("the plan was approved already; decide on its phases".into()),
    }
    let plan_label = format!("Plan (v{})", p.plan_version);
    match decision {
        PhaseDecision::Approve => {
            journal_decision(s, p.task_id.as_deref(), &plan_label, "approved", comment, &[]);
            log::info!("session {}: the plan is approved; phase 1 starts", s.id);
            // Approving the plan asks for its first phase.
            run_phase(d, config, s, p, 1, None)
        }
        PhaseDecision::Improve => {
            let before = p.task_id.as_deref().and_then(|id| d.db.with(|c| get_task(c, id)).ok().flatten()).ok_or("the plan has no task")?;
            // The version the user saw stays, beside the phases.
            let file = s.workdir.join(PLAN_FILE);
            if file.is_file() {
                let keep = s.workdir.join(PHASES_DIR).join(format!("plan-v{}.md", p.plan_version));
                if let Some(dir) = keep.parent() {
                    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
                }
                std::fs::copy(&file, &keep).map_err(|e| format!("{}: {e}", keep.display()))?;
            }
            journal_decision(s, p.task_id.as_deref(), &plan_label, "improve", comment, &[]);
            p.plan_version += 1;
            p.plan_tries = 0;
            p.plan_json = None;
            p.state = ProjectState::Planning;
            db(d.db.transaction(|tx| {
                set_phases(tx, &p.id, &[])?;
                update_project(tx, p)
            }))?;
            let earlier = db(d.db.with(|c| session_tasks(c, &s.id)))?;
            let prompt = format!(
                "The user wants the plan changed: {}\n\nWrite the whole plan again with that change, ending with the ```{PLAN_FENCE} block.",
                comment.unwrap_or_default()
            );
            let task = plan_task(d, config, s, &earlier, &before, prompt)?;
            p.task_id = Some(task.id);
            db(d.db.with(|c| update_project(c, p)))
        }
        PhaseDecision::Decline => {
            let file = s.workdir.join(PLAN_FILE);
            let mut moved = Vec::new();
            if file.is_file() {
                let dir = s.workdir.join(craftcrew_core::layout::DECLINED);
                std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
                let to = free_name(&dir.join(format!("plan-v{}.md", p.plan_version)));
                std::fs::rename(&file, &to).map_err(|e| format!("{}: {e}", file.display()))?;
                moved.push(relative(&s.workdir, &to));
            }
            journal_decision(s, p.task_id.as_deref(), &plan_label, "declined", comment, &moved);
            p.state = ProjectState::Declined;
            log::info!("session {}: the plan is declined", s.id);
            db(d.db.with(|c| update_project(c, p)))
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn decide_phase(
    d: &Daemon,
    config: &Config,
    s: &Session,
    p: &mut Project,
    n: u32,
    decision: PhaseDecision,
    comment: Option<&str>,
) -> Result<(), String> {
    let rows = db(d.db.with(|c| list_phases(c, &p.id)))?;
    match p.state {
        ProjectState::Planning | ProjectState::PlanReview => return Err("decide on the plan first".into()),
        ProjectState::Running => {
            let running = rows.iter().find(|r| r.state == PhaseState::Running).map_or(n, |r| r.n);
            return Err(format!("phase {running} is still working; wait for it or cancel it"));
        }
        _ => {}
    }
    let mut row = rows.get(index(n)).filter(|r| r.n == n).cloned().ok_or_else(|| format!("there is no phase {n}; the plan has {}", rows.len()))?;
    let name = format!("phase {n} ({})", row.phase_id);
    let run_label = label(row.n, &row.phase_id, row.iteration);
    match (row.state, decision) {
        (PhaseState::Pending, _) => Err(format!("{name} has not run yet")),
        (PhaseState::Running, _) => Err(format!("{name} is still working; wait for it or cancel it")),
        // A later look at an approved phase.
        (PhaseState::Approved, PhaseDecision::Approve) if row.auto_approved => {
            row.auto_approved = false;
            db(d.db.with(|c| update_phase(c, &row)))?;
            journal_decision(s, row.task_id.as_deref(), &run_label, "confirmed", comment, &[]);
            db(d.db.with(|c| update_project(c, p)))
        }
        (PhaseState::Approved, PhaseDecision::Approve) => Err(format!("{name} is approved already")),
        (PhaseState::Approved, PhaseDecision::Improve) => {
            let stale = reopen(d, p, &rows, &row)?;
            journal_decision(s, row.task_id.as_deref(), &run_label, "improve", comment, &[]);
            log::info!("session {}: {name}, approved, runs again; phases {stale:?} will run again after it", s.id);
            let again = Again { comment: comment.unwrap_or_default().to_owned(), previous: report_of(&row), why: Why::Improve };
            run_phase(d, config, s, p, n, Some(again))
        }
        (PhaseState::Approved, PhaseDecision::Decline) => {
            let stale = reopen(d, p, &rows, &row)?;
            decline(d, s, p, row, comment)?;
            log::info!("session {}: {name}, approved, declined; phases {stale:?} wait for it", s.id);
            Ok(())
        }
        (PhaseState::Stale, PhaseDecision::Improve) => {
            let plan = plan_of(p)?;
            if let Some(need) =
                needs_of(&plan, &row.phase_id).into_iter().find(|need| !rows.iter().any(|r| &r.phase_id == need && r.state == PhaseState::Approved))
            {
                return Err(format!("{name} builds on `{need}`, which is not approved yet"));
            }
            journal_decision(s, row.task_id.as_deref(), &run_label, "improve", comment, &[]);
            let again = Again { comment: comment.unwrap_or_default().to_owned(), previous: report_of(&row), why: Why::Improve };
            run_phase(d, config, s, p, n, Some(again))
        }
        (PhaseState::Stale, _) => Err(format!("{name} has to run again (a phase it builds on changed): start it, or improve it")),
        (PhaseState::Failed, PhaseDecision::Approve) => Err(format!("{name} failed; improve it to run it again, or decline it")),
        (PhaseState::Declined, PhaseDecision::Approve) => Err(format!("{name} was declined; improve it to run it again, or cancel the project")),
        (PhaseState::Declined, PhaseDecision::Decline) => {
            Err(format!("{name} was declined already; improve it to run it again, or cancel the project"))
        }
        (PhaseState::Review, PhaseDecision::Approve) => approve(d, config, s, p, row, false, comment),
        (_, PhaseDecision::Improve) => {
            let why = if row.state == PhaseState::Declined { Why::StartOver } else { Why::Improve };
            journal_decision(s, row.task_id.as_deref(), &run_label, "improve", comment, &[]);
            let again = Again { comment: comment.unwrap_or_default().to_owned(), previous: report_of(&row), why };
            run_phase(d, config, s, p, n, Some(again))
        }
        (_, PhaseDecision::Decline) => decline(d, s, p, row, comment),
    }
}

/// Decline the latest run of `row`: its version folders go to `_declined/`; the project waits for
/// the user (Improve starts it over).
fn decline(d: &Daemon, s: &Session, p: &mut Project, mut row: PhaseRow, comment: Option<&str>) -> Result<(), String> {
    let run_label = label(row.n, &row.phase_id, row.iteration);
    let m = run_message(d, s, &row)?;
    let moved = craftcrew_core::layout::decline(&s.workdir, m).map_err(|e| format!("{}: {e}", s.workdir.display()))?;
    row.state = PhaseState::Declined;
    row.locked_json = None;
    row.auto_approved = false;
    p.state = ProjectState::PhaseReview;
    db(d.db.transaction(|tx| {
        update_phase(tx, &row)?;
        update_project(tx, p)
    }))?;
    journal_decision(s, row.task_id.as_deref(), &run_label, "declined", comment, &moved);
    log::info!("session {}: phase {} declined; {} folders moved to {}", s.id, row.n, moved.len(), craftcrew_core::layout::DECLINED);
    Ok(())
}

/// `phases.start_next {session}`: the next phase, once the one before it is approved.
pub fn start_next(d: &Daemon, session_id: &str) -> Result<ProjectInfo, String> {
    let s = session(d, session_id)?;
    let info = {
        let _guard = lock(d);
        let mut p = open_project(d, &s.id).ok_or_else(|| format!("session \"{}\" has no work in phases going", s.title))?;
        let rows = db(d.db.with(|c| list_phases(c, &p.id)))?;
        match p.state {
            ProjectState::Planning | ProjectState::PlanReview => return Err("decide on the plan first".into()),
            ProjectState::Running => {
                let n = rows.iter().find(|r| r.state == PhaseState::Running).map_or(0, |r| r.n);
                return Err(format!("phase {n} is still working; wait for it or cancel it"));
            }
            _ => {}
        }
        if let Some(r) = rows.iter().find(|r| waits_for_user(r.state)) {
            return Err(format!("decide on phase {} first: approve, improve or decline it", r.n));
        }
        let plan = plan_of(&p)?;
        let next = next_runnable(&plan, &rows).ok_or("every phase is approved; the work is done")?;
        let again = rows.get(index(next)).filter(|r| r.state == PhaseState::Stale).map(|r| rebuild(&plan, &rows, r));
        p.stopped_reason = None;
        let config = load_config(&d.paths).map_err(|e| e.to_string())?;
        run_phase(d, &config, &s, &mut p, next, again)?;
        info(d, &p)
    };
    crate::sessions::push(d, &s.id);
    Ok(info)
}

/// `phases.set_auto {session, auto_accept, auto_next}`: the automatic modes of the session's work
/// in phases from its next decision on (Auto-accept turned off stops at the next report).
pub fn set_auto(d: &Daemon, session_id: &str, auto_accept: Option<bool>, auto_next: Option<bool>) -> Result<ProjectInfo, String> {
    let s = session(d, session_id)?;
    let info = {
        let _guard = lock(d);
        let mut p = db(d.db.with(|c| latest_project(c, &s.id)))?.ok_or_else(|| format!("session \"{}\" is not working in phases", s.title))?;
        if !p.state.is_open() && p.state != ProjectState::Done {
            return Err(format!("the work in phases of session \"{}\" is over ({})", s.title, p.state));
        }
        if let Some(on) = auto_accept {
            p.auto_accept = on;
        }
        if let Some(on) = auto_next {
            p.auto_next = on;
        }
        db(d.db.with(|c| update_project(c, &p)))?;
        log::info!("session {}: work in phases: auto-accept {}, auto-next {}", s.id, p.auto_accept, p.auto_next);
        info(d, &p)
    };
    crate::sessions::push(d, &s.id);
    Ok(info)
}

/// `phases.cancel {session}`: the project ends; its task that still works is cancelled.
pub fn cancel(d: &Daemon, session_id: &str) -> Result<ProjectInfo, String> {
    let s = session(d, session_id)?;
    let (p, open) = {
        let _guard = lock(d);
        let mut p = open_project(d, &s.id).ok_or_else(|| format!("session \"{}\" has no work in phases going", s.title))?;
        p.state = ProjectState::Cancelled;
        p.error = Some("Cancelled by the user.".into());
        db(d.db.with(|c| update_project(c, &p)))?;
        journal_decision(&s, p.task_id.as_deref(), "Work in phases", "cancelled", None, &[]);
        let tasks = db(d.db.with(|c| session_tasks(c, &s.id)))?;
        (p, tasks.into_iter().filter(|t| busy(t.state)).collect::<Vec<_>>())
    };
    log::info!("session {}: work in phases {} cancelled ({} tasks still open)", s.id, p.id, open.len());
    // Outside the lock: a task that ends now comes back to `advance`, which finds the project over.
    for t in open {
        if let Err(e) = crate::runner::cancel(d, &t.id) {
            log::info!("session {}: task {}: {e}", s.id, t.id);
        }
    }
    crate::sessions::push(d, &s.id);
    Ok(info(d, &p))
}

/// A phase runs again: why, what was said, and the run before.
struct Again {
    comment: String,
    previous: Option<PhaseReport>,
    why: Why,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Why {
    /// The user asked for changes.
    Improve,
    /// The run before was declined: from the start.
    StartOver,
    /// A phase it builds on changed.
    Rebuild,
}

/// Phase `n` runs (again): a new message of the session with its prompt.
fn run_phase(d: &Daemon, config: &Config, s: &Session, p: &mut Project, n: u32, again: Option<Again>) -> Result<(), String> {
    let plan = plan_of(p)?;
    let spec = plan.phases.get(index(n)).ok_or_else(|| format!("the plan has no phase {n}"))?;
    let brief = brief_of(p)?;
    let rows = db(d.db.with(|c| list_phases(c, &p.id)))?;
    let mut row = rows.get(index(n)).cloned().ok_or_else(|| format!("there is no phase {n}"))?;
    let apps = if spec.apps.is_empty() { brief.apps.clone() } else { spec.apps.clone() };
    row.iteration += 1;
    let crew = s.mode == SessionMode::PerApp && apps.len() != 1;
    let prompt = phase_prompt(&plan, spec, n, &rows, row.iteration, &apps, again.as_ref(), crew);
    // Running before its task exists: the task is told it works on a phase.
    row.state = PhaseState::Running;
    row.report_json = None;
    p.state = ProjectState::Running;
    db(d.db.transaction(|tx| {
        update_phase(tx, &row)?;
        update_project(tx, p)
    }))?;
    let earlier = db(d.db.with(|c| session_tasks(c, &s.id)))?;
    // A fresh conversation (the plan and the reports carry the context), unless it improves the
    // run before, whose conversation knows what was done.
    let fresh = match &again {
        Some(a) if a.why != Why::StartOver => None,
        _ => config.sessions.phase_fresh.then_some(FRESH_PHASE),
    };
    let parent = earlier.last().map(|t| t.id.clone());
    let agent = brief.agent;
    let message = |lane: Lane, apps: Vec<CraftApp>, permission: PermissionMode, source: String, crew: Option<CrewPart<'static>>| NewMessage {
        s,
        earlier: &earlier,
        agent,
        apps,
        prompt: prompt.clone(),
        lane,
        fresh,
        permission,
        source,
        model: brief.model.clone(),
        effort: brief.effort.clone(),
        max_turns: brief.max_turns,
        folders: brief.folders.clone(),
        crew,
        parent: parent.clone(),
    };
    let task = match (s.mode, apps.as_slice()) {
        (SessionMode::PerApp, [app]) => {
            let (permission, source) = resolve_permission(brief.permission, None, &apps, config);
            insert_message(d, config, message(Lane::App(*app), apps.clone(), permission, source.as_str().to_owned(), None))?
        }
        (SessionMode::PerApp, _) => {
            let crew =
                crate::crew::Brief { apps: apps.clone(), permission: brief.permission, model: brief.model.clone(), effort: brief.effort.clone() };
            let json = serde_json::to_string(&crew).map_err(|e| e.to_string())?;
            let mut m = message(
                Lane::Coordinator,
                Vec::new(),
                PermissionMode::Read,
                PermissionSource::Explicit.as_str().to_owned(),
                Some(CrewPart { role: crate::crew::COORDINATOR, batch: None, step: None, json: Some(json) }),
            );
            m.model = Some(config.sessions.coordinator_model.trim().to_owned()).filter(|x| !x.is_empty()).or_else(|| brief.model.clone());
            m.effort = Some(config.sessions.coordinator_effort.trim().to_owned()).filter(|x| !x.is_empty()).or_else(|| brief.effort.clone());
            insert_message(d, config, m)?
        }
        (SessionMode::Single, _) => {
            let (permission, source) = resolve_permission(brief.permission, None, &apps, config);
            insert_message(d, config, message(Lane::Agent, apps.clone(), permission, source.as_str().to_owned(), None))?
        }
    };
    row.task_id = Some(task.id.clone());
    db(d.db.with(|c| update_phase(c, &row)))?;
    log::info!("session {}: phase {n} ({}) v{} → task {}", s.id, row.phase_id, row.iteration, task.id);
    Ok(())
}

/// The prompt of phase `n`'s run `iteration` (`prompts/phase.md`); `crew`: a coordinator plans it.
#[allow(clippy::too_many_arguments)]
fn phase_prompt(
    plan: &Plan,
    spec: &PhaseSpec,
    n: u32,
    rows: &[PhaseRow],
    iteration: u32,
    apps: &[CraftApp],
    again: Option<&Again>,
    crew: bool,
) -> String {
    let done = if spec.done.is_empty() {
        "  - (none given)".to_owned()
    } else {
        spec.done.iter().map(|x| format!("  - {x}")).collect::<Vec<_>>().join("\n")
    };
    let preview = if spec.preview.is_empty() { "—".to_owned() } else { format!("`{}`", spec.preview) };
    let app_names: Vec<&str> = apps.iter().map(|a| a.display_name()).collect();
    // The reports of the approved phases it builds on.
    let mut needs = String::new();
    for need in needs_of(plan, &spec.id) {
        let Some(r) = rows.iter().find(|r| r.phase_id == need && r.state == PhaseState::Approved) else { continue };
        let Some(report) = report_of(r) else { continue };
        let title = plan.phases.get(index(r.n)).map_or("", |ph| ph.title.as_str());
        if needs.is_empty() {
            needs.push_str("\n## What it builds on\n");
        }
        needs.push_str(&format!(
            "\n### Phase {:02} `{need}` — {title} (approved, v{})\n\n{}",
            r.n,
            r.iteration,
            craftcrew_proto::phases::plain_text_report(&report)
        ));
    }
    let locked: Vec<String> = rows.iter().filter(|r| r.state == PhaseState::Approved).flat_map(|r| locked_of(r).into_keys()).collect();
    let locked_text = if locked.is_empty() {
        String::new()
    } else {
        let mut list: Vec<String> = locked.iter().take(LOCKED_LISTED).map(|f| format!("- `{f}`")).collect();
        if locked.len() > LOCKED_LISTED {
            list.push(format!("- … and {} more", locked.len() - LOCKED_LISTED));
        }
        format!("\n## Locked files\n\nThese belong to the approved phases; do not change them:\n\n{}\n", list.join("\n"))
    };
    let improve = match again {
        Some(a) if a.why == Why::StartOver => format!(
            "\n## Start over (run v{iteration})\n\nThe user declined the run before; its folders were moved to `_declined/`. Do this phase again \
             from the start. The user said: {}\n",
            a.comment
        ),
        Some(a) if a.why == Why::Rebuild => {
            let previous = a.previous.as_ref().map_or_else(|| "(no report)".to_owned(), craftcrew_proto::phases::plain_text_report);
            format!(
                "\n## Again, on new results (run v{iteration})\n\n{} Do this phase again from their new results; keep what still fits.\n\nThe \
                 report of the run before:\n\n{previous}",
                a.comment
            )
        }
        Some(a) => {
            let previous = a.previous.as_ref().map_or_else(|| "(no report)".to_owned(), craftcrew_proto::phases::plain_text_report);
            format!(
                "\n## The user's changes (run v{iteration})\n\nThe user reviewed the run before and asked: {}\n\nIts report:\n\n{previous}\nChange \
                 what they asked and keep what was good.\n",
                a.comment
            )
        }
        None => String::new(),
    };
    craftcrew_core::runner::PHASE_PROMPT
        .replace("{n}", &n.to_string())
        .replace("{nn}", &format!("{n:02}"))
        .replace("{total}", &plan.phases.len().to_string())
        .replace("{title}", &spec.title)
        .replace("{id}", &spec.id)
        .replace("{deliverable}", &spec.deliverable)
        .replace("{review}", &spec.review)
        .replace("{done}", &done)
        .replace("{preview}", &preview)
        .replace("{apps}", &app_names.join(", "))
        .replace("{locked_hint}", if locked.is_empty() { "" } else { " (listed above)" })
        .replace("{needs}", &needs)
        .replace("{locked}", &locked_text)
        .replace("{improve}", &improve)
        .replace("{report_when}", if crew { REPORT_IN_THE_ANSWER } else { REPORT_AT_THE_END })
        .replace("{plan}", &plain_text_plan(plan))
}

/// The files of a run (message `m`'s version folders, and the report's `files`) by their path
/// relative to `folder`, with their SHA-256.
fn lock_files(folder: &Path, m: usize, report: Option<&PhaseReport>) -> BTreeMap<String, String> {
    let mut paths = BTreeSet::new();
    for (app, k) in craftcrew_core::layout::versions_of(folder, m) {
        let dir = craftcrew_core::layout::app_dir(folder, app).join(craftcrew_core::layout::version_name(k));
        for file in files_under(&dir) {
            paths.insert(relative(folder, &file));
        }
    }
    for f in report.map(|r| r.files.as_slice()).unwrap_or_default() {
        if is_inside(f) && folder.join(f).is_file() {
            paths.insert(f.trim().replace('\\', "/"));
        }
    }
    paths.into_iter().take(LOCK_MAX).filter_map(|p| hash(&folder.join(&p)).map(|h| (p, h))).collect()
}

/// The locked files of the approved phases that changed (or went) since they were approved.
fn changed_locks(folder: &Path, rows: &[PhaseRow]) -> Vec<String> {
    let mut out = Vec::new();
    for r in rows.iter().filter(|r| r.state == PhaseState::Approved) {
        for (path, sha) in locked_of(r) {
            if hash(&folder.join(&path)).as_deref() != Some(sha.as_str()) && !out.contains(&path) {
                out.push(path);
            }
        }
    }
    out
}

fn hash(path: &Path) -> Option<String> {
    craftcrew_craft::install::sha256(path).ok()
}

/// A relative path that stays inside the session's folder.
fn is_inside(path: &str) -> bool {
    let p = Path::new(path.trim());
    !path.trim().is_empty() && p.components().all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
}

fn relative(folder: &Path, path: &Path) -> String {
    path.strip_prefix(folder).map_or_else(|_| path.display().to_string(), |p| p.to_string_lossy().replace('\\', "/"))
}

/// Every file under `dir` (not in hidden folders).
fn files_under(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![(dir.to_path_buf(), 0)];
    while let Some((d, depth)) = stack.pop() {
        let Ok(read) = std::fs::read_dir(&d) else { continue };
        for item in read.filter_map(Result::ok) {
            if out.len() >= LOCK_MAX {
                return out;
            }
            if item.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            match item.file_type() {
                Ok(t) if t.is_dir() && depth < WALK_DEPTH => stack.push((item.path(), depth + 1)),
                Ok(t) if t.is_file() => out.push(item.path()),
                _ => {}
            }
        }
    }
    out.sort();
    out
}

/// At most `max` characters of `text`, trimmed, marked when cut.
fn cut(text: &str, max: usize) -> String {
    let text = text.trim();
    if text.chars().count() <= max { text.to_owned() } else { format!("{}…", text.chars().take(max).collect::<String>()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan() -> Plan {
        parse_plan(
            "```craftcrew-plan\n{\"brief\": \"Promo\", \"phases\": [\
             {\"id\": \"brief\", \"title\": \"Brief\", \"deliverable\": \"script.md\", \"review\": \"Read it\", \"done\": [\"Hooks\"]},\
             {\"id\": \"voice\", \"title\": \"Voice\", \"deliverable\": \"vo.wav\", \"review\": \"Listen\", \"done\": [\"Fits\"], \"apps\": [\"soundcraft\"], \
             \"preview\": \"vo.wav\"}]}\n```",
        )
        .unwrap()
    }

    fn row(n: u32, id: &str, state: PhaseState) -> PhaseRow {
        PhaseRow {
            project_id: "p".into(),
            n,
            phase_id: id.into(),
            state,
            iteration: 1,
            task_id: None,
            report_json: None,
            locked_json: None,
            auto_approved: false,
            updated_at: 0,
        }
    }

    #[test]
    fn targets() {
        assert_eq!(Target::from_value(&serde_json::json!("plan")), Ok(Target::Plan));
        assert_eq!(Target::from_value(&serde_json::json!(2)), Ok(Target::Phase(2)));
        assert_eq!(Target::from_value(&serde_json::json!("3")), Ok(Target::Phase(3)));
        assert!(Target::from_value(&serde_json::json!("x")).unwrap_err().contains("\"plan\" or a phase's number"));
        assert!(Target::from_value(&serde_json::json!(null)).is_err());
    }

    #[test]
    fn a_phase_prompt_has_the_plan_its_needs_and_the_locked_files() {
        let plan = plan();
        let mut brief = row(1, "brief", PhaseState::Approved);
        brief.report_json = Some(serde_json::to_string(&PhaseReport { summary: "Script done.".into(), ..PhaseReport::default() }).unwrap());
        brief.locked_json = Some(r#"{"assets/script.md": "00"}"#.into());
        let rows = [brief, row(2, "voice", PhaseState::Pending)];
        let spec = plan.phases.get(1).unwrap();
        let text = phase_prompt(&plan, spec, 2, &rows, 1, &[CraftApp::SoundCraft], None, false);
        assert!(text.starts_with("This is phase 2 of 2 of work in phases the user approved: **Voice** (`voice`)."), "{text}");
        assert!(
            text.contains("- Deliverable: vo.wav\n- The user reviews: Listen\n- Done when:\n  - Fits\n- Preview: `vo.wav`\n- Apps: SoundCraft\n"),
            "{text}"
        );
        assert!(text.contains("### Phase 01 `brief` — Brief (approved, v1)\n\nScript done."), "{text}");
        assert!(text.contains("## Locked files") && text.contains("- `assets/script.md`") && text.contains("(listed above)"), "{text}");
        assert!(text.contains("work/previews/phase-02/") && text.contains("```craftcrew-phase"), "{text}");
        let again = Again { comment: "Slower".into(), previous: None, why: Why::Improve };
        let improved = phase_prompt(&plan, spec, 2, &rows, 2, &[CraftApp::SoundCraft], Some(&again), false);
        assert!(improved.contains("## The user's changes (run v2)\n\nThe user reviewed the run before and asked: Slower"), "{improved}");
        let over = Again { why: Why::StartOver, ..again };
        assert!(phase_prompt(&plan, spec, 2, &rows, 2, &[], Some(&over), false).contains("## Start over (run v2)"));
        assert!(text.contains(REPORT_AT_THE_END));
        assert!(phase_prompt(&plan, spec, 2, &rows, 1, &[], None, true).contains("First plan the steps"));
    }

    #[test]
    fn locked_files_and_their_changes() {
        let tmp = tempfile::tempdir().unwrap();
        let f = tmp.path();
        craftcrew_core::layout::prepare(f, 3, &[CraftApp::PhotoCraft]).unwrap();
        std::fs::write(f.join("photocraft/v1/poster.png"), b"png").unwrap();
        std::fs::create_dir_all(f.join("assets")).unwrap();
        std::fs::write(f.join("assets/logo.svg"), b"svg").unwrap();
        let report = PhaseReport { files: vec!["assets/logo.svg".into(), "../outside.txt".into(), "/etc/hosts".into()], ..PhaseReport::default() };
        let locked = lock_files(f, 3, Some(&report));
        assert_eq!(locked.keys().cloned().collect::<Vec<_>>(), ["assets/logo.svg", "photocraft/v1/poster.png"]);
        let mut approved = row(1, "poster", PhaseState::Approved);
        approved.locked_json = Some(serde_json::to_string(&locked).unwrap());
        assert!(changed_locks(f, &[approved.clone()]).is_empty());
        std::fs::write(f.join("assets/logo.svg"), b"svg2").unwrap();
        assert_eq!(changed_locks(f, &[approved.clone()]), ["assets/logo.svg"]);
        std::fs::remove_file(f.join("photocraft/v1/poster.png")).unwrap();
        assert_eq!(changed_locks(f, &[approved]), ["assets/logo.svg", "photocraft/v1/poster.png"]);
    }

    #[test]
    fn a_report_for_people() {
        let mut r = row(2, "voice", PhaseState::Review);
        r.iteration = 2;
        let report = PhaseReport { summary: "The voice-over.".into(), done: vec!["Fits".into()], ..PhaseReport::default() };
        let text = report_markdown(&r, "Voice", &report);
        assert_eq!(text, "# Phase 02 · voice — Voice (v2)\n\nThe voice-over.\n\n## Done\n\n- Fits\n\n## Not done\n\nNothing.\n");
        assert_eq!(label(2, "voice", 2), "Phase 02 voice (v2)");
        assert_eq!(phase_dir(2, "voice"), "phases/02-voice");
    }
}
