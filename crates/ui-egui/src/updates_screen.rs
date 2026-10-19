//! The Updates screen: for each official app the installed version, the latest official one, its
//! `<app>-cli` and what can be done (Latest / Install / Update / Roll back). Every
//! action first downloads and checks (`updates.prepare`) and shows the plan; nothing is installed
//! until the user agrees. Progress comes live (`Push::Progress`).

use craftcrew_proto::ipc::{AppUpdate, UpdateState};
use craftcrew_proto::{CraftApp, InstallAction};
use egui::{Align, CornerRadius, FontId, Layout, RichText, Stroke};

use crate::shell::Action;
use crate::state::{AppOp, UiState};
use crate::task_detail::size_text;
use crate::theme::TOKENS;

/// Updates and installs waiting: the number on the menu.
pub fn available(state: &UiState) -> usize {
    state.updates.iter().filter(|u| matches!(u.state, UpdateState::UpdateAvailable | UpdateState::Available)).count()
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

fn button(text: &str, primary: bool) -> egui::Button<'static> {
    let t = TOKENS;
    let label = RichText::new(text.to_owned()).color(if primary { t.on_accent } else { t.text });
    let b = egui::Button::new(if primary { label.strong() } else { label }).corner_radius(CornerRadius::same(7));
    if primary { b.fill(t.accent).stroke(Stroke::new(1.0, t.accent)) } else { b.fill(t.raised).stroke(Stroke::new(1.0, t.line)) }
}

/// What an install of `app` is doing now: the step, and a bar for a download.
pub fn progress(ui: &mut egui::Ui, state: &UiState, app: CraftApp) {
    let t = TOKENS;
    if let Some(busy) = state.busy.get(&app) {
        ui.horizontal(|ui| {
            ui.add(egui::Spinner::new().size(12.0).color(t.muted));
            let step = state.progress.get(&app).map_or(busy.as_str(), |p| p.step.as_str());
            ui.label(RichText::new(step).size(12.0).color(t.muted));
        });
        if let Some(p) = state.progress.get(&app)
            && let (Some(done), Some(total)) = (p.done, p.total)
            && total > 0
        {
            let fraction = (done as f32 / total as f32).clamp(0.0, 1.0);
            ui.add(egui::ProgressBar::new(fraction).desired_height(6.0).text(format!("{} / {}", size_text(done), size_text(total))));
        }
    }
}

pub fn show(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    ui.horizontal(|ui| {
        ui.label(RichText::new("Updates").heading().strong());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let checking = state.checking_updates;
            let b = ui.add_enabled(!checking && state.connection.is_connected(), button(if checking { "Checking…" } else { "Check now" }, false));
            if b.on_hover_text("Asks GitHub for the latest official releases.").clicked() {
                state.checking_updates = true;
                actions.push(Action::CheckUpdates);
            }
            if let Some(at) = state.updates.iter().filter_map(|u| u.checked_at).max() {
                ui.label(RichText::new(format!("Official releases, checked {}", ago(at, now_ms()))).size(12.0).color(t.muted));
            }
        });
    });
    ui.add_space(10.0);
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        egui::Grid::new("craftcrew-updates").num_columns(5).spacing([28.0, 12.0]).min_col_width(80.0).show(ui, |ui| {
            for head in ["App", "Installed", "Latest official", "MCP CLI", ""] {
                ui.label(RichText::new(head).size(12.0).color(t.muted));
            }
            ui.end_row();
            for app in CraftApp::ALL {
                row(ui, state, *app, actions);
                ui.end_row();
            }
        });
        ui.add_space(14.0);
        ui.label(
            RichText::new(
                "Source: github.com/storytold/<app>/releases. CraftCrew downloads the DMG and <app>-cli from the same release, checks \
                 SHA256SUMS.txt and installs only after you confirm. The old version goes to ~/.craftcrew/old-versions.",
            )
            .size(12.0)
            .color(t.muted),
        );
    });
}

fn row(ui: &mut egui::Ui, state: &UiState, app: CraftApp, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let status = state.app(app);
    let update = state.updates.iter().find(|u| u.app == app).cloned().unwrap_or(AppUpdate {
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
    });
    let dim = |text: &str| RichText::new(text).color(t.muted);
    let enabled = state.connection.shows_content() && !state.busy.contains_key(&app);
    ui.horizontal(|ui| {
        ui.label(RichText::new(app.display_name()).strong());
        if let Some(e) = &update.error {
            ui.label(RichText::new("⚠").color(t.warn)).on_hover_text(format!("Checking releases failed: {e}"));
        }
    });
    let from_source = update.source == craftcrew_proto::AppSource::Git;
    ui.horizontal(|ui| {
        ui.label(update.installed.as_deref().map_or_else(|| dim("—"), RichText::new));
        if from_source {
            let label = ui.label(RichText::new("from source").size(11.0).color(t.accent));
            if let Some(commit) = &update.commit {
                label.on_hover_text(format!("Built from its git repository, commit {commit}."));
            }
        }
    });
    ui.horizontal(|ui| {
        ui.label(update.latest.as_ref().map_or_else(|| dim("unknown"), |r| RichText::new(&r.version)));
        if let Some(missing) = update.latest.as_ref().and_then(|r| r.missing_package(app)) {
            ui.label(RichText::new("⚠").color(t.warn)).on_hover_text(missing);
        }
    });
    // The CLI.
    ui.horizontal(|ui| match (&status.cli_version, status.installed) {
        (Some(v), _) => {
            ui.label(RichText::new(format!("{}-cli {v}", app.as_str())).font(FontId::monospace(12.0)));
        }
        (None, true) => {
            ui.label(dim("not installed"));
            if ui
                .add_enabled(enabled, egui::Button::new("Install").small())
                .on_hover_text(format!("{}-cli from the release of the installed version", app.as_str()))
                .clicked()
            {
                actions.push(Action::App(app, AppOp::Prepare(InstallAction::InstallCli)));
            }
        }
        (None, false) => {
            ui.label(dim("—"));
        }
    });
    // What can be done.
    ui.vertical(|ui| {
        ui.horizontal(|ui| {
            let latest = update.latest.as_ref().map(|r| r.version.as_str()).unwrap_or_default();
            match update.state {
                UpdateState::Available => {
                    if ui.add_enabled(enabled, button(&format!("Install {latest}"), true)).clicked() {
                        actions.push(Action::App(app, AppOp::Prepare(InstallAction::Install)));
                    }
                }
                UpdateState::UpdateAvailable => {
                    // Built from source: the update builds the new release's tag.
                    let label = if from_source { format!("Build v{latest}") } else { format!("Update to {latest}") };
                    if ui.add_enabled(enabled, button(&label, true)).clicked() {
                        actions.push(Action::App(app, AppOp::Prepare(InstallAction::Update)));
                    }
                }
                UpdateState::UpToDate => {
                    ui.label(RichText::new("Latest").color(t.ok));
                }
                UpdateState::NewerInstalled => {
                    ui.label(dim("Newer than official"));
                }
                UpdateState::Unknown => {
                    ui.label(dim("—"));
                }
            }
            if let (Some(previous), true) = (&update.previous, status.installed) {
                let b = ui.add_enabled(enabled, button(&format!("Roll back ({previous})"), false));
                if b.on_hover_text(format!("Restores {} {previous} from ~/.craftcrew/old-versions.", app.display_name())).clicked() {
                    actions.push(Action::App(app, AppOp::Prepare(InstallAction::Rollback)));
                }
            }
        });
        progress(ui, state, app);
        if let (true, Some(log)) = (from_source, &update.build_log)
            && ui.link(RichText::new("Open build log").size(12.0)).on_hover_text(log.as_str()).clicked()
        {
            actions.push(Action::OpenFolder(log.clone()));
        }
        if let Some((ok, text)) = state.app_results.get(&app) {
            ui.add(egui::Label::new(RichText::new(text).size(12.0).color(if *ok { t.ok } else { t.danger })).wrap());
        }
        for warning in state.app_warnings.get(&app).into_iter().flatten() {
            ui.add(egui::Label::new(RichText::new(format!("Warning: {warning}")).size(12.0).color(t.warn)).wrap());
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
