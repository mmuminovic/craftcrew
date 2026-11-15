//! The composer: the next message of the session open on the Sessions screen (or the first one of
//! a new session), at the bottom of the chat column; the other screens have none. After the
//! redesign (`craftcrew-redesign.fig` › `01-sessions`, `09-sessions-composer-app-picker`) it is one
//! rounded card: the message; the chips (the template chosen, the files and folders); a row of
//! options — the prompt template ([`crate::template_picker`]: the message is then shaped into its
//! brief), the permission mode (`PermissionSelect`) and the switches "Fresh start", "Plan first",
//! "Auto-accept", "Auto-next" (each with its label, wrapping as one); then the main row with "+"
//! (its menu: "Add files…", "Add folders…"), the apps (a button whose popover lists them with a
//! check box each, [`app_picker`]), the agent with its model and effort (`model_picker`;
//! "Default": Settings, else the CLI's), and "Send" (⌘ Enter) → `sessions.send` on the right. A
//! session is one agent who uses the apps it needs, so there is no "Both" here (`craftcrew run` and
//! the recipes have it).
//!
//! While "Dangerously skip permissions" is chosen a slim red banner above the card says so; with
//! `confirm_dangerous` on, sending asks first (with "Don't ask again").

use craftcrew_proto::ipc::AppStatus;
use craftcrew_proto::{AgentKind, CraftApp, PermissionMode};
use egui::{
    Align, Color32, CornerRadius, Frame, Key, KeyboardShortcut, Layout, Margin, Modifiers, Rect, RichText, Sense, Stroke, StrokeKind, Vec2, pos2,
    vec2,
};

use crate::icons::{self, Icon};
use crate::kit::{self, Button, IconButton, Tone};
use crate::model_picker::{effort_combo, model_combo};
use crate::permission_select::{DANGEROUS_TOOLTIP, permission_select_sized};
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
pub const SEND_KEYS: &str = if cfg!(target_os = "macos") { "⌘ Enter" } else { "Ctrl+Enter" };

/// [`SEND`] as the Send button shows it, as key caps.
const SEND_CAPS: &[&str] = if cfg!(target_os = "macos") { &["⌘", "↵"] } else { &["Ctrl", "↵"] };

/// The width of the model and effort pickers in the composer.
const PICKER_WIDTH: f32 = 132.0;

/// The composer, in the chat column of the Sessions screen.
pub fn composer(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    // Before the text field, or it would take the Enter as a new line.
    let shortcut = ui.input_mut(|i| i.consume_shortcut(&SEND));
    let dangerous = state.prompt_permission().is_dangerous();
    // The next message of the open session, or the first of a new one.
    let hint = if let Some(t) = state.prompt_template() {
        format!(
            "Describe what you want, in your own words: the agent shapes it into \"{}\". E.g. the product, the brand, the audience, what to stress.",
            t.name
        )
    } else if state.sessions.open.is_some() {
        "Message this session… The agent continues where it left off, in the session's folder.".to_owned()
    } else {
        "Start a new session: what should be done? E.g. \"Make a poster with a logo and a photo, export a PNG.\" Or pick a Template.".to_owned()
    };
    ui.spacing_mut().item_spacing.y = 8.0;
    if let Some(fresh) = crate::sessions_screen::fresh_hint(state) {
        ui.label(kit::text(fresh, font::small(), t.faint)).on_hover_text(
            "Its last conversation has grown past Settings › Fresh start after (tokens): instead of resuming it, the agent starts a new one with the session's journal (crew.md), so every step reads less.",
        );
    }
    // Work in phases: why an automatic run stopped.
    if let Some(project) = state.open_project() {
        crate::phases_view::stopped_banner(ui, project);
    }
    let menu_id = egui::Id::new("craftcrew-composer-permission");
    if dangerous && kit::banner(ui, Tone::Danger, Icon::Alert, DANGER_BANNER, Some("Change")) {
        // Opens the composer's permission menu.
        egui::Popup::open_id(ui.ctx(), menu_id);
    }
    let field_id = egui::Id::new("craftcrew-prompt-field");
    let focused = ui.memory(|m| m.has_focus(field_id));
    let mut send = shortcut;
    let card = Frame::NONE
        .fill(t.panel)
        .stroke(Stroke::new(if focused { 1.5 } else { 1.0 }, if focused { t.accent } else { t.line_strong }))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin { left: 16, right: 12, top: 12, bottom: 10 });
    card.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 8.0;
        // A long prompt scrolls instead of pushing the window's content away.
        egui::ScrollArea::vertical().id_salt("craftcrew-prompt-scroll").max_height(PROMPT_MAX_HEIGHT).auto_shrink([false, true]).show(ui, |ui| {
            ui.add(
                egui::TextEdit::multiline(&mut state.prompt.text)
                    .id(field_id)
                    .hint_text(kit::text(hint, font::body(), t.faint))
                    .font(font::body())
                    .desired_rows(2)
                    .desired_width(f32::INFINITY)
                    .frame(egui::Frame::NONE),
            );
        });
        // A big request: work in phases? The line changes the composer's height, which its panel
        // takes from the frame before: the frame is laid out again when it comes or goes.
        let suggest = !state.prompt.plan_first && crate::phases_view::big_request(&state.prompt.text, state.prompt_apps().len()) && improves(state).is_none();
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
                    state.prompt.plan_first = true;
                }
            });
        }
        // While a phase waits for a decision the text is Improve's comment: no template then.
        let improving = improves(state).is_some();
        chips_row(ui, state, !improving);
        // How the agent works: the template and the permission, then the switches (each switch
        // wraps with its label on a narrow window).
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
            if !improving {
                crate::template_picker::button(ui, state);
            }
            let mut permission = state.prompt_permission();
            let changed = ui.push_id("composer-permission", |ui| permission_menu(ui, menu_id, &mut permission)).inner;
            if changed {
                state.prompt.permission = Some(permission);
                state.prompt.error = None;
            }
            ui.add_space(6.0);
            ui.spacing_mut().item_spacing.x = 18.0;
            // Only an open session has a conversation to start afresh.
            if state.sessions.open.is_some() {
                let fresh = "The next message starts a fresh agent conversation, with the session's journal (crew.md), instead of continuing the last one: a smaller context, so every step reads less.";
                ui.add(kit::Switch::new(&mut state.prompt.fresh, "Fresh start")).on_hover_text(fresh);
            }
            phase_toggles(ui, state);
        });
        // The main row: the material, the apps, the agent with its model and effort, and "Send" on
        // the right. On a narrow column the model and effort go to a row of their own (with
        // "Send"), and "Send" under them when even that is too narrow.
        let row = ui.available_width();
        // "Improve phase N" is wider than "Send".
        let send_width = if improving { SEND_WIDTH + 90.0 } else { SEND_WIDTH };
        let models_width = models_width(state);
        let one_row = row >= MAIN_ROW_WIDTH + 8.0 + models_width + 16.0 + send_width;
        let room_for_send = one_row || row >= models_width + 16.0 + send_width;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            material_menu(ui, actions);
            app_picker(ui, state);
            agent_switch(ui, state);
            if one_row {
                model_and_effort(ui, state, actions);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| send_button(ui, state, dangerous, &mut send));
            }
        });
        if !one_row {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                model_and_effort(ui, state, actions);
                if room_for_send {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| send_button(ui, state, dangerous, &mut send));
                }
            });
            if !room_for_send {
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| send_button(ui, state, dangerous, &mut send));
            }
        }
    });
    if let Some(error) = &state.prompt.error {
        ui.horizontal(|ui| {
            icons::show(ui, Icon::Alert, 14.0, t.danger);
            ui.add(egui::Label::new(kit::text(error, font::small(), t.danger)).wrap());
        });
    }
    if send && !state.prompt.sending {
        submit(state, actions);
    }
    confirm(ui.ctx(), state, actions);
}

/// "Plan first", and with it "Auto-accept" and "Auto-next" (from the settings until changed), each
/// saying on hover what it does.
fn phase_toggles(ui: &mut egui::Ui, state: &mut UiState) {
    use crate::phases_view::{AUTO_ACCEPT_HINT, AUTO_NEXT_HINT, PLAN_FIRST_HINT};
    ui.add(kit::Switch::new(&mut state.prompt.plan_first, "Plan first")).on_hover_text(PLAN_FIRST_HINT);
    let on = state.prompt.plan_first;
    let why = "With Plan first only.";
    let mut accept = state.prompt_auto_accept();
    let r = ui.add_enabled(on, kit::Switch::new(&mut accept, "Auto-accept"));
    if r.on_hover_text(AUTO_ACCEPT_HINT).on_disabled_hover_text(why).changed() {
        state.prompt.auto_accept = Some(accept);
    }
    let mut next = state.prompt_auto_next();
    let r = ui.add_enabled(on, kit::Switch::new(&mut next, "Auto-next"));
    if r.on_hover_text(AUTO_NEXT_HINT).on_disabled_hover_text(why).changed() {
        state.prompt.auto_next = Some(next);
    }
}

/// What "Send" improves while the open session's work in phases waits for a decision: the
/// session, the target and the button's words.
fn improves(state: &UiState) -> Option<(String, crate::phases_view::Target, String)> {
    let p = state.open_project()?;
    Some((p.session.clone(), crate::phases_view::waiting(p)?, crate::phases_view::send_label(p)?))
}

/// About how wide the main row's controls are (the "+", the apps, Claude · Codex · Gemini).
const MAIN_ROW_WIDTH: f32 = 380.0;

/// About how wide the model and effort pickers are, with the field of a typed-in model name.
fn models_width(state: &UiState) -> f32 {
    let agent = state.prompt_agent();
    let catalog = state.catalog(agent);
    let custom = state.prompt.model.as_deref().is_some_and(|m| !crate::model_picker::listed(catalog, m));
    let typed = agent == AgentKind::Claude && (state.prompt.other_model || custom);
    2.0 * PICKER_WIDTH + 8.0 + if typed { 178.0 } else { 0.0 }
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

/// "Send", which sets `send` when clicked; "Improve phase N" while a phase waits for a decision.
fn send_button(ui: &mut egui::Ui, state: &UiState, dangerous: bool, send: &mut bool) {
    let enabled = !state.prompt.sending && state.connection.shows_content();
    let improve = improves(state).map(|(_, _, label)| label);
    let label = match (&improve, state.prompt.sending) {
        (_, true) => "Sending…".to_owned(),
        (Some(words), false) => words.clone(),
        (None, false) => format!("Send  {SEND_KEYS}"),
    };
    let hint = match &improve {
        Some(words) => format!("{words}: your text is what should change ({SEND_KEYS})."),
        None => format!("Sends the message to the session ({SEND_KEYS})."),
    };
    let title = improve.unwrap_or_else(|| "Send".to_owned());
    let button = SendButton { label, title, sending: state.prompt.sending, dangerous };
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
    /// What it shows: "Send", or "Improve phase N".
    title: String,
    sending: bool,
    dangerous: bool,
}

impl egui::Widget for SendButton {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let t = TOKENS;
        // "Send" has its width; "Improve phase N" as wide as its words and the key caps need.
        let words = ui.painter().layout_no_wrap(self.title.clone(), egui::FontId::new(14.0, crate::theme::weight::semibold()), Color32::PLACEHOLDER);
        let width = SEND_WIDTH.max(words.size().x + 86.0);
        let (rect, response) = ui.allocate_exact_size(vec2(width, 36.0), Sense::click());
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

/// The permission select of the composer, whose menu the banner's "Change" can open by `menu_id`.
fn permission_menu(ui: &mut egui::Ui, menu_id: egui::Id, mode: &mut PermissionMode) -> bool {
    // `permission_select` names its menu after the `ui` and its salt: open it when asked.
    let own = ui.id().with(("permission-select", "prompt"));
    if egui::Popup::is_id_open(ui.ctx(), menu_id) {
        egui::Popup::close_id(ui.ctx(), menu_id);
        egui::Popup::open_id(ui.ctx(), own);
    }
    permission_select_sized(ui, "prompt", mode, None).changed()
}

/// Claude, Codex (and Gemini, unless doctor found its CLI missing): the agent of the next message.
fn agent_switch(ui: &mut egui::Ui, state: &mut UiState) {
    let current = state.prompt_agent();
    let gemini_missing = state.agents.iter().any(|a| a.agent == AgentKind::Gemini && a.absent_extra());
    let mut agents = vec![(AgentKind::Claude, "Claude", None), (AgentKind::Codex, "Codex", None)];
    if !gemini_missing || current == AgentKind::Gemini {
        agents.push((AgentKind::Gemini, "Gemini", None));
    }
    if let Some(a) = segmented(ui, &agents, current) {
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
        painter.text(pos2(rect.right() - 4.0, cy), egui::Align2::RIGHT_CENTER, "Install…", font::small_strong(), t.accent_hover);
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
                    icons::show(ui, icon, 14.0, t.accent_hover);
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

/// The model and effort pickers of the chosen agent, beside it: "Default (…)", the models its CLI
/// lists (Claude also "Other…", a full name typed in), and the efforts of that model — no effort
/// picker for a model that takes none. On a narrow window they wrap to the next line.
fn model_and_effort(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let agent = state.prompt_agent();
    let defaults = state.agent_defaults.get(&agent).cloned().unwrap_or_default();
    let model_default = if defaults.model.is_empty() { "CLI's".to_owned() } else { defaults.model.clone() };
    let picked = model_combo(ui, "prompt-model", agent, state.catalogs.get(&agent), state.prompt.model.as_deref(), &model_default, PICKER_WIDTH);
    if picked.opened {
        state.want_models(agent, false, actions);
    }
    let catalog = state.catalog(agent).cloned();
    if let Some(model) = picked.value {
        state.prompt.other_model = false;
        state.prompt.set_model(model, catalog.as_ref());
    }
    if picked.other {
        state.prompt.other_model = true;
    }
    // A full model name (Claude), typed in.
    let custom = state.prompt.model.as_deref().is_some_and(|m| !crate::model_picker::listed(catalog.as_ref(), m));
    if agent == AgentKind::Claude && (state.prompt.other_model || custom) {
        let mut text = state.prompt.model.clone().unwrap_or_default();
        let field = egui::TextEdit::singleline(&mut text)
            .hint_text("full model name")
            .desired_width(170.0)
            .font(font::small())
            .margin(Margin::symmetric(8, 7));
        if ui.add(field).on_hover_text("A Claude model's full name, e.g. claude-opus-4-6-20260101").changed() {
            let text = text.trim().to_owned();
            state.prompt.set_model(Some(text).filter(|t| !t.is_empty()), catalog.as_ref());
        }
    }
    let model = state.prompt.model.clone();
    let efforts = match &catalog {
        Some(c) => crate::model_picker::efforts_for(c, model.as_deref()),
        None => Some(Vec::new()),
    };
    // The effort is in the model's name: nothing to pick.
    let Some(efforts) = efforts else {
        state.prompt.effort = None;
        return;
    };
    let cli_default = catalog.as_ref().and_then(|c| crate::model_picker::default_effort(c, model.as_deref()));
    let effort_default =
        if !defaults.effort.is_empty() { defaults.effort.clone() } else { cli_default.clone().unwrap_or_else(|| "CLI's".to_owned()) };
    let ready = catalog.is_some();
    let picked =
        effort_combo(ui, "prompt-effort", &efforts, cli_default.as_deref(), state.prompt.effort.as_deref(), &effort_default, PICKER_WIDTH, ready);
    if picked.opened {
        state.want_models(agent, false, actions);
    }
    if let Some(effort) = picked.value {
        state.prompt.effort = effort;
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

/// "Send": a reason not to, the dangerous-mode question, or the request. While a decision of the
/// session's work in phases waits, it is "Improve" with the text as its comment.
pub fn submit(state: &mut UiState, actions: &mut Vec<Action>) {
    if state.screen == Screen::Sessions
        && let Some((session, target, _)) = improves(state)
    {
        let comment = state.prompt.text.trim().to_owned();
        if comment.is_empty() {
            state.prompt.error = Some("Write what should change: it goes as the comment of Improve.".into());
            return;
        }
        state.prompt.error = None;
        state.prompt.sending = true;
        state.sessions.phases.busy = true;
        actions.push(Action::Phases(crate::phases_view::PhasesCall::Decide {
            session,
            target,
            decision: craftcrew_proto::PhaseDecision::Improve,
            comment: Some(comment),
            composer: true,
        }));
        return;
    }
    match request(state) {
        Err(e) => state.prompt.error = Some(e),
        Ok(_) if state.prompt_permission().is_dangerous() && state.defaults.confirm_dangerous => {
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
        } else if response.clicked() && !on && enabled {
            picked = Some(*value);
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
