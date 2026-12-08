//! The Updates screen, after the redesign (`craftcrew-redesign.fig` › `06-updates`): a banner with
//! the overall state, then one table of the official apps: the installed version, the latest
//! official one, its `<app>-cli`, the state (Up to date / Update / Install) and the kept previous
//! version; each row's More menu rolls back, reveals and copies the path. Every action first
//! downloads and checks (`updates.prepare`) and shows the plan; nothing is installed until the
//! user agrees. Progress comes live (`Push::Progress`). Under an app updated lately, what the
//! version brought: a badge ("11 new · 2 to review") that opens the list, the commands waiting for
//! review first, each with Edit and Risky.

use craftcrew_proto::ipc::{AppUpdate, UpdateState, WhatsNew};
use craftcrew_proto::{CraftApp, InstallAction, ReviewVerdict};
use egui::{Align, Color32, CornerRadius, Frame, Layout, Margin, Rect, Sense, Shape, Stroke, Ui, Vec2, vec2};

use crate::icons::{self, Icon};
use crate::kit::{self, Button, IconButton, Mark, Tone};
use crate::shell::Action;
use crate::state::{AppOp, UiState};
use crate::task_detail::size_text;
use crate::theme::{RADIUS, TOKENS, font, mix};

/// Upgrades waiting: the number on the menu. An app that is simply not installed is not one
/// (the screen says "up to date" then, and so does the menu).
pub fn available(state: &UiState) -> usize {
    state.updates.iter().filter(|u| u.state == UpdateState::UpdateAvailable).count()
}

fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

/// "5 min ago".
pub fn ago(ms: i64, now: i64) -> String {
    let min = (now - ms).max(0) / 60_000;
    match min {
        0 => "just now".into(),
        1..60 => format!("{min} min ago"),
        60..2880 => format!("{} h ago", min / 60),
        _ => format!("{} days ago", min / 1440),
    }
}

/// One item of a More menu: an icon and its text.
pub(crate) fn menu_item(ui: &mut Ui, icon: Icon, label: &str, enabled: bool) -> egui::Response {
    let t = TOKENS;
    let width = 240.0;
    let (rect, response) = ui.allocate_exact_size(vec2(width, 34.0), if enabled { Sense::click() } else { Sense::hover() });
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, label));
    let painter = ui.painter();
    if enabled && response.hovered() {
        painter.rect_filled(rect, CornerRadius::same(RADIUS), mix(t.accent, t.raised, 0.22));
    }
    let color = if enabled { t.text } else { t.faint };
    icons::paint(
        painter,
        Rect::from_min_size(rect.left_center() + vec2(10.0, -8.0), Vec2::splat(16.0)),
        icon,
        if enabled { t.muted } else { t.faint },
        1.6,
    );
    painter.text(rect.left_center() + vec2(36.0, 0.0), egui::Align2::LEFT_CENTER, label, font::body(), color);
    if enabled { response.on_hover_cursor(egui::CursorIcon::PointingHand) } else { response }
}

/// What an install of `app` is doing now: the step, and a bar for a download.
pub fn progress(ui: &mut Ui, state: &UiState, app: CraftApp) {
    let t = TOKENS;
    if let Some(busy) = state.busy.get(&app) {
        ui.horizontal(|ui| {
            ui.add(egui::Spinner::new().size(12.0).color(t.accent_text));
            let step = state.progress.get(&app).map_or(busy.as_str(), |p| p.step.as_str());
            ui.add(egui::Label::new(kit::text(step, font::small(), t.muted)).wrap());
        });
        if let Some(p) = state.progress.get(&app)
            && let (Some(done), Some(total)) = (p.done, p.total)
            && total > 0
        {
            let fraction = (done as f32 / total as f32).clamp(0.0, 1.0);
            ui.horizontal(|ui| {
                let width = (ui.available_width() - 120.0).max(80.0);
                ui.add(egui::ProgressBar::new(fraction).desired_width(width).desired_height(6.0).fill(t.accent).corner_radius(CornerRadius::same(3)));
                ui.label(kit::text(format!("{} / {}", size_text(done), size_text(total)), font::caption_regular(), t.faint));
            });
        }
    }
}

/// How the last install, update or rollback of `app` ended, and its warnings.
pub fn result(ui: &mut Ui, state: &UiState, app: CraftApp) {
    let t = TOKENS;
    if let Some((ok, text)) = state.app_results.get(&app) {
        ui.horizontal_top(|ui| {
            icons::show(ui, if *ok { Icon::CheckCircle } else { Icon::XCircle }, 14.0, if *ok { t.ok } else { t.danger });
            ui.add(egui::Label::new(kit::text(text, font::small(), if *ok { mix(t.ok, Color32::WHITE, 0.7) } else { t.danger })).wrap());
        });
    }
    for warning in state.app_warnings.get(&app).into_iter().flatten() {
        ui.horizontal_top(|ui| {
            icons::show(ui, Icon::Alert, 14.0, t.warn);
            ui.add(egui::Label::new(kit::text(format!("Warning: {warning}"), font::small(), t.warn)).wrap());
        });
    }
}

/// A banner with a strong first part and a quiet rest.
fn banner(ui: &mut Ui, tone: Tone, icon: Icon, strong: &str, rest: &str) {
    let t = TOKENS;
    Frame::NONE
        .fill(mix(tone.color(), t.bg, 0.08))
        .stroke(Stroke::new(1.0, mix(tone.color(), t.bg, 0.3)))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::symmetric(20, 16))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                icons::show(ui, icon, 18.0, tone.color());
                ui.add_space(6.0);
                ui.label(kit::text(strong, font::body_strong(), t.text));
                ui.add_space(10.0);
                ui.add(egui::Label::new(kit::text(rest, font::body(), t.muted)).wrap());
            });
        });
}

/// The columns' share of the table's width: App, Installed, Latest official, MCP CLI, Status,
/// Previous (the rest holds the More button).
const COLUMNS: [f32; 6] = [0.2, 0.105, 0.13, 0.2, 0.14, 0.17];
const HEADS: [&str; 6] = ["App", "Installed", "Latest official", "MCP CLI", "Status", "Previous"];
const ROW_HEIGHT: f32 = 52.0;

/// A cell of `width` and `height`, its content left to right, centred.
fn cell<R>(ui: &mut Ui, width: f32, height: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.allocate_ui_with_layout(vec2(width, height), Layout::left_to_right(Align::Center), |ui| {
        ui.set_min_size(vec2(width, height));
        ui.set_max_width(width);
        ui.spacing_mut().item_spacing.x = 8.0;
        add(ui)
    })
    .inner
}

pub fn show(ui: &mut Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let checked = state.updates.iter().filter_map(|u| u.checked_at).max();
    let subtitle = match checked {
        Some(at) => format!("Official releases · checked {}", ago(at, now_ms())),
        None => "Official releases · not checked yet".to_owned(),
    };
    kit::page_header(ui, "Updates", Some(&subtitle), |ui| {
        let checking = state.checking_updates;
        let b = ui.add_enabled(
            !checking && state.connection.is_connected(),
            Button::secondary(if checking { "Checking…" } else { "Check now" }).icon(Icon::Refresh),
        );
        if b.on_hover_text("Asks GitHub for the latest official releases.").clicked() {
            state.checking_updates = true;
            actions.push(Action::CheckUpdates);
        }
    });
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        summary(ui, state);
        ui.add_space(16.0);
        kit::card().inner_margin(Margin { left: 8, right: 8, top: 4, bottom: 6 }).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            let width = ui.available_width() - 16.0;
            let widths: Vec<f32> = COLUMNS.iter().map(|c| (c * width).floor()).collect();
            let more = (width - widths.iter().sum::<f32>()).max(36.0);
            ui.horizontal(|ui| {
                ui.add_space(12.0);
                for (head, w) in HEADS.iter().zip(&widths) {
                    cell(ui, *w, 40.0, |ui| {
                        ui.label(kit::caption_text(head, t.faint));
                    });
                }
            });
            for (i, app) in CraftApp::ALL.iter().enumerate() {
                row(ui, state, *app, &widths, more, i + 1 == CraftApp::ALL.len(), actions);
            }
        });
        ui.add_space(16.0);
        ui.horizontal_top(|ui| {
            icons::show(ui, Icon::Info, 14.0, t.faint);
            ui.add(
                egui::Label::new(kit::text(
                    "Source: github.com/storytold/<app>/releases. CraftCrew downloads the DMG and <app>-cli from the same release, checks \
                     SHA256SUMS.txt and installs only after you confirm. The old version goes to ~/.craftcrew/old-versions.",
                    font::small(),
                    t.faint,
                ))
                .wrap(),
            );
        });
    });
}

/// The banner over the table: all up to date, updates waiting, or checks that failed.
fn summary(ui: &mut Ui, state: &UiState) {
    let installed: Vec<CraftApp> = CraftApp::ALL.iter().copied().filter(|a| state.app(*a).installed).collect();
    let updates = state.updates.iter().filter(|u| u.state == UpdateState::UpdateAvailable).count();
    let installs = state.updates.iter().filter(|u| u.state == UpdateState::Available).count();
    let failed: Vec<&str> = state.updates.iter().filter(|u| u.error.is_some()).map(|u| u.app.display_name()).collect();
    let current = installed.iter().filter(|a| state.updates.iter().any(|u| u.app == **a && u.state == UpdateState::UpToDate)).count();
    if updates > 0 {
        let strong = if updates == 1 { "1 update is available".to_owned() } else { format!("{updates} updates are available") };
        banner(ui, Tone::Info, Icon::Download, &strong, "Each one is downloaded and checked first; nothing is installed until you confirm.");
    } else if !failed.is_empty() {
        banner(
            ui,
            Tone::Warning,
            Icon::Alert,
            &format!("Checking releases failed: {}", failed.join(", ")),
            "Check now tries again; the last known release is shown.",
        );
    } else if !installed.is_empty() && current == installed.len() {
        let strong = if current == 1 { "The installed app is up to date".to_owned() } else { format!("All {current} apps are up to date") };
        let rest = match installs {
            0 => "Previous versions are kept, so you can roll back from the row menu.".to_owned(),
            n => format!("{n} more can be installed. Previous versions are kept, so you can roll back from the row menu."),
        };
        banner(ui, Tone::Success, Icon::CheckCircle, &strong, &rest);
    } else if state.updates.is_empty() {
        banner(ui, Tone::Neutral, Icon::Clock, "Not checked yet", "Check now asks GitHub for the latest official releases.");
    } else if installed.is_empty() {
        banner(
            ui,
            Tone::Info,
            Icon::Grid,
            "No app is installed yet",
            "Install one from its row: the official release, checked before anything changes.",
        );
    }
}

/// A small warning icon with its reason on hover.
fn warning_mark(ui: &mut Ui, label: &str, hint: &str) {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, label));
    icons::paint(ui.painter(), rect, Icon::Alert, TOKENS.warn, 1.6);
    response.on_hover_text(hint);
}

fn row(ui: &mut Ui, state: &UiState, app: CraftApp, widths: &[f32], more: f32, last: bool, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let status = state.app(app);
    let update = crate::apps_screen::update_of(state, app);
    let enabled = state.connection.shows_content() && !state.busy.contains_key(&app);
    let from_source = update.source == craftcrew_proto::AppSource::Git;
    let w = |i: usize| widths.get(i).copied().unwrap_or(80.0);
    // The row's background, painted once its height is known.
    let background = ui.painter().add(Shape::Noop);
    let top = ui.cursor().top();
    ui.horizontal(|ui| {
        ui.add_space(12.0);
        // App.
        cell(ui, w(0), ROW_HEIGHT, |ui| {
            kit::app_tile(ui, app, 28.0);
            ui.add(egui::Label::new(kit::text(app.display_name(), font::body_strong(), t.text)).truncate());
            if let Some(e) = &update.error {
                warning_mark(ui, "Check failed", &format!("Checking releases failed: {e}"));
            }
        });
        // Installed.
        cell(ui, w(1), ROW_HEIGHT, |ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            match &update.installed {
                Some(v) => ui.label(kit::text(v, font::mono(), t.text)),
                None => ui.label(kit::text("—", font::mono(), t.faint)),
            };
            if from_source {
                let label = ui.label(kit::text("from source", font::caption_regular(), t.accent_text));
                if let Some(commit) = &update.commit {
                    label.on_hover_text(format!("Built from its git repository, commit {commit}."));
                }
            }
        });
        // Latest official.
        cell(ui, w(2), ROW_HEIGHT, |ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            match &update.latest {
                Some(r) => ui.label(kit::text(&r.version, font::mono(), t.text)),
                None => ui.label(kit::text("unknown", font::small(), t.faint)),
            };
            if let Some(missing) = update.latest.as_ref().and_then(|r| r.missing_package(app)) {
                warning_mark(ui, "No package", &missing);
            }
        });
        // The CLI.
        cell(ui, w(3), ROW_HEIGHT, |ui| match (&status.cli_version, status.installed) {
            // From another release than the app: not used, so the matching one is offered.
            (Some(v), _) if status.cli_matches == Some(false) => {
                ui.spacing_mut().item_spacing.x = 6.0;
                let (label, hint) = crate::apps_screen::cli_mismatch(&status).unwrap_or_default();
                warning_mark(ui, &label, &hint);
                if ui
                    .add_enabled(enabled, Button::secondary("Install matching").small())
                    .on_hover_text(format!("{}-cli from the release of the installed version", app.as_str()))
                    .clicked()
                {
                    actions.push(Action::App(app, AppOp::Prepare(InstallAction::InstallCli)));
                }
                ui.add(egui::Label::new(kit::text(format!("{}-cli {v}", app.as_str()), font::mono(), t.warn)).truncate()).on_hover_text(hint);
            }
            (Some(v), _) => {
                ui.add(egui::Label::new(kit::text(format!("{}-cli {v}", app.as_str()), font::mono(), t.muted)).truncate());
            }
            (None, true) => {
                ui.label(kit::text("not installed", font::small(), t.faint));
                if ui
                    .add_enabled(enabled, Button::secondary("Install").small())
                    .on_hover_text(format!("{}-cli from the release of the installed version", app.as_str()))
                    .clicked()
                {
                    actions.push(Action::App(app, AppOp::Prepare(InstallAction::InstallCli)));
                }
            }
            (None, false) => {
                ui.label(kit::text("—", font::mono(), t.faint));
            }
        });
        // Status: what can be done.
        cell(ui, w(4), ROW_HEIGHT, |ui| {
            let latest = update.latest.as_ref().map(|r| r.version.as_str()).unwrap_or_default();
            match update.state {
                UpdateState::Available => {
                    if ui.add_enabled(enabled, Button::secondary(format!("Install {latest}")).icon(Icon::Download).small()).clicked() {
                        actions.push(Action::App(app, AppOp::Prepare(InstallAction::Install)));
                    }
                }
                UpdateState::UpdateAvailable => {
                    // Built from source: the update builds the new release's tag.
                    let label = if from_source { format!("Build v{latest}") } else { format!("Update to {latest}") };
                    if ui.add_enabled(enabled, Button::primary(label).small()).clicked() {
                        actions.push(Action::App(app, AppOp::Prepare(InstallAction::Update)));
                    }
                }
                UpdateState::UpToDate => {
                    kit::badge(ui, Tone::Success, Mark::Icon(Icon::Check), "Up to date");
                }
                UpdateState::NewerInstalled => {
                    kit::badge(ui, Tone::Neutral, Mark::Dot, "Newer than official");
                }
                UpdateState::Unknown => {
                    ui.label(kit::text("—", font::mono(), t.faint));
                }
            }
        });
        // Previous.
        cell(ui, w(5), ROW_HEIGHT, |ui| match (&update.previous, status.installed) {
            (Some(previous), true) => {
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.label(kit::text(previous, font::mono(), t.muted))
                    .on_hover_text(format!("{} {previous} is kept in ~/.craftcrew/old-versions.", app.display_name()));
                ui.label(kit::text("kept", font::small(), t.faint));
            }
            _ => {
                ui.label(kit::text("—", font::mono(), t.faint));
            }
        });
        // More.
        cell(ui, more, ROW_HEIGHT, |ui| {
            if status.installed {
                more_menu(ui, state, app, &update, enabled, actions);
            }
        });
    });
    // What is going on with the app, under its row.
    let news = update.whats_new.as_ref().filter(|_| status.installed);
    let extra = news.is_some()
        || state.busy.contains_key(&app)
        || state.app_results.contains_key(&app)
        || state.app_warnings.contains_key(&app)
        || (from_source && update.build_log.is_some());
    if extra {
        ui.horizontal(|ui| {
            ui.add_space(12.0 + 36.0);
            ui.vertical(|ui| {
                ui.set_max_width((ui.available_width() - 24.0).max(200.0));
                ui.spacing_mut().item_spacing.y = 6.0;
                if let Some(news) = news {
                    whats_new(ui, news, enabled, actions);
                }
                progress(ui, state, app);
                if let (true, Some(log)) = (from_source, &update.build_log)
                    && ui.link(kit::text("Open build log", font::small(), t.accent_text)).on_hover_text(log.as_str()).clicked()
                {
                    actions.push(Action::OpenFolder(log.clone()));
                }
                result(ui, state, app);
                ui.add_space(8.0);
            });
        });
    }
    let rect = Rect::from_min_max(egui::pos2(ui.min_rect().left(), top), egui::pos2(ui.min_rect().right(), ui.cursor().top()));
    if ui.rect_contains_pointer(rect) {
        ui.painter().set(background, Shape::rect_filled(rect, CornerRadius::same(RADIUS), t.raised));
    }
    if !last {
        ui.painter().hline(rect.x_range().shrink(12.0), rect.bottom(), Stroke::new(1.0, t.line));
    }
}

/// What a warning about a documented risky command means.
const WARNING_HINT: &str = "CraftCrew's rules list this command as risky (it asks before an agent uses it), but this version's command list \
does not have it. If the app still has it, it is still treated as risky; if it is really gone, the rule simply has nothing to do.";

/// What reviewing a new command means, above the commands waiting for it.
const REVIEW_HINT: &str = "These commands are new in this version and their names sound like they delete, replace or send something. Until \
you decide, an agent asks you before using one. Allow: it is an ordinary edit, agents use it without asking. Ask me first: an agent asks \
you every time (Auto refuses it). Not sure? Choose Ask me first. Your choice holds for every later version.";

/// The badge of what a version brought: "11 new · 2 to review".
pub fn badge_text(news: &WhatsNew) -> String {
    let added = news.summary.added.len();
    match news.unreviewed.len() {
        0 => format!("{added} new"),
        waiting => format!("{added} new · {waiting} to review"),
    }
}

/// What the installed version brought: the badge (which opens the list), the counts, the
/// documented risky commands that are gone and "Read the full list" (also for a list read from the
/// CLI); open, the commands waiting for review with Allow and Ask me first, then the new, removed
/// and changed ones.
fn whats_new(ui: &mut Ui, news: &WhatsNew, enabled: bool, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let app = news.app;
    let id = ui.id().with(("whats-new", app.as_str()));
    let mut open = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    let waiting = news.unreviewed.len();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let (tone, icon) = if waiting > 0 { (Tone::Warning, Icon::Alert) } else { (Tone::Info, Icon::Info) };
        let badge = kit::badge(ui, tone, Mark::Icon(icon), badge_text(news));
        let label = format!("What's new in {} {}", app.display_name(), news.version);
        let click = ui.interact(badge.rect, id.with("badge"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        click.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &label));
        if click.on_hover_text(if open { "Hide the list" } else { "Show the list" }).clicked() {
            open = !open;
            ui.data_mut(|d| d.insert_temp(id, open));
        }
        ui.add(egui::Label::new(kit::text(news.line(), font::small(), t.muted)).wrap());
    });
    let warnings = news.warnings();
    for warning in &warnings {
        ui.horizontal_top(|ui| {
            icons::show(ui, Icon::Alert, 14.0, t.warn);
            ui.add(egui::Label::new(kit::text(format!("Warning: {warning}"), font::small(), t.warn)).wrap()).on_hover_text(WARNING_HINT);
        });
    }
    // A list from the CLI lacks the window's commands, and a comparison that warns may be off:
    // the whole list, read from the app, settles both.
    if news.headless || !warnings.is_empty() {
        let name = app.display_name();
        let why = if news.headless {
            format!(
                "This list was read from {}-cli, which leaves out the commands of {name}'s window (menus, dialogs), so some may look removed. Read the full list from the app to compare again.",
                app.as_str()
            )
        } else {
            format!("If {name} still has these commands, they stay risky and nothing is unsafe. Read its full list to compare again.")
        };
        ui.add(egui::Label::new(kit::text(why, font::small(), t.faint)).wrap());
        let read = ui
            .add_enabled(enabled, Button::secondary(format!("Read the full list from {name}")).icon(Icon::Refresh).small())
            .on_hover_text(format!("Starts {name} with CraftCrew's control channel if it is not running, reads its commands and compares them with the previous version's."));
        if read.clicked() {
            actions.push(Action::ReadCommands(app));
        }
    }
    if !open {
        return;
    }
    Frame::NONE.fill(t.bg).stroke(Stroke::new(1.0, t.line)).corner_radius(CornerRadius::same(RADIUS)).inner_margin(Margin::symmetric(12, 10)).show(
        ui,
        |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 6.0;
            if waiting > 0 {
                ui.label(kit::caption_text("To review", t.warn));
                ui.add(egui::Label::new(kit::text(REVIEW_HINT, font::small(), t.faint)).wrap());
                for u in &news.unreviewed {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        ui.label(kit::text(&u.id, font::mono(), t.text));
                        let what = match &u.label {
                            Some(label) => format!("{label} · new in {} · \"{}\"", u.version, u.word),
                            None => format!("new in {} · \"{}\"", u.version, u.word),
                        };
                        ui.label(kit::text(what, font::small(), t.muted));
                        let allow = ui.add_enabled(enabled, Button::secondary("Allow").small()).on_hover_text(format!(
                            "`{}` is an ordinary edit: agents use it without asking, like drawing or moving things (Standard and Auto).",
                            u.id
                        ));
                        if allow.clicked() {
                            actions.push(Action::Review(app, u.id.clone(), Some(ReviewVerdict::Edit)));
                        }
                        let ask = ui.add_enabled(enabled, Button::ghost("Ask me first").small()).on_hover_text(format!(
                            "`{}` is risky: in Standard an agent asks you every time before using it; Auto refuses it.",
                            u.id
                        ));
                        if ask.clicked() {
                            actions.push(Action::Review(app, u.id.clone(), Some(ReviewVerdict::Risky)));
                        }
                    });
                }
            }
            let s = &news.summary;
            for (title, ids) in [("New", &s.added), ("Removed", &s.removed), ("Changed", &s.changed)] {
                if ids.is_empty() {
                    continue;
                }
                ui.label(kit::caption_text(&format!("{title} ({})", ids.len()), t.faint));
                ui.add(egui::Label::new(kit::text(ids.join(", "), font::mono(), t.muted)).wrap());
            }
            if s.added.is_empty() && s.removed.is_empty() && s.changed.is_empty() {
                ui.label(kit::text("The commands are the same as in the previous version.", font::small(), t.muted));
            }
        },
    );
}

/// A row's More menu: roll back, reveal the app in Finder, copy its path.
fn more_menu(ui: &mut Ui, state: &UiState, app: CraftApp, update: &AppUpdate, enabled: bool, actions: &mut Vec<Action>) {
    let name = app.display_name();
    let status = state.app(app);
    let response = ui.add(IconButton::new(Icon::More, format!("More actions for {name}")).size(28.0));
    egui::Popup::menu(&response).id(ui.id().with(("update-more", app.as_str()))).align(egui::RectAlign::BOTTOM_END).show(|ui| {
        ui.set_max_width(240.0);
        match &update.previous {
            Some(previous) => {
                let item = menu_item(ui, Icon::Undo, &format!("Roll back to {previous}"), enabled);
                if item.on_hover_text(format!("Restores {name} {previous} from ~/.craftcrew/old-versions.")).clicked() {
                    actions.push(Action::App(app, AppOp::Prepare(InstallAction::Rollback)));
                    ui.close();
                }
            }
            None => {
                menu_item(ui, Icon::Undo, "No previous version kept", false);
            }
        }
        if let Some(path) = status.path.clone() {
            if menu_item(ui, Icon::Folder, &crate::platform::in_file_manager("Reveal"), true).on_hover_text(&path).clicked() {
                actions.push(Action::Reveal(path.clone()));
                ui.close();
            }
            if menu_item(ui, Icon::Copy, "Copy path", true).on_hover_text(&path).clicked() {
                ui.ctx().copy_text(path);
                ui.close();
            }
        }
    });
}

/// The question a plan's dialog asks.
pub fn title(plan: &craftcrew_proto::ipc::InstallPlan) -> String {
    let name = plan.app.display_name();
    let from = plan.from_version.as_deref().unwrap_or("—");
    match plan.action {
        InstallAction::Install => format!("Install {name} {}?", plan.to_version),
        InstallAction::Update => format!("Update {name} from {from} to {}?", plan.to_version),
        InstallAction::InstallCli => format!("Install {}-cli {}?", plan.app.as_str(), plan.to_version),
        InstallAction::Rollback => format!("Roll back {name} from {from} to {}?", plan.to_version),
        InstallAction::Build => format!("Build {name} {} from source?", plan.to_version),
    }
}

/// The confirming button of a plan.
pub const fn confirm_label(action: InstallAction) -> &'static str {
    match action {
        InstallAction::Install | InstallAction::InstallCli => "Confirm install",
        InstallAction::Update => "Confirm update",
        InstallAction::Rollback => "Confirm rollback",
        InstallAction::Build => "Confirm build",
    }
}

/// A short hash for people: the first 16 characters.
pub fn short_hash(sha256: &str) -> String {
    format!("{}…", sha256.chars().take(16).collect::<String>())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ago_reads_well() {
        let now = 10_000_000_000;
        assert_eq!(ago(now - 20_000, now), "just now");
        assert_eq!(ago(now - 5 * 60_000, now), "5 min ago");
        assert_eq!(ago(now - 3 * 3_600_000, now), "3 h ago");
        assert_eq!(ago(now - 3 * 86_400_000, now), "3 days ago");
        assert_eq!(short_hash(&"a".repeat(64)), format!("{}…", "a".repeat(16)));
    }
}
