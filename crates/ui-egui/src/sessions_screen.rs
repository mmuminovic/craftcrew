//! The Sessions screen, after the redesign (`craftcrew-redesign.fig` › `01-sessions`): three calm
//! columns. On the left the sessions, grouped by day (the one used last first), with a filter; in
//! the middle the open one as a chat — the user's messages as bubbles on the right, each answer in
//! a card under who gave it (with its state), its files, what the agent did (folded), its
//! screenshots, "Retry" under a message that failed, the approvals it waits for at the bottom — and
//! the composer under it (`prompt_bar`), which sends the next message to the open session or starts
//! a new one (`sessions.send`); on the right the files of the session's one folder (it folds).
//!
//! What a message made is shown in its answer: the pictures as thumbnails (a click enlarges one),
//! the other files as chips, six at most and "+N more" for the rest, which opens the files. Both
//! come from the daemon's manifests and a reading of the folder done by the link
//! ([`crate::files`]): nothing here reads a folder.
//!
//! A message continues the agent's own session of the message before, in the same folder, so it
//! knows what was said and done; another session knows nothing of it. One that started a fresh
//! agent conversation instead (its context had grown too big, or "Fresh start") says so above it,
//! and the prompt bar says when the next one will ([`fresh_hint`]).

use std::path::Path;
use std::sync::Arc;

use craftcrew_proto::ipc::{
    ApprovalInfo, ApprovalRequest, SessionInfo, SessionMessage, SessionSent, SessionSummary, SkillInfo, TaskInfo, TaskSummary,
};
use craftcrew_proto::{AgentEvent, AgentKind, CraftApp, Narrator, SessionMode, TaskState, TtsProvider};
use egui::{Align, Align2, Color32, CornerRadius, FontId, Frame, Layout, Margin, Rect, Sense, Stroke, Vec2};
use egui_commonmark::{CommonMarkCache, CommonMarkViewer};
use serde_json::{Value, json};

use crate::files::{FileEntry, Listing};
use crate::icons::{self, Icon};
use crate::kit::{self, Button, Chip, IconButton};
use crate::shell::{Action, TtsCall};
use crate::state::{Screen, StreamLine, UiState, agent_name};
use crate::task_detail::{event_app, size_text};
use crate::tasks_screen::{SHOT_SIZE, approval_card, duration, short_tokens};
use crate::theme::{RADIUS, TOKENS, font, mix};
use crate::thumbs::{Preview, Thumbnails};

/// The session list (left) and the files (right) of the three columns.
const LIST_WIDTH: f32 = 280.0;
/// The widest the chat and its composer get; wider windows centre them.
pub const CHAT_MAX_WIDTH: f32 = 1120.0;
const FILES_WIDTH: f32 = 272.0;
/// Below this width of the screen the files fold to a strip by themselves.
const FOLD_FILES_BELOW: f32 = 900.0;
/// The most files an answer shows of what its message made; "+N more" stands for the rest.
pub const RESULTS_SHOWN: usize = 6;
/// A picture a message made, in its answer.
const RESULT_SIZE: Vec2 = Vec2::new(168.0, 112.0);
/// The width a result's thumbnail is decoded at (twice its size, for sharp screens).
pub const RESULT_PIXELS: usize = 336;
/// The same for a row of the files panel.
const ROW_PIXELS: usize = 96;
/// A row of the files panel.
const FILE_ROW: f32 = 44.0;
/// The pending approvals take at most this much of the chat's height; more scroll.
const APPROVALS_MAX_HEIGHT: f32 = 320.0;

/// What the Sessions screen shows and asks for.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SessionsState {
    /// `sessions.list`, the one used last first; `None` until loaded.
    pub list: Option<Vec<SessionSummary>>,
    /// Why the last `sessions.list` failed, in plain words; `None` once one worked.
    pub list_error: Option<String>,
    /// The open session; `None`: a new one, made by the next message.
    pub open: Option<String>,
    /// The open session, once loaded.
    pub view: Option<SessionView>,
    /// The list is to be asked for (again).
    pub dirty: bool,
    /// The open session is to be loaded (again): a message was added or ended.
    pub reload: bool,
    /// The title being edited.
    pub renaming: Option<String>,
    /// "Delete session?" is open.
    pub confirm_delete: bool,
    /// How the last thing asked for a session ended: `(ok, text)`.
    pub message: Option<(bool, String)>,
    /// A failed message is being sent again (`sessions.send`).
    pub retrying: bool,
    /// The retry of a dangerous message waits for "Run without asking anything?".
    pub confirm_retry: Option<Value>,
    /// "Don't ask again" in that question.
    pub retry_dont_ask: bool,
    /// `skills.list`: every skill and whether it is on by default; `None` until loaded.
    pub skills: Option<Vec<SkillInfo>>,
    /// `templates.list`: the prompt templates the composer offers; `None` until loaded.
    pub templates: Option<Vec<craftcrew_proto::ipc::TemplateInfo>>,
    /// The skills a new session's agent is to get (sent with its first message); `None`: the
    /// default ones.
    pub new_skills: Option<Vec<String>>,
    /// The skill choices are shown (folded by default, and again when another session opens).
    pub skills_open: bool,
    /// The skill choices list every skill, not only the ones the agent gets.
    pub skills_all: bool,
    /// The mode of a new session (sent with its first message, like its skills); `None`: the
    /// default one (`sessions.default_mode`).
    pub new_mode: Option<SessionMode>,
    /// What the new session is for, once a card of the start screen was clicked.
    pub intent: Option<crate::intents::Intent>,
    /// "How sessions work" is unfolded on the start screen.
    pub how_open: bool,
    /// The narrator of a new session (sent with its first message); `None`: the settings'.
    pub new_narrator: Option<Narrator>,
    /// The narrator choices are shown.
    pub narrator_open: bool,
    /// Only the messages of this app's agent are shown (a chip of a session with an agent per
    /// app); `None`: all.
    pub lane: Option<CraftApp>,
    /// What the list's filter field holds.
    pub query: String,
    /// Which sessions the list shows.
    pub list_filter: ListFilter,
    /// The files panel is shown: on the right, or over the chat on a small window ("Files · N"
    /// in the session's header, "+N more" under an answer).
    pub files_open: bool,
    /// The same panel over the chat, on a window too small for it beside the chat.
    pub files_sheet: bool,
    /// The screen is too narrow for the files beside the chat (set while it is drawn).
    pub narrow: bool,
    /// The answers being picked for the quiz of the last message ([`crate::quiz`]).
    pub quiz: Option<crate::quiz::QuizDraft>,
    /// Work in phases: the comment being written, a call on its way ([`crate::phases_view`]).
    pub phases: crate::phases_view::PhasesUi,
}

/// The open session: its messages and the files in its folder.
#[derive(Clone, Debug, PartialEq)]
pub struct SessionView {
    pub info: SessionInfo,
    /// What its messages made and what else is in its folder, as the link last read them
    /// ([`crate::link::DaemonLink::scan_session`]); empty until then.
    pub files: Arc<Listing>,
    /// The folder changed since: it is to be read again.
    pub stale: bool,
    /// A reading is on its way.
    pub scanning: bool,
}

impl SessionView {
    /// The session as the daemon gave it; its files are still to be read ([`Self::stale`]).
    pub fn new(mut info: SessionInfo) -> Self {
        // An hour of a followed job is hundreds of progress reports: one line of each run.
        for m in &mut info.messages {
            crate::progress::collapse(&mut m.events);
        }
        Self { info, files: Arc::default(), stale: true, scanning: false }
    }

    pub fn id(&self) -> &str {
        &self.info.summary.id
    }

    fn message_mut(&mut self, task_id: &str) -> Option<&mut SessionMessage> {
        self.info.messages.iter_mut().find(|m| m.task.summary.id == task_id)
    }

    /// Whether a message waits for an answer: one still working, or a crew's whose answer has not
    /// come yet.
    pub fn working(&self) -> bool {
        items(&self.info.messages).iter().any(|item| match item {
            Item::One(m) => busy(m.task.summary.state),
            Item::Crew(crew) => crew.open(),
        })
    }

    /// The message the session works on now (for a crew its first task, which stands for the
    /// whole message): what "Cancel" on it stops.
    pub fn running(&self) -> Option<&TaskSummary> {
        items(&self.info.messages).iter().rev().find_map(|item| match item {
            Item::One(m) => busy(m.task.summary.state).then_some(&m.task.summary),
            Item::Crew(crew) => crew.open().then(|| crew.first().map(|m| &m.task.summary)).flatten(),
        })
    }

    /// The approvals the session waits for, oldest first.
    pub fn pending(&self) -> Vec<&ApprovalInfo> {
        self.info.messages.iter().flat_map(|m| &m.approvals).collect()
    }
}

/// A message that ended without doing its work: it can be sent again.
pub fn failed(state: TaskState) -> bool {
    matches!(state, TaskState::Failed | TaskState::Cancelled)
}

/// `sessions.send` for "Retry": the message again, as the next message of `session`, with what it
/// was sent with (apps, agent, permission, model, effort, turns, material).
pub fn retry_request(session: &str, m: &SessionMessage) -> Value {
    let task = &m.task.summary;
    let mut params = json!({"id": session, "prompt": m.task.prompt, "apps": task.apps, "permission": task.permission});
    if let Some(agent) = task.agent {
        params["agent"] = json!(agent);
    }
    if let Some(model) = &m.task.model {
        params["model"] = json!(model);
    }
    if let Some(effort) = &m.task.effort {
        params["effort"] = json!(effort);
    }
    if let Some(turns) = m.task.max_turns {
        params["max_turns"] = json!(turns);
    }
    if !m.task.folders.is_empty() {
        params["folders"] = json!(m.task.folders);
    }
    // The daemon sends it with what the message was sent with: a crew's with its message's apps
    // and permission (not its coordinator's own: no app, read only), any with its template.
    params["retry_of"] = json!(task.id);
    if task.intent.as_deref() == Some("talk") {
        params["talk"] = json!(true);
    }
    params
}

/// A coordinator answered the user itself instead of planning, so its message ended there: a quick
/// quiz ([`crate::quiz`]), or words — talk, or what it would do with "shall I start?"
/// ([`crate::proposal_card`]).
fn asks(m: &SessionMessage) -> bool {
    m.task.final_text.as_deref().is_some_and(|t| craftcrew_proto::questions::parse(t).is_some() || craftcrew_proto::proposal::is_talk(t))
}

/// Running, waiting, or limited (it goes on by itself): the next message must wait.
fn busy(state: TaskState) -> bool {
    !state.is_terminal() || state == TaskState::Limited
}

/// What the chat shows: a message, or a message done by a crew (its tasks, by `batch_id`).
pub enum Item<'a> {
    One(&'a SessionMessage),
    Crew(Crew<'a>),
}

/// A message of a session with an agent per app that a crew did: the coordinator's plan (and its
/// second try), the steps the apps' agents did, the answer. Each oldest first.
pub struct Crew<'a> {
    pub coordinators: Vec<&'a SessionMessage>,
    pub steps: Vec<&'a SessionMessage>,
    pub merge: Option<&'a SessionMessage>,
}

/// One step of a crew's plan, as the coordinator wrote it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanStep {
    pub id: String,
    pub app: Option<CraftApp>,
    pub prompt: String,
}

/// The session's messages as the chat shows them: a crew's tasks together, where its first one is.
pub fn items(messages: &[SessionMessage]) -> Vec<Item<'_>> {
    let mut out: Vec<Item<'_>> = Vec::new();
    let mut crews: Vec<(String, usize)> = Vec::new();
    for m in messages {
        let task = &m.task.summary;
        let Some(role) = task.crew_role.as_deref() else {
            out.push(Item::One(m));
            continue;
        };
        let key = m.task.batch_id.clone().unwrap_or_else(|| task.id.clone());
        let at = match crews.iter().find(|(k, _)| *k == key) {
            Some((_, at)) => *at,
            None => {
                out.push(Item::Crew(Crew { coordinators: Vec::new(), steps: Vec::new(), merge: None }));
                crews.push((key, out.len() - 1));
                out.len() - 1
            }
        };
        if let Some(Item::Crew(crew)) = out.get_mut(at) {
            match role {
                "step" => crew.steps.push(m),
                "merge" => crew.merge = Some(m),
                _ => crew.coordinators.push(m),
            }
        }
    }
    out
}

impl<'a> Crew<'a> {
    /// The coordinator's first task: the user's message.
    pub fn first(&self) -> Option<&'a SessionMessage> {
        self.coordinators.first().copied()
    }

    /// Every task of the message, oldest first.
    pub fn tasks(&self) -> Vec<&'a SessionMessage> {
        let mut all: Vec<&SessionMessage> = self.coordinators.iter().chain(&self.steps).copied().chain(self.merge).collect();
        all.sort_by_key(|m| m.task.summary.created_at);
        all
    }

    /// It has not answered yet: a task still works, or the plan is done and the answer is to come.
    pub fn open(&self) -> bool {
        if self.tasks().iter().any(|m| busy(m.task.summary.state)) {
            return true;
        }
        self.coordinators.last().is_some_and(|c| c.task.summary.state == TaskState::Done && !asks(c))
            && !self.merge.is_some_and(|m| m.task.summary.state.is_terminal())
    }

    /// The quick quiz the coordinator answered with instead of a plan (the message ended there).
    pub fn questions(&self) -> Option<(&'a SessionMessage, craftcrew_proto::questions::Questions)> {
        let last = self.coordinators.last().copied()?;
        (last.task.summary.state == TaskState::Done)
            .then(|| last.task.final_text.as_deref().and_then(craftcrew_proto::questions::parse))
            .flatten()
            .map(|q| (last, q))
    }

    /// What the coordinator said to the user instead of planning (talk, or what it would do with
    /// "shall I start?"): the message's answer, with no step.
    pub fn talk(&self) -> Option<&'a SessionMessage> {
        let last = self.coordinators.last().copied()?;
        let text = last.task.final_text.as_deref()?;
        let talks = last.task.summary.state == TaskState::Done
            && self.steps.is_empty()
            && self.merge.is_none()
            && craftcrew_proto::questions::parse(text).is_none()
            && craftcrew_proto::proposal::is_talk(text);
        talks.then_some(last)
    }

    /// How the message stands: working while open, else its answer's state, else its plan's.
    pub fn state(&self) -> TaskState {
        if self.open() {
            return TaskState::Running;
        }
        self.merge.or(self.coordinators.last().copied()).map_or(TaskState::Queued, |m| m.task.summary.state)
    }

    /// The steps of its plan (from the coordinator's last ```json block), and any step it ran that
    /// the plan does not name.
    pub fn plan(&self) -> Vec<PlanStep> {
        let mut steps = self.coordinators.iter().rev().find_map(|c| c.task.final_text.as_deref().map(plan_steps)).unwrap_or_default();
        for m in &self.steps {
            let Some(id) = m.task.summary.crew_step.as_deref() else { continue };
            if !steps.iter().any(|s| s.id == id) {
                steps.push(PlanStep { id: id.to_owned(), app: m.task.summary.apps.first().copied(), prompt: m.task.prompt.clone() });
            }
        }
        steps
    }

    /// The task of step `id`, once it was made.
    pub fn step(&self, id: &str) -> Option<&'a SessionMessage> {
        self.steps.iter().rev().find(|m| m.task.summary.crew_step.as_deref() == Some(id)).copied()
    }

    /// The message is about `app`: one of its steps works in it.
    fn about(&self, app: CraftApp) -> bool {
        self.steps.iter().any(|m| m.task.summary.apps == [app]) || self.plan().iter().any(|s| s.app == Some(app))
    }
}

/// The steps of the plan in a coordinator's answer (its last ```json block, or the whole answer);
/// none when it has none.
pub fn plan_steps(text: &str) -> Vec<PlanStep> {
    let json = text.rfind("```json").and_then(|at| text.get(at + "```json".len()..)).map_or(text, |rest| rest.split("```").next().unwrap_or(rest));
    let Ok(v) = serde_json::from_str::<Value>(json.trim()) else { return Vec::new() };
    let Some(steps) = v.get("steps").and_then(Value::as_array) else { return Vec::new() };
    steps
        .iter()
        .filter_map(|s| {
            let id = s.get("id")?.as_str()?.trim().to_owned();
            let app = s.get("app").and_then(Value::as_str).and_then(|a| a.parse().ok());
            let prompt = s.get("prompt").and_then(Value::as_str).unwrap_or_default().trim().to_owned();
            (!id.is_empty()).then_some(PlanStep { id, app, prompt })
        })
        .collect()
}

/// How a step of a plan stands: waiting (not started, or for its plan's limit), running, done,
/// failed, skipped (a step it needs did not finish) or cancelled.
pub fn step_state(task: Option<&SessionMessage>) -> &'static str {
    let Some(m) = task else { return "waiting" };
    match m.task.summary.state {
        TaskState::Queued | TaskState::Limited => "waiting",
        TaskState::Running | TaskState::WaitingApproval => "running",
        TaskState::Done => "done",
        TaskState::Failed => "failed",
        TaskState::Cancelled if m.task.error.as_deref().is_some_and(|e| e.starts_with("skipped")) => "skipped",
        TaskState::Cancelled => "cancelled",
    }
}

/// What a whole crew's message took: "Whole message: took 3 min 05 s · 52,114 tokens (48,210 in,
/// 3,904 out) · 14 turns", summed over its tasks; `None` while it works.
pub fn crew_spent_text(crew: &Crew<'_>) -> Option<String> {
    if crew.open() {
        return None;
    }
    let tasks = crew.tasks();
    let start = tasks.iter().filter_map(|m| m.task.summary.started_at).min();
    let end = tasks.iter().filter_map(|m| m.task.summary.finished_at).max();
    let usage: Vec<craftcrew_proto::ipc::TaskUsage> = tasks.iter().filter_map(|m| serde_json::from_value(m.task.usage.clone()?).ok()).collect();
    let sum = |f: fn(&craftcrew_proto::ipc::TaskUsage) -> Option<u64>| {
        usage.iter().filter_map(f).fold(None, |a: Option<u64>, n| Some(a.unwrap_or(0).saturating_add(n)))
    };
    let grouped = crate::history_view::grouped;
    let mut parts = Vec::new();
    if let (Some(start), Some(end)) = (start, end) {
        parts.push(format!("took {}", crate::task_detail::duration_text(end - start)));
    }
    match (sum(|u| u.input_tokens), sum(|u| u.output_tokens)) {
        (Some(i), Some(o)) => parts.push(format!("{} tokens ({} in, {} out)", grouped(i.saturating_add(o)), grouped(i), grouped(o))),
        (Some(i), None) => parts.push(format!("{} tokens in", grouped(i))),
        _ => {}
    }
    if let Some(turns) = usage.iter().filter_map(|u| u.turns).map(u64::from).reduce(u64::saturating_add) {
        parts.push(if turns == 1 { "1 turn".into() } else { format!("{turns} turns") });
    }
    (!parts.is_empty()).then(|| format!("Whole message: {}", parts.join(" · ")))
}

/// The chat shows `item` with the lane filter `lane`.
fn shown(item: &Item<'_>, lane: Option<CraftApp>) -> bool {
    match (item, lane) {
        (_, None) => true,
        (Item::One(m), Some(app)) => m.task.summary.apps == [app],
        (Item::Crew(crew), Some(app)) => crew.about(app),
    }
}

impl SessionsState {
    /// Whether the files of the open session are shown.
    pub fn files_shown(&self) -> bool {
        if self.narrow { self.files_sheet } else { self.files_open }
    }

    /// Show or hide them: beside the chat, or over it on a small window.
    pub fn show_files(&mut self, shown: bool) {
        if self.narrow {
            self.files_sheet = shown;
        } else {
            self.files_open = shown;
        }
    }

    /// A session's summary changed (made, renamed, a message): it goes first in the list.
    pub fn summary_changed(&mut self, s: SessionSummary) {
        if let Some(view) = self.view.as_mut().filter(|v| v.id() == s.id) {
            view.info.summary = s.clone();
        }
        let list = self.list.get_or_insert_with(Vec::new);
        list.retain(|x| x.id != s.id);
        let at = list.iter().position(|x| x.updated_at <= s.updated_at).unwrap_or(list.len());
        list.insert(at, s);
    }

    pub fn deleted(&mut self, id: &str) {
        if let Some(list) = self.list.as_mut() {
            list.retain(|x| x.id != id);
        }
        if self.open.as_deref() == Some(id) {
            self.open = None;
            self.view = None;
            self.confirm_delete = false;
            self.renaming = None;
        }
    }

    /// A task changed: a message of the open session shows its state; a new or finished one is
    /// loaded again (its answer comes with `sessions.get`).
    pub fn task_changed(&mut self, t: &TaskSummary) {
        let Some(session) = t.session.as_deref() else { return };
        if self.open.as_deref() != Some(session) {
            return;
        }
        let Some(view) = self.view.as_mut() else { return };
        match view.message_mut(&t.id) {
            Some(m) => {
                let ended = m.task.summary.state != t.state && t.state.is_terminal();
                m.task.summary = t.clone();
                if ended {
                    view.stale = true;
                    self.reload = true;
                }
            }
            None => self.reload = true,
        }
    }

    pub fn event(&mut self, task_id: &str, event: &AgentEvent) {
        let Some(view) = self.view.as_mut() else { return };
        let changed = matches!(event, AgentEvent::Screenshot { .. } | AgentEvent::FileWritten { .. } | AgentEvent::Done { .. });
        let Some(m) = view.message_mut(task_id) else { return };
        crate::progress::push(&mut m.events, event.clone());
        if changed {
            view.stale = true;
        }
    }

    /// The link read the folder of `session`.
    pub fn listed(&mut self, session: &str, listing: Listing) {
        if let Some(view) = self.view.as_mut().filter(|v| v.id() == session) {
            view.files = Arc::new(listing);
            view.scanning = false;
        }
    }

    pub fn approval(&mut self, a: &ApprovalRequest) {
        let Some(m) = self.view.as_mut().and_then(|v| v.message_mut(&a.task_id)) else { return };
        if m.approvals.iter().any(|x| x.id == a.id) {
            return;
        }
        m.approvals.push(ApprovalInfo {
            id: a.id,
            task_id: a.task_id.clone(),
            app: a.app,
            action: a.action.clone(),
            params: a.params.clone(),
            reason: a.reason.clone(),
            created_at: a.created_at,
            decision: None,
            decided_at: None,
        });
    }

    pub fn decided(&mut self, id: i64) {
        if let Some(view) = self.view.as_mut() {
            for m in &mut view.info.messages {
                m.approvals.retain(|a| a.id != id);
            }
        }
    }

    /// `sessions.get` answered.
    pub fn loaded(&mut self, result: Result<SessionInfo, String>) {
        match result {
            Ok(info) if self.open.as_deref() == Some(info.summary.id.as_str()) => {
                self.summary_changed(info.summary.clone());
                let mut view = SessionView::new(info);
                // Loaded again (a message was added or ended): its files stay until read anew.
                if let Some(old) = self.view.take().filter(|v| v.id() == view.id()) {
                    view.files = old.files;
                    view.scanning = old.scanning;
                }
                self.view = Some(view);
            }
            Ok(_) => {}
            Err(e) => self.message = Some((false, e)),
        }
    }

    /// `sessions.send` answered: the session is open, and loaded with its new message.
    pub fn sent(&mut self, sent: &SessionSent) {
        self.message = None;
        self.new_skills = None;
        self.new_mode = None;
        self.new_narrator = None;
        if self.open.as_deref() != Some(sent.session.id.as_str()) {
            self.open = Some(sent.session.id.clone());
            self.view = None;
        }
        self.summary_changed(sent.session.clone());
        self.reload = true;
    }

    /// The answer to "Retry".
    pub fn retried(&mut self, result: Result<SessionSent, String>) {
        self.retrying = false;
        match result {
            Ok(sent) => self.sent(&sent),
            Err(e) => self.message = Some((false, format!("Retry: {e}"))),
        }
    }
}

/// The apps a message worked in, from what it reported.
fn apps_used(events: &[AgentEvent]) -> Vec<CraftApp> {
    let mut apps: Vec<CraftApp> = Vec::new();
    for app in events.iter().filter_map(event_app) {
        if !apps.contains(&app) {
            apps.push(app);
        }
    }
    apps
}

fn when(ms: i64) -> String {
    let s = (now_ms() - ms).max(0) / 1000;
    match s {
        0..60 => "just now".into(),
        60..3600 => format!("{} min ago", s / 60),
        3600..86_400 => format!("{} h ago", s / 3600),
        _ => format!("{} d ago", s / 86_400),
    }
}

fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

/// The list's group of a session last used at `ms`: Today, Yesterday, This week, Last week,
/// Earlier, by calendar days of `clock` ("Today" starts at the local midnight, not 24 hours ago).
pub fn date_group(ms: i64, now: i64, clock: &crate::clock::Clock) -> &'static str {
    match (clock.day(now) - clock.day(ms)).max(0) {
        0 => "Today",
        1 => "Yesterday",
        2..=6 => "This week",
        7..=13 => "Last week",
        _ => "Earlier",
    }
}

/// `text` on one line, cut with an ellipsis to `width`.
pub(crate) fn one_line(ui: &egui::Ui, text: &str, font: FontId, width: f32) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::single_section(text.to_owned(), egui::TextFormat::simple(font, Color32::PLACEHOLDER));
    job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(10.0));
    ui.fonts_mut(|f| f.layout_job(job))
}

pub fn show(ui: &mut egui::Ui, state: &mut UiState, thumbs: &mut Thumbnails, markdown: &mut CommonMarkCache, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let narrow = ui.available_width() < FOLD_FILES_BELOW;
    // The screen's own frame takes the whole area (the shell's margin is undone): the list is a
    // column of its own, the chat is centred beside it.
    egui::Panel::left("craftcrew-session-list")
        .exact_size(LIST_WIDTH)
        .resizable(false)
        .frame(Frame::NONE.fill(t.sidebar).stroke(Stroke::new(1.0, t.line)).inner_margin(Margin { left: 12, right: 12, top: 18, bottom: 8 }))
        .show(ui, |ui| list(ui, state));
    let open = state.sessions.open.clone();
    // The files, when asked for ("Files · N" in the session's header): on the right, or over the
    // chat on a small window (there only until closed).
    state.sessions.narrow = narrow;
    state.sessions.files_sheet &= narrow;
    let loaded = state
        .sessions
        .view
        .as_ref()
        .filter(|v| open.as_deref() == Some(v.id()))
        .map(|v| (Arc::clone(&v.files), v.info.summary.workdir.clone(), v.scanning || v.stale));
    if let Some((listing, workdir, reading)) = &loaded
        && state.sessions.files_open
        && !narrow
    {
        egui::Panel::right("craftcrew-session-files")
            .default_size(FILES_WIDTH)
            .size_range(220.0..=480.0)
            .resizable(true)
            .frame(Frame::NONE.fill(t.sidebar).stroke(Stroke::new(1.0, t.line)).inner_margin(Margin { left: 16, right: 16, top: 18, bottom: 12 }))
            .show(ui, |ui| files(ui, listing, workdir, *reading, state, thumbs, actions));
    }
    // The chat and its composer, centred, at most `CHAT_MAX_WIDTH` wide.
    let side = ((ui.available_width() - CHAT_MAX_WIDTH) / 2.0).max(24.0);
    let margin = |top: i8, bottom: i8| Margin { left: side as i8, right: side as i8, top, bottom };
    // The composer under the chat (drawn while the open session is still in the state, which
    // "Send" checks).
    if state.connection.shows_content() {
        let composer = egui::Panel::bottom("craftcrew-composer")
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::NONE.inner_margin(margin(10, 16)))
            .show(ui, |ui| crate::prompt_bar::composer(ui, state, actions));
        // The notices stay above it: nothing may cover Send.
        state.composer_top = Some(composer.response.rect.top());
    }
    let mut view = state.sessions.view.take().filter(|v| open.as_deref() == Some(v.id()));
    egui::CentralPanel::default().frame(Frame::NONE.inner_margin(margin(22, 0))).show(ui, |ui| match view.as_mut() {
        Some(v) => conversation(ui, state, v, thumbs, markdown, actions),
        None if open.is_some() => {
            ui.horizontal(|ui| {
                ui.add(egui::Spinner::new().size(14.0));
                ui.label(kit::text("Loading session…", font::body(), TOKENS.muted));
            });
        }
        None => new_session(ui, state, actions),
    });
    if let Some(v) = view
        && state.sessions.open.as_deref() == Some(v.id())
        && state.sessions.view.is_none()
    {
        state.sessions.view = Some(v);
    }
    if let Some((listing, workdir, reading)) = &loaded
        && state.sessions.files_sheet
        && state.viewer.is_none()
    {
        let screen = ui.ctx().content_rect().size();
        let sheet = egui::Modal::new(egui::Id::new("craftcrew-session-files-sheet")).frame(kit::popup().inner_margin(Margin::same(16))).show(
            ui.ctx(),
            |ui| {
                ui.set_width((screen.x - 64.0).clamp(240.0, 420.0));
                ui.set_height((screen.y - 140.0).max(220.0));
                files(ui, listing, workdir, *reading, state, thumbs, actions);
            },
        );
        if sheet.should_close() {
            state.sessions.files_sheet = false;
        }
    }
    confirm_delete(ui.ctx(), state, actions);
    confirm_retry(ui.ctx(), state, actions);
}

/// Which sessions the list shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ListFilter {
    #[default]
    All,
    /// A message still works, waits or is limited.
    Working,
    /// The last message failed or was cancelled.
    Failed,
}

impl ListFilter {
    const ALL: [ListFilter; 3] = [ListFilter::All, ListFilter::Working, ListFilter::Failed];

    fn label(self) -> &'static str {
        match self {
            ListFilter::All => "All sessions",
            ListFilter::Working => "Working",
            ListFilter::Failed => "Failed or cancelled",
        }
    }

    fn keeps(self, s: &SessionSummary) -> bool {
        match self {
            ListFilter::All => true,
            ListFilter::Working => s.state.is_some_and(busy),
            ListFilter::Failed => s.state.is_some_and(failed),
        }
    }
}

/// The sessions: "Sessions N" and the filter (its words and which sessions, in a popover), then
/// each session under its day's group.
fn list(ui: &mut egui::Ui, state: &mut UiState) {
    let t = TOKENS;
    let sessions = state.sessions.list.clone();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        ui.add_space(4.0);
        ui.label(kit::text("Sessions", font::subheading(), t.text));
        if let Some(list) = &sessions {
            ui.label(kit::text(list.len().to_string(), font::small(), t.faint));
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let filtered = state.sessions.list_filter != ListFilter::All || !state.sessions.query.trim().is_empty();
            let button = ui.add(IconButton::new(Icon::Filter, "Filter sessions").size(28.0).selected(filtered));
            egui::Popup::menu(&button)
                .id(egui::Id::new("craftcrew-session-filter"))
                .align(egui::RectAlign::BOTTOM_END)
                .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                .show(|ui| {
                    ui.set_min_width(240.0);
                    Frame::NONE
                        .fill(t.raised)
                        .stroke(Stroke::new(1.0, t.line_strong))
                        .corner_radius(CornerRadius::same(RADIUS))
                        .inner_margin(Margin::symmetric(10, 6))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                icons::show(ui, Icon::Search, 14.0, t.faint);
                                ui.add(
                                    egui::TextEdit::singleline(&mut state.sessions.query)
                                        .id_salt("craftcrew-session-filter-field")
                                        .hint_text(kit::text("Filter sessions", font::body(), t.faint))
                                        .frame(egui::Frame::NONE)
                                        .font(font::body())
                                        .desired_width(f32::INFINITY),
                                );
                            });
                        });
                    ui.add_space(4.0);
                    for f in ListFilter::ALL {
                        if ui.add(egui::Button::selectable(state.sessions.list_filter == f, kit::text(f.label(), font::body(), t.text))).clicked() {
                            state.sessions.list_filter = f;
                        }
                    }
                });
        });
    });
    ui.add_space(12.0);
    let Some(sessions) = sessions else {
        // Not loaded: it is on its way, or it failed and says so (with a way to ask again).
        match state.sessions.list_error.clone() {
            Some(error) => {
                if kit::load_error(ui, &error) {
                    state.sessions.list_error = None;
                    state.sessions.dirty = true;
                }
            }
            None => {
                ui.label(kit::text("Loading…", font::small(), t.muted));
            }
        }
        return;
    };
    if sessions.is_empty() {
        ui.add(egui::Label::new(kit::text("No sessions yet. Write the first message in the composer.", font::small(), t.muted)).wrap());
    }
    let query = state.sessions.query.trim().to_lowercase();
    let filter = state.sessions.list_filter;
    let shown: Vec<&SessionSummary> =
        sessions.iter().filter(|s| filter.keeps(s) && (query.is_empty() || s.title.to_lowercase().contains(&query))).collect();
    if shown.is_empty() && !sessions.is_empty() {
        ui.label(kit::text("No session matches.", font::small(), t.muted));
    }
    let now = now_ms();
    egui::ScrollArea::vertical().id_salt("session-list").auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        let mut group = "";
        for s in shown {
            let g = date_group(s.updated_at, now, &state.clock);
            if g != group {
                if !group.is_empty() {
                    ui.add_space(14.0);
                }
                ui.horizontal(|ui| {
                    ui.add_space(12.0);
                    kit::caption(ui, g);
                });
                ui.add_space(4.0);
                group = g;
            }
            session_row(ui, state, s);
        }
    });
}

/// One session in the list: its title (with a small dot while it works or after it failed),
/// "N messages · 1 d ago", and at most three of its apps' badges, then "+n".
fn session_row(ui: &mut egui::Ui, state: &mut UiState, s: &SessionSummary) {
    let t = TOKENS;
    let selected = state.sessions.open.as_deref() == Some(s.id.as_str());
    let title = crate::tasks_screen::first_line(&s.title, 30);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 56.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, &title));
    let painter = ui.painter();
    if selected {
        painter.rect_filled(rect, CornerRadius::same(RADIUS), t.raised);
    } else if response.hovered() {
        painter.rect_filled(rect, CornerRadius::same(RADIUS), mix(t.raised, t.sidebar, 0.6));
    }
    let dot = s.state.and_then(|st| {
        if busy(st) {
            Some(t.accent_text)
        } else if failed(st) {
            Some(t.danger)
        } else {
            None
        }
    });
    let room = rect.width() - 24.0 - if dot.is_some() { 14.0 } else { 0.0 };
    let galley = one_line(ui, &s.title, font::body(), room);
    painter.galley(rect.left_top() + Vec2::new(12.0, 10.0), galley, if selected || response.hovered() { t.text } else { mix(t.text, t.muted, 0.5) });
    if let Some(dot) = dot {
        painter.circle_filled(egui::pos2(rect.right() - 14.0, rect.top() + 17.0), 3.0, dot);
    }
    let count = if s.message_count == 1 { "1 message".to_owned() } else { format!("{} messages", s.message_count) };
    painter.text(
        rect.left_bottom() + Vec2::new(12.0, -10.0),
        Align2::LEFT_BOTTOM,
        format!("{count} · {}", when(s.updated_at)),
        font::small(),
        t.faint,
    );
    // The apps its agents worked in: three at most, then "+n".
    let apps: Vec<CraftApp> = s.agents.iter().map(|a| a.app).fold(Vec::new(), |mut v, a| {
        if !v.contains(&a) {
            v.push(a);
        }
        v
    });
    let more = apps.len().saturating_sub(3);
    let mut x = rect.right() - 12.0;
    let y = rect.bottom() - 26.0;
    if more > 0 {
        let galley = painter.layout_no_wrap(format!("+{more}"), font::caption_regular(), t.faint);
        let w = galley.size().x + 8.0;
        x -= w;
        let pill = Rect::from_min_size(egui::pos2(x, y), Vec2::new(w, 16.0));
        painter.rect_filled(pill, CornerRadius::same(4), t.hover);
        painter.galley(pill.center() - galley.size() / 2.0, galley, t.muted);
        x -= 4.0;
    }
    for app in apps.iter().take(3).rev() {
        x -= 18.0;
        kit::paint_app_tile(painter, Rect::from_min_size(egui::pos2(x, y), Vec2::new(18.0, 16.0)), *app);
        x -= 4.0;
    }
    if response.on_hover_text(&s.title).clicked() && !selected {
        state.open_session(&s.id);
    }
}

/// What "How sessions work" says, unfolded.
const HOW: [(Icon, &str); 5] = [
    (
        Icon::Spark,
        "Ask, think an idea through, or say what to make: the agent tells talk from work, and when it is not sure it answers and asks before it starts anything.",
    ),
    (Icon::Folder, "The session gets its own folder, and every file it makes is saved there."),
    (Icon::Message, "Every next message continues the same conversation: the agent remembers what was said and done, and works on the same files."),
    (Icon::Layers, "Each session is independent of the others."),
    (
        Icon::Grid,
        "The chosen apps are the ones the agent may use: it starts only the ones the task needs. With none chosen it may use any installed app.",
    ),
];

/// The start of a session: what it is for (a card sets the apps, the mode and a template, and the
/// keyboard goes to the composer), the intent's templates one click away, a place to drop the
/// material, the session's own settings, and how sessions work, folded.
fn new_session(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    egui::ScrollArea::vertical().id_salt("new-session").auto_shrink([false, false]).show(ui, |ui| {
        ui.add_space(8.0);
        // The title, and what goes with the first message like the skills and the narrator: the
        // session's mode, its skills, its narrator. Beside the title when there is room, under it
        // on a narrow column. Their choices open right under, above the cards.
        // Room for the scroll bar on the right, and no wider than reads well.
        ui.set_max_width((ui.available_width() - 12.0).min(760.0));
        let width = ui.available_width();
        let beside = width >= 680.0;
        let mode = |ui: &mut egui::Ui, state: &mut UiState| {
            if let Some(mode) = mode_switch(ui, state.session_mode(), true) {
                state.sessions.new_mode = Some(mode);
            }
        };
        let skills = |ui: &mut egui::Ui, state: &mut UiState| {
            let chosen = state.sessions.new_skills.clone();
            skills_button(ui, state, chosen.as_deref());
        };
        let narrator = |ui: &mut egui::Ui, state: &mut UiState| {
            let narrator = state.sessions.new_narrator.clone();
            narrator_button(ui, state, narrator.as_ref());
        };
        ui.allocate_ui_with_layout(Vec2::new(width, 32.0), Layout::left_to_right(Align::Center), |ui| {
            ui.label(kit::text("New session", font::title(), t.text));
            if beside {
                // From the right edge, so in reverse.
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    narrator(ui, state);
                    skills(ui, state);
                    mode(ui, state);
                });
            }
        });
        ui.add_space(2.0);
        ui.label(kit::text("Pick what you want to do, or just write the first message below.", font::body(), t.muted));
        if !beside {
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                mode(ui, state);
                skills(ui, state);
                narrator(ui, state);
            });
        }
        if state.sessions.skills_open {
            ui.add_space(8.0);
            let chosen = state.sessions.new_skills.clone();
            if let Some(choice) = skills_panel(ui, state, chosen.as_deref()) {
                state.sessions.new_skills = choice;
            }
        }
        if state.sessions.narrator_open {
            ui.add_space(8.0);
            let chosen = state.sessions.new_narrator.clone();
            if let Some(choice) = narrator_panel(ui, state, chosen.as_ref(), actions) {
                state.sessions.new_narrator = choice;
            }
        }
        ui.add_space(12.0);
        crate::intents::cards(ui, state);
        if let Some((ok, text)) = &state.sessions.message {
            ui.add_space(8.0);
            ui.add(egui::Label::new(kit::text(text, font::small(), if *ok { t.ok } else { t.danger_text })).wrap());
        }
        crate::intents::suggestions(ui, state);
        ui.add_space(14.0);
        drop_zone(ui, state, actions);
        ui.add_space(10.0);
        let open = state.sessions.how_open;
        let fold = ui
            .add(Button::ghost("How sessions work").small().icon(if open { Icon::ChevronDown } else { Icon::ChevronRight }))
            .on_hover_text("What a session is, where its files go and what the chosen apps mean.");
        if fold.clicked() {
            state.sessions.how_open = !open;
        }
        if state.sessions.how_open {
            ui.add_space(6.0);
            kit::card().show(ui, |ui| {
                ui.set_width((ui.available_width()).min(728.0));
                ui.spacing_mut().item_spacing.y = 10.0;
                for (icon, text) in HOW {
                    ui.horizontal(|ui| {
                        icons::show(ui, icon, 16.0, t.accent_text);
                        ui.add(egui::Label::new(kit::text(text, font::body(), t.muted)).wrap());
                    });
                }
            });
        }
        ui.add_space(8.0);
    });
}

/// Where the material goes: a click opens the system's chooser, and files or folders dropped
/// anywhere on the window land here too. Says what is attached.
fn drop_zone(ui: &mut egui::Ui, state: &UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let size = Vec2::new(ui.available_width().min(760.0), 64.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let attached = state.prompt.folders.len();
    let label = match attached {
        0 => "Drop files or folders here, or click to choose".to_owned(),
        1 => "1 file or folder attached: drop or choose more".to_owned(),
        n => format!("{n} files and folders attached: drop or choose more"),
    };
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &label));
    let over = ui.ctx().input(|i| !i.raw.hovered_files.is_empty());
    let lit = over || response.hovered();
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(crate::theme::CARD_RADIUS), if lit { mix(t.accent, t.panel, 0.10) } else { t.panel });
    // A dashed frame: the corners are cut by the dashes, which reads as "drop here".
    let stroke = Stroke::new(1.0, if lit { t.accent } else { t.line_strong });
    let r = rect.shrink(0.5);
    for (a, b) in
        [(r.left_top(), r.right_top()), (r.right_top(), r.right_bottom()), (r.right_bottom(), r.left_bottom()), (r.left_bottom(), r.left_top())]
    {
        painter.extend(egui::Shape::dashed_line(&[a, b], stroke, 6.0, 4.0));
    }
    let text = painter.layout_no_wrap(label.clone(), font::body_strong(), t.text);
    let sub = painter.layout_no_wrap(
        "Photos, videos, logos, a brief: the agent reads them and the apps open them. Results go to the session's folder.".to_owned(),
        font::small(),
        t.faint,
    );
    let wide = sub.size().x + 60.0 <= rect.width();
    let top = rect.center().y - if wide { 17.0 } else { text.size().y / 2.0 };
    let total = 16.0 + 8.0 + text.size().x;
    let x = rect.center().x - total / 2.0;
    icons::paint(
        painter,
        Rect::from_min_size(egui::pos2(x, top + 1.0), Vec2::splat(16.0)),
        Icon::Clip,
        if lit { t.accent_text } else { t.muted },
        1.6,
    );
    painter.galley(egui::pos2(x + 24.0, top), text, t.text);
    if wide {
        painter.galley(egui::pos2(rect.center().x - sub.size().x / 2.0, top + 20.0), sub, t.faint);
    }
    if response.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        actions.push(Action::PickMaterial(crate::shell::Pick::Files));
    }
}

fn conversation(
    ui: &mut egui::Ui,
    state: &mut UiState,
    view: &mut SessionView,
    thumbs: &mut Thumbnails,
    markdown: &mut CommonMarkCache,
    actions: &mut Vec<Action>,
) {
    let t = TOKENS;
    if view.working() {
        ui.ctx().request_repaint_after(std::time::Duration::from_secs(1));
    }
    let summary = view.info.summary.clone();
    // What the messages' cards need to know of the session while they are drawn.
    state.sessions.phases.working = view.working();
    state.sessions.phases.waits = summary.project.as_deref().is_some_and(|p| p.state.is_open() && crate::phases_view::waiting(p).is_some());
    // The header: the title (renamed in place) and the apps its agents used; on the right the
    // session's settings (a popover), Open folder and "More".
    header(ui, state, view, &summary, actions);
    // Only one app agent's messages: said, with the way back.
    if let Some(app) = state.sessions.lane {
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            kit::app_tile(ui, app, 16.0);
            ui.label(kit::text(format!("Only {}'s messages", app.display_name()), font::small(), t.muted));
            if ui.add(Button::ghost("Show all").small()).clicked() {
                state.sessions.lane = None;
            }
        });
    }
    if state.sessions.skills_open
        && let Some(choice) = skills_panel(ui, state, summary.skills.as_deref())
    {
        actions.push(Action::SetSessionSkills(summary.id.clone(), choice));
    }
    if state.sessions.narrator_open
        && let Some(choice) = narrator_panel(ui, state, summary.narrator.as_ref(), actions)
    {
        actions.push(Action::SetSessionNarrator(summary.id.clone(), choice));
    }
    // Work in phases: where each phase is.
    if let Some(project) = summary.project.as_deref() {
        ui.add_space(14.0);
        crate::phases_view::strip(ui, state, project, actions);
        crate::phases_view::confirm_cancel(ui.ctx(), state, &project.session, actions);
    }
    if let Some((ok, text)) = &state.sessions.message {
        ui.add_space(4.0);
        ui.label(kit::text(text, font::small(), if *ok { t.ok } else { t.danger_text }));
    }
    ui.add_space(8.0);
    // What the agent waits for stays in sight at the bottom of the chat, however long it is.
    let pending: Vec<ApprovalInfo> = view.pending().into_iter().cloned().collect();
    if !pending.is_empty() {
        egui::Panel::bottom(egui::Id::new(("session-approvals", summary.id.as_str())))
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::NONE.inner_margin(Margin { left: 0, right: 0, top: 8, bottom: 6 }))
            .show(ui, |ui| approvals(ui, &pending, actions));
    }
    let retry = !view.working() && !state.sessions.retrying && state.connection.shows_content();
    let (handoff, working) = (view.info.handoff.clone(), view.working());
    egui::ScrollArea::vertical().id_salt(("session", summary.id.as_str())).auto_shrink([false, false]).stick_to_bottom(true).show(ui, |ui| {
        // Room for the scroll bar on the right.
        ui.set_max_width(ui.available_width() - 12.0);
        ui.spacing_mut().item_spacing.y = 8.0;
        ui.add_space(8.0);
        if view.info.messages.is_empty() {
            ui.label(kit::text("No messages yet. Write the first one below.", font::body(), t.muted));
        }
        let messages = &view.info.messages;
        let lane = state.sessions.lane;
        let files = Arc::clone(&view.files);
        let all = items(messages);
        let shown_items: Vec<&Item<'_>> = all.iter().filter(|item| shown(item, lane)).collect();
        // Only the last message's quiz can be answered, and only while nothing works.
        let can_answer = !view.working() && state.connection.shows_content();
        let last_shown = shown_items.len().saturating_sub(1);
        let last_of_all = all.len().saturating_sub(1);
        for (at, item) in shown_items.into_iter().enumerate() {
            let answerable = can_answer && at == last_shown && all.get(last_of_all).is_some_and(|l| std::ptr::eq(l, item));
            let first = match item {
                Item::One(m) => Some(*m),
                Item::Crew(crew) => crew.first(),
            };
            if let Some(i) = first.and_then(|m| messages.iter().position(|x| std::ptr::eq(x, m)))
                && let Some(line) = fresh_line(messages, i)
            {
                fresh_divider(ui, &line);
            }
            let project = summary.project.as_deref();
            // The session's summary tells how far its last message is, while that is open.
            let progress = summary.progress.as_ref().filter(|_| all.get(last_of_all).is_some_and(|l| std::ptr::eq(l, item)));
            match item {
                Item::One(m) => {
                    let ctx = Phased { project, placed: crate::phases_view::part(messages, m, project), workdir: &summary.workdir, progress };
                    message(ui, state, m, &files, thumbs, markdown, retry, answerable, &ctx, actions);
                }
                Item::Crew(crew) => {
                    let placed = crew.first().and_then(|m| crate::phases_view::part(messages, m, project));
                    let ctx = Phased { project, placed, workdir: &summary.workdir, progress };
                    crew_message(ui, state, crew, &files, thumbs, markdown, answerable, &ctx, actions);
                }
            }
            ui.add_space(8.0);
        }
        // The clips the session asked the user for, and which are there.
        if let Some(handoff) = &handoff {
            crate::generation_view::handoff(ui, state, &summary, handoff, working, actions);
            ui.add_space(8.0);
        }
    });
}

/// "New agent conversation — …" between two thin lines.
fn fresh_divider(ui: &mut egui::Ui, line: &str) {
    let t = TOKENS;
    ui.vertical_centered(|ui| {
        let r = ui.label(kit::text(line, font::small(), t.faint)).on_hover_text(
            "The agent did not continue its last conversation: it started a new one, with the session's journal (crew.md) and the files in the folder.",
        );
        let y = r.rect.center().y;
        let full = ui.max_rect();
        ui.painter().hline(full.left()..=r.rect.left() - 10.0, y, Stroke::new(1.0, t.line));
        ui.painter().hline(r.rect.right() + 10.0..=full.right(), y, Stroke::new(1.0, t.line));
    });
}

/// What the last request of `agent`'s conversation among `messages` read (the conversation the
/// next message to it would resume), if the agent CLI said (Codex does not).
fn last_context(messages: &[SessionMessage], agent: AgentKind) -> Option<u64> {
    let last = messages.iter().rev().find(|m| m.task.summary.agent == Some(agent) && m.task.session_id.is_some())?;
    context_tokens(&last.task)
}

fn context_tokens(task: &TaskInfo) -> Option<u64> {
    task.usage.as_ref()?.get("context_tokens")?.as_u64()
}

/// The line above message `i` when it started a fresh agent conversation: "New agent
/// conversation — the last one had 281K tokens of context", or "…, as you asked".
pub fn fresh_line(messages: &[SessionMessage], i: usize) -> Option<String> {
    let m = messages.get(i)?;
    match m.task.summary.fresh_reason.as_deref()? {
        "user" => Some("New agent conversation, as you asked".into()),
        "phase" => Some("New agent conversation for this phase".into()),
        _ => {
            let context = m.task.summary.agent.and_then(|agent| last_context(messages.get(..i)?, agent));
            Some(match context {
                Some(tokens) => format!("New agent conversation — the last one had {} tokens of context", short_tokens(tokens)),
                None => "New agent conversation — the last one had grown too big".into(),
            })
        }
    }
}

/// Above the composer, when the next message of the open session to the chosen agent will start
/// a fresh agent conversation: "The next message starts a fresh agent conversation (context 281K >
/// 150K)". Nothing when "Fresh start" is already on.
pub fn fresh_hint(state: &UiState) -> Option<String> {
    let limit = state.defaults.fresh_after_tokens;
    if limit == 0 || state.prompt.fresh {
        return None;
    }
    let view = state.sessions.view.as_ref().filter(|v| Some(v.id()) == state.sessions.open.as_deref())?;
    let context = last_context(&view.info.messages, state.prompt_agent())?;
    (context > limit)
        .then(|| format!("The next message starts a fresh agent conversation (context {} > {})", short_tokens(context), short_tokens(limit)))
}

/// The approvals the session waits for, at the bottom of the chat: each with Approve, Deny and
/// "Always for this task".
fn approvals(ui: &mut egui::Ui, pending: &[ApprovalInfo], actions: &mut Vec<Action>) {
    let t = TOKENS;
    ui.horizontal(|ui| {
        icons::show(ui, Icon::Alert, 16.0, t.warn);
        let what = if pending.len() == 1 {
            "The agent waits for your approval".to_owned()
        } else {
            format!("The agent waits for {} approvals", pending.len())
        };
        ui.label(kit::text(what, font::body_strong(), t.warn));
    });
    // Up to its height, whatever the panel was the frame before (a panel measures itself by what
    // it holds, so a scroll area that shrank to it would never grow back).
    egui::ScrollArea::vertical()
        .id_salt("session-approvals-scroll")
        .max_height(APPROVALS_MAX_HEIGHT)
        .min_scrolled_height(APPROVALS_MAX_HEIGHT)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            for approval in pending {
                approval_card(ui, approval, actions);
            }
        });
}

/// The user's message: a bubble on the right, "You · 1 d ago" under it.
fn user_bubble(ui: &mut egui::Ui, prompt: &str, at: i64) {
    let t = TOKENS;
    ui.with_layout(Layout::top_down(Align::Max), |ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        Frame::NONE.fill(mix(t.accent, t.bg, 0.34)).corner_radius(CornerRadius::same(14)).inner_margin(Margin::symmetric(16, 11)).show(ui, |ui| {
            ui.set_max_width((ui.available_width() * 0.78).max(200.0));
            // Read from the left, though the bubble sits on the right.
            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                ui.add(egui::Label::new(kit::text(prompt, FontId::proportional(13.5), t.text)).wrap());
            });
        });
        ui.label(kit::text(format!("You · {}", when(at)), font::caption_regular(), t.faint));
    });
}

/// The agent's round mark (its spark on the accent's tint).
fn avatar(ui: &mut egui::Ui) {
    let t = TOKENS;
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
    ui.painter().circle_filled(rect.center(), 14.0, mix(t.accent, t.bg, 0.28));
    icons::paint(ui.painter(), rect.shrink(7.0), Icon::Spark, t.accent_text, 1.7);
}

/// Who answered: the avatar, "Claude · opus · high", whose agent, its state; on the right when,
/// "Details" and "Cancel" while it works.
#[allow(clippy::too_many_arguments)]
fn answer_header(
    ui: &mut egui::Ui,
    state: &mut UiState,
    task: &TaskSummary,
    label: Option<String>,
    role: Option<String>,
    shown: TaskState,
    cancel: Option<&str>,
) {
    let t = TOKENS;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        avatar(ui);
        if let Some(label) = label {
            ui.label(kit::text(label, FontId::new(13.0, crate::theme::weight::semibold()), t.text));
        }
        if let Some(role) = role {
            ui.label(kit::text(role, font::body(), t.muted));
        }
        kit::state_badge(ui, shown);
        if task.permission.is_dangerous() {
            crate::danger_badge::danger_badge(ui, None);
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            // Stopping asks first, as the shortcut does: one confirmation, the same dialog.
            if let Some(hint) = cancel
                && ui.add(IconButton::new(Icon::Stop, "Cancel").size(26.0).color(t.danger)).on_hover_text(hint).clicked()
                && state.dialog.is_none()
            {
                let title = task.title.lines().next().unwrap_or_default().to_owned();
                state.dialog = Some(crate::state::Dialog::StopMessage { task: task.id.clone(), title });
            }
            if ui
                .add(IconButton::new(Icon::Reveal, "Details").size(26.0))
                .on_hover_text("Opens this message as a task (stream by app, files).")
                .clicked()
            {
                state.open_task = Some(task.id.clone());
                state.screen = Screen::Tasks;
            }
            ui.add_space(4.0);
            ui.label(kit::text(when(task.created_at), font::caption_regular(), t.faint));
        });
    });
}

/// The card under the answer's header, indented under the avatar.
fn answer_card<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.horizontal_top(|ui| {
        ui.add_space(36.0);
        kit::card()
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                // Down the card, not across the row it sits in.
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 10.0;
                    add(ui)
                })
                .inner
            })
            .inner
    })
    .inner
}

/// A message's part in the session's work in phases, if it has one.
struct Phased<'a> {
    /// The session's newest work in phases.
    project: Option<&'a craftcrew_proto::ipc::ProjectInfo>,
    /// What the message is in work in phases, and whether in the newest one.
    placed: Option<crate::phases_view::Placed>,
    workdir: &'a str,
    /// What the daemon tells of the message while it is open (the session's last one only).
    progress: Option<&'a craftcrew_proto::progress::MessageProgress>,
}

impl Phased<'_> {
    fn part(&self) -> Option<crate::phases_view::Part> {
        self.placed.map(|p| p.part)
    }

    /// How many phases the message's plan has, once it is known.
    fn phases(&self) -> Option<usize> {
        self.project.and_then(|p| p.plan.as_ref()).map(|plan| plan.phases.len()).filter(|n| *n > 0)
    }

    /// The message's own project is the one the session shows: its cards can be decided on.
    fn current(&self) -> Option<&craftcrew_proto::ipc::ProjectInfo> {
        self.project.filter(|_| self.placed.is_some_and(|p| p.current))
    }

    /// The user's bubble, or for a phase's run (whose prompt is CraftCrew's) a line naming it.
    fn bubble(&self, ui: &mut egui::Ui, prompt: &str, at: i64) {
        match self.part() {
            Some(crate::phases_view::Part::Phase { n, run }) => crate::phases_view::phase_divider(ui, self.current(), n, run),
            _ => user_bubble(ui, prompt, at),
        }
    }

    /// What the answer says, without the plan's or the report's block (shown as a card).
    fn prose(&self, text: &str) -> String {
        match self.part() {
            Some(crate::phases_view::Part::Plan) => crate::phases_view::plan_prose(text),
            Some(crate::phases_view::Part::Phase { .. }) => crate::phases_view::report_prose(text),
            None => text.to_owned(),
        }
    }

    /// The plan's or the phase's card under the answer of `task` (`text`: its final text). A plan
    /// or a report of an earlier work in phases is shown as it was, with nothing to decide.
    fn card(&self, ui: &mut egui::Ui, state: &mut UiState, thumbs: &mut Thumbnails, task: &str, text: Option<&str>, actions: &mut Vec<Action>) {
        match self.part() {
            Some(crate::phases_view::Part::Plan) => {
                let Some(plan) = text.and_then(|t| craftcrew_proto::phases::parse_plan(t).ok()) else { return };
                let project = self.current();
                let working = state.sessions.phases.working;
                let current =
                    !working && project.is_some_and(|p| p.state == craftcrew_proto::ProjectState::PlanReview && p.plan_task.as_deref() == Some(task));
                crate::phases_view::plan_card(ui, state, project, &plan, current, actions);
            }
            Some(crate::phases_view::Part::Phase { n, run }) => {
                let Some(project) = self.current() else { return };
                let report = text.and_then(|t| craftcrew_proto::phases::parse_report(t).ok());
                crate::phases_view::phase_card(ui, state, thumbs, project, self.workdir, n, run, report.as_ref(), actions);
            }
            None => {}
        }
    }
}

/// "Template: <name>" under a message sent with one (the message itself is the user's own words).
fn template_tag(ui: &mut egui::Ui, state: &UiState, id: Option<&str>) {
    let Some(id) = id else { return };
    let name = state.sessions.templates.as_ref().and_then(|all| all.iter().find(|t| t.id == id)).map_or(id, |t| t.name.as_str());
    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
        ui.label(kit::text(format!("Template: {name}"), font::small(), TOKENS.faint))
            .on_hover_text("The agent shaped this message into the template's brief (work/templates/ in the session's folder).");
    });
}

#[allow(clippy::too_many_arguments)]
fn message(
    ui: &mut egui::Ui,
    state: &mut UiState,
    m: &SessionMessage,
    files: &Listing,
    thumbs: &mut Thumbnails,
    markdown: &mut CommonMarkCache,
    can_retry: bool,
    answerable: bool,
    phased: &Phased<'_>,
    actions: &mut Vec<Action>,
) {
    let t = TOKENS;
    let task = &m.task.summary;
    phased.bubble(ui, &m.task.prompt, task.created_at);
    template_tag(ui, state, task.template.as_deref());
    let label = task.agent.map(|agent| crate::state::agent_label(agent, m.task.model.as_deref(), m.task.effort.as_deref()));
    let role = match task.apps.as_slice() {
        [app] => Some(format!("· {} agent", app.display_name())),
        _ => None,
    };
    // A message waiting for the plan's limit can be cancelled too: it holds the session meanwhile.
    let stop_hint = format!("Stops the agent, after asking ({} does the same).", crate::platform::keys("."));
    let cancel = busy(task.state).then_some(if task.state == TaskState::Limited {
        "Cancels this message instead of waiting for the limit to reset, so the session can take another one (e.g. to the other agent)."
    } else {
        stop_hint.as_str()
    });
    answer_header(ui, state, task, label, role, task.state, cancel);
    answer_card(ui, |ui| {
        if let Some(text) = &m.task.final_text {
            // A quick quiz: what the agent says around it, then the questions to answer. Or "shall
            // I start?": what it says, then the card with Start working.
            let quiz = craftcrew_proto::questions::parse(text);
            let proposal = if quiz.is_none() && task.state == TaskState::Done { craftcrew_proto::proposal::parse(text) } else { None };
            let said = match (&quiz, &proposal) {
                (Some(_), _) => craftcrew_proto::questions::without_block(text),
                (None, Some(_)) => craftcrew_proto::proposal::without_block(&phased.prose(text)),
                (None, None) => phased.prose(text),
            };
            // The viewer names its tables after the `ui`'s id and their place in the text: each
            // answer gets an id of its own, or two answers' tables would share one.
            if !said.is_empty() {
                ui.push_id(("answer", task.id.as_str()), |ui| CommonMarkViewer::new().show(ui, markdown, &said));
            }
            if let Some(quiz) = quiz {
                crate::quiz::show(ui, state, &task.id, &quiz, answerable && task.state == TaskState::Done, actions);
            }
            if let Some(proposal) = proposal {
                crate::proposal_card::show(ui, state, &task.id, &proposal, answerable, actions);
            }
        } else if busy(task.state) {
            // What it does now, the steps so far, how long it has run, and how far a followed job
            // (an export, a render) is when the hub says.
            let waiting = match task.state {
                TaskState::Queued => Some("Waiting to start…"),
                TaskState::WaitingApproval => Some("Waiting for your approval (at the bottom of the chat)…"),
                TaskState::Limited => Some("The plan's limit was reached; it goes on by itself when the limit resets."),
                _ => None,
            };
            let mut line = crate::progress::Line::of(&m.events, waiting, crate::tasks_screen::duration(task)).told(phased.progress, false);
            if let (Some(crate::phases_view::Part::Phase { n, .. }), Some(phases)) = (phased.part(), phased.phases()) {
                let steps = line.steps.take();
                line.steps = Some([Some(format!("phase {n} of {phases}")), steps].into_iter().flatten().collect::<Vec<_>>().join(" · "));
            }
            crate::progress::show(ui, &line);
        }
        phased.card(ui, state, thumbs, &task.id, m.task.final_text.as_deref(), actions);
        // A phase's report lists its files and previews itself.
        if phased.part().is_none() {
            results(ui, state, thumbs, &made(files, m), actions);
        }
        if let Some(error) = &m.task.error
            && task.state != TaskState::Done
            && task.state != TaskState::Limited
            && !(task.state == TaskState::Cancelled && error == "cancelled")
        {
            ui.horizontal(|ui| {
                icons::show(ui, Icon::XCircle, 16.0, t.danger);
                ui.add(egui::Label::new(kit::text(format!("Error: {error}"), font::body(), t.danger)).wrap());
            });
        }
        activity(ui, m, busy(task.state));
        crate::generation_view::pictures(ui, state, thumbs, &m.events, actions);
        shots(ui, state, thumbs, m);
        if failed(task.state) && task.phase.is_none() && phased.part().is_none() {
            let session = task.session.clone().unwrap_or_default();
            let what = if task.state == TaskState::Cancelled { "Cancelled." } else { "This message failed." };
            ui.horizontal(|ui| {
                ui.label(kit::text(what, font::body(), t.muted));
                let hint = if can_retry {
                    "Sends this message again, with the same apps, agent and permission, as the next message of the session."
                } else {
                    "The agent is working on a message; wait for it or cancel it."
                };
                let button = ui.add_enabled(can_retry && !session.is_empty(), Button::secondary("↻ Retry").icon(Icon::Refresh).small());
                if button.on_hover_text(hint).on_disabled_hover_text(hint).clicked() {
                    let params = retry_request(&session, m);
                    if task.permission.is_dangerous() && state.defaults.confirm_dangerous {
                        state.sessions.confirm_retry = Some(params);
                        state.sessions.retry_dont_ask = false;
                    } else {
                        state.sessions.retrying = true;
                        state.sessions.message = None;
                        actions.push(Action::RetrySession(params));
                    }
                }
            });
        }
        footnote(ui, &m.task);
    });
}

/// What a message made, the best to look at first: its manifest's files (the daemon's
/// `sessions.results`), or, of a message without one, the files of the session's folder it
/// reported writing or names in its answer.
pub fn made<'a>(listing: &'a Listing, m: &SessionMessage) -> Vec<&'a FileEntry> {
    if let Some(files) = listing.made_by(&m.task.summary.id) {
        return files.iter().collect();
    }
    let written: Vec<&str> =
        m.events.iter().filter_map(|e| if let AgentEvent::FileWritten { path } = e { Some(path.as_str()) } else { None }).collect();
    let shown: Vec<&FileEntry> = listing.files.iter().filter(|f| written.iter().any(|w| Path::new(&f.path).ends_with(w))).collect();
    // The answer names its files (**logo.svg**) when the agent did not report writing them.
    match &m.task.final_text {
        Some(text) if shown.is_empty() => listing.files.iter().filter(|f| text.contains(&f.name)).collect(),
        _ => shown,
    }
}

/// The files a message made, in its answer: the pictures as thumbnails (a click enlarges one)
/// and the videos as cards (a click plays one), the sounds as rows with play and stop, the
/// others as chips (a click shows the file in the file manager); [`RESULTS_SHOWN`] at most, then
/// "+N more", which opens the session's files.
fn results(ui: &mut egui::Ui, state: &mut UiState, thumbs: &mut Thumbnails, made: &[&FileEntry], actions: &mut Vec<Action>) {
    use crate::files::FileKind;
    let shown = made.get(..RESULTS_SHOWN).unwrap_or(made);
    let rest = made.len() - shown.len();
    let seen = |f: &&FileEntry| f.is_picture() || f.kind == FileKind::Video;
    if shown.iter().any(seen) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(8.0);
            for f in shown.iter().copied().filter(seen) {
                if f.kind == FileKind::Video {
                    crate::media::video_card(ui, state, thumbs, f, actions);
                } else {
                    result_picture(ui, state, thumbs, f, actions);
                }
            }
        });
    }
    let heard = |f: &&FileEntry| f.kind == FileKind::Audio;
    if shown.iter().any(heard) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
            for f in shown.iter().copied().filter(heard) {
                crate::media::sound_row(ui, state, f, actions);
            }
        });
    }
    let others: Vec<&FileEntry> = shown.iter().copied().filter(|f| !seen(f) && !heard(f)).collect();
    if others.is_empty() && rest == 0 {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
        for f in others {
            let hint = format!("{} — show in {}", f.path, crate::platform::file_manager());
            let chip = file_chip(ui, &f.name, Some(Icon::Reveal)).on_hover_text(hint).on_hover_cursor(egui::CursorIcon::PointingHand);
            file_menu(&chip, state, f, actions);
            if chip.clicked() {
                actions.push(Action::Reveal(f.path.clone()));
            }
        }
        if rest > 0 {
            let more = ui.add(Button::ghost(format!("+{rest} more")).small()).on_hover_text("Shows every file of the session.");
            if more.clicked() {
                state.sessions.show_files(true);
            }
        }
    });
}

/// A picture a message made: the picture, its name under it. A click enlarges it.
fn result_picture(ui: &mut egui::Ui, state: &mut UiState, thumbs: &mut Thumbnails, f: &FileEntry, actions: &mut Vec<Action>) {
    let t = TOKENS;
    const CAPTION: f32 = 22.0;
    let (rect, response) = ui.allocate_exact_size(RESULT_SIZE + Vec2::new(0.0, CAPTION), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &f.name));
    let picture = Rect::from_min_size(rect.min, RESULT_SIZE);
    let failed = paint_preview(ui, thumbs, &f.path, RESULT_PIXELS, picture, response.hovered(), false);
    let name = one_line(ui, &f.name, font::small(), rect.width() - 4.0);
    let at = egui::pos2(rect.left() + 2.0, picture.bottom() + (CAPTION - name.size().y) / 2.0);
    ui.painter().galley(at, name, if response.hovered() { t.text } else { t.muted });
    let what = if failed { "cannot be previewed here" } else { "click to enlarge" };
    let response = response.on_hover_text(format!("{} · {} — {what}", f.rel(), size_text(f.size))).on_hover_cursor(egui::CursorIcon::PointingHand);
    file_menu(&response, state, f, actions);
    if response.clicked() {
        open_picture(state, &f.path);
    }
}

/// The thumbnail of `path` in `rect`, in a thin frame: cropped to fill it (`cover`: a small
/// tile, a screenshot) or whole (a result, which is looked at); a placeholder while it loads or
/// when it cannot be read. Returns whether it cannot be shown.
pub(crate) fn paint_preview(ui: &egui::Ui, thumbs: &mut Thumbnails, path: &str, pixels: usize, rect: Rect, hovered: bool, cover: bool) -> bool {
    let t = TOKENS;
    let radius = CornerRadius::same(RADIUS);
    ui.painter().rect(rect, radius, t.bg, Stroke::new(1.0, if hovered { t.accent } else { t.line }), egui::StrokeKind::Inside);
    match thumbs.preview(ui.ctx(), path, pixels) {
        Preview::Ready(texture) => {
            let inner = rect.shrink(1.0);
            let size = texture.size_vec2();
            if cover || size.x <= 0.0 || size.y <= 0.0 {
                let uv = crate::apps_screen::cover_uv(size, inner.size());
                egui::Image::new((texture.id(), inner.size())).uv(uv).corner_radius(CornerRadius::same(RADIUS - 1)).paint_at(ui, inner);
            } else {
                // Whole, as large as fits, in the middle.
                let scale = (inner.width() / size.x).min(inner.height() / size.y);
                let fitted = Rect::from_center_size(inner.center(), size * scale);
                let radius = if fitted.width() >= inner.width() - 1.0 && fitted.height() >= inner.height() - 1.0 { RADIUS - 1 } else { 2 };
                egui::Image::new((texture.id(), fitted.size())).corner_radius(CornerRadius::same(radius)).paint_at(ui, fitted);
            }
            false
        }
        Preview::Loading => {
            crate::thumbs::paint_placeholder(ui.painter(), rect, false);
            false
        }
        Preview::Failed => {
            crate::thumbs::paint_placeholder(ui.painter(), rect, true);
            true
        }
    }
}

/// Show the picture at `path` in the viewer, with the pictures beside it for its arrows.
pub(crate) fn open_picture(state: &mut UiState, path: &str) {
    crate::viewer::open_path(state, path);
}

/// A file as a chip: its tile, its name, an icon saying what a click does.
pub(crate) fn file_chip(ui: &mut egui::Ui, name: &str, trailing: Option<Icon>) -> egui::Response {
    let t = TOKENS;
    let room = (ui.available_width() - 80.0).max(120.0);
    let galley = one_line(ui, name, font::mono(), room.min(320.0));
    let tail = if trailing.is_some() { 22.0 } else { 0.0 };
    let (rect, response) = ui.allocate_exact_size(Vec2::new(6.0 + 20.0 + 8.0 + galley.size().x + tail + 10.0, 28.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let stroke = Stroke::new(1.0, if response.hovered() { t.line_strong } else { t.line });
        painter.rect(rect, CornerRadius::same(RADIUS), t.raised, stroke, egui::StrokeKind::Inside);
        let tile = Rect::from_min_size(egui::pos2(rect.left() + 6.0, rect.center().y - 10.0), Vec2::splat(20.0));
        kit::paint_file_tile(painter, tile, name, false);
        painter.galley(egui::pos2(tile.right() + 8.0, rect.center().y - galley.size().y / 2.0), galley, t.text);
        if let Some(icon) = trailing {
            icons::paint(painter, Rect::from_center_size(egui::pos2(rect.right() - 17.0, rect.center().y), Vec2::splat(14.0)), icon, t.faint, 1.6);
        }
    }
    response
}

/// What else can be done with a file, on a secondary click.
pub(crate) fn file_menu(response: &egui::Response, state: &mut UiState, f: &FileEntry, actions: &mut Vec<Action>) {
    response.context_menu(|ui| {
        ui.set_min_width(200.0);
        if ui.add(Button::ghost(crate::platform::in_file_manager("Show")).icon(Icon::Reveal).width(192.0)).clicked() {
            actions.push(Action::Reveal(f.path.clone()));
            ui.close();
        }
        if ui.add(Button::ghost("Transfer to…").icon(Icon::Swap).width(192.0)).clicked() {
            crate::transfer_screen::open_with_file(state, &f.path);
            ui.close();
        }
    });
}

/// What a message took, quietly: "Took … · tokens · turns", then its context.
fn footnote(ui: &mut egui::Ui, task: &TaskInfo) {
    let t = TOKENS;
    let Some(text) = crate::tasks_screen::spent_text(task) else { return };
    let hint = "What the agent CLI reported for this task. \"In\" includes the context read again from the cache (Claude). \
The tokens count against your subscription's limits; nothing is billed per token.";
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.label(kit::text(text, font::caption_regular(), t.faint)).on_hover_text(hint);
        if let Some(context) = crate::tasks_screen::context_text(task) {
            ui.label(kit::text(" · ", font::caption_regular(), t.faint));
            ui.label(kit::text(context, font::caption_regular(), t.faint))
                .on_hover_text("Context: what the agent read in its last step. Cache: the share of all it read that came from the prompt cache.");
        }
    });
}

/// A card that folds: a header row (chevron, an optional app tile, the title, something on the
/// right) and, open, its body. `default_open` until it is clicked.
fn folding_card(
    ui: &mut egui::Ui,
    id: egui::Id,
    default_open: bool,
    app: Option<CraftApp>,
    title: &str,
    right: Option<&str>,
    body: impl FnOnce(&mut egui::Ui),
) {
    let t = TOKENS;
    let mut folding = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, default_open);
    let open = folding.is_open();
    Frame::NONE.fill(t.raised).stroke(Stroke::new(1.0, t.line)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::symmetric(12, 0)).show(
        ui,
        |ui| {
            ui.set_width(ui.available_width());
            let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 38.0), Sense::click());
            response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::CollapsingHeader, true, title));
            let painter = ui.painter();
            let cy = rect.center().y;
            let chevron = if open { Icon::ChevronDown } else { Icon::ChevronRight };
            icons::paint(painter, Rect::from_center_size(egui::pos2(rect.left() + 7.0, cy), Vec2::splat(16.0)), chevron, t.muted, 1.6);
            let mut x = rect.left() + 24.0;
            if let Some(app) = app {
                kit::paint_app_tile(painter, Rect::from_min_size(egui::pos2(x, cy - 9.0), Vec2::splat(18.0)), app);
                x += 26.0;
            }
            let right_w = right.map_or(0.0, |r| painter.layout_no_wrap(r.to_owned(), font::small(), Color32::PLACEHOLDER).size().x + 24.0);
            let galley = one_line(ui, title, font::body_strong(), rect.right() - x - right_w - 8.0);
            let painter = ui.painter();
            painter.galley(egui::pos2(x, cy - galley.size().y / 2.0), galley, t.text);
            if let Some(right) = right {
                let g = painter.layout_no_wrap(right.to_owned(), font::small(), Color32::PLACEHOLDER);
                let gx = rect.right() - g.size().x;
                painter.galley(egui::pos2(gx, cy - g.size().y / 2.0), g, t.faint);
                icons::paint(painter, Rect::from_center_size(egui::pos2(gx - 12.0, cy), Vec2::splat(14.0)), Icon::Clock, t.faint, 1.6);
            }
            if response.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                folding.toggle(ui);
            }
            if folding.is_open() {
                ui.add_space(2.0);
                ui.spacing_mut().item_spacing.y = 4.0;
                body(ui);
                ui.add_space(10.0);
            }
        },
    );
    folding.store(ui.ctx());
}

/// What the agent of `m` did, folded in a card (open while it works): "Activity · 25 steps in
/// FigCraft · 1 min 15 s".
fn activity(ui: &mut egui::Ui, m: &SessionMessage, open: bool) {
    let t = TOKENS;
    let lines = crate::progress::lines(&m.events);
    if lines.is_empty() {
        return;
    }
    let used = apps_used(&m.events);
    let mut title = format!("Activity · {} {}", lines.len(), if lines.len() == 1 { "step" } else { "steps" });
    if !used.is_empty() {
        title.push_str(&format!(" in {}", used.iter().map(|a| a.display_name()).collect::<Vec<_>>().join(", ")));
    }
    let time = duration(&m.task.summary);
    let id = ui.make_persistent_id(("activity", m.task.summary.id.as_str()));
    folding_card(ui, id, open, used.first().copied(), &title, time.as_deref(), |ui| {
        // While it works, the last steps; all of them in Details.
        for line in lines.iter().skip(lines.len().saturating_sub(60)) {
            let text = match line {
                StreamLine::Say(s) => kit::text(s, font::small(), t.text),
                StreamLine::Tool(s) => kit::text(s, font::mono(), t.muted),
                StreamLine::Error(s) => kit::text(s, font::small(), t.danger),
            };
            ui.add(egui::Label::new(text).wrap());
        }
    });
}

/// The screenshots `m` took, larger on a click.
fn shots(ui: &mut egui::Ui, state: &mut UiState, thumbs: &mut Thumbnails, m: &SessionMessage) {
    let shots: Vec<&String> = m.events.iter().filter_map(|e| if let AgentEvent::Screenshot { path, .. } = e { Some(path) } else { None }).collect();
    if shots.is_empty() {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(8.0);
        for (i, path) in shots.iter().enumerate() {
            if shot(ui, thumbs, path) {
                crate::viewer::open(state, &shots, i);
            }
        }
    });
}

/// The session's header: the title (renamed in place) with Rename and the badges of the apps its
/// agents worked in; on the right the settings icon (the "Session settings" popover), "Files · N"
/// (the session's files, shown and hidden), Open folder and "More" (Rename, Cancel project,
/// Delete). In a narrow chat "Open folder" is its icon.
fn header(ui: &mut egui::Ui, state: &mut UiState, view: &SessionView, summary: &SessionSummary, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let working = view.working();
    let tight = ui.available_width() < 620.0;
    ui.horizontal(|ui| {
        ui.set_height(36.0);
        ui.spacing_mut().item_spacing.x = 8.0;
        match state.sessions.renaming.as_mut() {
            Some(title) => {
                let r = ui.add(
                    egui::TextEdit::singleline(title)
                        .id_salt("session-title")
                        .desired_width(320.0)
                        .font(font::subheading())
                        .margin(Margin::symmetric(8, 6)),
                );
                let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if (ui.add(Button::primary("Save").small()).clicked() || enter) && !title.trim().is_empty() {
                    actions.push(Action::RenameSession(summary.id.clone(), title.trim().to_owned()));
                    state.sessions.renaming = None;
                } else if ui.add(Button::ghost("Cancel").small()).clicked() {
                    state.sessions.renaming = None;
                }
            }
            None => {
                // The apps its agents worked in.
                let mut apps: Vec<CraftApp> = Vec::new();
                for app in summary.agents.iter().map(|a| a.app).chain(view.info.messages.iter().flat_map(|m| apps_used(&m.events))) {
                    if !apps.contains(&app) {
                        apps.push(app);
                    }
                }
                apps.truncate(8);
                // The title takes what the pencil, the apps' tiles and the buttons on the right
                // (the settings, "Files · N", Open folder or its icon, More) leave.
                let buttons = if tight { 232.0 } else { 322.0 };
                let room = (ui.available_width() - buttons - 48.0 - 24.0 * apps.len() as f32).max(80.0);
                let galley = one_line(ui, &summary.title, font::title(), room);
                let (rect, r) = ui.allocate_exact_size(galley.size(), Sense::hover());
                r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, &summary.title));
                ui.painter().galley(rect.min, galley, t.text);
                r.on_hover_text(&summary.title);
                if ui.add(IconButton::new(Icon::Pencil, "Rename").size(28.0)).clicked() {
                    state.sessions.renaming = Some(summary.title.clone());
                }
                ui.add_space(4.0);
                ui.spacing_mut().item_spacing.x = 4.0;
                for app in &apps {
                    let (rect, r) = ui.allocate_exact_size(Vec2::new(20.0, 18.0), Sense::hover());
                    kit::paint_app_tile(ui.painter(), rect, *app);
                    r.on_hover_text(app.display_name());
                }
            }
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            more_menu(ui, state, view, summary);
            let folder = if tight {
                ui.add(IconButton::new(Icon::Folder, "Open folder").secondary().size(32.0))
            } else {
                ui.add(Button::secondary("Open folder").icon(Icon::Folder))
            };
            if folder.on_hover_text(&summary.workdir).clicked() {
                actions.push(Action::OpenFolder(summary.workdir.clone()));
            }
            let shown = state.sessions.files_shown();
            let files = ui.add(
                Button::new(if shown { kit::Kind::Primary } else { kit::Kind::Secondary }, format!("Files · {}", view.files.count()))
                    .icon(Icon::Panel),
            );
            let hint = "What the agents made in this session and what else is in its folder: pictures as thumbnails, Transfer to… and the folder.";
            if files.on_hover_text(hint).clicked() {
                state.sessions.show_files(!shown);
            }
            settings_popover(ui, state, summary, working, actions);
        });
    });
}

/// "More": Rename, Cancel project (while the work in phases goes on), Delete.
fn more_menu(ui: &mut egui::Ui, state: &mut UiState, view: &SessionView, summary: &SessionSummary) {
    let more = ui.add(IconButton::new(Icon::More, "More").size(32.0));
    let working = view.working();
    egui::Popup::menu(&more).id(egui::Id::new(("session-more", summary.id.as_str()))).align(egui::RectAlign::BOTTOM_END).show(|ui| {
        ui.set_min_width(220.0);
        if ui.add(Button::ghost("Rename…").icon(Icon::Pencil).width(208.0)).clicked() {
            state.sessions.renaming = Some(summary.title.clone());
            ui.close();
        }
        if summary.project.as_deref().is_some_and(|p| p.state.is_open()) {
            let cancel = ui.add(Button::ghost("Cancel project…").icon(Icon::Stop).width(208.0)).on_hover_text(
                "Ends the work in phases (a phase still working is stopped); the files stay and the session takes other messages again.",
            );
            if cancel.clicked() {
                state.sessions.phases.confirm_cancel = true;
                ui.close();
            }
        }
        let delete = ui
            .add_enabled(!working, Button::danger("Delete…").icon(Icon::Trash).width(208.0))
            .on_hover_text("Takes the session off the list; its files stay.")
            .on_disabled_hover_text("Not while a message works.");
        if delete.clicked() {
            state.sessions.confirm_delete = true;
            ui.close();
        }
    });
}

/// The settings icon and its "Session settings" popover: the folder (copy, open), the agent mode,
/// the skills and the narrator (each opens its panel), and each app agent's context (a click shows
/// only its messages).
fn settings_popover(ui: &mut egui::Ui, state: &mut UiState, summary: &SessionSummary, working: bool, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let id = egui::Id::new(("session-settings", summary.id.as_str()));
    let open = egui::Popup::is_id_open(ui.ctx(), id);
    let button = ui.add(IconButton::new(Icon::Sliders, "Session settings").size(32.0).selected(open));
    egui::Popup::menu(&button).id(id).align(egui::RectAlign::BOTTOM_END).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        ui.set_width(380.0);
        ui.spacing_mut().item_spacing.y = 6.0;
        ui.horizontal(|ui| {
            ui.label(kit::text("Session settings", font::body_strong(), t.text));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add(IconButton::new(Icon::X, "Close").size(24.0)).clicked() {
                    ui.close();
                }
            });
        });
        ui.add_space(4.0);
        let row = |ui: &mut egui::Ui, label: &str, right: &mut dyn FnMut(&mut egui::Ui)| {
            ui.horizontal(|ui| {
                ui.set_height(28.0);
                ui.label(kit::text(label, font::small(), t.muted));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| right(ui));
            });
        };
        row(ui, "Folder", &mut |ui| {
            if ui.add(IconButton::new(Icon::Reveal, "Open the session's folder").size(24.0)).clicked() {
                actions.push(Action::OpenFolder(summary.workdir.clone()));
            }
            if ui.add(IconButton::new(Icon::Copy, "Copy the folder's path").size(24.0)).clicked() {
                ui.ctx().copy_text(summary.workdir.clone());
            }
            ui.label(kit::text(kit::short_name(&summary.workdir), font::mono(), t.text)).on_hover_text(&summary.workdir);
            icons::show(ui, Icon::Folder, 14.0, t.faint);
        });
        row(ui, "Agent mode", &mut |ui| {
            if let Some(mode) = mode_switch(ui, summary.mode, !working)
                && mode != summary.mode
            {
                actions.push(Action::SetSessionMode(summary.id.clone(), mode));
            }
        });
        let skills = state.sessions.skills.as_ref().map(|all| effective_skills(all, summary.skills.as_deref()).len());
        let narrator = narrator_label(state, summary.narrator.as_ref(), false);
        let mut open_skills = false;
        let mut open_narrator = false;
        row(ui, "Skills", &mut |ui| {
            let label = skills.map_or_else(|| "…".to_owned(), |n| if n == 1 { "1 skill".to_owned() } else { format!("{n} skills") });
            let link = ui.add(Chip::new(label).trailing(Icon::ChevronRight).height(26.0));
            open_skills = link
                .on_hover_text(
                    "How-tos the agent gets in the session's folder; it uses the one a message fits. A change counts from the next message.",
                )
                .clicked();
        });
        row(ui, "Narrator", &mut |ui| {
            let link = ui.add(Chip::new(narrator.trim_start_matches("Narrator · ")).trailing(Icon::ChevronRight).height(26.0));
            open_narrator =
                link.on_hover_text("The voice the agent uses for voice-overs in this session. A change counts from the next message.").clicked();
        });
        if open_skills {
            state.sessions.skills_open = true;
            state.sessions.skills_all = false;
            ui.close();
        }
        if open_narrator {
            state.sessions.narrator_open = true;
            if state.settings.narrator.status.is_none() {
                state.settings.narrator.dirty = Some(false);
            }
            ui.close();
        }
        if summary.mode == SessionMode::PerApp {
            ui.add_space(6.0);
            let limit = state.defaults.fresh_after_tokens;
            ui.horizontal(|ui| {
                kit::caption(ui, "Context per app");
                if limit > 0 {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(kit::text(format!("next message starts fresh above {}", short_tokens(limit)), font::caption_regular(), t.faint));
                    });
                }
            });
            lanes(ui, state, summary);
        }
    });
}

/// "Agent per app" | "One agent"; the one clicked, if any. Not while a message works.
fn mode_switch(ui: &mut egui::Ui, mode: SessionMode, enabled: bool) -> Option<SessionMode> {
    let hints = [
        "Agent per app: each app has its own agent and conversation; messages for several apps go through a coordinator, which plans the \
steps for the app agents and writes the answer.",
        "One agent: a single agent works in every app and keeps one conversation.",
    ];
    let why = (!enabled).then_some("Not while a message works.");
    // The default first.
    let options = [(SessionMode::PerApp, "Agent per app", why), (SessionMode::Single, "One agent", why)];
    ui.push_id("session-mode", |ui| crate::prompt_bar::segmented_hinted(ui, &options, mode, &hints)).inner
}

/// The agents of a session with an agent per app, one row each: the app's badge and name, its
/// messages, its last context ("159K context"), a spinner while it works. A click shows only that
/// agent's messages; another click shows all again.
fn lanes(ui: &mut egui::Ui, state: &mut UiState, summary: &SessionSummary) {
    let t = TOKENS;
    if summary.agents.is_empty() {
        ui.add(egui::Label::new(kit::text("No app agent has worked yet: each app's first message starts its agent.", font::small(), t.faint)).wrap());
        return;
    }
    ui.spacing_mut().item_spacing.y = 0.0;
    for lane in &summary.agents {
        let on = state.sessions.lane == Some(lane.app);
        let messages = if lane.messages == 1 { "1 message".to_owned() } else { format!("{} messages", lane.messages) };
        // Its name for a screen reader: the app, its messages and its last context.
        let text = match lane.context_tokens {
            Some(tokens) => format!("{} · {messages} · {} context", lane.app.display_name(), short_tokens(tokens)),
            None => format!("{} · {messages}", lane.app.display_name()),
        };
        let working = lane.state.is_some_and(busy);
        let state_text = lane.state.map_or("no message yet", |s| s.label());
        let hint = format!(
            "The {} agent ({}): its own conversation, {}. Click to show only its messages{}.",
            lane.app.display_name(),
            agent_name(lane.agent),
            state_text,
            if on { "; click again for all" } else { "" }
        );
        let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::click());
        response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, on, &text));
        let painter = ui.painter().clone();
        if on || response.hovered() {
            painter.rect_filled(rect, CornerRadius::same(6), if on { t.accent_soft } else { t.hover });
        }
        kit::paint_app_tile(&painter, Rect::from_min_size(egui::pos2(rect.left() + 2.0, rect.center().y - 8.0), Vec2::new(18.0, 16.0)), lane.app);
        let name = painter.layout_no_wrap(lane.app.display_name().to_owned(), font::small_strong(), t.text);
        let name_w = name.size().x;
        painter.galley(egui::pos2(rect.left() + 26.0, rect.center().y - name.size().y / 2.0), name, t.text);
        painter.text(egui::pos2(rect.left() + 34.0 + name_w, rect.center().y), Align2::LEFT_CENTER, messages, font::caption_regular(), t.faint);
        if working {
            let spin = Rect::from_center_size(egui::pos2(rect.right() - 52.0, rect.center().y), Vec2::splat(11.0));
            ui.put(spin, egui::Spinner::new().size(11.0).color(t.accent_text));
            painter.text(rect.right_center() - Vec2::new(4.0, 0.0), Align2::RIGHT_CENTER, "working", font::caption_regular(), t.accent_text);
        } else if let Some(tokens) = lane.context_tokens {
            painter.text(
                rect.right_center() - Vec2::new(4.0, 0.0),
                Align2::RIGHT_CENTER,
                format!("{} context", short_tokens(tokens)),
                font::caption_regular(),
                t.muted,
            );
        }
        if response.on_hover_text(hint).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            state.sessions.lane = if on { None } else { Some(lane.app) };
        }
    }
}

/// A message a crew did, as one: the user's text, the plan with each step's state (its activity
/// and screenshots folded under it, what it took), the answer, and what the whole message took.
#[allow(clippy::too_many_arguments)]
fn crew_message(
    ui: &mut egui::Ui,
    state: &mut UiState,
    crew: &Crew<'_>,
    files: &Listing,
    thumbs: &mut Thumbnails,
    markdown: &mut CommonMarkCache,
    answerable: bool,
    phased: &Phased<'_>,
    actions: &mut Vec<Action>,
) {
    let t = TOKENS;
    let Some(first) = crew.first() else { return };
    let task = &first.task.summary;
    let shown_state = crew.state();
    phased.bubble(ui, &first.task.prompt, task.created_at);
    template_tag(ui, state, task.template.as_deref());
    let plan = crew.plan();
    let label = task.agent.map(|agent| crate::state::agent_label(agent, first.task.model.as_deref(), first.task.effort.as_deref()));
    let apps: Vec<&str> = plan.iter().filter_map(|s| s.app).fold(Vec::new(), |mut v, a| {
        if !v.contains(&a.display_name()) {
            v.push(a.display_name());
        }
        v
    });
    let role = if apps.is_empty() { "· coordinator".to_owned() } else { format!("· coordinator of {}", apps.join(", ")) };
    let cancel = crew.open().then_some("Stops the whole message, after asking: the plan, every step, the answer.");
    answer_header(ui, state, task, label, Some(role), shown_state, cancel);
    let planning = crew.coordinators.last().is_some_and(|c| busy(c.task.summary.state));
    // The plan: a card per step, across the column (after the FigCraft design).
    if crew.questions().is_none() && crew.talk().is_none() && !plan.is_empty() {
        plan_cards(ui, state, thumbs, crew, &plan, task.id.as_str());
    }
    answer_card(ui, |ui| {
        if let Some((asked, quiz)) = crew.questions() {
            // It asked before planning: the questions instead of the plan.
            let text = asked.task.final_text.as_deref().unwrap_or_default();
            let said = craftcrew_proto::questions::without_block(text);
            if !said.is_empty() {
                ui.push_id(("answer", task.id.as_str()), |ui| CommonMarkViewer::new().show(ui, markdown, &said));
            }
            crate::quiz::show(ui, state, &asked.task.summary.id, &quiz, answerable, actions);
        } else if let Some(said) = crew.talk() {
            // It answered the user itself: its words, and "shall I start?" when it offered to.
            let text = said.task.final_text.as_deref().unwrap_or_default();
            let words = craftcrew_proto::proposal::without_block(text);
            if !words.is_empty() {
                ui.push_id(("answer", task.id.as_str()), |ui| CommonMarkViewer::new().show(ui, markdown, &words));
            }
            if let Some(proposal) = craftcrew_proto::proposal::parse(text) {
                crate::proposal_card::show(ui, state, &said.task.summary.id, &proposal, answerable, actions);
            }
        } else if plan.is_empty() {
            // It may answer in words or plan the steps: both start here.
            let limited = crew.coordinators.last().is_some_and(|c| c.task.summary.state == TaskState::Limited);
            let text = match (planning, limited) {
                (_, true) => "The plan's limit was reached; it goes on by itself when the limit resets.",
                (true, false) => "Reading your message…",
                (false, false) => "No plan.",
            };
            ui.horizontal(|ui| {
                if planning && !limited {
                    ui.add(egui::Spinner::new().size(14.0).color(t.accent_text));
                }
                ui.label(kit::text(text, font::body(), t.muted));
            });
        }
        // The answer; while something of the message works, how far it is. A step that runs
        // again after the answer (resumed, continued) makes the message open once more: the
        // answer under the line is then the earlier one.
        let answer = crew.merge.and_then(|m| m.task.final_text.as_deref());
        let working = crew.open() && !planning;
        if working {
            crate::progress::show(ui, &crew_line(crew, &plan).told(phased.progress, true));
        }
        if let Some(text) = answer {
            if working {
                ui.label(kit::text(EARLIER_ANSWER, font::small(), t.muted));
            }
            let said = phased.prose(text);
            ui.push_id(("answer", task.id.as_str()), |ui| CommonMarkViewer::new().show(ui, markdown, &said));
        }
        // Why it ended without an answer: its plan or its answer failed, or it was cancelled.
        let ended = crew.merge.or(crew.coordinators.last().copied());
        if !crew.open()
            && let Some(last) = ended
            && last.task.summary.state != TaskState::Done
        {
            let cancelled = last.task.summary.state == TaskState::Cancelled;
            if let Some(error) = last.task.error.as_deref().filter(|e| !(cancelled && *e == "cancelled")) {
                ui.add(egui::Label::new(kit::text(format!("Error: {error}"), font::body(), t.danger)).wrap());
            }
            // Sent again as it was sent: the same apps, permission and template.
            if phased.part().is_none() && task.phase.is_none() {
                let can_retry = !state.sessions.phases.working && !state.sessions.retrying && state.connection.shows_content();
                let session = task.session.clone().unwrap_or_default();
                ui.horizontal(|ui| {
                    ui.label(kit::text(if cancelled { "Cancelled." } else { "This message failed." }, font::body(), t.muted));
                    let hint = "Sends this message again, with the apps, permission and template it was sent with.";
                    let button = ui.add_enabled(can_retry && !session.is_empty(), Button::secondary("↻ Retry").icon(Icon::Refresh).small());
                    if button.on_hover_text(hint).clicked() {
                        state.sessions.retrying = true;
                        state.sessions.message = None;
                        actions.push(Action::RetrySession(retry_request(&session, first)));
                    }
                });
            }
        }
        // The pictures the crew's agents generated.
        for m in crew.steps.iter().chain(crew.merge.iter()) {
            crate::generation_view::pictures(ui, state, thumbs, &m.events, actions);
        }
        // A phase done by a crew: its report, from the answer.
        if phased.part().is_some() && !crew.open() {
            phased.card(ui, state, thumbs, &task.id, answer, actions);
        }
        // What the whole message made (its steps' files are one manifest).
        if phased.part().is_none()
            && let Some(made) = files.made_by(&task.id)
        {
            results(ui, state, thumbs, &made.iter().collect::<Vec<_>>(), actions);
        }
        if let Some(text) = crew_spent_text(crew) {
            ui.label(kit::text(text, font::caption_regular(), t.faint))
                .on_hover_text("The plan, every step and the answer together, as the agent CLI reported them; nothing is billed per token.");
        }
    });
}

/// Above a crew's answer while a step of it works again.
pub const EARLIER_ANSWER: &str = "A step is working again, so a new answer follows. The answer so far:";

/// The line of a crew's message while its steps run or its answer is written: the step that works
/// now (its app, and what it does or how far its followed job is), how many steps are done, how
/// long the whole message has run.
pub fn crew_line(crew: &Crew<'_>, plan: &[PlanStep]) -> crate::progress::Line {
    let done = plan.iter().filter(|step| step_state(crew.step(&step.id)) == "done").count();
    let started = crew.tasks().iter().filter_map(|m| m.task.summary.started_at).min();
    let elapsed = started.map(|at| crate::task_detail::duration_text(now_ms() - at));
    let steps = (!plan.is_empty()).then(|| format!("{done} of {} steps done", plan.len()));
    // The answer is being written, or a step works: the oldest one that does.
    let running =
        crew.merge.filter(|m| busy(m.task.summary.state)).or_else(|| crew.steps.iter().copied().find(|m| m.task.summary.state == TaskState::Running));
    let Some(m) = running else {
        let doing = if crew.merge.is_some() { "Writing the answer…" } else { "The app agents are working on the steps…" };
        return crate::progress::Line { doing: doing.to_owned(), steps, elapsed, fraction: None, working: true, parts: Vec::new() };
    };
    let own = crate::progress::Line::of(&m.events, None, None);
    let doing = if crew.merge.is_some_and(|merge| std::ptr::eq(merge, m)) {
        "Writing the answer…".to_owned()
    } else {
        // A followed job names its app itself ("FilmCraft: file.exportMedia 42% …").
        match (m.task.summary.apps.first(), crate::progress::job(&m.events)) {
            (_, Some(job)) => job.text,
            (Some(app), None) => format!("{}: {}", app.display_name(), own.doing),
            (None, None) => own.doing.clone(),
        }
    };
    crate::progress::Line { doing, steps, elapsed, fraction: own.fraction, working: true, parts: Vec::new() }
}

/// The crew's plan: "⌄ Plan · 3 steps … 2 of 3 done", then a card per step (folded with the
/// header).
fn plan_cards(ui: &mut egui::Ui, state: &mut UiState, thumbs: &mut Thumbnails, crew: &Crew<'_>, plan: &[PlanStep], key: &str) {
    let t = TOKENS;
    let id = ui.make_persistent_id(("plan", key));
    let mut folding = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, true);
    let done = plan.iter().filter(|step| step_state(crew.step(&step.id)) == "done").count();
    let title = format!("Plan · {} {}", plan.len(), if plan.len() == 1 { "step" } else { "steps" });
    ui.add_space(6.0);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::CollapsingHeader, true, &title));
    let painter = ui.painter();
    let chevron = if folding.is_open() { Icon::ChevronDown } else { Icon::ChevronRight };
    icons::paint(painter, Rect::from_center_size(egui::pos2(rect.left() + 7.0, rect.center().y), Vec2::splat(14.0)), chevron, t.muted, 1.6);
    let plan_word = painter.layout_no_wrap("Plan".to_owned(), font::body_strong(), t.text);
    let w = plan_word.size().x;
    painter.galley(egui::pos2(rect.left() + 22.0, rect.center().y - plan_word.size().y / 2.0), plan_word, t.text);
    let steps = if plan.len() == 1 { "1 step".to_owned() } else { format!("{} steps", plan.len()) };
    painter.text(egui::pos2(rect.left() + 30.0 + w, rect.center().y), Align2::LEFT_CENTER, steps, font::small(), t.faint);
    painter.text(rect.right_center(), Align2::RIGHT_CENTER, format!("{done} of {} done", plan.len()), font::small(), t.faint);
    if response.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        folding.toggle(ui);
    }
    if folding.is_open() {
        ui.add_space(2.0);
        for step in plan {
            plan_step(ui, state, thumbs, crew, step);
        }
    }
    folding.store(ui.ctx());
    ui.add_space(6.0);
}

/// One step of a crew's plan as a card: its state's mark, its id, its app, what it is to do on one
/// line, how long it took and a chevron. Open (a click), what its agent did, its screenshots and
/// what it took ("Run stats"). The step that works has the accent's border.
fn plan_step(ui: &mut egui::Ui, state: &mut UiState, thumbs: &mut Thumbnails, crew: &Crew<'_>, step: &PlanStep) {
    let t = TOKENS;
    let task = crew.step(&step.id);
    let what = step_state(task);
    let running = what == "running";
    let key = task.map_or_else(|| format!("step-{}", step.id), |m| m.task.summary.id.clone());
    let id = ui.make_persistent_id(("step-card", key.as_str()));
    let mut folding = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, false);
    let open = folding.is_open();
    let stroke = if running { mix(t.accent, t.bg, 0.8) } else { t.line_strong };
    let frame =
        Frame::NONE.fill(t.panel).stroke(Stroke::new(1.0, stroke)).corner_radius(CornerRadius::same(12)).inner_margin(Margin::symmetric(16, 12));
    frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 44.0), Sense::click());
        let title = format!("{} · {what}", step.id);
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::CollapsingHeader, true, &title));
        let painter = ui.painter().clone();
        // The state's mark.
        let c = egui::pos2(rect.left() + 12.0, rect.center().y);
        match what {
            "done" => {
                painter.circle_filled(c, 12.0, t.ok_soft);
                icons::paint(&painter, Rect::from_center_size(c, Vec2::splat(12.0)), Icon::Check, t.ok, 2.0);
            }
            "running" => {
                painter.circle_filled(c, 12.0, t.accent_soft);
                ui.put(Rect::from_center_size(c, Vec2::splat(14.0)), egui::Spinner::new().size(14.0).color(t.accent_text));
            }
            "failed" => {
                painter.circle_filled(c, 12.0, t.danger_soft);
                icons::paint(&painter, Rect::from_center_size(c, Vec2::splat(12.0)), Icon::X, t.danger, 2.0);
            }
            "skipped" | "cancelled" => {
                painter.circle_filled(c, 12.0, t.warn_soft);
                icons::paint(&painter, Rect::from_center_size(c, Vec2::splat(12.0)), Icon::SlashCircle, t.warn, 1.8);
            }
            _ => {
                painter.circle_stroke(c, 11.0, Stroke::new(1.2, t.line_strong));
                icons::paint(&painter, Rect::from_center_size(c, Vec2::splat(12.0)), Icon::Clock, t.faint, 1.6);
            }
        }
        // The id, the app, the line; the time and the chevron on the right.
        let time = task.and_then(|m| duration(&m.task.summary));
        let right_w = time.as_deref().map_or(0.0, |x| painter.layout_no_wrap(x.to_owned(), font::small(), Color32::PLACEHOLDER).size().x) + 36.0;
        let x0 = rect.left() + 36.0;
        let id_g = painter.layout_no_wrap(step.id.clone(), font::body_strong(), t.text);
        let id_w = id_g.size().x;
        painter.galley(egui::pos2(x0, rect.top() + 2.0), id_g, t.text);
        if let Some(app) = step.app {
            let ax = x0 + id_w + 10.0;
            kit::paint_app_tile(&painter, Rect::from_min_size(egui::pos2(ax, rect.top() + 3.0), Vec2::new(18.0, 16.0)), app);
            painter.text(egui::pos2(ax + 24.0, rect.top() + 11.0), Align2::LEFT_CENTER, app.display_name(), font::small(), t.muted);
        }
        let line = one_line(ui, &crate::tasks_screen::first_line(&step.prompt, 400), font::body(), rect.width() - 36.0 - right_w);
        painter.galley(egui::pos2(x0, rect.bottom() - line.size().y - 1.0), line, t.muted);
        if let Some(time) = &time {
            painter.text(rect.right_center() - Vec2::new(28.0, 0.0), Align2::RIGHT_CENTER, time, font::small(), t.faint);
        }
        let chevron = if open { Icon::ChevronDown } else { Icon::ChevronRight };
        icons::paint(&painter, Rect::from_center_size(rect.right_center() - Vec2::new(8.0, 0.0), Vec2::splat(14.0)), chevron, t.muted, 1.6);
        if response.on_hover_text(&step.prompt).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            folding.toggle(ui);
        }
        let Some(m) = task else { return };
        if let Some(error) = &m.task.error
            && m.task.summary.state != TaskState::Done
        {
            ui.add_space(6.0);
            ui.add(egui::Label::new(kit::text(error, font::small(), if what == "skipped" { t.muted } else { t.danger_text })).wrap());
        }
        if folding.is_open() {
            ui.add_space(10.0);
            let (line, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
            ui.painter().rect_filled(line, CornerRadius::ZERO, t.line);
            ui.add_space(10.0);
            ui.spacing_mut().item_spacing.y = 10.0;
            activity(ui, m, false);
            let shots_count = m.events.iter().filter(|e| matches!(e, AgentEvent::Screenshot { .. })).count();
            if shots_count > 0 {
                ui.label(kit::text(format!("Screenshots · {shots_count}"), font::small_strong(), t.text));
                shots(ui, state, thumbs, m);
            }
            run_stats(ui, &m.task);
        }
    });
    folding.store(ui.ctx());
}

/// "Run stats" as short chips: the time, the tokens (in · out), the turns, the context, the cache.
fn run_stats(ui: &mut egui::Ui, task: &TaskInfo) {
    let t = TOKENS;
    let Ok(u) = serde_json::from_value::<craftcrew_proto::ipc::TaskUsage>(task.usage.clone().unwrap_or(Value::Null)) else { return };
    let mut chips: Vec<String> = Vec::new();
    if let Some(time) = duration(&task.summary) {
        chips.push(time);
    }
    if let (Some(i), Some(o)) = (u.input_tokens, u.output_tokens) {
        chips.push(format!("{} tokens", short_tokens(i.saturating_add(o))));
        chips.push(format!("{} in · {} out", short_tokens(i), short_tokens(o)));
    }
    if let Some(turns) = u.turns {
        chips.push(if turns == 1 { "1 turn".to_owned() } else { format!("{turns} turns") });
    }
    if let Some(context) = crate::tasks_screen::context_text(task) {
        chips.extend(context.split(" · ").map(str::to_owned));
    }
    if chips.is_empty() {
        return;
    }
    ui.label(kit::text("Run stats", font::caption(), t.faint));
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(6.0);
        for chip in chips {
            Frame::NONE.fill(t.raised).corner_radius(CornerRadius::same(6)).inner_margin(Margin::symmetric(8, 4)).show(ui, |ui| {
                ui.label(kit::text(chip, font::small(), t.muted));
            });
        }
    })
    .response
    .on_hover_text("What the agent CLI reported for this step; nothing is billed per token.");
}

pub(crate) fn shot(ui: &mut egui::Ui, thumbs: &mut Thumbnails, path: &str) -> bool {
    let (rect, response) = ui.allocate_exact_size(SHOT_SIZE, Sense::click());
    let name = Path::new(path).file_name().and_then(|n| n.to_str()).unwrap_or(path).to_owned();
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &name));
    let failed = paint_preview(ui, thumbs, path, crate::thumbs::MAX_WIDTH, rect, response.hovered(), true);
    let hint = if failed { format!("{name} — cannot be previewed here") } else { format!("{name} — click to enlarge") };
    response.on_hover_text(hint).clicked()
}

/// The files of the session's folder (on the right, or over the chat on a small window): the
/// results' folders first; a picture as its thumbnail, any other file as a tile by type; the
/// name cut in the middle, its folder and size; "Transfer to…" and "Show in Finder" on hover;
/// "Open folder in Finder" at the bottom. Only the rows in sight are drawn (and their pictures
/// read), however many files there are.
fn files(
    ui: &mut egui::Ui,
    listing: &Listing,
    workdir: &str,
    reading: bool,
    state: &mut UiState,
    thumbs: &mut Thumbnails,
    actions: &mut Vec<Action>,
) {
    let t = TOKENS;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        ui.label(kit::text("Files", font::heading(), t.text));
        kit::count_pill(ui, listing.count(), false);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.add(IconButton::new(Icon::X, "Hide files").size(28.0)).clicked() {
                state.sessions.show_files(false);
            }
            if ui.add(IconButton::new(Icon::Reveal, "Open the session's folder").size(28.0)).clicked() {
                actions.push(Action::OpenFolder(workdir.to_owned()));
            }
        });
    });
    if listing.more > 0 {
        ui.label(kit::text(format!("The first {} are listed; the folder has them all.", listing.files.len()), font::caption_regular(), t.faint));
    }
    ui.add_space(10.0);
    egui::Panel::bottom(egui::Id::new("session-files-bottom"))
        .resizable(false)
        .show_separator_line(false)
        .frame(Frame::NONE.inner_margin(Margin { left: 0, right: 0, top: 8, bottom: 0 }))
        .show(ui, |ui| {
            if ui
                .add(Button::secondary(crate::platform::in_file_manager("Open folder")).icon(Icon::Folder).width(ui.available_width()))
                .on_hover_text(workdir)
                .clicked()
            {
                actions.push(Action::OpenFolder(workdir.to_owned()));
            }
        });
    if listing.files.is_empty() {
        if reading {
            ui.horizontal(|ui| {
                ui.add(egui::Spinner::new().size(14.0));
                ui.label(kit::text("Reading the folder…", font::body(), t.muted));
            });
        } else {
            kit::empty_state(ui, Icon::Folder, "No files yet", "What the agent makes in this session is saved here.");
        }
        return;
    }
    ui.spacing_mut().item_spacing.y = 2.0;
    egui::ScrollArea::vertical().id_salt(("session-files", workdir)).auto_shrink([false, false]).show_rows(
        ui,
        FILE_ROW,
        listing.files.len(),
        |ui, rows| {
            for f in listing.files.get(rows).unwrap_or_default() {
                file_row(ui, f, state, thumbs, actions);
            }
        },
    );
}

/// One file of the session: its picture or its tile, its name cut in the middle, its folder and
/// size; its actions on hover.
fn file_row(ui: &mut egui::Ui, f: &FileEntry, state: &mut UiState, thumbs: &mut Thumbnails, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), FILE_ROW), Sense::hover());
    let hovered = ui.rect_contains_pointer(rect);
    if hovered {
        ui.painter().rect_filled(rect, CornerRadius::same(RADIUS), t.raised);
    }
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(Vec2::new(8.0, 0.0))).layout(Layout::left_to_right(Align::Center)));
    child.spacing_mut().item_spacing.x = 10.0;
    if f.is_picture() {
        let (tile, r) = child.allocate_exact_size(Vec2::splat(32.0), Sense::click());
        r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("Enlarge {}", f.name)));
        paint_preview(&child, thumbs, &f.path, ROW_PIXELS, tile, r.hovered(), true);
        if r.on_hover_text("Click to enlarge").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            open_picture(state, &f.path);
        }
    } else if f.kind == crate::files::FileKind::Video {
        crate::media::video_tile(&mut child, state, thumbs, f, 32.0, actions);
    } else if f.kind == crate::files::FileKind::Audio {
        let (tile, _) = child.allocate_exact_size(Vec2::splat(32.0), Sense::hover());
        let mut at = child.new_child(egui::UiBuilder::new().max_rect(tile.shrink(2.0)).layout(Layout::left_to_right(Align::Center)));
        crate::media::sound_button(&mut at, state, f, 28.0, actions);
    } else {
        let (tile, _) = child.allocate_exact_size(Vec2::splat(32.0), Sense::hover());
        kit::paint_file_tile(child.painter(), tile.shrink(2.0), &f.name, false);
    }
    let actions_w = if hovered { 64.0 } else { 0.0 };
    let room = (child.available_width() - actions_w).max(40.0);
    // The name cut in the middle, to the characters that fit.
    let chars = ((room / 7.2).floor() as usize).max(8);
    let name = kit::middle_truncate(&f.name, chars);
    let length = crate::media::length_of(state, f);
    child.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.set_width(room);
        ui.label(kit::text(name, font::body(), t.text)).on_hover_text(&f.path);
        // A video's and a sound's length before its size.
        let size = match length.as_deref() {
            Some(length) => format!("{length} · {}", size_text(f.size)),
            None => size_text(f.size),
        };
        let sub = if f.folder.is_empty() {
            size
        } else {
            format!("{} · {size}", kit::middle_truncate(&f.folder, chars.saturating_sub(size.len() + 3).max(6)))
        };
        ui.label(kit::text(sub, font::caption_regular(), t.faint));
    });
    if hovered {
        child.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            if ui.add(IconButton::new(Icon::Reveal, crate::platform::in_file_manager("Show")).size(28.0)).clicked() {
                actions.push(Action::Reveal(f.path.clone()));
            }
            if ui.add(IconButton::new(Icon::Swap, "Transfer to…").size(28.0)).clicked() {
                crate::transfer_screen::open_with_file(state, &f.path);
            }
        });
    }
}

fn confirm_delete(ctx: &egui::Context, state: &mut UiState, actions: &mut Vec<Action>) {
    if !state.sessions.confirm_delete {
        return;
    }
    let Some(view) = state.sessions.view.as_ref() else {
        state.sessions.confirm_delete = false;
        return;
    };
    let t = TOKENS;
    let (id, title, folder, count) =
        (view.id().to_owned(), view.info.summary.title.clone(), view.info.summary.workdir.clone(), view.info.messages.len());
    let (mut close, mut go) = (false, false);
    let response = egui::Modal::new(egui::Id::new("craftcrew-delete-session"))
        .frame(Frame::NONE.fill(t.panel).stroke(Stroke::new(1.0, t.line_strong)).corner_radius(CornerRadius::same(14)).inner_margin(Margin::same(20)))
        .show(ctx, |ui| {
            ui.set_max_width(460.0);
            ui.spacing_mut().item_spacing.y = 10.0;
            ui.label(kit::text(format!("Delete \"{title}\"?"), font::heading(), t.text));
            ui.add(egui::Label::new(kit::text(
                format!("The session leaves the list. Its {count} messages stay in Tasks, and its files stay in {folder}; nothing is deleted from disk."),
                font::body(),
                t.muted,
            )).wrap());
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui.add(Button::danger("Delete session").icon(Icon::Trash)).clicked() {
                    go = true;
                }
                if ui.add(Button::secondary("Cancel")).clicked() {
                    close = true;
                }
            });
        });
    if go {
        actions.push(Action::DeleteSession(id));
        state.sessions.confirm_delete = false;
    } else if close || response.should_close() {
        state.sessions.confirm_delete = false;
    }
}

/// "Run without asking anything?" before a dangerous message is sent again.
fn confirm_retry(ctx: &egui::Context, state: &mut UiState, actions: &mut Vec<Action>) {
    if state.sessions.confirm_retry.is_none() {
        return;
    }
    match crate::prompt_bar::ask_dangerous(ctx, "craftcrew-confirm-retry", &mut state.sessions.retry_dont_ask, "Retry without asking") {
        Some(true) => {
            if state.sessions.retry_dont_ask {
                state.defaults.confirm_dangerous = false;
                actions.push(Action::SetConfig("confirm_dangerous".into(), "false".into()));
            }
            if let Some(params) = state.sessions.confirm_retry.take() {
                state.sessions.retrying = true;
                state.sessions.message = None;
                actions.push(Action::RetrySession(params));
            }
        }
        Some(false) => state.sessions.confirm_retry = None,
        None => {}
    }
}

/// The skills the agent gets: the chosen ones, or those on by default.
pub fn effective_skills(all: &[SkillInfo], chosen: Option<&[String]>) -> Vec<String> {
    match chosen {
        Some(names) => all.iter().filter(|s| names.contains(&s.name)).map(|s| s.name.clone()).collect(),
        None => all.iter().filter(|s| s.enabled).map(|s| s.name.clone()).collect(),
    }
}

/// "Skills · N": shows or hides the choices.
fn skills_button(ui: &mut egui::Ui, state: &mut UiState, chosen: Option<&[String]>) {
    let Some(all) = state.sessions.skills.as_ref() else { return };
    let count = effective_skills(all, chosen).len();
    let label = format!("Skills · {count}");
    let hint = "How-tos the agent gets in the session's folder; it uses the one a message fits. A change counts from the next message.";
    let chip = Chip::new(label).selected(state.sessions.skills_open).height(30.0);
    if ui.add(chip).on_hover_text(hint).clicked() {
        state.sessions.skills_open = !state.sessions.skills_open;
        state.sessions.skills_all = false;
    }
}

/// What the Narrator button says: the session's narrator, or "default"; shorter when narrow.
pub fn narrator_label(state: &UiState, chosen: Option<&Narrator>, narrow: bool) -> String {
    let n = &state.settings.narrator;
    match chosen {
        None => "Narrator · default".to_owned(),
        Some(narrator) if narrow => match &narrator.voice {
            Some(voice) => format!("Narrator · {}", crate::voice_picker::voice_name(n, narrator.provider, voice)),
            None => format!("Narrator · {}", narrator.provider.display_name()),
        },
        Some(narrator) => format!("Narrator · {}", crate::voice_picker::describe(n, narrator)),
    }
}

/// "Narrator · Edge · Vesna": shows or hides the choices (loading the voices the first time).
fn narrator_button(ui: &mut egui::Ui, state: &mut UiState, chosen: Option<&Narrator>) {
    let label = narrator_label(state, chosen, ui.available_width() < 300.0);
    let hint = "The voice the agent uses for voice-overs in this session. A change counts from the next message.";
    let open = state.sessions.narrator_open;
    let chip = Chip::new(label).selected(open).height(30.0);
    if ui.add(chip).on_hover_text(hint).clicked() {
        state.sessions.narrator_open = !state.sessions.narrator_open;
        // The voices are asked for once, when they are first needed (Settings shares them).
        if state.sessions.narrator_open && state.settings.narrator.status.is_none() {
            state.settings.narrator.dirty = Some(false);
        }
    }
}

/// The session's narrator: the default, or a provider with its language and voice; a preview.
/// `Some(choice)` when it changed (`None` in it: the settings' narrator).
fn narrator_panel(ui: &mut egui::Ui, state: &mut UiState, chosen: Option<&Narrator>, actions: &mut Vec<Action>) -> Option<Option<Narrator>> {
    use crate::voice_picker::{default_narrator, describe, language_items, pick_sized, voice_items};
    let t = TOKENS;
    let n = &mut state.settings.narrator;
    let mut changed = None;
    kit::inset().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 8.0;
        let default = default_narrator(n);
        let default_text = default.as_ref().map_or_else(|| "from the settings".to_owned(), |d| describe(n, d));
        let mut use_default = chosen.is_none();
        if kit::checkbox(ui, &mut use_default, &format!("Use the default ({default_text})")).changed() {
            changed = Some(if use_default { None } else { Some(default.clone().unwrap_or_default()) });
        }
        if n.status.is_none() {
            ui.label(kit::text("Loading the voices…", font::small(), t.muted));
        }
        let Some(current) = changed.clone().flatten().or_else(|| chosen.cloned()) else { return };
        let key_set = n.status.as_ref().is_some_and(|s| s.elevenlabs.key_set);
        ui.horizontal(|ui| {
            ui.label(kit::text("Provider", font::body(), t.muted));
            let options = [
                (TtsProvider::Edge, "Edge TTS", None),
                (TtsProvider::ElevenLabs, "ElevenLabs", (!key_set).then_some("ElevenLabs has no key: add it in Settings › Narrator.")),
            ];
            if let Some(provider) = ui.push_id("session-narrator-provider", |ui| crate::prompt_bar::segmented(ui, &options, current.provider)).inner {
                changed = Some(Some(Narrator { provider, voice: None, language: None }));
            }
            if !key_set {
                ui.label(kit::text("ElevenLabs needs a key (Settings › Narrator)", font::small(), t.faint));
            }
        });
        let provider = current.provider;
        let language = current.language.clone().unwrap_or_default();
        egui::Grid::new("session-narrator").num_columns(2).spacing([16.0, 8.0]).show(ui, |ui| {
            ui.label(kit::text("Language", font::body(), t.muted));
            let items = language_items(n, provider, provider == TtsProvider::ElevenLabs);
            if let Some(code) = pick_sized(ui, &mut n.filters, "session-narrator-language", &language, &items, 280.0) {
                let language = Some(code.clone()).filter(|c| !c.is_empty());
                // A voice of the new language, unless the chosen one speaks it.
                let keeps = current.voice.as_ref().is_some_and(|v| n.voices_for(provider, language.as_deref()).iter().any(|x| x.id == *v));
                let voice = if keeps { current.voice.clone() } else { n.voices_for(provider, language.as_deref()).first().map(|v| v.id.clone()) };
                changed = Some(Some(Narrator { provider, voice, language }));
            }
            ui.end_row();
            ui.label(kit::text("Voice", font::body(), t.muted));
            let items = voice_items(n, provider, Some(&language));
            let voice = current.voice.clone().unwrap_or_default();
            if let Some(id) = pick_sized(ui, &mut n.filters, "session-narrator-voice", &voice, &items, 280.0) {
                changed = Some(Some(Narrator { voice: Some(id), ..current.clone() }));
            }
            ui.end_row();
        });
        ui.horizontal(|ui| {
            // Without a voice of its own the provider's default one is heard.
            let voice = current.voice.clone().or_else(|| {
                let status = n.status.as_ref()?;
                match provider {
                    TtsProvider::Edge => Some(status.edge.voice.clone()),
                    TtsProvider::ElevenLabs => status.elevenlabs.voice.clone(),
                }
            });
            let hover = match provider {
                TtsProvider::Edge => "Hear the voice say a short sentence.",
                TtsProvider::ElevenLabs => "Hear the voice's own sample (no characters spent).",
            };
            let preview = ui.add_enabled(voice.is_some(), Button::secondary("▶ Preview").icon(Icon::Play).small()).on_hover_text(hover);
            if preview.clicked()
                && let Some(voice) = voice
            {
                actions.push(Action::Tts(TtsCall::Preview { provider, voice, language: current.language.clone(), text: None }));
            }
            if ui.add(Button::ghost("■ Stop").icon(Icon::Stop).small()).clicked() {
                actions.push(Action::Tts(TtsCall::StopPreview));
            }
            if let Some((ok, text)) = n.messages.get("preview") {
                ui.label(kit::text(text, font::small(), if *ok { t.muted } else { t.danger }));
            }
        });
    });
    changed
}

/// A check box for every skill and "Default skills": `Some(choice)` when it changed (`None` in it:
/// the default ones).
fn skills_panel(ui: &mut egui::Ui, state: &mut UiState, chosen: Option<&[String]>) -> Option<Option<Vec<String>>> {
    let t = TOKENS;
    let all = state.sessions.skills.as_ref()?;
    let current = effective_skills(all, chosen);
    // The ones the agent gets; every skill only when asked for, so a long list does not push
    // the chat away.
    let every = state.sessions.skills_all || current.is_empty();
    let shown: Vec<&SkillInfo> = all.iter().filter(|s| every || current.contains(&s.name)).collect();
    let more = all.len().saturating_sub(current.len());
    let mut changed = None;
    let mut toggle_all = false;
    let mut hide = false;
    kit::inset().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 6.0;
        if all.is_empty() {
            ui.label(kit::text("No skills.", font::small(), t.muted));
        }
        egui::ScrollArea::vertical().id_salt("session-skills").max_height(SKILLS_MAX_HEIGHT).auto_shrink([false, true]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            for skill in &shown {
                ui.horizontal(|ui| {
                    let mut on = current.contains(&skill.name);
                    if kit::checkbox(ui, &mut on, &skill.name).on_hover_text(&skill.description).changed() {
                        let mut list: Vec<String> = current.iter().filter(|n| **n != skill.name).cloned().collect();
                        if on {
                            list.push(skill.name.clone());
                        }
                        changed = Some(Some(list));
                    }
                    ui.add(egui::Label::new(kit::text(&skill.description, font::small(), t.faint)).truncate());
                });
            }
        });
        ui.horizontal(|ui| {
            let note = if chosen.is_some() { "Chosen for this session." } else { "The default skills (Settings › Skills)." };
            ui.label(kit::text(note, font::small(), t.muted));
            if chosen.is_some() && ui.add(Button::ghost("Default skills").small()).on_hover_text("Back to the skills on in Settings.").clicked() {
                changed = Some(None);
            }
            if more > 0 && !current.is_empty() {
                let label = if state.sessions.skills_all { "Only the ones in use".to_owned() } else { format!("Show all {}", all.len()) };
                toggle_all = ui.add(Button::ghost(label).small()).clicked();
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                hide = ui.add(Button::ghost("Hide").small()).clicked();
            });
        });
    });
    if toggle_all {
        state.sessions.skills_all = !state.sessions.skills_all;
    }
    if hide {
        state.sessions.skills_open = false;
        state.sessions.skills_all = false;
    }
    changed
}

/// The skill choices are at most this tall; more scroll.
const SKILLS_MAX_HEIGHT: f32 = 200.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_group_the_list() {
        let day = 86_400_000;
        let utc = crate::clock::Clock::fixed(0);
        // Noon of day 100.
        let now = 100 * day + day / 2;
        assert_eq!(date_group(now - 1_000, now, &utc), "Today");
        assert_eq!(date_group(now - day - 1_000, now, &utc), "Yesterday");
        assert_eq!(date_group(now - 3 * day, now, &utc), "This week");
        assert_eq!(date_group(now - 8 * day, now, &utc), "Last week");
        assert_eq!(date_group(now - 40 * day, now, &utc), "Earlier");
        // Calendar days, not 24-hour windows: 13 hours ago was yesterday at noon, and 23 hours
        // ago is still today one minute before midnight.
        assert_eq!(date_group(now - 13 * 3_600_000, now, &utc), "Yesterday");
        let late = 100 * day + day - 60_000;
        assert_eq!(date_group(late - 23 * 3_600_000, late, &utc), "Today");
        // And the day is the zone's: 23:30 UTC is already tomorrow two hours east.
        let evening = 100 * day + 23 * 3_600_000 + 1_800_000;
        assert_eq!(date_group(evening - 3 * 3_600_000, evening, &utc), "Today");
        assert_eq!(date_group(evening - 3 * 3_600_000, evening, &crate::clock::Clock::fixed(2)), "Yesterday");
    }
}
