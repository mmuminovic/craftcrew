//! The Transfer screen (the redesign's `04-transfer`): the active document of one app, or a file a
//! task made ("Transfer to…" on the Tasks screen), into another app through `~/CraftCrew/exchange`.
//!
//! - **1 From**: the app (a select with its tile), its state, its open documents
//!   (`transfer.options` → the app's `ui.inspect`; the active one is what is exported) and the
//!   formats its adapter exports as chips; or the chosen file.
//! - Between the cards: a dashed connector, the exchange folder, "Without AI" / "With an agent" and
//!   the agent.
//! - **2 To**: the app and, under "Then", what to do there as radio cards: "Open as new document"
//!   or "Place into document". One the app cannot do without AI says so; the daemon then gives it
//!   to an agent.
//! - A summary bar ("VectorCraft → PNG → PhotoCraft, new document") with `PermissionSelect` and
//!   "Transfer" → `transfer`; under "Recent transfers" the task doing it, its end and the
//!   screenshot of the destination, as they are pushed.

use std::collections::{BTreeMap, BTreeSet};

use craftcrew_proto::ipc::{OpenDocument, TaskSummary, TransferOptions, TransferStarted};
use craftcrew_proto::{AgentEvent, AgentKind, CraftApp, PermissionMode, TaskState, TransferAs};
use egui::{Align, Align2, Color32, CornerRadius, Frame, Layout, Margin, Rect, Sense, Stroke, StrokeKind, Vec2, pos2, vec2};
use serde_json::{Value, json};

use crate::icons::{self, Icon};
use crate::kit::{self, Button, Chip, Mark, Tone};
use crate::permission_select::permission_select;
use crate::shell::Action;
use crate::state::{Screen, UiState};
use crate::theme::{RADIUS, TOKENS, font, mix};
use crate::thumbs::Thumbnails;

/// Between the two cards.
const PIPE_WIDTH: f32 = 240.0;
/// The destination's screenshot in the result.
const SHOT_SIZE: Vec2 = Vec2::new(220.0, 138.0);
/// The cards' least height, so both line up.
const CARD_HEIGHT: f32 = 300.0;
/// Below this width of the screen the two cards do not fit side by side with the way between
/// them (a window about 1100 wide with the menu open): they stack.
const STACK_BELOW: f32 = 840.0;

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
    let mut refresh = false;
    kit::page_header(ui, "Transfer between apps", Some("Export from one app and open it in another, through the exchange folder."), |ui| {
        refresh = ui.add(Button::ghost("Refresh").icon(Icon::Refresh)).on_hover_text("Asks the apps again what is open.").clicked();
    });
    if refresh {
        state.transfer.asked.clear();
    }
    if installed(state).is_empty() {
        kit::card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            kit::empty_state(ui, Icon::Grid, "No app is installed", "Install the apps on the Apps screen, then move files between them here.");
        });
        return;
    }
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        let width = ui.available_width();
        if width < STACK_BELOW {
            // A narrow window: "From", the way and "To" one under another, each as wide as the screen.
            ui.allocate_ui_with_layout(Vec2::new(width, 0.0), Layout::top_down(Align::Min), |ui| source_card(ui, state, 0.0));
            ui.allocate_ui_with_layout(Vec2::new(width, 0.0), Layout::top_down(Align::Center), |ui| {
                ui.allocate_ui_with_layout(Vec2::new(PIPE_WIDTH, 0.0), Layout::top_down(Align::Center), |ui| pipe(ui, state, true));
            });
            ui.allocate_ui_with_layout(Vec2::new(width, 0.0), Layout::top_down(Align::Min), |ui| destination_card(ui, state, 0.0));
        } else {
            let card = (width - PIPE_WIDTH - 32.0) / 2.0;
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 16.0;
                ui.allocate_ui_with_layout(Vec2::new(card, 0.0), Layout::top_down(Align::Min), |ui| source_card(ui, state, CARD_HEIGHT));
                ui.allocate_ui_with_layout(Vec2::new(PIPE_WIDTH, CARD_HEIGHT), Layout::top_down(Align::Center), |ui| pipe(ui, state, false));
                ui.allocate_ui_with_layout(Vec2::new(card, 0.0), Layout::top_down(Align::Min), |ui| destination_card(ui, state, CARD_HEIGHT));
            });
        }
        ui.add_space(16.0);
        summary(ui, state, actions);
        ui.add_space(16.0);
        recent(ui, state, thumbs);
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

/// A card's title with its number in a violet circle ("1 From").
pub(crate) fn numbered(ui: &mut egui::Ui, n: u8, title: &str) {
    let t = TOKENS;
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::hover());
        ui.painter().circle_filled(rect.center(), 12.0, t.accent);
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            n.to_string(),
            egui::FontId::new(12.0, crate::theme::weight::semibold()),
            Color32::WHITE,
        );
        ui.add_space(2.0);
        ui.label(kit::text(title, font::subheading(), t.text));
    });
}

/// A line with an info icon in front (the app's state under its select).
fn state_line(ui: &mut egui::Ui, text: &str) {
    let t = TOKENS;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        icons::show(ui, Icon::Info, 14.0, t.faint);
        ui.label(kit::text(text, font::small(), t.muted));
    });
}

/// The app as a select (its tile, its name, a chevron); the menu lists `apps`.
pub(crate) fn app_select(ui: &mut egui::Ui, id: &str, app: CraftApp, apps: &[CraftApp], height: f32) -> Option<CraftApp> {
    let t = TOKENS;
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::ComboBox, true, app.display_name()));
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(RADIUS + 2), if response.hovered() { t.hover } else { t.raised });
    painter.rect_stroke(rect, CornerRadius::same(RADIUS + 2), Stroke::new(1.0, t.line_strong), StrokeKind::Inside);
    let tile = (height * 0.46).round();
    kit::paint_app_tile(painter, Rect::from_min_size(pos2(rect.left() + 10.0, rect.center().y - tile / 2.0), Vec2::splat(tile)), app);
    let name_font = if height >= 40.0 { egui::FontId::new(15.0, egui::FontFamily::Proportional) } else { font::body() };
    painter.text(pos2(rect.left() + 20.0 + tile, rect.center().y), Align2::LEFT_CENTER, app.display_name(), name_font, t.text);
    icons::paint(painter, Rect::from_center_size(pos2(rect.right() - 20.0, rect.center().y), Vec2::splat(16.0)), Icon::ChevronDown, t.muted, 1.6);
    let mut picked = None;
    egui::Popup::menu(&response).id(ui.id().with(("app-select", id))).show(|ui| {
        ui.set_min_width(rect.width() - 12.0);
        for a in apps {
            let (row, item) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::click());
            item.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, *a == app, a.display_name()));
            if item.hovered() || *a == app {
                ui.painter().rect_filled(row, CornerRadius::same(RADIUS), if *a == app { mix(t.accent, t.raised, 0.18) } else { t.hover });
            }
            kit::paint_app_tile(ui.painter(), Rect::from_min_size(pos2(row.left() + 8.0, row.center().y - 10.0), Vec2::splat(20.0)), *a);
            ui.painter().text(pos2(row.left() + 38.0, row.center().y), Align2::LEFT_CENTER, a.display_name(), font::body(), t.text);
            if item.clicked() {
                if *a != app {
                    picked = Some(*a);
                }
                ui.close();
            }
        }
    });
    picked
}

/// A compact row of a list (an open document, the chosen file): a dot when it is the one used,
/// `right` quiet at the end.
fn document_row(ui: &mut egui::Ui, text: &str, right: &str, on: bool) -> egui::Response {
    let t = TOKENS;
    // The highlight goes behind the row, so it is reserved before the row is drawn.
    let background = ui.painter().add(egui::Shape::Noop);
    let response = ui
        .horizontal(|ui| {
            ui.set_min_height(28.0);
            ui.spacing_mut().item_spacing.x = 8.0;
            let (dot, _) = ui.allocate_exact_size(vec2(8.0, 8.0), Sense::hover());
            ui.painter().circle_filled(dot.center(), 3.5, if on { t.accent_text } else { t.line_strong });
            ui.label(kit::text(text, font::body(), if on { t.text } else { t.muted }));
            if !right.is_empty() {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add_space(8.0);
                    ui.label(kit::text(right, font::caption_regular(), t.faint));
                });
            }
        })
        .response;
    if on {
        let rect = response.rect.expand2(vec2(6.0, 0.0));
        ui.painter().set(background, egui::epaint::RectShape::filled(rect, CornerRadius::same(RADIUS), mix(t.accent, t.panel, 0.14)));
    }
    let row = ui.interact(response.rect, ui.id().with(("document", text)), Sense::hover());
    row.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::RadioButton, false, on, text));
    row
}

/// A radio card of "Then": its title, a line under it, a badge for what needs an agent.
fn radio_card(ui: &mut egui::Ui, title: &str, sub: &str, on: bool, note: Option<&str>) -> egui::Response {
    let t = TOKENS;
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 58.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, title));
    let (fill, stroke) = if on {
        (mix(t.accent, t.panel, 0.14), mix(t.accent, t.bg, 0.8))
    } else {
        (if response.hovered() { t.raised } else { t.panel }, t.line_strong)
    };
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(10), fill);
    painter.rect_stroke(rect, CornerRadius::same(10), Stroke::new(1.0, stroke), StrokeKind::Inside);
    let dot = pos2(rect.left() + 26.0, rect.center().y);
    if on {
        painter.circle_filled(dot, 8.0, t.accent);
        painter.circle_filled(dot, 3.0, Color32::WHITE);
    } else {
        painter.circle_filled(dot, 8.0, t.raised);
        painter.circle_stroke(dot, 7.5, Stroke::new(1.0, t.line_strong));
    }
    painter.text(pos2(rect.left() + 48.0, rect.top() + 11.0), Align2::LEFT_TOP, title, font::body_strong(), t.text);
    painter.text(pos2(rect.left() + 48.0, rect.bottom() - 11.0), Align2::LEFT_BOTTOM, kit::middle_truncate(sub, 60), font::small(), t.muted);
    if let Some(note) = note {
        let area = Rect::from_min_max(pos2(rect.right() - 160.0, rect.top() + 8.0), pos2(rect.right() - 10.0, rect.top() + 32.0));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(area).layout(Layout::right_to_left(Align::Min)));
        kit::badge_on(&mut child, Tone::Neutral, Mark::Dot, note, fill);
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// How the source is used: open, or started by the transfer.
fn source_state(state: &UiState, app: CraftApp) -> &'static str {
    if state.app(app).running { "Running · uses the open document" } else { "Not running · the transfer starts it · uses the open document" }
}

fn source_card(ui: &mut egui::Ui, state: &mut UiState, min_height: f32) {
    let t = TOKENS;
    kit::card().inner_margin(Margin::same(20)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.set_min_height(min_height);
        ui.spacing_mut().item_spacing.y = 10.0;
        numbered(ui, 1, "From");
        if let Some(file) = state.transfer.file.clone() {
            let name = std::path::Path::new(&file).file_name().and_then(|n| n.to_str()).unwrap_or(&file).to_owned();
            ui.horizontal(|ui| {
                kit::file_tile(ui, &name, false, 28.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.label(kit::text("File from a task", font::body_strong(), t.text));
                    ui.label(kit::text("moved as it is, in its own format", font::caption_regular(), t.faint));
                });
            });
            document_row(ui, &name, "file", true).on_hover_text(&file);
            if ui
                .add(Button::secondary("Transfer from an app").icon(Icon::Grid).small())
                .on_hover_text("Instead of the file, the active document of an app.")
                .clicked()
            {
                state.transfer.clear_file();
            }
        } else if let Some(app) = from(state) {
            if let Some(picked) = app_select(ui, "transfer-from", app, &installed(state), 48.0) {
                state.transfer.from = Some(picked);
                state.transfer.format = None;
            }
            state_line(ui, source_state(state, app));
            documents(ui, state.transfer.options.get(&app));
        }
        ui.add_space(4.0);
        kit::caption(ui, "Format");
        let offered = formats(state);
        let chosen = format(state);
        if offered.is_empty() {
            ui.label(kit::text("Waiting for what the app exports…", font::small(), t.muted));
        }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
            let fixed = state.transfer.file.is_some();
            for f in &offered {
                let on = chosen.as_deref() == Some(f.as_str());
                let response = ui.add_enabled(!fixed, Chip::new(f.to_uppercase()).selected(on).height(30.0));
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
        ui.label(kit::text("Asking the app what is open…", font::small(), t.muted));
        return;
    };
    if !o.documents.is_empty() {
        ui.spacing_mut().item_spacing.y = 0.0;
        for d in &o.documents {
            let right = document_note(d);
            document_row(ui, &d.title, &right, d.active).on_hover_text(if d.active {
                "This document is exported."
            } else {
                "The active document is exported; pick this one in the app first."
            });
        }
        ui.spacing_mut().item_spacing.y = 10.0;
    }
    if let Some(note) = &o.documents_note {
        ui.label(kit::text(note, font::small(), t.muted));
    } else if o.documents.len() > 1 {
        ui.label(kit::text("The active document is exported.", font::caption_regular(), t.faint));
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

/// Between the cards: a dashed line with a round arrow, the exchange folder, how and with which
/// agent.
fn pipe(ui: &mut egui::Ui, state: &mut UiState, stacked: bool) {
    let t = TOKENS;
    ui.set_width(PIPE_WIDTH);
    ui.spacing_mut().item_spacing.y = 12.0;
    // Beside the cards it sits at the height of their app rows; between stacked cards it needs
    // only a little air.
    ui.add_space(if stacked { 4.0 } else { 84.0 });
    let (rect, _) = ui.allocate_exact_size(vec2(PIPE_WIDTH, 48.0), Sense::hover());
    let painter = ui.painter();
    let cy = rect.center().y;
    // Between stacked cards the way goes down: the arrow alone, no line to the sides.
    let mut x = if stacked { rect.right() } else { rect.left() };
    while x < rect.right() {
        let end = (x + 5.0).min(rect.right());
        if end < rect.center().x - 28.0 || x > rect.center().x + 28.0 {
            painter.line_segment([pos2(x, cy), pos2(end, cy)], Stroke::new(1.5, t.line_strong));
        }
        x += 9.0;
    }
    painter.circle_filled(rect.center(), 24.0, t.raised);
    painter.circle_stroke(rect.center(), 23.5, Stroke::new(1.0, t.line_strong));
    let arrow = if stacked { Icon::ChevronDown } else { Icon::ArrowRight };
    icons::paint(painter, Rect::from_center_size(rect.center(), Vec2::splat(18.0)), arrow, t.accent_text, 2.0);
    Frame::NONE.fill(t.raised).stroke(Stroke::new(1.0, t.line)).corner_radius(CornerRadius::same(6)).inner_margin(Margin::symmetric(10, 4)).show(
        ui,
        |ui| {
            ui.label(kit::text("~/CraftCrew/exchange", font::mono(), t.muted))
                .on_hover_text("Every file moved between apps passes through this folder.");
        },
    );
    let ways = ["Without AI", "With an agent"];
    if let Some(i) = kit::segmented(ui, &ways, usize::from(state.transfer.with_agent)) {
        state.transfer.with_agent = i == 1;
    }
    if state.transfer.with_agent {
        let agents = [AgentKind::Claude, AgentKind::Codex];
        let current = agents.iter().position(|a| *a == agent(state)).unwrap_or(0);
        if let Some(i) = kit::segmented(ui, &["Claude", "Codex"], current) {
            state.transfer.agent = agents.get(i).copied();
        }
    }
    let how = if state.transfer.with_agent { "An agent works in both apps and checks with screenshots" } else { "App commands only, no agent" };
    ui.label(kit::text(how, font::caption_regular(), t.faint));
}

fn destination_card(ui: &mut egui::Ui, state: &mut UiState, min_height: f32) {
    let t = TOKENS;
    kit::card().inner_margin(Margin::same(20)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.set_min_height(min_height);
        ui.spacing_mut().item_spacing.y = 10.0;
        numbered(ui, 2, "To");
        let Some(app) = to(state) else { return };
        let options = state.transfer.options.get(&app);
        let active = options.and_then(|o| o.documents.iter().find(|d| d.active)).map(|d| d.title.clone());
        if let Some(picked) = app_select(ui, "transfer-to", app, &installed(state), 48.0) {
            state.transfer.to = Some(picked);
            state.transfer.as_ = None;
        }
        match (&active, options) {
            (Some(title), _) => {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    icons::show(ui, Icon::Info, 14.0, t.faint);
                    ui.label(kit::text("Open document:", font::small(), t.muted));
                    ui.label(kit::text(title, font::small_strong(), t.text));
                });
            }
            (None, Some(_)) => state_line(ui, "No open document"),
            (None, None) => state_line(ui, "Asking the app what is open…"),
        }
        ui.add_space(4.0);
        kit::caption(ui, "Then");
        ui.spacing_mut().item_spacing.y = 8.0;
        let chosen = action(state);
        let with_agent = state.transfer.with_agent;
        for as_ in [TransferAs::Open, TransferAs::Place] {
            let why = unsupported(state, as_).map(str::to_owned);
            let (title, sub) = match as_ {
                TransferAs::Open => ("Open as new document", format!("Creates a new {} document from the file", app.display_name())),
                TransferAs::Place => (
                    "Place into document",
                    match &active {
                        Some(doc) => format!("Into the open document, {doc}"),
                        None => "Needs an open document".to_owned(),
                    },
                ),
            };
            let note = (why.is_some() && !with_agent).then_some("Needs an agent");
            let mut response = radio_card(ui, title, &sub, chosen == as_, note);
            if let Some(why) = &why {
                response = response.on_hover_text(format!("Not possible without AI: {why}"));
            }
            if response.clicked() {
                state.transfer.as_ = Some(as_);
            }
        }
        if !with_agent && let Some(why) = unsupported(state, chosen) {
            ui.add(
                egui::Label::new(kit::text(format!("Not possible without AI ({why}); an agent will do the transfer."), font::small(), t.warn)).wrap(),
            );
        }
    });
}

/// "VectorCraft → PNG → PhotoCraft new document", the permission mode and "Transfer".
fn summary(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    kit::card().inner_margin(Margin::symmetric(20, 14)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            match (&state.transfer.file, from(state)) {
                (Some(file), _) => {
                    let name = kit::short_name(file).to_owned();
                    kit::file_tile(ui, &name, false, 32.0);
                    ui.label(kit::text(kit::middle_truncate(&name, 28), font::body_strong(), t.text));
                }
                (None, Some(app)) => {
                    kit::app_tile(ui, app, 32.0);
                    ui.label(kit::text(app.display_name(), font::body_strong(), t.text));
                }
                (None, None) => {}
            }
            icons::show(ui, Icon::ArrowRight, 16.0, t.faint);
            if let Some(f) = format(state) {
                Frame::NONE.fill(mix(t.accent, t.panel, 0.22)).corner_radius(CornerRadius::same(6)).inner_margin(Margin::symmetric(10, 4)).show(
                    ui,
                    |ui| {
                        ui.label(kit::text(f.to_uppercase(), egui::FontId::new(12.0, crate::theme::weight::semibold()), t.accent_text));
                    },
                );
                icons::show(ui, Icon::ArrowRight, 16.0, t.faint);
            }
            if let Some(app) = to(state) {
                kit::app_tile(ui, app, 32.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.label(kit::text(app.display_name(), font::body_strong(), t.text));
                    let how = match action(state) {
                        TransferAs::Open => "new document",
                        TransferAs::Place => "into the open document",
                    };
                    ui.label(kit::text(how, font::small(), t.muted));
                });
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let sending = state.transfer.sending;
                let label = if sending { "Transferring…" } else { "Transfer" };
                let enabled = !sending && state.connection.shows_content();
                let hint = match request(state) {
                    Ok(_) => format!("Runs the transfer in \"{}\" mode.", permission(state).label()),
                    Err(e) => e,
                };
                if ui.add_enabled(enabled, Button::primary(label).icon(Icon::Swap).large()).on_hover_text(hint).clicked() {
                    submit(state, actions);
                }
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    ui.label(kit::text("Permission", font::caption_regular(), t.muted));
                    let mut mode = permission(state);
                    if permission_select(ui, "transfer", &mut mode).changed() {
                        state.transfer.permission = Some(mode);
                    }
                });
            });
        });
        if let Some(error) = &state.transfer.error {
            ui.add_space(6.0);
            ui.label(kit::text(error, font::small(), t.danger));
        }
    });
}

/// "Recent transfers": the one started last (its task, its end, the destination's screenshot), or
/// the empty state.
fn recent(ui: &mut egui::Ui, state: &mut UiState, thumbs: &mut Thumbnails) {
    let t = TOKENS;
    let mut open = None;
    kit::card().inner_margin(Margin::same(20)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(kit::text("Recent transfers", font::subheading(), t.text));
        ui.add_space(8.0);
        let Some(r) = state.transfer.result.clone() else {
            ui.add_space(20.0);
            kit::empty_state(ui, Icon::Swap, "No transfers yet", "Files you move between apps show up here, with a link to the result.");
            ui.add_space(20.0);
            return;
        };
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 16.0;
            let (rect, response) = ui.allocate_exact_size(SHOT_SIZE, Sense::click());
            ui.painter().rect(rect, CornerRadius::same(10), t.raised, Stroke::new(1.0, t.line), StrokeKind::Inside);
            match r.screenshot.as_deref().and_then(|p| thumbs.get(ui.ctx(), p)) {
                Some(texture) => {
                    let inner = rect.shrink(1.0);
                    let uv = cover_uv(texture.size_vec2(), inner.size());
                    egui::Image::new((texture.id(), inner.size())).uv(uv).corner_radius(CornerRadius::same(9)).paint_at(ui, inner);
                }
                None => {
                    icons::paint(ui.painter(), Rect::from_center_size(rect.center() - vec2(0.0, 10.0), Vec2::splat(20.0)), Icon::Image, t.faint, 1.6);
                    let text = if r.task.state.is_terminal() { "No screenshot" } else { "The destination's screenshot is coming…" };
                    ui.painter().text(rect.center() + vec2(0.0, 14.0), Align2::CENTER_CENTER, text, font::caption_regular(), t.faint);
                }
            }
            let name = format!("Screenshot from {}", r.to.display_name());
            response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &name));
            if response.on_hover_text(format!("{name} — click to open the task")).clicked() {
                open = Some(r.task.id.clone());
            }
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                ui.horizontal(|ui| {
                    ui.label(kit::text(&r.task.title, font::body_strong(), t.text));
                    kit::state_badge(ui, r.task.state);
                });
                let who = match r.task.agent {
                    Some(a) => format!("{} · {}", crate::state::agent_name(a), r.task.permission.label()),
                    None => format!("without AI · {}", r.task.permission.label()),
                };
                ui.label(kit::text(format!("task {} · {who}", r.task.id), font::small(), t.muted));
                if let Some(why) = &r.agent_reason {
                    ui.label(kit::text(format!("An agent does it: {why}."), font::small(), t.warn));
                }
                if let Some(text) = &r.text {
                    let color = if r.task.state == TaskState::Failed { t.danger } else { t.text };
                    ui.add(egui::Label::new(kit::text(text, font::body(), color)).wrap());
                }
                if ui.add(Button::secondary("Open task").icon(Icon::Tasks).small()).clicked() {
                    open = Some(r.task.id.clone());
                }
            });
        });
    });
    if let Some(id) = open {
        state.open_task = Some(id);
        state.screen = Screen::Tasks;
    }
}

/// The part of an image of `size` that covers `area` (cropped, not stretched).
fn cover_uv(size: Vec2, area: Vec2) -> Rect {
    if size.x <= 0.0 || size.y <= 0.0 || area.x <= 0.0 || area.y <= 0.0 {
        return Rect::from_min_max(egui::Pos2::ZERO, pos2(1.0, 1.0));
    }
    let (image, wanted) = (size.x / size.y, area.x / area.y);
    let (w, h) = if image > wanted { (wanted / image, 1.0) } else { (1.0, image / wanted) };
    Rect::from_center_size(pos2(0.5, 0.5), Vec2::new(w, h))
}
