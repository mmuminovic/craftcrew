//! The Recipes screen (the sketch's „Recepti“): the built-in recipes and the user's, each with
//! what it needs; for the chosen one its variables, a mode for the whole recipe and one per step
//! („Dangerously skip permissions“ included), „Probaj bez pokretanja“ (the dry run) and
//! „Pokreni“; and an editor for the user's recipes (`~/.orkestar/recipes/`) that shows the
//! daemon's errors with line and column. Everything goes through the daemon: `recipes.list`,
//! `recipes.preview`, `recipes.run`, `recipes.validate`, `recipes.save`.

use std::collections::BTreeMap;

use egui::{Align, Color32, CornerRadius, FontId, Frame, Layout, Margin, RichText, Sense, Stroke, Vec2};
use orkestar_proto::PermissionMode;
use orkestar_proto::ipc::{RecipeCheck, RecipeEntry, RecipePreview, RecipeRunSummary};
use serde_json::{Value, json};

use crate::permission_select::{DANGEROUS_TOOLTIP, permission_select};
use crate::prompt_bar::DANGER_NOTE;
use crate::recipe_run::RunView;
use crate::shell::Action;
use crate::state::UiState;
use crate::theme::{RADIUS, TOKENS};

const LIST_WIDTH: f32 = 250.0;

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
    let e = state.recipes.entry().ok_or("Izaberi recept.")?;
    if let Some(first) = e.errors.first() {
        return Err(format!("Recept nije ispravan: {first}"));
    }
    let mut vars = serde_json::Map::new();
    for v in &e.vars {
        match state.recipes.vars.get(&v.name).map(|s| s.trim()).filter(|s| !s.is_empty()) {
            Some(value) => {
                vars.insert(v.name.clone(), json!(value));
            }
            None if v.default.is_none() => return Err(format!("Popuni promenljivu „{}“.", v.name)),
            None => {}
        }
    }
    // Every step's mode as shown, so what is seen is what runs.
    let modes: serde_json::Map<String, Value> = e.steps.iter().map(|s| (s.id.clone(), json!(step_mode(state, e, &s.id)))).collect();
    let path = if e.builtin { format!("ugrađen: {}.toml", e.key) } else { e.origin.clone() };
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

pub fn show(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    ui.horizontal(|ui| {
        ui.label(RichText::new("Recepti").heading().strong());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.button("Novi recept").on_hover_text("Tvoj recept u ~/.orkestar/recipes/").clicked() {
                state.recipes.editor = Some(Editor { key: "moj-recept".into(), source: NEW_RECIPE.into(), ..Editor::default() });
            }
            if ui.small_button("Osveži").clicked() {
                state.recipes.dirty = true;
            }
            ui.label(RichText::new("Kombinacije kroz više aplikacija, korak po korak").size(12.0).color(t.muted));
        });
    });
    ui.add_space(10.0);
    let Some(list) = state.recipes.list.clone() else {
        ui.label(RichText::new("Učitavam recepte…").color(t.muted));
        return;
    };
    if state.recipes.run.is_some() {
        // A run watched takes the whole width: its graph needs it.
        egui::ScrollArea::vertical().id_salt("recipe-run").auto_shrink([false, false]).show(ui, |ui| crate::recipe_run::show(ui, state, actions));
    } else {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            ui.allocate_ui_with_layout(Vec2::new(LIST_WIDTH, 0.0), Layout::top_down(Align::Min), |ui| recipe_list(ui, state, &list, actions));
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
        match crate::prompt_bar::ask_dangerous(ui.ctx(), "orkestar-recipe-dangerous", &mut state.recipes.dont_ask, "Pokreni bez pitanja") {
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

/// A row: chosen ones framed in the accent.
fn row(ui: &mut egui::Ui, on: bool, id: &str, label: &str, add: impl FnOnce(&mut egui::Ui)) -> egui::Response {
    let t = TOKENS;
    let inner = Frame::NONE
        .fill(if on { t.accent.gamma_multiply(0.10) } else { Color32::TRANSPARENT })
        .stroke(Stroke::new(1.0, if on { t.accent } else { t.line }))
        .corner_radius(CornerRadius::same(RADIUS))
        .inner_margin(Margin::symmetric(8, 6))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 2.0;
            add(ui);
        });
    let response = ui.interact(inner.response.rect, ui.id().with(("recipe", id)), Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, label));
    response
}

fn recipe_list(ui: &mut egui::Ui, state: &mut UiState, list: &[RecipeEntry], actions: &mut Vec<Action>) {
    let t = TOKENS;
    ui.set_width(LIST_WIDTH);
    ui.spacing_mut().item_spacing.y = 6.0;
    if list.is_empty() {
        ui.label(RichText::new("Nema recepata.").color(t.muted));
    }
    let chosen = state.recipes.entry().map(|e| e.key.clone());
    for e in list {
        let on = chosen.as_deref() == Some(e.key.as_str());
        let response = row(ui, on, &e.key, &e.name, |ui| {
            ui.label(RichText::new(&e.name).strong().color(if e.errors.is_empty() { t.text } else { t.danger }));
            let n = e.apps.len();
            let mut sub = match n {
                0 => String::new(),
                1 => "1 aplikacija · ".to_owned(),
                2..=4 => format!("{n} aplikacije · "),
                _ => format!("{n} aplikacija · "),
            };
            sub.push_str(if e.builtin { "ugrađen" } else { "moj" });
            ui.label(RichText::new(sub).size(11.5).color(t.muted));
            if !e.errors.is_empty() {
                ui.label(RichText::new("neispravan").size(11.5).color(t.danger));
            } else if !e.missing.is_empty() {
                let names: Vec<&str> = e.missing.iter().map(|a| a.display_name()).collect();
                ui.label(RichText::new(format!("treba instalirati: {}", names.join(", "))).size(11.5).color(t.warn));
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
    caption(ui, "Pokretanja");
    let watched = state.recipes.run.as_ref().map(|v| v.id().to_owned());
    for r in runs.iter().take(8) {
        let on = watched.as_deref() == Some(r.id.as_str());
        let response = row(ui, on, &format!("run-{}", r.id), &format!("Pokretanje {}", r.id), |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(&r.name).size(12.5));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new(r.state.label_sr()).size(11.5).color(crate::recipe_run::run_color(r.state)));
                });
            });
            ui.label(RichText::new(&r.id).font(FontId::monospace(10.5)).color(t.muted));
        });
        if response.clicked() {
            actions.push(Action::Recipes(RecipeCall::Open(r.id.clone())));
        }
    }
}

fn caption(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text.to_uppercase()).size(11.0).color(TOKENS.muted));
}

fn card(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    let t = TOKENS;
    Frame::NONE.fill(t.panel).stroke(Stroke::new(1.0, t.line)).corner_radius(CornerRadius::same(9)).inner_margin(Margin::same(12)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 8.0;
        add(ui);
    });
}

fn detail(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let Some(e) = state.recipes.entry().cloned() else { return };
    card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new(&e.name).size(16.0).strong());
            ui.label(RichText::new(if e.builtin { "ugrađen" } else { "moj" }).size(11.5).color(t.muted)).on_hover_text(&e.origin);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let (label, hint) = if e.builtin {
                    ("Napravi svoju kopiju", "Kopija u ~/.orkestar/recipes/ sa istim imenom zamenjuje ugrađeni recept.")
                } else {
                    ("Uredi", "Izmeni ovaj recept.")
                };
                if ui.button(label).on_hover_text(hint).clicked() {
                    state.recipes.editor = Some(Editor { key: e.key.clone(), source: e.source.clone(), ..Editor::default() });
                }
            });
        });
        if !e.description.is_empty() {
            ui.label(&e.description);
        }
        // The apps it needs; the ones not installed stand out.
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
            for app in &e.apps {
                let missing = e.missing.contains(app);
                let (text, color) =
                    if missing { (format!("{} · treba instalirati", app.display_name()), t.warn) } else { (app.display_name().to_owned(), t.text) };
                Frame::NONE
                    .stroke(Stroke::new(1.0, if missing { t.warn.gamma_multiply(0.6) } else { t.line }))
                    .corner_radius(CornerRadius::same(255))
                    .inner_margin(Margin::symmetric(9, 3))
                    .show(ui, |ui| {
                        ui.label(RichText::new(text).size(12.0).color(color));
                    });
            }
        });
        for p in &e.errors {
            ui.label(RichText::new(p.to_string()).size(12.0).color(t.danger));
        }
    });
    if !e.errors.is_empty() {
        return;
    }
    ui.add_space(8.0);
    if !e.vars.is_empty() {
        card(ui, |ui| {
            caption(ui, "Promenljive");
            egui::Grid::new("recipe-vars").num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
                for v in &e.vars {
                    let required = v.default.is_none();
                    let label = ui.label(RichText::new(if required { format!("{} *", v.name) } else { v.name.clone() }).strong());
                    if let Some(d) = &v.description {
                        label.on_hover_text(d);
                    }
                    let value = state.recipes.vars.entry(v.name.clone()).or_default();
                    let hint = v.default.clone().or_else(|| v.description.clone()).unwrap_or_default();
                    ui.add(egui::TextEdit::singleline(value).hint_text(hint).desired_width(420.0));
                    ui.end_row();
                }
            });
        });
        ui.add_space(8.0);
    }
    card(ui, |ui| {
        ui.horizontal(|ui| {
            caption(ui, "Dozvole");
            ui.add_space(8.0);
            ui.label("Ceo recept:");
            let mut whole = whole_mode(state, &e);
            if permission_select(ui, "recipe-whole", &mut whole).changed() {
                state.recipes.whole = Some(whole);
            }
        });
        egui::Grid::new("recipe-steps").num_columns(5).striped(true).spacing([14.0, 6.0]).show(ui, |ui| {
            for title in ["Korak", "Vrsta", "Aplikacije", "Posle", "Režim"] {
                ui.label(RichText::new(title).size(12.0).color(t.muted));
            }
            ui.end_row();
            for s in &e.steps {
                ui.label(RichText::new(&s.id).font(FontId::monospace(12.5)));
                ui.label(kind_sr(&s.kind));
                ui.label(if s.apps.is_empty() { "—".to_owned() } else { s.apps.join(", ") });
                ui.label(if s.needs.is_empty() { "—".to_owned() } else { s.needs.join(", ") });
                let mut mode = step_mode(state, &e, &s.id);
                if permission_select(ui, &format!("recipe-step-{}", s.id), &mut mode).changed() {
                    state.recipes.steps.insert(s.id.clone(), mode);
                }
                ui.end_row();
            }
        });
        let dangerous = any_dangerous(state);
        if dangerous {
            ui.label(RichText::new(DANGER_NOTE).size(11.5).color(t.danger)).on_hover_text(DANGEROUS_TOOLTIP);
        }
        ui.horizontal(|ui| {
            let busy = state.recipes.busy;
            let online = state.connection.shows_content();
            if ui
                .add_enabled(!busy && online, egui::Button::new("Probaj bez pokretanja"))
                .on_hover_text("Prikaže korake, aplikacije, promptove i režime; ništa ne pokreće.")
                .clicked()
            {
                match request(state) {
                    Ok(params) => {
                        state.recipes.error = None;
                        state.recipes.busy = true;
                        actions.push(Action::Recipes(RecipeCall::Preview(params)));
                    }
                    Err(e) => state.recipes.error = Some(e),
                }
            }
            let start = egui::Button::new(RichText::new(if busy { "Šaljem…" } else { "Pokreni" }).strong().color(t.on_accent))
                .fill(if dangerous { t.danger } else { t.accent })
                .corner_radius(CornerRadius::same(7));
            if ui.add_enabled(!busy && online, start).clicked() {
                run(state, actions);
            }
        });
        if let Some(error) = &state.recipes.error {
            ui.label(RichText::new(error).size(12.0).color(t.danger));
        }
        if let Some(run) = &state.recipes.started {
            let color = match run.state {
                orkestar_proto::TaskState::Done => t.ok,
                orkestar_proto::TaskState::Failed | orkestar_proto::TaskState::Cancelled => t.danger,
                _ => t.muted,
            };
            ui.horizontal(|ui| {
                ui.label(format!("Pokrenut „{}“ ({}):", run.name, run.id));
                ui.label(RichText::new(run.state.label_sr()).color(color));
            });
            if let Some(err) = &run.error {
                ui.label(RichText::new(err).size(12.0).color(t.danger));
            }
        }
    });
    if let Some(preview) = state.recipes.preview.clone() {
        ui.add_space(8.0);
        card(ui, |ui| preview_view(ui, &preview));
    }
}

fn kind_sr(kind: &str) -> &'static str {
    match kind {
        "agent" => "agent",
        "app" => "komanda",
        "transfer" => "prenos",
        "summary" => "rezime",
        _ => "?",
    }
}

fn preview_view(ui: &mut egui::Ui, preview: &Result<RecipePreview, String>) {
    let t = TOKENS;
    caption(ui, "Probno pokretanje (ništa se ne pokreće)");
    let p = match preview {
        Ok(p) => p,
        Err(e) => {
            ui.label(RichText::new(e).color(t.danger));
            return;
        }
    };
    for w in &p.warnings {
        ui.label(RichText::new(w).size(12.0).color(t.warn));
    }
    for (n, s) in p.steps.iter().enumerate() {
        let after = if s.needs.is_empty() { String::new() } else { format!(" (posle: {})", s.needs.join(", ")) };
        ui.label(RichText::new(format!("{}. {} · {}{after}", n + 1, s.id, kind_sr(&s.kind))).strong());
        if let Some(why) = &s.skipped {
            ui.label(RichText::new(format!("preskače se: {why}")).size(12.0).color(t.warn));
        }
        if let Some(e) = &s.error {
            ui.label(RichText::new(format!("ne može: {e}")).size(12.0).color(t.danger));
        }
        for i in &s.instances {
            let apps: Vec<&str> = i.apps.iter().map(|a| a.display_name()).collect();
            let each = i.item.as_ref().map(|v| format!("[{v}] ")).unwrap_or_default();
            let agent = i.agent.map(|a| format!(" · {}", crate::state::agent_name(a))).unwrap_or_default();
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(format!("{each}{}{agent}", if apps.is_empty() { "—".to_owned() } else { apps.join(", ") })).size(12.0));
                let mode = RichText::new(format!("{} ({})", i.permission.label_sr(), i.permission_source)).size(12.0);
                ui.label(if i.permission.is_dangerous() { mode.color(t.danger).strong() } else { mode.color(t.muted) });
            });
            ui.label(RichText::new(&i.text).font(FontId::monospace(11.5)).color(t.muted));
        }
    }
}

/// A starting point for a new recipe.
pub const NEW_RECIPE: &str = r#"#:schema ./schema.json
name = "Moj recept"
description = "Šta recept radi."

[vars.prompt]
description = "Šta agent treba da uradi"

[[steps]]
id = "posao"
kind = "agent"
apps = ["vectorcraft"]
prompt = "{{vars.prompt}}"
"#;

fn editor(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let Some(ed) = state.recipes.editor.as_mut() else { return };
    let mut close = false;
    card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Moj recept").size(16.0).strong());
            ui.label("fajl:");
            ui.add(egui::TextEdit::singleline(&mut ed.key).desired_width(180.0).font(FontId::monospace(12.5)));
            ui.label(RichText::new(".toml u ~/.orkestar/recipes/").size(12.0).color(t.muted));
        });
        let edited = ui.add(
            egui::TextEdit::multiline(&mut ed.source)
                .id_salt("recipe-source")
                .code_editor()
                .font(FontId::monospace(12.5))
                .desired_rows(22)
                .desired_width(f32::INFINITY),
        );
        if edited.changed() {
            ed.check = None;
        }
        ui.horizontal(|ui| {
            let online = state.connection.shows_content();
            if ui.add_enabled(!ed.busy && online, egui::Button::new("Proveri")).clicked() {
                ed.busy = true;
                ed.error = None;
                actions.push(Action::Recipes(RecipeCall::Validate(ed.source.clone())));
            }
            let save = egui::Button::new(RichText::new("Sačuvaj").strong().color(t.on_accent)).fill(t.accent).corner_radius(CornerRadius::same(7));
            if ui.add_enabled(!ed.busy && online, save).on_hover_text("Daemon ga prvo proveri; sa greškama se ne čuva.").clicked() {
                ed.busy = true;
                ed.error = None;
                actions.push(Action::Recipes(RecipeCall::Save { key: ed.key.clone(), source: ed.source.clone() }));
            }
            if ui.button("Zatvori").clicked() {
                close = true;
            }
        });
        if let Some(e) = &ed.error {
            ui.label(RichText::new(e).size(12.0).color(t.danger));
        }
        if let Some(check) = &ed.check {
            if check.errors.is_empty() {
                let text = match &check.saved {
                    Some(path) => format!("Sačuvano: {path}"),
                    None => "Recept je ispravan.".to_owned(),
                };
                ui.label(RichText::new(text).size(12.0).color(t.ok));
            }
            for p in &check.errors {
                ui.label(RichText::new(p.to_string()).font(FontId::monospace(12.0)).color(t.danger));
            }
            for p in &check.warnings {
                ui.label(RichText::new(p.to_string()).font(FontId::monospace(12.0)).color(t.warn));
            }
        }
    });
    if close {
        state.recipes.editor = None;
    }
}
