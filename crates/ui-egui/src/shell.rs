//! The frame every screen sits in, after the sketch: the top bar (CraftCrew, the subscription
//! badges, "Stop all"), the left menu, the screen, and a status line with the daemon link.
//! The panels' own separator lines (`widgets.noninteractive.bg_stroke`) border them.

use craftcrew_proto::{ApprovalDecision, CraftApp, PermissionMode};
use egui::{Align, Color32, CornerRadius, Frame, Layout, Margin, RichText, Sense, Stroke, Vec2};
use egui_commonmark::CommonMarkCache;

use crate::state::{AppOp, BadgeState, Connection, Screen, UiState};
use crate::theme::{RADIUS, TOKENS};
use crate::thumbs::Thumbnails;

pub const TOP_BAR_HEIGHT: f32 = 46.0;
pub const MENU_WIDTH: f32 = 176.0;
pub const STATUS_HEIGHT: f32 = 26.0;
const MENU_ITEM_HEIGHT: f32 = 30.0;

/// What the user asked for this frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Cancel every task that runs or waits.
    StopAll,
    /// Ask the daemon to do something with an app (Apps screen).
    App(CraftApp, AppOp),
    /// `transfer` with these params (Transfer screen).
    Transfer(serde_json::Value),
    /// A request of the Recipes screen.
    Recipes(crate::recipes_screen::RecipeCall),
    /// `config.set key value` (e.g. "Don't ask again" → `confirm_dangerous = false`).
    SetConfig(String, String),
    /// `approvals.decide`.
    Decide(i64, ApprovalDecision),
    /// `tasks.continue {id, prompt}`.
    Continue(String, String),
    /// `tasks.cancel {id}`.
    Cancel(String),
    /// Show a file in Finder (`open -R`).
    Reveal(String),
    /// Open a folder in Finder (`open`).
    OpenFolder(String),
    /// `updates.list {refresh: true}`: ask GitHub again.
    CheckUpdates,
    /// `config.unset key`: the default applies again.
    UnsetConfig(String),
    /// `apps.always_on {app, on}`.
    AlwaysOn(CraftApp, bool),
    /// `apps.new_token {app}` (PhotoCraft).
    NewToken(CraftApp),
    /// `audit.list`.
    LoadAudit,
    /// Ask for folders with Finder's chooser (the prompt's material).
    PickFolders,
    /// Send the prompt to a session: `sessions.send` with these params.
    SendSession(serde_json::Value),
    /// "Retry" under a failed message: `sessions.send` with its params; the prompt bar is left as is.
    RetrySession(serde_json::Value),
    /// `sessions.set_skills {id, skills}` (`None`: the default ones).
    SetSessionSkills(String, Option<Vec<String>>),
    /// `updates.self_apply`: update CraftCrew itself (the user clicked "Update and restart").
    SelfUpdate,
    /// `apps.stop_started`: quit, the regular way, every app CraftCrew started itself.
    StopStarted,
    /// Open a web page (a release's notes).
    OpenLink(String),
    /// `sessions.set_mode {id, mode}`: one agent, or an agent per app.
    SetSessionMode(String, craftcrew_proto::SessionMode),
    /// `sessions.rename {id, title}`.
    RenameSession(String, String),
    /// `sessions.delete {id}` (after the user agreed).
    DeleteSession(String),
    /// A request of the Narrator section (`tts.*`).
    Tts(TtsCall),
    /// `sessions.set_narrator {id, narrator}` (`None`: the settings' narrator).
    SetSessionNarrator(String, Option<craftcrew_proto::Narrator>),
    /// `agents.models {agent, refresh}`: the models and efforts its CLI offers.
    LoadModels { agent: craftcrew_proto::AgentKind, refresh: bool },
}

/// What the Narrator section asks the daemon.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TtsCall {
    /// `tts.status`, the voices and languages of both providers and ElevenLabs' models; `refresh`
    /// asks the providers again instead of the lists kept for a day.
    Load { refresh: bool },
    /// ElevenLabs' voices, languages and models (after a key was saved).
    LoadElevenLabs,
    /// `tts.set_key {key}`: checked by the daemon before it is saved.
    SetKey(String),
    /// `tts.clear_key` (after the user agreed).
    ClearKey,
    /// `tts.preview {provider, voice, language, text}`.
    Preview { provider: craftcrew_proto::TtsProvider, voice: String, language: Option<String>, text: Option<String> },
    /// `tts.preview_stop`.
    StopPreview,
}

/// Draw the frame and the current screen.
pub fn show(ui: &mut egui::Ui, state: &mut UiState, thumbs: &mut Thumbnails, markdown: &mut CommonMarkCache) -> Vec<Action> {
    let mut actions = Vec::new();
    egui::Panel::top("craftcrew-top-bar")
        .exact_size(TOP_BAR_HEIGHT)
        .frame(Frame::NONE.fill(TOKENS.panel).inner_margin(Margin::symmetric(14, 8)))
        .show(ui, |ui| top_bar(ui, state, &mut actions));
    egui::Panel::bottom("craftcrew-status")
        .exact_size(STATUS_HEIGHT)
        .frame(Frame::NONE.fill(TOKENS.panel).inner_margin(Margin::symmetric(12, 4)))
        .show(ui, |ui| status_line(ui, state));
    // The whole width, but only on the Sessions screen: its prompt is the open session's next
    // message. Drawn before the screen, so the open session is in the state when "Send" checks it.
    if state.screen == Screen::Sessions && state.connection.shows_content() {
        egui::Panel::bottom("craftcrew-prompt-bar")
            .resizable(false)
            .frame(Frame::NONE)
            .show(ui, |ui| crate::prompt_bar::show(ui, state, &mut actions));
    }
    egui::Panel::left("craftcrew-menu")
        .exact_size(MENU_WIDTH)
        .resizable(false)
        .frame(Frame::NONE.fill(TOKENS.panel).inner_margin(Margin::symmetric(8, 10)))
        .show(ui, |ui| menu(ui, state));
    egui::CentralPanel::default()
        .frame(Frame::NONE.fill(TOKENS.bg).inner_margin(Margin::symmetric(18, 16)))
        .show(ui, |ui| screen(ui, state, thumbs, markdown, &mut actions));
    crate::apps_screen::dialog(ui.ctx(), state, &mut actions);
    actions
}

/// A rounded pill with an optional dot in front of its text.
fn pill(ui: &mut egui::Ui, text: &str, color: Color32, border: Color32, dot: Option<Color32>) -> egui::Response {
    Frame::NONE
        .stroke(Stroke::new(1.0, border))
        .corner_radius(CornerRadius::same(255))
        .inner_margin(Margin::symmetric(9, 3))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.horizontal(|ui| {
                if let Some(dot) = dot {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(7.0), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 3.5, dot);
                }
                ui.label(RichText::new(text).size(12.0).color(color));
            });
        })
        .response
}

fn top_bar(ui: &mut egui::Ui, state: &mut UiState, _actions: &mut Vec<Action>) {
    let t = TOKENS;
    ui.horizontal_centered(|ui| {
        ui.label(RichText::new("CraftCrew").size(15.0).strong().color(t.text));
        ui.add_space(8.0);
        for badge in state.badges() {
            let (color, dot) = match badge.state {
                BadgeState::Unknown => (t.muted, t.muted),
                BadgeState::Ok => (t.muted, t.ok),
                BadgeState::Problem => (t.danger, t.danger),
            };
            pill(ui, &badge.text, color, t.line, Some(dot)).on_hover_text(&badge.tooltip);
        }
        let dangerous = state.tasks.iter().filter(|x| x.permission == PermissionMode::Dangerous && !x.state.is_terminal()).count();
        if dangerous > 0 {
            crate::danger_badge::danger_badge(ui, Some(dangerous));
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let active = state.active_tasks();
            let enabled = state.connection.shows_content() && active > 0;
            let button = egui::Button::new(RichText::new("Stop all").color(if enabled { t.danger } else { t.muted }))
                .fill(Color32::TRANSPARENT)
                .stroke(Stroke::new(1.0, if enabled { t.danger.gamma_multiply(0.55) } else { t.line }))
                .corner_radius(CornerRadius::same(7));
            let hint = if !state.connection.shows_content() {
                "The daemon is not connected.".to_owned()
            } else if active == 0 {
                "No task is running or waiting.".to_owned()
            } else {
                format!("Cancel every task that is running or waiting ({active}); asks first.")
            };
            if ui.add_enabled(enabled, button).on_hover_text(&hint).on_disabled_hover_text(&hint).clicked() {
                state.dialog = Some(crate::state::Dialog::StopAll);
            }
            self_update_button(ui, state);
        });
    });
}

/// "Update to 0.2.0" when CraftCrew has a newer release (it never updates by itself); "Updating…"
/// while it does.
fn self_update_button(ui: &mut egui::Ui, state: &mut UiState) {
    let t = TOKENS;
    let Some(update) = state.self_update.as_ref().filter(|u| u.newer) else { return };
    let Some(latest) = update.latest.clone() else { return };
    let updating = update.state == craftcrew_proto::ipc::SelfUpdateState::Updating;
    let text = if updating { "Updating CraftCrew…".to_owned() } else { format!("Update to {latest}") };
    let button = egui::Button::new(RichText::new(text).strong().color(t.on_accent)).fill(t.accent).corner_radius(CornerRadius::same(7));
    let hint = format!("CraftCrew {latest} is out (this is {}). Click to see what is new and update.", update.current);
    if ui.add(button).on_hover_text(hint).clicked() {
        state.dialog = Some(crate::state::Dialog::SelfUpdate);
    }
    if updating {
        ui.add(egui::Spinner::new().size(12.0));
    }
}

fn menu(ui: &mut egui::Ui, state: &mut UiState) {
    let t = TOKENS;
    ui.spacing_mut().item_spacing.y = 2.0;
    let installed = state.apps.iter().filter(|a| a.installed).count();
    let active = state.active_tasks();
    let updates = crate::updates_screen::available(state);
    for screen in Screen::ALL {
        if screen == Screen::Settings {
            ui.add_space(6.0);
            ui.separator();
            ui.add_space(6.0);
        }
        let count = match screen {
            Screen::Apps if installed > 0 => Some(installed),
            Screen::Tasks if active > 0 => Some(active),
            Screen::Updates if updates > 0 => Some(updates),
            _ => None,
        };
        let selected = state.screen == screen;
        let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), MENU_ITEM_HEIGHT), Sense::hover());
        let response = craft_ui::tabs::Tab::new(ui.id().with(("menu", screen.id())), screen.label(), selected)
            .focus_stroke(Stroke::new(1.0, t.accent))
            .show_at(ui, rect, |ui, response| {
                let painter = ui.painter();
                if selected {
                    painter.rect_filled(response.rect, CornerRadius::same(RADIUS), t.raised);
                }
                let color = if selected || response.hovered() { t.text } else { t.muted };
                let left = response.rect.left_center() + egui::vec2(10.0, 0.0);
                painter.text(left, egui::Align2::LEFT_CENTER, screen.label(), egui::FontId::proportional(13.0), color);
                if let Some(n) = count {
                    let galley = painter.layout_no_wrap(n.to_string(), egui::FontId::monospace(11.0), t.on_accent);
                    let size = galley.size() + egui::vec2(12.0, 2.0);
                    let pill = egui::Rect::from_center_size(response.rect.right_center() - egui::vec2(10.0 + size.x / 2.0, 0.0), size);
                    painter.rect_filled(pill, CornerRadius::same(255), t.accent);
                    painter.galley(pill.center() - galley.size() / 2.0, galley, t.on_accent);
                }
            });
        if response.clicked() {
            state.screen = screen;
        }
    }
}

fn screen(ui: &mut egui::Ui, state: &mut UiState, thumbs: &mut Thumbnails, markdown: &mut CommonMarkCache, actions: &mut Vec<Action>) {
    let t = TOKENS;
    if state.connection.shows_content() {
        match state.screen {
            Screen::Sessions => return crate::sessions_screen::show(ui, state, thumbs, markdown, actions),
            Screen::Apps => return crate::apps_screen::show(ui, state, thumbs, actions),
            Screen::Tasks => return crate::tasks_screen::show(ui, state, thumbs, markdown, actions),
            Screen::Updates => return crate::updates_screen::show(ui, state, actions),
            Screen::Transfer => return crate::transfer_screen::show(ui, state, thumbs, actions),
            Screen::Recipes => return crate::recipes_screen::show(ui, state, actions),
            Screen::Settings => return crate::settings_screen::show(ui, state, actions),
            Screen::Audit => return crate::audit_screen::show(ui, state, actions),
        }
    }
    ui.label(RichText::new(state.screen.label()).heading().strong());
    ui.add_space(8.0);
    match &state.connection {
        Connection::Connected { .. } | Connection::Demo => {
            ui.label(RichText::new("This screen's content comes in later steps.").color(t.muted));
        }
        other => {
            let (color, title) = match other {
                Connection::Unavailable(_) => (t.danger, "CraftCrew does not work without the daemon"),
                _ => (t.muted, "Connecting to the daemon"),
            };
            Frame::NONE.fill(t.panel).stroke(Stroke::new(1.0, t.line)).corner_radius(CornerRadius::same(9)).inner_margin(Margin::same(14)).show(
                ui,
                |ui| {
                    ui.set_max_width(560.0);
                    ui.label(RichText::new(title).strong().color(color));
                    ui.label(other.describe());
                    ui.label(
                        RichText::new("CraftCrew keeps retrying on its own. You can also start the daemon by hand: `craftcrew daemon`.")
                            .color(t.muted)
                            .size(12.0),
                    );
                },
            );
        }
    }
}

fn status_line(ui: &mut egui::Ui, state: &UiState) {
    let t = TOKENS;
    ui.horizontal_centered(|ui| {
        let dot = match state.connection {
            Connection::Connected { .. } => t.ok,
            Connection::Unavailable(_) => t.danger,
            _ => t.warn,
        };
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(7.0), Sense::hover());
        ui.painter().circle_filled(rect.center(), 3.5, dot);
        ui.label(RichText::new(state.connection.describe()).size(11.5).color(t.muted));
        if let Some(notice) = &state.notice {
            ui.label(RichText::new(notice).size(11.5).color(t.warn));
        }
    });
}
