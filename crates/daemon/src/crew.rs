//! A crew: a message of a session with an agent per app that names several apps (or none) is done
//! by the apps' agents together. Its tasks share `batch_id`, the coordinator's task id:
//!
//! 1. the coordinator (`crew_role = coordinator`, the message's agent, permission `read`, no apps:
//!    the hub gives it no app's tools) answers with a plan: one ```json block of steps, each in
//!    one app, with the steps it needs ([`parse_plan`]);
//! 2. a plan that is not valid is sent back once ("The plan was not valid: …"), a second one fails
//!    the message ([`check_plan`], before the coordinator's end is stored);
//! 3. each step is a task of its app's lane (`crew_role = step`, `crew_step` = its id, `apps =
//!    [app]`, resuming that lane's conversation as any message for that app would). A step starts
//!    when the steps it needs are done (with their results and files in its prompt); steps that do
//!    not need each other run at once, as the scheduler's limits allow, but two of one app one after
//!    the other, so each goes on with the lane's latest conversation. A step whose needed step did
//!    not finish is skipped (`cancelled`, "skipped: step <id> failed");
//! 4. when every step has ended, the answer (`crew_role = merge`) goes on with the coordinator's
//!    conversation with every step's result; its final text is the message's answer.
//!
//! [`advance`] takes the message one move further each time one of its tasks ends; the session
//! stays busy until the answer has ended ([`open_message`]). Cancelling the coordinator cancels the
//! whole message ([`cancel_message`]).
//!
//! A step that failed or was cancelled can be resumed (`tasks.resume`, [`reopen`]): its message is
//! open again. Nothing of it is deleted: the steps skipped for it count as not made while it works
//! or once it is done ([`step_task`]), and an answer written before a step went on is not the
//! answer any more ([`answer_of`]), so the steps run and a new answer is written.
//!
//! The coordinator may instead answer with a quick quiz for the user (a ```craftcrew-questions
//! block, `craftcrew_proto::questions`): the message then ends there, with no step, and the user's
//! answers come as the next message, which the coordinator plans in the same conversation.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::PoisonError;

use craftcrew_core::config::load_config;
use craftcrew_core::permissions::resolve_permission;
use craftcrew_core::repo::{
    NewTask, Session, Task, TaskFilter, TaskOutcome, finish_task, finish_task_from, get_session, get_task, insert_task, list_tasks, session_tasks,
    set_task_crew, set_task_crew_session,
};
use craftcrew_proto::progress::{MessageProgress, PartProgress, Waits};
use craftcrew_proto::{AgentKind, CraftApp, PermissionMode, PermissionSource, RunMode, TaskKind, TaskState};
use serde::{Deserialize, Serialize};

use crate::Daemon;
use crate::sessions::{CrewPart, Lane, NewMessage, busy, insert_message, message_number};

/// `tasks.crew_role` of the coordinator's plan (and its one retry).
pub const COORDINATOR: &str = "coordinator";
/// `tasks.crew_role` of a step of the plan.
pub const STEP: &str = "step";
/// `tasks.crew_role` of the answer.
pub const MERGE: &str = "merge";
/// The most steps a plan may have.
pub const MAX_STEPS: usize = 8;
/// The characters of a step's result given to the steps that need it, and to the answer.
const RESULT_MAX: usize = 1500;
/// The characters of a step's prompt in the plan every step is shown.
const PLAN_PROMPT_MAX: usize = 200;
/// The files of the session folder the coordinator is shown by name, at most (the newest
/// results; the rest are counted by folder).
const FOLDER_FILES_MAX: usize = 60;

/// What the steps need of the message (`tasks.crew_json` of the coordinator).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Brief {
    /// The apps the plan may use: the message's, or every installed one.
    pub apps: Vec<CraftApp>,
    /// The message's own permission mode; `None`: each app's default.
    #[serde(default)]
    pub permission: Option<PermissionMode>,
    /// The message's own model; `None`: each lane's.
    #[serde(default)]
    pub model: Option<String>,
    /// The message's own effort; `None`: each lane's.
    #[serde(default)]
    pub effort: Option<String>,
}

/// The `app` of a step that works in no ArtCraft app: FFmpeg (the full build), the image tool
/// (`generate_image`, Codex's), narration, files. Video is cut, put together and rendered here.
pub const MEDIA_STEP: &str = "media";

/// One step of a plan, checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub id: String,
    /// The app it works in; `None`: a [`MEDIA_STEP`], in no app.
    pub app: Option<CraftApp>,
    pub prompt: String,
    pub needs: Vec<String>,
}

impl Step {
    /// The apps of its task: its app, or none.
    fn apps(&self) -> Vec<CraftApp> {
        self.app.into_iter().collect()
    }

    /// Its app's name, or what a media step works with.
    fn label(&self) -> &'static str {
        self.app.map_or("FFmpeg / image tool, no app", |a| a.display_name())
    }
}

/// A plan, as the coordinator writes it.
#[derive(Debug, Deserialize)]
struct RawPlan {
    #[serde(default)]
    steps: Vec<RawStep>,
}

#[derive(Debug, Deserialize)]
struct RawStep {
    #[serde(default)]
    id: String,
    #[serde(default)]
    app: String,
    #[serde(default)]
    prompt: String,
    #[serde(default)]
    needs: Vec<String>,
}

/// The plan in the coordinator's answer: its last ```json block (or the whole answer, when it is
/// only JSON), checked: 1 to [`MAX_STEPS`] steps, unique ids, apps from `allowed`, a prompt each,
/// `needs` naming other steps, no cycle. The error says what is wrong, for the coordinator.
pub fn parse_plan(text: &str, allowed: &[CraftApp]) -> Result<Vec<Step>, String> {
    let json = last_json_block(text).unwrap_or_else(|| text.trim());
    let raw: RawPlan = serde_json::from_str(json).map_err(|e| format!("there is no ```json block with a plan, or it is not valid JSON ({e})"))?;
    if raw.steps.is_empty() || raw.steps.len() > MAX_STEPS {
        return Err(format!("a plan has 1 to {MAX_STEPS} steps, this one has {}", raw.steps.len()));
    }
    let mut steps = Vec::new();
    let mut ids = BTreeSet::new();
    for s in raw.steps {
        let id = s.id.trim().to_owned();
        if id.is_empty() {
            return Err("every step needs an `id`".into());
        }
        if !ids.insert(id.clone()) {
            return Err(format!("the id `{id}` is used by more than one step"));
        }
        let app = if s.app.trim() == MEDIA_STEP {
            None
        } else {
            let app: CraftApp =
                s.app.trim().parse().map_err(|_| format!("step `{id}`: `{}` is not one of the apps: {}, {MEDIA_STEP}", s.app, ids_of(allowed)))?;
            if !allowed.contains(&app) {
                return Err(format!("step `{id}`: {} is not one of the apps of this message: {}, {MEDIA_STEP}", app.display_name(), ids_of(allowed)));
            }
            Some(app)
        };
        let prompt = s.prompt.trim().to_owned();
        if prompt.is_empty() {
            return Err(format!("step `{id}` has no `prompt`"));
        }
        steps.push(Step { id, app, prompt, needs: s.needs.iter().map(|n| n.trim().to_owned()).collect() });
    }
    for s in &steps {
        if let Some(missing) = s.needs.iter().find(|n| !ids.contains(n.as_str()) || **n == s.id) {
            return Err(format!("step `{}` needs `{missing}`, which is not another step of the plan", s.id));
        }
    }
    order(&steps)?;
    Ok(steps)
}

fn ids_of(apps: &[CraftApp]) -> String {
    apps.iter().map(|a| a.as_str()).collect::<Vec<_>>().join(", ")
}

/// The text of the last ```json block of `text`.
fn last_json_block(text: &str) -> Option<&str> {
    let start = text.rfind("```json")? + "```json".len();
    let rest = text.get(start..)?;
    let end = rest.find("```").unwrap_or(rest.len());
    rest.get(..end).map(str::trim)
}

/// The steps in an order where each comes after the ones it needs; an error names a cycle.
fn order(steps: &[Step]) -> Result<Vec<&Step>, String> {
    let mut done: BTreeSet<&str> = BTreeSet::new();
    let mut out = Vec::new();
    while out.len() < steps.len() {
        let next: Vec<&Step> = steps.iter().filter(|s| !done.contains(s.id.as_str()) && s.needs.iter().all(|n| done.contains(n.as_str()))).collect();
        if next.is_empty() {
            let stuck: Vec<&str> = steps.iter().filter(|s| !done.contains(s.id.as_str())).map(|s| s.id.as_str()).collect();
            return Err(format!("the steps {} need each other in a circle", stuck.join(", ")));
        }
        for s in next {
            done.insert(&s.id);
            out.push(s);
        }
    }
    Ok(out)
}

/// The tasks of the message `batch`, oldest first.
fn batch(d: &Daemon, batch: &str) -> Vec<Task> {
    let filter = TaskFilter { batch_id: Some(batch.to_owned()), ..TaskFilter::default() };
    let mut tasks = d.db.with(|c| list_tasks(c, &filter)).unwrap_or_default();
    tasks.sort_by_key(|t| t.created_at);
    tasks
}

fn role(t: &Task) -> Option<&str> {
    t.crew_role.as_deref()
}

/// A message done by a crew among a session's `tasks` that has not answered yet (its
/// coordinator), so the next message waits: the plan is done but its steps or its answer are
/// still to come.
pub fn open_message(tasks: &[Task]) -> Option<&Task> {
    let mut batches: BTreeMap<&str, Vec<&Task>> = BTreeMap::new();
    for t in tasks.iter().filter(|t| role(t).is_some()) {
        batches.entry(t.batch_id.as_deref().unwrap_or(&t.id)).or_default().push(t);
    }
    batches.into_values().find(|b| is_open(b)).and_then(|b| b.first().copied())
}

/// The message's tasks (oldest first) have not all ended, or its plan was made but not answered.
fn is_open(tasks: &[&Task]) -> bool {
    if tasks.iter().any(|t| busy(t.state)) {
        return true;
    }
    let Some(plan) = tasks.iter().rev().find(|t| role(t) == Some(COORDINATOR)) else { return false };
    // A coordinator that asked the user instead of planning ended the message: the answers come
    // as the next one.
    plan.state == TaskState::Done && !asks(plan) && !answer_of(tasks).is_some_and(|answer| answer.state.is_terminal())
}

/// The answer of the message `tasks` (oldest first): its latest, unless a step went on after it
/// was written (the user resumed a step: that one ended later, or a step skipped then was made
/// since) — that answer was written over what is no longer so, and a new one comes.
fn answer_of<'a>(tasks: &[&'a Task]) -> Option<&'a Task> {
    let answer = tasks.iter().rev().find(|t| role(t) == Some(MERGE)).copied()?;
    let since = |t: &&Task| t.created_at > answer.created_at || t.finished_at.is_some_and(|at| at > answer.created_at);
    (!tasks.iter().filter(|t| role(t) == Some(STEP)).any(since)).then_some(answer)
}

/// The coordinator answered the user itself instead of planning, so the message ended there with
/// no step: a quick quiz ([`craftcrew_proto::questions`]), or words — talk, or what it would do
/// with the question whether to start ([`craftcrew_proto::proposal`]). The user's next message
/// goes on in its conversation.
pub(crate) fn asks(coordinator: &Task) -> bool {
    // A message the user marked as talk only is answered, whatever its answer looks like: no step.
    coordinator.intent.as_deref() == Some(crate::sessions::INTENT_TALK) || coordinator.final_text.as_deref().is_some_and(answers_itself)
}

/// A coordinator's answer that is for the user, not a plan of steps.
fn answers_itself(text: &str) -> bool {
    craftcrew_proto::questions::parse(text).is_some() || craftcrew_proto::proposal::is_talk(text)
}

/// A coordinator ended with `final_text`: its second plan that is not valid fails the message
/// (the first gets another chance, [`advance`]). Called before the end is stored.
pub(crate) fn check_plan(d: &Daemon, task: &Task, state: &mut TaskState, final_text: Option<&str>, error: &mut Option<String>) {
    if role(task) != Some(COORDINATOR) || *state != TaskState::Done {
        return;
    }
    // Questions for the user, or an answer in words, are not a plan that is not valid.
    if final_text.is_some_and(answers_itself) || task.intent.as_deref() == Some(crate::sessions::INTENT_TALK) {
        return;
    }
    let Some(batch_id) = task.batch_id.as_deref() else { return };
    let tries = batch(d, batch_id).iter().filter(|t| role(t) == Some(COORDINATOR)).count();
    let Some(brief) = brief(d, batch_id) else { return };
    if tries < 2 {
        return;
    }
    // Its answer stays as what it said.
    if let Err(why) = parse_plan(final_text.unwrap_or_default(), &brief.apps) {
        log::warn!("task {}: the coordinator's plan is still not valid: {why}", task.id);
        *state = TaskState::Failed;
        *error = Some(format!("The coordinator's plan was not valid twice, so nothing was done: {why}."));
    }
}

/// What the coordinator `batch` was told the message needs.
fn brief(d: &Daemon, batch: &str) -> Option<Brief> {
    let coordinator = d.db.with(|c| get_task(c, batch)).ok()??;
    serde_json::from_str(coordinator.crew_json.as_deref()?).ok()
}

/// At the daemon's start: every crew's message that has not answered and has nothing running takes
/// its next move (the daemon stopped between the end of one of its tasks and the next one).
pub fn reconcile(d: &Daemon) {
    for s in d.db.with(craftcrew_core::repo::list_sessions).unwrap_or_default() {
        let tasks = d.db.with(|c| session_tasks(c, &s.id)).unwrap_or_default();
        if tasks.iter().any(|t| busy(t.state)) {
            continue;
        }
        if let Some(coordinator) = open_message(&tasks) {
            log::info!("session {}: message {} goes on after the restart", s.id, coordinator.id);
            advance(d, &coordinator.id);
        }
    }
}

/// The apps of the message `task` coordinates.
pub(crate) fn message_apps(d: &Daemon, task: &Task) -> Vec<CraftApp> {
    brief(d, task.batch_id.as_deref().unwrap_or(&task.id)).map(|b| b.apps).unwrap_or_default()
}

/// One of the message's tasks ended: take the message one move further — another try at the plan,
/// the steps whose needs are done, the skipped ones, the answer.
pub(crate) fn advance(d: &Daemon, task_id: &str) {
    let Ok(Some(task)) = d.db.with(|c| get_task(c, task_id)) else { return };
    let (Some(_), Some(batch_id)) = (role(&task), task.batch_id.clone()) else { return };
    let _guard = d.crew_lock.lock().unwrap_or_else(PoisonError::into_inner);
    if let Err(e) = advance_batch(d, &batch_id) {
        // The message cannot go on: it fails, so the session is free again.
        log::warn!("message {batch_id}: {e}");
        let tasks = batch(d, &batch_id);
        if let Some(plan) = tasks.iter().rev().find(|t| role(t) == Some(COORDINATOR) && t.state == TaskState::Done) {
            let outcome = TaskOutcome {
                state: TaskState::Failed,
                final_text: plan.final_text.clone(),
                error: Some(format!("The crew could not go on: {e}")),
                usage: plan.usage.clone(),
            };
            // Its plan had ended well: failed now, with the message.
            if d.db.with(|c| finish_task_from(c, &plan.id, &[TaskState::Done], &outcome)).unwrap_or(false) {
                crate::runner::push_task(d, &plan.id);
            }
        }
    }
}

fn advance_batch(d: &Daemon, batch_id: &str) -> Result<(), String> {
    // A cancelled message takes no more moves: a plan that ended well just as it was cancelled is
    // cancelled with it, so no step and no answer starts.
    if d.crew_cancelled.lock().unwrap_or_else(PoisonError::into_inner).contains(batch_id) {
        cancel_plans(d, &batch(d, batch_id))?;
        return Ok(());
    }
    let tasks = batch(d, batch_id);
    let coordinators: Vec<&Task> = tasks.iter().filter(|t| role(t) == Some(COORDINATOR)).collect();
    let Some(plan_task) = coordinators.last() else { return Ok(()) };
    // Planning, failed or cancelled (a cancelled message has its coordinators cancelled), or it
    // asked the user (the answers come as the next message): nothing to do.
    if plan_task.state != TaskState::Done || answer_of(&tasks.iter().collect::<Vec<_>>()).is_some() || asks(plan_task) {
        return Ok(());
    }
    let brief = brief(d, batch_id).ok_or("the coordinator has no brief")?;
    let config = load_config(&d.paths).map_err(|e| e.to_string())?;
    let first = coordinators.first().copied().unwrap_or(plan_task);
    let s = session_of(d, first)?;
    let steps = match parse_plan(plan_task.final_text.as_deref().unwrap_or_default(), &brief.apps) {
        Ok(steps) => steps,
        Err(why) if coordinators.len() < 2 => {
            log::info!("message {batch_id}: the plan is not valid ({why}); asking the coordinator once more");
            let prompt = format!("The plan was not valid: {why}. Answer with the corrected JSON only.");
            let earlier = session_tasks_of(d, &s)?;
            new_part(
                d,
                &config,
                &s,
                &earlier,
                plan_task,
                COORDINATOR,
                None,
                plan_task.apps.clone(),
                prompt,
                Lane::Exact { session: plan_task.session_id.clone(), name: crate::sessions::LANE_COORDINATOR.to_owned() },
            )?;
            return Ok(());
        }
        // A second plan that is not valid failed its coordinator already (`check_plan`).
        Err(_) => return Ok(()),
    };
    let n = message_number(&session_tasks_of(d, &s)?, first);
    // Over and over: a skipped step may skip the ones that need it.
    loop {
        let tasks = batch(d, batch_id);
        let of = |id: &str| step_task(&tasks, id);
        let mut changed = false;
        for step in &steps {
            if of(&step.id).is_some() {
                continue;
            }
            let needed: Vec<Option<&Task>> = step.needs.iter().map(|n| of(n)).collect();
            // A limited step goes on by itself: only one that ended otherwise than done fails it.
            if let Some(failed) = step.needs.iter().zip(&needed).find(|(_, t)| t.is_some_and(|t| !busy(t.state) && t.state != TaskState::Done)) {
                skip(d, &s, plan_task, step, failed.0)?;
                changed = true;
                continue;
            }
            if !needed.iter().all(|t| t.is_some_and(|t| t.state == TaskState::Done)) {
                continue;
            }
            // One of its app (or one media step) at a time: the next goes on with the lane's latest conversation.
            if tasks.iter().any(|t| role(t) == Some(STEP) && t.apps == step.apps() && busy(t.state)) {
                continue;
            }
            // `agy` reads which hub it talks to from a file in the folder it works in, and a
            // session's steps share that folder: two at once would find each other's.
            if plan_task.agent == Some(AgentKind::Gemini) && tasks.iter().any(|t| role(t) == Some(STEP) && busy(t.state)) {
                continue;
            }
            let prompt = step_prompt(&s, &steps, step, n, &tasks, &first.prompt);
            let (permission, source) = resolve_permission(brief.permission, None, &step.apps(), &config);
            let earlier = session_tasks_of(d, &s)?;
            insert_message(
                d,
                &config,
                NewMessage {
                    s: &s,
                    earlier: &earlier,
                    agent: plan_task.agent.unwrap_or(AgentKind::Claude),
                    apps: step.apps(),
                    prompt,
                    lane: step.app.map_or(Lane::Media, Lane::App),
                    fresh: None,
                    permission,
                    source: source.as_str().to_owned(),
                    model: brief.model.clone(),
                    effort: brief.effort.clone(),
                    max_turns: first.max_turns,
                    folders: first.folders.clone(),
                    crew: Some(CrewPart { role: STEP, batch: Some(batch_id), step: Some(&step.id), json: None }),
                    parent: Some(batch_id.to_owned()),
                    intent: None,
                    // A crew that does a phase: every part of it is that phase's.
                    phase: crate::phases::part_of(first),
                    // Each step's agent is told of the template's brief and reads it itself.
                    template: first.template.clone(),
                },
            )?;
            // The next step is chosen with this one in the list (its app, its agent, are taken).
            changed = true;
            break;
        }
        if !changed {
            break;
        }
    }
    // Every step ended: the answer, in the coordinator's conversation.
    let tasks = batch(d, batch_id);
    let ended = steps.iter().all(|step| step_task(&tasks, &step.id).is_some_and(|t| !busy(t.state)));
    if ended {
        let mut prompt = merge_prompt(&s, &steps, n, first, &tasks);
        // A phase of work in phases ends with its report.
        if let Some(note) = crate::phases::merge_note(first) {
            prompt.push_str(&note);
        }
        let earlier = session_tasks_of(d, &s)?;
        new_part(
            d,
            &config,
            &s,
            &earlier,
            plan_task,
            MERGE,
            None,
            Vec::new(),
            prompt,
            Lane::Exact { session: plan_task.session_id.clone(), name: crate::sessions::LANE_COORDINATOR.to_owned() },
        )?;
    }
    Ok(())
}

fn session_of(d: &Daemon, task: &Task) -> Result<Session, String> {
    let id = task.crew_session.as_deref().ok_or("the message is in no session")?;
    d.db.with(|c| get_session(c, id)).map_err(|e| e.to_string())?.ok_or_else(|| format!("no session \"{id}\""))
}

fn session_tasks_of(d: &Daemon, s: &Session) -> Result<Vec<Task>, String> {
    d.db.with(|c| session_tasks(c, &s.id)).map_err(|e| e.to_string())
}

/// A coordinator's retry or the answer: in the coordinator's conversation, with its model.
#[allow(clippy::too_many_arguments)]
fn new_part(
    d: &Daemon,
    config: &craftcrew_core::config::Config,
    s: &Session,
    earlier: &[Task],
    plan_task: &Task,
    role: &str,
    step: Option<&str>,
    apps: Vec<CraftApp>,
    prompt: String,
    lane: Lane,
) -> Result<Task, String> {
    let batch_id = plan_task.batch_id.clone().unwrap_or_else(|| plan_task.id.clone());
    insert_message(
        d,
        config,
        NewMessage {
            s,
            earlier,
            agent: plan_task.agent.unwrap_or(AgentKind::Claude),
            apps,
            prompt,
            lane,
            fresh: None,
            permission: PermissionMode::Read,
            source: PermissionSource::Explicit.as_str().to_owned(),
            model: plan_task.model.clone(),
            effort: plan_task.effort.clone(),
            max_turns: plan_task.max_turns,
            folders: plan_task.folders.clone(),
            crew: Some(CrewPart { role, batch: Some(&batch_id), step, json: None }),
            parent: Some(batch_id.clone()),
            intent: None,
            phase: crate::phases::part_of(plan_task),
            template: None,
        },
    )
}

/// Why a step that was skipped ended: the step it needed, `failed`, did not finish.
fn skipped(failed: &str) -> String {
    format!("{SKIPPED}{failed}{SKIPPED_END}")
}

const SKIPPED: &str = "skipped: step ";
const SKIPPED_END: &str = " failed";

/// The step `t` was skipped for ([`skip`]): it never ran, and says which step it needed.
fn skipped_for(t: &Task) -> Option<&str> {
    if t.state != TaskState::Cancelled || t.started_at.is_some() {
        return None;
    }
    t.error.as_deref()?.strip_prefix(SKIPPED)?.strip_suffix(SKIPPED_END)
}

/// A step whose needed step did not finish: ended at once, `cancelled`, with why.
fn skip(d: &Daemon, s: &Session, plan_task: &Task, step: &Step, failed: &str) -> Result<(), String> {
    let batch_id = plan_task.batch_id.clone().unwrap_or_else(|| plan_task.id.clone());
    let outcome = TaskOutcome { state: TaskState::Cancelled, final_text: None, error: Some(skipped(failed)), usage: None };
    // Inserted ended, in one go: the scheduler never sees it waiting.
    let task =
        d.db.transaction(|tx| {
            let new = NewTask {
                batch_id: None,
                kind: TaskKind::Agent,
                mode: Some(RunMode::Single),
                apps: step.apps(),
                agent: plan_task.agent,
                permission: PermissionMode::Read,
                permission_source: Some(PermissionSource::Explicit.as_str().to_owned()),
                prompt: step.prompt.clone(),
                workdir: Some(s.workdir.clone()),
                parent_task_id: Some(batch_id.clone()),
            };
            let task = insert_task(tx, &new)?;
            set_task_crew_session(tx, &task.id, &s.id)?;
            set_task_crew(tx, &task.id, STEP, &batch_id, Some(&step.id), None)?;
            finish_task(tx, &task.id, &outcome)?;
            Ok(task)
        })
        .map_err(|e| e.to_string())?;
    crate::sessions::journal(d, &task.id, &outcome);
    crate::runner::push_task(d, &task.id);
    crate::sessions::push(d, &s.id);
    log::info!("message {batch_id}: step {} skipped (step {failed} failed)", step.id);
    Ok(())
}

/// The plan as every step is shown it.
fn plan_lines(steps: &[Step]) -> String {
    steps
        .iter()
        .map(|s| {
            let needs = if s.needs.is_empty() {
                String::new()
            } else {
                format!(", needs {}", s.needs.iter().map(|n| format!("`{n}`")).collect::<Vec<_>>().join(", "))
            };
            format!("- `{}` ({}{needs}): {}", s.id, s.label(), cut(&s.prompt, PLAN_PROMPT_MAX))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The result of the step task `t` of message `n`, with the files it made in the session folder:
/// its own in the message's results manifest (written when it ended), the results first — not
/// what another step working at the same time made.
fn result_of(s: &Session, n: usize, t: &Task) -> String {
    let text = match (&t.final_text, &t.error) {
        (Some(text), _) if !text.trim().is_empty() => cut(text, RESULT_MAX),
        (_, Some(error)) => format!("It did not finish: {}", cut(error, 300)),
        _ => format!("(no answer; {})", t.state.label()),
    };
    let files = craftcrew_core::results::files_line(&crate::sessions::results_of(s, n, &t.id));
    format!("{text}\n\nFiles it made or changed: {files}")
}

/// The task that stands for step `id` of the message `tasks`: its latest. One that only says the
/// step was skipped stands for it while the step it was skipped for is still not done; once that
/// step works again or is done (the user resumed it), the skipped step counts as not made yet, so
/// it is made when its turn comes.
fn step_task<'a>(tasks: &'a [Task], id: &str) -> Option<&'a Task> {
    step_task_within(tasks, id, MAX_STEPS)
}

/// [`step_task`]; `depth`: how many skipped steps in a row are followed (a plan has no circle, but
/// what the tasks say is read from the database).
fn step_task_within<'a>(tasks: &'a [Task], id: &str, depth: usize) -> Option<&'a Task> {
    let latest = tasks.iter().rfind(|t| role(t) == Some(STEP) && t.crew_step.as_deref() == Some(id))?;
    let Some(needed) = skipped_for(latest).filter(|needed| *needed != id && depth > 0) else { return Some(latest) };
    let still_failed = step_task_within(tasks, needed, depth - 1).is_some_and(|t| !busy(t.state) && t.state != TaskState::Done);
    still_failed.then_some(latest)
}

/// How far the crew's message `tasks` (oldest first) is ([`MessageProgress`]): its steps done of
/// those the plan has, and the parts that have not ended — the plan while it is made, each step
/// that works or waits (one that was not started yet says what for: the steps it needs, or its
/// app, where another step works), the answer while it is written. `part`: a task as a part.
pub(crate) fn progress(tasks: &[Task], part: &dyn Fn(&Task, String) -> PartProgress) -> MessageProgress {
    let coordinators: Vec<&Task> = tasks.iter().filter(|t| role(t) == Some(COORDINATOR)).collect();
    let brief: Option<Brief> = coordinators.first().and_then(|c| serde_json::from_str(c.crew_json.as_deref()?).ok());
    let plan = coordinators.last().filter(|c| c.state == TaskState::Done && !asks(c));
    let steps = plan.zip(brief).and_then(|(c, brief)| parse_plan(c.final_text.as_deref().unwrap_or_default(), &brief.apps).ok()).unwrap_or_default();
    let mut progress = MessageProgress { done: 0, total: u32::try_from(steps.len()).unwrap_or(u32::MAX), parts: Vec::new() };
    progress.parts.extend(coordinators.iter().filter(|c| busy(c.state)).map(|c| part(c, "plan".to_owned())));
    // The apps of the steps that are made next: one step of an app at a time, in the plan's order.
    let mut next_in: Vec<Option<CraftApp>> = Vec::new();
    for step in &steps {
        let name = format!("step {}", step.id);
        match step_task(tasks, &step.id) {
            Some(t) if busy(t.state) => progress.parts.push(part(t, name)),
            // Ended: done, or failed or skipped — those are not done and not to come.
            Some(t) => progress.done += u32::from(t.state == TaskState::Done),
            None => {
                let unmet: Vec<String> =
                    step.needs.iter().filter(|n| !step_task(tasks, n).is_some_and(|t| t.state == TaskState::Done)).cloned().collect();
                // One step of an app at a time (`advance_batch`): the app has a step at work, or
                // a step before this one in the plan is made first (between two moves of the
                // crew neither has a task yet, and only the first is about to start).
                let in_app = || tasks.iter().find(|t| role(t) == Some(STEP) && t.apps == step.apps() && busy(t.state));
                let waits = if !unmet.is_empty() {
                    Some(Waits::Steps { ids: unmet })
                } else if let Some(t) = in_app() {
                    match step.app {
                        Some(app) => Some(Waits::App { app, by: Some(t.id.clone()) }),
                        // A media step waits for the media step at work.
                        None => Some(Waits::Steps { ids: t.crew_step.iter().cloned().collect() }),
                    }
                } else if next_in.contains(&step.app) {
                    step.app.map(|app| Waits::App { app, by: None })
                } else {
                    next_in.push(step.app);
                    None
                };
                progress.parts.push(PartProgress {
                    task: None,
                    name,
                    app: step.app,
                    agent: plan.and_then(|c| c.agent),
                    state: TaskState::Queued,
                    tool: None,
                    in_call: false,
                    idle_s: None,
                    stalled: false,
                    waits,
                });
            }
        }
    }
    progress.parts.extend(tasks.iter().filter(|t| role(t) == Some(MERGE) && busy(t.state)).map(|t| part(t, "answer".to_owned())));
    progress
}

/// The characters of the user's message every step is shown.
const USER_MESSAGE_MAX: usize = 4000;

/// A step's prompt: its own, where it is in the plan, the user's message in their own words (the
/// coordinator's prompt is its reading of it: the exact wording, the language and what came with
/// a template are in the message itself), and the results of the steps it needs.
fn step_prompt(s: &Session, steps: &[Step], step: &Step, n: usize, tasks: &[Task], user: &str) -> String {
    let quoted: String = cut(user, USER_MESSAGE_MAX).lines().map(|l| format!("> {l}\n")).collect();
    let mut text = format!(
        "{}\n\nThis is step `{}` of message {n} of this session; the whole plan:\n\n{}\n\nThe user's message, in their own words (your \
         step is your part of it; texts in the result keep the user's wording and language):\n\n{quoted}",
        step.prompt,
        step.id,
        plan_lines(steps)
    );
    for need in &step.needs {
        let app = steps.iter().find(|s| &s.id == need).map_or("", Step::label);
        if let Some(t) = step_task(tasks, need) {
            text.push_str(&format!("\nThe result of step `{need}` ({app}):\n\n{}\n", result_of(s, n, t)));
        }
    }
    text
}

/// The answer's prompt: every step's result, and what to write.
fn merge_prompt(s: &Session, steps: &[Step], n: usize, first: &Task, tasks: &[Task]) -> String {
    let mut text = String::from("The steps of your plan have ended.\n");
    for step in steps {
        let Some(t) = step_task(tasks, &step.id) else { continue };
        text.push_str(&format!("\n### Step `{}` ({}) — {}\n\n{}\n", step.id, step.label(), t.state.label(), result_of(s, n, t)));
    }
    text.push_str(&format!(
        "\nNow write the answer to the user's message (\"{}\"): what was done, where the files are (in the session folder) and what did not \
         work. Plain text for the user, in the language their message is written in, no JSON and no plan.",
        cut(&first.prompt, 2000)
    ));
    text
}

/// "`photocraft/v3`, `filmcraft/v1`": the version folder each app of the message saves its
/// results in (the next of each app, until a step of it chooses it; [`craftcrew_core::layout`]).
fn results_names(d: &Daemon, task: &Task, apps: &[CraftApp]) -> String {
    let Some((folder, n)) = crate::sessions::message_of(d, task) else { return "`<app>/v1`".to_owned() };
    let names: Vec<String> = apps.iter().map(|a| format!("`{}`", craftcrew_core::layout::app_results_name(&folder, n, *a))).collect();
    if names.is_empty() { "`<app>/v<K>`".to_owned() } else { names.join(", ") }
}

/// The instructions of the coordinator (and its answer): its role and rules, the apps it may
/// plan for, the session's journal entries it does not remember, the files in the folder.
pub(crate) fn instructions(d: &Daemon, task: &Task) -> String {
    let batch_id = task.batch_id.as_deref().unwrap_or(&task.id);
    let apps = brief(d, batch_id).map(|b| b.apps).unwrap_or_default();
    let folder = task.workdir.clone().unwrap_or_default();
    let names: Vec<&str> = apps.iter().map(|a| a.display_name()).collect();
    let mut text = craftcrew_core::runner::COORDINATOR_PROMPT
        .replace("{apps}", &names.join(", "))
        .replace("{app_ids}", &ids_of(&apps))
        .replace("{folder}", &folder.display().to_string())
        .replace("{results}", &results_names(d, task, &apps))
        .replace("{max_steps}", &MAX_STEPS.to_string());
    if task.fresh_reason.is_some() {
        text.push_str(&format!("\n{}\n", craftcrew_core::runner::FRESH_START));
    }
    let tasks = task.crew_session.as_deref().and_then(|id| d.db.with(|c| session_tasks(c, id)).ok()).unwrap_or_default();
    let mut remembered = BTreeSet::from([task.id.clone()]);
    if let Some(own) = &task.session_id {
        remembered.extend(tasks.iter().filter(|t| t.session_id.as_ref() == Some(own)).map(|t| t.id.clone()));
    }
    let journal = std::fs::read_to_string(folder.join(craftcrew_core::journal::FILE)).ok();
    if let Some(entries) = journal.as_deref().and_then(|j| craftcrew_core::journal::tail(j, &remembered, craftcrew_core::journal::TAIL_MAX)) {
        text.push_str(&format!(
            "\n## Session journal\n\n`{}` in the session folder is CraftCrew's journal of this session: what the agents did, with which files. \
             Its newest entries you do not remember:\n\n{entries}\n",
            craftcrew_core::journal::FILE
        ));
    }
    // The newest results by name, whatever else is there: a folder full of pieces (frames, cut-outs)
    // is counted, so it never hides what the next steps build on.
    if let Some(list) = craftcrew_core::results::overview(&folder, FOLDER_FILES_MAX) {
        text.push_str(&format!(
            "\n## Files in the session folder\n\nThe results first (in the apps' version folders), the newest at the top; then everything else, \
             by folder:\n\n{list}\n"
        ));
    }
    text
}

/// `tasks.cancel` of a coordinator: the whole message — its coordinators (a finished plan too, so
/// nothing more starts) and every one of its tasks that has not ended. `false`: nothing was open.
/// The message is marked cancelled first, under the lock its moves are taken with: whatever of it
/// ends while its tasks are stopped (its plan, a step) starts nothing more.
pub(crate) fn cancel_message(d: &Daemon, coordinator: &Task) -> Result<bool, String> {
    let batch_id = coordinator.batch_id.clone().unwrap_or_else(|| coordinator.id.clone());
    let open: Vec<Task> = {
        let _guard = d.crew_lock.lock().unwrap_or_else(PoisonError::into_inner);
        let tasks = batch(d, &batch_id);
        if !is_open(&tasks.iter().collect::<Vec<_>>()) {
            return Ok(false);
        }
        d.crew_cancelled.lock().unwrap_or_else(PoisonError::into_inner).insert(batch_id.clone());
        cancel_plans(d, &tasks)?;
        tasks.into_iter().filter(|t| busy(t.state)).collect()
    };
    log::info!("message {batch_id}: cancelled ({} of its tasks still open)", open.len());
    for t in open {
        if let Err(e) = crate::runner::cancel_one(d, &t.id) {
            log::warn!("message {batch_id}: task {}: {e}", t.id);
        }
    }
    Ok(true)
}

/// A task of a cancelled message is resumed by the user: the message may go on again.
pub(crate) fn resumed(d: &Daemon, task: &Task) {
    if let (Some(_), Some(batch_id)) = (role(task), task.batch_id.as_deref()) {
        d.crew_cancelled.lock().unwrap_or_else(PoisonError::into_inner).remove(batch_id);
    }
}

/// Whether the step `task` of a session's `tasks` (oldest first) may be resumed: only a step of
/// the session's latest message. Its message goes on from it and gets a new answer; an earlier
/// message was answered and built on, and a new answer to it would be the session's last word.
pub(crate) fn can_reopen(tasks: &[Task], task: &Task) -> Result<(), String> {
    if role(task) != Some(STEP) {
        return Ok(());
    }
    let key = crate::sessions::message_key_of(task);
    let Some(last) = tasks.last().filter(|last| crate::sessions::message_key_of(last) != key) else { return Ok(()) };
    let session = task.crew_session.as_deref().unwrap_or("<SESSION>");
    Err(format!(
        "task {} is a step of message {} of its session, and the session has gone on since (message {}), so it cannot go on; send a new message \
         that says what to do again (`craftcrew session send --id {session} \"…\"`)",
        task.id,
        message_number(tasks, task),
        message_number(tasks, last),
    ))
}

/// `tasks.resume` of the step `task` (ended; [`can_reopen`] allowed it; the session's lock is
/// held): the step goes back in the queue and its message is open again. A plan that was made and
/// then cancelled or failed with its message is a plan again, so the message goes on when the step
/// ends: the steps skipped for it are made, and a new answer is written ([`step_task`],
/// [`answer_of`]). `false`: the step was not in a state to go back in the queue.
pub(crate) fn reopen(d: &Daemon, task: &Task) -> Result<bool, String> {
    let Some(batch_id) = task.batch_id.clone() else {
        return d.db.with(|c| craftcrew_core::repo::requeue_task(c, &task.id)).map_err(|e| e.to_string());
    };
    let _guard = d.crew_lock.lock().unwrap_or_else(PoisonError::into_inner);
    let tasks = batch(d, &batch_id);
    let apps = brief(d, &batch_id).map(|b| b.apps).unwrap_or_default();
    // The plan the message goes on with: its latest, if that is one.
    let plan = tasks
        .iter()
        .rev()
        .find(|t| role(t) == Some(COORDINATOR))
        .filter(|t| matches!(t.state, TaskState::Cancelled | TaskState::Failed))
        .filter(|t| t.final_text.as_deref().is_some_and(|text| parse_plan(text, &apps).is_ok()));
    let requeued =
        d.db.transaction(|tx| {
            if !craftcrew_core::repo::requeue_task(tx, &task.id)? {
                return Ok(false);
            }
            if let Some(plan) = plan {
                let outcome = TaskOutcome { state: TaskState::Done, final_text: plan.final_text.clone(), error: None, usage: plan.usage.clone() };
                finish_task_from(tx, &plan.id, &[TaskState::Cancelled, TaskState::Failed], &outcome)?;
            }
            Ok(true)
        })
        .map_err(|e| e.to_string())?;
    if requeued {
        d.crew_cancelled.lock().unwrap_or_else(PoisonError::into_inner).remove(&batch_id);
        if let Some(plan) = plan {
            crate::runner::push_task(d, &plan.id);
        }
        log::info!("message {batch_id}: step {} goes on; the message is open again", task.crew_step.as_deref().unwrap_or("?"));
    }
    Ok(requeued)
}

/// The finished plans among a cancelled message's `tasks` are cancelled with it.
fn cancel_plans(d: &Daemon, tasks: &[Task]) -> Result<(), String> {
    for t in tasks.iter().filter(|t| role(t) == Some(COORDINATOR) && t.state == TaskState::Done) {
        let outcome =
            TaskOutcome { state: TaskState::Cancelled, final_text: t.final_text.clone(), error: Some("cancelled".into()), usage: t.usage.clone() };
        if d.db.with(|c| finish_task_from(c, &t.id, &[TaskState::Done], &outcome)).map_err(|e| e.to_string())? {
            crate::runner::push_task(d, &t.id);
        }
    }
    Ok(())
}

/// At most `max` characters of `text`, trimmed, marked when cut.
fn cut(text: &str, max: usize) -> String {
    let text = text.trim();
    if text.chars().count() <= max { text.to_owned() } else { format!("{}…", text.chars().take(max).collect::<String>()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOTH: &[CraftApp] = &[CraftApp::VectorCraft, CraftApp::PhotoCraft];

    /// A task of a crew's message, made at `at`.
    fn part(id: &str, role: &str, step: Option<&str>, app: Option<CraftApp>, state: TaskState, at: i64) -> Task {
        Task {
            id: id.into(),
            batch_id: Some("c1".into()),
            kind: TaskKind::Agent,
            mode: None,
            apps: app.into_iter().collect(),
            agent: Some(AgentKind::Claude),
            permission: PermissionMode::Standard,
            permission_source: None,
            prompt: String::new(),
            state,
            session_id: None,
            workdir: None,
            parent_task_id: None,
            created_at: at,
            started_at: None,
            finished_at: None,
            final_text: None,
            error: None,
            usage: None,
            model: None,
            effort: None,
            max_turns: None,
            headless: false,
            folders: Vec::new(),
            crew_session: Some("s1".into()),
            fresh_reason: None,
            crew_role: Some(role.into()),
            crew_step: step.map(str::to_owned),
            crew_json: None,
            lane: None,
            intent: None,
            phase: None,
            template: None,
            end_reason: None,
            auto_continued: 0,
        }
    }

    /// The progress of a crew's message at every point between its moves: also where a step has
    /// ended and the next one's task is not made yet, or is made and not started.
    #[test]
    fn the_progress_of_a_crew_between_its_moves() {
        use CraftApp::{PhotoCraft, VectorCraft};
        let plan = r#"```json
{"steps": [
  {"id": "logo", "app": "vectorcraft", "prompt": "Draw the logo.", "needs": []},
  {"id": "icon", "app": "vectorcraft", "prompt": "Draw the icon.", "needs": []},
  {"id": "poster", "app": "photocraft", "prompt": "Place both.", "needs": ["logo", "icon"]}
]}
```"#;
        let coordinator = |state: TaskState| {
            let mut c = part("c1", COORDINATOR, None, None, state, 1);
            c.crew_json = serde_json::to_string(&Brief { apps: BOTH.to_vec(), permission: None, model: None, effort: None }).ok();
            c.final_text = (state == TaskState::Done).then(|| plan.to_owned());
            c
        };
        let as_part = |t: &Task, name: String| PartProgress {
            task: Some(t.id.clone()),
            name,
            app: t.apps.first().copied(),
            agent: t.agent,
            state: t.state,
            tool: None,
            in_call: false,
            idle_s: None,
            stalled: false,
            waits: None,
        };
        // (name, has a task, its state, what it waits for) of each part that has not ended.
        let told = |tasks: &[Task]| {
            let p = progress(tasks, &as_part);
            let parts: Vec<(String, bool, TaskState, Option<Waits>)> =
                p.parts.into_iter().map(|p| (p.name, p.task.is_some(), p.state, p.waits)).collect();
            (p.done, p.total, parts)
        };
        let steps = |ids: Vec<&str>| Some(Waits::Steps { ids: ids.into_iter().map(str::to_owned).collect() });
        let in_vector = |by: Option<&str>| Some(Waits::App { app: VectorCraft, by: by.map(str::to_owned) });
        let (queued, running, done) = (TaskState::Queued, TaskState::Running, TaskState::Done);
        let step = |id: &str, app: CraftApp, state: TaskState, at: i64| part(id, STEP, Some(id), Some(app), state, at);

        // The plan is being made: no steps to count.
        assert_eq!(told(&[coordinator(running)]), (0, 0, vec![("plan".to_owned(), true, running, None)]));
        // The plan is done and no step is made yet: the first of an app is about to start, the
        // second of that app waits for it — never both "about to start".
        assert_eq!(
            told(&[coordinator(done)]),
            (
                0,
                3,
                vec![
                    ("step logo".to_owned(), false, queued, None),
                    ("step icon".to_owned(), false, queued, in_vector(None)),
                    ("step poster".to_owned(), false, queued, steps(vec!["logo", "icon"])),
                ]
            )
        );
        // The first step is made and waits in the queue, then runs: the app is its.
        for state in [queued, running] {
            assert_eq!(
                told(&[coordinator(done), step("logo", VectorCraft, state, 2)]),
                (
                    0,
                    3,
                    vec![
                        ("step logo".to_owned(), true, state, None),
                        ("step icon".to_owned(), false, queued, in_vector(Some("logo"))),
                        ("step poster".to_owned(), false, queued, steps(vec!["logo", "icon"])),
                    ]
                )
            );
        }
        // It has ended and the next one is not made yet: counted, and the next is about to start.
        assert_eq!(
            told(&[coordinator(done), step("logo", VectorCraft, done, 2)]),
            (1, 3, vec![("step icon".to_owned(), false, queued, None), ("step poster".to_owned(), false, queued, steps(vec!["icon"]))])
        );
        assert_eq!(
            told(&[coordinator(done), step("logo", VectorCraft, done, 2), step("icon", VectorCraft, running, 3)]),
            (1, 3, vec![("step icon".to_owned(), true, running, None), ("step poster".to_owned(), false, queued, steps(vec!["icon"]))])
        );
        // Every step is done: the answer is not made yet, then it is written.
        let all =
            vec![coordinator(done), step("logo", VectorCraft, done, 2), step("icon", VectorCraft, done, 3), step("poster", PhotoCraft, done, 4)];
        assert_eq!(told(&all), (3, 3, Vec::new()));
        let mut merging = all;
        merging.push(part("m1", MERGE, None, None, running, 5));
        assert_eq!(told(&merging), (3, 3, vec![("answer".to_owned(), true, running, None)]));
    }

    #[test]
    fn a_plan_from_the_last_json_block() {
        let text = "First a draft:\n```json\n{\"steps\": []}\n```\nBetter:\n```json\n{\"steps\": [\
            {\"id\": \"logo\", \"app\": \"vectorcraft\", \"prompt\": \"Draw a logo, save logo.svg\", \"needs\": []},\
            {\"id\": \"poster\", \"app\": \"photocraft\", \"prompt\": \"Place logo.svg\", \"needs\": [\"logo\"]}], \"note\": \"two steps\"}\n```";
        let steps = parse_plan(text, BOTH).unwrap();
        assert_eq!(
            steps.iter().map(|s| (s.id.as_str(), s.app)).collect::<Vec<_>>(),
            [("logo", Some(CraftApp::VectorCraft)), ("poster", Some(CraftApp::PhotoCraft))]
        );
        assert_eq!(steps[1].needs, ["logo"]);
        // JSON alone, without a block (a corrected answer).
        assert!(parse_plan(r#"{"steps": [{"id": "a", "app": "vectorcraft", "prompt": "x"}]}"#, BOTH).is_ok());
    }

    /// A video is put together in a media step, with no app: it runs in the media lane.
    #[test]
    fn a_media_step_works_in_no_app() {
        let steps = parse_plan(
            r#"{"steps": [{"id": "frames", "app": "media", "prompt": "Generate the key frames"},
                          {"id": "logo", "app": "vectorcraft", "prompt": "Draw the logo"},
                          {"id": "video", "app": "media", "prompt": "Cut the video with FFmpeg", "needs": ["frames", "logo"]}]}"#,
            BOTH,
        )
        .unwrap();
        assert_eq!(steps.iter().map(|s| s.app).collect::<Vec<_>>(), [None, Some(CraftApp::VectorCraft), None]);
        assert!(steps[0].apps().is_empty());
        assert_eq!(steps[0].label(), "FFmpeg / image tool, no app");
        assert!(plan_lines(&steps).contains("- `video` (FFmpeg / image tool, no app, needs `frames`, `logo`)"));
    }

    /// The example the coordinator is shown is a plan.
    #[test]
    fn the_coordinators_example_is_a_plan() {
        let steps = parse_plan(craftcrew_core::runner::COORDINATOR_PROMPT, BOTH).unwrap();
        assert_eq!(steps.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(), ["logo", "poster"]);
        assert_eq!(steps[1].needs, ["logo"]);
    }

    #[test]
    fn plans_that_are_not_valid_say_why() {
        let plan = |steps: &str| parse_plan(&format!("```json\n{{\"steps\": {steps}}}\n```"), BOTH).unwrap_err();
        assert!(parse_plan("I will just do it.", BOTH).unwrap_err().contains("no ```json block"));
        assert!(plan("[]").contains("1 to 8 steps"));
        let nine: Vec<String> = (0..9).map(|i| format!(r#"{{"id": "s{i}", "app": "vectorcraft", "prompt": "x"}}"#)).collect();
        assert!(plan(&format!("[{}]", nine.join(","))).contains("this one has 9"));
        assert!(
            plan(r#"[{"id": "a", "app": "vectorcraft", "prompt": "x"}, {"id": "a", "app": "photocraft", "prompt": "y"}]"#)
                .contains("`a` is used by more")
        );
        assert!(
            plan(r#"[{"id": "a", "app": "filmcraft", "prompt": "x"}]"#)
                .contains("FilmCraft is not one of the apps of this message: vectorcraft, photocraft")
        );
        assert!(plan(r#"[{"id": "a", "app": "paint", "prompt": "x"}]"#).contains("`paint` is not one of the apps"));
        assert!(plan(r#"[{"id": "a", "app": "vectorcraft", "prompt": " "}]"#).contains("has no `prompt`"));
        assert!(plan(r#"[{"id": "a", "app": "vectorcraft", "prompt": "x", "needs": ["b"]}]"#).contains("needs `b`"));
        assert!(plan(r#"[{"id": "a", "app": "vectorcraft", "prompt": "x", "needs": ["a"]}]"#).contains("needs `a`"));
        let circle = plan(
            r#"[{"id": "a", "app": "vectorcraft", "prompt": "x", "needs": ["b"]}, {"id": "b", "app": "photocraft", "prompt": "y", "needs": ["a"]},
                {"id": "c", "app": "photocraft", "prompt": "z"}]"#,
        );
        assert!(circle.contains("the steps a, b need each other in a circle"), "{circle}");
    }

    #[test]
    fn the_order_follows_the_needs() {
        let step = |id: &str, needs: &[&str]| Step {
            id: id.into(),
            app: Some(CraftApp::VectorCraft),
            prompt: "x".into(),
            needs: needs.iter().map(|n| (*n).to_owned()).collect(),
        };
        let steps = [step("c", &["a", "b"]), step("b", &["a"]), step("a", &[])];
        let ids: Vec<&str> = order(&steps).unwrap().iter().map(|s| s.id.as_str()).collect();
        assert_eq!(ids, ["a", "b", "c"]);
        assert!(plan_lines(&steps).contains("- `c` (VectorCraft, needs `a`, `b`): x"));
    }
}
