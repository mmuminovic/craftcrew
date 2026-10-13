//! The Transfer screen (the sketch's "Transfer"): the active document of one app, or a file a task
//! made ("Transfer to…" on the Tasks screen), into another app through `~/CraftCrew/exchange`.
//!
//! - **From**: the app, its open documents (`transfer.options` → the app's `ui.inspect`; the active
//!   one is what is exported) and the formats its adapter exports; or the chosen file.
//! - Between them the exchange folder, "Without AI" / "With an agent", the agent and `PermissionSelect`.
//! - **To**: the app and what to do there: "Place into document" or "Open as new document". One
//!   the app cannot do without AI says so; the daemon then gives it to an agent.
//! - "Transfer" → `transfer`; below, the task doing it, its end and the screenshot of the
//!   destination, as they are pushed.

use std::collections::{BTreeMap, BTreeSet};

use craftcrew_proto::ipc::{OpenDocument, TaskSummary, TransferOptions, TransferStarted};
use craftcrew_proto::{AgentEvent, AgentKind, CraftApp, PermissionMode, TaskState, TransferAs};
use egui::{Align, Align2, Color32, CornerRadius, FontId, Frame, Layout, Margin, RichText, Sense, Stroke, Vec2};
use serde_json::{Value, json};

use crate::apps_screen::mark;
use crate::permission_select::{DANGEROUS_TOOLTIP, permission_select};
use crate::prompt_bar::{DANGER_NOTE, segmented};
use crate::shell::Action;
use crate::state::{Screen, UiState};
use crate::theme::{RADIUS, TOKENS};
use crate::thumbs::Thumbnails;

/// Between the two cards.
const PIPE_WIDTH: f32 = 230.0;
/// The destination's screenshot in the result.
const SHOT_SIZE: Vec2 = Vec2::new(260.0, 164.0);

/// What the screen has chosen and what the daemon said.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TransferState {
    /// `None`: the first installed app.
    pub from: Option<CraftApp>,
    /// A file a task made, moved instead of an app's document.
    pub file: Option<String>,
    /// `None`: the first installed app other than the source.
    pub to: Option<CraftApp>,
    /// `None`: PNG when the source exports it, else its first format.
    pub format: Option<String>,
    pub as_: Option<TransferAs>,
    pub with_agent: bool,
    pub agent: Option<AgentKind>,
    /// `None`: the default mode (the daemon applies the apps' own defaults).
    pub permission: Option<PermissionMode>,
    /// `transfer.options` per app.
    pub options: BTreeMap<CraftApp, TransferOptions>,
    /// Asked for (or being asked): not asked again until the app changes or "Refresh".
    pub asked: BTreeSet<CraftApp>,
    pub sending: bool,
    pub error: Option<String>,
    /// The dangerous-mode question is open.
    pub confirming: bool,
    pub dont_ask: bool,
    /// The last transfer started here.
    pub result: Option<TransferResult>,
}

/// The transfer started last, as it goes.
#[derive(Clone, Debug, PartialEq)]
pub struct TransferResult {
    pub task: TaskSummary,
    /// Why an agent does it.
    pub agent_reason: Option<String>,
    pub to: CraftApp,
    /// The destination after it.
    pub screenshot: Option<String>,
    /// Its final text, or what went wrong.
    pub text: Option<String>,
}

impl TransferResult {
    pub fn new(started: TransferStarted) -> Self {
        let to = started.task.apps.last().copied().unwrap_or(CraftApp::VectorCraft);
        Self { task: started.task, agent_reason: started.agent_reason, to, screenshot: None, text: None }
    }
}

impl TransferState {
    /// A pushed state of a task.
    pub fn task_changed(&mut self, task: &TaskSummary) {
        let Some(r) = self.result.as_mut().filter(|r| r.task.id == task.id) else { return };
        r.task = task.clone();
        // Over: what the apps have open changed.
        if task.state.is_terminal() {
            for app in &task.apps {
                self.asked.remove(app);
            }
        }
    }

    /// A pushed event of a task.
    pub fn task_event(&mut self, task_id: &str, event: &AgentEvent) {
        let Some(r) = self.result.as_mut().filter(|r| r.task.id == task_id) else { return };
        match event {
            AgentEvent::Screenshot { app, path } if *app == r.to => r.screenshot = Some(path.clone()),
            AgentEvent::Done { final_text: Some(text), .. } => r.text = Some(text.clone()),
            AgentEvent::Error { message } => r.text = Some(message.clone()),
            _ => {}
        }
    }

    /// Back to an app's document as the source.
    pub fn clear_file(&mut self) {
        self.file = None;
        self.format = None;
    }
}

/// "Transfer to…" on a task's file: this screen, with that file as the source.
pub fn open_with_file(state: &mut UiState, path: &str) {
    let t = &mut state.transfer;
    t.file = Some(path.to_owned());
    t.format = None;
    t.error = None;
    // The file's own app is not a destination worth offering first.
    if t.to.is_none_or(|to| Some(to) == t.from) {
        t.to = None;
    }
    state.screen = Screen::Transfer;
}

/// The installed apps, in the menu's order.
fn installed(state: &UiState) -> Vec<CraftApp> {
    CraftApp::ALL.iter().copied().filter(|a| state.app(*a).installed).collect()
}

pub fn from(state: &UiState) -> Option<CraftApp> {
    state.transfer.from.or_else(|| installed(state).first().copied())
}

pub fn to(state: &UiState) -> Option<CraftApp> {
    let from = if state.transfer.file.is_some() { None } else { from(state) };
    state.transfer.to.or_else(|| {
        let apps = installed(state);
        apps.iter().copied().find(|a| Some(*a) != from).or_else(|| apps.first().copied())
    })
}

/// The extension of the chosen file.
fn file_ext(path: &str) -> String {
    std::path::Path::new(path).extension().and_then(|e| e.to_str()).unwrap_or_default().to_ascii_lowercase()
}

/// The formats offered for the source.
pub fn formats(state: &UiState) -> Vec<String> {
    if let Some(file) = &state.transfer.file {
        return vec![file_ext(file)];
    }
    from(state).and_then(|a| state.transfer.options.get(&a)).map(|o| o.formats.clone()).unwrap_or_default()
}

pub fn format(state: &UiState) -> Option<String> {
    if let Some(file) = &state.transfer.file {
        return Some(file_ext(file));
    }
    let offered = formats(state);
    match &state.transfer.format {
        Some(f) if offered.is_empty() || offered.contains(f) => Some(f.clone()),
        _ => offered.iter().find(|f| *f == "png").or_else(|| offered.first()).cloned(),
    }
}

/// What to do in the destination: as chosen, else "Place" when it can without AI.
pub fn action(state: &UiState) -> TransferAs {
    state.transfer.as_.unwrap_or_else(|| match to(state).and_then(|a| state.transfer.options.get(&a)) {
        Some(o) if o.place_unsupported.is_some() && o.open_unsupported.is_none() => TransferAs::Open,
        _ => TransferAs::Place,
    })
}

pub fn permission(state: &UiState) -> PermissionMode {
    state.transfer.permission.unwrap_or(state.defaults.permission)
}

pub fn agent(state: &UiState) -> AgentKind {
    state.transfer.agent.unwrap_or(state.defaults.agent)
}

/// Why the destination cannot do `as_` without AI.
fn unsupported(state: &UiState, as_: TransferAs) -> Option<&str> {
    let o = to(state).and_then(|a| state.transfer.options.get(&a))?;
    match as_ {
        TransferAs::Place => o.place_unsupported.as_deref(),
        TransferAs::Open => o.open_unsupported.as_deref(),
    }
}

/// The `transfer` params, or why it cannot be asked for.
pub fn request(state: &UiState) -> Result<Value, String> {
    let t = &state.transfer;
    let to = to(state).ok_or("No app is installed.")?;
    let mut params = json!({"to": to, "as": action(state), "with_agent": t.with_agent});
    match &t.file {
        Some(file) => params["file"] = json!(file),
        None => {
            let from = from(state).ok_or("Pick the app to transfer from.")?;
            let format = format(state).ok_or("Pick a format.")?;
            params["from"] = json!(from);
            params["format"] = json!(format);
        }
    }
    if t.with_agent {
        params["agent"] = json!(agent(state));
    }
    if let Some(p) = t.permission {
        params["permission"] = json!(p);
    }
    Ok(params)
}

/// "Transfer": a reason not to, the dangerous-mode question, or the request.
fn submit(state: &mut UiState, actions: &mut Vec<Action>) {
    match request(state) {
        Err(e) => state.transfer.error = Some(e),
        Ok(_) if permission(state).is_dangerous() && state.defaults.confirm_dangerous => {
            state.transfer.error = None;
            state.transfer.confirming = true;
            state.transfer.dont_ask = false;
        }
        Ok(params) => {
            state.transfer.error = None;
            state.transfer.sending = true;
            actions.push(Action::Transfer(params));
        }
    }
}

pub fn show(ui: &mut egui::Ui, state: &mut UiState, thumbs: &mut Thumbnails, actions: &mut Vec<Action>) {
    let t = TOKENS;
    ui.horizontal(|ui| {
        ui.label(RichText::new("Transfer between apps").heading().strong());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.small_button("Refresh").on_hover_text("Asks the apps again what is open.").clicked() {
                state.transfer.asked.clear();
            }
            ui.label(RichText::new("Export from one app, import into another, through the exchange folder").size(12.0).color(t.muted));
        });
    });
    ui.add_space(10.0);
    if installed(state).is_empty() {
        ui.label(RichText::new("No app is installed; install them on the Apps screen.").color(t.muted));
        return;
    }
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        let width = ui.available_width();
        let card = ((width - PIPE_WIDTH - 24.0) / 2.0).max(220.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            ui.allocate_ui_with_layout(Vec2::new(card, 0.0), Layout::top_down(Align::Min), |ui| source_card(ui, state));
            ui.allocate_ui_with_layout(Vec2::new(PIPE_WIDTH, 0.0), Layout::top_down(Align::Center), |ui| pipe(ui, state));
            ui.allocate_ui_with_layout(Vec2::new(card, 0.0), Layout::top_down(Align::Min), |ui| destination_card(ui, state, actions));
        });
        ui.add_space(12.0);
        result(ui, state, thumbs);
    });
    if state.transfer.confirming {
        match crate::prompt_bar::ask_dangerous(ui.ctx(), "craftcrew-transfer-dangerous", &mut state.transfer.dont_ask, "Transfer without asking") {
            Some(true) => {
                if state.transfer.dont_ask {
                    state.defaults.confirm_dangerous = false;
                    actions.push(Action::SetConfig("confirm_dangerous".into(), "false".into()));
                }
                state.transfer.confirming = false;
                if let Ok(params) = request(state) {
                    state.transfer.sending = true;
                    actions.push(Action::Transfer(params));
                }
            }
            Some(false) => state.transfer.confirming = false,
            None => {}
        }
    }
}

fn card_frame() -> Frame {
    let t = TOKENS;
    Frame::NONE.fill(t.panel).stroke(Stroke::new(1.0, t.line)).corner_radius(CornerRadius::same(9)).inner_margin(Margin::same(12))
}

/// `FROM`, `FORMAT`, … (the sketch's labels).
fn caption(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text.to_uppercase()).size(11.0).color(TOKENS.muted));
}

/// The app's monogram, its name as a menu of the installed apps, and a line under it.
fn app_head(ui: &mut egui::Ui, id: &str, app: CraftApp, apps: &[CraftApp], sub: &str) -> Option<CraftApp> {
    let t = TOKENS;
    let mut picked = None;
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
        ui.painter().rect_filled(rect, CornerRadius::same(7), t.raised);
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, mark(app), FontId::monospace(12.0), t.text);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let mut chosen = app;
            egui::ComboBox::from_id_salt(id).selected_text(RichText::new(app.display_name()).strong()).show_ui(ui, |ui| {
                for a in apps {
                    ui.selectable_value(&mut chosen, *a, a.display_name());
                }
            });
            if chosen != app {
                picked = Some(chosen);
            }
            ui.label(RichText::new(sub).size(11.5).color(t.muted));
        });
    });
    picked
}

/// A row of a list: chosen ones framed in the accent, `right` muted at the end.
fn option_row(ui: &mut egui::Ui, text: &str, right: &str, on: bool, enabled: bool) -> egui::Response {
    let t = TOKENS;
    let stroke = Stroke::new(1.0, if on { t.accent } else { t.line });
    let fill = if on { t.accent.gamma_multiply(0.10) } else { Color32::TRANSPARENT };
    let inner =
        Frame::NONE.fill(fill).stroke(stroke).corner_radius(CornerRadius::same(RADIUS)).inner_margin(Margin::symmetric(8, 6)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(text).color(if enabled { t.text } else { t.muted }));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new(right).size(11.5).color(t.muted));
                });
            });
        });
    let response = ui.interact(inner.response.rect, ui.id().with(("option", text)), if enabled { Sense::click() } else { Sense::hover() });
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::RadioButton, enabled, on, text));
    response
}

fn source_card(ui: &mut egui::Ui, state: &mut UiState) {
    let t = TOKENS;
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.set_min_height(250.0);
        ui.spacing_mut().item_spacing.y = 8.0;
        caption(ui, "From");
        if let Some(file) = state.transfer.file.clone() {
            let name = std::path::Path::new(&file).file_name().and_then(|n| n.to_str()).unwrap_or(&file).to_owned();
            ui.label(RichText::new("File from a task").strong());
            option_row(ui, &name, "file", true, true).on_hover_text(&file);
            if ui.small_button("Transfer from an app").on_hover_text("Instead of the file, the active document of an app.").clicked() {
                state.transfer.clear_file();
            }
        } else if let Some(app) = from(state) {
            if let Some(picked) = app_head(ui, "transfer-from", app, &installed(state), "open documents") {
                state.transfer.from = Some(picked);
                state.transfer.format = None;
            }
            documents(ui, state.transfer.options.get(&app));
        }
        ui.add_space(2.0);
        caption(ui, "Format");
        let offered = formats(state);
        let chosen = format(state);
        if offered.is_empty() {
            ui.label(RichText::new("Waiting for what the app exports…").size(12.0).color(t.muted));
        }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
            let fixed = state.transfer.file.is_some();
            for f in &offered {
                let on = chosen.as_deref() == Some(f.as_str());
                let text = RichText::new(f.to_uppercase()).size(12.0).color(if on { t.text } else { t.muted });
                let chip = egui::Button::selectable(on, text)
                    .fill(if on { t.accent.gamma_multiply(0.14) } else { Color32::TRANSPARENT })
                    .stroke(Stroke::new(1.0, if on { t.accent } else { t.line }))
                    .corner_radius(CornerRadius::same(255));
                let response = ui.add_enabled(!fixed, chip);
                if fixed {
                    response.on_disabled_hover_text("The format is the file's format.");
                } else if response.clicked() {
                    state.transfer.format = Some(f.clone());
                }
            }
        });
    });
}

/// The open documents of the source; the active one is what is exported.
fn documents(ui: &mut egui::Ui, options: Option<&TransferOptions>) {
    let t = TOKENS;
    let Some(o) = options else {
        ui.label(RichText::new("Asking the app what is open…").size(12.0).color(t.muted));
        return;
    };
    for d in &o.documents {
        let right = document_note(d);
        option_row(ui, &d.title, &right, d.active, false).on_hover_text(if d.active {
            "This document is exported."
        } else {
            "The active document is exported; pick this one in the app first."
        });
    }
    if let Some(note) = &o.documents_note {
        ui.label(RichText::new(note).size(12.0).color(t.muted));
    } else if o.documents.len() > 1 {
        ui.label(RichText::new("The active document is exported.").size(11.5).color(t.muted));
    }
}

fn document_note(d: &OpenDocument) -> String {
    let mut parts = Vec::new();
    if d.active {
        parts.push("active".to_owned());
    } else if let Some(size) = &d.size {
        parts.push(size.clone());
    }
    if d.dirty {
        parts.push("unsaved".into());
    }
    parts.join(" · ")
}

/// Between the cards: the exchange folder, how, with which agent and mode.
fn pipe(ui: &mut egui::Ui, state: &mut UiState) {
    let t = TOKENS;
    ui.set_width(PIPE_WIDTH);
    ui.spacing_mut().item_spacing.y = 10.0;
    ui.add_space(40.0);
    // The arrow (the font has no `→` at this size).
    let (rect, _) = ui.allocate_exact_size(Vec2::new(64.0, 22.0), Sense::hover());
    let (a, b) = (rect.left_center(), rect.right_center());
    let stroke = Stroke::new(2.5, t.accent);
    ui.painter().line_segment([a, b], stroke);
    ui.painter().line_segment([b, b + Vec2::new(-10.0, -7.0)], stroke);
    ui.painter().line_segment([b, b + Vec2::new(-10.0, 7.0)], stroke);
    ui.label(RichText::new("~/CraftCrew/exchange").font(FontId::monospace(11.5)).color(t.text));
    let ways = [(false, "Without AI", None), (true, "With an agent", None)];
    if let Some(with_agent) = segmented(ui, &ways, state.transfer.with_agent) {
        state.transfer.with_agent = with_agent;
    }
    if state.transfer.with_agent {
        let agents = [(AgentKind::Claude, "Claude", None), (AgentKind::Codex, "Codex", None)];
        if let Some(a) = segmented(ui, &agents, agent(state)) {
            state.transfer.agent = Some(a);
        }
    }
    let mut mode = permission(state);
    if permission_select(ui, "transfer", &mut mode).changed() {
        state.transfer.permission = Some(mode);
    }
    let how = if state.transfer.with_agent {
        "An agent (\"one agent for all\") works in both apps and checks with screenshots."
    } else {
        "App commands, without an agent; every step goes through the permission mode."
    };
    ui.label(RichText::new(how).size(11.5).color(t.muted));
}

fn destination_card(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.set_min_height(250.0);
        ui.spacing_mut().item_spacing.y = 8.0;
        caption(ui, "To");
        let Some(app) = to(state) else { return };
        let options = state.transfer.options.get(&app);
        let active = options.and_then(|o| o.documents.iter().find(|d| d.active)).map(|d| d.title.clone());
        let sub = match (&active, options) {
            (Some(title), _) => title.clone(),
            (None, Some(_)) => "no open document".to_owned(),
            (None, None) => "…".to_owned(),
        };
        if let Some(picked) = app_head(ui, "transfer-to", app, &installed(state), &sub) {
            state.transfer.to = Some(picked);
            state.transfer.as_ = None;
        }
        let chosen = action(state);
        let with_agent = state.transfer.with_agent;
        for (as_, label) in [(TransferAs::Place, "Place into document"), (TransferAs::Open, "Open as new document")] {
            let why = unsupported(state, as_).map(str::to_owned);
            let right = match (&why, as_) {
                (Some(_), _) if !with_agent => "with an agent".to_owned(),
                (_, TransferAs::Place) => active.clone().unwrap_or_default(),
                (_, TransferAs::Open) => String::new(),
            };
            let mut response = option_row(ui, label, &right, chosen == as_, true);
            if let Some(why) = &why {
                response = response.on_hover_text(format!("Not possible without AI: {why}"));
            }
            if response.clicked() {
                state.transfer.as_ = Some(as_);
            }
        }
        if !with_agent && let Some(why) = unsupported(state, chosen) {
            ui.label(RichText::new(format!("Not possible without AI ({why}); an agent will do the transfer.")).size(11.5).color(t.warn));
        }
        ui.add_space(4.0);
        let dangerous = permission(state).is_dangerous();
        ui.horizontal(|ui| {
            let sending = state.transfer.sending;
            let label = if sending { "Transferring…" } else { "Transfer" };
            let button = egui::Button::new(RichText::new(label).strong().color(t.on_accent))
                .fill(if dangerous { t.danger } else { t.accent })
                .corner_radius(CornerRadius::same(7));
            let enabled = !sending && state.connection.shows_content();
            let hint = match request(state) {
                Ok(_) => format!("Runs the transfer in \"{}\" mode.", permission(state).label()),
                Err(e) => e,
            };
            if ui.add_enabled(enabled, button).on_hover_text(hint).clicked() {
                submit(state, actions);
            }
        });
        if dangerous {
            ui.label(RichText::new(DANGER_NOTE).size(11.5).color(t.danger)).on_hover_text(DANGEROUS_TOOLTIP);
        }
        if let Some(error) = &state.transfer.error {
            ui.label(RichText::new(error).size(12.0).color(t.danger));
        }
    });
}

/// The transfer started last: its task, its end, the destination's screenshot.
fn result(ui: &mut egui::Ui, state: &mut UiState, thumbs: &mut Thumbnails) {
    let t = TOKENS;
    let Some(r) = state.transfer.result.clone() else { return };
    let mut open = false;
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 6.0;
        caption(ui, "Result");
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 14.0;
            let (rect, response) = ui.allocate_exact_size(SHOT_SIZE, Sense::click());
            ui.painter().rect(rect, CornerRadius::same(RADIUS), t.bg, Stroke::new(1.0, t.line), egui::StrokeKind::Inside);
            match r.screenshot.as_deref().and_then(|p| thumbs.get(ui.ctx(), p)) {
                Some(texture) => {
                    let inner = rect.shrink(1.0);
                    let uv = crate::apps_screen::cover_uv(texture.size_vec2(), inner.size());
                    egui::Image::new((texture.id(), inner.size())).uv(uv).corner_radius(CornerRadius::same(RADIUS - 1)).paint_at(ui, inner);
                }
                None => {
                    let text = if r.task.state.is_terminal() { "no screenshot" } else { "the destination's screenshot is coming…" };
                    ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, FontId::proportional(12.0), t.muted);
                }
            }
            let name = format!("Screenshot from {}", r.to.display_name());
            response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &name));
            if response.on_hover_text(format!("{name} — click to open the task")).clicked() {
                open = true;
            }
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&r.task.title).strong());
                    let color = match r.task.state {
                        TaskState::Done => t.ok,
                        TaskState::Failed | TaskState::Cancelled => t.danger,
                        TaskState::WaitingApproval | TaskState::Limited => t.warn,
                        _ => t.muted,
                    };
                    ui.label(RichText::new(r.task.state.label()).color(color));
                });
                let who = match r.task.agent {
                    Some(a) => format!("{} · {}", crate::state::agent_name(a), r.task.permission.label()),
                    None => format!("without AI · {}", r.task.permission.label()),
                };
                ui.label(RichText::new(format!("task {} · {who}", r.task.id)).size(12.0).color(t.muted));
                if let Some(why) = &r.agent_reason {
                    ui.label(RichText::new(format!("An agent does it: {why}.")).size(12.0).color(t.warn));
                }
                if let Some(text) = &r.text {
                    let color = if r.task.state == TaskState::Failed { t.danger } else { t.text };
                    ui.label(RichText::new(text).size(12.5).color(color));
                }
                if ui.button("Open task").clicked() {
                    open = true;
                }
            });
        });
    });
    if open {
        state.open_task = Some(r.task.id.clone());
        state.screen = Screen::Tasks;
    }
}
