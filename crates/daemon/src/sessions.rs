//! `sessions.*`: conversations in one folder. Every message is an agent task working in the
//! session's folder (`~/CraftCrew/sessions/<id>/`), so every file of the session is in one place,
//! whichever app made it and whichever message asked for it.
//!
//! - A message resumes the agent's own session of the last message sent to the same agent (its
//!   history and context come with it, and Claude Code finds it because the folder is the same),
//!   unless that one's last request read more than `sessions.fresh_after_tokens` (its
//!   `context_tokens`), or the user asks for it (`fresh`): then it starts a fresh agent session,
//!   with the journal (`tasks.fresh_reason` = `context` | `user`).
//!   A message to the other agent, or one after a message that never got a session, starts a new
//!   agent session and is told in its instructions what was asked and answered before
//!   ([`craftcrew_core::runner::session_context`]).
//! - After every message, however it ended, the daemon appends an entry to the session's journal,
//!   `crew.md` in its folder ([`craftcrew_core::journal`]): who did what, with which files. An
//!   agent that does not remember a message is given its entry.
//! - A session's mode (`sessions.mode`, `sessions.set_mode`, `sessions.send {mode}`): `single`, one
//!   agent for every app as above, or `per_app`, an agent per app. A message for one app then gets
//!   only that app (so the hub gives it only that app's tools); it resumes that app's lane — the
//!   last message to the same agent with `apps == [app]` — under the same fresh-start rule, and its
//!   agent is told its role and given the other lanes' journal entries. A message for several apps
//!   (or none named) is done by a crew ([`crate::crew`]): a coordinator plans it, the lanes do its
//!   steps, the coordinator answers. `SessionSummary.agents` lists the lanes.
//! - Sessions are independent: each has its own folder and its own agent sessions.
//! - One message at a time: while one runs (or waits for its plan's limit), or a crew's message has
//!   not answered yet, the next is refused.
//! - A message names the apps it may use (none: every installed app); the agent starts only those
//!   it needs, when it first uses them.
//! - Deleting a session takes it off the list; its tasks and files stay.

use std::collections::BTreeSet;
use std::path::PathBuf;

use craftcrew_core::config::{Config, load_config};
use craftcrew_core::paths::Dir;
use craftcrew_core::permissions::resolve_permission;
use craftcrew_core::repo::{
    NewTask, Session, Task, TaskOutcome, delete_session, get_session, get_task, insert_session, insert_task, list_sessions, pending_approvals,
    rename_session, session_tasks, set_session_mode, set_session_narrator, set_session_skills, set_task_crew, set_task_crew_session,
    set_task_folders, set_task_fresh_reason, set_task_options, set_task_session, touch_session,
};
use craftcrew_core::runner::TaskSpec;
use craftcrew_proto::ipc::{Push, SessionAgent, SessionInfo, SessionMessage, SessionSent, SessionSummary};
use craftcrew_proto::{AgentKind, CraftApp, Narrator, PermissionMode, PermissionSource, RunMode, SessionMode, TaskKind, TaskState};
use serde::Deserialize;
use serde_json::Value;

use crate::Daemon;

/// The longest title made from a first message.
const TITLE_MAX: usize = 60;

/// `tasks.fresh_reason`: the last conversation's context had grown past `sessions.fresh_after_tokens`.
pub const FRESH_CONTEXT: &str = "context";
/// `tasks.fresh_reason`: the user asked for a fresh conversation.
pub const FRESH_USER: &str = "user";
/// `tasks.fresh_reason`: a phase of work in phases starts afresh (`sessions.phase_fresh`).
pub const FRESH_PHASE: &str = "phase";

/// `sessions.send` params.
#[derive(Debug, Deserialize)]
pub struct SendParams {
    /// The session; none: a new one, named after the prompt.
    pub id: Option<String>,
    pub prompt: String,
    /// The apps the agent may use; empty: every installed app.
    #[serde(default)]
    pub apps: Vec<CraftApp>,
    pub agent: Option<AgentKind>,
    pub permission: Option<PermissionMode>,
    /// `None`: the model of the conversation it goes on with (the same agent's), else
    /// `[agents.<agent>] model`.
    pub model: Option<String>,
    /// As `model`.
    #[serde(default)]
    pub effort: Option<String>,
    pub max_turns: Option<u32>,
    #[serde(default)]
    pub folders: Vec<PathBuf>,
    /// The skills the session's agent gets from this message on (`sessions.set_skills`).
    #[serde(default)]
    pub skills: Option<Vec<String>>,
    /// Start a fresh agent conversation instead of resuming the last one.
    #[serde(default)]
    pub fresh: bool,
    /// The session's mode from this message on (a new session's, or a change).
    #[serde(default)]
    pub mode: Option<SessionMode>,
    /// The session's narrator from this message on (`sessions.set_narrator`).
    #[serde(default)]
    pub narrator: Option<Narrator>,
    /// Work in phases: the agent writes a plan first, without the apps, and each phase runs and
    /// waits for the user's decision ([`crate::phases`]).
    #[serde(default)]
    pub plan_first: bool,
    /// With `plan_first`: approve the plan and every phase that ends well by themselves; `None`:
    /// `sessions.auto_accept`.
    #[serde(default)]
    pub auto_accept: Option<bool>,
    /// With `plan_first`: start the next phase after an approval by itself; `None`:
    /// `sessions.auto_next`.
    #[serde(default)]
    pub auto_next: Option<bool>,
    /// A prompt template (`templates.list`) the message is shaped into: its brief goes to the
    /// session folder, a note on it to the message, and its skills to the session's.
    #[serde(default)]
    pub template: Option<String>,
}

fn summary(d: &Daemon, s: &Session) -> Result<SessionSummary, String> {
    let tasks = d.db.with(|c| session_tasks(c, &s.id)).map_err(|e| e.to_string())?;
    let mut summary = summary_of(s, &tasks);
    summary.project = crate::phases::project_info(d, &s.id).map(Box::new);
    Ok(summary)
}

fn summary_of(s: &Session, tasks: &[Task]) -> SessionSummary {
    let last = tasks.last();
    SessionSummary {
        id: s.id.clone(),
        title: s.title.clone(),
        workdir: s.workdir.display().to_string(),
        created_at: s.created_at,
        updated_at: s.updated_at,
        message_count: u32::try_from(tasks.len()).unwrap_or(u32::MAX),
        state: last.map(|t| t.state),
        agent: last.and_then(|t| t.agent),
        skills: s.skills.clone(),
        mode: s.mode,
        agents: if s.mode == SessionMode::PerApp { lanes(tasks) } else { Vec::new() },
        narrator: s.narrator.clone(),
        project: None,
    }
}

/// The lanes of a session with an agent per app: every (app, agent) that had a message for that
/// one app, in the order they first worked, with its last message.
fn lanes(tasks: &[Task]) -> Vec<SessionAgent> {
    let mut lanes: Vec<SessionAgent> = Vec::new();
    for t in tasks {
        let ([app], Some(agent)) = (t.apps.as_slice(), t.agent) else { continue };
        let context_tokens = t.usage.as_ref().and_then(|u| u.get("context_tokens")).and_then(Value::as_u64);
        match lanes.iter_mut().find(|l| l.app == *app && l.agent == agent) {
            Some(lane) => {
                lane.messages = lane.messages.saturating_add(1);
                lane.last_task.clone_from(&t.id);
                lane.context_tokens = context_tokens;
                lane.state = Some(t.state);
            }
            None => lanes.push(SessionAgent { app: *app, agent, messages: 1, last_task: t.id.clone(), context_tokens, state: Some(t.state) }),
        }
    }
    lanes
}

/// The previous message whose agent conversation the next message to `agent` resumes: in a
/// session with an agent per app the last one of the same lane (`apps == [app]`), otherwise the
/// last one to the same agent.
fn to_resume(earlier: &[Task], agent: AgentKind, lane: Option<CraftApp>) -> Option<&Task> {
    earlier.iter().rev().find(|t| t.agent == Some(agent) && t.session_id.is_some() && lane.is_none_or(|app| t.apps == [app]))
}

pub(crate) fn session(d: &Daemon, id: &str) -> Result<Session, String> {
    d.db.with(|c| get_session(c, id.trim())).map_err(|e| e.to_string())?.ok_or_else(|| format!("no session \"{id}\""))
}

/// Push the session's summary (after it or one of its messages changed).
pub(crate) fn push(d: &Daemon, id: &str) {
    if let Ok(s) = session(d, id)
        && let Ok(summary) = summary(d, &s)
    {
        d.server.push(&Push::Session(summary));
    }
}

/// A title from a prompt: its first line, cut.
fn title_of(prompt: &str) -> String {
    let line = prompt.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("New session");
    if line.chars().count() > TITLE_MAX { format!("{}…", line.chars().take(TITLE_MAX).collect::<String>()) } else { line.to_owned() }
}

/// `sessions.create`: a new, empty session with its own folder.
pub fn create(d: &Daemon, title: Option<&str>) -> Result<SessionSummary, String> {
    let title = title.map(str::trim).filter(|t| !t.is_empty()).unwrap_or("New session");
    let root = d.paths.ensure(Dir::Sessions).map_err(|e| e.to_string())?;
    let mut s = d.db.with(|c| insert_session(c, title, &root)).map_err(|e| e.to_string())?;
    // It starts in `sessions.default_mode`.
    let mode = load_config(&d.paths).map(|c| c.sessions.default_mode).unwrap_or_default();
    if mode != s.mode {
        d.db.with(|c| set_session_mode(c, &s.id, mode)).map_err(|e| e.to_string())?;
        s.mode = mode;
    }
    std::fs::create_dir_all(s.workdir.join("screenshots")).map_err(|e| format!("{}: {e}", s.workdir.display()))?;
    log::info!("session {} created: {}", s.id, s.title);
    let summary = summary_of(&s, &[]);
    d.server.push(&Push::Session(summary.clone()));
    Ok(summary)
}

/// `sessions.list`: the one used last first.
pub fn list(d: &Daemon) -> Result<Vec<SessionSummary>, String> {
    let sessions = d.db.with(list_sessions).map_err(|e| e.to_string())?;
    sessions.iter().map(|s| summary(d, s)).collect()
}

/// `sessions.get`: the session with every message, its events and the approvals still waiting.
pub fn get(d: &Daemon, id: &str) -> Result<SessionInfo, String> {
    let s = session(d, id)?;
    let tasks = d.db.with(|c| session_tasks(c, &s.id)).map_err(|e| e.to_string())?;
    let pending = d.db.with(pending_approvals).map_err(|e| e.to_string())?;
    let mut messages = Vec::new();
    for t in &tasks {
        let events = d.db.with(|c| craftcrew_core::repo::list_events(c, &t.id, 0, None)).map_err(|e| e.to_string())?;
        messages.push(SessionMessage {
            task: crate::runner::info(d, t),
            // An event this version cannot read (written by a newer one) is left out.
            events: events.into_iter().filter_map(|e| serde_json::from_value(e.payload).ok()).collect(),
            approvals: pending.iter().filter(|a| a.task_id == t.id).cloned().map(crate::approvals::info).collect(),
        });
    }
    let mut summary = summary_of(&s, &tasks);
    summary.project = crate::phases::project_info(d, &s.id).map(Box::new);
    Ok(SessionInfo { summary, messages })
}

/// `sessions.rename`.
pub fn rename(d: &Daemon, id: &str, title: &str) -> Result<SessionSummary, String> {
    let title = title.trim();
    if title.is_empty() {
        return Err("the title is empty".into());
    }
    let s = session(d, id)?;
    d.db.with(|c| rename_session(c, &s.id, title)).map_err(|e| e.to_string())?;
    let summary = summary(d, &session(d, &s.id)?)?;
    d.server.push(&Push::Session(summary.clone()));
    Ok(summary)
}

/// `sessions.set_skills`: the skills the session's agent gets from its next message on (a
/// message already running keeps its own); `None`: the default ones. Every name must be a skill.
pub fn set_skills(d: &Daemon, id: &str, skills: Option<Vec<String>>) -> Result<SessionSummary, String> {
    let s = session(d, id)?;
    let skills = skills.map(|list| check_skills(d, list)).transpose()?;
    d.db.with(|c| set_session_skills(c, &s.id, skills.as_deref())).map_err(|e| e.to_string())?;
    let summary = summary(d, &session(d, &s.id)?)?;
    d.server.push(&Push::Session(summary.clone()));
    Ok(summary)
}

/// `sessions.set_narrator`: the narrator the session's messages speak with from its next message
/// on; `None`: the settings'.
pub fn set_narrator(d: &Daemon, id: &str, narrator: Option<Narrator>) -> Result<SessionSummary, String> {
    let s = session(d, id)?;
    let narrator = narrator.map(|n| crate::narration::check_narrator(d, n)).transpose()?;
    d.db.with(|c| set_session_narrator(c, &s.id, narrator.as_ref())).map_err(|e| e.to_string())?;
    log::info!("session {}: narrator {}", s.id, narrator.as_ref().map_or("from the settings", |n| n.provider.display_name()));
    let summary = summary(d, &session(d, &s.id)?)?;
    d.server.push(&Push::Session(summary.clone()));
    Ok(summary)
}

/// `list` without repeats, each a known skill.
fn check_skills(d: &Daemon, list: Vec<String>) -> Result<Vec<String>, String> {
    let (known, _) = craftcrew_core::skills::load(&d.paths.dir(Dir::Skills));
    let mut out: Vec<String> = Vec::new();
    for name in list.into_iter().map(|n| n.trim().to_owned()).filter(|n| !n.is_empty()) {
        if !known.iter().any(|k| k.name == name) {
            let names: Vec<&str> = known.iter().map(|k| k.name.as_str()).collect();
            return Err(format!("no skill \"{name}\"; there are: {}", names.join(", ")));
        }
        if !out.contains(&name) {
            out.push(name);
        }
    }
    Ok(out)
}

/// `sessions.delete`: off the list; its tasks and its folder stay. Not while a message runs.
pub fn delete(d: &Daemon, id: &str) -> Result<SessionSummary, String> {
    let s = session(d, id)?;
    let tasks = d.db.with(|c| session_tasks(c, &s.id)).map_err(|e| e.to_string())?;
    if let Some(busy) = tasks.iter().find(|t| busy(t.state)) {
        return Err(format!("session \"{}\" is still working on a message (task {}); wait for it or cancel it first", s.title, busy.id));
    }
    let summary = summary_of(&s, &tasks);
    d.db.with(|c| delete_session(c, &s.id)).map_err(|e| e.to_string())?;
    log::info!("session {} deleted (its {} tasks and {} stay)", s.id, tasks.len(), s.workdir.display());
    d.server.push(&Push::SessionDeleted { id: s.id.clone() });
    Ok(summary)
}

/// A message that has not finished: running, waiting, or limited (it goes on by itself).
pub(crate) fn busy(state: TaskState) -> bool {
    !state.is_terminal() || state == TaskState::Limited
}

/// `sessions.send`: the next message, as an agent task in the session's folder. In a session with
/// an agent per app, a message for one app goes to that app's lane; one for several apps (or none
/// named: every installed one) is done by a crew ([`crate::crew`]): this makes its coordinator.
pub fn send(d: &Daemon, p: SendParams) -> Result<SessionSent, String> {
    if p.prompt.trim().is_empty() {
        return Err("the prompt is empty".into());
    }
    let config = load_config(&d.paths).map_err(|e| e.to_string())?;
    // Checked before a new session is made for them.
    let skills = p.skills.clone().map(|list| check_skills(d, list)).transpose()?;
    let narrator = p.narrator.clone().map(|n| crate::narration::check_narrator(d, n)).transpose()?;
    let template = p.template.as_deref().map(str::trim).filter(|t| !t.is_empty()).map(|id| crate::templates::find(d, id)).transpose()?;
    let existing = p.id.as_deref().map(str::trim).filter(|i| !i.is_empty()).map(|id| session(d, id)).transpose()?;
    // A new session: the message's mode, else `sessions.default_mode`.
    let mode = p.mode.or(existing.as_ref().map(|s| s.mode)).unwrap_or(config.sessions.default_mode);
    let s = match existing {
        Some(s) => s,
        None => {
            let made = create(d, Some(&title_of(&p.prompt)))?;
            session(d, &made.id)?
        }
    };
    let earlier = d.db.with(|c| session_tasks(c, &s.id)).map_err(|e| e.to_string())?;
    let open = earlier.iter().find(|t| busy(t.state)).or_else(|| crate::crew::open_message(&earlier));
    if let Some(running) = open {
        return Err(format!(
            "the session is still working on the previous message (task {}, {}); wait for it or cancel it",
            running.id,
            running.state.label()
        ));
    }
    // Work in phases that is not over: only its own moves, or the answers to its plan's questions.
    if let Some(project) = crate::phases::open_project(d, &s.id) {
        if crate::phases::asking(d, &project) && !p.plan_first {
            let task = crate::phases::answer_questions(d, &config, &s, &earlier, &project, p.prompt.trim())?;
            let session = summary(d, &session(d, &s.id)?)?;
            return Ok(SessionSent { session, task: crate::runner::summary(&task), warnings: Vec::new() });
        }
        return Err(crate::phases::busy_message(d, &project));
    }
    // A template brings its skills.
    let mut notes = Vec::new();
    let skills = match &template {
        Some(t) => crate::templates::skills(d, &config, skills.or_else(|| s.skills.clone()), t, &mut notes),
        None => skills,
    };
    if let Some(list) = &skills {
        d.db.with(|c| set_session_skills(c, &s.id, Some(list))).map_err(|e| e.to_string())?;
    }
    if let Some(narrator) = &narrator {
        d.db.with(|c| set_session_narrator(c, &s.id, Some(narrator))).map_err(|e| e.to_string())?;
    }
    if mode != s.mode {
        d.db.with(|c| set_session_mode(c, &s.id, mode)).map_err(|e| e.to_string())?;
        log::info!("session {}: {} from this message on", s.id, mode_label(mode));
    }
    let agent = p.agent.unwrap_or(config.default_agent);
    // What the CLI does not offer is refused before anything is stored.
    let mut warnings = crate::agent_models::check_choice(d, &config, agent, p.model.as_deref(), p.effort.as_deref())?;
    warnings.extend(notes);
    let apps = if p.apps.is_empty() { installed(d)? } else { p.apps.clone() };
    if apps.is_empty() {
        return Err("no ArtCraft app is installed (`craftcrew install <app>`)".into());
    }
    // The material is checked as for any task.
    let spec = TaskSpec {
        mode: RunMode::Single,
        apps: apps.clone(),
        agent,
        prompt: p.prompt.clone(),
        permission: p.permission,
        max_turns: p.max_turns,
        model: p.model.clone().map(craftcrew_proto::ipc::AgentValue::One),
        effort: p.effort.clone().map(craftcrew_proto::ipc::AgentValue::One),
        batch_id: None,
        parent: None,
        step_permission: None,
        both: false,
        headless: false,
        input: None,
        folders: p.folders.clone(),
    };
    let folders = crate::runner::material(d, &spec)?;
    std::fs::create_dir_all(s.workdir.join("screenshots")).map_err(|e| format!("{}: {e}", s.workdir.display()))?;
    // The message: the user's words, and with a template a note on its brief in the folder.
    let prompt = match &template {
        Some(t) => {
            let path = craftcrew_core::templates::write_into(&s.workdir, t).map_err(|e| format!("{}: {e}", s.workdir.display()))?;
            log::info!("session {}: template {} in {}", s.id, t.id, path.display());
            craftcrew_core::templates::shape(t, &p.prompt)
        }
        None => p.prompt.trim().to_owned(),
    };
    let parent = earlier.last().map(|t| t.id.clone());
    if p.plan_first {
        let start = crate::phases::Start {
            s: &s,
            earlier: &earlier,
            agent,
            apps: apps.clone(),
            prompt: prompt.clone(),
            permission: p.permission,
            model: p.model.clone(),
            effort: p.effort.clone(),
            max_turns: p.max_turns,
            folders,
            parent,
            auto_accept: p.auto_accept.unwrap_or(config.sessions.auto_accept),
            auto_next: p.auto_next.unwrap_or(config.sessions.auto_next),
        };
        let task = crate::phases::start(d, &config, start)?;
        let session = summary(d, &session(d, &s.id)?)?;
        return Ok(SessionSent { session, task: crate::runner::summary(&task), warnings });
    }
    let task = match (mode, p.apps.as_slice()) {
        // An agent per app, one app: its lane.
        (SessionMode::PerApp, [app]) => {
            let (permission, source) = resolve_permission(p.permission, None, &apps, &config);
            insert_message(
                d,
                &config,
                NewMessage {
                    s: &s,
                    earlier: &earlier,
                    agent,
                    apps: apps.clone(),
                    prompt: prompt.clone(),
                    lane: Lane::App(*app),
                    fresh: p.fresh.then_some(FRESH_USER),
                    permission,
                    source: source.as_str().to_owned(),
                    model: p.model.clone(),
                    effort: p.effort.clone(),
                    max_turns: p.max_turns,
                    folders,
                    crew: None,
                    parent,
                },
            )?
        }
        // An agent per app, several apps (or any): the coordinator plans it, with no app's tools.
        (SessionMode::PerApp, _) => {
            let brief = crate::crew::Brief { apps: apps.clone(), permission: p.permission, model: p.model.clone(), effort: p.effort.clone() };
            let json = serde_json::to_string(&brief).map_err(|e| e.to_string())?;
            let model = Some(config.sessions.coordinator_model.trim().to_owned()).filter(|m| !m.is_empty()).or_else(|| p.model.clone());
            let effort = Some(config.sessions.coordinator_effort.trim().to_owned()).filter(|e| !e.is_empty()).or_else(|| p.effort.clone());
            insert_message(
                d,
                &config,
                NewMessage {
                    s: &s,
                    earlier: &earlier,
                    agent,
                    apps: Vec::new(),
                    prompt: prompt.clone(),
                    lane: Lane::Coordinator,
                    fresh: p.fresh.then_some(FRESH_USER),
                    permission: PermissionMode::Read,
                    source: PermissionSource::Explicit.as_str().to_owned(),
                    model,
                    effort,
                    max_turns: p.max_turns,
                    folders,
                    crew: Some(CrewPart { role: crate::crew::COORDINATOR, batch: None, step: None, json: Some(json) }),
                    parent,
                },
            )?
        }
        // One agent for every app.
        (SessionMode::Single, _) => {
            let (permission, source) = resolve_permission(p.permission, None, &apps, &config);
            insert_message(
                d,
                &config,
                NewMessage {
                    s: &s,
                    earlier: &earlier,
                    agent,
                    apps: apps.clone(),
                    prompt: prompt.clone(),
                    lane: Lane::Agent,
                    fresh: p.fresh.then_some(FRESH_USER),
                    permission,
                    source: source.as_str().to_owned(),
                    model: p.model.clone(),
                    effort: p.effort.clone(),
                    max_turns: p.max_turns,
                    folders,
                    crew: None,
                    parent,
                },
            )?
        }
    };
    let session = summary(d, &session(d, &s.id)?)?;
    Ok(SessionSent { session, task: crate::runner::summary(&task), warnings })
}

/// Which agent conversation a new task of a session goes on with.
pub(crate) enum Lane {
    /// The last message to the same agent (one agent for every app).
    Agent,
    /// The last message to the same agent for this one app (an agent per app).
    App(CraftApp),
    /// The coordinator's: its last plan or answer.
    Coordinator,
    /// This one (a coordinator's retry and its answer go on with its plan), or none.
    Exact(Option<String>),
}

/// A message done by a crew: the new task's part in it.
pub(crate) struct CrewPart<'a> {
    pub role: &'a str,
    /// The message (its coordinator's task); `None`: the new task is the coordinator.
    pub batch: Option<&'a str>,
    pub step: Option<&'a str>,
    pub json: Option<String>,
}

/// A new agent task of a session: a message, or a part of one done by a crew.
pub(crate) struct NewMessage<'a> {
    pub s: &'a Session,
    /// The session's tasks so far, oldest first.
    pub earlier: &'a [Task],
    pub agent: AgentKind,
    pub apps: Vec<CraftApp>,
    pub prompt: String,
    pub lane: Lane,
    /// It starts a fresh conversation, and why ([`FRESH_USER`], [`FRESH_PHASE`]); `None`: it goes
    /// on with its lane's, unless that one has grown too big.
    pub fresh: Option<&'static str>,
    pub permission: PermissionMode,
    pub source: String,
    /// `None`: the model of the conversation it goes on with.
    pub model: Option<String>,
    /// `None`: the effort of the conversation it goes on with.
    pub effort: Option<String>,
    pub max_turns: Option<u32>,
    pub folders: Vec<PathBuf>,
    pub crew: Option<CrewPart<'a>>,
    pub parent: Option<String>,
}

/// Insert `m` as a queued task: it goes on with its lane's conversation unless that one has grown
/// past `sessions.fresh_after_tokens` or the user asked for a fresh one. Pushed; the scheduler is
/// woken.
pub(crate) fn insert_message(d: &Daemon, config: &Config, m: NewMessage<'_>) -> Result<Task, String> {
    let previous = match &m.lane {
        Lane::Agent => to_resume(m.earlier, m.agent, None),
        Lane::App(app) => to_resume(m.earlier, m.agent, Some(*app)),
        Lane::Coordinator => m.earlier.iter().rev().find(|t| {
            t.agent == Some(m.agent)
                && t.session_id.is_some()
                && matches!(t.crew_role.as_deref(), Some(crate::crew::COORDINATOR | crate::crew::MERGE))
        }),
        Lane::Exact(_) => None,
    };
    // Its conversation is not resumed when it has grown too big, or when the user asks.
    let context = previous.and_then(|t| t.usage.as_ref()?.get("context_tokens")?.as_u64());
    let limit = config.sessions.fresh_after_tokens;
    let reason = match context {
        _ if m.fresh.is_some() => m.fresh,
        Some(tokens) if limit > 0 && tokens > limit => Some(FRESH_CONTEXT),
        _ => None,
    };
    // Nothing to resume: nothing to start afresh either.
    let fresh = previous.and(reason);
    let resume = match m.lane {
        Lane::Exact(session_id) => session_id,
        _ if fresh.is_some() => None,
        _ => previous.and_then(|t| t.session_id.clone()),
    };
    // A message keeps the model and effort of the conversation it goes on with — the same agent's
    // (`previous` is that agent's last one) — unless it names its own; a message to another agent
    // takes nothing from this one's.
    let model = m.model.clone().or_else(|| previous.and_then(|t| t.model.clone()));
    let effort = m.effort.clone().or_else(|| previous.and_then(|t| t.effort.clone()));
    let s = m.s;
    let task =
        d.db.transaction(|tx| {
            let new = NewTask {
                batch_id: None,
                kind: TaskKind::Agent,
                mode: Some(RunMode::Single),
                apps: m.apps.clone(),
                agent: Some(m.agent),
                permission: m.permission,
                permission_source: Some(m.source.clone()),
                prompt: m.prompt.clone(),
                workdir: Some(s.workdir.clone()),
                parent_task_id: m.parent.clone(),
            };
            let task = insert_task(tx, &new)?;
            set_task_crew_session(tx, &task.id, &s.id)?;
            if let Some(session_id) = &resume {
                set_task_session(tx, &task.id, session_id)?;
            }
            if let Some(reason) = fresh {
                set_task_fresh_reason(tx, &task.id, reason)?;
            }
            set_task_options(tx, &task.id, model.as_deref(), effort.as_deref(), m.max_turns)?;
            if !m.folders.is_empty() {
                set_task_folders(tx, &task.id, &m.folders)?;
            }
            if let Some(crew) = &m.crew {
                set_task_crew(tx, &task.id, crew.role, crew.batch.unwrap_or(&task.id), crew.step, crew.json.as_deref())?;
            }
            touch_session(tx, &s.id)?;
            get_task(tx, &task.id)?.ok_or_else(|| craftcrew_core::db::DbError::TaskNotFound(task.id.clone()))
        })
        .map_err(|e| e.to_string())?;
    let mut all = m.earlier.to_vec();
    all.push(task.clone());
    let n = message_number(&all, &task);
    let what = match (task.crew_role.as_deref(), task.crew_step.as_deref()) {
        (Some(crate::crew::STEP), Some(step)) => format!("message {n}, step {step}"),
        (Some(role), _) => format!("message {n}, {role}"),
        _ => format!("message {n}"),
    };
    let agent = m.agent;
    match (&resume, fresh) {
        (Some(session_id), _) => log::info!("session {}: {what} → task {} (resumes {agent} session {session_id})", s.id, task.id),
        (None, Some(FRESH_CONTEXT)) => {
            log::info!("session {}: {what} → task {} (a fresh {agent} session: context {} tokens)", s.id, task.id, context.unwrap_or_default())
        }
        (None, Some(_)) => log::info!("session {}: {what} → task {} (a fresh {agent} session: asked for)", s.id, task.id),
        (None, None) => log::info!("session {}: {what} → task {} (a new {agent} session)", s.id, task.id),
    }
    d.server.push(&Push::Task(crate::runner::summary(&task)));
    push(d, &s.id);
    d.runner.wake();
    Ok(task)
}

/// Which message of its session `task` is part of: its own, or its crew's (the coordinator's id).
fn message_key(t: &Task) -> String {
    if t.crew_role.is_some() { t.batch_id.clone().unwrap_or_else(|| t.id.clone()) } else { t.id.clone() }
}

/// The number of `task`'s message among a session's `tasks` (oldest first): the tasks of a
/// message done by a crew share one.
pub(crate) fn message_number(tasks: &[Task], task: &Task) -> usize {
    let key = message_key;
    let mine = key(task);
    let mut seen: Vec<String> = Vec::new();
    for t in tasks {
        let k = key(t);
        if !seen.contains(&k) {
            seen.push(k.clone());
        }
        if k == mine {
            return seen.len();
        }
    }
    seen.len() + 1
}

/// The folder of the session `task` is a message of, and the message's number.
pub(crate) fn message_of(d: &Daemon, task: &Task) -> Option<(PathBuf, usize)> {
    let id = task.crew_session.as_deref()?;
    let s = session(d, id).ok()?;
    let tasks = d.db.with(|c| session_tasks(c, id)).ok()?;
    Some((s.workdir, message_number(&tasks, task)))
}

/// What the instructions of a session's message add: the session's folders (made here, so the
/// message's `<app>/v<K>/` folders are there when the agent starts; [`craftcrew_core::layout`]), the journal's
/// entries the agent does not remember and, without the agent's own session to resume, the
/// earlier messages the journal does not have.
pub(crate) fn context(d: &Daemon, task: &Task) -> Option<String> {
    let id = task.crew_session.as_deref()?;
    let s = session(d, id).ok()?;
    let tasks = d.db.with(|c| session_tasks(c, id)).ok()?;
    let n = message_number(&tasks, task);
    if let Err(e) = craftcrew_core::layout::prepare(&s.workdir, n, &task.apps) {
        log::warn!("session {id}: the folders of message {n} in {}: {e}", s.workdir.display());
    }
    // The earlier messages, each once (a crew's by its coordinator), not the parts of this one.
    // What the agent remembers: this task (a limited one goes on) and the tasks of its own session.
    let mut remembered = BTreeSet::from([task.id.clone()]);
    if let Some(own) = &task.session_id {
        remembered.extend(tasks.iter().filter(|t| t.session_id.as_ref() == Some(own)).map(|t| t.id.clone()));
    }
    let mine = message_key(task);
    let mut seen = BTreeSet::new();
    let earlier: Vec<Task> =
        tasks.into_iter().take_while(|t| t.id != task.id).filter(|t| message_key(t) != mine && seen.insert(message_key(t))).collect();
    let journal = std::fs::read_to_string(s.workdir.join(craftcrew_core::journal::FILE)).ok();
    Some(craftcrew_core::runner::session_context(
        &s.workdir,
        &earlier,
        task.session_id.is_some(),
        journal.as_deref(),
        &remembered,
        task.fresh_reason.is_some(),
        lane_of(&s, task),
        &task.apps,
    ))
}

/// The app whose lane `task` is in, in a session with an agent per app.
fn lane_of(s: &Session, task: &Task) -> Option<CraftApp> {
    match (s.mode, task.apps.as_slice()) {
        (SessionMode::PerApp, [app]) => Some(*app),
        _ => None,
    }
}

fn mode_label(mode: SessionMode) -> &'static str {
    match mode {
        SessionMode::Single => "one agent for every app",
        SessionMode::PerApp => "an agent per app",
    }
}

/// `sessions.set_mode`: one agent for every app, or an agent per app, from the session's next
/// message on (a message already running keeps its own). Back to `single`, a message resumes the
/// last one to the same agent, as before.
pub fn set_mode(d: &Daemon, id: &str, mode: SessionMode) -> Result<SessionSummary, String> {
    let s = session(d, id)?;
    d.db.with(|c| set_session_mode(c, &s.id, mode)).map_err(|e| e.to_string())?;
    log::info!("session {}: {} from its next message on", s.id, mode_label(mode));
    let summary = summary(d, &session(d, &s.id)?)?;
    d.server.push(&Push::Session(summary.clone()));
    Ok(summary)
}

/// A message of a session ended (`outcome`, not yet stored): its entry in the session's journal,
/// and the version folders of its apps that stayed empty removed (`<app>/v<K>/`). Written before
/// the task is marked ended, so the next message already finds it. A journal that cannot be
/// written is only logged: the task does not fail for it.
pub(crate) fn journal(d: &Daemon, id: &str, outcome: &TaskOutcome) {
    let Ok(Some(mut task)) = d.db.with(|c| get_task(c, id)) else { return };
    let Some(session_id) = task.crew_session.clone() else { return };
    let Ok(s) = session(d, &session_id) else { return };
    let messages = d.db.with(|c| session_tasks(c, &session_id)).unwrap_or_default();
    let n = message_number(&messages, &task);
    // The app folders of the message this task leaves empty go, unless another part of the
    // message still works in that app (the steps of a crew run at the same time).
    let mine = message_key(&task);
    let busy: BTreeSet<CraftApp> = messages
        .iter()
        .filter(|t| t.id != task.id && message_key(t) == mine && !t.state.is_terminal())
        .flat_map(|t| t.apps.iter().copied())
        .collect();
    let done: Vec<CraftApp> = task.apps.iter().copied().filter(|a| !busy.contains(a)).collect();
    craftcrew_core::layout::tidy(&s.workdir, n, &done);
    task.state = outcome.state;
    task.final_text.clone_from(&outcome.final_text);
    task.error.clone_from(&outcome.error);
    let files = task.started_at.map(|since| craftcrew_core::journal::changed_files(&s.workdir, since)).unwrap_or_default();
    let when = crate::methods::local_time(task.created_at);
    // Work in phases: its plan or its phase, by name.
    let entry = match crate::phases::journal_label(d, &session_id) {
        Some(label) => craftcrew_core::journal::entry_labeled(&label, &task, &when, &files),
        None => craftcrew_core::journal::entry(n, &task, &when, &files),
    };
    match craftcrew_core::journal::append(&s.workdir, &entry) {
        Ok(()) => log::info!("session {session_id}: message {n} ({}) in {}", task.state, craftcrew_core::journal::FILE),
        Err(e) => log::warn!("session {session_id}: {}: {e}", s.workdir.join(craftcrew_core::journal::FILE).display()),
    }
}

/// The installed apps, in the usual order.
fn installed(d: &Daemon) -> Result<Vec<CraftApp>, String> {
    let scan = crate::methods::manage_config(d)?.scan;
    Ok(CraftApp::ALL.iter().copied().filter(|a| craftcrew_craft::status_of(&scan, *a).installed).collect())
}
