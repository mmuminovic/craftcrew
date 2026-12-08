//! The Apps screen, after the redesign (`craftcrew-redesign.fig` › `02-apps`): a grid of compact
//! cards, one per official app: its tile, name, version and what works in it, its state as a badge,
//! a preview of its last screenshot (or a small empty state), the task working in it (agent, mode,
//! the last lines of its stream), and a footer with its update state, the button its state allows
//! and a More menu. Above: how many are installed and running, a filter, and "Quit apps CraftCrew
//! started". Also the window's dialogs (stop all, restart, an install's plan, CraftCrew's own
//! update).

use craftcrew_proto::ipc::{AppState, AppStatus, AppUpdate, ChannelState, UpdateState};
use craftcrew_proto::{AgentKind, AppGroup, CraftApp, InstallAction, PermissionMode};
use egui::{Align, Align2, Color32, CornerRadius, Frame, Layout, Margin, Rect, Sense, Stroke, StrokeKind, Vec2, vec2};

use crate::icons::{self, Icon};
use crate::kit::{self, Button, IconButton, Kind, Mark, Tone};
use crate::shell::Action;
use crate::state::{AppOp, Dialog, StreamLine, UiState, agent_name};
use crate::theme::{RADIUS, TOKENS, font, mix};
use crate::thumbs::Thumbnails;

/// Gap between the cards.
const GAP: f32 = 16.0;
/// Height of the screenshot area of a card.
const PREVIEW_HEIGHT: f32 = 124.0;
/// The inner width from which a card's state badge fits beside its name.
const WIDE_CARD: f32 = 290.0;
/// Stream lines a card shows.
const CARD_LINES: usize = 4;

/// Columns for a screen `width` wide: 4 on a wide window, fewer when narrow.
pub fn columns(width: f32) -> usize {
    if width >= 1080.0 {
        4
    } else if width >= 780.0 {
        3
    } else if width >= 500.0 {
        2
    } else {
        1
    }
}

/// The two letters of an app's tile.
pub const fn mark(app: CraftApp) -> &'static str {
    match app {
        CraftApp::VectorCraft => "Vc",
        CraftApp::PhotoCraft => "Ph",
        CraftApp::LightCraft => "Lt",
        CraftApp::DesignCraft => "Ds",
        CraftApp::EffectCraft => "Fx",
        CraftApp::FilmCraft => "Fm",
        CraftApp::FigCraft => "Fg",
        CraftApp::SoundCraft => "Sd",
        CraftApp::DeckCraft => "Dk",
        CraftApp::GridCraft => "Gr",
        CraftApp::WordCraft => "Wd",
        CraftApp::PdfCraft => "Pd",
        CraftApp::CADCraft => "Cd",
        CraftApp::SolidCraft => "So",
        CraftApp::TextureCraft => "Tx",
        CraftApp::MaterialCraft => "Mt",
        CraftApp::AniCraft => "An",
    }
}

/// A CLI that is not from the app's release (`AppStatus::cli_matches`): the words for it and
/// what it means, for the Apps card and the Updates row. `None` when the CLI matches, is
/// missing, or cannot be told.
pub fn cli_mismatch(a: &AppStatus) -> Option<(String, String)> {
    if a.cli_matches != Some(false) || !a.installed {
        return None;
    }
    let (cli, version) = (a.cli_version.as_deref()?, a.version.as_deref()?);
    let name = a.app.display_name();
    Some((
        format!("CLI {cli}, app {version}"),
        format!(
            "{app}-cli {cli} is from another release than {name} {version}, so CraftCrew does not use it: agents get the app's commands \
             without its official tools until the matching CLI is installed.",
            app = a.app
        ),
    ))
}

/// The label of the button that installs the CLI of the installed app's release.
pub const INSTALL_MATCHING_CLI: &str = "Install matching CLI";

/// The state badge of a card: its tone, text, and what it means on hover.
pub fn state_badge(a: &AppStatus) -> (Tone, String, String) {
    let name = a.app.display_name();
    if a.installed && a.app.works_headless() {
        let cli = format!("{}-cli", a.app);
        // Only the CLI works in such an app: one from another release is not used at all.
        if let Some((_, hint)) = cli_mismatch(a) {
            return (Tone::Warning, "CLI from another release".into(), hint);
        }
        return match &a.cli_version {
            Some(v) => (
                Tone::Success,
                "Ready (headless)".into(),
                format!("{name} works without its window: agents use {cli} {v} in the task's folder. Open the app yourself to look at a result."),
            ),
            None => (
                Tone::Warning,
                "CLI missing".into(),
                format!("{name} works without its window, through {cli}: install it with `craftcrew install-cli {}`.", a.app),
            ),
        };
    }
    let port = a.control_port.map(|p| format!(" · :{p}")).unwrap_or_default();
    let on_port = a.control_port.map(|p| format!(" on port {p}")).unwrap_or_default();
    match a.state {
        AppState::RunningWithChannel => match a.channel {
            ChannelState::TokenMissing => {
                (Tone::Warning, format!("No token{port}"), format!("{name}'s channel answers{on_port}, but CraftCrew has no token for it."))
            }
            ChannelState::TokenRejected => {
                (Tone::Danger, format!("Token rejected{port}"), format!("{name}'s channel{on_port} rejected CraftCrew's token."))
            }
            _ => (Tone::Success, format!("Running{port}"), format!("{name} runs with CraftCrew's channel{on_port}.")),
        },
        AppState::RunningWithoutChannel => (
            Tone::Warning,
            "No channel".into(),
            format!("{name} is open without CraftCrew's channel (from {}): \"Restart with channel\" connects it.", crate::platform::launchers("or")),
        ),
        AppState::NotRunning => {
            (Tone::Neutral, "Not running".into(), format!("{name} is installed and not running; agents start it when they need it."))
        }
        AppState::NotInstalled => (Tone::Neutral, "Not installed".into(), format!("{name} is not installed.")),
    }
}

/// The folder the app is in (`/Applications`).
fn folder(a: &AppStatus) -> Option<String> {
    a.path.as_deref().map(|p| std::path::Path::new(p).parent().map_or_else(|| p.to_owned(), |d| d.display().to_string()))
}

/// The app's line in the update list (an empty one when the daemon has not said).
pub(crate) fn update_of(state: &UiState, app: CraftApp) -> AppUpdate {
    let status = state.app(app);
    state.updates.iter().find(|u| u.app == app).cloned().unwrap_or(AppUpdate {
        app,
        installed: status.version.clone(),
        latest: None,
        state: UpdateState::Unknown,
        checked_at: None,
        error: None,
        cached: true,
        previous: None,
        source: status.source,
        commit: status.commit.clone(),
        build_log: None,
        whats_new: None,
    })
}

/// Which cards the filter shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum Filter {
    #[default]
    All,
    Running,
    Updated,
}

/// The app is installed and its official release is the installed one.
fn up_to_date(state: &UiState, a: &AppStatus) -> bool {
    a.installed && state.updates.iter().any(|u| u.app == a.app && u.state == UpdateState::UpToDate)
}

pub fn show(ui: &mut egui::Ui, state: &mut UiState, thumbs: &mut Thumbnails, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let all: Vec<AppStatus> = CraftApp::ALL.iter().map(|&a| state.app(a)).collect();
    let installed = all.iter().filter(|a| a.installed).count();
    let running = all.iter().filter(|a| a.running).count();
    let updated = all.iter().filter(|a| up_to_date(state, a)).count();
    let started = all.iter().filter(|a| a.started_by_craftcrew).count();
    let filter_id = egui::Id::new("craftcrew-apps-filter");
    let mut filter: Filter = ui.data(|d| d.get_temp(filter_id)).unwrap_or_default();
    let subtitle = format!("{installed} installed · {running} running · official builds from /Applications");
    kit::page_header(ui, "Apps", Some(&subtitle), |ui| {
        let enabled = started > 0 && state.connection.shows_content();
        let hint = if started > 0 {
            format!("Quits the {started} app(s) CraftCrew started, the regular way: each asks about unsaved changes. Apps you opened stay open.")
        } else {
            "No app CraftCrew started is running.".to_owned()
        };
        if ui
            .add_enabled(enabled, Button::secondary("Quit apps CraftCrew started").icon(Icon::Stop))
            .on_hover_text(hint)
            .on_disabled_hover_text("No app CraftCrew started is running.")
            .clicked()
        {
            actions.push(Action::StopStarted);
        }
        ui.add_space(4.0);
        let options = [format!("All {}", all.len()), format!("Running {running}"), format!("Updated {updated}")];
        let labels: Vec<&str> = options.iter().map(String::as_str).collect();
        let selected = match filter {
            Filter::All => 0,
            Filter::Running => 1,
            Filter::Updated => 2,
        };
        if let Some(i) = kit::segmented_sized(ui, &labels, selected, 32.0) {
            filter = [Filter::All, Filter::Running, Filter::Updated].get(i).copied().unwrap_or_default();
        }
    });
    ui.data_mut(|d| d.insert_temp(filter_id, filter));
    // Which group: all of them, or one.
    let group_id = egui::Id::new("craftcrew-apps-group");
    let mut group: Option<AppGroup> = ui.data(|d| d.get_temp(group_id)).unwrap_or_default();
    ui.horizontal(|ui| {
        let mut options = vec!["All groups".to_owned()];
        options.extend(AppGroup::ALL.iter().map(|g| group_short(*g).to_owned()));
        let labels: Vec<&str> = options.iter().map(String::as_str).collect();
        let selected = group.and_then(|g| AppGroup::ALL.iter().position(|x| *x == g)).map_or(0, |i| i + 1);
        if let Some(i) = kit::segmented_sized(ui, &labels, selected, 28.0) {
            group = i.checked_sub(1).and_then(|i| AppGroup::ALL.get(i).copied());
        }
    });
    ui.data_mut(|d| d.insert_temp(group_id, group));
    ui.add_space(8.0);
    let shown: Vec<AppStatus> = all
        .into_iter()
        .filter(|a| match filter {
            Filter::All => true,
            Filter::Running => a.running,
            Filter::Updated => up_to_date(state, a),
        })
        .filter(|a| group.is_none_or(|g| a.app.group() == g))
        .collect();
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        if shown.is_empty() {
            kit::card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                let (title, help) = match filter {
                    Filter::Running => ("No app is running", "Agents start the apps they need; Start opens one with CraftCrew's channel."),
                    _ => ("No app is up to date yet", "The Updates screen checks the official releases."),
                };
                kit::empty_state(ui, Icon::Grid, title, help);
            });
        }
        let width = ui.available_width();
        let cols = columns(width);
        let card_width = ((width - GAP * (cols as f32 - 1.0)) / cols as f32).floor();
        // One section per group, in catalog order; a group with nothing to show is left out.
        for g in AppGroup::ALL {
            let apps: Vec<&AppStatus> = shown.iter().filter(|a| a.app.group() == *g).collect();
            if apps.is_empty() {
                continue;
            }
            group_heading(ui, state, *g);
            for (row_index, row) in apps.chunks(cols).enumerate() {
                // Cards of a row are as tall as the tallest of them was last frame.
                let id = ui.id().with(("apps-row", g.as_str(), cols, row_index, filter as u8));
                let row_height: f32 = ui.data(|d| d.get_temp(id)).unwrap_or(0.0);
                let mut tallest: f32 = 0.0;
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = GAP;
                    for a in row {
                        ui.allocate_ui_with_layout(Vec2::new(card_width, 0.0), Layout::top_down(Align::Min), |ui| {
                            tallest = tallest.max(card(ui, state, thumbs, a, card_width, row_height, actions));
                        });
                    }
                });
                ui.data_mut(|d| d.insert_temp(id, tallest));
                ui.add_space(GAP);
            }
        }
        ui.add_space(8.0);
        tip(
            ui,
            "Apps start on their own the first time an agent uses them. \u{201c}Stop all\u{201d} in the top bar quits every app CraftCrew started.",
        );
        let _ = t;
    });
}

/// The short name of a group, for the filter.
pub const fn group_short(g: AppGroup) -> &'static str {
    match g {
        AppGroup::Images => "Images",
        AppGroup::VideoAudio => "Video & audio",
        AppGroup::Documents => "Documents",
        AppGroup::ThreeD => "3D & CAD",
    }
}

/// A group's title over its cards, with how many of its apps are installed and running.
fn group_heading(ui: &mut egui::Ui, state: &UiState, g: AppGroup) {
    let t = TOKENS;
    let apps: Vec<AppStatus> = g.apps().map(|a| state.app(a)).collect();
    let installed = apps.iter().filter(|a| a.installed).count();
    let running = apps.iter().filter(|a| a.running).count();
    ui.horizontal(|ui| {
        ui.label(kit::text(g.label(), font::subheading(), t.text));
        let mut count = format!("{installed} of {} installed", apps.len());
        if running > 0 {
            count.push_str(&format!(" · {running} running"));
        }
        ui.label(kit::text(count, font::small(), t.faint));
    });
    ui.add_space(6.0);
}

/// A quiet line of help in a card, with an info icon.
fn tip(ui: &mut egui::Ui, text: &str) {
    let t = TOKENS;
    kit::card().inner_margin(Margin::symmetric(16, 14)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            icons::show(ui, Icon::Info, 16.0, t.info);
            ui.add_space(4.0);
            ui.add(egui::Label::new(kit::text(text, font::body(), t.muted)).wrap());
        });
    });
}

/// One card; returns the height its content needed.
fn card(
    ui: &mut egui::Ui,
    state: &mut UiState,
    thumbs: &mut Thumbnails,
    a: &AppStatus,
    width: f32,
    min_height: f32,
    actions: &mut Vec<Action>,
) -> f32 {
    let t = TOKENS;
    let margin = 16.0;
    let mut natural = 0.0;
    kit::card().show(ui, |ui| {
        ui.set_width((width - margin * 2.0 - 2.0).max(0.0));
        ui.spacing_mut().item_spacing.y = 12.0;
        head(ui, state, a);
        if let Some(problem) = &a.problem {
            ui.add(egui::Label::new(kit::text(problem, font::small(), t.warn)).wrap());
        }
        // A CLI from another release: said here, with the install of the matching one.
        if let Some((label, hint)) = cli_mismatch(a) {
            let enabled = state.connection.shows_content() && !state.busy.contains_key(&a.app);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                kit::badge(ui, Tone::Warning, Mark::Icon(Icon::Alert), label).on_hover_text(hint);
                let install = Button::new(Kind::Ghost, INSTALL_MATCHING_CLI).icon(Icon::Download).small();
                let hover = format!("Downloads {}-cli of the installed version and checks its SHA256; installs only after you confirm.", a.app);
                if ui.add_enabled(enabled, install).on_hover_text(hover).clicked() {
                    actions.push(Action::App(a.app, AppOp::Prepare(InstallAction::InstallCli)));
                }
            });
        }
        if a.installed {
            preview(ui, state, thumbs, a.app);
            task(ui, state, a.app);
        } else {
            uninstalled(ui, state, a.app);
        }
        outcome(ui, state, a.app);
        natural = ui.min_rect().height();
        // Down to the row's height (space before the footer, so the footers line up).
        let footer = 32.0;
        let missing = min_height - margin * 2.0 - natural - footer - ui.spacing().item_spacing.y;
        if missing > 0.5 {
            ui.add_space(missing);
        }
        footer_row(ui, state, a, actions);
        natural += footer + ui.spacing().item_spacing.y;
    });
    natural + margin * 2.0 + 2.0
}

/// The tile, the name, the version and what works in the app, the state badge on the right.
fn head(ui: &mut egui::Ui, state: &UiState, a: &AppStatus) {
    let t = TOKENS;
    let (tone, text, hint) = state_badge(a);
    // The badge beside the name on a wide card, else under it (the same for every card, so the
    // previews of a row line up).
    let beside = ui.available_width() >= WIDE_CARD;
    ui.horizontal_top(|ui| {
        kit::app_tile(ui, a.app, 44.0);
        ui.add_space(4.0);
        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
            if beside {
                kit::badge(ui, tone, Mark::Dot, text.clone()).on_hover_text(hint.clone());
            }
            let rest = ui.available_width();
            ui.allocate_ui_with_layout(vec2(rest, 44.0), Layout::top_down(Align::Min), |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.add_space(3.0);
                ui.add(egui::Label::new(kit::text(a.app.display_name(), font::subheading(), t.text)).truncate());
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    if a.installed {
                        if let Some(version) = &a.version {
                            let response = ui.label(kit::text(version, font::mono(), t.muted));
                            if let Some(folder) = folder(a) {
                                response.on_hover_text(format!("{version} · {folder}"));
                            }
                        }
                        let doing = match state.running_task(a.app) {
                            Some(task) => format!(" · {} working", task.agent.map_or("An agent", agent_name)),
                            None => " · No task running".to_owned(),
                        };
                        ui.add(egui::Label::new(kit::text(doing, font::small(), t.faint)).truncate());
                    } else {
                        let line = a.control_port.map_or_else(|| "not installed".into(), |p| format!("not installed · port :{p}"));
                        ui.label(kit::text(line, font::small(), t.faint));
                    }
                });
                if a.started_by_craftcrew {
                    ui.label(kit::text("started by CraftCrew", font::caption_regular(), t.accent_text))
                        .on_hover_text("CraftCrew opened this app; \"Quit apps CraftCrew started\" quits it.");
                }
                if !beside {
                    ui.add_space(4.0);
                    kit::badge(ui, tone, Mark::Dot, text.clone()).on_hover_text(hint.clone());
                }
            });
        });
    });
}

/// A not-installed app: what installing it takes.
fn uninstalled(ui: &mut egui::Ui, state: &UiState, app: CraftApp) {
    let t = TOKENS;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), PREVIEW_HEIGHT), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(RADIUS), t.bg);
    painter.rect_stroke(rect, CornerRadius::same(RADIUS), Stroke::new(1.0, t.line), StrokeKind::Inside);
    icons::paint(painter, Rect::from_center_size(rect.center() - vec2(0.0, 22.0), Vec2::splat(20.0)), Icon::Download, t.faint, 1.6);
    painter.text(rect.center() + vec2(0.0, 4.0), Align2::CENTER_CENTER, "Ready to install", font::body(), t.muted);
    let line = match state.latest(app) {
        Some(v) => format!("Official release {v}, with {}-cli", app.as_str()),
        None => format!("The official release, with {}-cli", app.as_str()),
    };
    painter.text(rect.center() + vec2(0.0, 24.0), Align2::CENTER_CENTER, line, font::small(), t.faint);
}

/// The last screenshot, fitted into the preview area; a small empty state without one.
fn preview(ui: &mut egui::Ui, state: &UiState, thumbs: &mut Thumbnails, app: CraftApp) {
    let t = TOKENS;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), PREVIEW_HEIGHT), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(RADIUS), t.raised);
    let shot = state.shots.get(&app).cloned();
    let texture = shot.as_deref().and_then(|p| thumbs.get(ui.ctx(), p)).cloned();
    let empty = |ui: &egui::Ui, title: &str, help: &str| {
        let painter = ui.painter();
        icons::paint(painter, Rect::from_center_size(rect.center() - vec2(0.0, 20.0), Vec2::splat(20.0)), Icon::Image, t.faint, 1.6);
        painter.text(rect.center() + vec2(0.0, 6.0), Align2::CENTER_CENTER, title, font::body(), t.muted);
        if !help.is_empty() {
            painter.text(rect.center() + vec2(0.0, 25.0), Align2::CENTER_CENTER, help, font::small(), t.faint);
        }
    };
    match (shot, texture) {
        (Some(path), Some(texture)) => {
            // Fills the area, cut from the middle.
            let inner = rect.shrink(1.0);
            let uv = cover_uv(texture.size_vec2(), inner.size());
            egui::Image::new((texture.id(), inner.size())).uv(uv).corner_radius(CornerRadius::same(RADIUS - 1)).paint_at(ui, inner);
            ui.interact(rect, ui.id().with(("shot", app.as_str())), Sense::hover()).on_hover_text(path);
        }
        (Some(path), None) => {
            let text = if thumbs.failed(&path) { "Could not read the screenshot" } else { "Loading screenshot…" };
            empty(ui, text, "");
        }
        (None, _) => empty(ui, "No screenshot yet", "Appears after the first run"),
    }
    ui.painter().rect_stroke(rect, CornerRadius::same(RADIUS), Stroke::new(1.0, t.line), StrokeKind::Inside);
}

/// The part of an image `size` big that fills an area `area` big, cut from the middle.
pub fn cover_uv(size: Vec2, area: Vec2) -> egui::Rect {
    if size.x <= 0.0 || size.y <= 0.0 || area.x <= 0.0 || area.y <= 0.0 {
        return egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0));
    }
    let (image, wanted) = (size.x / size.y, area.x / area.y);
    let (w, h) = if image > wanted { (wanted / image, 1.0) } else { (1.0, image / wanted) };
    egui::Rect::from_center_size(egui::pos2(0.5, 0.5), Vec2::new(w, h))
}

/// An agent's name in its own colour, as a small pill.
fn agent_pill(ui: &mut egui::Ui, agent: AgentKind) {
    let t = TOKENS;
    let color = match agent {
        AgentKind::Claude => t.claude,
        AgentKind::Codex => t.codex,
        AgentKind::Gemini => t.gemini,
    };
    let name = agent_name(agent);
    let galley = ui.painter().layout_no_wrap(name.to_owned(), font::small_strong(), Color32::PLACEHOLDER);
    let (rect, response) = ui.allocate_exact_size(vec2(galley.size().x + 18.0, 22.0), Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, name));
    ui.painter().rect_filled(rect, CornerRadius::same(11), mix(color, t.panel, 0.17));
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, mix(color, Color32::WHITE, 0.75));
}

/// The task working in the app: agent, mode, state, the last lines of its stream.
fn task(ui: &mut egui::Ui, state: &UiState, app: CraftApp) {
    let t = TOKENS;
    let Some(task) = state.running_task(app) else { return };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        if let Some(agent) = task.agent {
            agent_pill(ui, agent);
        }
        if task.permission == PermissionMode::Dangerous {
            crate::danger_badge::danger_badge(ui, None);
        } else {
            ui.label(kit::text(task.permission.label(), font::small(), t.muted));
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(kit::text(task.state.label(), font::small(), t.muted));
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
            ui.painter().circle_filled(rect.center(), 4.0, t.ok);
        });
    });
    let lines = state.stream_tail(&task.id, CARD_LINES);
    Frame::NONE.fill(t.bg).stroke(Stroke::new(1.0, t.line)).corner_radius(CornerRadius::same(RADIUS)).inner_margin(Margin::symmetric(10, 8)).show(
        ui,
        |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 3.0;
            if lines.is_empty() {
                ui.label(kit::text("Waiting for the agent's first steps…", font::small(), t.faint));
            }
            let own = format!("→ {} ", app.as_str());
            for line in lines {
                let text = match line {
                    StreamLine::Say(s) => kit::text(s, font::small(), t.text),
                    StreamLine::Tool(s) => kit::text(s.replacen(&own, "→ ", 1), egui::FontId::monospace(11.5), t.muted),
                    StreamLine::Error(s) => kit::text(s, font::small(), t.danger),
                };
                ui.add(egui::Label::new(text).wrap());
            }
        },
    );
}

/// What the daemon is doing for the app, or how the last thing ended.
fn outcome(ui: &mut egui::Ui, state: &UiState, app: CraftApp) {
    if state.busy.contains_key(&app) {
        crate::updates_screen::progress(ui, state, app);
    } else {
        crate::updates_screen::result(ui, state, app);
    }
}

/// The footer: the update state on the left; the button the app's state allows and More on the right.
fn footer_row(ui: &mut egui::Ui, state: &mut UiState, a: &AppStatus, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let enabled = state.connection.shows_content() && !state.busy.contains_key(&a.app);
    let name = a.app.display_name();
    let update = update_of(state, a.app);
    ui.horizontal(|ui| {
        ui.set_height(32.0);
        if !a.installed {
            let text = state.latest(a.app).map_or_else(|| "Install".to_owned(), |v| format!("Install {v}"));
            if ui
                .add_enabled(enabled, Button::primary(text).icon(Icon::Download))
                .on_hover_text("Downloads the official release and checks its SHA256; installs only after you confirm.")
                .clicked()
            {
                actions.push(Action::App(a.app, AppOp::Prepare(InstallAction::Install)));
            }
            return;
        }
        let latest = update.latest.as_ref().map(|r| r.version.clone()).unwrap_or_default();
        match update.state {
            UpdateState::UpToDate => {
                kit::badge(ui, Tone::Success, Mark::Icon(Icon::Check), "Updated").on_hover_text(format!("{name} is the latest official release."));
            }
            UpdateState::UpdateAvailable => {
                let from_source = update.source == craftcrew_proto::AppSource::Git;
                let label = if from_source { format!("Build v{latest}") } else { format!("Update to {latest}") };
                if ui.add_enabled(enabled, Button::new(Kind::Ghost, label).icon(Icon::Download).small()).clicked() {
                    actions.push(Action::App(a.app, AppOp::Prepare(InstallAction::Update)));
                }
            }
            UpdateState::NewerInstalled => {
                kit::badge(ui, Tone::Neutral, Mark::Dot, "Newer than official");
            }
            UpdateState::Available | UpdateState::Unknown => {}
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            more_menu(ui, state, a, &update, enabled, actions);
            // Agents never use its window, so there is nothing to start or stop for them.
            if a.app.works_headless() {
                ui.label(egui::RichText::new("Works without a window").color(TOKENS.muted).size(12.0))
                    .on_hover_text(format!("Agents use {}-cli; open {name} yourself to look at a result.", a.app));
                return;
            }
            let (label, icon, hint) = match a.state {
                AppState::RunningWithChannel => ("Stop", Icon::Stop, format!("Closes {name} like Quit; the app itself asks about unsaved changes.")),
                AppState::RunningWithoutChannel => {
                    ("Restart with channel", Icon::Refresh, format!("Closes {name} and opens it with the channel; asks first."))
                }
                AppState::NotRunning | AppState::NotInstalled => {
                    ("Start", Icon::Play, format!("Opens {name} from /Applications with CraftCrew's channel."))
                }
            };
            if ui.add_enabled(enabled, Button::secondary(label).icon(icon)).on_hover_text(hint).clicked() {
                match a.state {
                    AppState::RunningWithChannel => actions.push(Action::App(a.app, AppOp::Stop)),
                    AppState::RunningWithoutChannel => state.dialog = Some(Dialog::Restart(a.app)),
                    AppState::NotRunning | AppState::NotInstalled => actions.push(Action::App(a.app, AppOp::Start)),
                }
            }
        });
    });
    let _ = t;
}

/// The card's More menu: roll back, the CLI, Finder and the path.
fn more_menu(ui: &mut egui::Ui, state: &mut UiState, a: &AppStatus, update: &AppUpdate, enabled: bool, actions: &mut Vec<Action>) {
    let name = a.app.display_name();
    let response = ui.add(IconButton::new(Icon::More, format!("More actions for {name}")));
    egui::Popup::menu(&response).id(ui.id().with(("app-more", a.app.as_str()))).show(|ui| {
        ui.set_max_width(240.0);
        let mut any = false;
        if let Some(previous) = &update.previous {
            any = true;
            let item = crate::updates_screen::menu_item(ui, Icon::Undo, &format!("Roll back to {previous}"), enabled);
            if item.on_hover_text(format!("Restores {name} {previous} from ~/.craftcrew/old-versions.")).clicked() {
                actions.push(Action::App(a.app, AppOp::Prepare(InstallAction::Rollback)));
                ui.close();
            }
        }
        if a.cli_version.is_none() || a.cli_matches == Some(false) {
            any = true;
            let label =
                if a.cli_version.is_none() { format!("Install {}-cli", a.app.as_str()) } else { format!("Install matching {}-cli", a.app.as_str()) };
            if crate::updates_screen::menu_item(ui, Icon::Terminal, &label, enabled).clicked() {
                actions.push(Action::App(a.app, AppOp::Prepare(InstallAction::InstallCli)));
                ui.close();
            }
        }
        if let Some(path) = a.path.clone() {
            any = true;
            if crate::updates_screen::menu_item(ui, Icon::Folder, &crate::platform::in_file_manager("Reveal"), true).on_hover_text(&path).clicked() {
                actions.push(Action::Reveal(path.clone()));
                ui.close();
            }
            if crate::updates_screen::menu_item(ui, Icon::Copy, "Copy path", true).on_hover_text(&path).clicked() {
                ui.ctx().copy_text(path);
                ui.close();
            }
        }
        if state.connection.shows_content() && crate::updates_screen::menu_item(ui, Icon::Download, "Updates", true).clicked() {
            state.screen = crate::state::Screen::Updates;
            ui.close();
        }
        if !any {
            ui.label(kit::text("Nothing else to do here yet.", font::small(), TOKENS.faint));
        }
    });
}

/// A boxed note in a dialog: an icon in the tone's colour and the text.
fn note(ui: &mut egui::Ui, tone: Tone, text: &str) {
    let t = TOKENS;
    let icon = match tone {
        Tone::Danger | Tone::Warning => Icon::Alert,
        Tone::Success => Icon::CheckCircle,
        _ => Icon::Info,
    };
    Frame::NONE
        .fill(mix(tone.color(), t.panel, 0.1))
        .stroke(Stroke::new(1.0, mix(tone.color(), t.panel, 0.35)))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_top(|ui| {
                icons::show(ui, icon, 16.0, tone.color());
                ui.add_space(2.0);
                ui.add(egui::Label::new(kit::text(text, font::body(), mix(tone.color(), Color32::WHITE, 0.6))).wrap());
            });
        });
}

/// A dialog's title, with an icon in a soft tile before it.
fn dialog_title(ui: &mut egui::Ui, icon: Icon, tone: Tone, title: &str) {
    let t = TOKENS;
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
        ui.painter().rect_filled(rect, CornerRadius::same(10), tone.soft(t.panel));
        icons::paint(ui.painter(), rect.shrink(9.0), icon, tone.color(), 1.6);
        ui.add_space(4.0);
        ui.add(egui::Label::new(kit::text(title, font::heading(), t.text)).wrap());
    });
}

/// The dialog's buttons, on the right: the confirming one last (rightmost).
fn dialog_buttons(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    ui.add_space(6.0);
    ui.with_layout(Layout::right_to_left(Align::Center), add);
}

/// CraftCrew's own update: what is new, and "Update and restart" (or, for a release without a
/// built app, the command that updates from its source). `true`: close it.
fn self_update_dialog(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) -> bool {
    use craftcrew_proto::ipc::SelfUpdateState;
    let t = TOKENS;
    let Some(update) = state.self_update.clone() else { return true };
    let latest = update.latest.clone().unwrap_or_default();
    dialog_title(ui, Icon::Spark, Tone::Accent, &format!("CraftCrew {latest} is out"));
    ui.label(kit::text(format!("You have {}.", update.current), font::body(), t.muted));
    if let Some(notes) = update.notes.as_deref().filter(|n| !n.trim().is_empty()) {
        kit::inset().show(ui, |ui| {
            ui.set_width(ui.available_width());
            kit::caption(ui, "What's new");
            egui::ScrollArea::vertical().id_salt("self-update-notes").max_height(180.0).show(ui, |ui| {
                ui.add(egui::Label::new(kit::text(notes.trim(), font::body(), t.text)).wrap());
            });
        });
    }
    if let Some(page) = update.page.clone()
        && ui.add(Button::ghost("The release on GitHub").icon(Icon::Reveal).small()).on_hover_text(&page).clicked()
    {
        actions.push(Action::OpenLink(page));
    }
    let mut close = false;
    match (update.state, update.asset.as_deref()) {
        (SelfUpdateState::Updating, _) => {
            ui.horizontal(|ui| {
                ui.add(egui::Spinner::new().size(14.0).color(t.accent_text));
                ui.label(kit::text(update.progress.as_deref().unwrap_or("Updating…"), font::body(), t.text));
            });
            ui.label(kit::text("CraftCrew opens again by itself when the new version is in place.", font::small(), t.faint));
        }
        (SelfUpdateState::Ready, _) => {
            note(ui, Tone::Success, &format!("CraftCrew {latest} is in place; it opens now."));
        }
        (_, Some(asset)) => {
            if update.state == SelfUpdateState::Failed
                && let Some(error) = &update.error
            {
                note(ui, Tone::Danger, &format!("The update did not work: {error}"));
            }
            ui.add(
                egui::Label::new(kit::text(
                    format!(
                        "Update downloads {asset}, checks it, puts it in place of this CraftCrew and opens the new version. Your sessions, tasks and settings stay."
                    ),
                    font::body(),
                    t.muted,
                ))
                .wrap(),
            );
            let active = state.active_tasks();
            if active > 0 {
                note(ui, Tone::Warning, &format!("{active} tasks are working: they stop when CraftCrew opens again."));
            }
            dialog_buttons(ui, |ui| {
                let label = if update.state == SelfUpdateState::Failed { "Try again" } else { "Update and restart" };
                if ui.add(Button::primary(label).icon(Icon::Download)).clicked() {
                    state.self_update_asked = true;
                    if let Some(u) = state.self_update.as_mut() {
                        u.state = SelfUpdateState::Updating;
                        u.progress = Some("Starting".into());
                        u.error = None;
                    }
                    actions.push(Action::SelfUpdate);
                }
                if ui.add(Button::secondary("Later")).clicked() {
                    close = true;
                }
            });
        }
        (_, None) => {
            let Some(command) = update.command.clone() else {
                ui.label(kit::text(
                    "This release has no built CraftCrew for this computer: download it from the release page.",
                    font::body(),
                    t.muted,
                ));
                dialog_buttons(ui, |ui| {
                    if ui.add(Button::secondary("Later")).clicked() {
                        close = true;
                    }
                });
                return close;
            };
            ui.label(kit::text("This release has no built app for this computer. Update from its source in a terminal:", font::body(), t.muted));
            kit::inset().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add(egui::Label::new(kit::text(&command, font::mono(), t.text)).wrap().selectable(true));
            });
            dialog_buttons(ui, |ui| {
                if ui.add(Button::primary("Copy the command").icon(Icon::Copy)).clicked() {
                    ui.ctx().copy_text(command.clone());
                }
                if ui.add(Button::secondary("Later")).clicked() {
                    close = true;
                }
            });
        }
    }
    close
}

/// The question before a restart or an install; `Some` once answered.
pub fn dialog(ctx: &egui::Context, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let Some(dialog) = state.dialog.clone() else { return };
    let mut close = false;
    let modal = egui::Modal::new(egui::Id::new("craftcrew-dialog")).frame(
        Frame::NONE
            .fill(t.panel)
            .stroke(Stroke::new(1.0, t.line_strong))
            .corner_radius(CornerRadius::same(14))
            .inner_margin(Margin::same(24))
            .shadow(egui::Shadow { offset: [0, 12], blur: 32, spread: 0, color: Color32::from_black_alpha(140) }),
    );
    let response = modal.show(ctx, |ui| {
        ui.set_max_width(480.0);
        ui.spacing_mut().item_spacing.y = 12.0;
        match &dialog {
            Dialog::SelfUpdate => close = self_update_dialog(ui, state, actions),
            Dialog::StopAll => {
                let active: Vec<_> = state.tasks.iter().filter(|t| !t.state.is_terminal()).cloned().collect();
                dialog_title(ui, Icon::Stop, Tone::Danger, &format!("Stop all tasks ({})?", active.len()));
                ui.add(
                    egui::Label::new(kit::text(
                        "Each agent gets Ctrl+C, then SIGTERM if it does not stop; waiting tasks are cancelled. Changes they already made stay.",
                        font::body(),
                        t.muted,
                    ))
                    .wrap(),
                );
                kit::inset().inner_margin(Margin::symmetric(12, 8)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = 6.0;
                    for task in active.iter().take(8) {
                        ui.horizontal(|ui| {
                            let (_, _, _, icon) = kit::task_state(task.state);
                            icons::show(ui, icon, 14.0, kit::task_state(task.state).0.color());
                            let apps: Vec<&str> = task.apps.iter().map(|a| a.display_name()).collect();
                            let title: String = task.title.lines().next().unwrap_or_default().chars().take(48).collect();
                            ui.label(kit::text(format!("{title} · {} · {}", apps.join(" + "), task.state.label()), font::small(), t.text));
                            if task.permission.is_dangerous() {
                                crate::danger_badge::danger_badge(ui, None);
                            }
                        });
                    }
                    if active.len() > 8 {
                        ui.label(kit::text(format!("… and {} more", active.len() - 8), font::small(), t.faint));
                    }
                });
                dialog_buttons(ui, |ui| {
                    if ui.add(Button::new(Kind::Danger, format!("Stop all ({})", active.len())).icon(Icon::Stop)).clicked() {
                        actions.push(Action::StopAll);
                        close = true;
                    }
                    if ui.add(Button::secondary("Cancel")).clicked() {
                        close = true;
                    }
                });
            }
            Dialog::StopMessage { task, title } => {
                dialog_title(ui, Icon::Stop, Tone::Danger, "Stop this message?");
                ui.add(
                    egui::Label::new(kit::text(
                        "The agent gets Ctrl+C, then SIGTERM if it does not stop. Changes it already made stay; the session can take another message.",
                        font::body(),
                        t.muted,
                    ))
                    .wrap(),
                );
                if !title.is_empty() {
                    kit::inset().inner_margin(Margin::symmetric(12, 8)).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.add(egui::Label::new(kit::text(kit::middle_truncate(title, 120), font::small(), t.text)).wrap());
                    });
                }
                dialog_buttons(ui, |ui| {
                    if ui.add(Button::new(Kind::Danger, "Stop the message").icon(Icon::Stop)).clicked() {
                        actions.push(Action::Cancel(task.clone()));
                        close = true;
                    }
                    if ui.add(Button::secondary("Keep working")).clicked() {
                        close = true;
                    }
                });
            }
            Dialog::Restart(app) => {
                let name = app.display_name();
                dialog_title(ui, Icon::Refresh, Tone::Accent, &format!("Restart {name} with the channel?"));
                ui.add(
                    egui::Label::new(kit::text(
                        format!(
                            "{name} is open without CraftCrew's channel (from {}). CraftCrew closes it as if you chose Quit, \
                             then opens it with the channel.",
                            crate::platform::launchers("or")
                        ),
                        font::body(),
                        t.muted,
                    ))
                    .wrap(),
                );
                note(ui, Tone::Warning, "If you have unsaved changes, the app will ask you to save them; nothing is lost without asking.");
                dialog_buttons(ui, |ui| {
                    if ui.add(Button::primary("Restart").icon(Icon::Refresh)).clicked() {
                        actions.push(Action::App(*app, AppOp::Restart));
                        close = true;
                    }
                    if ui.add(Button::secondary("Cancel")).clicked() {
                        close = true;
                    }
                });
            }
            Dialog::Install(plan) => {
                ui.set_max_width(580.0);
                let icon = match plan.action {
                    InstallAction::Rollback => Icon::Undo,
                    InstallAction::Build => Icon::Terminal,
                    _ => Icon::Download,
                };
                dialog_title(ui, icon, Tone::Accent, &crate::updates_screen::title(plan));
                // Downloaded and checked already: nothing is changed before the answer.
                if !plan.files.is_empty() {
                    ui.label(kit::text("Downloaded and checked against the release's SHA256SUMS.txt:", font::small(), t.muted));
                    for f in &plan.files {
                        kit::inset().inner_margin(Margin::symmetric(10, 8)).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                kit::file_tile(ui, &f.name, false, 30.0);
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.label(kit::text(&f.name, font::mono(), t.text)).on_hover_text(&f.path);
                                    ui.label(kit::text(
                                        format!(
                                            "{} · SHA256 {}",
                                            crate::task_detail::size_text(f.size),
                                            crate::updates_screen::short_hash(&f.sha256)
                                        ),
                                        font::caption_regular(),
                                        t.faint,
                                    ))
                                    .on_hover_text(format!("SHA256 {}", f.sha256));
                                });
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    kit::badge_on(ui, Tone::Success, Mark::Icon(Icon::Check), "Checked", t.raised);
                                });
                            });
                        });
                    }
                }
                kit::caption(ui, "Steps");
                ui.spacing_mut().item_spacing.y = 8.0;
                for (i, step) in plan.steps.iter().enumerate() {
                    ui.horizontal_top(|ui| {
                        let (rect, _) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
                        ui.painter().circle_filled(rect.center(), 10.0, mix(t.accent, t.panel, 0.22));
                        ui.painter().text(rect.center(), Align2::CENTER_CENTER, (i + 1).to_string(), font::caption(), t.accent_text);
                        ui.add(egui::Label::new(kit::text(step, font::body(), t.text)).wrap());
                    });
                }
                let running = state.app(plan.app).running;
                if running && plan.action != InstallAction::InstallCli {
                    note(
                        ui,
                        Tone::Warning,
                        &format!(
                            "{} is open: CraftCrew closes it normally (it will ask you about unsaved changes), then starts it again.",
                            plan.app.display_name()
                        ),
                    );
                }
                for warning in &plan.warnings {
                    note(ui, Tone::Warning, warning);
                }
                dialog_buttons(ui, |ui| {
                    if ui.add(Button::primary(crate::updates_screen::confirm_label(plan.action))).clicked() {
                        actions.push(Action::App(
                            plan.app,
                            AppOp::Apply { action: plan.action, from: plan.from_version.clone(), to: plan.to_version.clone() },
                        ));
                        close = true;
                    }
                    if ui.add(Button::secondary("Cancel")).clicked() {
                        close = true;
                    }
                });
            }
        }
    });
    if close || response.should_close() {
        state.dialog = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_and_badges() {
        assert_eq!((columns(1152.0), columns(900.0), columns(600.0), columns(400.0)), (4, 3, 2, 1));
        let mut a = AppStatus {
            app: CraftApp::VectorCraft,
            state: AppState::RunningWithChannel,
            installed: true,
            path: Some("/Applications/VectorCraft.app".into()),
            version: Some("0.9.0".into()),
            running: true,
            pid: None,
            control_port: Some(7979),
            channel: ChannelState::Responds,
            cli_version: None,
            cli_matches: None,
            problem: None,
            started_by_craftcrew: false,
            source: craftcrew_proto::AppSource::Release,
            commit: None,
        };
        assert_eq!(state_badge(&a).1, "Running · :7979");
        assert_eq!(folder(&a).as_deref(), Some("/Applications"));
        a.channel = ChannelState::TokenRejected;
        assert_eq!(state_badge(&a).0, Tone::Danger);
        a.state = AppState::RunningWithoutChannel;
        assert_eq!(state_badge(&a).1, "No channel");
    }
}
