//! Settings › Media tools: what the media tools need on this computer (FFmpeg, Python, the tool
//! pack, speech to text, the caption font), from the daemon's dependency registry (`deps.list`,
//! `deps.check`, `deps.prepare`, `deps.install`).
//!
//! - A row per dependency: what it is for, its state, the version and path found, what an
//!   incomplete one lacks, and **Install**, whose hover shows the exact command and its size.
//! - **Install all missing (N)** and each row's Install first ask the daemon what would happen
//!   (`deps.prepare`) and show it: the steps and the exact commands. Nothing is installed before
//!   the user presses **Install now**.
//! - While an install runs: a spinner with the installer's current step (`Push::Dep`). A failure
//!   stays as text that can be selected, with the log's path.
//! - **Check tools again** detects everything anew (its own name: "Check again" on the same
//!   screen asks the agents' CLIs and the apps).
//! - [`session_note`]: above a session's chat, what its last message's skills need and this
//!   computer lacks, with an Install action that opens the confirmation here.
//!
//! The screens only call [`show`] and [`session_note`]; the requests go through [`run`].

use std::collections::BTreeMap;

use craftcrew_proto::deps::{DepId, DepInstallDone, DepPlan, DepProgress, DepRecipe, DepState, DepStatus, RecipeKind};
use egui::{Align, CornerRadius, Layout, Margin, Rect, Sense, Vec2};
use serde_json::{Value, json};

use crate::icons::{self, Icon};
use crate::kit::{self, Button, Mark, Tone};
use crate::link::DaemonLink;
use crate::shell::Action;
use crate::state::{Connection, LinkEvent, Screen, UiState};
use crate::theme::{TOKENS, font, mix};

pub const TITLE: &str = "Media tools";
pub const SUBTITLE: &str =
    "What the agents cut, caption and export video with, without an app: FFmpeg and its tool pack. Nothing is installed before you confirm it.";
/// The button that starts what the confirmation lists.
pub const CONFIRM: &str = "Install now";
/// The button that detects every row anew. Not "Check again": Subscriptions and Health have that
/// on the same screen, and it asks the agents' CLIs and the apps.
pub const CHECK: &str = "Check tools again";
/// What the confirmation says above the commands.
pub const EXACTLY: &str = "CraftCrew will run exactly this:";

/// The setting under the rows: how long a media tool started in the background may work.
pub const JOB_LIMIT: &str = "Stop a background media job after";
const JOB_LIMIT_HELP: &str =
    "A media tool an agent started in the background (a long export or render) is stopped when it works longer than this. What it wrote stays.";
/// Its key in the settings (`config.set`).
pub const JOB_LIMIT_KEY: &str = "media.job_minutes";

/// For how many frames the group is brought into view after its confirmation was asked for.
const REVEAL_FRAMES: u8 = 4;

/// A request of the Media tools group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DepsCall {
    /// `deps.list`: the rows as last detected.
    List,
    /// `deps.check`: detect everything again.
    Check,
    /// `deps.prepare {ids}`: what installing these would do, shown before anything runs.
    Prepare(Vec<DepId>),
    /// `deps.install {ids}`: after the user agreed to the plan.
    Install(Vec<DepId>),
}

/// What the daemon said to a [`DepsCall`], or about an install that runs.
#[derive(Clone, Debug, PartialEq)]
pub enum DepsEvent {
    Rows(Result<Vec<DepStatus>, String>),
    Plan(Result<DepPlan, String>),
    Installed(Result<DepInstallDone, String>),
    Progress(DepProgress),
}

/// How the last install of one row ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Installed,
    /// A terminal window was opened: the user finishes there.
    Terminal,
    Failed {
        error: String,
        /// `~/.craftcrew/logs/deps/<id>-install.log`.
        log: Option<String>,
    },
}

/// The question before an install: these rows, and (once the daemon answered) what would run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Confirm {
    pub ids: Vec<DepId>,
    pub plan: Option<Result<DepPlan, String>>,
}

/// An install that runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Installing {
    pub ids: Vec<DepId>,
    /// The installer's current step.
    pub progress: Option<DepProgress>,
}

/// What the Media tools group knows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MediaToolsState {
    /// `None` until the daemon answered.
    pub rows: Option<Vec<DepStatus>>,
    /// `deps.list` was asked for.
    pub asked: bool,
    /// "Check tools again" runs.
    pub checking: bool,
    pub confirm: Option<Confirm>,
    pub installing: Option<Installing>,
    pub outcomes: BTreeMap<DepId, Outcome>,
    /// A request that failed as a whole.
    pub error: Option<String>,
    /// What the last message sent needs and the computer lacked then (`SessionSent::missing_deps`).
    pub wanted: Vec<DepId>,
    /// The session that message was sent in: its chat offers to install them.
    pub wanted_in: Option<String>,
    /// Bring the group into view for this many frames more (its confirmation was just asked
    /// for; more than one frame, since what is above it may still settle).
    pub reveal: u8,
}

/// A row CraftCrew can install here: not usable as it is, with something to run.
fn installable(row: &DepStatus) -> bool {
    !row.ok() && row.recipe.as_ref().is_some_and(|r| r.kind != RecipeKind::Advice)
}

/// A name for a row that is not listed yet.
fn plain_name(id: DepId) -> &'static str {
    match id {
        DepId::Ffmpeg => "FFmpeg",
        DepId::Python => "Python",
        DepId::FfmpegSkill => "the media tool pack",
        DepId::Whisper => "speech to text",
        DepId::WhisperModel => "the speech model",
        DepId::CaptionFont => "the caption font",
        DepId::Homebrew => "Homebrew",
    }
}

/// "a", "a and b", "a, b and c".
fn listed(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}

impl MediaToolsState {
    fn row(&self, id: DepId) -> Option<&DepStatus> {
        self.rows.as_ref()?.iter().find(|r| r.id == id)
    }

    /// The row's title, or a plain name while it is not listed.
    pub fn title(&self, id: DepId) -> String {
        self.row(id).map_or_else(|| plain_name(id).to_owned(), |r| r.title.clone())
    }

    fn titles(&self, ids: &[DepId]) -> String {
        listed(&ids.iter().map(|id| self.title(*id)).collect::<Vec<_>>())
    }

    /// The rows "Install all missing" would install.
    pub fn missing(&self) -> Vec<DepId> {
        self.rows.iter().flatten().filter(|r| installable(r)).map(|r| r.id).collect()
    }

    /// Of what the last message needed, what is still not usable (all of it while the rows are
    /// not known).
    pub fn still_wanted(&self) -> Vec<DepId> {
        self.wanted.iter().copied().filter(|id| self.row(*id).is_none_or(|r| matches!(r.state, DepState::Missing | DepState::TooOld))).collect()
    }

    /// An install runs, or everything is being detected again.
    pub fn busy(&self) -> bool {
        self.installing.is_some() || self.checking
    }

    /// One row as it is now, in its place.
    fn put(&mut self, row: DepStatus) {
        let rows = self.rows.get_or_insert_with(Vec::new);
        match rows.iter_mut().find(|r| r.id == row.id) {
            Some(old) => *old = row,
            None => rows.push(row),
        }
    }

    pub fn apply(&mut self, event: DepsEvent) {
        match event {
            DepsEvent::Rows(Ok(rows)) => {
                self.checking = false;
                self.error = None;
                // A check of some rows answers with those rows only.
                if self.rows.as_ref().is_none_or(|old| rows.len() >= old.len()) {
                    self.rows = Some(rows);
                } else {
                    for row in rows {
                        self.put(row);
                    }
                }
            }
            DepsEvent::Rows(Err(e)) => {
                self.checking = false;
                self.error = Some(e);
            }
            DepsEvent::Plan(plan) => {
                if let Some(confirm) = &mut self.confirm {
                    confirm.plan = Some(plan);
                }
            }
            DepsEvent::Installed(Ok(done)) => {
                self.installing = None;
                for one in done.installed {
                    let id = one.id;
                    let outcome = match one.error {
                        Some(error) => Some(Outcome::Failed { error, log: one.log }),
                        None if one.opened_terminal => Some(Outcome::Terminal),
                        None if one.ran => Some(Outcome::Installed),
                        None => None,
                    };
                    match outcome {
                        Some(outcome) => self.outcomes.insert(id, outcome),
                        None => self.outcomes.remove(&id),
                    };
                    self.put(one.status);
                }
            }
            DepsEvent::Installed(Err(e)) => {
                self.installing = None;
                self.error = Some(e);
            }
            // Of an install started here; one started elsewhere (the terminal) is not followed.
            DepsEvent::Progress(p) => {
                if let Some(installing) = &mut self.installing {
                    installing.progress = Some(p);
                }
            }
        }
    }
}

/// What installing `ids` would do, from the rows' own recipes: for the sample state, which has
/// no daemon to ask.
fn sample_plan(s: &MediaToolsState, ids: &[DepId]) -> DepPlan {
    let rows: Vec<(&DepStatus, &DepRecipe)> = ids.iter().filter_map(|id| s.row(*id)).filter_map(|r| Some((r, r.recipe.as_ref()?))).collect();
    DepPlan {
        ids: rows.iter().map(|(r, _)| r.id).collect(),
        steps: rows.iter().map(|(r, recipe)| format!("Install {}: {}", r.title, recipe.summary)).collect(),
        commands: rows.iter().filter_map(|(_, recipe)| recipe.command.clone()).collect(),
        size: rows.iter().filter_map(|(_, recipe)| recipe.size.clone()).collect::<Vec<_>>().join(" + "),
        needs_admin: rows.iter().any(|(_, recipe)| recipe.needs_admin),
        opens_terminal: rows.iter().any(|(_, recipe)| recipe.kind == RecipeKind::Terminal),
        warnings: vec!["This is the sample state: nothing is installed from here.".to_owned()],
    }
}

fn rows_of(answer: Result<Value, String>) -> LinkEvent {
    LinkEvent::Deps(DepsEvent::Rows(answer.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string()))))
}

/// Do what the Media tools group asked for: note it in the state, then ask the daemon (the
/// answer comes back as [`LinkEvent::Deps`]). Without a daemon the answer is given here: the
/// sample state shows its own rows' plan and installs nothing.
pub fn run(link: Option<&DaemonLink>, state: &mut UiState, call: DepsCall) {
    let s = &mut state.media_tools;
    match &call {
        DepsCall::List => s.asked = true,
        DepsCall::Check => {
            s.checking = true;
            s.error = None;
            s.outcomes.clear();
        }
        DepsCall::Prepare(ids) => {
            s.confirm = Some(Confirm { ids: ids.clone(), plan: None });
            s.error = None;
            s.reveal = REVEAL_FRAMES;
        }
        DepsCall::Install(ids) => {
            s.confirm = None;
            s.error = None;
            for id in ids {
                s.outcomes.remove(id);
            }
            s.installing = Some(Installing { ids: ids.clone(), progress: None });
        }
    }
    let Some(link) = link else {
        let sample = state.connection == Connection::Demo;
        let offline =
            || if sample { "This is the sample state: nothing is installed from here.".to_owned() } else { "the daemon is not connected".to_owned() };
        let event = match call {
            DepsCall::List | DepsCall::Check if sample => DepsEvent::Rows(Ok(s.rows.clone().unwrap_or_default())),
            DepsCall::Prepare(ids) if sample => DepsEvent::Plan(Ok(sample_plan(s, &ids))),
            DepsCall::List | DepsCall::Check => DepsEvent::Rows(Err(offline())),
            DepsCall::Prepare(_) => DepsEvent::Plan(Err(offline())),
            DepsCall::Install(_) => DepsEvent::Installed(Err(offline())),
        };
        s.apply(event);
        return;
    };
    match call {
        DepsCall::List => link.call("deps.list", Value::Null, |r| Some(rows_of(r))),
        DepsCall::Check => link.call("deps.check", json!({}), |r| Some(rows_of(r))),
        DepsCall::Prepare(ids) => link.call("deps.prepare", json!({"ids": ids}), |r| {
            let plan = r.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string()));
            Some(LinkEvent::Deps(DepsEvent::Plan(plan)))
        }),
        // As long as the daemon lets the steps take (`deps::STEP_MINUTES` each), so its own answer
        // about a slow step is what the row shows.
        DepsCall::Install(ids) => link.call_patiently("deps.install", json!({"ids": ids}), craftcrew_proto::deps::install_wait(ids.len()), |r| {
            let done = r.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string()));
            Some(LinkEvent::Deps(DepsEvent::Installed(done)))
        }),
    }
}

/// A row's state as a badge.
fn state_badge(row: &DepStatus) -> (Tone, Mark, &'static str) {
    match row.state {
        DepState::Ok => (Tone::Success, Mark::Icon(Icon::Check), "Installed"),
        DepState::Missing if row.optional => (Tone::Neutral, Mark::Dot, "Not installed"),
        DepState::Missing => (Tone::Danger, Mark::Icon(Icon::X), "Missing"),
        DepState::TooOld => (Tone::Warning, Mark::Icon(Icon::Alert), "Too old"),
        DepState::Incomplete => (Tone::Warning, Mark::Icon(Icon::Alert), "Incomplete"),
        DepState::Unknown => (Tone::Neutral, Mark::Dot, "Could not be checked"),
    }
}

/// What a row's Install button says on hover: the exact command, its size, and that nothing
/// runs yet.
pub fn install_hint(recipe: &DepRecipe) -> String {
    let mut lines = Vec::new();
    if let Some(command) = &recipe.command {
        lines.push(command.clone());
    }
    if let Some(size) = &recipe.size {
        lines.push(size.clone());
    }
    lines.push(recipe.summary.clone());
    if recipe.kind == RecipeKind::Terminal {
        lines.push("It opens in a terminal window, where you finish it.".to_owned());
    }
    if recipe.needs_admin {
        lines.push("It asks for your administrator password; CraftCrew never types or keeps it.".to_owned());
    }
    lines.push("Nothing runs before you confirm.".to_owned());
    lines.join("\n")
}

/// The installer's current step as one line: "Installing FFmpeg (full build): Pouring ffmpeg-full (step 2 of 3)".
pub fn step_line(s: &MediaToolsState, installing: &Installing) -> String {
    match &installing.progress {
        Some(p) => {
            let count = if p.total > 1 { format!(" (step {} of {})", p.done.saturating_add(1).min(p.total), p.total) } else { String::new() };
            format!("Installing {}: {}{count}", s.title(p.id), p.step.trim())
        }
        None => format!("Installing {}: starting…", s.titles(&installing.ids)),
    }
}

fn line(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::ZERO, TOKENS.line);
}

/// Text the user can select and copy (a command, an installer's error).
fn selectable(ui: &mut egui::Ui, text: &str, font: egui::FontId, color: egui::Color32) {
    ui.add(egui::Label::new(kit::text(text, font, color)).selectable(true).wrap());
}

/// The question before an install. `true`: the user closed it.
fn confirmation(ui: &mut egui::Ui, s: &MediaToolsState, confirm: &Confirm, actions: &mut Vec<Action>) -> bool {
    let t = TOKENS;
    let mut close = false;
    kit::inset().inner_margin(Margin::symmetric(14, 12)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 6.0;
        ui.label(kit::text(format!("Install {}?", s.titles(&confirm.ids)), font::body_strong(), t.text));
        let plan = match &confirm.plan {
            None => {
                ui.horizontal(|ui| {
                    ui.add(egui::Spinner::new().size(14.0));
                    ui.label(kit::text("Reading what this would do…", font::small(), t.muted));
                });
                return;
            }
            Some(Err(e)) => {
                selectable(ui, e, font::small(), t.danger_text);
                if ui.add(Button::secondary("Close").small()).clicked() {
                    close = true;
                }
                return;
            }
            Some(Ok(plan)) => plan,
        };
        for (i, step) in plan.steps.iter().enumerate() {
            ui.add(egui::Label::new(kit::text(format!("{}. {step}", i + 1), font::small(), t.muted)).wrap());
        }
        if !plan.commands.is_empty() {
            ui.add_space(2.0);
            ui.label(kit::text(EXACTLY, font::small_strong(), t.text));
            for command in &plan.commands {
                selectable(ui, command, font::mono(), t.text);
            }
        }
        if !plan.size.is_empty() {
            ui.label(kit::text(format!("Size: {}", plan.size), font::small(), t.muted));
        }
        if !plan.commands.is_empty() {
            ui.add(egui::Label::new(kit::text(craftcrew_proto::deps::step_limit_note(), font::small(), t.muted)).wrap());
        }
        if plan.opens_terminal {
            ui.add(
                egui::Label::new(kit::text(
                    "A step opens a terminal window: you finish it there, then press Check tools again.",
                    font::small(),
                    t.muted,
                ))
                .wrap(),
            );
        }
        if plan.needs_admin {
            ui.add(
                egui::Label::new(kit::text(
                    "A step asks for your administrator password, in that terminal window. CraftCrew never types or keeps it.",
                    font::small(),
                    t.warn_text,
                ))
                .wrap(),
            );
        }
        for warning in &plan.warnings {
            ui.add(egui::Label::new(kit::text(warning, font::small(), t.warn_text)).wrap());
        }
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            // Nothing to run (everything is there, or only advice): only a way out.
            if !plan.ids.is_empty() && !plan.commands.is_empty() && ui.add(Button::primary(CONFIRM).icon(Icon::Download).small()).clicked() {
                actions.push(Action::Deps(DepsCall::Install(plan.ids.clone())));
            }
            if ui.add(Button::secondary("Cancel").small()).clicked() {
                close = true;
            }
        });
    });
    close
}

/// How the last install of a row ended, under the row.
fn outcome(ui: &mut egui::Ui, outcome: &Outcome, actions: &mut Vec<Action>) {
    let t = TOKENS;
    match outcome {
        Outcome::Installed => {
            ui.label(kit::text("Installed.", font::small(), t.ok));
        }
        Outcome::Terminal => {
            ui.add(
                egui::Label::new(kit::text(
                    "A terminal window is open: finish the install there, then press Check tools again.",
                    font::small(),
                    t.muted,
                ))
                .wrap(),
            );
        }
        Outcome::Failed { error, log } => {
            selectable(ui, &format!("Not installed: {error}"), font::small(), t.danger_text);
            if let Some(log) = log {
                ui.horizontal(|ui| {
                    ui.label(kit::text("Log", font::small(), t.faint));
                    if kit::path_chip(ui, kit::short_name(log), log).is_some() {
                        actions.push(Action::Reveal(log.clone()));
                    }
                });
            }
        }
    }
}

/// One dependency: what it is and how it stands on the left, its Install on the right.
fn dep_row(ui: &mut egui::Ui, s: &MediaToolsState, row: &DepStatus, last: bool, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let installing = s.installing.as_ref().is_some_and(|i| i.ids.contains(&row.id));
    ui.horizontal_top(|ui| {
        let width = (ui.available_width() - 132.0).max(180.0);
        ui.allocate_ui_with_layout(egui::vec2(width, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_max_width(width);
            ui.spacing_mut().item_spacing.y = 3.0;
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.label(kit::text(&row.title, font::body_strong(), t.text));
                let (tone, mark, label) = state_badge(row);
                kit::badge(ui, tone, mark, label);
                if row.optional {
                    kit::badge(ui, Tone::Neutral, Mark::None, "Optional");
                }
            });
            ui.add(egui::Label::new(kit::text(format!("For {}.", row.purpose), font::small(), t.muted)).wrap());
            if row.version.is_some() || row.path.is_some() {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    if let Some(version) = &row.version {
                        ui.label(kit::text(format!("Version {version}"), font::small(), t.muted));
                    }
                    if let Some(path) = &row.path
                        && kit::path_chip(ui, kit::short_name(path), path).is_some()
                    {
                        actions.push(Action::Reveal(path.clone()));
                    }
                });
            }
            // What an incomplete one lacks; the registry's sentence only when it says more than that.
            let lacking = row.lacking.join(", ");
            if !row.lacking.is_empty() {
                ui.add(egui::Label::new(kit::text(format!("It lacks: {lacking}"), font::small(), t.warn_text)).wrap());
            }
            if let Some(problem) = row.problem.as_ref().filter(|p| row.lacking.is_empty() || !p.contains(&lacking)) {
                let color = if row.ok() { t.faint } else { t.warn_text };
                ui.add(egui::Label::new(kit::text(problem, font::small(), color)).wrap());
            }
            // What the user can do where CraftCrew can run nothing.
            if let Some(recipe) = row.recipe.as_ref().filter(|r| r.kind == RecipeKind::Advice && !row.ok()) {
                selectable(ui, &format!("To install it: {}", recipe.summary), font::small(), t.muted);
            }
            if let Some(o) = s.outcomes.get(&row.id) {
                outcome(ui, o, actions);
            }
        });
        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
            if installing {
                ui.add(egui::Spinner::new().size(16.0));
            } else if let Some(recipe) = row.recipe.as_ref().filter(|_| installable(row)) {
                let label = if row.state == DepState::TooOld { "Update" } else { "Install" };
                let button = ui.add_enabled(!s.busy(), Button::secondary(label).icon(Icon::Download).small());
                // Each row's button says which row it installs to someone who hears the screen.
                let enabled = !s.busy();
                button.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, format!("{label} {}", row.title)));
                if button.on_hover_text(install_hint(recipe)).on_disabled_hover_text("Wait for what runs now to end.").clicked() {
                    actions.push(Action::Deps(DepsCall::Prepare(vec![row.id])));
                }
            }
        });
    });
    if !last {
        ui.add_space(4.0);
        line(ui);
        ui.add_space(4.0);
    }
}

/// "4 of 7 ready · 2 can be installed".
fn summary(rows: &[DepStatus], missing: usize) -> String {
    let ready = rows.iter().filter(|r| r.ok()).count();
    let mut text = format!("{ready} of {} ready", rows.len());
    if missing > 0 {
        text.push_str(&format!(" · {missing} can be installed"));
    }
    text
}

/// The Media tools group of the Settings screen.
pub fn show(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    if !state.media_tools.asked && state.connection.is_connected() {
        state.media_tools.asked = true;
        actions.push(Action::Deps(DepsCall::List));
    }
    // Drawn from a copy: what a click changes is noted afterwards.
    let s = state.media_tools.clone();
    let missing = s.missing();
    let mut close = false;
    let card = kit::card().inner_margin(Margin::ZERO).show(ui, |ui| {
        ui.set_width(ui.available_width());
        egui::Frame::NONE.inner_margin(Margin::symmetric(20, 14)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::hover());
                ui.painter().rect_filled(rect, CornerRadius::same(8), mix(t.accent, t.panel, 0.2));
                icons::paint(ui.painter(), Rect::from_center_size(rect.center(), Vec2::splat(16.0)), Icon::Play, t.accent_text, 1.6);
                ui.add_space(4.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.label(kit::text(TITLE, font::subheading(), t.text));
                    ui.add(egui::Label::new(kit::text(SUBTITLE, font::small(), t.muted)).wrap());
                });
            });
        });
        line(ui);
        egui::Frame::NONE.inner_margin(Margin { left: 20, right: 20, top: 12, bottom: 16 }).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 8.0;
            let Some(rows) = &s.rows else {
                match &s.error {
                    Some(e) => selectable(ui, &format!("The media tools could not be listed: {e}"), font::small(), t.danger_text),
                    None => {
                        ui.label(kit::text("Looking for the media tools…", font::body(), t.muted));
                    }
                }
                return;
            };
            ui.horizontal(|ui| {
                ui.set_min_height(28.0);
                ui.label(kit::text(summary(rows, missing.len()), font::small(), t.muted));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    if s.checking {
                        ui.label(kit::text("Checking…", font::small(), t.muted));
                        ui.add(egui::Spinner::new().size(14.0));
                    } else {
                        let again = ui.add_enabled(!s.busy(), Button::ghost(CHECK).icon(Icon::Refresh).small());
                        if again.on_hover_text("Look for every row again (after you installed something yourself)").clicked() {
                            actions.push(Action::Deps(DepsCall::Check));
                        }
                    }
                    if !missing.is_empty() {
                        let all = Button::primary(format!("Install all missing ({})", missing.len())).icon(Icon::Download).small();
                        if ui.add_enabled(!s.busy(), all).on_hover_text("Shows every command first; nothing runs before you confirm.").clicked() {
                            actions.push(Action::Deps(DepsCall::Prepare(missing.clone())));
                        }
                    }
                });
            });
            if let Some(installing) = &s.installing {
                kit::inset().inner_margin(Margin::symmetric(14, 10)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.add(egui::Spinner::new().size(16.0));
                        ui.add(egui::Label::new(kit::text(step_line(&s, installing), font::small(), t.text)).wrap());
                    });
                    ui.label(kit::text("This can take several minutes. You can keep working.", font::caption_regular(), t.faint));
                });
            }
            if let Some(confirm) = &s.confirm {
                close = confirmation(ui, &s, confirm, actions);
            }
            if let Some(e) = &s.error {
                selectable(ui, e, font::small(), t.danger_text);
            }
            line(ui);
            for (i, row) in rows.iter().enumerate() {
                dep_row(ui, &s, row, i + 1 == rows.len(), actions);
            }
        });
        // How long a media tool may work in the background (`[media] job_minutes`).
        line(ui);
        egui::Frame::NONE.inner_margin(Margin::symmetric(20, 6)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            crate::settings_screen::setting(ui, JOB_LIMIT, Some(JOB_LIMIT_HELP), true, |ui| {
                crate::settings_screen::number(ui, &mut state.settings, JOB_LIMIT_KEY, 1..=1440, " min", actions);
            });
        });
    });
    if state.media_tools.reveal > 0 {
        state.media_tools.reveal -= 1;
        card.response.scroll_to_me(Some(Align::Min));
        ui.ctx().request_repaint();
    }
    if close {
        state.media_tools.confirm = None;
    }
    ui.add_space(16.0);
}

/// Above the chat of `session`: what its last message's skills need and this computer lacks. Its
/// Install opens the confirmation in Settings › Media tools; nothing is installed from here.
pub fn session_note(ui: &mut egui::Ui, state: &mut UiState, session: &str, actions: &mut Vec<Action>) {
    if state.media_tools.wanted_in.as_deref() != Some(session) || state.media_tools.installing.is_some() {
        return;
    }
    let wanted = state.media_tools.still_wanted();
    if wanted.is_empty() {
        return;
    }
    ui.add_space(4.0);
    let them = if wanted.len() == 1 { "it" } else { "them" };
    let message = format!("Not on this computer: {}. The skills of this message need {them}.", state.media_tools.titles(&wanted));
    if kit::hint_line(ui, Tone::Warning, Icon::Alert, message, Some("Install")) {
        actions.push(Action::Deps(DepsCall::Prepare(wanted)));
        state.screen = Screen::Settings;
    }
}

/// The sample state's rows: a plain FFmpeg, no tool pack, speech to text not installed.
pub fn demo() -> MediaToolsState {
    let now = 1_765_000_000_000;
    let row = |id: DepId, title: &str, purpose: &str, optional: bool, state: DepState, version: Option<&str>, path: Option<&str>| DepStatus {
        id,
        title: title.to_owned(),
        purpose: purpose.to_owned(),
        optional,
        state,
        path: path.map(str::to_owned),
        version: version.map(str::to_owned),
        lacking: Vec::new(),
        problem: None,
        recipe: None,
        checked_at: now,
        deep: false,
    };
    let recipe = |kind: RecipeKind, command: &str, summary: &str, size: &str, needs: &[DepId]| {
        Some(DepRecipe {
            kind,
            command: Some(command.to_owned()),
            summary: summary.to_owned(),
            size: Some(size.to_owned()),
            needs_admin: false,
            needs: needs.to_vec(),
        })
    };
    let mut ffmpeg = row(
        DepId::Ffmpeg,
        "FFmpeg (full build)",
        "every media tool: cutting, joining, captions, titles, audio, exports",
        false,
        DepState::Incomplete,
        Some("7.1.1"),
        Some("/opt/homebrew/bin/ffmpeg"),
    );
    ffmpeg.lacking = ["drawtext", "subtitles", "vidstabdetect", "vidstabtransform"].map(str::to_owned).to_vec();
    ffmpeg.problem = Some("this build has no drawtext, subtitles, vidstabdetect, vidstabtransform: the media tools that need them fail".to_owned());
    ffmpeg.recipe = recipe(
        RecipeKind::PackageManager,
        "brew install ffmpeg-full",
        "Homebrew's full FFmpeg build (the plain `ffmpeg` formula has no captions, titles or stabilizing)",
        "about 60 MB, plus up to 100 formulae it depends on (about 760 MB installed)",
        &[DepId::Homebrew],
    );
    let python = row(DepId::Python, "Python", "running the media tool pack", false, DepState::Ok, Some("3.13.1"), Some("/opt/homebrew/bin/python3"));
    let mut pack =
        row(DepId::FfmpegSkill, "Media tool pack (ffmpeg-skill)", "the media tools themselves (41 tools)", false, DepState::Missing, None, None);
    pack.problem = Some("ffmpeg-skill 4.40.11 is not in ~/.craftcrew/tools".to_owned());
    pack.recipe = recipe(
        RecipeKind::Download,
        "https://registry.npmjs.org/ffmpeg-skill/-/ffmpeg-skill-4.40.11.tgz",
        "ffmpeg-skill 4.40.11 (MIT) from the npm registry, checked against its pinned SHA-256",
        "1.3 MB download, 3.9 MB on disk",
        &[],
    );
    let mut whisper =
        row(DepId::Whisper, "Speech to text (whisper.cpp)", "captions from speech and cutting filler words", true, DepState::Missing, None, None);
    whisper.recipe = recipe(RecipeKind::PackageManager, "brew install whisper-cpp", "whisper.cpp from Homebrew", "about 7 MB", &[DepId::Homebrew]);
    let mut model = row(DepId::WhisperModel, "Speech model", "captions from speech and cutting filler words", true, DepState::Missing, None, None);
    model.recipe = recipe(
        RecipeKind::Download,
        "https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1/ggml-base.bin",
        "whisper.cpp's multilingual base model, checked against its pinned SHA-256",
        "148 MB download",
        &[],
    );
    let font = row(
        DepId::CaptionFont,
        "Caption font (DejaVu Sans)",
        "captions and titles in the default face",
        true,
        DepState::Ok,
        None,
        Some("/Users/you/Library/Fonts/DejaVuSans.ttf"),
    );
    let brew = row(DepId::Homebrew, "Homebrew", "installing the rows above", true, DepState::Ok, Some("5.0.4"), Some("/opt/homebrew/bin/brew"));
    MediaToolsState { rows: Some(vec![ffmpeg, python, pack, whisper, model, font, brew]), asked: true, ..MediaToolsState::default() }
}

#[cfg(test)]
mod tests {
    use craftcrew_proto::deps::DepInstalled;

    use super::*;

    #[test]
    fn what_can_be_installed_and_what_a_button_says() {
        let s = demo();
        assert_eq!(s.missing(), [DepId::Ffmpeg, DepId::FfmpegSkill, DepId::Whisper, DepId::WhisperModel]);
        let rows = s.rows.clone().unwrap_or_default();
        assert_eq!(summary(&rows, 4), "3 of 7 ready · 4 can be installed");
        let hint = install_hint(rows[0].recipe.as_ref().unwrap());
        assert!(hint.starts_with("brew install ffmpeg-full\nabout 60 MB") && hint.ends_with("Nothing runs before you confirm."), "{hint}");
        assert_eq!(s.titles(&[DepId::Ffmpeg, DepId::Python, DepId::FfmpegSkill]), "FFmpeg (full build), Python and Media tool pack (ffmpeg-skill)");
        // A row that is not listed yet still has a name.
        assert_eq!(MediaToolsState::default().titles(&[DepId::Ffmpeg, DepId::FfmpegSkill]), "FFmpeg and the media tool pack");
    }

    #[test]
    fn an_install_from_the_question_to_its_end() {
        let mut s = demo();
        s.confirm = Some(Confirm { ids: vec![DepId::FfmpegSkill], plan: None });
        let plan = sample_plan(&s, &[DepId::FfmpegSkill]);
        assert_eq!(plan.commands, ["https://registry.npmjs.org/ffmpeg-skill/-/ffmpeg-skill-4.40.11.tgz"]);
        s.apply(DepsEvent::Plan(Ok(plan.clone())));
        assert_eq!(s.confirm.as_ref().and_then(|c| c.plan.clone()), Some(Ok(plan)));
        // It runs: the installer's step is followed.
        s.confirm = None;
        s.installing = Some(Installing { ids: vec![DepId::Ffmpeg, DepId::FfmpegSkill], progress: None });
        assert_eq!(step_line(&s, s.installing.as_ref().unwrap()), "Installing FFmpeg (full build) and Media tool pack (ffmpeg-skill): starting…");
        s.apply(DepsEvent::Progress(DepProgress {
            id: DepId::Ffmpeg,
            step: "Pouring ffmpeg-full--8.0.arm64_sequoia.bottle.tar.gz".into(),
            done: 1,
            total: 2,
        }));
        assert_eq!(
            step_line(&s, s.installing.as_ref().unwrap()),
            "Installing FFmpeg (full build): Pouring ffmpeg-full--8.0.arm64_sequoia.bottle.tar.gz (step 2 of 2)"
        );
        // One row installed, one failed: each row says how it went, and is as detected afterwards.
        let rows = s.rows.clone().unwrap_or_default();
        let mut full = rows[0].clone();
        (full.state, full.lacking, full.problem, full.recipe) = (DepState::Ok, Vec::new(), None, None);
        let done = DepInstallDone {
            installed: vec![
                DepInstalled {
                    id: DepId::Ffmpeg,
                    ran: true,
                    opened_terminal: false,
                    log: Some("/h/logs/deps/ffmpeg-install.log".into()),
                    error: None,
                    status: full,
                },
                DepInstalled {
                    id: DepId::FfmpegSkill,
                    ran: true,
                    opened_terminal: false,
                    log: Some("/h/logs/deps/ffmpeg-skill-install.log".into()),
                    error: Some("the download's SHA-256 is not the pinned one".into()),
                    status: rows[2].clone(),
                },
            ],
        };
        s.apply(DepsEvent::Installed(Ok(done)));
        assert!(s.installing.is_none());
        assert_eq!(s.outcomes.get(&DepId::Ffmpeg), Some(&Outcome::Installed));
        assert!(
            matches!(s.outcomes.get(&DepId::FfmpegSkill), Some(Outcome::Failed { error, log: Some(log) }) if error.contains("SHA-256") && log.ends_with("ffmpeg-skill-install.log"))
        );
        assert_eq!(s.missing(), [DepId::FfmpegSkill, DepId::Whisper, DepId::WhisperModel]);
        // What a message needed is asked for only while it is still not there.
        s.wanted = vec![DepId::Ffmpeg, DepId::Python, DepId::FfmpegSkill];
        assert_eq!(s.still_wanted(), [DepId::FfmpegSkill]);
    }
}
