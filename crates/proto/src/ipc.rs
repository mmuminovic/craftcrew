//! Messages between `craftcrew daemon` and its clients (`craftcrew`, the desktop app, `craftcrew mcp`) over the
//! Unix socket `~/.craftcrew/craftcrew.sock`: one JSON object per line, no HTTP, no tokens.
//!
//! ```text
//! client → daemon   {"id": 1, "method": "hello", "params": {"protocol": 1, "client": "craftcrew 0.1.0"}}
//! daemon → client   {"id": 1, "result": {"protocol": 1, "version": "0.1.0", "pid": 4242, "build": "0.1.0+9f3c…", "methods": ["agents.install", …]}}
//! daemon → client   {"id": 2, "error": {"message": "unknown method \"x\""}}
//! daemon → client   {"push": {"type": "task", "id": "abc123", …}}   (after `subscribe`)
//! ```

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub use crate::SessionMode;
use crate::{
    AgentEvent, AgentKind, ApprovalDecision, CommandKind, CraftApp, InstallAction, Narrator, PermissionMode, PermissionSource, PhaseState,
    ProjectState, RecipeStepState, ReviewVerdict, Risk, TaskKind, TaskState, TransferAs, TtsCredits, TtsProvider,
};

/// The version of this protocol. A client and a daemon with different numbers cannot work
/// together; with the same number they can, even when they are different builds.
///
/// **Bump it** when a client or daemon built before the change would misread one built after it:
/// a method or field is removed or renamed; a field changes its type, unit or meaning; a param
/// that was optional becomes required; a method starts to do something else under the same
/// name; an enum that existing messages already carry gets a value older code cannot parse.
///
/// **Do not bump it** for what older code ignores or never meets: a new method (clients can look
/// in [`HelloReply::methods`]), a new optional param or result field (`#[serde(default)]`), a new
/// kind of [`Push`] (a client skips a line it does not understand).
///
/// `hello` never fails over the version: the reply carries the daemon's number and the client
/// compares ([`HelloReply::protocol`]). On a connection that said another number the daemon
/// answers only [`ANY_VERSION_METHODS`], so every version of `craftcrew` can see what runs and stop it.
pub const PROTOCOL_VERSION: u32 = 1;

/// The methods the daemon answers whatever protocol the client speaks: enough to see which
/// daemon runs and to stop it. Their params and the fields `pid`, `version` and `protocol` of
/// their results never change.
pub const ANY_VERSION_METHODS: [&str; 3] = [HELLO, "status", "shutdown"];

/// The first request on a connection.
pub const HELLO: &str = "hello";
/// Asks the daemon to send [`Push`] messages on this connection from now on.
pub const SUBSCRIBE: &str = "subscribe";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Request {
    pub id: u64,
    pub method: String,
    #[serde(default, skip_serializing_if = "Value::is_null")]
    pub params: Value,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorBody {
    pub message: String,
}

/// The answer to the request with the same `id`: `result` or `error`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Response {
    pub id: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<ErrorBody>,
}

impl Response {
    pub fn ok(id: u64, result: Value) -> Self {
        Self { id, result: Some(result), error: None }
    }

    pub fn err(id: u64, message: impl Into<String>) -> Self {
        Self { id, result: None, error: Some(ErrorBody { message: message.into() }) }
    }

    /// `result` (`null` when absent), or the error message.
    pub fn into_result(self) -> Result<Value, String> {
        match self.error {
            Some(e) => Err(e.message),
            None => Ok(self.result.unwrap_or(Value::Null)),
        }
    }
}

/// What the daemon sends without being asked.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Push {
    /// Something an agent reported for a task.
    Event { task_id: String, event: AgentEvent },
    /// A task was added or changed.
    Task(TaskSummary),
    /// An app was found, started, connected or lost.
    App(AppStatus),
    /// A risky action waits for the user.
    Approval(ApprovalRequest),
    /// An install, update or rollback goes on (`updates.prepare` / `updates.apply`).
    Progress(InstallProgress),
    /// A recipe run started, changed state or ended.
    Recipe(RecipeRunSummary),
    /// A step of a recipe run changed.
    RecipeStep { run_id: String, step: RecipeStepInfo },
    /// A session was made, renamed, got a message, or one of its messages changed state.
    Session(SessionSummary),
    /// A session was deleted (its tasks and files stay).
    SessionDeleted { id: String },
    /// An install of something the media tools need goes on (`deps.install`).
    Dep(crate::deps::DepProgress),
    /// `config.toml` became unusable, got settings CraftCrew does not know, or is fine again.
    Settings(crate::settings::SettingsHealth),
}

/// What an install, update or rollback is doing now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstallProgress {
    pub app: CraftApp,
    pub action: InstallAction,
    /// What happens now, for people ("Downloading vectorcraft-0.9.0-macos-universal.dmg").
    pub step: String,
    /// Bytes so far of a download, with its size when known.
    pub done: Option<u64>,
    pub total: Option<u64>,
}

/// One line from the daemon: a response or a push.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ServerMessage {
    /// Boxed: a push (a session's summary with its work in phases) is much larger than a response.
    Push {
        push: Box<Push>,
    },
    Response(Response),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TaskSummary {
    pub id: String,
    pub kind: TaskKind,
    pub state: TaskState,
    pub apps: Vec<CraftApp>,
    pub agent: Option<AgentKind>,
    pub permission: PermissionMode,
    /// The start of the prompt.
    pub title: String,
    pub created_at: i64,
    pub started_at: Option<i64>,
    pub finished_at: Option<i64>,
    /// The session it is a message of (`sessions.*`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    /// A message of a session that started a fresh agent conversation instead of resuming the
    /// last one: `context` (it had grown past `sessions.fresh_after_tokens`) or `user` (asked for).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fresh_reason: Option<String>,
    /// Its part in a message done by a crew (a session with an agent per app and several apps):
    /// `coordinator` (the plan), `step` (one app's part) or `merge` (the answer); the message's
    /// tasks share `batch_id`, the coordinator's id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crew_role: Option<String>,
    /// A `step`: its id in the plan.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crew_step: Option<String>,
    /// What the user marked a session's message as: `talk` (talk only), or `review` (written while
    /// a plan or a phase waits for their decision); none: the agent tells talk from work.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intent: Option<String>,
    /// Its part in its session's work in phases.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phase: Option<PhasePart>,
    /// The prompt template a session's message was sent with (its id): the prompt is the user's
    /// own words.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,
    /// Why its last run ended without finishing (`craftcrew_proto::ending`): on a task that
    /// failed, was cancelled or waits for a limit, and on one that is back in the queue to go on
    /// by itself (`queued` with `out_of_turns` or `interrupted`). None: it ended well, or has not
    /// run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_reason: Option<crate::ending::EndReason>,
}

/// A task's part in its session's work in phases: a version of the plan (or its questions), a run
/// of a phase, or talk while a decision waits. Kept with the task (`tasks.phase`), so the daemon,
/// the window and the CLI know it without reading the prompt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhasePart {
    /// The project (`ProjectInfo.id`).
    pub project: String,
    pub kind: PhasePartKind,
    /// A phase's run: the phase's number in the plan, from 1.
    #[serde(default)]
    pub n: u32,
    /// A phase's run: which one, from 1.
    #[serde(default)]
    pub run: u32,
}

/// What a task is in work in phases.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PhasePartKind {
    Plan,
    Phase,
    Talk,
}

impl PhasePart {
    /// The plan of `project`.
    pub fn plan(project: &str) -> Self {
        Self { project: project.to_owned(), kind: PhasePartKind::Plan, n: 0, run: 0 }
    }

    /// Run `run` of phase `n` of `project`.
    pub fn phase(project: &str, n: u32, run: u32) -> Self {
        Self { project: project.to_owned(), kind: PhasePartKind::Phase, n, run }
    }

    /// Talk while a decision of `project` waits.
    pub fn talk(project: &str) -> Self {
        Self { project: project.to_owned(), kind: PhasePartKind::Talk, n: 0, run: 0 }
    }

    /// As kept in `tasks.phase`: `plan:<project>`, `phase:<project>:<n>:<run>`, `talk:<project>`.
    pub fn encode(&self) -> String {
        match self.kind {
            PhasePartKind::Plan => format!("plan:{}", self.project),
            PhasePartKind::Phase => format!("phase:{}:{}:{}", self.project, self.n, self.run),
            PhasePartKind::Talk => format!("talk:{}", self.project),
        }
    }

    /// From `tasks.phase`; `None`: not one.
    pub fn decode(text: &str) -> Option<Self> {
        let mut parts = text.split(':');
        let (kind, project) = (parts.next()?, parts.next()?);
        if project.is_empty() {
            return None;
        }
        match kind {
            "plan" => Some(Self::plan(project)),
            "talk" => Some(Self::talk(project)),
            "phase" => Some(Self::phase(project, parts.next()?.parse().ok()?, parts.next()?.parse().ok()?)),
            _ => None,
        }
    }
}

/// A skill agents may get (`skills.list`): a how-to copied to their working folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillInfo {
    pub name: String,
    /// What it is for and when to use it (the frontmatter's `description`).
    pub description: String,
    /// Built into CraftCrew rather than from `~/.craftcrew/skills`.
    pub builtin: bool,
    /// Agents get it unless `skills.disabled` names it.
    pub enabled: bool,
}

/// A prompt template (`templates.list`): a ready brief a message is shaped into
/// (`sessions.send {template}`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TemplateInfo {
    pub id: String,
    pub name: String,
    /// The group it is listed in ("Spec ad", "UGC video", …).
    pub category: String,
    /// When to pick it.
    #[serde(default)]
    pub description: String,
    /// The skills its agent gets besides the session's.
    #[serde(default)]
    pub skills: Vec<String>,
    /// Big enough for phases: choosing it turns "Plan first" on.
    #[serde(default)]
    pub plan_first: bool,
    /// Its brief has prompts for an AI image or video tool: the clips and the music the user makes
    /// themselves from the prompts CraftCrew writes; the stills too, unless this computer has a
    /// picture generator (`generator_note` says which it is).
    #[serde(default)]
    pub generator: bool,
    /// With `generator`: what to tell the user of it, as things stand on this computer now
    /// (`agents.capabilities`, `images.generate`): its pictures are made here, or everything is
    /// theirs to generate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generator_note: Option<String>,
    /// Built into CraftCrew rather than from `~/.craftcrew/templates`.
    #[serde(default)]
    pub builtin: bool,
    /// The `{{FIELDS}}` the agent fills from the request.
    #[serde(default)]
    pub fields: Vec<String>,
    /// The brief itself; only `templates.get` sends it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
}

/// A session (`sessions.list`, `sessions.create`): a conversation whose messages all work in one
/// folder, each continuing the agent's session of the one before.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionSummary {
    pub id: String,
    pub title: String,
    /// `~/CraftCrew/sessions/<id>/`: every file of the session is saved here.
    pub workdir: String,
    pub created_at: i64,
    pub updated_at: i64,
    /// How many messages were sent.
    pub message_count: u32,
    /// The state of the last message.
    pub state: Option<TaskState>,
    /// The agent of the last message.
    pub agent: Option<AgentKind>,
    /// The skills its agent gets, by name (`sessions.set_skills`); `None`: the default ones
    /// (`skills.list` → `enabled`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skills: Option<Vec<String>>,
    /// One agent for every app, or an agent per app (`sessions.set_mode`).
    #[serde(default)]
    pub mode: SessionMode,
    /// In a `per_app` session: each app's agent (its lane), in the order they first worked.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub agents: Vec<SessionAgent>,
    /// The narrator its messages speak with (`sessions.set_narrator`); `None`: the settings'.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub narrator: Option<Narrator>,
    /// Its work in phases, the latest (`sessions.send {plan_first}`, `phases.get`); `None`: none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<Box<ProjectInfo>>,
    /// What its messages are sent with until a message changes it (`sessions.send`).
    #[serde(default, skip_serializing_if = "SessionSettings::is_empty")]
    pub settings: SessionSettings,
    /// How far its last message is, while that one works (`sessions.answer` has it for any
    /// message): parts done, and what each of the others does or waits for. The seconds in it
    /// are as of when this was sent: ask `sessions.answer` for them now.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub progress: Option<crate::progress::MessageProgress>,
}

/// What a session's messages are sent with: the choices of its last message. A message that
/// leaves a choice out (or sends `null`) keeps the session's; one that names it changes it from
/// that message on. `""` takes a template, model or effort off, `"default"` a permission.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionSettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<AgentKind>,
    /// `None`: "Default" (`[agents.<agent>] model`, else the CLI's).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effort: Option<String>,
    /// `None`: the default mode (per app as `[apps.<app>]` says).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permission: Option<PermissionMode>,
    /// The apps the agent may use; `None`: never chosen; empty: every installed one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub apps: Option<Vec<CraftApp>>,
    /// The prompt template every work message goes with (its id).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,
    /// Talk only.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub talk: bool,
    /// Plan first: a message that is not about work in phases still going plans first.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub plan_first: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_accept: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_next: Option<bool>,
    /// Whether the agents may make pictures with `generate_image`; `None`: as the settings say
    /// (`images.generate`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generate_images: Option<bool>,
    /// How many pictures one message may make before the user is asked; `None`:
    /// `images.max_per_message`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub images_per_message: Option<u32>,
}

impl SessionSettings {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// A session's work in phases ("Plan first"): the plan the agent wrote, and its phases, each run
/// as a message of its own that waits for the user's decision.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectInfo {
    pub id: String,
    pub session: String,
    pub state: ProjectState,
    /// The task of the plan's latest version.
    #[serde(default)]
    pub plan_task: Option<String>,
    /// The plan's version: 1, then one more for every Improve of the plan.
    #[serde(default)]
    pub plan_version: u32,
    /// The plan, once it was valid.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan: Option<crate::phases::Plan>,
    /// The agent asked questions before planning: the session's next message answers them.
    #[serde(default)]
    pub asking: bool,
    #[serde(default)]
    pub auto_accept: bool,
    #[serde(default)]
    pub auto_next: bool,
    /// Why it failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Why an automatic run (Auto-accept) stopped and waits for the user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stopped_reason: Option<String>,
    /// The phases approved by Auto-accept that the user has not looked at yet.
    #[serde(default)]
    pub auto_approved_count: u32,
    /// The phase that runs or waits for the user (its number, from 1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current: Option<u32>,
    /// The phase `phases.start_next` would start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<u32>,
    #[serde(default)]
    pub phases: Vec<PhaseInfo>,
    pub created_at: i64,
    pub updated_at: i64,
}

/// One phase of a project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhaseInfo {
    /// Its number in the plan, from 1.
    pub n: u32,
    /// Its id in the plan (`phases/NN-<id>/`).
    pub id: String,
    #[serde(default)]
    pub title: String,
    pub state: PhaseState,
    /// How many times it ran (0: not yet).
    #[serde(default)]
    pub iteration: u32,
    /// The task of its latest run.
    #[serde(default)]
    pub task: Option<String>,
    /// The report of its latest run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub report: Option<crate::phases::PhaseReport>,
    /// The report's file, relative to the session's folder (`phases/01-brief/report-v1.md`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub report_file: Option<String>,
    /// Approved: the files locked with it, relative to the session's folder.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub locked: Vec<String>,
    /// Approved by Auto-accept: still the user's to review.
    #[serde(default)]
    pub auto_approved: bool,
    pub updated_at: i64,
}

/// One lane of a `per_app` session: the agent of one app and its own conversation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionAgent {
    pub app: CraftApp,
    pub agent: AgentKind,
    /// How many messages it was given.
    pub messages: u32,
    /// Its last message's task.
    pub last_task: String,
    /// What the last request of its last message read (Claude only).
    #[serde(default)]
    pub context_tokens: Option<u64>,
    /// The state of its last message.
    #[serde(default)]
    pub state: Option<TaskState>,
}

/// One message of a session: its task and everything it reported.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SessionMessage {
    pub task: TaskInfo,
    /// Oldest first.
    pub events: Vec<AgentEvent>,
    /// The approvals still waiting.
    #[serde(default)]
    pub approvals: Vec<ApprovalInfo>,
}

/// A session's last message as one thing (`sessions.answer`), however many tasks did it: a crew's
/// plan, steps and answer are one message, and so is one agent's task.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MessageAnswer {
    /// It has not answered yet: something of it still works or waits.
    pub open: bool,
    /// How it stands: `running` while open, else how its answer (or what stands for it) ended.
    pub state: TaskState,
    /// The task that holds the answer: one agent's own, a crew's answer, or its coordinator when
    /// it answered itself (a quiz, words) or its plan failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task: Option<String>,
    /// The answer for the user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Why it did not finish.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Every task of the message, oldest first.
    #[serde(default)]
    pub tasks: Vec<TaskSummary>,
    /// How far it is: the parts done and, while it is open, what each of the others does or
    /// waits for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub progress: Option<crate::progress::MessageProgress>,
}

/// What `sessions.send` made: the session (new, when none was named) and the message's task.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SessionSent {
    pub session: SessionSummary,
    pub task: TaskSummary,
    /// What may not be what was meant, e.g. a model the CLI does not list.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
    /// The media tools the message's skills or template need that are not on this computer
    /// (one of `warnings` says so in words): what an Install action would install.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub missing_deps: Vec<crate::deps::DepId>,
}

/// `tasks.enqueue`: the tasks made, and what may not be what was meant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Enqueued {
    pub tasks: Vec<TaskSummary>,
    #[serde(default)]
    pub warnings: Vec<String>,
}

/// A model or an effort for a task (`tasks.enqueue`): one for whichever agent runs it (`"opus"`),
/// or one per agent (`{"claude": "opus", "codex": "gpt-6-sol"}`, for `--agent both`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AgentValue {
    One(String),
    PerAgent(std::collections::BTreeMap<AgentKind, String>),
}

impl AgentValue {
    /// The value for `agent`: the one value, or its own.
    pub fn for_agent(&self, agent: AgentKind) -> Option<&str> {
        match self {
            Self::One(v) => Some(v.as_str()),
            Self::PerAgent(map) => map.get(&agent).map(String::as_str),
        }
        .map(str::trim)
        .filter(|v| !v.is_empty())
    }
}

/// A session in full (`sessions.get`): its messages, oldest first.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SessionInfo {
    #[serde(flatten)]
    pub summary: SessionSummary,
    pub messages: Vec<SessionMessage>,
    /// The clips the user was asked to make in a tool of their own and what came back in
    /// `assets/takes/` (`sessions.handoff`); `None`: the session hands nothing over.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handoff: Option<crate::handoff::SessionHandoff>,
}

/// What an agent CLI reported a task used: its own numbers, never an amount of money (on a
/// subscription there is none, whatever a report like Claude's `total_cost_usd` says).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskUsage {
    /// Everything read, cached or not.
    pub input_tokens: Option<u64>,
    pub output_tokens: Option<u64>,
    pub turns: Option<u32>,
    /// The part of `input_tokens` read from the prompt cache.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_read_tokens: Option<u64>,
    /// The part of `input_tokens` written to the prompt cache.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_write_tokens: Option<u64>,
    /// What the agent read in its last request (Claude only; Codex does not say).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_tokens: Option<u64>,
}

/// A row of the history (`tasks.history`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HistoryRow {
    #[serde(flatten)]
    pub summary: TaskSummary,
    pub usage: Option<TaskUsage>,
    /// When it was created, local time (`12.10. 20:34`), as the daemon reads the time zone.
    #[serde(default)]
    pub when: String,
}

/// One page of the history and how many tasks match in all.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HistoryPage {
    pub total: u64,
    pub offset: u32,
    pub tasks: Vec<HistoryRow>,
}

/// The tasks since a moment (`tasks.stats`; by default since the start of today, local time).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskStats {
    /// Unix ms.
    pub since: i64,
    pub total: u32,
    /// Agent tasks by agent, most first.
    pub by_agent: Vec<(AgentKind, u32)>,
    /// By app (a task in two apps counts in both), most first.
    pub by_app: Vec<(CraftApp, u32)>,
    pub done: u32,
    pub failed: u32,
    pub cancelled: u32,
    /// Still queued, running, waiting or limited.
    pub active: u32,
    /// How many times an agent hit its subscription limit.
    pub limit_hits: u32,
}

impl TaskStats {
    /// Done of the finished (done + failed), in percent; `None` before any finished.
    pub fn success_percent(&self) -> Option<u32> {
        let finished = self.done + self.failed;
        (finished > 0).then(|| (self.done * 100 + finished / 2) / finished)
    }
}

/// One stored event of a task (`tasks.events`), oldest first.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TaskEvent {
    /// Grows with every event: `after` this one gives the next ones.
    pub id: i64,
    /// When it happened (unix ms).
    pub ts: i64,
    pub event: AgentEvent,
}

/// A task in full (`tasks.get`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TaskInfo {
    #[serde(flatten)]
    pub summary: TaskSummary,
    pub batch_id: Option<String>,
    pub prompt: String,
    pub permission_source: Option<String>,
    /// The agent's session, for resuming.
    pub session_id: Option<String>,
    /// `~/CraftCrew/tasks/<id>/`.
    pub workdir: String,
    pub final_text: Option<String>,
    pub error: Option<String>,
    pub usage: Option<Value>,
    pub model: Option<String>,
    /// The effort asked for; `None`: `[agents.<agent>] effort`, then the CLI's own.
    #[serde(default)]
    pub effort: Option<String>,
    pub max_turns: Option<u32>,
    /// The task this one continues (`craftcrew continue`).
    #[serde(default)]
    pub parent: Option<String>,
    /// Files and folders with the material it works from.
    #[serde(default)]
    pub folders: Vec<String>,
}

/// One official app on this Mac (`apps.list`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppStatus {
    pub app: CraftApp,
    pub state: AppState,
    pub installed: bool,
    /// The `.app` bundle.
    pub path: Option<String>,
    pub version: Option<String>,
    pub running: bool,
    pub pid: Option<u32>,
    /// The port CraftCrew uses for the app's control channel.
    pub control_port: Option<u16>,
    pub channel: ChannelState,
    /// The official `<app>-cli` CraftCrew can use.
    pub cli_version: Option<String>,
    /// Is that CLI from the release of the installed app ([`cli_matches`])? `Some(false)`: it is
    /// not, so CraftCrew does not use it and the app's official tools are missing until the
    /// matching one is installed. `None`: no app, no CLI, or a CLI whose version is not known.
    #[serde(default)]
    pub cli_matches: Option<bool>,
    /// Something wrong with the installation, for people.
    pub problem: Option<String>,
    /// CraftCrew started this process (not the user, and not one it only attached to), so
    /// `apps.stop_started` may quit it.
    #[serde(default)]
    pub started_by_craftcrew: bool,
    /// Installed from an official package or built from source (`craftcrew-install.json`).
    #[serde(default)]
    pub source: crate::AppSource,
    /// Built from source: the commit, short (7 characters).
    #[serde(default)]
    pub commit: Option<String>,
}

/// Is an `<app>-cli` of `cli_version` from the release of the app at `version`? An app and its
/// CLI are built together and the CLI's tools follow the app's commands, so only the same
/// version counts. `None` when either is unknown (a configured CLI outside a version folder is
/// `"unknown"`).
pub fn cli_matches(version: Option<&str>, cli_version: Option<&str>) -> Option<bool> {
    match (version, cli_version) {
        (Some(app), Some(cli)) if cli != "unknown" && !app.is_empty() => Some(app == cli),
        _ => None,
    }
}

/// What CraftCrew can do with an app right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppState {
    NotInstalled,
    NotRunning,
    /// Opened from the Dock or Finder: no control channel until it is restarted with one.
    RunningWithoutChannel,
    RunningWithChannel,
}

/// Whether the control channel answered on the app's port.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChannelState {
    /// It answered a harmless request.
    Responds,
    /// Nothing answered (no channel, or the app is not running).
    NoAnswer,
    /// The app requires a token and CraftCrew has none (PhotoCraft).
    TokenMissing,
    /// The app refused CraftCrew's token.
    TokenRejected,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ApprovalRequest {
    pub id: i64,
    pub task_id: String,
    /// What it is about: `"app": "<app>"`, or `"tool": "<hub tool>"` for a tool without an app.
    #[serde(flatten)]
    pub subject: crate::subject::Subject,
    pub action: String,
    pub params: Value,
    pub reason: Option<String>,
    pub created_at: i64,
}

/// An approval with its decision (`approvals.list`, `approvals.decide`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ApprovalInfo {
    pub id: i64,
    pub task_id: String,
    /// What it is about: `"app": "<app>"`, or `"tool": "<hub tool>"` for a tool without an app.
    #[serde(flatten)]
    pub subject: crate::subject::Subject,
    /// The kind of action (`file.close`, `app.quit`, `apps.restart`; for a hub tool what it would
    /// do, e.g. `cut.overwrite`).
    pub action: String,
    pub params: Value,
    /// What the agent wants, for the user.
    pub reason: Option<String>,
    pub created_at: i64,
    /// `None` while it waits.
    pub decision: Option<ApprovalDecision>,
    pub decided_at: Option<i64>,
}

impl ApprovalInfo {
    /// It asks about a command not reviewed yet (`Risk::Unreviewed`): the user may allow it for
    /// good (`approvals.decide` with `always_command`).
    pub fn about_unreviewed(&self) -> bool {
        self.reason.as_deref().is_some_and(|r| r.contains(NOT_REVIEWED))
    }
}

/// `hello` params.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hello {
    pub protocol: u32,
    /// Who is asking: the program's name, then anything (`craftcrew 0.1.0`). The daemon keeps
    /// the name (`craftcrew`, `craftcrew-app`, `craftcrew-mcp`, `hub:<task>`) for the connection
    /// and writes it beside what the connection decides.
    pub client: String,
    /// The task whose agent started this client ([`TASK_VAR`] of the client's environment);
    /// `None`: a person's terminal or the window. Such a connection decides no approval and
    /// changes no setting unless that task runs in Dangerous mode.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task: Option<String>,
}

/// The environment variable every agent process of a task is started with: the task's id. What
/// the agent starts inherits it, so `craftcrew` run by an agent says in `hello` whose it is.
pub const TASK_VAR: &str = "CRAFTCREW_TASK";

/// [`TASK_VAR`] of this process, when it is set to something.
pub fn task_of_env() -> Option<String> {
    std::env::var(TASK_VAR).ok().map(|id| id.trim().to_owned()).filter(|id| !id.is_empty())
}

/// `hello` result.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HelloReply {
    /// The protocol the daemon speaks ([`PROTOCOL_VERSION`] of its build), whatever the client said.
    pub protocol: u32,
    /// The daemon's version.
    pub version: String,
    pub pid: u32,
    /// Which build of the daemon's code runs: the same for every program built from the same
    /// source, different after any change to it. Empty from a daemon older than this field.
    #[serde(default)]
    pub build: String,
    /// The methods the daemon answers, sorted. Empty from a daemon older than this field.
    #[serde(default)]
    pub methods: Vec<String>,
}

impl HelloReply {
    /// Whether the daemon answers `method`; `true` when it did not say (an older daemon).
    pub fn has_method(&self, method: &str) -> bool {
        self.methods.is_empty() || self.methods.iter().any(|m| m == method)
    }
}

/// `apps.start` / `apps.restart` result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppStarted {
    pub status: AppStatus,
    /// The app already ran with its channel; CraftCrew only connected.
    pub attached: bool,
    pub port: u16,
    /// The configured port was taken, so the app got another one (now in `config.toml`).
    pub port_changed: bool,
}

/// How an app was asked to quit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuitHow {
    /// Its own quit command over the control channel.
    Channel,
    /// macOS (`osascript … quit`).
    Os,
    /// Its windows were asked to close by the system: Linux `wmctrl -i -c`, Windows `taskkill`
    /// without `/F` (WM_CLOSE).
    WindowManager,
    /// SIGTERM (`--force`).
    Signal,
}

/// How quitting one app CraftCrew started went (`apps.stop_started`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StopOutcome {
    /// It quit.
    Stopped,
    /// It is still open, probably asking the user about unsaved changes.
    StillRunning,
    /// It could not be asked to quit (`message` says why).
    Failed,
}

/// `apps.stop_started` result: one per app CraftCrew had started.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StartedStopped {
    pub app: CraftApp,
    pub pid: u32,
    pub outcome: StopOutcome,
    #[serde(default)]
    pub message: Option<String>,
}

/// `apps.stop` result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppStopped {
    pub app: CraftApp,
    pub was_running: bool,
    pub how: Option<QuitHow>,
}

/// One command of one app version, as the app lists it (`engine.commands`) and as CraftCrew
/// classifies it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommandInfo {
    pub id: String,
    pub label: Option<String>,
    /// The menu path, e.g. `["File", "New"]`.
    #[serde(default)]
    pub menu: Vec<String>,
    pub shortcut: Option<String>,
    /// The parameters as the app describes them (usually a short text).
    pub params: Option<Value>,
    /// Enabled when the list was read (depends on the open document).
    pub enabled: Option<bool>,
    /// A UI command (dialog, panel) rather than an engine command.
    #[serde(default)]
    pub ui: bool,
    pub kind: CommandKind,
    /// Set for `Risky`.
    pub risk: Option<Risk>,
    /// When or why, for people, e.g. "with `force: true`".
    pub note: Option<String>,
    /// Where the classification comes from: `docs/APPS.md`, a name rule such as `*.list`,
    /// or the default for an unknown command.
    pub basis: String,
}

/// `app.commands` result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppCommands {
    pub app: CraftApp,
    pub version: String,
    /// When the app was asked (unix ms).
    pub fetched_at: i64,
    /// All commands of the version; `commands` may be filtered.
    pub total: usize,
    pub commands: Vec<CommandInfo>,
}

/// A command whose parameters, label or classification changed between two versions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommandChange {
    pub old: CommandInfo,
    pub new: CommandInfo,
}

/// `app.diff` result: what `new` can do that `old` could not, and the other way around.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommandsDiff {
    pub app: CraftApp,
    pub old: String,
    pub new: String,
    pub added: Vec<CommandInfo>,
    pub removed: Vec<CommandInfo>,
    pub changed: Vec<CommandChange>,
}

/// What a version brought compared with the previous one, kept with its command list
/// (`capabilities.diff_json`): the ids only.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandsSummary {
    /// The version compared with: the one updated from, else the newest older one stored.
    pub previous: Option<String>,
    /// `previous` is newer (a rollback): for information only, nothing is suspicious.
    #[serde(default)]
    pub informative: bool,
    pub added: Vec<String>,
    pub removed: Vec<String>,
    pub changed: Vec<String>,
    /// Of `added`, those worth a review (`capabilities::suspicious`).
    pub suspicious: Vec<String>,
    /// Of `removed`, those `docs/APPS.md` or the permission policy name.
    pub removed_documented: Vec<String>,
}

/// How a command waiting for review is described, in its note and in the approval question
/// ("PhotoCraft wants to use `x`, new in 0.15.1 and not reviewed yet").
pub const NOT_REVIEWED: &str = "not reviewed yet";

/// A command waiting for the user's review.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unreviewed {
    pub id: String,
    pub label: Option<String>,
    /// The version it came with.
    pub version: String,
    /// What makes it suspicious: the word in its id or parameters.
    pub word: String,
}

/// `app.whats_new`: what the installed version of an app brought, and what waits for review.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WhatsNew {
    pub app: CraftApp,
    pub version: String,
    pub summary: CommandsSummary,
    /// The waiting commands of every stored version (the installed one's first).
    pub unreviewed: Vec<Unreviewed>,
    /// When the app was last installed, updated or rolled back to this version (unix ms).
    pub updated_at: Option<i64>,
    /// The installed version's list was read from its `<app>-cli` only, without the commands of
    /// the app's window (menus, dialogs); `app.read_commands` reads the whole list from the app.
    #[serde(default)]
    pub headless: bool,
}

impl WhatsNew {
    /// "New in 0.15.1: 11 new, 0 removed, 28 changed; 2 waiting for review".
    pub fn line(&self) -> String {
        let s = &self.summary;
        let mut line = format!("New in {}: {} new, {} removed, {} changed", self.version, s.added.len(), s.removed.len(), s.changed.len());
        if let Some(previous) = &s.previous {
            line.push_str(&format!(" (since {previous})"));
        }
        if !self.unreviewed.is_empty() {
            line.push_str(&format!("; {} waiting for review", self.unreviewed.len()));
        }
        line
    }

    /// One warning per documented risky command the version no longer has.
    pub fn warnings(&self) -> Vec<String> {
        self.summary
            .removed_documented
            .iter()
            .map(|id| format!("documented risky command `{id}` no longer exists in {} {}", self.app.display_name(), self.version))
            .collect()
    }
}

/// `app.review` params: the user's verdict on a command (`None` with `reset`: forget it).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewParams {
    pub app: CraftApp,
    pub command: String,
    #[serde(default)]
    pub verdict: Option<ReviewVerdict>,
}

/// A file of an official release.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReleaseAsset {
    pub name: String,
    /// `browser_download_url`.
    pub url: String,
    pub size: Option<u64>,
}

/// Where an update of CraftCrew itself is (`updates.self`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SelfUpdateState {
    /// Nothing is being done.
    #[default]
    Idle,
    /// Downloading, checking and putting the new CraftCrew.app in place.
    Updating,
    /// The new CraftCrew.app is in place (`app`): the window opens it and closes.
    Ready,
    /// It did not work (`error`); the old CraftCrew.app is untouched.
    Failed,
}

/// CraftCrew's own version against its newest release (`github.com/mmuminovic/craftcrew/releases`,
/// `updates.self_release_url`), and an update the user asked for (`updates.self_apply`). Nothing is
/// updated by itself.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelfUpdate {
    /// The running version.
    pub current: String,
    /// The newest release's version, once a check answered.
    #[serde(default)]
    pub latest: Option<String>,
    /// That release is newer than this one.
    #[serde(default)]
    pub newer: bool,
    /// Its notes (the release's text) and its page.
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub page: Option<String>,
    /// The built app this Mac takes from it (`CraftCrew-macos-<arch>.zip`); `None`: the release
    /// has none, and `command` updates from the source.
    #[serde(default)]
    pub asset: Option<String>,
    #[serde(default)]
    pub command: Option<String>,
    /// When a check last answered (unix ms); why the last one failed.
    #[serde(default)]
    pub checked_at: Option<i64>,
    #[serde(default)]
    pub check_error: Option<String>,
    #[serde(default)]
    pub state: SelfUpdateState,
    /// What the update is doing now.
    #[serde(default)]
    pub progress: Option<String>,
    /// `Failed`: why.
    #[serde(default)]
    pub error: Option<String>,
    /// `Ready`: the new CraftCrew.app.
    #[serde(default)]
    pub app: Option<String>,
}

/// An operating system CraftCrew knows the official packages of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Os {
    #[serde(rename = "macos")]
    MacOs,
    #[serde(rename = "linux")]
    Linux,
    #[serde(rename = "windows")]
    Windows,
}

impl Os {
    /// As `std::env::consts::OS` names it.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::MacOs => "macos",
            Self::Linux => "linux",
            Self::Windows => "windows",
        }
    }
}

/// A processor architecture, named as `std::env::consts::ARCH` and the Linux packages name it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Arch {
    #[serde(rename = "x86_64")]
    X86_64,
    #[serde(rename = "aarch64")]
    Aarch64,
    #[serde(rename = "x86")]
    X86,
    #[serde(rename = "riscv64")]
    Riscv64,
}

impl Arch {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::X86_64 => "x86_64",
            Self::Aarch64 => "aarch64",
            Self::X86 => "x86",
            Self::Riscv64 => "riscv64",
        }
    }
}

/// Where CraftCrew runs, which decides the package it takes from a release (`docs/APPS.md` ›
/// Packages and releases).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Platform {
    pub os: Os,
    pub arch: Arch,
}

impl Platform {
    /// This machine; `None` on a system or processor no official package is made for.
    pub fn current() -> Option<Self> {
        Self::from_consts(std::env::consts::OS, std::env::consts::ARCH)
    }

    /// From the names `std::env::consts::{OS, ARCH}` use.
    pub fn from_consts(os: &str, arch: &str) -> Option<Self> {
        let os = match os {
            "macos" => Os::MacOs,
            "linux" => Os::Linux,
            "windows" => Os::Windows,
            _ => return None,
        };
        let arch = match arch {
            "x86_64" => Arch::X86_64,
            "aarch64" => Arch::Aarch64,
            "x86" => Arch::X86,
            "riscv64" => Arch::Riscv64,
            _ => return None,
        };
        Some(Self { os, arch })
    }
}

/// `linux-x86_64`, as people and the Linux packages name it.
impl std::fmt::Display for Platform {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}-{}", self.os.as_str(), self.arch.as_str())
    }
}

/// The latest official release of an app (`github.com/storytold/<app>/releases`), with the
/// files CraftCrew uses: on macOS the DMG and the CLI zip, elsewhere the portable package.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Release {
    /// `v0.9.0`.
    pub tag: String,
    /// The tag without its `v`: `0.9.0`.
    pub version: String,
    /// `VectorCraft v0.9.0`.
    pub name: Option<String>,
    /// As GitHub gives it (RFC 3339, UTC).
    pub published_at: Option<String>,
    /// The release page.
    pub url: Option<String>,
    /// `<app>-<version>-macos-universal.dmg`.
    pub dmg: Option<ReleaseAsset>,
    /// `<app>-cli-<version>-macos-universal.zip`.
    pub cli_zip: Option<ReleaseAsset>,
    /// `SHA256SUMS.txt`.
    pub sums: Option<ReleaseAsset>,
    /// Linux `<app>-<version>-linux-<arch>.tar.gz`, Windows
    /// `<app>-<version>-windows-<x64|x86|arm64>-portable.zip`: the app and its CLI, unpacked
    /// without an installer. `None` on macOS.
    #[serde(default)]
    pub portable: Option<ReleaseAsset>,
    /// The platform the files were picked for; `None` in releases read before it was recorded,
    /// which were all for macOS.
    #[serde(default)]
    pub platform: Option<Platform>,
    /// Windows `<app>-<version>-windows-<x64|x86|arm64>.msi`: the official installer (Program
    /// Files, the Start menu, Settings › Apps), which CraftCrew prefers to the portable package.
    #[serde(default)]
    pub msi: Option<ReleaseAsset>,
}

impl Release {
    /// The package that installs the app on [`Self::platform`]: the DMG on macOS, on Windows the
    /// MSI (else the portable package), on Linux the portable package.
    pub fn package(&self) -> Option<&ReleaseAsset> {
        match self.platform.map(|p| p.os) {
            None | Some(Os::MacOs) => self.dmg.as_ref(),
            Some(Os::Windows) => self.msi.as_ref().or(self.portable.as_ref()),
            Some(Os::Linux) => self.portable.as_ref(),
        }
    }

    /// Why `app` cannot be installed from this release here, for people; `None` when it has the
    /// package.
    pub fn missing_package(&self, app: CraftApp) -> Option<String> {
        if self.package().is_some() {
            return None;
        }
        let platform = self.platform.map_or_else(|| "macos".to_owned(), |p| p.to_string());
        Some(format!("no package for {platform} in {} v{}", app.display_name(), self.version))
    }
}

/// The installed version against the latest official release.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UpdateState {
    /// The installed version is the latest.
    UpToDate,
    /// A newer official version is out.
    UpdateAvailable,
    /// Not installed; the official release can be.
    Available,
    /// The installed version is newer than the latest official release.
    NewerInstalled,
    /// No release known yet, or versions that cannot be compared.
    Unknown,
}

impl UpdateState {
    /// For people.
    pub const fn label(self) -> &'static str {
        match self {
            Self::UpToDate => "latest",
            Self::UpdateAvailable => "update available",
            Self::Available => "available, not installed",
            Self::NewerInstalled => "installed is newer than the official one",
            Self::Unknown => "unknown",
        }
    }
}

/// One app in `updates.list`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppUpdate {
    pub app: CraftApp,
    /// The installed version (`None`: not installed).
    pub installed: Option<String>,
    /// The latest official release known.
    pub latest: Option<Release>,
    pub state: UpdateState,
    /// When `latest` was fetched (unix ms); `None` before the first successful check.
    pub checked_at: Option<i64>,
    /// Why the last check failed, for people; `latest` is then the last one known.
    pub error: Option<String>,
    /// Answered from the cache, without asking for the release.
    pub cached: bool,
    /// The newest version kept in `~/.craftcrew/old-versions` other than the installed one: what
    /// a rollback goes back to.
    #[serde(default)]
    pub previous: Option<String>,
    /// Where it comes from (`apps.<app>.source`): an update of a `git` app builds the new tag.
    #[serde(default)]
    pub source: crate::AppSource,
    /// Built from source: the installed commit, short.
    #[serde(default)]
    pub commit: Option<String>,
    /// Built from source: the log of the build an update would make (or the last one).
    #[serde(default)]
    pub build_log: Option<String>,
    /// What the installed version brought, when it was installed in the last
    /// `WHATS_NEW_DAYS` days, or has commands waiting for review.
    #[serde(default)]
    pub whats_new: Option<WhatsNew>,
}

/// `permissions.resolve`: the mode a task would run in, and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResolvedPermission {
    /// The agent's mode.
    pub mode: PermissionMode,
    pub source: PermissionSource,
    /// The mode the CraftCrew MCP hub applies in each app.
    pub apps: Vec<AppPermission>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppPermission {
    pub app: CraftApp,
    pub mode: PermissionMode,
    pub source: PermissionSource,
}

/// One record of the append-only audit log (`audit.list`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AuditRecord {
    pub id: i64,
    /// Unix ms.
    pub ts: i64,
    /// `dangerous_run`, `install`, `update`, `rollback`, …
    pub action: String,
    pub task_id: Option<String>,
    pub details: Value,
}

/// How an agent CLI is signed in. CraftCrew runs an agent only on `Subscription`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentLogin {
    /// Claude Code with claude.ai (Pro/Max), Codex with ChatGPT.
    Subscription,
    /// Signed in, but billed through an API key.
    ApiKey,
    NotLoggedIn,
    /// The CLI is missing, failed, or answered something CraftCrew does not know.
    Unknown,
}

/// Where an agent's catalog of models and efforts came from (`agents.models`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CatalogSource {
    /// Read from the CLI itself (`codex debug models`, `claude --help`, `agy models`).
    Cli,
    /// CraftCrew's own list: the CLI was not found, failed, or said nothing it recognized.
    Builtin,
}

/// One model an agent CLI offers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentModel {
    /// What the CLI takes (`--model <id>`, `-m <id>`): a slug or an alias.
    pub id: String,
    /// For people (`GPT-6.1-Sol`); the id when the CLI gives no other.
    pub name: String,
    /// The efforts this model takes, lowest first; empty: none (e.g. the effort is in the id).
    pub efforts: Vec<String>,
    /// The model's own default effort, when the CLI says.
    pub default_effort: Option<String>,
}

/// `agents.models`: what one agent CLI offers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentModels {
    pub agent: AgentKind,
    /// In the CLI's order; empty: the CLI lists none.
    pub models: Vec<AgentModel>,
    /// For a model the list does not name (e.g. a full Claude model name), lowest first.
    pub efforts: Vec<String>,
    pub default_effort: Option<String>,
    pub source: CatalogSource,
    /// The CLI's version (`0.163.0`), when it was found.
    pub cli_version: Option<String>,
    /// Why the CLI could not be read, e.g. "agy is not installed".
    pub error: Option<String>,
}

/// One agent CLI on this Mac (`doctor`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentStatus {
    pub agent: AgentKind,
    /// Where the CLI was found; `None`: not found.
    pub path: Option<String>,
    pub version: Option<String>,
    pub login: AgentLogin,
    /// The CLI's own name for the login: `claude.ai`, `api_key`, `ChatGPT`, `API key`, …
    pub auth_method: Option<String>,
    /// The plan, when the CLI says (`max`, `pro`).
    pub subscription_type: Option<String>,
    /// Why the agent cannot run on the subscription and what to do, for people.
    pub problem: Option<String>,
}

impl AgentStatus {
    /// Whether the agent may run: signed in through the subscription.
    pub fn ok(&self) -> bool {
        self.login == AgentLogin::Subscription
    }

    /// An extra agent ([`AgentKind::is_extra`]) whose CLI is not installed: not a problem to show.
    pub fn absent_extra(&self) -> bool {
        self.agent.is_extra() && self.path.is_none()
    }
}

/// `agents.install {agent}`: the CLI installed (or found already), put on the user's `PATH`, and
/// how it is signed in now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentInstall {
    pub agent: AgentKind,
    /// The installer ran (`false`: the CLI was there already).
    pub installed: bool,
    /// What was done for a new terminal to find it (a profile or the user's `Path` changed);
    /// `None`: it was on `PATH` already.
    pub path_change: Option<String>,
    /// The installer's output (`~/.craftcrew/logs/agents/<cli>-install.log`).
    pub log: Option<String>,
    /// The sign-in, as `doctor` reports it.
    pub status: AgentStatus,
}

/// `agents.sign_in {agent}`: a terminal was opened with the sign-in command.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentSignIn {
    pub agent: AgentKind,
    /// The command, to run by hand when no terminal could be opened.
    pub command: String,
    /// A terminal window was opened with it.
    pub opened: bool,
}

/// `doctor`: everything CraftCrew needs, in one answer (`craftcrew doctor`, the desktop app).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DoctorReport {
    /// Claude Code, Codex and Gemini.
    pub agents: Vec<AgentStatus>,
    /// Every app, as `apps.list`.
    pub apps: Vec<AppStatus>,
    /// From the cache only, as `updates.list` last saw them (nothing is asked here).
    pub updates: Vec<AppUpdate>,
    /// API variables (names only) in the environment of the client that asked, e.g. the shell
    /// `craftcrew doctor` ran from. Agents never get them, but a `claude` / `codex` run by hand would.
    pub shell_api_vars: Vec<String>,
    /// The same for the daemon's own environment.
    pub daemon_api_vars: Vec<String>,
    /// The narrator; absent in answers of a daemon from before it.
    #[serde(default)]
    pub narration: NarrationHealth,
    /// MCP servers in the user's own `agy` configuration (`~/.gemini/config/mcp_config.json`): a
    /// Gemini task loads them besides the CraftCrew hub, since `agy` cannot leave them out.
    #[serde(default)]
    pub gemini_user_mcp_servers: Vec<String>,
    /// The media tools' dependencies, as `deps.list`; absent in answers of a daemon from before it.
    #[serde(default)]
    pub deps: Vec<crate::deps::DepStatus>,
    /// The user's own skills, plugins and MCP servers a Codex task would load, and whether the
    /// settings leave them out; absent in answers of a daemon from before it.
    #[serde(default)]
    pub codex_user: crate::isolation::CodexUserExtras,
    /// Each installed agent CLI against the versions CraftCrew was tested with, and whether it
    /// still takes CraftCrew's arguments; absent in answers of a daemon from before it.
    #[serde(default)]
    pub cli_checks: Vec<crate::drift::CliCheck>,
    /// What each agent can make from a prompt (`agents.capabilities`), in `agents`' order; absent in
    /// answers of a daemon from before it.
    #[serde(default)]
    pub capabilities: Vec<crate::capabilities::AgentCapabilities>,
    /// How `config.toml` stands: unusable (then no task starts), or with settings CraftCrew does
    /// not know.
    #[serde(default)]
    pub settings: crate::settings::SettingsHealth,
}

/// A downloaded release file whose SHA256 matched `SHA256SUMS.txt`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerifiedFile {
    pub name: String,
    /// In `~/.craftcrew/cache/downloads/<app>-<version>/`.
    pub path: String,
    pub sha256: String,
    pub size: u64,
}

/// `updates.prepare` result: the files are downloaded and checked; nothing is changed until the
/// user agrees to `steps` (`updates.apply`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstallPlan {
    pub app: CraftApp,
    pub action: InstallAction,
    /// The installed version (`None` for a first install).
    pub from_version: Option<String>,
    pub to_version: String,
    /// What will happen, in order, for people.
    pub steps: Vec<String>,
    pub files: Vec<VerifiedFile>,
    /// Worth knowing before agreeing, for people.
    pub warnings: Vec<String>,
    /// Built from source instead of a downloaded package (`apps.<app>.source = "git"`,
    /// `craftcrew build`).
    #[serde(default)]
    pub build: Option<SourceBuild>,
}

/// What a build from source checks out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceBuild {
    /// The git repository (`apps.<app>.repo`).
    pub repo: String,
    /// The tag (or other ref) built: `v<version>` of a release, or `apps.<app>.git_ref`, or
    /// `craftcrew build --ref`.
    pub git_ref: String,
    /// `~/.craftcrew/logs/build/<app>-<version>.log`.
    #[serde(default)]
    pub log: Option<String>,
}

/// `updates.apply` result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstallDone {
    pub app: CraftApp,
    pub action: InstallAction,
    pub from_version: Option<String>,
    pub to_version: String,
    /// The `.app` now in place.
    pub app_path: Option<String>,
    /// Where the replaced `.app` went (`~/.craftcrew/old-versions/<App>-<version>.app`).
    pub old_path: Option<String>,
    /// The `<app>-cli` now `current`.
    pub cli_path: Option<String>,
    /// What `<app>-cli --version` said.
    pub cli_version: Option<String>,
    /// The app ran before and was started again with its channel.
    pub restarted: bool,
    /// E.g. Gatekeeper's verdict, for people.
    pub warnings: Vec<String>,
    /// After a restart with the channel: `"ok"` when CraftCrew reached the app (connection, `auth`
    /// where needed, `ui.inspect`), else what went wrong. `None`: the app was not restarted.
    #[serde(default)]
    pub channel_check: Option<String>,
}

/// `apps.always_on` result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlwaysOn {
    pub app: CraftApp,
    pub on: bool,
    pub port: Option<u16>,
    pub port_changed: bool,
    /// The `launchctl setenv` variables (on) or the ones removed (off, empty values).
    pub vars: Vec<(String, String)>,
}

/// `shutdown` params. Without them (as every older client sends it) the daemon stops.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShutdownParams {
    /// Stop only when nothing works: no task is queued, running or waiting for an approval and
    /// no recipe runs. Otherwise the daemon stays and answers what works ([`ShutdownReply`]).
    #[serde(default)]
    pub if_idle: bool,
}

/// `shutdown` result.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ShutdownReply {
    /// Whether the daemon stops now. `false` only for `if_idle` with work going on.
    pub stopping: bool,
    /// With `if_idle`, when it stays: the tasks that are queued, running or waiting for an approval.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub running: Vec<TaskSummary>,
    /// With `if_idle`, when it stays: the ids of the recipe runs that work.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub recipes: Vec<String>,
}

impl ShutdownReply {
    /// What keeps the daemon running, for people: "2 tasks (ab12cd, ef34ab) and 1 recipe run (r1)".
    pub fn working(&self) -> String {
        let count = |n: usize, one: &str, many: &str, ids: Vec<&str>| format!("{n} {} ({})", if n == 1 { one } else { many }, ids.join(", "));
        let mut parts = Vec::new();
        if !self.running.is_empty() {
            parts.push(count(self.running.len(), "task", "tasks", self.running.iter().map(|t| t.id.as_str()).collect()));
        }
        if !self.recipes.is_empty() {
            parts.push(count(self.recipes.len(), "recipe run", "recipe runs", self.recipes.iter().map(String::as_str).collect()));
        }
        parts.join(" and ")
    }
}

/// `status` result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DaemonStatus {
    pub pid: u32,
    pub version: String,
    pub protocol: u32,
    /// The daemon's build ([`HelloReply::build`]).
    #[serde(default)]
    pub build: String,
    pub started_at: i64,
    pub uptime_ms: i64,
    pub socket: String,
    pub home: String,
    pub workspace: String,
    /// Open client connections, this one included.
    pub connections: usize,
    pub subscribers: usize,
    /// Methods the daemon answers.
    pub methods: Vec<String>,
}

/// `transfer` params: the active document of `from` (or a `file`) into `to`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransferRequest {
    /// The app whose active document is exported; `None` with `file`.
    #[serde(default)]
    pub from: Option<CraftApp>,
    /// A file to move instead (e.g. one a task made): copied into `exchange/`, not exported.
    #[serde(default)]
    pub file: Option<String>,
    pub to: CraftApp,
    /// The export format, as the source app names it (`png`, `svg`, `pdf`, …); with `file`, its
    /// extension.
    #[serde(default)]
    pub format: String,
    #[serde(rename = "as")]
    pub as_: TransferAs,
    /// A file name in `exchange/` instead of `<document>-<time>`; a taken one is overwritten
    /// only when the permission mode allows it.
    #[serde(default)]
    pub name: Option<String>,
    /// Through an agent ("one agent for all"), even when it could be done without one.
    #[serde(default)]
    pub with_agent: bool,
    #[serde(default)]
    pub agent: Option<AgentKind>,
    /// Chosen for this transfer; `None`: the apps' defaults.
    #[serde(default)]
    pub permission: Option<PermissionMode>,
}

/// `transfer` result: the task that does it (`kind = transfer`, or an agent's).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TransferStarted {
    pub task: TaskSummary,
    /// Why an agent does it (`--with-agent`, or what cannot be done without one).
    #[serde(default)]
    pub agent_reason: Option<String>,
}

/// One open document of an app, as its `ui.inspect` says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenDocument {
    pub title: String,
    /// The one a transfer exports.
    pub active: bool,
    #[serde(default)]
    pub dirty: bool,
    /// `1200 × 800`, when the app says.
    #[serde(default)]
    pub size: Option<String>,
}

/// `transfer.options {app}`: what a transfer can do with `app` now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransferOptions {
    pub app: CraftApp,
    /// Its open documents (empty when it does not run with its channel).
    pub documents: Vec<OpenDocument>,
    /// Why there are none to show (it does not run, `ui.inspect` failed).
    #[serde(default)]
    pub documents_note: Option<String>,
    /// What it exports without AI.
    pub formats: Vec<String>,
    /// Why it cannot place / open a file without AI; `None`: it can.
    #[serde(default)]
    pub place_unsupported: Option<String>,
    #[serde(default)]
    pub open_unsupported: Option<String>,
    /// Checked against the commands of its installed version (otherwise the documented ones).
    #[serde(default)]
    pub checked: bool,
}

/// A recipe run (`recipes.runs`, `Push::Recipe`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecipeRunSummary {
    pub id: String,
    /// The recipe's `name`.
    pub name: String,
    /// `queued`, `running`, `waiting_approval`, `done`, `failed` or `cancelled`.
    pub state: TaskState,
    /// Chosen for the whole run (replaces every step's mode); `None`: each step's own.
    #[serde(default)]
    pub permission: Option<PermissionMode>,
    pub created_at: i64,
    #[serde(default)]
    pub started_at: Option<i64>,
    #[serde(default)]
    pub finished_at: Option<i64>,
    #[serde(default)]
    pub error: Option<String>,
}

/// One step of a run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecipeStepInfo {
    pub id: String,
    /// `agent`, `app` or `transfer`.
    pub kind: String,
    pub state: RecipeStepState,
    /// The apps it works in (known once it starts).
    #[serde(default)]
    pub apps: Vec<CraftApp>,
    /// The tasks doing it, in order.
    #[serde(default)]
    pub tasks: Vec<String>,
    /// `{{steps.<id>.output}}`: the final text.
    #[serde(default)]
    pub output: Option<String>,
    /// `{{steps.<id>.files}}`: the files it made.
    #[serde(default)]
    pub files: Vec<String>,
    /// Why it failed or was skipped.
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub started_at: Option<i64>,
    #[serde(default)]
    pub finished_at: Option<i64>,
}

/// A run with its steps (`recipes.get`, `recipes.run`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecipeRunInfo {
    #[serde(flatten)]
    pub summary: RecipeRunSummary,
    /// Where the recipe came from (a file), if from one.
    #[serde(default)]
    pub path: Option<String>,
    /// The variables it runs with (defaults filled in).
    #[serde(default)]
    pub vars: std::collections::BTreeMap<String, String>,
    /// In the order they can run.
    pub steps: Vec<RecipeStepInfo>,
    /// What checking the recipe warned about (an app not installed, …).
    #[serde(default)]
    pub warnings: Vec<String>,
    /// The steps as the run's recipe writes them, in `steps`' order: what the graph of the run
    /// draws (its edges, what each does, its mode).
    #[serde(default)]
    pub plan: Vec<RecipeStepPlan>,
}

/// A step of a run as its recipe writes it (`recipes.get`, `recipes.run`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecipeStepPlan {
    pub id: String,
    pub kind: String,
    #[serde(default)]
    pub needs: Vec<String>,
    /// Its apps as written (names or templates), `foreach` included.
    #[serde(default)]
    pub apps: Vec<String>,
    /// What it does, short: the prompt's first line, the command, the transfer.
    #[serde(default)]
    pub what: String,
    /// The mode it runs in and where that comes from (`None`: no agent or command, a summary).
    #[serde(default)]
    pub permission: Option<PermissionMode>,
    #[serde(default)]
    pub permission_source: Option<String>,
    #[serde(default)]
    pub agent: Option<AgentKind>,
    #[serde(default)]
    pub headless: bool,
}

/// A judge's decision: `{"winner": …, "reasons": […]}` in a step's output.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecipeVerdict {
    pub winner: String,
    #[serde(default)]
    pub reasons: Vec<String>,
}

impl RecipeVerdict {
    /// The decision in a step's output (text around the JSON is allowed).
    pub fn parse(output: &str) -> Option<Self> {
        let (start, end) = (output.find('{')?, output.rfind('}')?);
        let v: serde_json::Value = serde_json::from_str(output.get(start..=end)?).ok()?;
        let winner = v.get("winner")?.as_str()?.to_owned();
        let reasons = match v.get("reasons") {
            Some(serde_json::Value::Array(list)) => list.iter().map(|r| r.as_str().map_or_else(|| r.to_string(), str::to_owned)).collect(),
            Some(serde_json::Value::String(s)) => vec![s.clone()],
            _ => Vec::new(),
        };
        Some(Self { winner, reasons })
    }
}

/// `recipes.run` params.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecipeRunRequest {
    /// The recipe's TOML.
    pub source: String,
    /// The file it was read from, for messages.
    #[serde(default)]
    pub path: Option<String>,
    #[serde(default)]
    pub vars: std::collections::BTreeMap<String, String>,
    /// For every step (`PermissionArgs` of `craftcrew recipe run`).
    #[serde(default)]
    pub permission: Option<PermissionMode>,
    /// A mode for some steps, by id (the Recipes screen): as if the recipe gave them that
    /// `permission`; one chosen for every step (`permission`) still comes first.
    #[serde(default)]
    pub step_permissions: std::collections::BTreeMap<String, PermissionMode>,
}

/// A recipe of the catalog (`recipes.list`): what the Recipes screen shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecipeEntry {
    /// The file name without `.toml` (what runs it).
    pub key: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    /// In the binary, or a file of the user's (`~/.craftcrew/recipes/`).
    pub builtin: bool,
    /// `built-in` or the file's path.
    pub origin: String,
    /// The TOML.
    pub source: String,
    /// The apps it works in (as far as the file says), and the ones not installed here.
    #[serde(default)]
    pub apps: Vec<CraftApp>,
    #[serde(default)]
    pub missing: Vec<CraftApp>,
    /// The recipe's own mode for its steps.
    #[serde(default)]
    pub permission: Option<PermissionMode>,
    #[serde(default)]
    pub vars: Vec<RecipeVarInfo>,
    #[serde(default)]
    pub steps: Vec<RecipeStepEntry>,
    /// What is wrong with it (it cannot run), with line and column.
    #[serde(default)]
    pub errors: Vec<RecipeProblem>,
    #[serde(default)]
    pub warnings: Vec<RecipeProblem>,
}

/// A variable of a recipe.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecipeVarInfo {
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    /// `None`: it must be given.
    #[serde(default)]
    pub default: Option<String>,
    /// What its value is, as the recipe says (`type`): `text`, `file`, `folder` or `choice`.
    /// Empty from a daemon that does not say (the window then reads the name and description).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub kind: String,
    /// The values of a `choice`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<String>,
}

/// A step as the recipe writes it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecipeStepEntry {
    pub id: String,
    /// `agent`, `app`, `transfer`, `summary`.
    pub kind: String,
    /// Its apps as written (names or templates), `foreach` included.
    #[serde(default)]
    pub apps: Vec<String>,
    #[serde(default)]
    pub needs: Vec<String>,
    /// Its own mode, if it has one.
    #[serde(default)]
    pub permission: Option<PermissionMode>,
}

/// An error or warning of a recipe, where it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecipeProblem {
    pub message: String,
    #[serde(default)]
    pub line: Option<usize>,
    #[serde(default)]
    pub column: Option<usize>,
}

impl std::fmt::Display for RecipeProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match (self.line, self.column) {
            (Some(l), Some(c)) => write!(f, "line {l}, column {c}: {}", self.message),
            _ => f.write_str(&self.message),
        }
    }
}

/// `recipes.validate` / `recipes.save` result.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct RecipeCheck {
    pub errors: Vec<RecipeProblem>,
    pub warnings: Vec<RecipeProblem>,
    /// `recipes.save`: where it was written (only when there are no errors).
    #[serde(default)]
    pub saved: Option<String>,
}

/// `recipes.preview`: the steps as they would run (`--dry-run`), nothing started.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct RecipePreview {
    pub steps: Vec<PreviewStep>,
    #[serde(default)]
    pub warnings: Vec<String>,
}

/// One step in a preview.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreviewStep {
    pub id: String,
    pub kind: String,
    #[serde(default)]
    pub needs: Vec<String>,
    /// Why it would be skipped (an app not installed, an empty `foreach`).
    #[serde(default)]
    pub skipped: Option<String>,
    /// Why it cannot be prepared (a template without a value).
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub instances: Vec<PreviewInstance>,
}

/// One run of a step (a `foreach` step has one per value).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreviewInstance {
    #[serde(default)]
    pub item: Option<String>,
    #[serde(default)]
    pub apps: Vec<CraftApp>,
    pub permission: PermissionMode,
    /// Where the mode comes from, for people (`recipe step`, `chosen for the task`, …).
    pub permission_source: String,
    #[serde(default)]
    pub agent: Option<AgentKind>,
    /// The prompt, the command with its params, or the transfer, filled in.
    pub text: String,
}

/// `exchange.clean` result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExchangeCleaned {
    pub dir: String,
    /// The files older than the limit: deleted, or only listed (`dry_run`).
    pub files: Vec<String>,
    pub bytes: u64,
    pub deleted: bool,
}

/// `tts.say` (and the hub's `narrate`): what to speak; `None` takes `[narration]`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SayRequest {
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<TtsProvider>,
    /// Edge `ShortName` or ElevenLabs `voice_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice: Option<String>,
    /// Edge: a locale (`bs-BA`), which picks a voice of it when none is given; ElevenLabs: ISO
    /// 639-1, sent when the model speaks it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Edge's speaking rate (`+10%`) instead of `narration.edge.rate`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate: Option<String>,
    /// ElevenLabs' speed (0.7–1.2) instead of `narration.elevenlabs.speed`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speed: Option<f64>,
}

/// A spoken text on disk.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Said {
    /// `<name>.wav`, or `<name>.mp3` when it could not be made into a WAV (`note` says why).
    pub audio: PathBuf,
    /// `<name>.srt`, when the provider told when the words are heard.
    pub srt: Option<PathBuf>,
    /// `<name>.words.json` ([`crate::captions::Words`]): when each word is heard; with `srt`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub words: Option<PathBuf>,
    pub duration_ms: u64,
    pub provider: TtsProvider,
    pub voice: String,
    pub language: Option<String>,
    /// Characters spoken.
    pub chars: usize,
    pub note: Option<String>,
}

/// `tts.status`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TtsStatus {
    /// `narration.provider`.
    pub default_provider: TtsProvider,
    pub edge: EdgeStatus,
    pub elevenlabs: ElevenLabsStatus,
}

/// `[narration.edge]` and how the last call went.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EdgeStatus {
    pub voice: String,
    pub language: String,
    /// Why the last Edge TTS call failed; `None` when it worked or there was none.
    pub problem: Option<String>,
}

/// `[narration.elevenlabs]`, the key (only masked: the key itself never leaves the daemon) and
/// the month's characters.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElevenLabsStatus {
    pub key_set: bool,
    /// `sk_…a1b2`.
    pub key_masked: Option<String>,
    pub voice: Option<String>,
    pub voice_name: Option<String>,
    pub model: String,
    pub language: Option<String>,
    pub credits: Option<TtsCredits>,
    /// Why the credits could not be read (a refused key, no network, …).
    pub problem: Option<String>,
}

/// `tts.preview`: what plays now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TtsPreview {
    pub file: PathBuf,
    /// The voice's own sample (ElevenLabs `preview_url`, no credits spent), not a synthesis.
    pub sample: bool,
}

/// `doctor`: the narrator, from what the daemon already knows (no service is asked).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct NarrationHealth {
    /// Whether the last Edge TTS call worked; `None` before the first.
    pub edge_ok: Option<bool>,
    pub edge_problem: Option<String>,
    pub elevenlabs_key_set: bool,
    /// `afconvert` (MP3 → WAV) is there.
    pub afconvert: bool,
    /// `afplay` (voice previews) is there.
    pub afplay: bool,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// A CLI counts only when it is of the app's own version; what is not known is not judged.
    #[test]
    fn a_cli_matches_only_its_apps_version() {
        assert_eq!(cli_matches(Some("0.22.0"), Some("0.22.0")), Some(true));
        assert_eq!(cli_matches(Some("0.22.0"), Some("0.20.1")), Some(false));
        assert_eq!(cli_matches(Some("0.22.0"), None), None, "no CLI");
        assert_eq!(cli_matches(None, Some("0.20.1")), None, "no app");
        assert_eq!(cli_matches(Some("0.22.0"), Some("unknown")), None, "a configured CLI outside a version folder");
        // An older daemon does not say: read as unknown.
        let old: AppStatus = serde_json::from_value(serde_json::json!({"app": "figcraft", "state": "not_running", "installed": true,
            "path": null, "version": "0.19.0", "running": false, "pid": null, "control_port": 7982, "channel": "no_answer",
            "cli_version": "0.18.1", "problem": null}))
        .unwrap();
        assert_eq!(old.cli_matches, None);
    }

    #[test]
    fn shutdown_says_what_works() {
        let idle = ShutdownReply { stopping: true, ..Default::default() };
        assert_eq!(serde_json::to_value(&idle).unwrap(), serde_json::json!({"stopping": true}));
        assert_eq!(serde_json::from_value::<ShutdownReply>(serde_json::json!({"stopping": true})).unwrap(), idle);
        assert_eq!(serde_json::from_value::<ShutdownParams>(serde_json::json!({})).unwrap(), ShutdownParams { if_idle: false });
        let busy = ShutdownReply { stopping: false, running: vec![], recipes: vec!["r1".into(), "r2".into()] };
        assert_eq!(busy.working(), "2 recipe runs (r1, r2)");
    }

    #[test]
    fn a_model_catalog_on_the_wire() {
        let catalog = AgentModels {
            agent: AgentKind::Codex,
            models: vec![AgentModel {
                id: "gpt-6.1-sol".into(),
                name: "GPT-6.1-Sol".into(),
                efforts: vec!["low".into(), "medium".into(), "ultra".into()],
                default_effort: Some("low".into()),
            }],
            efforts: vec!["low".into(), "medium".into(), "ultra".into()],
            default_effort: Some("low".into()),
            source: CatalogSource::Cli,
            cli_version: Some("0.163.0".into()),
            error: None,
        };
        let wire = serde_json::to_value(&catalog).unwrap();
        assert_eq!(
            wire,
            json!({"agent": "codex", "models": [{"id": "gpt-6.1-sol", "name": "GPT-6.1-Sol", "efforts": ["low", "medium", "ultra"], "default_effort": "low"}],
                   "efforts": ["low", "medium", "ultra"], "default_effort": "low", "source": "cli", "cli_version": "0.163.0", "error": null})
        );
        assert_eq!(serde_json::from_value::<AgentModels>(wire).unwrap(), catalog);
        let missing: AgentModels = serde_json::from_value(json!({"agent": "gemini", "models": [], "efforts": ["low"], "default_effort": null,
            "source": "builtin", "cli_version": null, "error": "agy is not installed"}))
        .unwrap();
        assert_eq!((missing.source, missing.error.as_deref()), (CatalogSource::Builtin, Some("agy is not installed")));
    }

    #[test]
    fn narration_messages() {
        let req: SayRequest = serde_json::from_value(json!({"text": "Hello", "provider": "elevenlabs"})).unwrap();
        assert_eq!(req, SayRequest { text: "Hello".into(), provider: Some(TtsProvider::ElevenLabs), ..SayRequest::default() });
        assert_eq!(serde_json::to_value(&req).unwrap(), json!({"text": "Hello", "provider": "elevenlabs"}));
        let said = Said {
            audio: "/w/narration.wav".into(),
            srt: Some("/w/narration.srt".into()),
            words: Some("/w/narration.words.json".into()),
            duration_ms: 1050,
            provider: TtsProvider::Edge,
            voice: "en-US-AriaNeural".into(),
            language: Some("en-US".into()),
            chars: 11,
            note: None,
        };
        assert_eq!(serde_json::from_value::<Said>(serde_json::to_value(&said).unwrap()).unwrap(), said);
        // An answer from a daemon that wrote no words file still reads.
        let mut old = serde_json::to_value(&said).unwrap();
        old.as_object_mut().unwrap().remove("words");
        assert_eq!(serde_json::from_value::<Said>(old).unwrap(), Said { words: None, ..said });
        // A doctor answer from before the narrator still reads.
        let old = json!({"agents": [], "apps": [], "updates": [], "shell_api_vars": [], "daemon_api_vars": []});
        assert_eq!(serde_json::from_value::<DoctorReport>(old).unwrap().narration, NarrationHealth::default());
    }

    #[test]
    fn wire_format() {
        let req = Request { id: 1, method: HELLO.into(), params: json!({"protocol": 1, "client": "craftcrew"}) };
        assert_eq!(serde_json::to_value(&req).unwrap(), json!({"id": 1, "method": "hello", "params": {"protocol": 1, "client": "craftcrew"}}));
        let bare: Request = serde_json::from_str(r#"{"id": 2, "method": "status"}"#).unwrap();
        assert_eq!(bare.params, Value::Null);

        assert_eq!(serde_json::to_string(&Response::ok(1, json!({"a": 1}))).unwrap(), r#"{"id":1,"result":{"a":1}}"#);
        assert_eq!(serde_json::to_string(&Response::err(2, "no")).unwrap(), r#"{"id":2,"error":{"message":"no"}}"#);
        assert_eq!(Response::ok(3, Value::Null).into_result(), Ok(Value::Null));
        assert_eq!(Response::err(3, "x").into_result(), Err("x".to_owned()));
    }

    #[test]
    fn pushes_and_responses_are_told_apart() {
        let push = ServerMessage::Push { push: Box::new(Push::Event { task_id: "abc123".into(), event: AgentEvent::Text { text: "Hello".into() } }) };
        let line = serde_json::to_string(&push).unwrap();
        assert_eq!(line, r#"{"push":{"type":"event","task_id":"abc123","event":{"type":"text","text":"Hello"}}}"#);
        assert_eq!(serde_json::from_str::<ServerMessage>(&line).unwrap(), push);

        let response: ServerMessage = serde_json::from_str(r#"{"id":7,"result":null}"#).unwrap();
        assert!(matches!(response, ServerMessage::Response(Response { id: 7, .. })));
    }

    #[test]
    fn every_push_round_trips() {
        let pushes = [
            Push::Task(TaskSummary {
                id: "abc123".into(),
                kind: TaskKind::Agent,
                state: TaskState::Running,
                apps: vec![CraftApp::VectorCraft],
                agent: Some(AgentKind::Claude),
                permission: PermissionMode::Dangerous,
                title: "Draw a logo".into(),
                created_at: 1,
                started_at: Some(2),
                finished_at: None,
                session: Some("s1".into()),
                fresh_reason: None,
                crew_role: None,
                crew_step: None,
                intent: None,
                phase: None,
                template: None,
                end_reason: None,
            }),
            Push::Session(SessionSummary {
                id: "s1".into(),
                title: "Poster".into(),
                workdir: "/w/sessions/s1".into(),
                created_at: 1,
                updated_at: 2,
                message_count: 1,
                state: Some(TaskState::Running),
                agent: Some(AgentKind::Claude),
                skills: Some(vec!["brand-kit".into()]),
                mode: SessionMode::PerApp,
                agents: vec![SessionAgent {
                    app: CraftApp::VectorCraft,
                    agent: AgentKind::Claude,
                    messages: 1,
                    last_task: "abc123".into(),
                    context_tokens: Some(41_300),
                    state: Some(TaskState::Running),
                }],
                narrator: Some(Narrator { provider: TtsProvider::Edge, voice: Some("bs-BA-VesnaNeural".into()), language: None }),
                project: None,
                settings: SessionSettings::default(),
                progress: None,
            }),
            Push::SessionDeleted { id: "s1".into() },
            Push::App(AppStatus {
                app: CraftApp::PhotoCraft,
                state: AppState::RunningWithChannel,
                installed: true,
                path: Some("/Applications/PhotoCraft.app".into()),
                version: Some("0.7.0".into()),
                running: true,
                pid: Some(812),
                control_port: Some(7878),
                channel: ChannelState::TokenMissing,
                cli_version: None,
                cli_matches: None,
                problem: None,
                started_by_craftcrew: false,
                source: crate::AppSource::Release,
                commit: None,
            }),
            Push::Approval(ApprovalRequest {
                id: 4,
                task_id: "abc123".into(),
                subject: CraftApp::PhotoCraft.into(),
                action: "app.quit".into(),
                params: json!({}),
                reason: Some("quitting".into()),
                created_at: 3,
            }),
        ];
        for push in pushes {
            let msg = ServerMessage::Push { push: Box::new(push) };
            let back: ServerMessage = serde_json::from_str(&serde_json::to_string(&msg).unwrap()).unwrap();
            assert_eq!(back, msg);
        }
    }

    #[test]
    fn a_session_from_before_the_modes_is_single() {
        let old: SessionSummary = serde_json::from_value(json!({"id": "s1", "title": "Poster", "workdir": "/w", "created_at": 1, "updated_at": 2,
            "message_count": 1, "state": "done", "agent": "claude"}))
        .unwrap();
        assert_eq!((old.mode, old.agents.len()), (SessionMode::Single, 0));
        let v = serde_json::to_value(&old).unwrap();
        assert_eq!(v["mode"], json!("single"));
        assert!(v.get("agents").is_none(), "no lanes: left out");
        assert_eq!(serde_json::to_value(SessionMode::PerApp).unwrap(), json!("per_app"));
        assert_eq!("per_app".parse::<SessionMode>().unwrap(), SessionMode::PerApp);
    }

    #[test]
    fn task_usage_without_the_cache_fields_still_reads() {
        let old: TaskUsage = serde_json::from_value(json!({"input_tokens": 12_400, "output_tokens": 830, "turns": 3})).unwrap();
        assert_eq!(old, TaskUsage { input_tokens: Some(12_400), output_tokens: Some(830), turns: Some(3), ..TaskUsage::default() });
        // Fields that were not reported are left out, so a row reads as before.
        assert_eq!(serde_json::to_value(&old).unwrap(), json!({"input_tokens": 12_400, "output_tokens": 830, "turns": 3}));
        let new: TaskUsage = serde_json::from_value(json!({"input_tokens": 300_000, "output_tokens": 830, "turns": 3,
            "cache_read_tokens": 285_000, "cache_write_tokens": 14_000, "context_tokens": 120_500}))
        .unwrap();
        assert_eq!((new.cache_read_tokens, new.cache_write_tokens, new.context_tokens), (Some(285_000), Some(14_000), Some(120_500)));
    }

    #[test]
    fn platforms() {
        let here = Platform::current();
        if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
            assert_eq!(here, Some(Platform { os: Os::MacOs, arch: Arch::Aarch64 }));
        }
        if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
            assert_eq!(here, Some(Platform { os: Os::Linux, arch: Arch::X86_64 }));
        }
        assert_eq!(Platform::from_consts("windows", "aarch64"), Some(Platform { os: Os::Windows, arch: Arch::Aarch64 }));
        assert_eq!(Platform::from_consts("freebsd", "x86_64"), None);
        assert_eq!(Platform::from_consts("linux", "powerpc64"), None);
        assert_eq!(Platform { os: Os::Linux, arch: Arch::Riscv64 }.to_string(), "linux-riscv64");
        let json = serde_json::to_value(Platform { os: Os::MacOs, arch: Arch::X86_64 }).unwrap();
        assert_eq!(json, json!({"os": "macos", "arch": "x86_64"}));
    }

    #[test]
    fn releases_old_and_new() {
        let asset = |name: &str| ReleaseAsset { name: name.into(), url: format!("https://x/{name}"), size: Some(1) };
        let linux = Platform { os: Os::Linux, arch: Arch::Aarch64 };
        let release = Release {
            tag: "v0.9.0".into(),
            version: "0.9.0".into(),
            name: Some("VectorCraft v0.9.0".into()),
            published_at: None,
            url: None,
            dmg: None,
            cli_zip: None,
            sums: Some(asset("SHA256SUMS.txt")),
            portable: Some(asset("vectorcraft-0.9.0-linux-aarch64.tar.gz")),
            platform: Some(linux),
            msi: None,
        };
        let back: Release = serde_json::from_value(serde_json::to_value(&release).unwrap()).unwrap();
        assert_eq!(back, release);
        assert_eq!(release.package().map(|a| a.name.as_str()), Some("vectorcraft-0.9.0-linux-aarch64.tar.gz"));
        assert_eq!(release.missing_package(CraftApp::VectorCraft), None);
        let none_here = Release { portable: None, platform: Some(Platform { os: Os::Linux, arch: Arch::Riscv64 }), ..release };
        assert_eq!(none_here.missing_package(CraftApp::VectorCraft).as_deref(), Some("no package for linux-riscv64 in VectorCraft v0.9.0"));

        // Cached before `portable` and `platform` existed: a macOS release.
        let old: Release = serde_json::from_value(json!({
            "tag": "v0.6.0", "version": "0.6.0", "name": null, "published_at": null, "url": null,
            "dmg": {"name": "lightcraft-0.6.0-macos-universal.dmg", "url": "https://x/dmg", "size": 9},
            "cli_zip": null, "sums": null
        }))
        .unwrap();
        assert_eq!((old.portable.as_ref(), old.platform), (None, None));
        assert_eq!(old.package().map(|a| a.name.as_str()), Some("lightcraft-0.6.0-macos-universal.dmg"));
        let no_dmg = Release { dmg: None, ..old };
        assert_eq!(no_dmg.missing_package(CraftApp::LightCraft).as_deref(), Some("no package for macos in LightCraft v0.6.0"));
    }
}
