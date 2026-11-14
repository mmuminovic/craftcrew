//! The frame every screen sits in, after the redesign (`craftcrew-redesign.fig`, the same on every
//! frame): the sidebar (the brand, "New session ⌘N", the screens in groups with icons and counts,
//! the daemon's state at the bottom) and the top bar over the screen (search ⌘K, the agents' pill,
//! the permission mode's chip and "Stop all").

use craftcrew_proto::{AgentKind, ApprovalDecision, CraftApp, PermissionMode};
use egui::{
    Align, Color32, CornerRadius, Frame, Key, KeyboardShortcut, Layout, Margin, Modifiers, Rect, Sense, Stroke, StrokeKind, Vec2, pos2, vec2,
};
use egui_commonmark::CommonMarkCache;

use crate::icons::{self, Icon};
use crate::kit::{self, Button, Tone};
use crate::state::{AppOp, BadgeState, Connection, Screen, SearchHit, UiState};
use crate::theme::{RADIUS, TOKENS, font, mix};
use crate::thumbs::Thumbnails;

pub const TOP_BAR_HEIGHT: f32 = 56.0;
pub const MENU_WIDTH: f32 = 240.0;
const MENU_ITEM_HEIGHT: f32 = 32.0;

/// The sidebar's groups, in order.
const GROUPS: [(&str, &[Screen]); 3] = [
    ("Work", &[Screen::Sessions, Screen::Tasks, Screen::Recipes, Screen::Transfer]),
    ("Apps", &[Screen::Apps, Screen::Updates]),
    ("System", &[Screen::Settings, Screen::Audit]),
];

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
    egui::Panel::left("craftcrew-menu")
        .exact_size(MENU_WIDTH)
        .resizable(false)
        .frame(Frame::NONE.fill(t.sidebar).stroke(Stroke::new(1.0, t.line)).inner_margin(Margin { left: 16, right: 16, top: 16, bottom: 14 }))
        .show(ui, |ui| sidebar(ui, state));
    egui::Panel::top("craftcrew-top-bar")
        .exact_size(TOP_BAR_HEIGHT)
        .frame(Frame::NONE.fill(t.bg).stroke(Stroke::new(1.0, t.line)).inner_margin(Margin::symmetric(24, 12)))
        .show(ui, |ui| top_bar(ui, state, &mut actions));
    egui::CentralPanel::default()
        .frame(Frame::NONE.fill(t.bg).inner_margin(Margin { left: 24, right: 24, top: 20, bottom: 16 }))
        .show(ui, |ui| screen(ui, state, thumbs, markdown, &mut actions));
    search_results(ui.ctx(), state);
    notice(ui.ctx(), state);
    crate::apps_screen::dialog(ui.ctx(), state, &mut actions);
    actions
}

/// ⌘N: a new session; ⌘K: the search.
fn shortcuts(ctx: &egui::Context, state: &mut UiState) {
    let new = KeyboardShortcut::new(Modifiers::COMMAND, Key::N);
    let find = KeyboardShortcut::new(Modifiers::COMMAND, Key::K);
    if ctx.input_mut(|i| i.consume_shortcut(&new)) && state.connection.shows_content() {
        state.new_session();
    }
    if ctx.input_mut(|i| i.consume_shortcut(&find)) {
        state.search.focus = true;
        state.search.open = true;
    }
}

fn sidebar(ui: &mut egui::Ui, state: &mut UiState) {
    let t = TOKENS;
    // The brand.
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
        ui.painter().rect_filled(rect, CornerRadius::same(9), t.accent);
        icons::paint(ui.painter(), rect.shrink(7.0), Icon::Spark, Color32::WHITE, 1.8);
        ui.add_space(2.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.label(kit::text("CraftCrew", font::subheading(), t.text));
            ui.label(kit::text("Agents for ArtCraft", font::caption_regular(), t.faint));
        });
    });
    ui.add_space(14.0);
    let enabled = state.connection.shows_content();
    let new = ui
        .add_enabled(enabled, Button::primary("New session").icon(Icon::Plus).kbd("⌘N").large().width(ui.available_width()))
        .on_hover_text("A new, independent session with its own folder; the next message starts it.");
    if new.clicked() {
        state.new_session();
    }
    ui.add_space(14.0);
    let installed = state.apps.iter().filter(|a| a.installed).count();
    let active = state.active_tasks();
    let updates = crate::updates_screen::available(state);
    let sessions = state.sessions.list.as_ref().map_or(0, Vec::len);
    egui::ScrollArea::vertical().id_salt("sidebar").auto_shrink([false, true]).max_height(ui.available_height() - 64.0).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        for (group, screens) in GROUPS {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.add_space(8.0);
                kit::caption(ui, group);
            });
            ui.add_space(4.0);
            for &screen in screens {
                let count = match screen {
                    Screen::Sessions if sessions > 0 => Some(sessions),
                    Screen::Apps if installed > 0 => Some(installed),
                    Screen::Tasks if active > 0 => Some(active),
                    Screen::Updates if updates > 0 => Some(updates),
                    _ => None,
                };
                if menu_item(ui, state.screen == screen, screen, count).clicked() {
                    state.screen = screen;
                }
            }
            ui.add_space(12.0);
        }
    });
    // The daemon's state, at the bottom.
    ui.with_layout(Layout::bottom_up(Align::Min), |ui| daemon_card(ui, state));
}

/// One screen in the sidebar: its icon, its name, a count.
fn menu_item(ui: &mut egui::Ui, selected: bool, screen: Screen, count: Option<usize>) -> egui::Response {
    let t = TOKENS;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), MENU_ITEM_HEIGHT), Sense::hover());
    craft_ui::tabs::Tab::new(ui.id().with(("menu", screen.id())), screen.label(), selected).focus_stroke(Stroke::new(1.0, t.accent)).show_at(
        ui,
        rect,
        |ui, response| {
            let painter = ui.painter();
            let hovered = response.hovered();
            if selected {
                painter.rect_filled(response.rect, CornerRadius::same(RADIUS), mix(t.accent, t.sidebar, 0.2));
            } else if hovered {
                painter.rect_filled(response.rect, CornerRadius::same(RADIUS), t.raised);
            }
            let icon_rect = Rect::from_min_size(response.rect.left_center() + vec2(12.0, -8.0), Vec2::splat(16.0));
            icons::paint(painter, icon_rect, screen_icon(screen), if selected { t.accent_hover } else { t.muted }, 1.6);
            let color = if selected || hovered { t.text } else { t.muted };
            painter.text(response.rect.left_center() + vec2(38.0, 0.0), egui::Align2::LEFT_CENTER, screen.label(), font::body_strong(), color);
            if let Some(n) = count {
                let galley = painter.layout_no_wrap(n.to_string(), egui::FontId::new(11.0, crate::theme::weight::semibold()), Color32::PLACEHOLDER);
                let size = vec2((galley.size().x + 12.0).max(18.0), 18.0);
                let pill = Rect::from_center_size(response.rect.right_center() - vec2(10.0 + size.x / 2.0, 0.0), size);
                painter.rect_filled(pill, CornerRadius::same(9), if selected { t.accent } else { t.hover });
                painter.galley(pill.center() - galley.size() / 2.0, galley, if selected { Color32::WHITE } else { t.muted });
            }
        },
    )
}

/// "Daemon connected · 0.4.2 · pid 49866" in a small card at the sidebar's bottom.
fn daemon_card(ui: &mut egui::Ui, state: &UiState) {
    let t = TOKENS;
    let (dot, title, detail) = match &state.connection {
        Connection::Connected { version, pid } => (t.ok, "Daemon connected".to_owned(), format!("{version} · pid {pid}")),
        Connection::Unavailable(why) => (t.danger, "Daemon not available".to_owned(), why.clone()),
        Connection::Demo => (t.warn, "Sample state".to_owned(), "craftcrew-app --demo · nothing runs".to_owned()),
        Connection::Starting => (t.warn, "Starting the daemon…".to_owned(), String::new()),
        Connection::Connecting => (t.warn, "Connecting…".to_owned(), String::new()),
    };
    Frame::NONE.fill(t.panel).stroke(Stroke::new(1.0, t.line)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::symmetric(12, 8)).show(
        ui,
        |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(8.0, 30.0), Sense::hover());
                ui.painter().circle_filled(rect.center(), 4.0, dot);
                ui.add_space(4.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.label(kit::text(title, font::small_strong(), t.text)).on_hover_text(state.connection.describe());
                    if !detail.is_empty() {
                        ui.add(egui::Label::new(kit::text(detail, font::caption_regular(), t.faint)).truncate())
                            .on_hover_text(state.connection.describe());
                    }
                });
            });
        },
    );
}

fn top_bar(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    ui.horizontal_centered(|ui| {
        search_field(ui, state);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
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
            let stop =
                ui.add_enabled(enabled, Button::new(if enabled { kit::Kind::Danger } else { kit::Kind::Secondary }, "Stop all").icon(Icon::Stop));
            if stop.on_hover_text(&hint).on_disabled_hover_text(&hint).clicked() {
                state.dialog = Some(crate::state::Dialog::StopAll);
            }
            let (sep, _) = ui.allocate_exact_size(vec2(1.0, 20.0), Sense::hover());
            ui.painter().rect_filled(sep, CornerRadius::ZERO, t.line_strong);
            permission_chip(ui, state, actions);
            agents_pill(ui, state);
            self_update_button(ui, state);
        });
    });
}

/// The search field (⌘K); its results open under it ([`search_results`]).
fn search_field(ui: &mut egui::Ui, state: &mut UiState) {
    let t = TOKENS;
    let width = (ui.available_width() * 0.4).clamp(220.0, 360.0);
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
                let edit = egui::TextEdit::singleline(&mut state.search.query)
                    .id(egui::Id::new("craftcrew-search"))
                    .hint_text(kit::text("Search sessions, tasks and files", font::body(), t.faint))
                    .frame(egui::Frame::NONE)
                    .desired_width(width - 90.0)
                    .font(font::body());
                let field = ui.add(edit);
                if state.search.focus {
                    field.request_focus();
                    state.search.focus = false;
                }
                if field.changed() || field.gained_focus() {
                    state.search.open = true;
                }
                if field.has_focus() && ui.input(|i| i.key_pressed(Key::Escape)) {
                    state.search.open = false;
                    field.surrender_focus();
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    kit::kbd(ui, "⌘K");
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
    let hits = state.search_results(&state.search.query, 6);
    let mut chosen = None;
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
                for hit in &hits {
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
                    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &title));
                    if response.hovered() {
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
            });
        });
    // A click elsewhere closes it.
    if ctx.input(|i| i.pointer.any_click())
        && !area.response.hovered()
        && !ctx.memory(|m| m.has_focus(egui::Id::new("craftcrew-search")))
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
    }
}

/// One pill with a dot for each agent: Claude · Codex (· Gemini once found); its state on hover.
fn agents_pill(ui: &mut egui::Ui, state: &UiState) {
    let t = TOKENS;
    let parts: Vec<(Color32, std::sync::Arc<egui::Galley>, (String, String))> = state
        .badges()
        .iter()
        .map(|badge| {
            let (dot, color) = match badge.state {
                BadgeState::Unknown => (t.faint, t.muted),
                BadgeState::Ok => (t.ok, t.text),
                BadgeState::Problem => (t.danger, t.danger),
            };
            let name = match badge.agent {
                AgentKind::Claude => "Claude",
                AgentKind::Codex => "Codex",
                AgentKind::Gemini => "Gemini",
            };
            (dot, ui.painter().layout_no_wrap(name.to_owned(), font::small_strong(), color), (badge.text.clone(), badge.tooltip.clone()))
        })
        .collect();
    if parts.is_empty() {
        return;
    }
    // 12 | dot 8, 6, name | 12 sep 12 | … | 12
    let inner: f32 = parts.iter().map(|(_, g, _)| 14.0 + g.size().x).sum::<f32>() + 25.0 * (parts.len() as f32 - 1.0);
    let (rect, _) = ui.allocate_exact_size(vec2(inner + 24.0, 32.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(16), t.panel);
    painter.rect_stroke(rect, CornerRadius::same(16), Stroke::new(1.0, t.line_strong), StrokeKind::Inside);
    let mut x = rect.left() + 12.0;
    let cy = rect.center().y;
    for (i, (dot, galley, (label, hint))) in parts.into_iter().enumerate() {
        if i > 0 {
            painter.rect_filled(Rect::from_min_size(pos2(x + 12.0, cy - 8.0), vec2(1.0, 16.0)), CornerRadius::ZERO, t.line_strong);
            x += 25.0;
        }
        let w = 14.0 + galley.size().x;
        let hit = Rect::from_min_size(pos2(x - 4.0, rect.top()), vec2(w + 8.0, rect.height()));
        painter.circle_filled(pos2(x + 4.0, cy), 4.0, dot);
        painter.galley(pos2(x + 14.0, cy - galley.size().y / 2.0), galley, Color32::PLACEHOLDER);
        let response = ui.interact(hit, ui.id().with(("agent-pill", i)), Sense::hover());
        // "Claude · claude.ai": its state, for the tests and screen readers; more on hover.
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, &label));
        response.on_hover_text(format!("{label} — {hint}"));
        x += w;
    }
}

/// The permission mode new work runs in (`default_permission`) as one chip: red "Skip
/// permissions" in dangerous mode, with how many such tasks run; its menu changes it.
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
    let (fill, stroke, color, icon) = if dangerous || running > 0 {
        (mix(t.danger, t.bg, 0.14), mix(t.danger, t.bg, 0.4), mix(t.danger, Color32::WHITE, 0.6), Icon::Alert)
    } else {
        (t.panel, t.line_strong, t.text, Icon::Shield)
    };
    let galley = ui.painter().layout_no_wrap(label.clone(), egui::FontId::new(12.0, crate::theme::weight::semibold()), Color32::PLACEHOLDER);
    let w = 12.0 + 14.0 + 8.0 + galley.size().x + 6.0 + 14.0 + 10.0;
    let (rect, response) = ui.allocate_exact_size(vec2(w, 32.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &label));
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(16), if response.hovered() { mix(fill, t.hover, 0.6) } else { fill });
    painter.rect_stroke(rect, CornerRadius::same(16), Stroke::new(1.0, stroke), StrokeKind::Inside);
    let accent = if dangerous || running > 0 { t.danger } else { t.muted };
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
                ui.painter().rect_filled(rect, CornerRadius::same(RADIUS), if selected { mix(t.accent, t.raised, 0.18) } else { t.hover });
            }
            let color = if option.is_dangerous() { t.danger } else { t.text };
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
                    t.accent_hover,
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
fn self_update_button(ui: &mut egui::Ui, state: &mut UiState) {
    let Some(update) = state.self_update.as_ref().filter(|u| u.newer) else { return };
    let Some(latest) = update.latest.clone() else { return };
    let updating = update.state == craftcrew_proto::ipc::SelfUpdateState::Updating;
    let text = if updating { "Updating CraftCrew…".to_owned() } else { format!("Update to {latest}") };
    let hint = format!("CraftCrew {latest} is out (this is {}). Click to see what is new and update.", update.current);
    if ui.add(Button::primary(text).icon(Icon::Download)).on_hover_text(hint).clicked() {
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

/// The last notice (a failed request, a hint) as a toast at the bottom right, until dismissed.
fn notice(ctx: &egui::Context, state: &mut UiState) {
    let t = TOKENS;
    let Some(text) = state.notice.clone() else { return };
    let mut close = false;
    egui::Area::new(egui::Id::new("craftcrew-notice")).order(egui::Order::Foreground).anchor(egui::Align2::RIGHT_BOTTOM, vec2(-24.0, -20.0)).show(
        ctx,
        |ui| {
            kit::popup().inner_margin(Margin::symmetric(14, 10)).show(ui, |ui| {
                ui.set_max_width(420.0);
                ui.horizontal(|ui| {
                    icons::show(ui, Icon::Info, 16.0, t.warn);
                    ui.add(egui::Label::new(kit::text(&text, font::body(), t.text)).wrap());
                    if ui.add(kit::IconButton::new(Icon::X, "Dismiss").size(24.0)).clicked() {
                        close = true;
                    }
                });
            });
        },
    );
    if close {
        state.notice = None;
    }
}
