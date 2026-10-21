//! The Sessions screen: conversations with an agent. On the left the sessions (the one used last
//! first) and "New session"; in the middle the open one as a chat: each message, what the agent did
//! (collapsed), its screenshots, its answer, "Retry" under a message that failed, and at the bottom
//! the approvals it waits for; on the right the files of the session's one folder. The prompt bar
//! at the bottom of the window (shown on this screen only) sends the next message to the open
//! session, or starts a new one (`sessions.send`).
//!
//! A message continues the agent's own session of the message before, in the same folder, so it
//! knows what was said and done; another session knows nothing of it. One that started a fresh
//! agent conversation instead (its context had grown too big, or "Fresh start") says so above it,
//! and the prompt bar says when the next one will ([`fresh_hint`]).

use std::path::Path;

use craftcrew_proto::ipc::{
    ApprovalInfo, ApprovalRequest, SessionInfo, SessionMessage, SessionSent, SessionSummary, SkillInfo, TaskInfo, TaskSummary,
};
use craftcrew_proto::{AgentEvent, AgentKind, CraftApp, Narrator, SessionMode, TaskState, TtsProvider};
use egui::{Align, Align2, Color32, CornerRadius, FontId, Frame, Layout, Margin, RichText, Sense, Stroke, Vec2};
use egui_commonmark::{CommonMarkCache, CommonMarkViewer};
use serde_json::{Value, json};

use crate::shell::{Action, TtsCall};
use crate::state::{Screen, StreamLine, UiState, agent_name, stream_lines};
use crate::task_detail::{FileEntry, event_app, list_files, size_text};
use crate::tasks_screen::{SHOT_SIZE, agent_color, approval_card, duration, pill, section, short_tokens, state_color};
use crate::theme::{RADIUS, TOKENS};
use crate::thumbs::Thumbnails;

const LIST_WIDTH: f32 = 250.0;
const FILES_WIDTH: f32 = 300.0;
/// The pending approvals take at most this much of the chat's height; more scroll.
const APPROVALS_MAX_HEIGHT: f32 = 320.0;

/// What the Sessions screen shows and asks for.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SessionsState {
    /// `sessions.list`, the one used last first; `None` until loaded.
    pub list: Option<Vec<SessionSummary>>,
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
    /// The skills a new session's agent is to get (sent with its first message); `None`: the
    /// default ones.
    pub new_skills: Option<Vec<String>>,
    /// The skill choices are shown.
    pub skills_open: bool,
    /// The mode of a new session (sent with its first message, like its skills); `None`: the
    /// default one (`sessions.default_mode`).
    pub new_mode: Option<SessionMode>,
    /// The narrator of a new session (sent with its first message); `None`: the settings'.
    pub new_narrator: Option<Narrator>,
    /// The narrator choices are shown.
    pub narrator_open: bool,
    /// Only the messages of this app's agent are shown (a chip of a session with an agent per
    /// app); `None`: all.
    pub lane: Option<CraftApp>,
}

/// The open session: its messages and the files in its folder.
#[derive(Clone, Debug, PartialEq)]
pub struct SessionView {
    pub info: SessionInfo,
    /// In the session's folder, by name (screenshots apart).
    pub files: Vec<FileEntry>,
}

impl SessionView {
    pub fn new(info: SessionInfo) -> Self {
        let mut view = Self { info, files: Vec::new() };
        view.rescan();
        view
    }

    pub fn id(&self) -> &str {
        &self.info.summary.id
    }

    pub fn rescan(&mut self) {
        let dir = Path::new(&self.info.summary.workdir);
        if dir.is_dir() {
            self.files = list_files(dir);
        }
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
    params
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
        self.coordinators.last().is_some_and(|c| c.task.summary.state == TaskState::Done)
            && !self.merge.is_some_and(|m| m.task.summary.state.is_terminal())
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
                    view.rescan();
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
        m.events.push(event.clone());
        if changed {
            view.rescan();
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
                self.view = Some(SessionView::new(info));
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
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX));
    let s = (now - ms).max(0) / 1000;
    match s {
        0..60 => "just now".into(),
        60..3600 => format!("{} min ago", s / 60),
        3600..86_400 => format!("{} h ago", s / 3600),
        _ => format!("{} d ago", s / 86_400),
    }
}

pub fn show(ui: &mut egui::Ui, state: &mut UiState, thumbs: &mut Thumbnails, markdown: &mut CommonMarkCache, actions: &mut Vec<Action>) {
    egui::Panel::left("craftcrew-session-list")
        .exact_size(LIST_WIDTH)
        .resizable(false)
        .frame(Frame::NONE.inner_margin(Margin { left: 0, right: 12, top: 0, bottom: 0 }))
        .show(ui, |ui| list(ui, state));
    let open = state.sessions.open.clone();
    let mut view = state.sessions.view.take().filter(|v| open.as_deref() == Some(v.id()));
    if let Some(v) = view.as_ref() {
        egui::Panel::right("craftcrew-session-files")
            .default_size(FILES_WIDTH)
            .size_range(220.0..=520.0)
            .resizable(true)
            .frame(Frame::NONE.inner_margin(Margin { left: 12, right: 0, top: 0, bottom: 0 }))
            .show(ui, |ui| files(ui, v, state, actions));
    }
    egui::CentralPanel::default().frame(Frame::NONE.inner_margin(Margin { left: 16, right: 4, top: 0, bottom: 0 })).show(ui, |ui| {
        match view.as_mut() {
            Some(v) => conversation(ui, state, v, thumbs, markdown, actions),
            None if open.is_some() => {
                ui.label(RichText::new("Loading session…").color(TOKENS.muted));
            }
            None => new_session(ui, state, actions),
        }
    });
    if let Some(v) = view
        && state.sessions.open.as_deref() == Some(v.id())
        && state.sessions.view.is_none()
    {
        state.sessions.view = Some(v);
    }
    crate::tasks_screen::zoom(ui.ctx(), state, thumbs);
    confirm_delete(ui.ctx(), state, actions);
    confirm_retry(ui.ctx(), state, actions);
}

fn list(ui: &mut egui::Ui, state: &mut UiState) {
    let t = TOKENS;
    ui.horizontal(|ui| {
        ui.label(RichText::new("Sessions").heading().strong());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let new = egui::Button::new(RichText::new("New session").color(t.on_accent)).fill(t.accent).corner_radius(CornerRadius::same(7));
            if ui.add(new).on_hover_text("A new, independent session with its own folder; the next message starts it.").clicked() {
                state.sessions.open = None;
                state.sessions.lane = None;
                state.sessions.view = None;
                state.sessions.renaming = None;
                state.sessions.message = None;
            }
        });
    });
    ui.add_space(8.0);
    let Some(sessions) = state.sessions.list.clone() else {
        ui.label(RichText::new("Loading…").size(12.0).color(t.muted));
        return;
    };
    if sessions.is_empty() {
        ui.label(RichText::new("No sessions yet. Write the first message in the bar below.").size(12.0).color(t.muted));
    }
    egui::ScrollArea::vertical().id_salt("session-list").auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        for s in &sessions {
            let selected = state.sessions.open.as_deref() == Some(s.id.as_str());
            let title = crate::tasks_screen::first_line(&s.title, 30);
            let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 46.0), Sense::click());
            response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, &title));
            let painter = ui.painter();
            if selected || response.hovered() {
                painter.rect_filled(rect, CornerRadius::same(RADIUS), if selected { t.raised } else { t.panel });
            }
            painter.text(rect.left_top() + Vec2::new(10.0, 7.0), Align2::LEFT_TOP, &title, FontId::proportional(13.0), t.text);
            let count = if s.message_count == 1 { "1 message".to_owned() } else { format!("{} messages", s.message_count) };
            let sub = format!("{count} · {}", when(s.updated_at));
            painter.text(rect.left_bottom() + Vec2::new(10.0, -7.0), Align2::LEFT_BOTTOM, sub, FontId::proportional(11.0), t.muted);
            if let Some(st) = s.state {
                painter.circle_filled(rect.right_center() - Vec2::new(12.0, 0.0), 3.5, state_color(st));
            }
            if response.on_hover_text(&s.title).clicked() && !selected {
                state.sessions.open = Some(s.id.clone());
                state.sessions.lane = None;
                state.sessions.view = None;
                state.sessions.renaming = None;
                state.sessions.message = None;
                state.sessions.reload = true;
            }
        }
    });
}

fn new_session(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    ui.add_space(24.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new("New session").heading().strong());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let chosen = state.sessions.new_skills.clone();
            skills_button(ui, state, chosen.as_deref());
            let narrator = state.sessions.new_narrator.clone();
            narrator_button(ui, state, narrator.as_ref());
        });
    });
    // Goes with the first message, like the skills.
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        if let Some(mode) = mode_switch(ui, state.session_mode(), true) {
            state.sessions.new_mode = Some(mode);
        }
    });
    if state.sessions.skills_open {
        let chosen = state.sessions.new_skills.clone();
        if let Some(choice) = skills_panel(ui, state, chosen.as_deref()) {
            state.sessions.new_skills = choice;
        }
    }
    // Goes with the first message too.
    if state.sessions.narrator_open {
        let chosen = state.sessions.new_narrator.clone();
        if let Some(choice) = narrator_panel(ui, state, chosen.as_ref(), actions) {
            state.sessions.new_narrator = choice;
        }
    }
    ui.add_space(6.0);
    ui.label("Write the first message in the bar below. The session gets its own folder, and every file it makes is saved there.");
    ui.label("Every next message continues the same conversation: the agent remembers what was said and done, and works on the same files.");
    ui.label("Each session is independent of the others.");
    ui.add_space(6.0);
    ui.label(
        RichText::new(
            "The chosen apps are the ones the agent may use: it starts only the ones the task needs. With none chosen it may use any installed app.",
        )
        .size(12.0)
        .color(t.muted),
    );
    if let Some((ok, text)) = &state.sessions.message {
        ui.label(RichText::new(text).size(12.0).color(if *ok { t.ok } else { t.danger }));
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
    // Header: the title (renamed in place), the folder, delete.
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        match state.sessions.renaming.as_mut() {
            Some(title) => {
                let r = ui.add(egui::TextEdit::singleline(title).id_salt("session-title").desired_width(320.0));
                let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if (ui.button("Save").clicked() || enter) && !title.trim().is_empty() {
                    actions.push(Action::RenameSession(summary.id.clone(), title.trim().to_owned()));
                    state.sessions.renaming = None;
                } else if ui.button("Cancel").clicked() {
                    state.sessions.renaming = None;
                }
            }
            None => {
                ui.add(egui::Label::new(RichText::new(&summary.title).size(16.0).strong()).truncate()).on_hover_text(&summary.title);
                if ui.small_button("Rename").clicked() {
                    state.sessions.renaming = Some(summary.title.clone());
                }
            }
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let delete = egui::Button::new(RichText::new("Delete").color(t.danger)).stroke(Stroke::new(1.0, t.danger.gamma_multiply(0.55)));
            if ui.add_enabled(!view.working(), delete).on_hover_text("Takes the session off the list; its files stay.").clicked() {
                state.sessions.confirm_delete = true;
            }
            if ui.button("Open folder").on_hover_text(&summary.workdir).clicked() {
                actions.push(Action::OpenFolder(summary.workdir.clone()));
            }
        });
    });
    ui.label(RichText::new(format!("Folder: {}", summary.workdir)).size(11.0).color(t.muted));
    if let Some(narrator) = &summary.narrator {
        let who = crate::voice_picker::describe(&state.settings.narrator, narrator);
        ui.label(RichText::new(format!("Narrator: {who}")).size(11.0).color(t.muted));
    }
    // How it gives its messages to agents, and in a session with an agent per app, each agent.
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        if let Some(mode) = mode_switch(ui, summary.mode, !view.working())
            && mode != summary.mode
        {
            actions.push(Action::SetSessionMode(summary.id.clone(), mode));
        }
        // What the session's agents get, on the right of the same row.
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            narrator_button(ui, state, summary.narrator.as_ref());
            skills_button(ui, state, summary.skills.as_deref());
        });
    });
    if summary.mode == SessionMode::PerApp {
        lanes(ui, state, &summary);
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
    if let Some((ok, text)) = &state.sessions.message {
        ui.label(RichText::new(text).size(12.0).color(if *ok { t.ok } else { t.danger }));
    }
    ui.add_space(6.0);
    // What the agent waits for stays in sight at the bottom of the chat, however long it is.
    let pending: Vec<ApprovalInfo> = view.pending().into_iter().cloned().collect();
    if !pending.is_empty() {
        egui::Panel::bottom(egui::Id::new(("session-approvals", summary.id.as_str())))
            .resizable(false)
            .frame(Frame::NONE.inner_margin(Margin { left: 0, right: 0, top: 8, bottom: 6 }))
            .show(ui, |ui| approvals(ui, &pending, actions));
    }
    let retry = !view.working() && !state.sessions.retrying && state.connection.shows_content();
    egui::ScrollArea::vertical().id_salt(("session", summary.id.as_str())).auto_shrink([false, false]).stick_to_bottom(true).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 8.0;
        if view.info.messages.is_empty() {
            ui.label(RichText::new("No messages yet. Write the first one in the bar below.").color(t.muted));
        }
        let messages = &view.info.messages;
        let lane = state.sessions.lane;
        for item in items(messages).iter().filter(|item| shown(item, lane)) {
            let first = match item {
                Item::One(m) => Some(*m),
                Item::Crew(crew) => crew.first(),
            };
            if let Some(i) = first.and_then(|m| messages.iter().position(|x| std::ptr::eq(x, m)))
                && let Some(line) = fresh_line(messages, i)
            {
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new(line).size(11.5).color(t.muted)).on_hover_text(
                        "The agent did not continue its last conversation: it started a new one, with the session's journal (crew.md) and the files in the folder.",
                    );
                });
            }
            match item {
                Item::One(m) => message(ui, state, m, thumbs, markdown, retry, actions),
                Item::Crew(crew) => crew_message(ui, state, crew, thumbs, markdown, actions),
            }
        }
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
        _ => {
            let context = m.task.summary.agent.and_then(|agent| last_context(messages.get(..i)?, agent));
            Some(match context {
                Some(tokens) => format!("New agent conversation — the last one had {} tokens of context", short_tokens(tokens)),
                None => "New agent conversation — the last one had grown too big".into(),
            })
        }
    }
}

/// Above the prompt bar, when the next message of the open session to the chosen agent will start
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
        ui.label(RichText::new("⚠").color(t.warn));
        let what = if pending.len() == 1 {
            "The agent waits for your approval".to_owned()
        } else {
            format!("The agent waits for {} approvals", pending.len())
        };
        ui.label(RichText::new(what).strong().color(t.warn));
    });
    egui::ScrollArea::vertical().id_salt("session-approvals-scroll").max_height(APPROVALS_MAX_HEIGHT).auto_shrink([false, true]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        for approval in pending {
            approval_card(ui, approval, actions);
        }
    });
}

fn message(
    ui: &mut egui::Ui,
    state: &mut UiState,
    m: &SessionMessage,
    thumbs: &mut Thumbnails,
    markdown: &mut CommonMarkCache,
    can_retry: bool,
    actions: &mut Vec<Action>,
) {
    let t = TOKENS;
    let task = &m.task.summary;
    // The user's message.
    ui.with_layout(Layout::top_down(Align::Max), |ui| {
        Frame::NONE
            .fill(t.accent.gamma_multiply(0.14))
            .stroke(Stroke::new(1.0, t.accent.gamma_multiply(0.4)))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.set_max_width((ui.available_width() * 0.8).max(200.0));
                ui.add(egui::Label::new(RichText::new(&m.task.prompt).size(13.5)).wrap());
            });
    });
    // The answer.
    Frame::NONE.fill(t.panel).stroke(Stroke::new(1.0, t.line)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(12)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 6.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if let Some(agent) = task.agent {
                let label = crate::state::agent_label(agent, m.task.model.as_deref(), m.task.effort.as_deref());
                ui.label(RichText::new(label).size(12.0).strong().color(agent_color(agent)));
            }
            pill(ui, task.state.label(), state_color(task.state), false);
            if task.permission.is_dangerous() {
                crate::tasks_screen::mode_badge(ui, task.permission);
            }
            let used = apps_used(&m.events);
            let used_text = if used.is_empty() {
                "no app used".to_owned()
            } else {
                format!("used {}", used.iter().map(|a| a.display_name()).collect::<Vec<_>>().join(", "))
            };
            ui.label(RichText::new(used_text).size(11.5).color(t.muted));
            if let Some(time) = duration(task) {
                ui.label(RichText::new(time).size(11.5).color(t.muted));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if busy(task.state)
                    && task.state != TaskState::Limited
                    && ui.add(egui::Button::new(RichText::new("Cancel").color(t.danger)).small()).on_hover_text("Stops the agent.").clicked()
                {
                    actions.push(Action::Cancel(task.id.clone()));
                }
                if ui.small_button("Details").on_hover_text("Opens this message as a task (stream by app, files).").clicked() {
                    state.open_task = Some(task.id.clone());
                    state.screen = Screen::Tasks;
                }
            });
        });
        activity(ui, m, busy(task.state));
        shots(ui, state, thumbs, m);
        if let Some(text) = &m.task.final_text {
            // The viewer names its tables after the `ui`'s id and their place in the text: each
            // answer gets an id of its own, or two answers' tables would share one.
            ui.push_id(("answer", task.id.as_str()), |ui| CommonMarkViewer::new().show(ui, markdown, text));
        } else if busy(task.state) {
            let doing = match task.state {
                TaskState::Queued => "Waiting to start…",
                TaskState::WaitingApproval => "Waiting for your approval (at the bottom of the chat)…",
                TaskState::Limited => "The plan's limit was reached; it goes on by itself when the limit resets.",
                _ => "Working…",
            };
            ui.horizontal(|ui| {
                if task.state == TaskState::Running {
                    ui.add(egui::Spinner::new().size(12.0));
                }
                ui.label(RichText::new(doing).size(12.5).color(t.muted));
            });
        }
        if let Some(error) = &m.task.error
            && task.state != TaskState::Done
            && task.state != TaskState::Limited
        {
            ui.add(egui::Label::new(RichText::new(format!("Error: {error}")).size(12.0).color(t.danger)).wrap());
        }
        if failed(task.state) {
            let session = task.session.clone().unwrap_or_default();
            let what = if task.state == TaskState::Cancelled { "Cancelled." } else { "This message failed." };
            ui.horizontal(|ui| {
                ui.label(RichText::new(what).size(12.0).color(t.muted));
                let button = egui::Button::new(RichText::new("↻ Retry").strong()).corner_radius(CornerRadius::same(7));
                let hint = if can_retry {
                    "Sends this message again, with the same apps, agent and permission, as the next message of the session."
                } else {
                    "The agent is working on a message; wait for it or cancel it."
                };
                if ui.add_enabled(can_retry && !session.is_empty(), button).on_hover_text(hint).on_disabled_hover_text(hint).clicked() {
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
        crate::tasks_screen::spent(ui, &m.task);
    });
}

/// What the agent of `m` did, collapsible (open while it works).
fn activity(ui: &mut egui::Ui, m: &SessionMessage, open: bool) {
    let t = TOKENS;
    let lines: Vec<StreamLine> = m.events.iter().flat_map(stream_lines).collect();
    if lines.is_empty() {
        return;
    }
    let title = format!("Activity · {} {}", lines.len(), if lines.len() == 1 { "step" } else { "steps" });
    egui::CollapsingHeader::new(RichText::new(title).size(12.0).color(t.muted))
        .id_salt(("activity", m.task.summary.id.as_str()))
        .default_open(open)
        .show(ui, |ui| {
            // While it works, the last steps; all of them in Details.
            for line in lines.iter().skip(lines.len().saturating_sub(60)) {
                let text = match line {
                    StreamLine::Say(s) => RichText::new(s).size(12.0).color(t.text),
                    StreamLine::Tool(s) => RichText::new(s).font(FontId::monospace(11.0)).color(t.muted),
                    StreamLine::Error(s) => RichText::new(s).size(12.0).color(t.danger),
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
        for path in shots {
            shot(ui, state, thumbs, path);
        }
    });
}

/// "One agent" | "Agent per app"; the one clicked, if any. Not while a message works.
fn mode_switch(ui: &mut egui::Ui, mode: SessionMode, enabled: bool) -> Option<SessionMode> {
    let t = TOKENS;
    let hint = "One agent: a single agent works in every app and keeps one conversation. Agent per app: each app has its own agent and \
conversation; messages for several apps go through a coordinator, which plans the steps for the app agents and writes the answer.";
    let mut chosen = None;
    // The default first.
    for (m, label) in [(SessionMode::PerApp, "Agent per app"), (SessionMode::Single, "One agent")] {
        let on = mode == m;
        let text = RichText::new(label).size(12.0).color(if on { t.text } else { t.muted });
        let b = egui::Button::selectable(on, text)
            .fill(if on { t.accent.gamma_multiply(0.14) } else { Color32::TRANSPARENT })
            .stroke(Stroke::new(1.0, if on { t.accent } else { t.line }))
            .corner_radius(CornerRadius::same(7));
        let r = ui.add_enabled(enabled, b).on_hover_text(hint).on_disabled_hover_text("Not while a message works.");
        if r.clicked() && !on {
            chosen = Some(m);
        }
    }
    chosen
}

/// The agents of a session with an agent per app, one chip each: the app, its messages, its last
/// context, its state. A click shows only that agent's messages; another click shows all again.
fn lanes(ui: &mut egui::Ui, state: &mut UiState, summary: &SessionSummary) {
    let t = TOKENS;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        if summary.agents.is_empty() {
            ui.label(RichText::new("No app agent has worked yet: each app's first message starts its agent.").size(12.0).color(t.muted));
        }
        for lane in &summary.agents {
            let on = state.sessions.lane == Some(lane.app);
            let mut text = lane.app.display_name().to_owned();
            text.push_str(&if lane.messages == 1 { " · 1 message".to_owned() } else { format!(" · {} messages", lane.messages) });
            if let Some(tokens) = lane.context_tokens {
                text.push_str(&format!(" · context {}", short_tokens(tokens)));
            }
            let working = lane.state.is_some_and(busy);
            let b = egui::Button::selectable(on, RichText::new(text).size(11.5).color(if on { t.text } else { t.muted }))
                .fill(if on { t.accent.gamma_multiply(0.14) } else { t.panel })
                .stroke(Stroke::new(1.0, if on { t.accent } else { t.line }))
                .corner_radius(CornerRadius::same(255));
            let state_text = lane.state.map_or("no message yet", |s| s.label());
            let hint = format!(
                "The {} agent ({}): its own conversation, {}. Click to show only its messages{}.",
                lane.app.display_name(),
                agent_name(lane.agent),
                state_text,
                if on { "; click again for all" } else { "" }
            );
            if ui.add(b).on_hover_text(hint).clicked() {
                state.sessions.lane = if on { None } else { Some(lane.app) };
            }
            // An agent at work: a spinner right after its chip.
            if working {
                ui.add(egui::Spinner::new().size(11.0));
            }
        }
        if let Some(app) = state.sessions.lane {
            ui.label(RichText::new(format!("Only {}'s messages", app.display_name())).size(11.5).color(t.muted));
            if ui.small_button("Show all").clicked() {
                state.sessions.lane = None;
            }
        }
    });
}

/// A message a crew did, as one: the user's text, the plan with each step's state (its activity
/// and screenshots folded under it, what it took), the answer, and what the whole message took.
fn crew_message(
    ui: &mut egui::Ui,
    state: &mut UiState,
    crew: &Crew<'_>,
    thumbs: &mut Thumbnails,
    markdown: &mut CommonMarkCache,
    actions: &mut Vec<Action>,
) {
    let t = TOKENS;
    let Some(first) = crew.first() else { return };
    let task = &first.task.summary;
    let shown_state = crew.state();
    ui.with_layout(Layout::top_down(Align::Max), |ui| {
        Frame::NONE
            .fill(t.accent.gamma_multiply(0.14))
            .stroke(Stroke::new(1.0, t.accent.gamma_multiply(0.4)))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.set_max_width((ui.available_width() * 0.8).max(200.0));
                ui.add(egui::Label::new(RichText::new(&first.task.prompt).size(13.5)).wrap());
            });
    });
    Frame::NONE.fill(t.panel).stroke(Stroke::new(1.0, t.line)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(12)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 6.0;
        let plan = crew.plan();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if let Some(agent) = task.agent {
                let label = crate::state::agent_label(agent, first.task.model.as_deref(), first.task.effort.as_deref());
                ui.label(RichText::new(format!("{label} · coordinator")).size(12.0).strong().color(agent_color(agent)));
            }
            pill(ui, shown_state.label(), state_color(shown_state), false);
            let apps: Vec<&str> = plan.iter().filter_map(|s| s.app).fold(Vec::new(), |mut v, a| {
                if !v.contains(&a.display_name()) {
                    v.push(a.display_name());
                }
                v
            });
            if !apps.is_empty() {
                ui.label(RichText::new(format!("agents of {}", apps.join(", "))).size(11.5).color(t.muted));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if crew.open()
                    && ui
                        .add(egui::Button::new(RichText::new("Cancel").color(t.danger)).small())
                        .on_hover_text("Stops the whole message: the plan, every step, the answer.")
                        .clicked()
                {
                    actions.push(Action::Cancel(task.id.clone()));
                }
                if ui.small_button("Details").on_hover_text("Opens the plan as a task.").clicked() {
                    state.open_task = Some(task.id.clone());
                    state.screen = Screen::Tasks;
                }
            });
        });
        // The plan, with each step's state.
        let planning = crew.coordinators.last().is_some_and(|c| busy(c.task.summary.state));
        if plan.is_empty() {
            let text = if planning { "Planning the steps…" } else { "No plan." };
            ui.horizontal(|ui| {
                if planning {
                    ui.add(egui::Spinner::new().size(12.0));
                }
                ui.label(RichText::new(text).size(12.5).color(t.muted));
            });
        } else {
            let title = format!("Plan · {} {}", plan.len(), if plan.len() == 1 { "step" } else { "steps" });
            egui::CollapsingHeader::new(RichText::new(title).size(12.5).strong()).id_salt(("plan", task.id.as_str())).default_open(true).show(
                ui,
                |ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    for step in &plan {
                        plan_step(ui, state, thumbs, crew, step);
                    }
                },
            );
        }
        // The answer.
        let answer = crew.merge.and_then(|m| m.task.final_text.as_deref());
        if let Some(text) = answer {
            ui.push_id(("answer", task.id.as_str()), |ui| CommonMarkViewer::new().show(ui, markdown, text));
        } else if crew.open() && !planning {
            let doing = if crew.merge.is_some() { "Writing the answer…" } else { "The app agents are working on the steps…" };
            ui.horizontal(|ui| {
                ui.add(egui::Spinner::new().size(12.0));
                ui.label(RichText::new(doing).size(12.5).color(t.muted));
            });
        }
        // Why it ended without an answer: the plan failed, or it was cancelled.
        if !crew.open()
            && crew.merge.is_none()
            && let Some(last) = crew.coordinators.last()
            && let Some(error) = &last.task.error
        {
            ui.add(egui::Label::new(RichText::new(format!("Error: {error}")).size(12.0).color(t.danger)).wrap());
        }
        if let Some(text) = crew_spent_text(crew) {
            ui.label(RichText::new(text).size(11.5).color(t.muted))
                .on_hover_text("The plan, every step and the answer together, as the agent CLI reported them; nothing is billed per token.");
        }
    });
}

/// One step of a crew's plan: its state, id, app and what it is to do; under it, folded, what its
/// agent did, its screenshots and what it took.
fn plan_step(ui: &mut egui::Ui, state: &mut UiState, thumbs: &mut Thumbnails, crew: &Crew<'_>, step: &PlanStep) {
    let t = TOKENS;
    let task = crew.step(&step.id);
    let what = step_state(task);
    let color = match what {
        "running" => t.accent,
        "done" => t.ok,
        "failed" => t.danger,
        "skipped" | "cancelled" => t.warn,
        _ => t.muted,
    };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        pill(ui, what, color, false);
        if what == "running" {
            ui.add(egui::Spinner::new().size(11.0));
        }
        ui.label(RichText::new(&step.id).font(FontId::monospace(12.0)).color(t.text));
        if let Some(app) = step.app {
            ui.label(RichText::new(app.display_name()).size(12.0).strong());
        }
        // Cut to the line; the whole prompt on hover.
        ui.add(egui::Label::new(RichText::new(crate::tasks_screen::first_line(&step.prompt, 90)).size(12.0).color(t.muted)).truncate());
    });
    let Some(m) = task else { return };
    ui.indent(("step", m.task.summary.id.as_str()), |ui| {
        activity(ui, m, false);
        let shots_count = m.events.iter().filter(|e| matches!(e, AgentEvent::Screenshot { .. })).count();
        if shots_count > 0 {
            egui::CollapsingHeader::new(RichText::new(format!("Screenshots · {shots_count}")).size(12.0).color(t.muted))
                .id_salt(("step-shots", m.task.summary.id.as_str()))
                .default_open(false)
                .show(ui, |ui| shots(ui, state, thumbs, m));
        }
        if let Some(error) = &m.task.error
            && m.task.summary.state != TaskState::Done
        {
            ui.add(egui::Label::new(RichText::new(error).size(11.5).color(if what == "skipped" { t.muted } else { t.danger })).wrap());
        }
        crate::tasks_screen::spent(ui, &m.task);
    });
}

fn shot(ui: &mut egui::Ui, state: &mut UiState, thumbs: &mut Thumbnails, path: &str) {
    let t = TOKENS;
    let (rect, response) = ui.allocate_exact_size(SHOT_SIZE, Sense::click());
    let name = Path::new(path).file_name().and_then(|n| n.to_str()).unwrap_or(path).to_owned();
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &name));
    ui.painter().rect(
        rect,
        CornerRadius::same(RADIUS),
        t.bg,
        Stroke::new(1.0, if response.hovered() { t.accent } else { t.line }),
        egui::StrokeKind::Inside,
    );
    match thumbs.get(ui.ctx(), path) {
        Some(texture) => {
            let inner = rect.shrink(1.0);
            let uv = crate::apps_screen::cover_uv(texture.size_vec2(), inner.size());
            egui::Image::new((texture.id(), inner.size())).uv(uv).corner_radius(CornerRadius::same(RADIUS - 1)).paint_at(ui, inner);
        }
        None => {
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, "…", FontId::proportional(12.0), t.muted);
        }
    }
    if response.on_hover_text(format!("{name} — click to enlarge")).clicked() {
        state.zoom = Some(path.to_owned());
    }
}

/// The files of the session's folder, on the right: each with its size, "Show" and "Transfer to…".
fn files(ui: &mut egui::Ui, view: &SessionView, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    section(ui, &format!("Files of this session ({})", view.files.len()));
    if view.files.is_empty() {
        ui.label(RichText::new("No files yet. What the agent makes in this session is saved here.").size(12.0).color(t.muted));
        return;
    }
    egui::ScrollArea::vertical().id_salt(("session-files", view.id())).auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        for f in &view.files {
            Frame::NONE
                .fill(t.panel)
                .stroke(Stroke::new(1.0, t.line))
                .corner_radius(CornerRadius::same(RADIUS))
                .inner_margin(Margin::symmetric(10, 6))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let name = if f.dir { format!("{}/", f.name) } else { f.name.clone() };
                    ui.add(egui::Label::new(RichText::new(&name).font(FontId::monospace(12.0))).truncate()).on_hover_text(&f.path);
                    ui.horizontal(|ui| {
                        if !f.dir {
                            ui.label(RichText::new(size_text(f.size)).size(11.0).color(t.muted));
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.small_button("Show").on_hover_text("Shows the file in Finder.").clicked() {
                                actions.push(Action::Reveal(f.path.clone()));
                            }
                            if !f.dir && ui.small_button("Transfer to…").on_hover_text("Opens Transfer with this file.").clicked() {
                                crate::transfer_screen::open_with_file(state, &f.path);
                            }
                        });
                    });
                });
        }
    });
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
        .frame(Frame::NONE.fill(t.panel).stroke(Stroke::new(1.0, t.line)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(18)))
        .show(ctx, |ui| {
            ui.set_max_width(460.0);
            ui.spacing_mut().item_spacing.y = 8.0;
            ui.label(RichText::new(format!("Delete \"{title}\"?")).heading().strong());
            ui.label(format!(
                "The session leaves the list. Its {count} messages stay in Tasks, and its files stay in {folder}; nothing is deleted from disk."
            ));
            ui.horizontal(|ui| {
                if ui.add(egui::Button::new(RichText::new("Delete session").strong().color(t.on_accent)).fill(t.danger)).clicked() {
                    go = true;
                }
                if ui.button("Cancel").clicked() {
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
    if ui.add(egui::Button::selectable(state.sessions.skills_open, label)).on_hover_text(hint).clicked() {
        state.sessions.skills_open = !state.sessions.skills_open;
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
    if ui.add(egui::Button::selectable(state.sessions.narrator_open, label)).on_hover_text(hint).clicked() {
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
    Frame::NONE.fill(t.panel).stroke(Stroke::new(1.0, t.line)).corner_radius(CornerRadius::same(RADIUS)).inner_margin(Margin::same(10)).show(
        ui,
        |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 6.0;
            let default = default_narrator(n);
            let default_text = default.as_ref().map_or_else(|| "from the settings".to_owned(), |d| describe(n, d));
            let mut use_default = chosen.is_none();
            if ui.checkbox(&mut use_default, format!("Use the default ({default_text})")).changed() {
                changed = Some(if use_default { None } else { Some(default.clone().unwrap_or_default()) });
            }
            if n.status.is_none() {
                ui.label(RichText::new("Loading the voices…").size(11.5).color(t.muted));
            }
            let Some(current) = changed.clone().flatten().or_else(|| chosen.cloned()) else { return };
            let key_set = n.status.as_ref().is_some_and(|s| s.elevenlabs.key_set);
            ui.horizontal(|ui| {
                ui.label("Provider");
                for (provider, label) in [(TtsProvider::Edge, "Edge TTS"), (TtsProvider::ElevenLabs, "ElevenLabs")] {
                    let enabled = provider == TtsProvider::Edge || key_set;
                    let button = ui
                        .add_enabled(enabled, egui::Button::selectable(current.provider == provider, label))
                        .on_disabled_hover_text("ElevenLabs has no key: add it in Settings › Narrator.");
                    if button.clicked() && current.provider != provider {
                        changed = Some(Some(Narrator { provider, voice: None, language: None }));
                    }
                }
                if !key_set {
                    ui.label(RichText::new("ElevenLabs needs a key (Settings › Narrator)").size(11.5).color(t.muted));
                }
            });
            let provider = current.provider;
            let language = current.language.clone().unwrap_or_default();
            egui::Grid::new("session-narrator").num_columns(2).spacing([16.0, 6.0]).show(ui, |ui| {
                ui.label("Language");
                let items = language_items(n, provider, provider == TtsProvider::ElevenLabs);
                if let Some(code) = pick_sized(ui, &mut n.filters, "session-narrator-language", &language, &items, 280.0) {
                    let language = Some(code.clone()).filter(|c| !c.is_empty());
                    // A voice of the new language, unless the chosen one speaks it.
                    let keeps = current.voice.as_ref().is_some_and(|v| n.voices_for(provider, language.as_deref()).iter().any(|x| x.id == *v));
                    let voice = if keeps { current.voice.clone() } else { n.voices_for(provider, language.as_deref()).first().map(|v| v.id.clone()) };
                    changed = Some(Some(Narrator { provider, voice, language }));
                }
                ui.end_row();
                ui.label("Voice");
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
                let preview = ui.add_enabled(voice.is_some(), egui::Button::new("▶ Preview")).on_hover_text(hover);
                if preview.clicked()
                    && let Some(voice) = voice
                {
                    actions.push(Action::Tts(TtsCall::Preview { provider, voice, language: current.language.clone(), text: None }));
                }
                if ui.button("■ Stop").clicked() {
                    actions.push(Action::Tts(TtsCall::StopPreview));
                }
                if let Some((ok, text)) = n.messages.get("preview") {
                    ui.label(RichText::new(text).size(11.5).color(if *ok { t.muted } else { t.danger }));
                }
            });
        },
    );
    changed
}

/// A check box for every skill and "Default skills": `Some(choice)` when it changed (`None` in it:
/// the default ones).
fn skills_panel(ui: &mut egui::Ui, state: &UiState, chosen: Option<&[String]>) -> Option<Option<Vec<String>>> {
    let t = TOKENS;
    let all = state.sessions.skills.as_ref()?;
    let current = effective_skills(all, chosen);
    let mut changed = None;
    Frame::NONE.fill(t.panel).stroke(Stroke::new(1.0, t.line)).corner_radius(CornerRadius::same(RADIUS)).inner_margin(Margin::same(10)).show(
        ui,
        |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 4.0;
            if all.is_empty() {
                ui.label(RichText::new("No skills.").size(12.0).color(t.muted));
            }
            for skill in all {
                ui.horizontal(|ui| {
                    let mut on = current.contains(&skill.name);
                    if ui.checkbox(&mut on, &skill.name).on_hover_text(&skill.description).changed() {
                        let mut list: Vec<String> = current.iter().filter(|n| **n != skill.name).cloned().collect();
                        if on {
                            list.push(skill.name.clone());
                        }
                        changed = Some(Some(list));
                    }
                    ui.add(egui::Label::new(RichText::new(&skill.description).size(11.5).color(t.muted)).truncate());
                });
            }
            ui.horizontal(|ui| {
                let note = if chosen.is_some() { "Chosen for this session." } else { "The default skills (Settings › Skills)." };
                ui.label(RichText::new(note).size(11.5).color(t.muted));
                if chosen.is_some() && ui.small_button("Default skills").on_hover_text("Back to the skills on in Settings.").clicked() {
                    changed = Some(None);
                }
            });
        },
    );
    changed
}
