//! The frame every screen sits in, after the redesign drawn in FigCraft (`craftcrew-ui.figcraft`,
//! the same on every screen): a slim sidebar (the brand with the button that folds it to icons,
//! "New session ⌘N", the screens in one list with their counts, Settings and Audit at the bottom,
//! the daemon's state as one quiet line) and the top bar over the screen (search ⌘K, one "Agents"
//! indicator, the permission mode as one pill — amber when it skips every question — and "Stop
//! all").

use craftcrew_proto::{ApprovalDecision, CraftApp, PermissionMode};
use egui::{
    Align, Color32, CornerRadius, Frame, Key, KeyboardShortcut, Layout, Margin, Modifiers, Rect, Sense, Stroke, StrokeKind, Vec2, pos2, vec2,
};
use egui_commonmark::CommonMarkCache;

use crate::icons::{self, Icon};
use crate::kit::{self, Button, IconButton, Tone};
use crate::state::{AppOp, BadgeState, Connection, Screen, SearchHit, UiState};
use crate::theme::{RADIUS, TOKENS, font, mix};
use crate::thumbs::Thumbnails;

pub const TOP_BAR_HEIGHT: f32 = 56.0;
pub const MENU_WIDTH: f32 = 216.0;
/// The sidebar folded to its icons.
pub const MENU_WIDTH_FOLDED: f32 = 64.0;
const MENU_ITEM_HEIGHT: f32 = 34.0;

/// The sidebar's screens, in order, from the top.
const TOP: [Screen; 6] = [Screen::Sessions, Screen::Tasks, Screen::Recipes, Screen::Transfer, Screen::Apps, Screen::Updates];
/// The screens pinned at the sidebar's bottom.
const BOTTOM: [Screen; 2] = [Screen::Settings, Screen::Audit];

/// Each screen's icon in the sidebar.
pub fn screen_icon(screen: Screen) -> Icon {
    match screen {
        Screen::Sessions => Icon::Message,
        Screen::Tasks => Icon::Tasks,
        Screen::Recipes => Icon::Book,
        Screen::Transfer => Icon::Swap,
        Screen::Apps => Icon::Grid,
        Screen::Updates => Icon::Download,
        Screen::Settings => Icon::Sliders,
        Screen::Audit => Icon::Shield,
    }
}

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
    /// `approvals.decide` approved with `always_command`: "Allow always for this command".
    DecideAlwaysCommand(i64),
    /// `app.review {app, command, verdict}`; `None` forgets the review.
    Review(CraftApp, String, Option<craftcrew_proto::ReviewVerdict>),
    /// `app.read_commands {app}`: the whole command list read from the app (started if need
    /// be) and compared again.
    ReadCommands(CraftApp),
    /// `tasks.continue {id, prompt}`.
    Continue(String, String),
    /// `tasks.cancel {id}`.
    Cancel(String),
    /// Show a file in Finder (`open -R`).
    Reveal(String),
    /// Open a folder in Finder (`open`).
    OpenFolder(String),
    /// Open a file with the system's program for it: a video in the player.
    Open(String),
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
    /// Ask for files or folders with the system's chooser (the prompt's material).
    PickMaterial(Pick),
    /// "Browse…" beside a recipe's variable that is a path: the chooser's answer fills it.
    PickRecipeVar(String, Pick),
    /// Send the prompt to a session: `sessions.send` with these params.
    SendSession(serde_json::Value),
    /// "Retry" under a failed message: `sessions.send` with its params; the prompt bar is left as is.
    RetrySession(serde_json::Value),
    /// Work in phases: a `phases.*` call for a session ([`crate::phases_view`]).
    Phases(crate::phases_view::PhasesCall),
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
    /// `agents.install {agent}` for each, one after the other: install the CLI with its maker's
    /// installer, put it on PATH.
    InstallAgents(Vec<craftcrew_proto::AgentKind>),
    /// `agents.sign_in {agent}`: a terminal with the CLI's sign-in.
    SignInAgent(craftcrew_proto::AgentKind),
    /// `doctor` again: how each agent CLI is signed in now.
    RecheckAgents,
    /// A request of Settings › Media tools (`deps.*`).
    Deps(crate::media_tools_view::DepsCall),
    /// `agents.models {agent, refresh}`: the models and efforts its CLI offers.
    LoadModels { agent: craftcrew_proto::AgentKind, refresh: bool },
}

/// What the chooser of the prompt's material picks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pick {
    Files,
    Folders,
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
    let t = TOKENS;
    shortcuts(ui.ctx(), state);
    // The sidebar first: it takes the window's whole height, the top bar sits right of it.
    let folded = state.sidebar_folded;
    let margin = if folded { Margin { left: 12, right: 12, top: 14, bottom: 14 } } else { Margin { left: 16, right: 16, top: 14, bottom: 14 } };
    egui::Panel::left("craftcrew-menu")
        .exact_size(if folded { MENU_WIDTH_FOLDED } else { MENU_WIDTH })
        .resizable(false)
        .frame(Frame::NONE.fill(t.sidebar).stroke(Stroke::new(1.0, t.line)).inner_margin(margin))
        .show(ui, |ui| sidebar(ui, state));
    egui::Panel::top("craftcrew-top-bar")
        .exact_size(TOP_BAR_HEIGHT)
        .frame(Frame::NONE.fill(t.bg).stroke(Stroke::new(1.0, t.line)).inner_margin(Margin::symmetric(24, 12)))
        .show(ui, |ui| top_bar(ui, state, &mut actions));
    // The Sessions screen lays out its own columns from the window's edges.
    let edge_to_edge = state.screen == Screen::Sessions && state.connection.shows_content();
    let margin = if edge_to_edge { Margin::ZERO } else { Margin { left: 24, right: 24, top: 20, bottom: 16 } };
    egui::CentralPanel::default().frame(Frame::NONE.fill(t.bg).inner_margin(margin)).show(ui, |ui| screen(ui, state, thumbs, markdown, &mut actions));
    search_results(ui.ctx(), state);
    notices(ui.ctx(), state);
    crate::apps_screen::dialog(ui.ctx(), state, &mut actions);
    actions
}

/// The keys of the screens with the command key, in the sidebar's order (⌘1 is Sessions, ⌘8
/// Audit).
pub const SCREEN_KEYS: [(Key, Screen); 8] = [
    (Key::Num1, Screen::Sessions),
    (Key::Num2, Screen::Tasks),
    (Key::Num3, Screen::Recipes),
    (Key::Num4, Screen::Transfer),
    (Key::Num5, Screen::Apps),
    (Key::Num6, Screen::Updates),
    (Key::Num7, Screen::Settings),
    (Key::Num8, Screen::Audit),
];

/// A screen's shortcut as people read it (`⌘2`); Settings has `⌘,` too.
pub fn screen_keys(screen: Screen) -> String {
    let number = SCREEN_KEYS.iter().position(|(_, s)| *s == screen).map_or(0, |i| i + 1);
    let keys = crate::platform::keys(&number.to_string());
    if screen == Screen::Settings { format!("{keys} or {}", crate::platform::keys(",")) } else { keys }
}

/// The window's shortcuts, all with the command key: N a new session (the composer takes the
/// keyboard), K the search, 1–8 the screens, `,` the settings, `.` stops the message the open
/// session works on (it asks first).
fn shortcuts(ctx: &egui::Context, state: &mut UiState) {
    let pressed = |key: Key| ctx.input_mut(|i| i.consume_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, key)));
    if pressed(Key::N) && state.connection.shows_content() {
        state.new_session();
    }
    if pressed(Key::K) {
        state.search.focus = true;
        state.search.open = true;
    }
    for (key, screen) in SCREEN_KEYS {
        if pressed(key) {
            state.screen = screen;
        }
    }
    if pressed(Key::Comma) {
        state.screen = Screen::Settings;
    }
    if pressed(Key::Period) {
        state.ask_stop_message();
    }
}

fn sidebar(ui: &mut egui::Ui, state: &mut UiState) {
    let t = TOKENS;
    let folded = state.sidebar_folded;
    // The brand, and the button that folds the sidebar to its icons (or opens it again).
    ui.horizontal(|ui| {
        ui.set_height(32.0);
        if folded {
            let fold = ui.add(IconButton::new(Icon::Panel, "Show the sidebar").size(32.0));
            if fold.clicked() {
                state.sidebar_folded = false;
            }
            return;
        }
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
        ui.painter().rect_filled(rect, CornerRadius::same(8), t.accent);
        icons::paint(ui.painter(), rect.shrink(6.5), Icon::Spark, Color32::WHITE, 1.8);
        ui.add_space(2.0);
        ui.label(kit::text("CraftCrew", font::subheading(), t.text));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.add(IconButton::new(Icon::Panel, "Fold the sidebar to icons").size(28.0)).clicked() {
                state.sidebar_folded = true;
            }
        });
    });
    ui.add_space(12.0);
    let enabled = state.connection.shows_content();
    let hint = format!("A new, independent session with its own folder; the next message starts it ({}).", crate::platform::keys("N"));
    let new = if folded {
        ui.add_enabled(enabled, IconButton::new(Icon::Plus, "New session").size(40.0).filled())
    } else {
        ui.add_enabled(enabled, Button::primary("New session").icon(Icon::Plus).kbd(crate::platform::keys("N")).width(ui.available_width()))
    };
    if new.on_hover_text(hint).clicked() {
        state.new_session();
    }
    ui.add_space(14.0);
    let installed = state.apps.iter().filter(|a| a.installed).count();
    let active = state.active_tasks();
    let updates = crate::updates_screen::available(state);
    let sessions = state.sessions.list.as_ref().map_or(0, Vec::len);
    let count = |screen: Screen| match screen {
        Screen::Sessions if sessions > 0 => Some(sessions),
        Screen::Apps if installed > 0 => Some(installed),
        Screen::Tasks if active > 0 => Some(active),
        Screen::Updates if updates > 0 => Some(updates),
        _ => None,
    };
    // Settings and Audit and the daemon's line at the bottom; the rest from the top.
    let bottom = MENU_ITEM_HEIGHT * BOTTOM.len() as f32 + 2.0 * (BOTTOM.len() as f32) + 40.0;
    egui::ScrollArea::vertical().id_salt("sidebar").auto_shrink([false, true]).max_height((ui.available_height() - bottom).max(80.0)).show(
        ui,
        |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            for screen in TOP {
                // The count of what works is a button of its own (the list of it, with the way
                // to each session); folded, it stays the dot and the hover.
                let own_counter = screen == Screen::Tasks && !folded && active > 0;
                let item = menu_item(ui, state.screen == screen, screen, count(screen).filter(|_| !own_counter), folded);
                if item.clicked() {
                    state.screen = screen;
                }
                if own_counter {
                    crate::running::counter(ui, state, item.rect);
                }
            }
        },
    );
    ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        daemon_line(ui, state, folded);
        ui.add_space(10.0);
        for screen in BOTTOM.iter().rev() {
            if menu_item(ui, state.screen == *screen, *screen, count(*screen), folded).clicked() {
                state.screen = *screen;
            }
        }
    });
}

/// One screen in the sidebar: its icon, its name and a quiet count (folded: the icon, with its
/// name and count on hover).
fn menu_item(ui: &mut egui::Ui, selected: bool, screen: Screen, count: Option<usize>, folded: bool) -> egui::Response {
    let t = TOKENS;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), MENU_ITEM_HEIGHT), Sense::hover());
    let response = craft_ui::tabs::Tab::new(ui.id().with(("menu", screen.id())), screen.label(), selected)
        .focus_stroke(Stroke::new(1.0, t.accent))
        .show_at(ui, rect, |ui, response| {
            let painter = ui.painter();
            let hovered = response.hovered();
            if selected {
                painter.rect_filled(response.rect, CornerRadius::same(RADIUS), t.raised);
            } else if hovered {
                painter.rect_filled(response.rect, CornerRadius::same(RADIUS), mix(t.raised, t.sidebar, 0.6));
            }
            let icon_x = if folded { response.rect.center().x - 8.0 } else { response.rect.left() + 10.0 };
            let icon_rect = Rect::from_min_size(pos2(icon_x, response.rect.center().y - 8.0), Vec2::splat(16.0));
            icons::paint(painter, icon_rect, screen_icon(screen), if selected { t.text } else { t.faint }, 1.6);
            if folded {
                if count.is_some() {
                    painter.circle_filled(icon_rect.right_top() + vec2(2.0, -1.0), 3.0, if selected { t.accent_text } else { t.faint });
                }
                return;
            }
            let color = if selected || hovered { t.text } else { t.muted };
            painter.text(response.rect.left_center() + vec2(36.0, 0.0), egui::Align2::LEFT_CENTER, screen.label(), font::body(), color);
            if let Some(n) = count {
                painter.text(response.rect.right_center() - vec2(10.0, 0.0), egui::Align2::RIGHT_CENTER, n.to_string(), font::small(), t.faint);
            }
        });
    let keys = screen_keys(screen);
    if folded {
        let label = count.map_or_else(|| screen.label().to_owned(), |n| format!("{} · {n}", screen.label()));
        response.on_hover_text(format!("{label} ({keys})"))
    } else {
        response.on_hover_text(keys)
    }
}

/// "● Daemon connected   0.9.0" as one quiet line at the sidebar's bottom (folded: the dot), the
/// details on hover.
fn daemon_line(ui: &mut egui::Ui, state: &UiState, folded: bool) {
    let t = TOKENS;
    let (dot, title, detail) = match &state.connection {
        Connection::Connected { version, pid } => (t.ok, "Daemon connected".to_owned(), (version.clone(), format!("pid {pid}"))),
        Connection::Unavailable(why) => (t.danger, "Daemon not available".to_owned(), (String::new(), why.clone())),
        Connection::Demo => (t.warn, "Sample state".to_owned(), (String::new(), "craftcrew-app --demo · nothing runs".to_owned())),
        Connection::Starting => (t.warn, "Starting the daemon…".to_owned(), (String::new(), String::new())),
        Connection::Connecting => (t.warn, "Connecting…".to_owned(), (String::new(), String::new())),
    };
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, &title));
    let painter = ui.painter();
    let x = if folded { rect.center().x } else { rect.left() + 8.0 };
    painter.circle_filled(pos2(x, rect.center().y), 3.5, dot);
    if !folded {
        let room = rect.width() - 24.0 - if detail.0.is_empty() { 0.0 } else { 44.0 };
        let galley = crate::sessions_screen::one_line(ui, &title, font::small(), room);
        painter.galley(pos2(rect.left() + 18.0, rect.center().y - galley.size().y / 2.0), galley, t.muted);
        if !detail.0.is_empty() {
            painter.text(rect.right_center(), egui::Align2::RIGHT_CENTER, &detail.0, font::small(), t.faint);
        }
    }
    let more = [detail.0.as_str(), detail.1.as_str()].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · ");
    response.on_hover_text(if more.is_empty() { state.connection.describe() } else { format!("{title} · {more}\n{}", state.connection.describe()) });
}

/// Below this width of the bar the update button is only its icon, so the search keeps its room.
const TOP_BAR_COMPACT_BELOW: f32 = 940.0;
/// The search field's widest and narrowest.
const SEARCH_WIDTH: std::ops::RangeInclusive<f32> = 180.0..=360.0;

/// The search on the left; on the right the update button, the agents, the permission mode and
/// "Stop all". The right side is laid out first and the search takes what is left, so on a
/// narrow window the search shrinks instead of being covered.
fn top_bar(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let bar = ui.available_rect_before_wrap();
    let compact = bar.width() < TOP_BAR_COMPACT_BELOW;
    let mut right = ui.new_child(egui::UiBuilder::new().max_rect(bar).layout(Layout::right_to_left(Align::Center)));
    {
        let ui = &mut right;
        ui.spacing_mut().item_spacing.x = 8.0;
        let active = state.active_tasks();
        let enabled = state.connection.shows_content() && active > 0;
        let hint = if !state.connection.shows_content() {
            "The daemon is not connected.".to_owned()
        } else if active == 0 {
            "No task is running or waiting.".to_owned()
        } else {
            format!("Cancel every task that is running or waiting ({active}); asks first.")
        };
        let stop = ui.add_enabled(enabled, Button::new(kit::Kind::Danger, "Stop all").icon(Icon::Stop));
        if stop.on_hover_text(&hint).on_disabled_hover_text(&hint).clicked() {
            state.dialog = Some(crate::state::Dialog::StopAll);
        }
        permission_chip(ui, state, actions);
        agents_pill(ui, state, actions);
        self_update_button(ui, state, compact);
    }
    let room = (right.min_rect().left() - 12.0 - bar.left()).max(0.0);
    let width = (bar.width() * 0.4).clamp(*SEARCH_WIDTH.start(), *SEARCH_WIDTH.end()).min(room);
    let place = Rect::from_min_size(bar.min, vec2(width, bar.height()));
    let mut left = ui.new_child(egui::UiBuilder::new().max_rect(place).layout(Layout::left_to_right(Align::Center)));
    search_field(&mut left, state, width);
    ui.allocate_rect(bar, Sense::hover());
}

/// What the search field says it searches: exactly what [`UiState::search_results`] looks in
/// (titles of the sessions and of the tasks the window holds; not messages, not files).
pub const SEARCH_HINT: &str = "Search sessions and tasks by title";
/// The search field's id (who has the keyboard).
pub const SEARCH_FIELD: &str = "craftcrew-search";
/// The most sessions and the most tasks the search shows.
const SEARCH_LIMIT: usize = 6;

/// The search field (⌘K); its results open under it ([`search_results`]).
fn search_field(ui: &mut egui::Ui, state: &mut UiState, width: f32) {
    let t = TOKENS;
    let frame = Frame::NONE
        .fill(t.raised)
        .stroke(Stroke::new(1.0, t.line_strong))
        .corner_radius(CornerRadius::same(RADIUS))
        .inner_margin(Margin::symmetric(10, 0));
    let response = frame
        .show(ui, |ui| {
            ui.set_width(width - 20.0);
            ui.set_height(32.0);
            ui.horizontal_centered(|ui| {
                icons::show(ui, Icon::Search, 16.0, t.faint);
                // The arrows move through the results and Enter opens the one they are on; taken
                // before the field, which would end its editing on Enter.
                let field_id = egui::Id::new(SEARCH_FIELD);
                // Escape closes the results; egui has taken the keyboard from the field by now (it
                // does so at the start of the frame), so who has it is not asked.
                if state.search.open && ui.input(|i| i.key_pressed(Key::Escape)) {
                    state.search.open = false;
                }
                if state.search.open && ui.memory(|m| m.has_focus(field_id)) {
                    let count = state.search_results(&state.search.query, SEARCH_LIMIT).len();
                    let key = |key: Key| ui.input_mut(|i| i.consume_key(Modifiers::NONE, key));
                    if count > 0 {
                        let at = state.search.selected.min(count - 1);
                        if key(Key::ArrowDown) {
                            state.search.selected = (at + 1) % count;
                        }
                        if key(Key::ArrowUp) {
                            state.search.selected = (at + count - 1) % count;
                        }
                        if key(Key::Enter) {
                            state.search.choose = true;
                        }
                    }
                }
                let edit = egui::TextEdit::singleline(&mut state.search.query)
                    .id(field_id)
                    .hint_text(kit::text(SEARCH_HINT, font::body(), t.faint))
                    .frame(egui::Frame::NONE)
                    .desired_width((width - 90.0).max(40.0))
                    .font(font::body());
                let field = ui.add(edit);
                if state.search.focus {
                    field.request_focus();
                    state.search.focus = false;
                }
                if field.changed() || field.gained_focus() {
                    state.search.open = true;
                }
                if field.changed() {
                    state.search.selected = 0;
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    kit::kbd(ui, &crate::platform::keys("K"));
                });
            });
        })
        .response;
    ui.data_mut(|d| d.insert_temp(egui::Id::new("craftcrew-search-rect"), response.rect));
}

/// The search's results under its field: sessions and tasks whose title matches.
fn search_results(ctx: &egui::Context, state: &mut UiState) {
    let t = TOKENS;
    if !state.search.open || state.search.query.trim().is_empty() {
        return;
    }
    let Some(anchor) = ctx.data(|d| d.get_temp::<Rect>(egui::Id::new("craftcrew-search-rect"))) else { return };
    let hits = state.search_results(&state.search.query, SEARCH_LIMIT);
    let selected = state.search.selected.min(hits.len().saturating_sub(1));
    // Enter in the field: the result the arrows are on.
    let mut chosen = if std::mem::take(&mut state.search.choose) { hits.get(selected).cloned() } else { None };
    let area = egui::Area::new(egui::Id::new("craftcrew-search-results"))
        .order(egui::Order::Foreground)
        .fixed_pos(anchor.left_bottom() + vec2(0.0, 6.0))
        .show(ctx, |ui| {
            kit::popup().show(ui, |ui| {
                ui.set_width(anchor.width().max(360.0));
                if hits.is_empty() {
                    ui.add_space(4.0);
                    ui.label(kit::text(format!("Nothing matches \u{201c}{}\u{201d}", state.search.query.trim()), font::body(), t.muted));
                    ui.add_space(4.0);
                }
                let mut last = "";
                for (n, hit) in hits.iter().enumerate() {
                    let (group, icon, title, sub) = match hit {
                        SearchHit::Session { title, messages, .. } => (
                            "Sessions",
                            Icon::Message,
                            title.clone(),
                            if *messages == 1 { "1 message".to_owned() } else { format!("{messages} messages") },
                        ),
                        SearchHit::Task { id, title, state: st, .. } => {
                            ("Tasks", Icon::Tasks, title.clone(), format!("{} · {id}", kit::task_state(*st).2))
                        }
                    };
                    if group != last {
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.add_space(8.0);
                            kit::caption(ui, group);
                        });
                        last = group;
                    }
                    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::click());
                    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, true, n == selected, &title));
                    if response.hovered() || n == selected {
                        ui.painter().rect_filled(rect, CornerRadius::same(RADIUS), t.hover);
                    }
                    icons::paint(ui.painter(), Rect::from_min_size(rect.left_center() + vec2(10.0, -8.0), Vec2::splat(16.0)), icon, t.muted, 1.6);
                    let title_short = kit::middle_truncate(&title, 60);
                    ui.painter().text(rect.left_top() + vec2(36.0, 7.0), egui::Align2::LEFT_TOP, title_short, font::body(), t.text);
                    ui.painter().text(rect.left_bottom() + vec2(36.0, -6.0), egui::Align2::LEFT_BOTTOM, sub, font::caption_regular(), t.faint);
                    if response.clicked() {
                        chosen = Some(hit.clone());
                    }
                }
                if !hits.is_empty() {
                    ui.add_space(2.0);
                    ui.horizontal(|ui| {
                        ui.add_space(8.0);
                        ui.label(kit::text("↑ ↓ to move · Enter to open · Esc to close", font::caption_regular(), t.faint));
                    });
                }
            });
        });
    // A click elsewhere closes it.
    if ctx.input(|i| i.pointer.any_click())
        && !area.response.hovered()
        && !ctx.memory(|m| m.has_focus(egui::Id::new(SEARCH_FIELD)))
        && chosen.is_none()
    {
        state.search.open = false;
    }
    if let Some(hit) = chosen {
        match hit {
            SearchHit::Session { id, .. } => state.open_session(&id),
            SearchHit::Task { id, .. } => {
                state.screen = Screen::Tasks;
                state.open_task = Some(id);
            }
        }
        state.search.open = false;
        state.search.query.clear();
        state.search.selected = 0;
        // The keyboard goes with the choice (a session: to its composer).
        ctx.memory_mut(|m| m.surrender_focus(egui::Id::new(SEARCH_FIELD)));
    }
}

/// "● Agents ⌄": one indicator for the agent CLIs — its dot green when every one found is signed
/// in on its subscription, red when one has a problem — and each agent's state in its menu (and
/// on hover).
fn agents_pill(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let badges = state.badges();
    if badges.is_empty() {
        return;
    }
    let problem = badges.iter().any(|b| b.state == BadgeState::Problem);
    let known = badges.iter().any(|b| b.state == BadgeState::Ok);
    let dot = match (problem, known) {
        (true, _) => t.danger,
        (false, true) => t.ok,
        (false, false) => t.faint,
    };
    let lines: Vec<String> = badges.iter().map(|b| format!("{} — {}", b.text, b.tooltip)).collect();
    let label = "Agents";
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font::small_strong(), Color32::PLACEHOLDER);
    let (rect, response) = ui.allocate_exact_size(vec2(12.0 + 8.0 + 8.0 + galley.size().x + 6.0 + 14.0 + 10.0, 32.0), Sense::click());
    // "Agents: Claude · claude.ai, Codex · ChatGPT": every state, for the tests and screen readers.
    let summary = format!("{label}: {}", badges.iter().map(|b| b.text.clone()).collect::<Vec<_>>().join(", "));
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &summary));
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(RADIUS), if response.hovered() { t.raised } else { t.panel });
    painter.rect_stroke(rect, CornerRadius::same(RADIUS), Stroke::new(1.0, t.line_strong), StrokeKind::Inside);
    painter.circle_filled(pos2(rect.left() + 16.0, rect.center().y), 4.0, dot);
    painter.galley(pos2(rect.left() + 28.0, rect.center().y - galley.size().y / 2.0), galley, t.text);
    icons::paint(painter, Rect::from_center_size(pos2(rect.right() - 17.0, rect.center().y), Vec2::splat(14.0)), Icon::ChevronDown, t.muted, 1.6);
    let response = response.on_hover_text(lines.join("\n"));
    egui::Popup::menu(&response).id(egui::Id::new("craftcrew-agents-pill")).align(egui::RectAlign::BOTTOM_END).show(|ui| {
        ui.set_min_width(300.0);
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            ui.add_space(6.0);
            kit::caption(ui, "Agent CLIs");
        });
        for badge in &badges {
            let (dot, color) = match badge.state {
                BadgeState::Unknown => (t.faint, t.muted),
                BadgeState::Ok => (t.ok, t.text),
                BadgeState::Problem => (t.danger, t.danger_text),
            };
            let name = crate::state::agent_name(badge.agent);
            let (row, item) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
            item.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, &badge.text));
            ui.painter().circle_filled(pos2(row.left() + 14.0, row.top() + 13.0), 4.0, dot);
            ui.painter().text(row.left_top() + vec2(26.0, 6.0), egui::Align2::LEFT_TOP, name, font::body_strong(), color);
            ui.painter().text(
                row.left_bottom() + vec2(26.0, -5.0),
                egui::Align2::LEFT_BOTTOM,
                kit::middle_truncate(&badge.tooltip, 56),
                font::caption_regular(),
                t.faint,
            );
            item.on_hover_text(&badge.tooltip);
        }
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if ui.add(Button::ghost("Check again").icon(Icon::Refresh).small()).clicked() {
                actions.push(Action::RecheckAgents);
                ui.close();
            }
            if ui.add(Button::ghost("Subscriptions").icon(Icon::Sliders).small()).clicked() {
                state.screen = Screen::Settings;
                ui.close();
            }
        });
    });
}

/// The permission mode new work runs in (`default_permission`) as one pill: amber "Skip
/// permissions" when it skips every question (or such tasks still run, with how many); its menu
/// changes it.
fn permission_chip(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let mode = state.defaults.permission;
    let dangerous = mode.is_dangerous();
    let running = state.tasks.iter().filter(|x| x.permission == PermissionMode::Dangerous && !x.state.is_terminal()).count();
    let label = match (dangerous, running) {
        (true, 0) => "Skip permissions".to_owned(),
        (true, n) => format!("Skip permissions · {n}"),
        (false, 0) => mode.label().to_owned(),
        (false, n) => format!("{} · {n} skip", mode.label()),
    };
    // The mode's own colour (red), the same as its badge on a task and in the audit log.
    let skips = dangerous || running > 0;
    let look = crate::danger_badge::look();
    let (fill, stroke, color, icon) =
        if skips { (look.fill, look.stroke, look.text, Icon::Alert) } else { (t.panel, t.line_strong, t.text, Icon::Shield) };
    let galley = ui.painter().layout_no_wrap(label.clone(), font::small_strong(), Color32::PLACEHOLDER);
    let w = 12.0 + 14.0 + 8.0 + galley.size().x + 6.0 + 14.0 + 10.0;
    let (rect, response) = ui.allocate_exact_size(vec2(w, 32.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &label));
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(RADIUS), if response.hovered() { mix(fill, t.hover, 0.5) } else { fill });
    painter.rect_stroke(rect, CornerRadius::same(RADIUS), Stroke::new(1.0, stroke), StrokeKind::Inside);
    let accent = if skips { look.strong } else { t.muted };
    icons::paint(painter, Rect::from_center_size(pos2(rect.left() + 19.0, rect.center().y), Vec2::splat(14.0)), icon, accent, 1.8);
    painter.galley(pos2(rect.left() + 34.0, rect.center().y - galley.size().y / 2.0), galley, color);
    icons::paint(painter, Rect::from_center_size(pos2(rect.right() - 17.0, rect.center().y), Vec2::splat(14.0)), Icon::ChevronDown, color, 1.6);
    let hint = if dangerous {
        crate::permission_select::DANGEROUS_TOOLTIP.to_owned()
    } else {
        format!("New work runs in {}: {}", mode.label(), mode.description())
    };
    let response = response.on_hover_text(hint);
    egui::Popup::menu(&response).id(egui::Id::new("craftcrew-permission-chip")).align(egui::RectAlign::BOTTOM_END).show(|ui| {
        ui.set_min_width(300.0);
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            ui.add_space(6.0);
            kit::caption(ui, "New work runs in");
        });
        for option in crate::permission_select::MODES {
            let selected = option == mode;
            let (rect, item) = ui.allocate_exact_size(vec2(ui.available_width(), 44.0), Sense::click());
            item.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, option.label()));
            if item.hovered() || selected {
                ui.painter().rect_filled(rect, CornerRadius::same(RADIUS), if selected { t.accent_soft } else { t.hover });
            }
            let color = if option.is_dangerous() { look.text } else { t.text };
            ui.painter().text(rect.left_top() + vec2(10.0, 7.0), egui::Align2::LEFT_TOP, option.label(), font::body_strong(), color);
            ui.painter().text(
                rect.left_bottom() + vec2(10.0, -7.0),
                egui::Align2::LEFT_BOTTOM,
                kit::middle_truncate(option.description(), 52),
                font::caption_regular(),
                t.faint,
            );
            if selected {
                icons::paint(
                    ui.painter(),
                    Rect::from_center_size(rect.right_center() - vec2(16.0, 0.0), Vec2::splat(14.0)),
                    Icon::Check,
                    t.accent_text,
                    2.0,
                );
            }
            let item = if option.is_dangerous() {
                item.on_hover_text(crate::permission_select::DANGEROUS_TOOLTIP)
            } else {
                item.on_hover_text(option.description())
            };
            if item.clicked() && !selected {
                state.defaults.permission = option;
                actions.push(Action::SetConfig("default_permission".into(), option.as_str().into()));
                ui.close();
            }
        }
        ui.add_space(4.0);
        if ui.add(Button::ghost("All permission settings").icon(Icon::Sliders).small()).clicked() {
            state.screen = Screen::Settings;
            ui.close();
        }
    });
}

/// "Update to 0.2.0" when CraftCrew has a newer release (it never updates by itself); "Updating…"
/// while it does.
/// "Update to 0.2.0" when CraftCrew has a newer release; `compact`: only its icon (the same name,
/// and the words on hover).
fn self_update_button(ui: &mut egui::Ui, state: &mut UiState, compact: bool) {
    let Some(update) = state.self_update.as_ref().filter(|u| u.newer) else { return };
    let Some(latest) = update.latest.clone() else { return };
    let updating = update.state == craftcrew_proto::ipc::SelfUpdateState::Updating;
    let text = if updating { "Updating CraftCrew…".to_owned() } else { format!("Update to {latest}") };
    let hint = format!("CraftCrew {latest} is out (this is {}). Click to see what is new and update.", update.current);
    let clicked = if compact {
        ui.add(IconButton::new(Icon::Download, text.clone()).size(32.0).filled()).on_hover_text(format!("{text}\n{hint}")).clicked()
    } else {
        ui.add(Button::primary(text).icon(Icon::Download)).on_hover_text(hint).clicked()
    };
    if clicked {
        state.dialog = Some(crate::state::Dialog::SelfUpdate);
    }
    if updating {
        ui.add(egui::Spinner::new().size(12.0));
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
    kit::page_header(ui, state.screen.label(), None, |_| {});
    match &state.connection {
        Connection::Connected { .. } | Connection::Demo => {
            ui.label(kit::text("This screen's content comes in later steps.", font::body(), t.muted));
        }
        other => {
            let (tone, icon, title) = match other {
                Connection::Unavailable(_) => (Tone::Danger, Icon::Alert, "CraftCrew does not work without the daemon"),
                _ => (Tone::Info, Icon::Clock, "Connecting to the daemon"),
            };
            kit::card().show(ui, |ui| {
                ui.set_max_width(560.0);
                ui.horizontal(|ui| {
                    icons::show(ui, icon, 18.0, tone.color());
                    ui.label(kit::text(title, font::subheading(), t.text));
                });
                ui.label(kit::text(other.describe(), font::body(), t.muted));
                ui.label(kit::text(
                    "CraftCrew keeps retrying on its own. You can also start the daemon by hand: `craftcrew daemon`.",
                    font::small(),
                    t.faint,
                ));
            });
        }
    }
}

/// How wide a notice's inside is.
const NOTICE_WIDTH: f32 = 380.0;

/// The notices at the bottom right, the newest lowest: what was done (green, leaves by itself),
/// something to know (leaves by itself) and errors (red, until dismissed, with what the daemon
/// said under "Details").
fn notices(ctx: &egui::Context, state: &mut UiState) {
    use crate::notices::NoticeTone;
    let t = TOKENS;
    // The ones whose time is over go; the window wakes when the next one is due.
    if let Some(left) = state.notices.expire(std::time::Instant::now()) {
        ctx.request_repaint_after(left);
    }
    if state.notices.is_empty() {
        return;
    }
    let shown: Vec<crate::notices::Notice> = state.notices.iter().cloned().collect();
    let (mut dismiss, mut toggle) = (None, None);
    // At the bottom right; on the Sessions screen above the composer, so Send is never covered.
    let composer = state.composer_top.filter(|_| state.screen == Screen::Sessions && state.connection.shows_content());
    let up = composer.map_or(20.0, |top| (ctx.content_rect().bottom() - top).max(0.0) + 8.0);
    egui::Area::new(egui::Id::new("craftcrew-notices")).order(egui::Order::Foreground).anchor(egui::Align2::RIGHT_BOTTOM, vec2(-24.0, -up)).show(
        ctx,
        |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            ui.with_layout(Layout::top_down(Align::Max), |ui| {
                for n in &shown {
                    let (icon, color, name) = match n.tone {
                        NoticeTone::Ok => (Icon::CheckCircle, t.ok, "Done"),
                        NoticeTone::Info => (Icon::Info, t.info, "Note"),
                        NoticeTone::Error => (Icon::Alert, t.danger, "Error"),
                    };
                    let frame = kit::popup().inner_margin(Margin::symmetric(14, 10));
                    let frame = if n.tone == NoticeTone::Error { frame.stroke(Stroke::new(1.0, mix(t.danger, t.panel, 0.45))) } else { frame };
                    frame.show(ui, |ui| {
                        // Every notice is as wide as the next: the tone, the words, "Dismiss".
                        ui.set_width(NOTICE_WIDTH);
                        ui.spacing_mut().item_spacing = vec2(10.0, 4.0);
                        // Left to right whatever the stack's own alignment is.
                        ui.with_layout(Layout::left_to_right(Align::Min), |ui| {
                            icons::show(ui, icon, 16.0, color).on_hover_text(name);
                            let text = if n.times > 1 { format!("{} (×{})", n.text, n.times) } else { n.text.clone() };
                            ui.vertical(|ui| {
                                ui.set_width(NOTICE_WIDTH - 16.0 - 24.0 - 20.0);
                                ui.add(egui::Label::new(kit::text(&text, font::body(), t.text)).wrap());
                                if let Some(details) = &n.details {
                                    let word = if n.expanded { "Hide details" } else { "Details" };
                                    ui.spacing_mut().button_padding = vec2(0.0, 2.0);
                                    let link = egui::Button::new(kit::text(word, font::small(), t.muted).underline()).frame(false);
                                    if ui.add(link).on_hover_text("What the daemon said, as it said it.").clicked() {
                                        toggle = Some(n.id);
                                    }
                                    if n.expanded {
                                        ui.add(egui::Label::new(kit::text(details, font::mono(), t.faint)).wrap().selectable(true));
                                    }
                                }
                            });
                            if ui.add(kit::IconButton::new(Icon::X, "Dismiss").size(24.0)).clicked() {
                                dismiss = Some(n.id);
                            }
                        });
                    });
                }
            });
        },
    );
    if let Some(n) = toggle.and_then(|id| state.notices.get_mut(id)) {
        n.expanded = !n.expanded;
    }
    if let Some(id) = dismiss {
        state.notices.dismiss(id);
    }
}
