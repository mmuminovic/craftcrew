//! The Recipes screen (the redesign's `05-recipes`): the built-in recipes and the user's as cards
//! with an icon, each with what it needs; for the chosen one a header card (Built-in, the
//! description, the apps, "Make your own copy") and three numbered sections: **Variables**,
//! **Steps and permissions** (the steps as a flow, those that run together side by side, each with
//! its mode, and one for the whole recipe; "Dangerously skip permissions" included) and **Run**
//! ("Dry run", "Run"); and an editor for the user's recipes (`~/.craftcrew/recipes/`) that shows the
//! daemon's errors with line and column. Everything goes through the daemon: `recipes.list`,
//! `recipes.preview`, `recipes.run`, `recipes.validate`, `recipes.save`.

use std::collections::BTreeMap;

use craftcrew_proto::PermissionMode;
use craftcrew_proto::ipc::{RecipeCheck, RecipeEntry, RecipePreview, RecipeRunSummary, RecipeVarInfo};
use egui::{Align, Color32, CornerRadius, Layout, Margin, Rect, Sense, Stroke, StrokeKind, Vec2};
use serde_json::{Value, json};

use crate::icons::{self, Icon};
use crate::kit::{self, Button, Chip, Mark, Tone};
use crate::permission_select::{permission_select, permission_select_sized};
use crate::prompt_bar::DANGER_NOTE;
use crate::recipe_run::RunView;
use crate::shell::{Action, Pick};
use crate::state::UiState;
use crate::theme::{TOKENS, font, mix};

const LIST_WIDTH: f32 = 300.0;

/// A request of this screen to the daemon.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecipeCall {
    List,
    Preview(Value),
    Run(Value),
    Validate(String),
    Save {
        key: String,
        source: String,
    },
    /// `recipes.runs`: the latest runs.
    Runs,
    /// `recipes.get`: a run, to watch.
    Open(String),
    /// `recipes.pick {id, step}`: that step's result opened in its app.
    Pick {
        id: String,
        step: String,
    },
    /// `recipes.cancel`.
    CancelRun(String),
    /// `recipes.resume`.
    Resume(String),
}

/// The editor of a user's recipe.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Editor {
    /// The file name without `.toml`.
    pub key: String,
    pub source: String,
    /// The daemon's last word on it.
    pub check: Option<RecipeCheck>,
    pub error: Option<String>,
    pub busy: bool,
}

/// What the screen has chosen and what the daemon said.
#[derive(Clone, Debug, PartialEq)]
pub struct RecipesState {
    pub list: Option<Vec<RecipeEntry>>,
    /// Why the last `recipes.list` failed, in plain words; `None` once one worked.
    pub load_error: Option<String>,
    /// The list is to be asked for (again).
    pub dirty: bool,
    pub selected: Option<String>,
    /// The values typed for the chosen recipe's variables.
    pub vars: BTreeMap<String, String>,
    /// The mode chosen for the whole recipe (the steps without their own).
    pub whole: Option<PermissionMode>,
    /// A mode chosen for a step.
    pub steps: BTreeMap<String, PermissionMode>,
    pub preview: Option<Result<RecipePreview, String>>,
    pub busy: bool,
    pub error: Option<String>,
    /// The run started here last, as pushed.
    pub started: Option<RecipeRunSummary>,
    pub editor: Option<Editor>,
    /// The dangerous-mode question is open.
    pub confirming: bool,
    pub dont_ask: bool,
    /// The latest runs (`recipes.runs`), newest first.
    pub runs: Option<Vec<RecipeRunSummary>>,
    /// The run being watched.
    pub run: Option<RunView>,
}

impl Default for RecipesState {
    fn default() -> Self {
        Self {
            list: None,
            load_error: None,
            dirty: true,
            selected: None,
            vars: BTreeMap::new(),
            whole: None,
            steps: BTreeMap::new(),
            preview: None,
            busy: false,
            error: None,
            started: None,
            editor: None,
            confirming: false,
            dont_ask: false,
            runs: None,
            run: None,
        }
    }
}

impl RecipesState {
    /// A run's summary as pushed: the run watched, the list of runs, the one started here.
    pub fn run_changed(&mut self, run: RecipeRunSummary) {
        if let Some(view) = self.run.as_mut().filter(|v| v.info.summary.id == run.id) {
            view.info.summary = run.clone();
        }
        if let Some(runs) = self.runs.as_mut() {
            match runs.iter_mut().find(|r| r.id == run.id) {
                Some(r) => *r = run.clone(),
                None => runs.insert(0, run.clone()),
            }
        }
        if let Some(started) = self.started.as_mut().filter(|s| s.id == run.id) {
            *started = run;
        }
    }

    pub fn entry(&self) -> Option<&RecipeEntry> {
        let list = self.list.as_ref()?;
        match &self.selected {
            Some(key) => list.iter().find(|e| &e.key == key),
            None => list.first(),
        }
    }

    /// The variable of the chosen recipe a dropped file goes to: its first path variable that is
    /// still empty, else its first path variable.
    pub fn path_variable(&self) -> Option<String> {
        let paths: Vec<&RecipeVarInfo> = self.entry()?.vars.iter().filter(|v| path_kind(v).is_some()).collect();
        let empty = paths.iter().find(|v| self.vars.get(&v.name).is_none_or(|x| x.trim().is_empty()));
        empty.or(paths.first()).map(|v| v.name.clone())
    }

    /// Another recipe: what was chosen for the last one goes.
    pub fn select(&mut self, key: &str) {
        if self.selected.as_deref() != Some(key) {
            self.selected = Some(key.to_owned());
            self.vars.clear();
            self.whole = None;
            self.steps.clear();
            self.preview = None;
            self.error = None;
        }
    }
}

/// The mode of the whole recipe as shown: chosen, the recipe's own, the default.
pub fn whole_mode(state: &UiState, e: &RecipeEntry) -> PermissionMode {
    state.recipes.whole.or(e.permission).unwrap_or(state.defaults.permission)
}

/// A step's mode as shown: chosen for it, its own in the recipe, the whole recipe's.
pub fn step_mode(state: &UiState, e: &RecipeEntry, id: &str) -> PermissionMode {
    let own = e.steps.iter().find(|s| s.id == id).and_then(|s| s.permission);
    state.recipes.steps.get(id).copied().or(own).unwrap_or_else(|| whole_mode(state, e))
}

/// The `recipes.run` / `recipes.preview` params, or why not.
pub fn request(state: &UiState) -> Result<Value, String> {
    let e = state.recipes.entry().ok_or("Pick a recipe.")?;
    if let Some(first) = e.errors.first() {
        return Err(format!("The recipe is not valid: {first}"));
    }
    let mut vars = serde_json::Map::new();
    for v in &e.vars {
        match state.recipes.vars.get(&v.name).map(|s| s.trim()).filter(|s| !s.is_empty()) {
            Some(value) => {
                vars.insert(v.name.clone(), json!(value));
            }
            None if v.default.is_none() => return Err(format!("Fill in the variable \"{}\".", v.name)),
            None => {}
        }
    }
    // Every step's mode as shown, so what is seen is what runs.
    let modes: serde_json::Map<String, Value> = e.steps.iter().map(|s| (s.id.clone(), json!(step_mode(state, e, &s.id)))).collect();
    let path = if e.builtin { format!("built-in: {}.toml", e.key) } else { e.origin.clone() };
    Ok(json!({"source": e.source, "path": path, "vars": vars, "step_permissions": modes}))
}

fn any_dangerous(state: &UiState) -> bool {
    state.recipes.entry().is_some_and(|e| e.steps.iter().any(|s| step_mode(state, e, &s.id).is_dangerous()))
}

fn run(state: &mut UiState, actions: &mut Vec<Action>) {
    match request(state) {
        Err(e) => state.recipes.error = Some(e),
        Ok(_) if any_dangerous(state) && state.defaults.confirm_dangerous => {
            state.recipes.error = None;
            state.recipes.confirming = true;
            state.recipes.dont_ask = false;
        }
        Ok(params) => {
            state.recipes.error = None;
            state.recipes.busy = true;
            actions.push(Action::Recipes(RecipeCall::Run(params)));
        }
    }
}

/// The width of "Browse…" beside a path variable.
const BROWSE_WIDTH: f32 = 112.0;

/// What a recipe's variable asks for when it is a path: a file, a folder, or `None` for plain
/// text. What the recipe says of it comes first (`type = "file"`, `"folder"`, `"choice"`); for
/// one it says nothing of, how it names and describes it ("RAW photo (absolute path)", "output
/// folder").
pub fn path_kind(var: &RecipeVarInfo) -> Option<Pick> {
    match var.kind.as_str() {
        "file" => return Some(Pick::Files),
        "folder" => return Some(Pick::Folders),
        "choice" => return None,
        _ => {}
    }
    let text = format!("{} {}", var.name, var.description.as_deref().unwrap_or_default()).to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| text.split(|c: char| !c.is_alphanumeric()).any(|part| part == *w));
    if has(&["folder", "directory", "dir"]) {
        Some(Pick::Folders)
    } else if has(&["path", "file"]) {
        Some(Pick::Files)
    } else {
        None
    }
}

pub fn show(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    kit::page_header(ui, "Recipes", Some("Combinations across several apps, step by step."), |ui| {
        if ui.add(Button::primary("New recipe").icon(Icon::Plus)).on_hover_text("Your recipe in ~/.craftcrew/recipes/").clicked() {
            state.recipes.editor = Some(Editor { key: "my-recipe".into(), source: NEW_RECIPE.into(), ..Editor::default() });
            state.recipes.run = None;
        }
        if ui.add(Button::ghost("Refresh").icon(Icon::Refresh)).on_hover_text("Reads the recipes again.").clicked() {
            state.recipes.dirty = true;
        }
    });
    let Some(list) = state.recipes.list.clone() else {
        match state.recipes.load_error.clone() {
            Some(error) => {
                if kit::load_error(ui, &error) {
                    state.recipes.load_error = None;
                    state.recipes.dirty = true;
                }
            }
            None => {
                ui.label(kit::text("Loading recipes…", font::body(), t.muted));
            }
        }
        return;
    };
    if state.recipes.run.is_some() {
        // A run watched takes the whole width: its graph needs it.
        egui::ScrollArea::vertical().id_salt("recipe-run").auto_shrink([false, false]).show(ui, |ui| crate::recipe_run::show(ui, state, actions));
    } else {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 24.0;
            ui.allocate_ui_with_layout(Vec2::new(LIST_WIDTH, ui.available_height()), Layout::top_down(Align::Min), |ui| {
                egui::ScrollArea::vertical().id_salt("recipe-list").auto_shrink([false, false]).show(ui, |ui| recipe_list(ui, state, &list, actions));
            });
            let size = Vec2::new(ui.available_width(), ui.available_height());
            ui.allocate_ui_with_layout(size, Layout::top_down(Align::Min), |ui| {
                egui::ScrollArea::vertical().id_salt("recipe-detail").auto_shrink([false, false]).show(ui, |ui| {
                    if state.recipes.editor.is_some() {
                        editor(ui, state, actions);
                    } else {
                        detail(ui, state, actions);
                    }
                });
            });
        });
    }
    if state.recipes.confirming {
        match crate::prompt_bar::ask_dangerous(ui.ctx(), "craftcrew-recipe-dangerous", &mut state.recipes.dont_ask, "Run without asking") {
            Some(true) => {
                if state.recipes.dont_ask {
                    state.defaults.confirm_dangerous = false;
                    actions.push(Action::SetConfig("confirm_dangerous".into(), "false".into()));
                }
                state.recipes.confirming = false;
                if let Ok(params) = request(state) {
                    state.recipes.busy = true;
                    actions.push(Action::Recipes(RecipeCall::Run(params)));
                }
            }
            Some(false) => state.recipes.confirming = false,
            None => {}
        }
    }
}

/// Each built-in recipe's icon (the redesign's list); a user's recipe is a book.
fn recipe_icon(key: &str) -> Icon {
    match key {
        k if k.contains("better") || k.contains("judge") => Icon::Scale,
        k if k.contains("audit") => Icon::Eye,
        k if k.contains("logo") || k.contains("format") => Icon::Layers,
        k if k.contains("pdf") || k.contains("raw") => Icon::File,
        k if k.contains("resize") || k.contains("platform") => Icon::Resize,
        k if k.contains("same") || k.contains("everywhere") => Icon::Repeat,
        _ => Icon::Book,
    }
}

/// A card of the list: an icon tile, the name, a line under it; framed in violet when chosen.
fn row(ui: &mut egui::Ui, on: bool, id: &str, label: &str, icon: Option<Icon>, add: impl FnOnce(&mut egui::Ui)) -> egui::Response {
    let t = TOKENS;
    let frame = if on { kit::card_selected() } else { kit::card() };
    let inner = frame.corner_radius(CornerRadius::same(10)).inner_margin(Margin::symmetric(14, 10)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            if let Some(icon) = icon {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::hover());
                ui.painter().rect_filled(rect, CornerRadius::same(8), if on { mix(t.accent, t.panel, 0.25) } else { t.raised });
                icons::paint(
                    ui.painter(),
                    Rect::from_center_size(rect.center(), Vec2::splat(16.0)),
                    icon,
                    if on { t.accent_text } else { t.muted },
                    1.6,
                );
                ui.add_space(4.0);
            }
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                add(ui);
            });
        });
    });
    let response = ui.interact(inner.response.rect, ui.id().with(("recipe", id)), Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, label));
    if response.hovered() && !on {
        ui.painter().rect_stroke(inner.response.rect, CornerRadius::same(10), Stroke::new(1.0, t.line_strong), StrokeKind::Inside);
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn recipe_list(ui: &mut egui::Ui, state: &mut UiState, list: &[RecipeEntry], actions: &mut Vec<Action>) {
    let t = TOKENS;
    ui.set_width(LIST_WIDTH);
    ui.spacing_mut().item_spacing.y = 8.0;
    if list.is_empty() {
        kit::empty_state(ui, Icon::Book, "No recipes", "\"New recipe\" writes your first one.");
    }
    let chosen = if state.recipes.editor.is_some() || state.recipes.run.is_some() { None } else { state.recipes.entry().map(|e| e.key.clone()) };
    for e in list {
        let on = chosen.as_deref() == Some(e.key.as_str());
        let response = row(ui, on, &e.key, &e.name, Some(recipe_icon(&e.key)), |ui| {
            ui.label(kit::text(&e.name, font::body_strong(), if e.errors.is_empty() { t.text } else { t.danger }));
            let n = e.apps.len();
            let mut sub = match n {
                0 => String::new(),
                1 => "1 app · ".to_owned(),
                _ => format!("{n} apps · "),
            };
            sub.push_str(if e.builtin { "built-in" } else { "yours" });
            ui.label(kit::text(sub, font::small(), t.muted));
            if !e.errors.is_empty() {
                ui.label(kit::text("not valid", font::small(), t.danger));
            } else if !e.missing.is_empty() {
                let names: Vec<&str> = e.missing.iter().map(|a| a.display_name()).collect();
                ui.label(kit::text(format!("not installed: {}", names.join(", ")), font::small(), t.warn));
            }
        });
        if response.clicked() {
            state.recipes.select(&e.key);
            state.recipes.editor = None;
            state.recipes.run = None;
        }
    }
    run_list(ui, state, actions);
}

/// The latest runs; one opens to be watched.
fn run_list(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let Some(runs) = state.recipes.runs.clone().filter(|r| !r.is_empty()) else { return };
    ui.add_space(8.0);
    kit::caption(ui, "Runs");
    let watched = state.recipes.run.as_ref().map(|v| v.id().to_owned());
    for r in runs.iter().take(8) {
        let on = watched.as_deref() == Some(r.id.as_str());
        let response = row(ui, on, &format!("run-{}", r.id), &format!("Run {}", r.id), None, |ui| {
            ui.horizontal(|ui| {
                ui.label(kit::text(&r.name, font::body_strong(), t.text));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    run_badge(ui, r.state);
                });
            });
            ui.label(kit::text(&r.id, font::mono(), t.faint));
        });
        if response.clicked() {
            actions.push(Action::Recipes(RecipeCall::Open(r.id.clone())));
        }
    }
}

/// A run's state as a badge, its label as the daemon names it.
fn run_badge(ui: &mut egui::Ui, state: craftcrew_proto::TaskState) {
    let (tone, mark, _, _) = kit::task_state(state);
    kit::badge(ui, tone, mark, state.label());
}

/// A section of the chosen recipe: its number (a green check once done) and title, a quiet line,
/// `right` at the end; the body under it, beside a line down from the number.
fn section(ui: &mut egui::Ui, n: u8, done: bool, title: &str, sub: &str, right: impl FnOnce(&mut egui::Ui), body: impl FnOnce(&mut egui::Ui)) {
    let t = TOKENS;
    let top = ui.cursor().min;
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::hover());
        if done {
            ui.painter().circle_filled(rect.center(), 13.0, t.ok);
            icons::paint(
                ui.painter(),
                Rect::from_center_size(rect.center(), Vec2::splat(14.0)),
                Icon::Check,
                Color32::from_rgb(0x0c, 0x0d, 0x11),
                2.4,
            );
        } else {
            ui.painter().circle_filled(rect.center(), 13.0, t.accent);
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                n.to_string(),
                egui::FontId::new(12.0, crate::theme::weight::semibold()),
                Color32::WHITE,
            );
        }
        ui.add_space(4.0);
        ui.label(kit::text(title, font::subheading(), t.text));
        if !sub.is_empty() {
            ui.label(kit::text(sub, font::small(), t.muted));
        }
        ui.with_layout(Layout::right_to_left(Align::Center), right);
    });
    ui.add_space(6.0);
    let body_top = ui.cursor().min.y;
    ui.horizontal_top(|ui| {
        ui.add_space(40.0);
        ui.vertical(|ui| {
            ui.set_width(ui.available_width());
            body(ui);
        });
    });
    let bottom = ui.cursor().min.y;
    if bottom > body_top + 8.0 {
        ui.painter()
            .line_segment([egui::pos2(top.x + 13.0, body_top - 2.0), egui::pos2(top.x + 13.0, bottom - 6.0)], Stroke::new(2.0, t.line_strong));
    }
    ui.add_space(16.0);
}

fn detail(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let Some(e) = state.recipes.entry().cloned() else { return };
    kit::card().inner_margin(Margin::same(20)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 8.0;
        ui.horizontal(|ui| {
            ui.label(kit::text(&e.name, font::title(), t.text));
            kit::badge(ui, Tone::Neutral, Mark::Dot, if e.builtin { "Built-in" } else { "Yours" }).on_hover_text(&e.origin);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let (label, icon, hint) = if e.builtin {
                    ("Make your own copy", Icon::Copy, "A copy in ~/.craftcrew/recipes/ with the same name replaces the built-in recipe.")
                } else {
                    ("Edit", Icon::Pencil, "Change this recipe.")
                };
                if ui.add(Button::secondary(label).icon(icon)).on_hover_text(hint).clicked() {
                    state.recipes.editor = Some(Editor { key: e.key.clone(), source: e.source.clone(), ..Editor::default() });
                }
            });
        });
        if !e.description.is_empty() {
            ui.add(egui::Label::new(kit::text(&e.description, font::body(), t.muted)).wrap());
        }
        // The apps it needs; the ones not installed stand out.
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
            ui.label(kit::text("Apps", font::small(), t.faint));
            for app in &e.apps {
                if e.missing.contains(app) {
                    ui.add(Chip::new(format!("{} · not installed", app.display_name())).icon_colored(Icon::Alert, t.warn))
                        .on_hover_text("Install it on the Apps screen.");
                } else {
                    ui.add(Chip::new(app.display_name()).app(*app));
                }
            }
        });
        for p in &e.errors {
            ui.label(kit::text(p.to_string(), font::small(), t.danger));
        }
    });
    if !e.errors.is_empty() {
        return;
    }
    ui.add_space(20.0);
    if !e.vars.is_empty() {
        let filled = e.vars.iter().all(|v| v.default.is_some() || state.recipes.vars.get(&v.name).is_some_and(|x| !x.trim().is_empty()));
        section(
            ui,
            1,
            filled,
            "Variables",
            "What the recipe works on",
            |_| {},
            |ui| {
                kit::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = 6.0;
                    for v in &e.vars {
                        let required = v.default.is_none();
                        let label =
                            ui.label(kit::text(if required { format!("{} *", v.name) } else { v.name.clone() }, font::small_strong(), t.muted));
                        if let Some(d) = &v.description {
                            label.on_hover_text(d);
                        }
                        let value = state.recipes.vars.entry(v.name.clone()).or_default();
                        // One of a few values is picked, not typed (an empty value is the
                        // recipe's default, which is shown as the one picked).
                        if !v.choices.is_empty() {
                            let current = if value.trim().is_empty() { v.default.as_deref().unwrap_or_default() } else { value.trim() };
                            let selected = v.choices.iter().position(|c| c == current).unwrap_or(usize::MAX);
                            let labels: Vec<&str> = v.choices.iter().map(String::as_str).collect();
                            let picked = ui.push_id(("recipe choice", &v.name), |ui| kit::segmented_sized(ui, &labels, selected, 30.0)).inner;
                            if let Some(choice) = picked.and_then(|i| v.choices.get(i)) {
                                *value = choice.clone();
                            }
                            ui.add_space(4.0);
                            continue;
                        }
                        let hint = v.default.clone().or_else(|| v.description.clone()).unwrap_or_default();
                        // A path is chosen, not typed: "Browse…" beside its field (a file or a
                        // folder dropped on the window fills it too).
                        let browse = path_kind(v);
                        ui.horizontal(|ui| {
                            let button = if browse.is_some() { BROWSE_WIDTH + ui.spacing().item_spacing.x } else { 0.0 };
                            ui.add(
                                egui::TextEdit::singleline(value)
                                    .hint_text(kit::text(hint, font::body(), t.faint))
                                    .desired_width((ui.available_width() - button).max(80.0))
                                    .margin(Margin::symmetric(12, 8))
                                    .font(font::body()),
                            );
                            if let Some(kind) = browse {
                                let what = if kind == Pick::Folders { "folder" } else { "file" };
                                let hover = format!("Choose the {what} for \"{}\" (or drop it on the window).", v.name);
                                if ui.add(Button::secondary("Browse…").icon(Icon::Folder).width(BROWSE_WIDTH)).on_hover_text(hover).clicked() {
                                    actions.push(Action::PickRecipeVar(v.name.clone(), kind));
                                }
                            }
                        });
                        ui.add_space(4.0);
                    }
                });
            },
        );
    }
    let steps_n = if e.vars.is_empty() { 1 } else { 2 };
    let mut whole = whole_mode(state, &e);
    let mut whole_changed = false;
    section(
        ui,
        steps_n,
        false,
        "Steps and permissions",
        "",
        |ui| {
            whole_changed = permission_select_sized(ui, "recipe-whole", &mut whole, Some(220.0)).changed();
            ui.label(kit::text("Whole recipe", font::small(), t.muted));
        },
        |ui| {
            kit::card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                steps_flow(ui, state, &e);
                if any_dangerous(state) {
                    ui.add_space(4.0);
                    kit::banner(ui, Tone::Danger, Icon::Alert, DANGER_NOTE, None);
                }
            });
        },
    );
    if whole_changed {
        state.recipes.whole = Some(whole);
    }
    let mut dry = false;
    let mut go = false;
    let dangerous = any_dangerous(state);
    let busy = state.recipes.busy;
    let online = state.connection.shows_content();
    section(
        ui,
        steps_n + 1,
        false,
        "Run",
        "",
        |ui| {
            let kind = if dangerous { kit::Kind::Danger } else { kit::Kind::Primary };
            let start = Button::new(kind, if busy { "Sending…" } else { "Run" }).icon(Icon::Play).large();
            go = ui.add_enabled(!busy && online, start).on_hover_text("Runs the recipe with the modes above.").clicked();
            dry = ui
                .add_enabled(!busy && online, Button::secondary("Dry run").icon(Icon::Eye).large())
                .on_hover_text("Shows the steps, apps, prompts and modes; runs nothing.")
                .clicked();
        },
        |ui| {
            ui.label(kit::text("A dry run shows the plan without touching any app.", font::small(), t.muted));
            if let Some(error) = &state.recipes.error {
                ui.label(kit::text(error, font::small(), t.danger));
            }
            if let Some(run) = &state.recipes.started {
                ui.horizontal(|ui| {
                    ui.label(kit::text(format!("Started \"{}\" ({}):", run.name, run.id), font::small(), t.muted));
                    run_badge(ui, run.state);
                });
                if let Some(err) = &run.error {
                    ui.label(kit::text(err, font::small(), t.danger));
                }
            }
        },
    );
    if dry {
        match request(state) {
            Ok(params) => {
                state.recipes.error = None;
                state.recipes.busy = true;
                actions.push(Action::Recipes(RecipeCall::Preview(params)));
            }
            Err(e) => state.recipes.error = Some(e),
        }
    }
    if go {
        run(state, actions);
    }
    if let Some(preview) = state.recipes.preview.clone() {
        kit::card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            preview_view(ui, &preview);
        });
    }
}

/// The steps as a flow: those that can run together side by side in a row, each row after the
/// one it waits for; each step with its own permission mode.
fn steps_flow(ui: &mut egui::Ui, state: &mut UiState, e: &RecipeEntry) {
    let t = TOKENS;
    // A step's level: one more than the deepest step it needs.
    let mut level: BTreeMap<String, usize> = BTreeMap::new();
    for _ in 0..e.steps.len() {
        for s in &e.steps {
            let l = s.needs.iter().filter_map(|n| level.get(n)).map(|l| l + 1).max().unwrap_or(0);
            level.insert(s.id.clone(), l);
        }
    }
    let depth = level.values().copied().max().unwrap_or(0);
    let letters: BTreeMap<&str, char> = e.steps.iter().enumerate().map(|(i, s)| (s.id.as_str(), char::from(b'a' + (i % 26) as u8))).collect();
    for l in 0..=depth {
        let row: Vec<_> = e.steps.iter().filter(|s| level.get(&s.id) == Some(&l)).collect();
        if row.is_empty() {
            continue;
        }
        if l > 0 {
            ui.vertical_centered(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::new(16.0, 18.0), Sense::hover());
                ui.painter().line_segment([rect.center_top(), rect.center_bottom() - egui::vec2(0.0, 4.0)], Stroke::new(1.5, t.line_strong));
                icons::paint(
                    ui.painter(),
                    Rect::from_center_size(rect.center_bottom() - egui::vec2(0.0, 4.0), Vec2::splat(12.0)),
                    Icon::ChevronDown,
                    t.faint,
                    1.8,
                );
            });
        }
        let gap = 12.0;
        let width = ((ui.available_width() - gap * (row.len() as f32 - 1.0)) / row.len() as f32).max(200.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(gap, gap);
            for s in row {
                ui.allocate_ui_with_layout(Vec2::new(width, 0.0), Layout::top_down(Align::Min), |ui| {
                    step_box(ui, state, e, s, letters.get(s.id.as_str()).copied().unwrap_or('?'));
                });
            }
        });
    }
}

/// One step: its letter, its id and kind, its apps, what it waits for, its mode.
fn step_box(ui: &mut egui::Ui, state: &mut UiState, e: &RecipeEntry, s: &craftcrew_proto::ipc::RecipeStepEntry, letter: char) {
    let t = TOKENS;
    kit::inset().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::hover());
            let judge = s.id.contains("judge");
            let color = if judge { t.warn } else { t.accent_text };
            ui.painter().rect_filled(rect, CornerRadius::same(6), mix(color, t.raised, 0.22));
            if judge {
                icons::paint(ui.painter(), rect.shrink(5.0), Icon::Scale, color, 1.6);
            } else {
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    letter.to_string(),
                    egui::FontId::new(12.0, crate::theme::weight::semibold()),
                    color,
                );
            }
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.horizontal(|ui| {
                    ui.label(kit::text(&s.id, font::mono(), t.text));
                    ui.label(kit::text(kind_label(&s.kind), font::small(), t.faint));
                });
                let apps = if s.apps.is_empty() { "—".to_owned() } else { s.apps.join(", ") };
                ui.label(kit::text(apps, font::small(), t.muted));
                if !s.needs.is_empty() {
                    ui.label(kit::text(format!("after {}", s.needs.join(", ")), font::caption_regular(), t.faint));
                }
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let mut mode = step_mode(state, e, &s.id);
                if permission_select(ui, &format!("recipe-step-{}", s.id), &mut mode).changed() {
                    state.recipes.steps.insert(s.id.clone(), mode);
                }
            });
        });
    });
}

fn kind_label(kind: &str) -> &'static str {
    match kind {
        "agent" => "agent",
        "app" => "command",
        "transfer" => "transfer",
        "summary" => "summary",
        "tool" => "tool",
        "images" => "images",
        _ => "?",
    }
}

fn preview_view(ui: &mut egui::Ui, preview: &Result<RecipePreview, String>) {
    let t = TOKENS;
    kit::caption(ui, "Dry run (nothing runs)");
    ui.add_space(4.0);
    let p = match preview {
        Ok(p) => p,
        Err(e) => {
            ui.label(kit::text(e, font::body(), t.danger));
            return;
        }
    };
    for w in &p.warnings {
        ui.label(kit::text(w, font::small(), t.warn));
    }
    for (n, s) in p.steps.iter().enumerate() {
        let after = if s.needs.is_empty() { String::new() } else { format!(" (after: {})", s.needs.join(", ")) };
        ui.label(kit::text(format!("{}. {} · {}{after}", n + 1, s.id, kind_label(&s.kind)), font::body_strong(), t.text));
        if let Some(why) = &s.skipped {
            ui.label(kit::text(format!("skipped: {why}"), font::small(), t.warn));
        }
        if let Some(e) = &s.error {
            ui.label(kit::text(format!("cannot: {e}"), font::small(), t.danger));
        }
        for i in &s.instances {
            let apps: Vec<&str> = i.apps.iter().map(|a| a.display_name()).collect();
            let each = i.item.as_ref().map(|v| format!("[{v}] ")).unwrap_or_default();
            let agent = i.agent.map(|a| format!(" · {}", crate::state::agent_name(a))).unwrap_or_default();
            ui.horizontal_wrapped(|ui| {
                ui.label(kit::text(
                    format!(
                        "{each}{}{agent}",
                        match (apps.is_empty(), s.kind.as_str()) {
                            (false, _) => apps.join(", "),
                            // A tool step works on files: no app is started and no agent runs.
                            (true, "tool") => "no app, no AI".to_owned(),
                            (true, _) => "—".to_owned(),
                        }
                    ),
                    font::small(),
                    t.text,
                ));
                let mode = format!("{} ({})", i.permission.label(), i.permission_source);
                let skips = i.permission.is_dangerous();
                ui.label(kit::text(mode, font::small(), if skips { crate::danger_badge::look().text } else { t.muted }));
            });
            kit::inset().inner_margin(Margin::symmetric(10, 6)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(kit::text(&i.text, font::mono(), t.muted));
            });
        }
        ui.add_space(6.0);
    }
}

/// A starting point for a new recipe.
pub const NEW_RECIPE: &str = r#"#:schema ./schema.json
name = "My recipe"
description = "What the recipe does."

[vars.prompt]
description = "What the agent should do"

[[steps]]
id = "job"
kind = "agent"
apps = ["vectorcraft"]
prompt = "{{vars.prompt}}"
"#;

fn editor(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let Some(ed) = state.recipes.editor.as_mut() else { return };
    let mut close = false;
    kit::card().inner_margin(Margin::same(20)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 10.0;
        ui.horizontal(|ui| {
            ui.label(kit::text("My recipe", font::title(), t.text));
            ui.add_space(8.0);
            ui.label(kit::text("file", font::small(), t.muted));
            ui.add(egui::TextEdit::singleline(&mut ed.key).desired_width(180.0).font(font::mono()).margin(Margin::symmetric(8, 6)));
            ui.label(kit::text(".toml in ~/.craftcrew/recipes/", font::small(), t.faint));
        });
        let edited = ui.add(
            egui::TextEdit::multiline(&mut ed.source)
                .id_salt("recipe-source")
                .code_editor()
                .font(egui::FontId::monospace(12.5))
                .desired_rows(22)
                .desired_width(f32::INFINITY)
                .margin(Margin::same(12)),
        );
        if edited.changed() {
            ed.check = None;
        }
        ui.horizontal(|ui| {
            let online = state.connection.shows_content();
            let save = ui.add_enabled(!ed.busy && online, Button::primary("Save").icon(Icon::Check));
            if save.on_hover_text("The daemon checks it first; it is not saved with errors.").clicked() {
                ed.busy = true;
                ed.error = None;
                actions.push(Action::Recipes(RecipeCall::Save { key: ed.key.clone(), source: ed.source.clone() }));
            }
            if ui.add_enabled(!ed.busy && online, Button::secondary("Check").icon(Icon::Eye)).clicked() {
                ed.busy = true;
                ed.error = None;
                actions.push(Action::Recipes(RecipeCall::Validate(ed.source.clone())));
            }
            if ui.add(Button::ghost("Close")).clicked() {
                close = true;
            }
        });
        if let Some(e) = &ed.error {
            ui.label(kit::text(e, font::small(), t.danger));
        }
        if let Some(check) = &ed.check {
            if check.errors.is_empty() {
                let text = match &check.saved {
                    Some(path) => format!("Saved: {path}"),
                    None => "The recipe is valid.".to_owned(),
                };
                ui.label(kit::text(text, font::small(), t.ok));
            }
            for p in &check.errors {
                ui.label(kit::text(p.to_string(), font::mono(), t.danger));
            }
            for p in &check.warnings {
                ui.label(kit::text(p.to_string(), font::mono(), t.warn));
            }
        }
    });
    if close {
        state.recipes.editor = None;
    }
}
