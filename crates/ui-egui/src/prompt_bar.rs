//! The composer: the next message of the session open on the Sessions screen (or the first one of
//! a new session), at the bottom of the chat column; the other screens have none. After the
//! FigCraft design (`craftcrew-ui.figcraft`) it is one rounded card: the message, the chips (the
//! template chosen, the files and folders), and one row — "+" (its menu: "Add files…", "Add
//! folders…"), the apps (a button whose popover lists them with a check box each,
//! [`app_picker`]), the mode **Talk / Plan first / Work** (Talk: the agent only answers, nothing is
//! made; Work: it tells talk from work itself; Plan first: work in phases), one chip with the
//! agent, its model and effort ("Claude · Default · Effort default", one popover for the three),
//! **⋯ Options** (the prompt template, Fresh start, Auto-accept, Auto-next, the permission mode of
//! this message) and "Send" (⌘ Enter) → `sessions.send` on the right. A session is one agent who
//! uses the apps it needs, so there is no "Both" here (`craftcrew run` and the recipes have it).
//!
//! Above the card, quiet lines: that the next message starts a fresh conversation, why an
//! automatic run stopped, and — amber — that the agents skip every question, with "Change" (the
//! Options). With `confirm_dangerous` on, sending in that mode asks first (with "Don't ask again").

use craftcrew_proto::ipc::AppStatus;
use craftcrew_proto::{AgentKind, CraftApp};
use egui::{
    Align, Color32, CornerRadius, Frame, Key, KeyboardShortcut, Layout, Margin, Modifiers, Rect, RichText, Sense, Stroke, StrokeKind, Vec2, pos2,
    vec2,
};

use crate::icons::{self, Icon};
use crate::kit::{self, Button, IconButton, Tone};
use crate::permission_select::DANGEROUS_TOOLTIP;
use crate::shell::{Action, Pick};
use crate::state::{Screen, UiState};
use crate::theme::{RADIUS, TOKENS, font, mix};

/// What dangerous mode hands the agent CLIs (the Transfer and Recipes screens show it too, and the
/// question before a dangerous run).
pub const DANGER_NOTE: &str = "Dangerously skip permissions: Claude gets --dangerously-skip-permissions, Codex \
--dangerously-bypass-approvals-and-sandbox. The agent does everything without asking, and the task is written to the Audit log.";

/// The slim banner above the composer while dangerous mode is chosen.
pub const DANGER_BANNER: &str = "Skip permissions is on: agents act without asking. Every run is logged in Audit.";

/// The prompt field grows with the text up to this height (about eight lines), then scrolls.
pub const PROMPT_MAX_HEIGHT: f32 = 160.0;

/// ⌘ Enter (Ctrl+Enter elsewhere).
pub const SEND: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Enter);

/// [`SEND`] as people read it.
pub const SEND_KEYS: &str = crate::platform::SEND_KEYS;

/// [`SEND`] as the Send button shows it, as key caps.
const SEND_CAPS: [&str; 2] = crate::platform::enter_caps();

/// The id of the composer's text field (who has the keyboard).
pub const FIELD: &str = "craftcrew-prompt-field";

/// The id of the Options popover (the amber line's "Change" opens it).
const OPTIONS_POPUP: &str = "craftcrew-composer-options";

/// The composer, in the chat column of the Sessions screen.
pub fn composer(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    // Before the text field, or it would take the Enter as a new line.
    let shortcut = ui.input_mut(|i| i.consume_shortcut(&SEND));
    let dangerous = state.prompt_permission().is_dangerous();
    // Work in phases that is going: what a message does now (it answers the planner, or is talk
    // about what waits; deciding is on the cards).
    let project_hint = state.open_project().and_then(crate::phases_view::composer_hint);
    let in_project = project_hint.is_some();
    let hint = if let Some(hint) = project_hint {
        hint
    } else if let Some(t) = state.prompt_template() {
        format!(
            "Describe what you want, in your own words: the agent shapes it into \"{}\". E.g. the product, the brand, the audience, what to stress.",
            t.name
        )
    } else if state.sessions.open.is_some() {
        "Message this session: ask, discuss, or say what to make.".to_owned()
    } else {
        "Start a new session: ask something, think an idea through, or say what to make. Or pick a template in Options.".to_owned()
    };
    ui.spacing_mut().item_spacing.y = 8.0;
    // The quiet lines above the card.
    if let Some(fresh) = crate::sessions_screen::fresh_hint(state) {
        kit::hint_line(ui, Tone::Neutral, Icon::Refresh, fresh, None);
    }
    if let Some(reason) = state.open_project().filter(|p| p.state.is_open()).and_then(|p| p.stopped_reason.clone()) {
        kit::hint_line(ui, Tone::Warning, Icon::Alert, format!("The automatic run stopped: {reason}"), None);
    }
    if dangerous && kit::hint_line(ui, crate::danger_badge::TONE, Icon::Alert, DANGER_BANNER, Some("Change")) {
        egui::Popup::open_id(ui.ctx(), egui::Id::new(OPTIONS_POPUP));
    }
    let field_id = egui::Id::new(FIELD);
    let focused = ui.memory(|m| m.has_focus(field_id));
    let mut send = shortcut;
    let card = Frame::NONE
        .fill(t.panel)
        .stroke(Stroke::new(1.0, if focused { mix(t.accent, t.bg, 0.8) } else { t.line_strong }))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin { left: 16, right: 12, top: 14, bottom: 12 });
    card.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 10.0;
        // A long prompt scrolls instead of pushing the window's content away.
        egui::ScrollArea::vertical().id_salt("craftcrew-prompt-scroll").max_height(PROMPT_MAX_HEIGHT).auto_shrink([false, true]).show(ui, |ui| {
            let field = ui.add(
                egui::TextEdit::multiline(&mut state.prompt.text)
                    .id(field_id)
                    .hint_text(kit::text(hint, font::body(), t.faint))
                    .font(font::body())
                    .desired_rows(2)
                    .desired_width(f32::INFINITY)
                    .frame(egui::Frame::NONE),
            );
            // A new session, or one just opened: the keyboard is here, ready to write.
            if std::mem::take(&mut state.focus_composer) {
                field.request_focus();
            }
        });
        // A big request: work in phases? The line changes the composer's height, which its panel
        // takes from the frame before: the frame is laid out again when it comes or goes.
        let suggest = !state.prompt.plan_first
            && !state.prompt.talk
            && !in_project
            && crate::phases_view::big_request(&state.prompt.text, state.prompt_apps().len());
        let shown_id = egui::Id::new("craftcrew-composer-suggest");
        if ui.data(|d| d.get_temp::<bool>(shown_id)).unwrap_or(false) != suggest {
            ui.data_mut(|d| d.insert_temp(shown_id, suggest));
            ui.ctx().request_discard("the composer's height changed");
        }
        if suggest {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.label(kit::text("Big request — work in phases?", font::small(), t.faint));
                if ui.add(Button::ghost("Use Plan first").small()).on_hover_text(crate::phases_view::PLAN_FIRST_HINT).clicked() {
                    choose_mode(state, Mode::PlanFirst);
                }
            });
        }
        // While work in phases is going a message is an answer or talk: no template, no new plan.
        chips_row(ui, state, !in_project);
        // One row: the material, the apps, the mode, the agent with its model and effort, the
        // Options, and "Send" on the right. On a narrow column the controls wrap onto more rows;
        // Send sits at the right of the last row when it has room there, else on a row of its own.
        let send_width = send_width(ui);
        let right = ui.max_rect().right();
        let end = ui
            .allocate_ui_with_layout(vec2(ui.available_width(), 32.0), Layout::left_to_right(Align::Center).with_main_wrap(true), |ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                material_menu(ui, actions);
                app_picker(ui, state);
                if !in_project {
                    mode_switch(ui, state);
                }
                model_chip(ui, state, actions);
                options(ui, state, in_project, actions).rect
            })
            .inner;
        if right - end.right() >= send_width + 8.0 {
            let place = Rect::from_center_size(pos2(right - send_width / 2.0, end.center().y), vec2(send_width, 36.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(place).layout(Layout::right_to_left(Align::Center)), |ui| {
                send_button(ui, state, dangerous, &mut send);
            });
        } else {
            // A row of Send's height (a layout of its own would take all the height left).
            ui.allocate_ui_with_layout(vec2(ui.available_width(), 36.0), Layout::right_to_left(Align::Center), |ui| {
                send_button(ui, state, dangerous, &mut send);
            });
        }
    });
    if let Some(error) = &state.prompt.error {
        ui.horizontal(|ui| {
            icons::show(ui, Icon::Alert, 14.0, t.danger);
            ui.add(egui::Label::new(kit::text(error, font::small(), t.danger_text)).wrap());
        });
    }
    if send && !state.prompt.sending {
        submit(state, actions);
    }
    confirm(ui.ctx(), state, actions);
}

/// The mode of the next message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Talk only: the agent answers in words, read only and with no app's tools.
    Talk,
    /// Work in phases: a plan first.
    PlanFirst,
    /// The agent tells talk from work itself, and asks before it starts when it is not sure.
    Work,
}

/// The composer's mode now.
pub fn mode(state: &UiState) -> Mode {
    match (state.prompt.talk, state.prompt.plan_first) {
        (true, _) => Mode::Talk,
        (false, true) => Mode::PlanFirst,
        (false, false) => Mode::Work,
    }
}

/// Choose the mode of the next message.
pub fn choose_mode(state: &mut UiState, mode: Mode) {
    state.prompt.talk = mode == Mode::Talk;
    state.prompt.plan_first = mode == Mode::PlanFirst;
    // The user's own choice now, whatever a template turned on.
    state.prompt.plan_first_by_template = false;
    if mode == Mode::Talk {
        // Talk plans nothing and shapes nothing.
        crate::template_picker::clear(state);
    }
}

/// "Talk | Plan first | Work": the mode of the next message, each saying on hover what it does.
fn mode_switch(ui: &mut egui::Ui, state: &mut UiState) {
    let options = [(Mode::Talk, "Talk", None), (Mode::PlanFirst, "Plan first", None), (Mode::Work, "Work", None)];
    if let Some(m) = ui.push_id("composer-mode", |ui| segmented_hinted(ui, &options, mode(state), &MODE_HINTS)).inner {
        choose_mode(state, m);
    }
}

/// What each mode says on hover: Talk, Plan first, Work.
pub const MODE_HINTS: [&str; 3] = [
    "Talk: the agent only answers, read only and with no app's tools; nothing is made or changed.",
    "Plan first: the agent writes a plan of the whole job without touching the apps; you approve it, then the phases run one by one, each stopping with a report.",
    "Work: the agent tells talk from work itself, and when it is not sure it answers and asks before it starts.",
];

/// One chip for the agent, its model and its effort ("Claude · Default · Effort default"); its
/// popover chooses the three: the agent, a model its CLI lists ("Default": Settings, else the
/// CLI's; Claude also a full name typed in), an effort that model takes.
fn model_chip(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let agent = state.prompt_agent();
    let catalog = state.catalog(agent).cloned();
    let model = state.prompt.model.as_deref().map_or_else(|| "Default".to_owned(), |m| crate::model_picker::model_name(catalog.as_ref(), m));
    let effort = state.prompt.effort.as_deref().map_or_else(|| "Effort default".to_owned(), |e| format!("Effort {e}"));
    let label = format!("{} · {model} · {effort}", crate::state::agent_name(agent));
    let galley = ui.painter().layout_no_wrap(label.clone(), font::small_strong(), Color32::PLACEHOLDER);
    let (rect, response) = ui.allocate_exact_size(vec2(12.0 + galley.size().x.min(260.0) + 6.0 + 14.0 + 10.0, 32.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("Model: {label}")));
    let id = egui::Id::new("craftcrew-composer-model");
    let open = egui::Popup::is_id_open(ui.ctx(), id);
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(RADIUS), if open || response.hovered() { t.hover } else { t.raised });
    painter.rect_stroke(rect, CornerRadius::same(RADIUS), Stroke::new(1.0, t.line_strong), StrokeKind::Inside);
    let text = crate::sessions_screen::one_line(ui, &label, font::small_strong(), 260.0);
    ui.painter().galley(pos2(rect.left() + 12.0, rect.center().y - text.size().y / 2.0), text, t.text);
    icons::paint(
        ui.painter(),
        Rect::from_center_size(pos2(rect.right() - 16.0, rect.center().y), Vec2::splat(14.0)),
        Icon::ChevronDown,
        t.muted,
        1.6,
    );
    let response =
        response.on_hover_text("The agent of the next message, its model and how hard it thinks (Settings › Subscriptions has the defaults).");
    if response.clicked() {
        state.want_models(agent, false, actions);
    }
    egui::Popup::menu(&response)
        .id(id)
        .align(egui::RectAlign::TOP_START)
        .align_alternatives(&[egui::RectAlign::BOTTOM_START])
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.set_width(300.0);
            ui.spacing_mut().item_spacing.y = 6.0;
            kit::caption(ui, "Agent");
            agent_switch(ui, state);
            let agent = state.prompt_agent();
            state.want_models(agent, false, actions);
            ui.add_space(4.0);
            kit::caption(ui, "Model");
            model_list(ui, state);
            if let Some(efforts) = effort_options(state) {
                ui.add_space(4.0);
                kit::caption(ui, "Effort");
                let current = state.prompt.effort.clone();
                // "Default (low)": the CLI's own effort for that model, when it says.
                let cli_default = state.catalog(agent).and_then(|c| crate::model_picker::default_effort(c, state.prompt.model.as_deref()));
                let default = cli_default.map_or_else(|| "Default".to_owned(), |e| format!("Default ({e})"));
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                    if ui.add(kit::Chip::new(default).selected(current.is_none()).height(26.0)).clicked() {
                        state.prompt.effort = None;
                    }
                    for e in efforts {
                        if ui.add(kit::Chip::new(e.clone()).selected(current.as_deref() == Some(e.as_str())).height(26.0)).clicked() {
                            state.prompt.effort = Some(e);
                        }
                    }
                });
            }
        });
}

/// The models of the composer's agent as rows: "Default (…)", what its CLI lists, and for Claude
/// "Other…" with a field for a full name.
fn model_list(ui: &mut egui::Ui, state: &mut UiState) {
    let t = TOKENS;
    let agent = state.prompt_agent();
    let defaults = state.agent_defaults.get(&agent).cloned().unwrap_or_default();
    let model_default = if defaults.model.is_empty() { "CLI's".to_owned() } else { defaults.model.clone() };
    let catalog = state.catalogs.get(&agent).cloned();
    let loaded = state.catalog(agent).cloned();
    let current = state.prompt.model.clone();
    egui::ScrollArea::vertical().id_salt("composer-models").max_height(220.0).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        if ui.selectable_label(current.is_none(), format!("Default ({model_default})")).clicked() {
            state.prompt.other_model = false;
            state.prompt.set_model(None, loaded.as_ref());
        }
        match &catalog {
            None | Some(crate::state::Catalog::Loading) => {
                ui.label(kit::text("Loading models…", font::small(), t.muted));
            }
            Some(crate::state::Catalog::Failed(e)) => {
                ui.add(egui::Label::new(kit::text(format!("{e} — `craftcrew doctor`"), font::small(), t.warn_text)).wrap());
            }
            Some(crate::state::Catalog::Loaded(c)) => {
                if let Some(e) = &c.error {
                    ui.add(egui::Label::new(kit::text(format!("{e} — `craftcrew doctor`"), font::small(), t.warn_text)).wrap());
                }
                for m in c.models.iter().take(crate::voice_picker::LIST_MAX) {
                    if ui.selectable_label(current.as_deref() == Some(m.id.as_str()), &m.name).on_hover_text(&m.id).clicked() {
                        state.prompt.other_model = false;
                        state.prompt.set_model(Some(m.id.clone()), loaded.as_ref());
                    }
                }
            }
        }
        if agent == AgentKind::Claude {
            let custom = current.as_deref().is_some_and(|m| !crate::model_picker::listed(loaded.as_ref(), m));
            if ui
                .selectable_label(custom || state.prompt.other_model, "Other…")
                .on_hover_text("A full model name, e.g. claude-opus-4-6-20260101")
                .clicked()
            {
                state.prompt.other_model = true;
            }
            if state.prompt.other_model || custom {
                let mut text = current.clone().unwrap_or_default();
                let field = egui::TextEdit::singleline(&mut text)
                    .hint_text("full model name")
                    .desired_width(f32::INFINITY)
                    .font(font::small())
                    .margin(Margin::symmetric(8, 6));
                if ui.add(field).changed() {
                    let text = text.trim().to_owned();
                    state.prompt.set_model(Some(text).filter(|t| !t.is_empty()), loaded.as_ref());
                }
            }
        }
    });
}

/// The efforts the composer's model takes; `None`: it takes none (its effort is in its name).
fn effort_options(state: &mut UiState) -> Option<Vec<String>> {
    let agent = state.prompt_agent();
    let Some(catalog) = state.catalog(agent).cloned() else { return Some(Vec::new()).filter(|v: &Vec<String>| !v.is_empty()) };
    match crate::model_picker::efforts_for(&catalog, state.prompt.model.as_deref()) {
        Some(efforts) => Some(efforts),
        None => {
            state.prompt.effort = None;
            None
        }
    }
}

/// "⋯ Options": the prompt template, Fresh start, Auto-accept and Auto-next (of the next plan, or
/// of the work in phases that goes on), and the permission mode of this message.
fn options(ui: &mut egui::Ui, state: &mut UiState, in_project: bool, actions: &mut Vec<Action>) -> egui::Response {
    use crate::phases_view::{AUTO_ACCEPT_HINT, AUTO_NEXT_HINT};
    let t = TOKENS;
    let id = egui::Id::new(OPTIONS_POPUP);
    let open = egui::Popup::is_id_open(ui.ctx(), id);
    let chosen = state.prompt_template().map(|x| x.name.clone());
    let changed = chosen.is_some() || state.prompt.fresh || state.prompt.permission.is_some();
    let galley = ui.painter().layout_no_wrap("Options".to_owned(), font::small_strong(), Color32::PLACEHOLDER);
    let (rect, response) = ui.allocate_exact_size(vec2(12.0 + 16.0 + 6.0 + galley.size().x + 12.0, 32.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Options"));
    let painter = ui.painter();
    if open || response.hovered() {
        painter.rect_filled(rect, CornerRadius::same(RADIUS), t.hover);
    }
    painter.rect_stroke(rect, CornerRadius::same(RADIUS), Stroke::new(1.0, t.line_strong), StrokeKind::Inside);
    icons::paint(painter, Rect::from_center_size(pos2(rect.left() + 20.0, rect.center().y), Vec2::splat(16.0)), Icon::More, t.muted, 1.6);
    painter.galley(pos2(rect.left() + 34.0, rect.center().y - galley.size().y / 2.0), galley, t.text);
    if changed {
        painter.circle_filled(pos2(rect.right() - 6.0, rect.top() + 6.0), 3.0, t.accent_text);
    }
    let response = response.on_hover_text("The template, Fresh start, Auto-accept and Auto-next, and the permission mode of this message.");
    let mut open_templates = false;
    egui::Popup::menu(&response)
        .id(id)
        .align(egui::RectAlign::TOP_END)
        .align_alternatives(&[egui::RectAlign::TOP_START, egui::RectAlign::BOTTOM_END])
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.set_width(340.0);
            ui.spacing_mut().item_spacing.y = 4.0;
            // The template.
            if !in_project && state.sessions.templates.as_ref().is_some_and(|x| !x.is_empty()) {
                let (row, item) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::click());
                let name = chosen.as_deref().map_or_else(|| "Template".to_owned(), |n| format!("Template: {n}"));
                item.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &name));
                if item.hovered() {
                    ui.painter().rect_filled(row, CornerRadius::same(RADIUS), t.hover);
                }
                icons::paint(ui.painter(), Rect::from_center_size(pos2(row.left() + 16.0, row.center().y), Vec2::splat(16.0)), Icon::Layers, t.muted, 1.6);
                ui.painter().text(pos2(row.left() + 34.0, row.center().y), egui::Align2::LEFT_CENTER, "Template", font::body_strong(), t.text);
                let value = chosen.as_deref().map_or("None".to_owned(), |n| kit::middle_truncate(n, 26));
                ui.painter().text(pos2(row.right() - 28.0, row.center().y), egui::Align2::RIGHT_CENTER, value, font::small(), t.faint);
                icons::paint(ui.painter(), Rect::from_center_size(pos2(row.right() - 14.0, row.center().y), Vec2::splat(14.0)), Icon::ChevronRight, t.muted, 1.6);
                if item.on_hover_text(crate::template_picker::HINT).clicked() {
                    open_templates = true;
                }
                ui.add_space(4.0);
            }
            // The switches, each with a line on what it does.
            let switch = |ui: &mut egui::Ui, on: &mut bool, label: &str, help: &str, enabled: bool, hint: &str| -> bool {
                let mut changed = false;
                ui.horizontal(|ui| {
                    ui.set_height(40.0);
                    ui.add_space(6.0);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.label(kit::text(label, font::body_strong(), if enabled { t.text } else { t.faint }));
                        ui.label(kit::text(help, font::caption_regular(), t.faint));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        changed = ui.add_enabled(enabled, |ui: &mut egui::Ui| kit::toggle(ui, on, label)).on_hover_text(hint).on_disabled_hover_text(hint).changed();
                    });
                });
                changed
            };
            if state.sessions.open.is_some() {
                let mut fresh = state.prompt.fresh;
                let hint = "The next message starts a fresh agent conversation, with the session's journal (crew.md), instead of continuing the last one: a smaller context, so every step reads less.";
                if switch(ui, &mut fresh, "Fresh start", "New agent conversation for the next message", true, hint) {
                    state.prompt.fresh = fresh;
                }
            }
            // Auto-accept and Auto-next: of the work in phases that goes on, else of the next plan.
            match state.open_project().filter(|p| p.state.is_open() || p.state == craftcrew_proto::ProjectState::Done).cloned() {
                Some(p) => {
                    let busy = state.sessions.phases.busy;
                    let mut accept = p.auto_accept;
                    if switch(ui, &mut accept, "Auto-accept", "Approve finished phases automatically", !busy, AUTO_ACCEPT_HINT) {
                        state.sessions.phases.busy = true;
                        actions.push(Action::Phases(crate::phases_view::PhasesCall::SetAuto { session: p.session.clone(), auto_accept: Some(accept), auto_next: None }));
                    }
                    let mut next = p.auto_next;
                    if switch(ui, &mut next, "Auto-next", "Start the next phase right away", !busy, AUTO_NEXT_HINT) {
                        state.sessions.phases.busy = true;
                        actions.push(Action::Phases(crate::phases_view::PhasesCall::SetAuto { session: p.session.clone(), auto_accept: None, auto_next: Some(next) }));
                    }
                }
                None => {
                    let plan = state.prompt.plan_first;
                    let why = "With Plan first only.";
                    let mut accept = state.prompt_auto_accept();
                    if switch(ui, &mut accept, "Auto-accept", "Approve finished phases automatically", plan, if plan { AUTO_ACCEPT_HINT } else { why }) {
                        state.prompt.auto_accept = Some(accept);
                    }
                    let mut next = state.prompt_auto_next();
                    if switch(ui, &mut next, "Auto-next", "Start the next phase right away", plan, if plan { AUTO_NEXT_HINT } else { why }) {
                        state.prompt.auto_next = Some(next);
                    }
                }
            }
            // Pictures from a prompt: allowed or not, and how many before it asks.
            crate::generation_view::options(ui, state);
            // The permission mode of this message.
            ui.add_space(4.0);
            let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
            ui.painter().rect_filled(line, CornerRadius::ZERO, t.line);
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.add_space(6.0);
                kit::caption(ui, "Permissions for this message");
            });
            let current = state.prompt_permission();
            for option in crate::permission_select::MODES {
                let selected = option == current;
                let (row, item) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
                item.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, selected, option.label()));
                if selected || item.hovered() {
                    ui.painter().rect_filled(row, CornerRadius::same(RADIUS), if selected { t.accent_soft } else { t.hover });
                }
                let color = if option.is_dangerous() { crate::danger_badge::look().text } else { t.text };
                ui.painter().text(pos2(row.left() + 10.0, row.center().y), egui::Align2::LEFT_CENTER, option.label(), font::body(), color);
                if selected {
                    icons::paint(ui.painter(), Rect::from_center_size(pos2(row.right() - 14.0, row.center().y), Vec2::splat(13.0)), Icon::Check, t.accent_text, 2.0);
                }
                let item = if option.is_dangerous() { item.on_hover_text(DANGEROUS_TOOLTIP) } else { item.on_hover_text(option.description()) };
                if item.clicked() && !selected {
                    state.prompt.permission = Some(option);
                    state.prompt.error = None;
                }
            }
        });
    if open_templates {
        egui::Popup::open_id(ui.ctx(), egui::Id::new(crate::template_picker::OPTIONS_POPUP));
    }
    crate::template_picker::popover_at(state, &response);
    response
}

/// The Send button's width.
const SEND_WIDTH: f32 = if cfg!(target_os = "macos") { 112.0 } else { 128.0 };

/// "+" and its menu: the system's chooser for files or for folders (several at once).
fn material_menu(ui: &mut egui::Ui, actions: &mut Vec<Action>) {
    let add = ui.add(IconButton::new(Icon::Plus, "Add files or folders…").size(32.0)).on_hover_text(
        "Files and folders with the material to work from: the agent reads them and the apps open files from them; results go to the session folder. You can also drop them on the window.",
    );
    egui::Popup::menu(&add).id(ui.id().with("composer-material")).show(|ui| {
        ui.set_max_width(240.0);
        let files = crate::updates_screen::menu_item(ui, Icon::File, "Add files…", true);
        if files.on_hover_text("Choose one or more files: photos, logos, a brief…").clicked() {
            actions.push(Action::PickMaterial(Pick::Files));
            ui.close();
        }
        let folders = crate::updates_screen::menu_item(ui, Icon::Folder, "Add folders…", true);
        if folders.on_hover_text("Choose one or more folders: the agent gets the list of their files.").clicked() {
            actions.push(Action::PickMaterial(Pick::Folders));
            ui.close();
        }
    });
}

/// "Send", which sets `send` when clicked.
fn send_button(ui: &mut egui::Ui, state: &UiState, dangerous: bool, send: &mut bool) {
    let enabled = !state.prompt.sending && state.connection.shows_content();
    let label = if state.prompt.sending { "Sending…".to_owned() } else { format!("Send  {SEND_KEYS}") };
    let hint = format!("Sends the message to the session ({SEND_KEYS}).");
    let button = SendButton { label, title: "Send".to_owned(), sending: state.prompt.sending, dangerous };
    if ui.add_enabled(enabled, button).on_hover_text(hint).clicked() {
        *send = true;
    }
}

/// The red of Send in dangerous mode: deeper than `danger`, so white text reads on it.
const DANGER_FILL: Color32 = Color32::from_rgb(0xdc, 0x35, 0x45);

/// "Send [⌘][↵]": the primary button (red in dangerous mode), the shortcut as key caps; a
/// spinner while sending. Its name stays "Send  ⌘ Enter".
struct SendButton {
    label: String,
    /// What it shows.
    title: String,
    sending: bool,
    dangerous: bool,
}

/// The Send button's width: as wide as its word and the key caps need, at least [`SEND_WIDTH`].
fn send_width(ui: &egui::Ui) -> f32 {
    let words = ui.painter().layout_no_wrap("Send".to_owned(), egui::FontId::new(14.0, crate::theme::weight::semibold()), Color32::PLACEHOLDER);
    SEND_WIDTH.max(words.size().x + 86.0)
}

impl egui::Widget for SendButton {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let t = TOKENS;
        let (rect, response) = ui.allocate_exact_size(vec2(send_width(ui), 36.0), Sense::click());
        let enabled = ui.is_enabled();
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, &self.label));
        if ui.is_rect_visible(rect) {
            let base = if self.dangerous { DANGER_FILL } else { t.accent };
            let fill = if !enabled && !self.sending {
                t.raised
            } else if response.is_pointer_button_down_on() {
                mix(base, Color32::BLACK, 0.85)
            } else if response.hovered() && enabled {
                mix(base, Color32::WHITE, 0.88)
            } else {
                base
            };
            let painter = ui.painter();
            let radius = CornerRadius::same(10);
            painter.rect_filled(rect, radius, fill);
            if enabled || self.sending {
                // A faint light edge: the button sits on the card instead of being cut out of it.
                painter.rect_stroke(rect, radius, Stroke::new(1.0, Color32::from_white_alpha(28)), StrokeKind::Inside);
            }
            let color = if enabled || self.sending { Color32::WHITE } else { t.faint };
            let text = if self.sending { "Sending…" } else { self.title.as_str() };
            let galley = painter.layout_no_wrap(text.to_owned(), egui::FontId::new(14.0, crate::theme::weight::semibold()), color);
            let caps: Vec<_> = if self.sending {
                Vec::new()
            } else {
                SEND_CAPS
                    .iter()
                    .map(|k| {
                        painter.layout_no_wrap((*k).to_owned(), egui::FontId::new(11.0, crate::theme::weight::medium()), color.gamma_multiply(0.9))
                    })
                    .collect()
            };
            let cap_width = |g: &std::sync::Arc<egui::Galley>| (g.size().x + 8.0).max(18.0);
            let lead = if self.sending { 14.0 + 8.0 } else { 0.0 };
            let caps_width: f32 = caps.iter().map(cap_width).sum::<f32>() + 3.0 * caps.len().saturating_sub(1) as f32;
            let content = lead + galley.size().x + if caps.is_empty() { 0.0 } else { 10.0 + caps_width };
            let mut x = rect.center().x - content / 2.0;
            let cy = rect.center().y;
            if self.sending {
                ui.put(Rect::from_min_size(pos2(x, cy - 7.0), Vec2::splat(14.0)), egui::Spinner::new().size(14.0).color(color));
                x += lead;
            }
            let painter = ui.painter();
            painter.galley(pos2(x, cy - galley.size().y / 2.0), galley.clone(), color);
            x += galley.size().x + 10.0;
            let cap_fill = if enabled { Color32::from_black_alpha(48) } else { t.hover };
            for cap in caps {
                let w = cap_width(&cap);
                let cap_rect = Rect::from_min_size(pos2(x, cy - 9.0), vec2(w, 18.0));
                painter.rect_filled(cap_rect, CornerRadius::same(4), cap_fill);
                painter.galley(cap_rect.center() - cap.size() / 2.0, cap, color);
                x += w + 3.0;
            }
        }
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    }
}

/// Claude, Codex (and Antigravity, unless doctor found its CLI missing): the agent of the next message.
fn agent_switch(ui: &mut egui::Ui, state: &mut UiState) {
    let current = state.prompt_agent();
    let gemini_missing = state.agents.iter().any(|a| a.agent == AgentKind::Gemini && a.absent_extra());
    let name = crate::state::agent_name;
    let mut agents = vec![(AgentKind::Claude, name(AgentKind::Claude), None), (AgentKind::Codex, name(AgentKind::Codex), None)];
    if !gemini_missing || current == AgentKind::Gemini {
        agents.push((AgentKind::Gemini, name(AgentKind::Gemini), None));
    }
    // On hover: the CLI each one runs as and the subscription it uses (Antigravity is `agy`).
    let hints: Vec<&str> = agents.iter().map(|(agent, _, _)| crate::state::agent_hint(*agent)).collect();
    if let Some(a) = segmented_hinted(ui, &agents, current, &hints) {
        state.prompt.set_agent(a);
    }
}

/// Under the apps: where the message goes with the apps chosen. In a session with an agent per
/// app, one app goes to that app's agent and several to a coordinator (and none is not sent).
pub fn apps_note(state: &UiState) -> String {
    let apps = state.prompt_apps();
    if state.session_mode() == craftcrew_proto::SessionMode::PerApp {
        return match apps.as_slice() {
            [] => "Agent per app: choose the apps for this message.".to_owned(),
            [app] => format!("Goes to the {} agent.", app.display_name()),
            _ => "A coordinator plans it and the app agents do the steps.".to_owned(),
        };
    }
    if apps.is_empty() {
        "No app chosen: the agent may use any installed app and starts only the ones the message needs.".to_owned()
    } else {
        "The agent may use the chosen apps and starts only the ones the message needs.".to_owned()
    }
}

/// The apps button ("Vc Ph 2 apps ⌄") and its popover: a search field, every app with a check box,
/// its tile and version (one not installed leads to the Apps screen), where the message goes,
/// "N selected · Clear · Done".
fn app_picker(ui: &mut egui::Ui, state: &mut UiState) {
    let t = TOKENS;
    let chosen = state.prompt_apps();
    let label = match chosen.len() {
        0 => "Any app".to_owned(),
        1 => "1 app".to_owned(),
        n => format!("{n} apps"),
    };
    let tiles: Vec<CraftApp> = chosen.iter().copied().take(3).collect();
    let galley = ui.painter().layout_no_wrap(label.clone(), font::body_strong(), Color32::PLACEHOLDER);
    let tiles_w = if tiles.is_empty() { 18.0 } else { tiles.len() as f32 * 18.0 + 2.0 };
    let w = 10.0 + tiles_w + 8.0 + galley.size().x + 6.0 + 16.0 + 10.0;
    let (rect, response) = ui.allocate_exact_size(vec2(w, 32.0), Sense::click());
    let popup_id = ui.id().with("craftcrew-app-picker");
    let open = egui::Popup::is_id_open(ui.ctx(), popup_id);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("Apps: {label}")));
    let painter = ui.painter();
    let fill = if open {
        mix(t.accent, t.panel, 0.18)
    } else if response.hovered() {
        t.hover
    } else {
        t.raised
    };
    painter.rect_filled(rect, CornerRadius::same(RADIUS), fill);
    painter.rect_stroke(rect, CornerRadius::same(RADIUS), Stroke::new(1.0, if open { t.accent } else { t.line_strong }), StrokeKind::Inside);
    let mut x = rect.left() + 10.0;
    if tiles.is_empty() {
        icons::paint(painter, Rect::from_center_size(pos2(x + 8.0, rect.center().y), Vec2::splat(16.0)), Icon::Grid, t.muted, 1.6);
        x += 18.0;
    } else {
        for app in &tiles {
            kit::paint_app_tile(painter, Rect::from_min_size(pos2(x, rect.center().y - 8.0), Vec2::splat(16.0)), *app);
            x += 18.0;
        }
        x += 2.0;
    }
    x += 8.0;
    let gw = galley.size().x;
    painter.galley(pos2(x, rect.center().y - galley.size().y / 2.0), galley, t.text);
    x += gw + 6.0;
    let chevron = if open { Icon::ChevronUp } else { Icon::ChevronDown };
    icons::paint(painter, Rect::from_center_size(pos2(x + 8.0, rect.center().y), Vec2::splat(14.0)), chevron, t.muted, 1.6);
    let response = response.on_hover_text(apps_note(state));
    let mode = state.session_mode();
    let apps: Vec<AppStatus> = CraftApp::ALL.iter().map(|&a| state.app(a)).collect();
    egui::Popup::menu(&response)
        .id(popup_id)
        .align(egui::RectAlign::TOP_START)
        .align_alternatives(&[egui::RectAlign::BOTTOM_START])
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .frame(kit::popup().inner_margin(Margin::same(0)))
        .show(|ui| {
            ui.set_width(360.0);
            ui.spacing_mut().item_spacing.y = 0.0;
            // The header and the search.
            Frame::NONE.inner_margin(Margin { left: 16, right: 16, top: 14, bottom: 10 }).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 10.0;
                ui.horizontal(|ui| {
                    ui.label(kit::text("Apps for this message", font::subheading(), t.text));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let way = if mode == craftcrew_proto::SessionMode::PerApp { "Agent per app" } else { "One agent" };
                        ui.label(kit::text(way, font::small(), t.faint));
                    });
                });
                let search_id = egui::Id::new("craftcrew-app-picker-search");
                let mut query: String = ui.data(|d| d.get_temp(search_id)).unwrap_or_default();
                Frame::NONE
                    .fill(t.bg)
                    .stroke(Stroke::new(1.0, t.line_strong))
                    .corner_radius(CornerRadius::same(RADIUS))
                    .inner_margin(Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            icons::show(ui, Icon::Search, 16.0, t.faint);
                            let field = egui::TextEdit::singleline(&mut query)
                                .id_salt("craftcrew-app-picker-search-field")
                                .hint_text(kit::text("Search apps", font::body(), t.faint))
                                .frame(egui::Frame::NONE)
                                .font(font::body())
                                .desired_width(f32::INFINITY);
                            if ui.add(field).changed() {
                                ui.data_mut(|d| d.insert_temp(search_id, query.clone()));
                            }
                        });
                    });
                let q = query.trim().to_lowercase();
                // The apps, by group (a search shows one list), scrolling when they don't fit.
                egui::ScrollArea::vertical().id_salt("craftcrew-app-picker-list").max_height(420.0).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    for g in craftcrew_proto::AppGroup::ALL {
                        let rows: Vec<&AppStatus> = apps
                            .iter()
                            .filter(|a| a.app.group() == *g)
                            .filter(|a| q.is_empty() || a.app.display_name().to_lowercase().contains(&q))
                            .collect();
                        if rows.is_empty() {
                            continue;
                        }
                        if q.is_empty() {
                            ui.add_space(6.0);
                            ui.label(kit::text(g.label(), font::small_strong(), t.faint));
                            ui.add_space(2.0);
                        }
                        for a in rows {
                            app_row(ui, state, a);
                        }
                    }
                });
            });
            // Where the message goes, and the count.
            let line = ui.available_rect_before_wrap();
            ui.painter().hline(line.x_range(), line.top(), Stroke::new(1.0, t.line_strong));
            Frame::NONE.inner_margin(Margin { left: 16, right: 12, top: 10, bottom: 12 }).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 8.0;
                ui.add(egui::Label::new(kit::text(apps_note(state), font::small(), t.faint)).wrap());
                ui.horizontal(|ui| {
                    let n = state.prompt_apps().len();
                    ui.label(kit::text(format!("{n} selected"), font::body(), t.muted));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.add(Button::primary("Done").small()).clicked() {
                            ui.close();
                        }
                        if ui.add_enabled(n > 0, Button::ghost("Clear").small()).clicked() {
                            state.prompt.apps.clear();
                        }
                    });
                });
            });
        });
}

/// One app in the picker: its check box, tile, name and version; one not installed leads to the
/// Apps screen ("<App> · install").
fn app_row(ui: &mut egui::Ui, state: &mut UiState, a: &AppStatus) {
    let t = TOKENS;
    let name = a.app.display_name();
    // An id of its own: the list is filtered, so its place does not name the app.
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 42.0), Sense::hover());
    let response = ui.interact(rect, egui::Id::new(("craftcrew-app-picker-row", a.app)), Sense::click());
    let on = a.installed && state.prompt.apps.contains(&a.app);
    if a.installed {
        response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, name));
    } else {
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("{name} · install")));
    }
    let painter = ui.painter();
    if response.hovered() {
        painter.rect_filled(rect.expand2(vec2(6.0, 0.0)), CornerRadius::same(RADIUS), t.hover);
    }
    let cy = rect.center().y;
    // The check box.
    let bx = Rect::from_min_size(pos2(rect.left() + 2.0, cy - 9.0), Vec2::splat(18.0));
    if on {
        painter.rect_filled(bx, CornerRadius::same(4), t.accent);
        icons::paint(painter, bx.shrink(3.0), Icon::Check, Color32::WHITE, 2.2);
    } else {
        painter.rect_filled(bx, CornerRadius::same(4), t.raised);
        painter.rect_stroke(bx, CornerRadius::same(4), Stroke::new(1.0, t.line_strong), StrokeKind::Inside);
    }
    kit::paint_app_tile(painter, Rect::from_min_size(pos2(rect.left() + 32.0, cy - 12.0), Vec2::splat(24.0)), a.app);
    let color = if a.installed { t.text } else { t.faint };
    painter.text(pos2(rect.left() + 68.0, cy), egui::Align2::LEFT_CENTER, name, font::body_strong(), color);
    if a.installed {
        let version = a.version.clone().unwrap_or_default();
        painter.text(pos2(rect.right() - 4.0, cy), egui::Align2::RIGHT_CENTER, version, font::mono(), t.faint);
    } else {
        painter.text(pos2(rect.right() - 4.0, cy), egui::Align2::RIGHT_CENTER, "Install…", font::small_strong(), t.accent_text);
    }
    let hint = match (a.installed, on) {
        (false, _) => format!("{name} is not installed; opens the Apps screen."),
        (true, true) => "Chosen; click to leave it out.".to_owned(),
        (true, false) => "Click to let the agent use it.".to_owned(),
    };
    if response.on_hover_text(hint).clicked() {
        if !a.installed {
            state.screen = Screen::Apps;
            ui.close();
        } else if on {
            state.prompt.apps.remove(&a.app);
        } else {
            state.prompt.apps.insert(a.app);
            state.prompt.error = None;
        }
    }
}

/// The chips above the controls: the template chosen (with `template`), then the material — the
/// files and folders chosen, each with "×" (or drop them on the window); "+" adds more.
fn chips_row(ui: &mut egui::Ui, state: &mut UiState, template: bool) {
    let t = TOKENS;
    let template = template && state.prompt.template.is_some();
    if state.prompt.folders.is_empty() && !template {
        return;
    }
    let mut remove = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
        if template {
            crate::template_picker::chip(ui, state);
        }
        for (i, folder) in state.prompt.folders.iter().enumerate() {
            let path = std::path::Path::new(folder);
            let name = path.file_name().map_or_else(|| folder.clone(), |n| n.to_string_lossy().into_owned());
            let (icon, kind) = if path.is_file() { (Icon::File, "File") } else { (Icon::Folder, "Folder") };
            Frame::NONE
                .fill(mix(t.accent, t.panel, 0.14))
                .stroke(Stroke::new(1.0, mix(t.accent, t.bg, 0.55)))
                .corner_radius(CornerRadius::same(14))
                .inner_margin(Margin { left: 10, right: 4, top: 2, bottom: 2 })
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    icons::show(ui, icon, 14.0, t.accent_text);
                    ui.label(kit::text(format!("{kind}: {name}"), font::small_strong(), t.text)).on_hover_text(folder);
                    let x = ui
                        .add(egui::Button::new(RichText::new("×").size(14.0).color(t.muted)).frame(false))
                        .on_hover_text(format!("Remove {folder}"));
                    if x.clicked() {
                        remove = Some(i);
                    }
                });
        }
    });
    if let Some(i) = remove {
        state.prompt.folders.remove(i);
    }
}

/// What sending the prompt asks of the daemon: the next message of the open session (or the
/// first of a new one). Only the Sessions screen has the composer.
fn request(state: &UiState) -> Result<Action, String> {
    if state.screen != Screen::Sessions {
        return Err("Messages go to a session: open the Sessions screen and pick one, or start a new one.".into());
    }
    state.session_request().map(Action::SendSession)
}

/// "Send": a reason not to, the dangerous-mode question, or the request. While work in phases
/// waits for a decision the message goes to the session like any other: the daemon answers it as
/// talk about what waits (deciding is the cards' Approve / Improve / Decline).
pub fn submit(state: &mut UiState, actions: &mut Vec<Action>) {
    match request(state) {
        Err(e) => state.prompt.error = Some(e),
        Ok(_) if state.prompt_permission().is_dangerous() && state.defaults.confirm_dangerous && !state.prompt.talk => {
            state.prompt.error = None;
            state.prompt.confirming = true;
            state.prompt.dont_ask = false;
        }
        Ok(action) => {
            state.prompt.error = None;
            state.prompt.sending = true;
            actions.push(action);
        }
    }
}

/// A segmented control in the style guide's look: options side by side, the chosen one raised; a
/// disabled one (`Some(why)`) says why on hover.
pub(crate) fn segmented<T: Copy + PartialEq>(ui: &mut egui::Ui, options: &[(T, &str, Option<&str>)], selected: T) -> Option<T> {
    segmented_hinted(ui, options, selected, &[])
}

/// [`segmented`] with a line on hover for each option (`hints[i]`, the same order).
pub(crate) fn segmented_hinted<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    options: &[(T, &str, Option<&str>)],
    selected: T,
    hints: &[&str],
) -> Option<T> {
    let t = TOKENS;
    let h = 32.0;
    let galleys: Vec<_> =
        options.iter().map(|(_, label, _)| ui.painter().layout_no_wrap((*label).to_owned(), font::small_strong(), Color32::PLACEHOLDER)).collect();
    let widths: Vec<f32> = galleys.iter().map(|g| g.size().x + 24.0).collect();
    let total = widths.iter().sum::<f32>() + 4.0;
    let (rect, _) = ui.allocate_exact_size(vec2(total, h), Sense::hover());
    let painter = ui.painter().clone();
    painter.rect_filled(rect, CornerRadius::same(RADIUS), t.raised);
    painter.rect_stroke(rect, CornerRadius::same(RADIUS), Stroke::new(1.0, t.line), StrokeKind::Inside);
    let mut x = rect.left() + 2.0;
    let mut picked = None;
    let enabled_ui = ui.is_enabled();
    for (i, ((value, label, disabled), (galley, w))) in options.iter().zip(galleys.into_iter().zip(widths)).enumerate() {
        let seg = Rect::from_min_size(pos2(x, rect.top() + 2.0), vec2(w, h - 4.0));
        let enabled = enabled_ui && disabled.is_none();
        let on = *value == selected;
        let response = ui.interact(seg, ui.id().with(("segmented", *label, i)), if enabled { Sense::click() } else { Sense::hover() });
        response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, enabled, on, *label));
        if on {
            painter.rect_filled(seg, CornerRadius::same(6), t.hover);
            painter.rect_stroke(seg, CornerRadius::same(6), Stroke::new(1.0, t.line_strong), StrokeKind::Inside);
        } else if response.hovered() && enabled {
            painter.rect_filled(seg, CornerRadius::same(6), mix(t.hover, t.raised, 0.5));
        }
        let color = if !enabled {
            mix(t.faint, t.raised, 0.6)
        } else if on {
            t.text
        } else if response.hovered() {
            t.muted
        } else {
            t.faint
        };
        painter.galley(seg.center() - galley.size() / 2.0, galley, color);
        if let Some(why) = disabled {
            response.on_hover_text(*why);
        } else {
            let response = match hints.get(i) {
                Some(hint) if !hint.is_empty() => response.on_hover_text(*hint),
                _ => response,
            };
            if response.clicked() && !on && enabled {
                picked = Some(*value);
            }
        }
        x += w;
    }
    picked
}

/// The question before a dangerous run.
fn confirm(ctx: &egui::Context, state: &mut UiState, actions: &mut Vec<Action>) {
    if !state.prompt.confirming {
        return;
    }
    match ask_dangerous(ctx, "craftcrew-confirm-dangerous", &mut state.prompt.dont_ask, "Send without asking") {
        Some(true) => {
            if state.prompt.dont_ask {
                state.defaults.confirm_dangerous = false;
                actions.push(Action::SetConfig("confirm_dangerous".into(), "false".into()));
            }
            state.prompt.confirming = false;
            if let Ok(action) = request(state) {
                state.prompt.sending = true;
                actions.push(action);
            }
        }
        Some(false) => state.prompt.confirming = false,
        None => {}
    }
}

/// "Run without asking anything?" (with "Don't ask again"), while it is open: `Some(true)`
/// go, `Some(false)` cancelled, `None` not answered yet.
pub(crate) fn ask_dangerous(ctx: &egui::Context, id: &str, dont_ask: &mut bool, go_label: &str) -> Option<bool> {
    let t = TOKENS;
    let (mut close, mut go) = (false, false);
    let modal = egui::Modal::new(egui::Id::new(id)).frame(
        Frame::NONE
            .fill(t.panel)
            .stroke(Stroke::new(1.0, mix(t.danger, t.bg, 0.6)))
            .corner_radius(CornerRadius::same(14))
            .inner_margin(Margin::same(20)),
    );
    let response = modal.show(ctx, |ui| {
        ui.set_max_width(480.0);
        ui.spacing_mut().item_spacing.y = 10.0;
        ui.horizontal(|ui| {
            icons::show(ui, Icon::Alert, 20.0, t.danger);
            ui.label(kit::text("Run without asking anything?", font::heading(), t.text));
        });
        ui.add(egui::Label::new(kit::text(DANGER_NOTE, font::body(), t.muted)).wrap());
        ui.add(egui::Label::new(kit::text(DANGEROUS_TOOLTIP, font::small(), t.faint)).wrap());
        kit::checkbox(ui, dont_ask, "Don't ask again");
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if ui.add(Button::danger(go_label).icon(Icon::Alert)).clicked() {
                go = true;
            }
            if ui.add(Button::secondary("Cancel")).clicked() {
                close = true;
            }
        });
    });
    if go {
        Some(true)
    } else if close || response.should_close() {
        Some(false)
    } else {
        None
    }
}
