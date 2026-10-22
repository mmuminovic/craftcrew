//! The Apps screen (the sketch's main screen): a card for each of the eight official apps, with
//! its version and path, its state, the task working in it (agent, mode, the last lines of its
//! stream), a thumbnail of its last screenshot, and the buttons its state allows.

use craftcrew_proto::ipc::{AppState, AppStatus, ChannelState};
use craftcrew_proto::{AgentKind, CraftApp, InstallAction, PermissionMode};
use egui::{Align, Align2, Color32, CornerRadius, FontId, Frame, Layout, Margin, RichText, Sense, Shape, Stroke, Vec2};

use crate::shell::Action;
use crate::state::{AppOp, Dialog, StreamLine, UiState, agent_name};
use crate::theme::{RADIUS, TOKENS};
use crate::thumbs::Thumbnails;

/// Gap between the cards.
const GAP: f32 = 12.0;
/// Height of the screenshot area of a card.
const PREVIEW_HEIGHT: f32 = 118.0;
/// Stream lines a card shows.
const CARD_LINES: usize = 4;

/// Columns for a screen `width` wide: 3 on a wide window.
pub fn columns(width: f32) -> usize {
    if width >= 860.0 {
        3
    } else if width >= 540.0 {
        2
    } else {
        1
    }
}

/// The two letters on a card (as in the sketch).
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
    }
}

/// The state pill: its text and color.
pub fn state_pill(a: &AppStatus) -> (String, Color32) {
    let t = TOKENS;
    let port = a.control_port.map(|p| format!(" · :{p}")).unwrap_or_default();
    match a.state {
        AppState::RunningWithChannel => match a.channel {
            ChannelState::TokenMissing => (format!("Channel without token{port}"), t.warn),
            ChannelState::TokenRejected => (format!("Token rejected{port}"), t.danger),
            _ => (format!("Running with channel{port}"), t.ok),
        },
        AppState::RunningWithoutChannel => ("Open without channel".into(), t.warn),
        AppState::NotRunning => ("Not running".into(), t.muted),
        AppState::NotInstalled => ("Not installed".into(), t.muted),
    }
}

/// "0.9.0 · /Applications": the version and the folder the app is in.
fn where_line(a: &AppStatus) -> String {
    if !a.installed {
        return a.control_port.map_or_else(|| "not installed".into(), |p| format!("not installed · port :{p}"));
    }
    let folder = a.path.as_deref().map(|p| std::path::Path::new(p).parent().map_or_else(|| p.to_owned(), |d| d.display().to_string()));
    [a.version.clone(), folder].into_iter().flatten().collect::<Vec<_>>().join(" · ")
}

pub fn show(ui: &mut egui::Ui, state: &mut UiState, thumbs: &mut Thumbnails, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let all: Vec<AppStatus> = CraftApp::ALL.iter().map(|&a| state.app(a)).collect();
    let connected = all.iter().filter(|a| a.state == AppState::RunningWithChannel).count();
    let missing = all.iter().filter(|a| !a.installed).count();
    let started = all.iter().filter(|a| a.started_by_craftcrew).count();
    ui.horizontal(|ui| {
        ui.label(RichText::new("Apps").heading().strong());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let enabled = started > 0 && state.connection.shows_content();
            let hint = if started > 0 {
                format!("Quits the {started} app(s) CraftCrew started, the regular way: each asks about unsaved changes. Apps you opened stay open.")
            } else {
                "No app CraftCrew started is running.".to_owned()
            };
            if ui
                .add_enabled(enabled, button("Quit apps CraftCrew started", false))
                .on_hover_text(hint)
                .on_disabled_hover_text("No app CraftCrew started is running.")
                .clicked()
            {
                actions.push(Action::StopStarted);
            }
            ui.label(
                RichText::new(format!("connected: {connected} · not installed: {missing} · official versions from /Applications"))
                    .size(12.0)
                    .color(t.muted),
            );
        });
    });
    ui.add_space(10.0);
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        let width = ui.available_width();
        let cols = columns(width);
        let card_width = ((width - GAP * (cols as f32 - 1.0)) / cols as f32).floor();
        for (row_index, row) in all.chunks(cols).enumerate() {
            // Cards of a row are as tall as the tallest of them was last frame.
            let id = ui.id().with(("apps-row", cols, row_index));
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
    let installed = a.installed;
    let frame = if installed {
        Frame::NONE.fill(t.panel).stroke(Stroke::new(1.0, t.line))
    } else {
        // Dashed: painted below, around the frame.
        Frame::NONE
    };
    let mut natural = 0.0;
    let response = frame.corner_radius(CornerRadius::same(9)).inner_margin(Margin::same(12)).show(ui, |ui| {
        ui.set_width((width - 24.0).max(0.0));
        ui.spacing_mut().item_spacing.y = 10.0;
        head(ui, a);
        if let Some(problem) = &a.problem {
            ui.label(RichText::new(problem).size(12.0).color(t.warn));
        }
        if installed {
            preview(ui, state, thumbs, a.app);
            task(ui, state, a.app);
        } else {
            ui.label(RichText::new(format!("Official release: the DMG and {}-cli from the same release.", a.app.as_str())).size(12.0).color(t.muted));
        }
        outcome(ui, state, a.app);
        buttons(ui, state, a, actions);
        natural = ui.min_rect().height();
        // Down to the row's height (space after the content, so the buttons stay where they are).
        let missing = min_height - 24.0 - natural - ui.spacing().item_spacing.y;
        if missing > 0.5 {
            ui.add_space(missing);
        }
    });
    if !installed {
        dashed_rect(ui.painter(), response.response.rect.shrink(0.5), Stroke::new(1.0, t.line));
    }
    natural + 24.0
}

fn dashed_rect(painter: &egui::Painter, r: egui::Rect, stroke: Stroke) {
    let corners = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
    painter.extend(Shape::dashed_line(&corners, stroke, 5.0, 4.0));
}

fn head(ui: &mut egui::Ui, a: &AppStatus) {
    let t = TOKENS;
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
        ui.painter().rect_filled(rect, CornerRadius::same(7), t.raised);
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, mark(a.app), FontId::monospace(12.0), t.text);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.label(RichText::new(a.app.display_name()).strong().size(13.5).color(t.text));
            ui.label(RichText::new(where_line(a)).size(11.5).color(t.muted));
            if a.started_by_craftcrew {
                ui.label(RichText::new("started by CraftCrew").size(11.0).color(t.accent))
                    .on_hover_text("CraftCrew opened this app; \"Quit apps CraftCrew started\" quits it.");
            }
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let (text, color) = state_pill(a);
            pill(ui, &text, color);
        });
    });
}

fn pill(ui: &mut egui::Ui, text: &str, color: Color32) {
    let border = if color == TOKENS.muted { TOKENS.line } else { color.gamma_multiply(0.45) };
    Frame::NONE.stroke(Stroke::new(1.0, border)).corner_radius(CornerRadius::same(255)).inner_margin(Margin::symmetric(8, 2)).show(ui, |ui| {
        ui.label(RichText::new(text).size(11.0).color(color));
    });
}

/// The last screenshot, fitted into the preview area.
fn preview(ui: &mut egui::Ui, state: &UiState, thumbs: &mut Thumbnails, app: CraftApp) {
    let t = TOKENS;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), PREVIEW_HEIGHT), Sense::hover());
    ui.painter().rect(rect, CornerRadius::same(RADIUS), t.bg, Stroke::new(1.0, t.line), egui::StrokeKind::Inside);
    let shot = state.shots.get(&app).cloned();
    let texture = shot.as_deref().and_then(|p| thumbs.get(ui.ctx(), p)).cloned();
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
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, FontId::proportional(12.0), t.muted);
        }
        (None, _) => {
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, "No screenshot yet", FontId::proportional(12.0), t.muted);
        }
    }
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

/// The task working in the app: agent, mode, state, the last lines of its stream.
fn task(ui: &mut egui::Ui, state: &UiState, app: CraftApp) {
    let t = TOKENS;
    let Some(task) = state.running_task(app) else {
        ui.label(RichText::new("No task is running in this app.").size(12.0).color(t.muted));
        return;
    };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        if let Some(agent) = task.agent {
            let color = match agent {
                AgentKind::Claude => t.claude,
                AgentKind::Codex => t.codex,
                AgentKind::Gemini => t.gemini,
            };
            Frame::NONE.fill(color.gamma_multiply(0.15)).corner_radius(CornerRadius::same(4)).inner_margin(Margin::symmetric(7, 1)).show(ui, |ui| {
                ui.label(RichText::new(agent_name(agent)).size(11.5).strong().color(color));
            });
        }
        let dangerous = task.permission == PermissionMode::Dangerous;
        if dangerous {
            crate::danger_badge::danger_badge(ui, None);
        } else {
            ui.label(RichText::new(task.permission.label()).size(11.5).color(t.muted));
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(task.state.label()).size(11.5).color(t.muted));
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(7.0), Sense::hover());
            ui.painter().circle_filled(rect.center(), 3.5, t.ok);
        });
    });
    let lines = state.stream_tail(&task.id, CARD_LINES);
    Frame::NONE.fill(t.bg).corner_radius(CornerRadius::same(RADIUS)).inner_margin(Margin::symmetric(10, 8)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 2.0;
        if lines.is_empty() {
            ui.label(RichText::new("Waiting for the agent's first steps…").size(11.5).color(t.muted));
        }
        let own = format!("→ {} ", app.as_str());
        for line in lines {
            let text = match line {
                StreamLine::Say(s) => RichText::new(s).size(12.0).color(t.text),
                StreamLine::Tool(s) => RichText::new(s.replacen(&own, "→ ", 1)).font(FontId::monospace(11.5)).color(t.muted),
                StreamLine::Error(s) => RichText::new(s).size(11.5).color(t.danger),
            };
            ui.add(egui::Label::new(text).wrap());
        }
    });
}

/// What the daemon is doing for the app, or how the last thing ended.
fn outcome(ui: &mut egui::Ui, state: &UiState, app: CraftApp) {
    let t = TOKENS;
    if state.busy.contains_key(&app) {
        crate::updates_screen::progress(ui, state, app);
    } else if let Some((ok, text)) = state.app_results.get(&app) {
        ui.add(egui::Label::new(RichText::new(text).size(12.0).color(if *ok { t.ok } else { t.danger })).wrap());
        for warning in state.app_warnings.get(&app).into_iter().flatten() {
            ui.add(egui::Label::new(RichText::new(format!("Warning: {warning}")).size(12.0).color(t.warn)).wrap());
        }
    }
}

fn button(text: &str, primary: bool) -> egui::Button<'static> {
    let t = TOKENS;
    let label = RichText::new(text.to_owned()).color(if primary { t.on_accent } else { t.text });
    let b = egui::Button::new(if primary { label.strong() } else { label }).corner_radius(CornerRadius::same(7));
    if primary { b.fill(t.accent).stroke(Stroke::new(1.0, t.accent)) } else { b.fill(t.raised).stroke(Stroke::new(1.0, t.line)) }
}

/// The buttons the app's state allows.
fn buttons(ui: &mut egui::Ui, state: &mut UiState, a: &AppStatus, actions: &mut Vec<Action>) {
    let enabled = state.connection.shows_content() && !state.busy.contains_key(&a.app);
    let clicked =
        |ui: &mut egui::Ui, text: &str, primary: bool, hint: &str| ui.add_enabled(enabled, button(text, primary)).on_hover_text(hint).clicked();
    let name = a.app.display_name();
    ui.horizontal_wrapped(|ui| match a.state {
        AppState::NotInstalled => {
            let text = state.latest(a.app).map_or_else(|| "Install".to_owned(), |v| format!("Install {v}"));
            if clicked(ui, &text, true, "Downloads the official release and checks its SHA256; installs only after you confirm.") {
                actions.push(Action::App(a.app, AppOp::Prepare(InstallAction::Install)));
            }
        }
        AppState::NotRunning => {
            if clicked(ui, "Start", true, &format!("Opens {name} from /Applications with CraftCrew's channel.")) {
                actions.push(Action::App(a.app, AppOp::Start));
            }
        }
        AppState::RunningWithoutChannel => {
            if clicked(ui, "Restart with channel", true, &format!("Closes {name} and opens it with the channel; asks first.")) {
                state.dialog = Some(Dialog::Restart(a.app));
            }
        }
        AppState::RunningWithChannel => {
            if clicked(ui, "Stop", false, &format!("Closes {name} like Quit; the app itself asks about unsaved changes.")) {
                actions.push(Action::App(a.app, AppOp::Stop));
            }
        }
    });
}

/// CraftCrew's own update: what is new, and "Update and restart" (or, for a release without a
/// built app, the command that updates from its source). `true`: close it.
fn self_update_dialog(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) -> bool {
    use craftcrew_proto::ipc::SelfUpdateState;
    let t = TOKENS;
    let Some(update) = state.self_update.clone() else { return true };
    let latest = update.latest.clone().unwrap_or_default();
    ui.label(RichText::new(format!("CraftCrew {latest} is out")).heading().strong());
    ui.label(RichText::new(format!("You have {}.", update.current)).color(t.muted));
    if let Some(notes) = update.notes.as_deref().filter(|n| !n.trim().is_empty()) {
        egui::ScrollArea::vertical().id_salt("self-update-notes").max_height(180.0).show(ui, |ui| {
            ui.add(egui::Label::new(RichText::new(notes.trim()).size(12.5)).wrap());
        });
    }
    if let Some(page) = update.page.clone()
        && ui.link("The release on GitHub").clicked()
    {
        actions.push(Action::OpenLink(page));
    }
    ui.add_space(4.0);
    let mut close = false;
    match (update.state, update.asset.as_deref()) {
        (SelfUpdateState::Updating, _) => {
            ui.horizontal(|ui| {
                ui.add(egui::Spinner::new().size(14.0));
                ui.label(update.progress.as_deref().unwrap_or("Updating…"));
            });
            ui.label(RichText::new("CraftCrew opens again by itself when the new version is in place.").size(12.0).color(t.muted));
        }
        (SelfUpdateState::Ready, _) => {
            ui.label(RichText::new(format!("CraftCrew {latest} is in place; it opens now.")).color(t.ok));
        }
        (_, Some(asset)) => {
            if update.state == SelfUpdateState::Failed
                && let Some(error) = &update.error
            {
                ui.add(egui::Label::new(RichText::new(format!("The update did not work: {error}")).size(12.0).color(t.danger)).wrap());
            }
            ui.label(format!(
                "Update downloads {asset}, checks it, puts it in place of this CraftCrew and opens the new version. Your sessions, tasks and settings stay."
            ));
            let active = state.active_tasks();
            if active > 0 {
                ui.label(RichText::new(format!("{active} tasks are working: they stop when CraftCrew opens again.")).color(t.warn));
            }
            ui.horizontal(|ui| {
                let label = if update.state == SelfUpdateState::Failed { "Try again" } else { "Update and restart" };
                if ui.add(button(label, true)).clicked() {
                    state.self_update_asked = true;
                    if let Some(u) = state.self_update.as_mut() {
                        u.state = SelfUpdateState::Updating;
                        u.progress = Some("Starting".into());
                        u.error = None;
                    }
                    actions.push(Action::SelfUpdate);
                }
                if ui.add(button("Later", false)).clicked() {
                    close = true;
                }
            });
        }
        (_, None) => {
            let Some(command) = update.command.clone() else {
                ui.label("This release has no built CraftCrew for this computer: download it from the release page.");
                if ui.add(button("Later", false)).clicked() {
                    close = true;
                }
                return close;
            };
            ui.label("This release has no built app for this computer. Update from its source in a terminal:");
            ui.add(egui::Label::new(RichText::new(&command).font(egui::FontId::monospace(11.5))).wrap().selectable(true));
            ui.horizontal(|ui| {
                if ui.add(button("Copy the command", true)).clicked() {
                    ui.ctx().copy_text(command.clone());
                }
                if ui.add(button("Later", false)).clicked() {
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
    let modal = egui::Modal::new(egui::Id::new("craftcrew-dialog"))
        .frame(Frame::NONE.fill(t.panel).stroke(Stroke::new(1.0, t.line)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(18)));
    let response = modal.show(ctx, |ui| {
        ui.set_max_width(460.0);
        ui.spacing_mut().item_spacing.y = 8.0;
        match &dialog {
            Dialog::SelfUpdate => close = self_update_dialog(ui, state, actions),
            Dialog::StopAll => {
                let active: Vec<_> = state.tasks.iter().filter(|t| !t.state.is_terminal()).cloned().collect();
                ui.label(RichText::new(format!("Stop all tasks ({})?", active.len())).heading().strong());
                ui.label("Each agent gets Ctrl+C, then SIGTERM if it does not stop; waiting tasks are cancelled. Changes they already made stay.");
                for task in active.iter().take(8) {
                    ui.horizontal(|ui| {
                        let apps: Vec<&str> = task.apps.iter().map(|a| a.display_name()).collect();
                        let title: String = task.title.lines().next().unwrap_or_default().chars().take(48).collect();
                        ui.label(RichText::new(format!("{title} · {} · {}", apps.join(" + "), task.state.label())).size(12.0));
                        if task.permission.is_dangerous() {
                            crate::danger_badge::danger_badge(ui, None);
                        }
                    });
                }
                if active.len() > 8 {
                    ui.label(RichText::new(format!("… and {} more", active.len() - 8)).size(12.0).color(t.muted));
                }
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let stop = egui::Button::new(RichText::new(format!("Stop all ({})", active.len())).strong().color(t.on_accent))
                        .fill(t.danger)
                        .corner_radius(CornerRadius::same(7));
                    if ui.add(stop).clicked() {
                        actions.push(Action::StopAll);
                        close = true;
                    }
                    if ui.add(button("Cancel", false)).clicked() {
                        close = true;
                    }
                });
            }
            Dialog::Restart(app) => {
                let name = app.display_name();
                ui.label(RichText::new(format!("Restart {name} with the channel?")).heading().strong());
                ui.label(format!(
                    "{name} is open without CraftCrew's channel (from the Dock or Finder). CraftCrew closes it as if you chose Quit, \
                     then opens it with the channel."
                ));
                ui.label(
                    RichText::new("If you have unsaved changes, the app will ask you to save them; nothing is lost without asking.").color(t.warn),
                );
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if ui.add(button("Restart", true)).clicked() {
                        actions.push(Action::App(*app, AppOp::Restart));
                        close = true;
                    }
                    if ui.add(button("Cancel", false)).clicked() {
                        close = true;
                    }
                });
            }
            Dialog::Install(plan) => {
                ui.set_max_width(560.0);
                ui.label(RichText::new(crate::updates_screen::title(plan)).heading().strong());
                // Downloaded and checked already: nothing is changed before the answer.
                if !plan.files.is_empty() {
                    ui.label(RichText::new("Downloaded and checked (SHA256 from SHA256SUMS.txt):").color(t.muted));
                    for f in &plan.files {
                        ui.label(
                            RichText::new(format!(
                                "{} · {} · SHA256 {}",
                                f.name,
                                crate::task_detail::size_text(f.size),
                                crate::updates_screen::short_hash(&f.sha256)
                            ))
                            .font(FontId::monospace(11.5))
                            .color(t.ok),
                        )
                        .on_hover_text(format!("{}\nSHA256 {}", f.path, f.sha256));
                    }
                }
                ui.label(RichText::new("Steps:").color(t.muted));
                for (i, step) in plan.steps.iter().enumerate() {
                    ui.label(format!("{}. {step}", i + 1));
                }
                let running = state.app(plan.app).running;
                if running && plan.action != InstallAction::InstallCli {
                    ui.label(
                        RichText::new(format!(
                            "{} is open: CraftCrew closes it normally (it will ask you about unsaved changes), then starts it again.",
                            plan.app.display_name()
                        ))
                        .color(t.warn),
                    );
                }
                for warning in &plan.warnings {
                    ui.label(RichText::new(warning).color(t.warn));
                }
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if ui.add(button(crate::updates_screen::confirm_label(plan.action), true)).clicked() {
                        actions.push(Action::App(
                            plan.app,
                            AppOp::Apply { action: plan.action, from: plan.from_version.clone(), to: plan.to_version.clone() },
                        ));
                        close = true;
                    }
                    if ui.add(button("Cancel", false)).clicked() {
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
