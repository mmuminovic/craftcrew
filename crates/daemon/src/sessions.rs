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
//! - What each message made is kept as data in the session folder, `.craftcrew/results/<n>.json`
//!   (`craftcrew_core::results`), written when each of its tasks ends; `sessions.results` reads it,
//!   and the journal's `**Files:**` line is made of it.

use std::collections::BTreeSet;
use std::path::PathBuf;

use craftcrew_core::config::{Config, load_config};
use craftcrew_core::paths::Dir;
use craftcrew_core::permissions::resolve_permission;
use craftcrew_core::repo::{
    NewTask, Session, Task, TaskOutcome, delete_session, get_session, get_task, insert_session, insert_task, list_sessions, pending_approvals,
    rename_session, session_tasks, set_session_mode, set_session_narrator, set_session_settings, set_session_skills, set_task_crew,
    set_task_crew_session, set_task_folders, set_task_fresh_reason, set_task_lane, set_task_options, set_task_session, touch_session,
};
use craftcrew_core::runner::TaskSpec;
use craftcrew_proto::ipc::{MessageAnswer, Push, SessionAgent, SessionInfo, SessionMessage, SessionSent, SessionSettings, SessionSummary};
use craftcrew_proto::progress::{MessageProgress, PartProgress};
use craftcrew_proto::results::{ResultFile, SessionResults};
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
    // What the message is sent with: left out (or `null`), the session's settings
    // (`SessionSettings`, its last message's); named, the session's from this message on.
    /// The apps the agent may use; empty: every installed app.
    #[serde(default)]
    pub apps: Option<Vec<CraftApp>>,
    pub agent: Option<AgentKind>,
    /// `"default"`: the default mode again (per app as `[apps.<app>]` says).
    #[serde(default)]
    pub permission: Option<PermissionArg>,
    /// `""`: "Default" again (`[agents.<agent>] model`, else the CLI's). Another agent than the
    /// session's starts from "Default" unless the message names one.
    #[serde(default)]
    pub model: Option<String>,
    /// As `model`.
    #[serde(default)]
    pub effort: Option<String>,
    pub max_turns: Option<u32>,
    #[serde(default)]
    pub folders: Vec<PathBuf>,
    /// Pictures to show the agent with the prompt (PNG, JPEG, WebP): checked, then material like
    /// any attached file (`crate::attachments`).
    #[serde(default)]
    pub images: Vec<PathBuf>,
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
    /// `None`: as the template says when it is new to the session (`plan_first` of its
    /// frontmatter), else the session's.
    #[serde(default)]
    pub plan_first: Option<bool>,
    /// With `plan_first`: approve the plan and every phase that ends well by themselves; `None`:
    /// `sessions.auto_accept`.
    #[serde(default)]
    pub auto_accept: Option<bool>,
    /// With `plan_first`: start the next phase after an approval by itself; `None`:
    /// `sessions.auto_next`.
    #[serde(default)]
    pub auto_next: Option<bool>,
    /// Whether the agents may make pictures with the hub's `generate_image` from this message on;
    /// `None`: the session's, else `images.generate`.
    #[serde(default)]
    pub generate_images: Option<bool>,
    /// How many pictures one message may make before the user is asked, from this message on;
    /// `None`: the session's, else `images.max_per_message`.
    #[serde(default)]
    pub images_per_message: Option<u32>,
    /// A prompt template (`templates.list`) the session's work goes with from this message on:
    /// its brief goes to the session folder and a note on it to every work message, until a
    /// message takes it off (`""`) or names another.
    #[serde(default)]
    pub template: Option<String>,
    /// Talk only: the agent answers in words, with no app's tools and read-only, whatever it would
    /// make of the message itself. Off (`false`), the agent tells talk from work.
    #[serde(default)]
    pub talk: Option<bool>,
    /// The message this one answers (the task that asked a quiz, or offered to start): it goes on
    /// in exactly that conversation — its agent, lane and apps, whatever else the message names —
    /// and never starts afresh.
    #[serde(default)]
    pub reply_to: Option<String>,
    /// "Retry": the message (its task) sent again. A crew's is sent with what its message was
    /// sent with (its apps, permission, model), not with its coordinator's own.
    #[serde(default)]
    pub retry_of: Option<String>,
}

/// `sessions.send {permission}`: a mode, or `"default"` to go back to the default one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermissionArg {
    Default,
    Mode(PermissionMode),
}

impl<'de> Deserialize<'de> for PermissionArg {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let text = String::deserialize(d)?;
        if text == "default" {
            return Ok(Self::Default);
        }
        serde_json::from_value(Value::String(text)).map(Self::Mode).map_err(serde::de::Error::custom)
    }
}

/// What a message is sent with: what it names, else the session's (`old`). `template`: the
/// template's id as resolved; `template_plans`: it is made for phases.
fn settings_of(p: &SendParams, old: &SessionSettings, template: Option<&str>, template_plans: bool) -> Result<SessionSettings, String> {
    let named_template = p.template.as_deref().is_some_and(|t| !t.trim().is_empty());
    if p.talk == Some(true) && p.plan_first == Some(true) {
        return Err("a talk-only message plans nothing: send it without Plan first, or without Talk only".into());
    }
    if p.talk == Some(true) && named_template {
        return Err("a template shapes work: send it without Talk only, or without the template".into());
    }
    let new_template = template.is_some() && template != old.template.as_deref();
    // One mode at a time: Talk, Plan first, or neither (work). A new template is work.
    let talk = p.talk.unwrap_or(if p.plan_first == Some(true) || new_template { false } else { old.talk });
    let plan_first = match p.plan_first {
        Some(on) => on,
        None if talk => false,
        None if new_template => template_plans,
        None => old.plan_first,
    };
    // Another agent: its own model and effort start from "Default" unless named.
    let agent_changed = p.agent.is_some_and(|a| old.agent.is_some_and(|o| o != a));
    let pick = |named: &Option<String>, kept: &Option<String>| match named {
        Some(v) => Some(v.trim().to_owned()).filter(|v| !v.is_empty() && v != "default"),
        None if agent_changed => None,
        None => kept.clone(),
    };
    Ok(SessionSettings {
        agent: p.agent.or(old.agent),
        model: pick(&p.model, &old.model),
        effort: pick(&p.effort, &old.effort),
        permission: match p.permission {
            Some(PermissionArg::Default) => None,
            Some(PermissionArg::Mode(m)) => Some(m),
            None => old.permission,
        },
        apps: p.apps.clone().or_else(|| old.apps.clone()),
        template: template.map(str::to_owned),
        talk,
        plan_first,
        auto_accept: p.auto_accept.or(old.auto_accept),
        auto_next: p.auto_next.or(old.auto_next),
        generate_images: p.generate_images.or(old.generate_images),
        images_per_message: p.images_per_message.or(old.images_per_message),
    })
}

fn summary(d: &Daemon, s: &Session) -> Result<SessionSummary, String> {
    let tasks = d.db.with(|c| session_tasks(c, &s.id)).map_err(|e| e.to_string())?;
    let mut summary = summary_of(s, &tasks);
    summary.project = crate::phases::project_info(d, &s.id).map(Box::new);
    summary.progress = open_progress(d, &tasks);
    Ok(summary)
}

/// The progress of the session's last message while that one is open; `None`: it has answered
/// (or there is none).
fn open_progress(d: &Daemon, tasks: &[Task]) -> Option<MessageProgress> {
    let key = message_key(tasks.last()?);
    let message: Vec<Task> = tasks.iter().filter(|t| message_key(t) == key).cloned().collect();
    is_open(&message).then(|| progress(d, &message, true))
}

/// The message `message` (its tasks) has not answered yet: something of it works or waits, or
/// its crew has a move to make.
fn is_open(message: &[Task]) -> bool {
    message.iter().any(|t| busy(t.state)) || crate::crew::open_message(message).is_some()
}

/// How far the message `message` (its tasks, oldest first) is: the parts done of those it has (a
/// crew's steps; else the one task), and — while it is `open` — what each part that has not
/// ended does or waits for.
fn progress(d: &Daemon, message: &[Task], open: bool) -> MessageProgress {
    let part = |t: &Task, name: String| part_progress(d, t, name);
    let mut progress = if message.iter().any(|t| t.crew_role.is_some()) {
        crate::crew::progress(message, &part)
    } else {
        let mut progress = MessageProgress { done: 0, total: 1, parts: Vec::new() };
        if let Some(t) = message.last() {
            progress.done = u32::from(t.state == TaskState::Done);
            let name = match t.phase.as_deref().and_then(craftcrew_proto::ipc::PhasePart::decode) {
                Some(p) if p.kind == craftcrew_proto::ipc::PhasePartKind::Plan => "plan".to_owned(),
                Some(p) if p.kind == craftcrew_proto::ipc::PhasePartKind::Phase => format!("phase {}", p.n),
                _ => "message".to_owned(),
            };
            progress.parts.extend(busy(t.state).then(|| part(t, name)));
        }
        progress
    };
    // A message that has ended (cancelled, failed) has nothing still to come.
    if !open {
        progress.parts.clear();
    }
    progress
}

/// The task `t`, a part of a message that has not ended, as it is now: what its agent does and
/// how long it has been silent while it runs, why it waits while it is in the queue.
fn part_progress(d: &Daemon, t: &Task, name: String) -> PartProgress {
    let activity = craftcrew_core::runner::is_active(t.state).then(|| d.runner.activity(&t.id)).flatten();
    let waits = if matches!(t.state, TaskState::Queued | TaskState::Limited) { crate::runner::why_waits(d, t) } else { None };
    PartProgress {
        task: Some(t.id.clone()),
        name,
        app: match t.apps.as_slice() {
            [app] => Some(*app),
            _ => None,
        },
        agent: t.agent,
        state: t.state,
        tool: activity.as_ref().and_then(|a| a.tool.clone()),
        in_call: activity.as_ref().is_some_and(|a| a.in_call),
        idle_s: activity.as_ref().map(|a| a.idle.as_secs()),
        stalled: activity.as_ref().is_some_and(|a| a.stalled),
        waits,
    }
}

fn summary_of(s: &Session, tasks: &[Task]) -> SessionSummary {
    let last = tasks.last();
    SessionSummary {
        id: s.id.clone(),
        title: s.title.clone(),
        workdir: s.workdir.display().to_string(),
        created_at: s.created_at,
        updated_at: s.updated_at,
        // A crew's tasks are one message.
        message_count: u32::try_from(last.map_or(0, |t| message_number(tasks, t))).unwrap_or(u32::MAX),
        state: last.map(|t| t.state),
        agent: last.and_then(|t| t.agent),
        skills: s.skills.clone(),
        mode: s.mode,
        agents: if s.mode == SessionMode::PerApp { lanes(tasks) } else { Vec::new() },
        narrator: s.narrator.clone(),
        project: None,
        settings: s.settings.clone(),
        progress: None,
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

/// The lane of a session's task: the conversation it belongs to (`tasks.lane`). A task from before
/// lanes were stored: a crew's plan and answer are the coordinator's; anything else may be the one
/// agent's (`single`) or, with one app, that app's.
fn in_lane(t: &Task, lane: &str) -> bool {
    match (&t.lane, t.crew_role.as_deref()) {
        (Some(own), _) => own == lane,
        (None, Some(crate::crew::COORDINATOR | crate::crew::MERGE)) => lane == LANE_COORDINATOR,
        (None, Some(_)) => t.apps.first().is_some_and(|app| t.apps.len() == 1 && lane == app_lane(*app)),
        (None, None) => lane == LANE_SINGLE || t.apps.first().is_some_and(|app| t.apps.len() == 1 && lane == app_lane(*app)),
    }
}

/// `tasks.lane` of the one agent for every app.
pub(crate) const LANE_SINGLE: &str = "single";
/// `tasks.lane` of a crew's coordinator (its plans and answers).
pub(crate) const LANE_COORDINATOR: &str = "coordinator";
/// `tasks.lane` of the plan of work in phases.
pub(crate) const LANE_PLAN: &str = "plan";
/// `tasks.lane` of a crew's media steps (FFmpeg and the image tool, no app).
pub(crate) const LANE_MEDIA: &str = "media";

/// `tasks.lane` of an app's agent.
pub(crate) fn app_lane(app: CraftApp) -> String {
    format!("app:{app}")
}

/// `tasks.intent`: the user marked the message as talk only.
pub(crate) const INTENT_TALK: &str = "talk";
/// `tasks.intent`: written while a plan or a phase waits for the user's decision.
pub(crate) const INTENT_REVIEW: &str = "review";

/// The previous message whose agent conversation the next message to `agent` in `lane` goes on
/// with: the last one of the same lane that has a conversation.
fn to_resume<'a>(earlier: &'a [Task], agent: AgentKind, lane: &str) -> Option<&'a Task> {
    earlier.iter().rev().find(|t| t.agent == Some(agent) && t.session_id.is_some() && in_lane(t, lane))
}

/// The answer of a message asks the user something and waits: a quick quiz, or whether to start.
pub(crate) fn asks_user(text: &str) -> bool {
    craftcrew_proto::questions::parse(text).is_some() || craftcrew_proto::proposal::parse(text).is_some()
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
    summary.progress = open_progress(d, &tasks);
    Ok(SessionInfo { summary, messages, handoff: handoff_of(&s, &tasks) })
}

/// `sessions.handoff {id}`: the clips the session asked the user to make in a tool of their own
/// and what is in its inbox (`assets/takes/`); `None`: it hands nothing over. Cheap enough to
/// ask every few seconds while the user brings their clips.
pub fn handoff(d: &Daemon, id: &str) -> Result<Option<craftcrew_proto::handoff::SessionHandoff>, String> {
    let s = session(d, id)?;
    let tasks = d.db.with(|c| session_tasks(c, &s.id)).map_err(|e| e.to_string())?;
    Ok(handoff_of(&s, &tasks))
}

/// The session's hand-off ([`craftcrew_core::handoff`]): a take is new when it came after the
/// last message started, and "Continue with these takes" is offered once that message is over.
/// The inbox is made when clips are asked for, so "Reveal folder" has a folder to show.
fn handoff_of(s: &Session, tasks: &[Task]) -> Option<craftcrew_proto::handoff::SessionHandoff> {
    let last = tasks.last();
    let handoff = craftcrew_core::handoff::read(&s.workdir, last.map(|t| t.created_at), last.is_none_or(|t| t.state.is_terminal()))?;
    if handoff.expected > 0 {
        let inbox = craftcrew_core::layout::takes_dir(&s.workdir);
        if let Err(e) = std::fs::create_dir_all(&inbox) {
            log::warn!("session {}: cannot make {}: {e}", s.id, inbox.display());
        }
    }
    Some(handoff)
}

/// `sessions.answer {id, task?}`: the message `task` is a part of (none: the session's last one)
/// as one thing — whether it has answered, and its answer. The window, the terminal and MCP read
/// a message the same way, whoever did it: one agent, or a crew (its plan, its steps, its answer).
pub fn answer(d: &Daemon, id: &str, task: Option<&str>) -> Result<MessageAnswer, String> {
    let s = session(d, id)?;
    let tasks = d.db.with(|c| session_tasks(c, &s.id)).map_err(|e| e.to_string())?;
    let of = match task.map(str::trim).filter(|t| !t.is_empty()) {
        Some(task) => tasks.iter().find(|t| t.id == task).ok_or_else(|| format!("session \"{}\" has no task {task}", s.title))?,
        None => tasks.last().ok_or_else(|| format!("session \"{}\" has no message yet", s.title))?,
    };
    let key = message_key(of);
    let message: Vec<Task> = tasks.iter().filter(|t| message_key(t) == key).cloned().collect();
    let open = is_open(&message);
    let role = |t: &Task, r: &str| t.crew_role.as_deref() == Some(r);
    // A crew: its answer; without one, its last plan (it answered itself, or the plan failed).
    let holder = message
        .iter()
        .rev()
        .find(|t| role(t, crate::crew::MERGE))
        .or_else(|| message.iter().rev().find(|t| role(t, crate::crew::COORDINATOR)))
        .or(message.last());
    let plan_only = holder.is_some_and(|t| role(t, crate::crew::COORDINATOR) && !crate::crew::asks(t));
    Ok(MessageAnswer {
        open,
        state: if open { TaskState::Running } else { holder.map_or(TaskState::Queued, |t| t.state) },
        task: holder.map(|t| t.id.clone()),
        // A plan of steps is not an answer for the user.
        text: holder.filter(|_| !open && !plan_only).and_then(|t| t.final_text.clone()),
        error: holder.filter(|t| !open && t.state != TaskState::Done).and_then(|t| t.error.clone()),
        tasks: message.iter().map(crate::runner::summary).collect(),
        progress: Some(progress(d, &message, open)),
    })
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

/// `list` without repeats, each a skill there is (`crate::skills::check_choice`).
fn check_skills(d: &Daemon, list: Vec<String>) -> Result<Vec<String>, String> {
    crate::skills::check_choice(d, list)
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
/// Everything is checked before a new session is made, so a message that is refused leaves none.
/// One sender at a time per session ([`Daemon::session_lock`]): of two messages sent to it at
/// once, the second finds the first one's task and is refused.
pub fn send(d: &Daemon, mut p: SendParams) -> Result<SessionSent, String> {
    if p.prompt.trim().is_empty() {
        return Err("the prompt is empty".into());
    }
    crate::attachments::into_material(&p.images, &mut p.folders)?;
    let lock = match p.id.as_deref().map(str::trim).filter(|i| !i.is_empty()) {
        Some(id) => Some(d.session_lock(&session(d, id)?.id)),
        None => None,
    };
    let _guard = lock.as_ref().map(|l| l.lock().unwrap_or_else(std::sync::PoisonError::into_inner));
    send_locked(d, p)
}

/// [`send`], with the session's lock held (a new session has none yet: nobody else knows it).
fn send_locked(d: &Daemon, p: SendParams) -> Result<SessionSent, String> {
    let config = load_config(&d.paths).map_err(|e| e.to_string())?;
    let skills = p.skills.clone().map(|list| check_skills(d, list)).transpose()?;
    let narrator = p.narrator.clone().map(|n| crate::narration::check_narrator(d, n)).transpose()?;
    let existing = p.id.as_deref().map(str::trim).filter(|i| !i.is_empty()).map(|id| session(d, id)).transpose()?;
    // What the message is sent with: what it names, else what the session's messages were sent
    // with. The template stays with the session's work until a message takes it off.
    let old = existing.as_ref().map(|s| s.settings.clone()).unwrap_or_default();
    let template_id = match p.template.as_deref().map(str::trim) {
        Some("") => None,
        Some(id) => Some(id.to_owned()),
        None => old.template.clone(),
    };
    let template = match template_id.as_deref().map(|id| crate::templates::find(d, id)).transpose() {
        Ok(t) => t,
        // One the session kept that is gone since: the work goes on without it.
        Err(e) if p.template.is_none() => {
            log::warn!("session template: {e}");
            None
        }
        Err(e) => return Err(e),
    };
    let settings = settings_of(&p, &old, template.as_ref().map(|t| t.id.as_str()), template.as_ref().is_some_and(|t| t.plan_first))?;
    let plan_first = settings.plan_first;
    let talk = settings.talk;
    // Talk is not work: the template waits for the next work message.
    let template = template.filter(|_| !talk);
    // A new session: the message's mode, else `sessions.default_mode`.
    let mode = p.mode.or(existing.as_ref().map(|s| s.mode)).unwrap_or(config.sessions.default_mode);
    let earlier = match &existing {
        Some(s) => d.db.with(|c| session_tasks(c, &s.id)).map_err(|e| e.to_string())?,
        None => Vec::new(),
    };
    let open = earlier.iter().find(|t| busy(t.state)).or_else(|| crate::crew::open_message(&earlier));
    if let Some(running) = open {
        return Err(format!(
            "the session is still working on the previous message (task {}, {}); wait for it or cancel it",
            running.id,
            running.state.label()
        ));
    }
    // The message this one answers, or the one it sends again.
    let named = |id: &Option<String>| id.as_deref().map(str::trim).and_then(|id| earlier.iter().find(|t| t.id == id));
    let asked = named(&p.reply_to).filter(|t| t.session_id.is_some());
    let retried = named(&p.retry_of);
    // A message sent again goes with the template it was sent with.
    let template = match retried {
        Some(t) => t.template.as_deref().and_then(|id| crate::templates::find(d, id).map_err(|e| log::warn!("retry: {e}")).ok()),
        None => template,
    };
    let brief_of = |t: &Task| -> Option<crate::crew::Brief> {
        (t.crew_role.as_deref() == Some(crate::crew::COORDINATOR)).then(|| serde_json::from_str(t.crew_json.as_deref()?).ok()).flatten()
    };
    // A crew's message is sent again (or answered) with what it was sent with, not with its
    // coordinator's own (no app, read only).
    let brief = retried.and_then(brief_of).or_else(|| asked.and_then(brief_of));
    let agent = asked.and_then(|t| t.agent).or(settings.agent).unwrap_or(config.default_agent);
    // A reply keeps the model and effort of the conversation it goes on with (a crew's: its
    // message's), unless it names its own.
    let named_model = p.model.as_ref().map(|_| settings.model.clone());
    let named_effort = p.effort.as_ref().map(|_| settings.effort.clone());
    let (model, effort) = match (&brief, asked) {
        (Some(b), _) if retried.is_some() => (b.model.clone(), b.effort.clone()),
        (Some(b), Some(_)) => (named_model.unwrap_or_else(|| b.model.clone()), named_effort.unwrap_or_else(|| b.effort.clone())),
        (None, Some(t)) => (named_model.unwrap_or_else(|| t.model.clone()), named_effort.unwrap_or_else(|| t.effort.clone())),
        _ => (settings.model.clone(), settings.effort.clone()),
    };
    let permission = match &brief {
        Some(b) if retried.is_some() => b.permission,
        _ => settings.permission,
    };
    // What the CLI does not offer is refused before anything is stored.
    let mut warnings = crate::agent_models::check_choice(d, &config, agent, model.as_deref(), effort.as_deref())?;
    // What the message's skills (the session's choice, the template's) need on this computer and
    // do not find: said now, before any agent starts and spends steps on finding it out.
    let needing: Vec<String> = skills
        .clone()
        .or_else(|| existing.as_ref().and_then(|s| s.skills.clone()))
        .unwrap_or_default()
        .into_iter()
        .chain(template.iter().flat_map(|t| t.skills.clone()))
        .collect();
    let missing_deps = match crate::deps::lacking_for(d, &needing).filter(|_| !talk) {
        Some((ids, sentence)) => {
            warnings.push(sentence);
            ids
        }
        None => Vec::new(),
    };
    // The apps: the ones named; else those of the message answered or sent again; else every installed one.
    let chosen_apps = settings.apps.clone().unwrap_or_default();
    let named_apps: Vec<CraftApp> = match (&brief, asked) {
        _ if !chosen_apps.is_empty() => chosen_apps,
        (Some(b), _) => b.apps.clone(),
        (None, Some(t)) => t.apps.clone(),
        (None, None) => Vec::new(),
    };
    let apps = if named_apps.is_empty() { installed(d)? } else { named_apps.clone() };
    if apps.is_empty() {
        return Err("no ArtCraft app is installed (`craftcrew install <app>`)".into());
    }
    // The material is checked as for any task.
    let spec = TaskSpec {
        mode: RunMode::Single,
        apps: apps.clone(),
        agent,
        prompt: p.prompt.clone(),
        permission,
        max_turns: p.max_turns,
        model: model.clone().map(craftcrew_proto::ipc::AgentValue::One),
        effort: effort.clone().map(craftcrew_proto::ipc::AgentValue::One),
        batch_id: None,
        parent: None,
        step_permission: None,
        both: false,
        headless: false,
        input: None,
        folders: p.folders.clone(),
    };
    let folders = crate::runner::material(d, &spec)?;
    // What the session's next messages are sent with (a message sent again changes nothing).
    let keep = |id: &str| -> Result<(), String> {
        if retried.is_some() {
            return Ok(());
        }
        d.db.with(|c| set_session_settings(c, id, &settings)).map_err(|e| e.to_string())
    };
    // Work in phases that is not over: the message answers its plan's questions, or is talk about
    // what waits for the user's decision ([`crate::phases::message`]).
    if let Some(s) = &existing
        && let Some(project) = crate::phases::open_project(d, &s.id)
    {
        if template.is_some() {
            return Err(format!("{}; a template starts new work", crate::phases::busy_message(d, &project)));
        }
        let task = crate::phases::message(d, &config, s, &earlier, &project, p.prompt.trim(), p.plan_first == Some(true), folders)?;
        keep(&s.id)?;
        let session = summary(d, &session(d, &s.id)?)?;
        return Ok(SessionSent { session, task: crate::runner::summary(&task), warnings, missing_deps });
    }
    let s = match existing {
        Some(s) => s,
        None => {
            let made = create(d, Some(&title_of(&p.prompt)))?;
            session(d, &made.id)?
        }
    };
    keep(&s.id)?;
    // A template's skills go with its message's tasks, not into the session's own choice.
    if let Some(t) = &template {
        warnings.extend(crate::templates::warnings(d, t));
    }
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
    std::fs::create_dir_all(s.workdir.join("screenshots")).map_err(|e| format!("{}: {e}", s.workdir.display()))?;
    // The message is the user's own words. A template's brief goes to the folder, and its id stays
    // with the message's tasks: every agent that works on it is told of the brief when it runs.
    let prompt = p.prompt.trim().to_owned();
    if let Some(t) = &template {
        let path = craftcrew_core::templates::write_into(&s.workdir, t).map_err(|e| format!("{}: {e}", s.workdir.display()))?;
        log::info!("session {}: template {} in {}", s.id, t.id, path.display());
    }
    let template_id = template.as_ref().map(|t| t.id.clone());
    let parent = earlier.last().map(|t| t.id.clone());
    if plan_first {
        let start = crate::phases::Start {
            s: &s,
            earlier: &earlier,
            agent,
            apps: apps.clone(),
            prompt: prompt.clone(),
            permission,
            model: model.clone(),
            effort: effort.clone(),
            max_turns: p.max_turns,
            folders,
            parent,
            template: template_id,
            auto_accept: settings.auto_accept.unwrap_or(config.sessions.auto_accept),
            auto_next: settings.auto_next.unwrap_or(config.sessions.auto_next),
        };
        let task = crate::phases::start(d, &config, start)?;
        let session = summary(d, &session(d, &s.id)?)?;
        return Ok(SessionSent { session, task: crate::runner::summary(&task), warnings, missing_deps });
    }
    // Talk only: read only and with no app's tools, so nothing can start or change.
    let intent = talk.then_some(INTENT_TALK);
    let permission = if talk { Some(PermissionMode::Read) } else { permission };
    let fresh = (p.fresh && asked.is_none()).then_some(FRESH_USER);
    // A coordinator's message: planned (or answered) with no app's tools, its steps get the apps.
    let coordinator = |lane: Lane| -> Result<Task, String> {
        let brief = crate::crew::Brief { apps: apps.clone(), permission, model: model.clone(), effort: effort.clone() };
        let json = serde_json::to_string(&brief).map_err(|e| e.to_string())?;
        let own = |setting: &str, message: &Option<String>| Some(setting.trim().to_owned()).filter(|m| !m.is_empty()).or_else(|| message.clone());
        insert_message(
            d,
            &config,
            NewMessage {
                s: &s,
                earlier: &earlier,
                agent,
                apps: Vec::new(),
                prompt: prompt.clone(),
                lane,
                fresh,
                permission: PermissionMode::Read,
                source: PermissionSource::Explicit.as_str().to_owned(),
                model: own(&config.sessions.coordinator_model, &model),
                effort: own(&config.sessions.coordinator_effort, &effort),
                max_turns: p.max_turns,
                folders: folders.clone(),
                crew: Some(CrewPart { role: crate::crew::COORDINATOR, batch: None, step: None, json: Some(json) }),
                parent: parent.clone(),
                intent,
                phase: None,
                template: template_id.clone(),
            },
        )
    };
    // One agent's message (the one agent for every app, or an app's): it works in `task_apps`.
    let own = |lane: Lane, task_apps: &[CraftApp]| -> Result<Task, String> {
        let (permission, source) = resolve_permission(permission, None, task_apps, &config);
        insert_message(
            d,
            &config,
            NewMessage {
                s: &s,
                earlier: &earlier,
                agent,
                apps: if talk { Vec::new() } else { task_apps.to_vec() },
                prompt: prompt.clone(),
                lane,
                fresh,
                permission,
                source: source.as_str().to_owned(),
                model: model.clone(),
                effort: effort.clone(),
                max_turns: p.max_turns,
                folders: folders.clone(),
                crew: None,
                parent: parent.clone(),
                intent,
                phase: None,
                template: template_id.clone(),
            },
        )
    };
    let task = match (asked, mode, named_apps.as_slice()) {
        // A reply goes on in exactly the conversation that asked.
        (Some(t), _, _) if in_lane(t, LANE_COORDINATOR) => {
            coordinator(Lane::Exact { session: t.session_id.clone(), name: LANE_COORDINATOR.to_owned() })?
        }
        (Some(t), _, _) => {
            let name = t.lane.clone().unwrap_or_else(|| match t.apps.as_slice() {
                [app] if s.mode == SessionMode::PerApp => app_lane(*app),
                _ => LANE_SINGLE.to_owned(),
            });
            let task_apps = if t.apps.is_empty() { apps.clone() } else { t.apps.clone() };
            own(Lane::Exact { session: t.session_id.clone(), name }, &task_apps)?
        }
        // An agent per app, one app: its lane.
        (None, SessionMode::PerApp, [app]) => own(Lane::App(*app), &apps)?,
        // An agent per app, several apps (or any): the coordinator plans it, with no app's tools.
        (None, SessionMode::PerApp, _) => coordinator(Lane::Coordinator)?,
        // One agent for every app.
        (None, SessionMode::Single, _) => own(Lane::Agent, &apps)?,
    };
    let session = summary(d, &session(d, &s.id)?)?;
    Ok(SessionSent { session, task: crate::runner::summary(&task), warnings, missing_deps })
}

/// Which agent conversation a new task of a session goes on with.
pub(crate) enum Lane {
    /// The last message to the same agent (one agent for every app).
    Agent,
    /// The last message to the same agent for this one app (an agent per app).
    App(CraftApp),
    /// The coordinator's: its last plan or answer.
    Coordinator,
    /// The last media step of the session (FFmpeg and the image tool, no app).
    Media,
    /// This agent conversation (`session`; none: a new one) of the lane `name`: a coordinator's
    /// retry and its answer go on with its plan, a reply with the conversation that asked.
    Exact { session: Option<String>, name: String },
}

impl Lane {
    /// `tasks.lane`.
    pub(crate) fn name(&self) -> String {
        match self {
            Lane::Agent => LANE_SINGLE.to_owned(),
            Lane::App(app) => app_lane(*app),
            Lane::Coordinator => LANE_COORDINATOR.to_owned(),
            Lane::Media => LANE_MEDIA.to_owned(),
            Lane::Exact { name, .. } => name.clone(),
        }
    }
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
    /// `tasks.intent` ([`INTENT_TALK`], [`INTENT_REVIEW`]); `None`: the agent tells talk from work.
    pub intent: Option<&'static str>,
    /// Its part in the session's work in phases (`tasks.phase`).
    pub phase: Option<craftcrew_proto::ipc::PhasePart>,
    /// The prompt template the message was sent with (`tasks.template`, its id).
    pub template: Option<String>,
}

/// Insert `m` as a queued task: it goes on with its lane's conversation unless that one has grown
/// past `sessions.fresh_after_tokens` or the user asked for a fresh one. Pushed; the scheduler is
/// woken.
pub(crate) fn insert_message(d: &Daemon, config: &Config, m: NewMessage<'_>) -> Result<Task, String> {
    let lane_name = m.lane.name();
    let previous = match &m.lane {
        Lane::Exact { .. } => None,
        _ => to_resume(m.earlier, m.agent, &lane_name),
    };
    // Its conversation is not resumed when it has grown too big, or when the user asks. A reply to
    // what the conversation asked (a quiz, "shall I start?") always goes on with it: started
    // afresh, the agent would not know what it asked.
    let context = previous.and_then(|t| t.usage.as_ref()?.get("context_tokens")?.as_u64());
    let limit = config.sessions.fresh_after_tokens;
    let replies = previous.is_some_and(|t| t.final_text.as_deref().is_some_and(asks_user));
    let reason = match context {
        _ if m.fresh.is_some() => m.fresh,
        Some(tokens) if limit > 0 && tokens > limit && !replies => Some(FRESH_CONTEXT),
        _ => None,
    };
    // Nothing to resume: nothing to start afresh either.
    let fresh = previous.and(reason);
    let resume = match m.lane {
        Lane::Exact { session, .. } => session,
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
            set_task_lane(tx, &task.id, &lane_name, m.intent)?;
            if let Some(part) = &m.phase {
                craftcrew_core::repo::set_task_phase(tx, &task.id, &part.encode())?;
            }
            if let Some(template) = &m.template {
                craftcrew_core::repo::set_task_template(tx, &task.id, template)?;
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
/// What makes `t` one message with others: a crew's tasks share their coordinator's.
pub(crate) fn message_key_of(t: &Task) -> String {
    message_key(t)
}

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

/// What the instructions of a conversation of a session add, when it starts: the session's folder
/// and how it is sorted, the journal's entries from before it and, without the agent's own session
/// to resume, the earlier messages the journal does not have. Also makes the message's folders
/// (`<app>/v<K>/`, [`craftcrew_core::layout`]), so they are there when the agent starts.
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
    ))
}

/// What goes under the prompt of `task`, a message of a session ([`craftcrew_core::runner::session_note`]):
/// a conversation keeps the instructions of its first message, so this message's number, apps,
/// mode and version folders, what to know about an app the conversation has not had before, who
/// speaks its voice-overs (`narrator`: `narration::note_line`), what the user attached, and the
/// journal's entries written since the conversation's last message come with it. `apps`: the
/// task's, or for a coordinator its message's. `None`: not a message of a session.
pub(crate) fn note(
    d: &Daemon,
    task: &Task,
    apps: &[CraftApp],
    kind: craftcrew_core::runner::MessageKind,
    coordinator: bool,
    narrator: Option<&str>,
) -> Option<String> {
    let id = task.crew_session.as_deref()?;
    let s = session(d, id).ok()?;
    let tasks = d.db.with(|c| session_tasks(c, id)).ok()?;
    let n = message_number(&tasks, task);
    let earlier: Vec<&Task> = tasks.iter().take_while(|t| t.id != task.id).collect();
    // What the conversation knows: a new one has the journal in its instructions; one that goes
    // on, its own messages and what the journal had when its last one started (told then).
    let mut known = BTreeSet::from([task.id.clone()]);
    match &task.session_id {
        None => known.extend(earlier.iter().map(|t| t.id.clone())),
        Some(own) => {
            let last = earlier.iter().rev().find(|t| t.session_id.as_ref() == Some(own));
            let told_until = last.and_then(|t| t.started_at.or(Some(t.created_at)));
            for t in &earlier {
                let in_journal_then = told_until.is_some_and(|at| t.finished_at.is_some_and(|f| f <= at));
                if t.session_id.as_ref() == Some(own) || in_journal_then {
                    known.insert(t.id.clone());
                }
            }
        }
    }
    // The apps the conversation was told about: a new one has its message's in its instructions;
    // one that goes on, those of the messages it has had.
    let new_apps: Vec<CraftApp> = match &task.session_id {
        None => Vec::new(),
        Some(own) => {
            let had = |app: &CraftApp| earlier.iter().any(|t| t.session_id.as_ref() == Some(own) && t.apps.contains(app));
            apps.iter().filter(|app| !had(app)).copied().collect()
        }
    };
    let journal = std::fs::read_to_string(s.workdir.join(craftcrew_core::journal::FILE)).ok();
    Some(craftcrew_core::runner::session_note(&craftcrew_core::runner::Note {
        folder: &s.workdir,
        n,
        apps,
        new_apps: &new_apps,
        narrator,
        mode: (!coordinator).then_some(task.permission),
        kind,
        coordinator,
        material: &task.folders,
        journal: journal.as_deref(),
        known: &known,
    }))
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
/// what it made in its message's results manifest ([`record_results`]), and the version folders
/// of its apps that stayed empty removed (`<app>/v<K>/`). Written before the task is marked
/// ended, so the next message already finds it. A journal that cannot be written is only logged:
/// the task does not fail for it.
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
    // A crew's answer (and a second try at its plan) answers the user's message, not the prompt
    // CraftCrew wrote for it: the entry says what the user asked.
    if let Some(coordinator) = messages.iter().find(|t| task.batch_id.as_deref() == Some(t.id.as_str()) && t.id != task.id)
        && matches!(task.crew_role.as_deref(), Some(crate::crew::MERGE | crate::crew::COORDINATOR))
    {
        task.prompt.clone_from(&coordinator.prompt);
    }
    let files = record_results(d, &s, n, &task);
    let when = crate::methods::local_time(task.created_at);
    // Work in phases: its plan or its phase, by name.
    let entry = match crate::phases::journal_label(d, &task) {
        Some(label) => craftcrew_core::journal::entry_labeled(&label, &task, &when, &files),
        None => craftcrew_core::journal::entry(n, &task, &when, &files),
    };
    match craftcrew_core::journal::append(&s.workdir, &entry) {
        Ok(()) => log::info!("session {session_id}: message {n} ({}) in {}", task.state, craftcrew_core::journal::FILE),
        Err(e) => log::warn!("session {session_id}: {}: {e}", s.workdir.join(craftcrew_core::journal::FILE).display()),
    }
}

/// What `task` (ended as it is given here: its state and answer are the outcome's) made goes into
/// the results manifest of its message, `n` ([`craftcrew_core::results`]); returned are the files
/// that are its own, for its journal entry. A phase's report names what is a result and what a
/// preview. One writer at a time: the steps of a crew end at once and share the manifest.
fn record_results(d: &Daemon, s: &Session, n: usize, task: &Task) -> Vec<ResultFile> {
    let part = crate::phases::part_of(task).filter(|p| p.kind == craftcrew_proto::ipc::PhasePartKind::Phase);
    let report = part
        .as_ref()
        .filter(|_| task.state == TaskState::Done)
        .and_then(|_| craftcrew_proto::phases::parse_report(task.final_text.as_deref().unwrap_or_default()).ok())
        .unwrap_or_default();
    let made = craftcrew_core::results::Made {
        session: &s.id,
        message: n,
        task: &task.id,
        apps: &task.apps,
        since_ms: task.started_at,
        phase: part.as_ref().map(|p| (p.n, p.run)),
        named_files: &report.files,
        named_previews: &report.previews,
    };
    let _guard = d.results_lock.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    craftcrew_core::results::record(&s.workdir, &made).unwrap_or_else(|e| {
        // The entry still says what changed; only the manifest is missing.
        log::warn!("session {}: the results of message {n} in {}: {e}", s.id, craftcrew_core::results::file(&s.workdir, n).display());
        task.started_at.map(|since| craftcrew_core::results::scan(&s.workdir, since, i64::MAX)).unwrap_or_default()
    })
}

/// `sessions.results {id, message}`: which message.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum MessageRef {
    /// Its number in the session, from 1.
    Number(usize),
    /// The id of one of its tasks (a crew's: any of its parts).
    Task(String),
}

/// `sessions.results {id, message?}`: what the session's messages made, as data — the manifest
/// of the message named, or of every message that has one, oldest first. Only files that are
/// still there, as they are now. A message from before the manifests has none.
pub fn results(d: &Daemon, id: &str, message: Option<MessageRef>) -> Result<SessionResults, String> {
    let s = session(d, id)?;
    let n = match message {
        None => None,
        Some(MessageRef::Number(n)) => Some(n),
        Some(MessageRef::Task(task)) => {
            let tasks = d.db.with(|c| session_tasks(c, &s.id)).map_err(|e| e.to_string())?;
            let task = tasks.iter().find(|t| t.id == task.trim()).ok_or_else(|| format!("session \"{}\" has no task \"{task}\"", s.title))?;
            Some(message_number(&tasks, task))
        }
    };
    let manifests = match n {
        Some(n) => craftcrew_core::results::read(&s.workdir, n).into_iter().collect(),
        None => craftcrew_core::results::read_all(&s.workdir),
    };
    let manifests = manifests.into_iter().map(|m| craftcrew_core::results::present(&s.workdir, m)).collect();
    Ok(SessionResults { session: s.id, manifests })
}

/// The files task `task` of message `n` made, as the message's manifest has them.
pub(crate) fn results_of(s: &Session, n: usize, task: &str) -> Vec<ResultFile> {
    let manifest = craftcrew_core::results::read(&s.workdir, n).unwrap_or_default();
    manifest.files.into_iter().filter(|f| f.task.as_deref() == Some(task)).collect()
}

/// The installed apps, in the usual order.
fn installed(d: &Daemon) -> Result<Vec<CraftApp>, String> {
    let scan = crate::methods::manage_config(d)?.scan;
    Ok(CraftApp::ALL.iter().copied().filter(|a| craftcrew_craft::status_of(&scan, *a).installed).collect())
}
