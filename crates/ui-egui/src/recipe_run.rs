//! A recipe run as it goes (the sketch's LightCraft → PhotoCraft → DesignCraft): the graph of its
//! steps drawn with the painter, in layers by `needs`, each node with its apps, what it does, its
//! mode (a red frame for "Dangerously skip permissions") and its state in color, changing as the
//! daemon pushes `RecipeStep`; beside it the chosen step's details and its tasks; under it, when a
//! step returned a judge's decision ("better of two"), the decision and "Pick A" / "Pick B"
//! (`recipes.pick`).

use std::sync::Arc;

use craftcrew_proto::ipc::{RecipeRunInfo, RecipeStepInfo, RecipeStepPlan, RecipeVerdict, TransferStarted};
use craftcrew_proto::{AgentKind, CraftApp, RecipeStepState, TaskState};
use egui::{Align, Color32, CornerRadius, FontId, Galley, Layout, Margin, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};

use crate::icons::Icon;
use crate::kit::{self, Button};
use crate::recipes_screen::RecipeCall;
use crate::shell::Action;
use crate::state::{Screen, UiState};
use crate::theme::{RADIUS, TOKENS, font, mix};

const NODE_HEIGHT: f32 = 112.0;
const NODE_MIN: f32 = 136.0;
const NODE_MAX: f32 = 196.0;
const COL_GAP: f32 = 30.0;
const ROW_GAP: f32 = 16.0;
const SIDE_WIDTH: f32 = 300.0;

/// A run open on the Recipes screen.
#[derive(Clone, Debug, PartialEq)]
pub struct RunView {
    pub info: RecipeRunInfo,
    /// The step whose details are shown.
    pub selected: Option<String>,
    /// A request about the run is on its way.
    pub busy: bool,
    pub error: Option<String>,
    /// `recipes.pick`: the step whose result is being opened, and what the daemon said.
    pub picking: Option<String>,
    pub picked: Option<Result<TransferStarted, String>>,
}

impl RunView {
    pub fn new(info: RecipeRunInfo) -> Self {
        Self { info, selected: None, busy: false, error: None, picking: None, picked: None }
    }

    /// The same run again (`recipes.get`): what was chosen stays.
    pub fn refresh(&mut self, info: RecipeRunInfo) {
        if info.summary.id != self.info.summary.id {
            *self = Self::new(info);
        } else {
            self.info = info;
            self.busy = false;
        }
    }

    /// A pushed step of this run.
    pub fn step(&mut self, step: RecipeStepInfo) {
        match self.info.steps.iter_mut().find(|s| s.id == step.id) {
            Some(s) => *s = step,
            None => self.info.steps.push(step),
        }
    }

    pub fn id(&self) -> &str {
        &self.info.summary.id
    }
}

/// A step to draw: as the recipe writes it, and as it is now.
#[derive(Clone, Debug)]
pub struct Node {
    pub plan: RecipeStepPlan,
    pub step: Option<RecipeStepInfo>,
    /// Its column: 0 without `needs`, else one after the last of them.
    pub layer: usize,
}

impl Node {
    pub fn state(&self) -> RecipeStepState {
        self.step.as_ref().map_or(RecipeStepState::Pending, |s| s.state)
    }

    /// Its apps: the ones it works in once it started, else as written.
    pub fn apps(&self) -> String {
        // A transfer goes from one to the other.
        let sep = if self.plan.kind == "transfer" { " → " } else { ", " };
        let started: Vec<&str> = self.step.iter().flat_map(|s| s.apps.iter().map(|a| a.display_name())).collect();
        if !started.is_empty() {
            return started.join(sep);
        }
        let written: Vec<String> =
            self.plan.apps.iter().map(|a| a.parse::<CraftApp>().map_or_else(|_| a.clone(), |app| app.display_name().to_owned())).collect();
        if written.is_empty() { kind_label(&self.plan.kind).to_owned() } else { written.join(sep) }
    }

    pub fn dangerous(&self) -> bool {
        self.plan.permission.is_some_and(|m| m.is_dangerous())
    }
}

/// The run's steps in its order with their layers (the plan is in an order where `needs` come
/// first; a run without one, from before plans, draws its steps in one column).
pub fn nodes(info: &RecipeRunInfo) -> Vec<Node> {
    let mut out: Vec<Node> = Vec::new();
    let mut ids: Vec<&str> = info.plan.iter().map(|p| p.id.as_str()).collect();
    for s in &info.steps {
        if !ids.contains(&s.id.as_str()) {
            ids.push(&s.id);
        }
    }
    for id in ids {
        let plan = info.plan.iter().find(|p| p.id == id).cloned().unwrap_or_else(|| RecipeStepPlan {
            id: id.to_owned(),
            kind: info.steps.iter().find(|s| s.id == id).map(|s| s.kind.clone()).unwrap_or_default(),
            needs: Vec::new(),
            apps: Vec::new(),
            what: String::new(),
            permission: None,
            permission_source: None,
            agent: None,
            headless: false,
        });
        let layer = plan.needs.iter().filter_map(|n| out.iter().find(|o| &o.plan.id == n)).map(|o| o.layer + 1).max().unwrap_or(0);
        let step = info.steps.iter().find(|s| s.id == id).cloned();
        out.push(Node { plan, step, layer });
    }
    // A step without `needs` goes just before the first step that needs it (a new document
    // made while the photo is retouched sits beside the retouching, not at the start).
    for i in (0..out.len()).rev() {
        let Some(id) = out.get(i).map(|n| n.plan.id.clone()) else { continue };
        let first_after = out.iter().filter(|o| o.plan.needs.contains(&id)).map(|o| o.layer).min();
        if let (Some(after), Some(n)) = (first_after, out.get_mut(i))
            && n.plan.needs.is_empty()
            && after > n.layer + 1
        {
            n.layer = after - 1;
        }
    }
    out
}

pub fn columns(nodes: &[Node]) -> usize {
    nodes.iter().map(|n| n.layer + 1).max().unwrap_or(0)
}

/// The width the graph needs with its nodes as narrow as they go.
fn min_width(columns: usize) -> f32 {
    columns as f32 * (NODE_MIN + COL_GAP) - COL_GAP
}

/// Where each node goes, relative to the graph's top left, its nodes as wide as `width` lets
/// them (within limits); and the graph's size.
pub fn layout(nodes: &[Node], width: f32) -> (Vec<Rect>, Vec2) {
    let columns = columns(nodes);
    let node_width = ((width - (columns.max(1) - 1) as f32 * COL_GAP) / columns.max(1) as f32).clamp(NODE_MIN, NODE_MAX);
    let node = Vec2::new(node_width, NODE_HEIGHT);
    let mut per: Vec<usize> = vec![0; columns];
    for n in nodes {
        if let Some(c) = per.get_mut(n.layer) {
            *c += 1;
        }
    }
    let rows = per.iter().copied().max().unwrap_or(0);
    let column_height = |n: usize| n as f32 * (node.y + ROW_GAP) - ROW_GAP;
    let height = column_height(rows).max(0.0);
    let mut placed: Vec<usize> = vec![0; columns];
    let mut rects = Vec::with_capacity(nodes.len());
    for n in nodes {
        let in_column = per.get(n.layer).copied().unwrap_or(1);
        let row = placed.get(n.layer).copied().unwrap_or(0);
        if let Some(p) = placed.get_mut(n.layer) {
            *p += 1;
        }
        let top = (height - column_height(in_column)) / 2.0 + row as f32 * (node.y + ROW_GAP);
        let left = n.layer as f32 * (node.x + COL_GAP);
        rects.push(Rect::from_min_size(Pos2::new(left, top), node));
    }
    let width = (columns as f32 * (node.x + COL_GAP) - COL_GAP).max(0.0);
    (rects, Vec2::new(width, height))
}

pub fn state_color(state: RecipeStepState) -> Color32 {
    let t = TOKENS;
    match state {
        RecipeStepState::Pending => t.muted,
        RecipeStepState::Running => t.accent,
        RecipeStepState::WaitingApproval => t.warn,
        RecipeStepState::Done => t.ok,
        RecipeStepState::Failed => t.danger,
        RecipeStepState::Skipped | RecipeStepState::Cancelled => t.line,
    }
}

pub fn run_color(state: TaskState) -> Color32 {
    let t = TOKENS;
    match state {
        TaskState::Done => t.ok,
        TaskState::Failed | TaskState::Cancelled => t.danger,
        TaskState::Running => t.accent,
        TaskState::WaitingApproval | TaskState::Limited => t.warn,
        TaskState::Queued => t.muted,
    }
}

pub fn kind_label(kind: &str) -> &'static str {
    match kind {
        "agent" => "agent",
        "app" => "command",
        "transfer" => "transfer",
        "summary" => "summary",
        "tool" => "tool",
        _ => "step",
    }
}

/// The judge's decision of the run: the last done step whose output has one.
pub fn verdict(info: &RecipeRunInfo) -> Option<(String, RecipeVerdict)> {
    info.steps
        .iter()
        .rev()
        .filter(|s| s.state == RecipeStepState::Done)
        .find_map(|s| RecipeVerdict::parse(s.output.as_deref()?).map(|v| (s.id.clone(), v)))
}

/// One line of text, cut with "…" to fit `max`.
fn fit(ui: &egui::Ui, text: &str, font: FontId, color: Color32, max: f32) -> Arc<Galley> {
    let painter = ui.painter();
    let galley = painter.layout_no_wrap(text.to_owned(), font.clone(), color);
    if galley.size().x <= max {
        return galley;
    }
    let chars: Vec<char> = text.chars().collect();
    let mut keep = chars.len();
    while keep > 0 {
        keep -= 1;
        let cut: String = chars.iter().take(keep).collect::<String>().trim_end().to_owned() + "…";
        let g = painter.layout_no_wrap(cut, font.clone(), color);
        if g.size().x <= max {
            return g;
        }
    }
    painter.layout_no_wrap("…".to_owned(), font, color)
}

fn open_task(state: &mut UiState, id: &str) {
    state.open_task = Some(id.to_owned());
    state.screen = Screen::Tasks;
}

pub fn show(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let Some(view) = state.recipes.run.clone() else { return };
    let s = &view.info.summary;
    let mut back = false;
    ui.horizontal(|ui| {
        if ui.add(Button::ghost("← Recipes")).on_hover_text("Back to the recipes.").clicked() {
            back = true;
        }
        ui.label(kit::text(&s.name, font::subheading(), t.text));
        ui.label(kit::text(&s.id, font::mono(), t.muted));
        ui.label(kit::text(s.state.label(), font::body_strong(), run_color(s.state)));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let online = state.connection.shows_content();
            if !s.state.is_terminal() && ui.add_enabled(!view.busy && online, Button::secondary("Cancel").icon(Icon::Stop)).clicked() {
                actions.push(Action::Recipes(RecipeCall::CancelRun(s.id.clone())));
            }
            if matches!(s.state, TaskState::Failed | TaskState::Cancelled)
                && ui
                    .add_enabled(!view.busy && online, Button::primary("Resume").icon(Icon::Refresh))
                    .on_hover_text("Runs the steps that are not done again.")
                    .clicked()
            {
                actions.push(Action::Recipes(RecipeCall::Resume(s.id.clone())));
            }
        });
    });
    if back {
        state.recipes.run = None;
        return;
    }
    if let Some(e) = s.error.as_ref().or(view.error.as_ref()) {
        ui.add(egui::Label::new(kit::text(e, font::small(), t.danger_text)).wrap());
    }
    ui.add_space(6.0);
    let nodes = nodes(&view.info);
    let selected = view.selected.clone().or_else(|| {
        nodes
            .iter()
            .find(|n| matches!(n.state(), RecipeStepState::Running | RecipeStepState::WaitingApproval | RecipeStepState::Failed))
            .or_else(|| nodes.first())
            .map(|n| n.plan.id.clone())
    });
    // Beside the graph when it fits, else under it.
    let beside = min_width(columns(&nodes)) + 28.0 <= ui.available_width() - SIDE_WIDTH - 12.0;
    let graph_card = |ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>| {
        kit::card().inner_margin(Margin::same(14)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::ScrollArea::horizontal().id_salt("recipe-graph").show(ui, |ui| graph(ui, state, &nodes, selected.as_deref()));
        });
        if let Some((judge, v)) = verdict(&view.info) {
            ui.add_space(10.0);
            judge_panel(ui, state, actions, &nodes, &judge, &v);
        }
    };
    let node = selected.as_deref().and_then(|id| nodes.iter().find(|n| n.plan.id == id));
    if beside {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            let graph_width = ui.available_width() - SIDE_WIDTH - 12.0;
            ui.allocate_ui_with_layout(Vec2::new(graph_width, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(graph_width);
                graph_card(ui, state, actions);
            });
            ui.allocate_ui_with_layout(Vec2::new(SIDE_WIDTH, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(SIDE_WIDTH);
                if let Some(node) = node {
                    side_panel(ui, state, node);
                }
            });
        });
    } else {
        graph_card(ui, state, actions);
        if let Some(node) = node {
            ui.add_space(10.0);
            side_panel(ui, state, node);
        }
    }
}

fn graph(ui: &mut egui::Ui, state: &mut UiState, nodes: &[Node], selected: Option<&str>) {
    let t = TOKENS;
    let (rects, size) = layout(nodes, ui.available_width() - 2.0);
    let (area, _) = ui.allocate_exact_size(size + Vec2::splat(2.0), Sense::hover());
    let origin = area.min.to_vec2() + Vec2::splat(1.0);
    let rects: Vec<Rect> = rects.iter().map(|r| r.translate(origin)).collect();
    let painter = ui.painter_at(area.expand(2.0));
    // Edges first, under the nodes.
    for (n, to) in nodes.iter().zip(&rects) {
        for need in &n.plan.needs {
            let Some((from_node, from)) = nodes.iter().zip(&rects).find(|(o, _)| &o.plan.id == need) else { continue };
            let color = if from_node.state() == RecipeStepState::Done { t.ok.gamma_multiply(0.8) } else { t.muted.gamma_multiply(0.7) };
            let (a, b) = (Pos2::new(from.right(), from.center().y), Pos2::new(to.left() - 5.0, to.center().y));
            let bend = (b.x - a.x) / 2.0;
            let curve = egui::epaint::CubicBezierShape::from_points_stroke(
                [a, Pos2::new(a.x + bend, a.y), Pos2::new(b.x - bend, b.y), b],
                false,
                Color32::TRANSPARENT,
                Stroke::new(1.5, color),
            );
            painter.add(curve);
            painter.add(egui::Shape::convex_polygon(
                vec![Pos2::new(b.x + 5.0, b.y), Pos2::new(b.x - 2.0, b.y - 4.5), Pos2::new(b.x - 2.0, b.y + 4.5)],
                color,
                Stroke::NONE,
            ));
        }
    }
    let running = nodes.iter().any(|n| matches!(n.state(), RecipeStepState::Running));
    let pulse = if running {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(80));
        0.55 + 0.45 * (ui.input(|i| i.time) * 3.0).sin().abs() as f32
    } else {
        1.0
    };
    for (n, rect) in nodes.iter().zip(&rects) {
        let id = n.plan.id.as_str();
        let on = selected == Some(id);
        let st = n.state();
        let color = state_color(st);
        let response = ui.interact(*rect, ui.id().with(("recipe-node", id)), Sense::click());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("Step {id}")));
        let hovered = response.hovered();
        let fill = if on {
            t.accent.gamma_multiply(0.12)
        } else if hovered {
            t.raised
        } else {
            t.bg
        };
        let stroke = if n.dangerous() {
            Stroke::new(2.0, t.danger)
        } else if on {
            Stroke::new(1.5, t.accent)
        } else {
            Stroke::new(1.0, t.line)
        };
        painter.rect(*rect, CornerRadius::same(RADIUS), fill, stroke, StrokeKind::Inside);
        // The state: a bar on the left and its name, in its color.
        let bar_color = if st == RecipeStepState::Running { color.gamma_multiply(pulse) } else { color };
        let bar = Rect::from_min_size(rect.min + Vec2::new(4.0, 8.0), Vec2::new(3.0, rect.height() - 16.0));
        painter.rect_filled(bar, CornerRadius::same(2), bar_color);
        let inner = rect.width() - 26.0;
        let x = rect.left() + 14.0;
        let state_text = painter.layout_no_wrap(st.label().to_owned(), font::caption_regular(), color);
        let state_width = state_text.size().x;
        painter.galley(Pos2::new(rect.right() - 10.0 - state_width, rect.top() + 9.0), state_text, color);
        let id_text = fit(ui, id, font::mono(), t.muted, inner - state_width - 8.0);
        painter.galley(Pos2::new(x, rect.top() + 9.0), id_text, t.muted);
        let apps = fit(ui, &n.apps(), font::body_strong(), t.text, inner);
        painter.galley(Pos2::new(x, rect.top() + 28.0), apps, t.text);
        let what = if n.plan.what.is_empty() { kind_label(&n.plan.kind).to_owned() } else { n.plan.what.clone() };
        let what = fit(ui, &what, font::small(), t.muted, inner);
        painter.galley(Pos2::new(x, rect.top() + 49.0), what, t.muted);
        let (who, who_color) = match n.plan.agent {
            Some(AgentKind::Claude) => (format!("Claude{}", if n.plan.headless { " · headless" } else { "" }), t.claude),
            Some(AgentKind::Codex) => (format!("Codex{}", if n.plan.headless { " · headless" } else { "" }), t.codex),
            Some(AgentKind::Gemini) => {
                (format!("{}{}", crate::state::agent_name(AgentKind::Gemini), if n.plan.headless { " · headless" } else { "" }), t.gemini)
            }
            None => ("without AI".to_owned(), t.muted),
        };
        painter.galley(Pos2::new(x, rect.top() + 69.0), fit(ui, &who, font::small(), who_color, inner), who_color);
        let mode_color = if n.dangerous() { crate::danger_badge::look().text } else { t.muted };
        let mode = n.plan.permission.map_or("—", |m| m.label());
        painter.galley(Pos2::new(x, rect.top() + 87.0), fit(ui, mode, font::small(), mode_color, inner), mode_color);
        let response = response.on_hover_text(if n.plan.what.is_empty() { id.to_owned() } else { n.plan.what.clone() });
        if response.clicked()
            && let Some(view) = state.recipes.run.as_mut()
        {
            view.selected = Some(id.to_owned());
        }
        if response.double_clicked()
            && let Some(task) = n.step.as_ref().and_then(|s| s.tasks.first())
        {
            open_task(state, task);
        }
    }
}

/// "Kind: agent": a name and its value on one line (`color`: the value's, `None` for plain text).
fn field(ui: &mut egui::Ui, name: &str, value: impl Into<String>, color: Option<Color32>) {
    ui.horizontal_wrapped(|ui| {
        ui.label(kit::text(name, font::small(), TOKENS.muted));
        let font = if color.is_some() { font::body_strong() } else { font::body() };
        ui.label(kit::text(value, font, color.unwrap_or(TOKENS.text)));
    });
}

fn side_panel(ui: &mut egui::Ui, state: &mut UiState, node: &Node) {
    let t = TOKENS;
    let mut open: Option<String> = None;
    kit::card().inner_margin(Margin::same(12)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 6.0;
        let st = node.state();
        ui.horizontal(|ui| {
            ui.label(kit::text(format!("Step {}", node.plan.id), font::subheading(), t.text));
            ui.label(kit::text(st.label(), font::body_strong(), state_color(st)));
        });
        field(ui, "Kind:", kind_label(&node.plan.kind), None);
        field(ui, "Apps:", node.apps(), None);
        if !node.plan.what.is_empty() {
            ui.label(kit::text("What it does:", font::small(), t.muted));
            ui.add(egui::Label::new(kit::text(&node.plan.what, font::body(), t.text)).wrap());
        }
        if let Some(mode) = node.plan.permission {
            let from = node.plan.permission_source.as_deref().map(|f| format!(" ({f})")).unwrap_or_default();
            // Skipping permissions: the mode's own colour, as its badge has everywhere.
            let skips = mode.is_dangerous().then(|| crate::danger_badge::look().text);
            field(ui, "Mode:", format!("{}{from}", mode.label()), skips);
        }
        if let Some(agent) = node.plan.agent {
            field(ui, "Agent:", format!("{}{}", crate::state::agent_name(agent), if node.plan.headless { " · headless" } else { "" }), None);
        }
        if !node.plan.needs.is_empty() {
            field(ui, "After:", node.plan.needs.join(", "), None);
        }
        let Some(step) = &node.step else { return };
        if let (Some(a), Some(b)) = (step.started_at, step.finished_at) {
            field(ui, "Duration:", format!("{:.1} s", (b - a) as f64 / 1000.0), None);
        }
        if let Some(e) = &step.error {
            ui.add(egui::Label::new(kit::text(e, font::small(), t.danger_text)).wrap());
        }
        if let Some(out) = step.output.as_deref().filter(|o| !o.trim().is_empty()) {
            ui.label(kit::text("Output:", font::small(), t.muted));
            let short: String = out.chars().take(600).collect();
            ui.add(egui::Label::new(kit::text(short, font::mono(), t.text)).wrap());
        }
        if !step.files.is_empty() {
            ui.label(kit::text("Files:", font::small(), t.muted));
            for f in &step.files {
                ui.add(egui::Label::new(kit::text(f, font::mono(), t.text)).wrap());
            }
        }
        if step.tasks.is_empty() {
            ui.label(kit::text("No task yet.", font::small(), t.muted));
        }
        for task in &step.tasks {
            if ui.add(Button::secondary(format!("Open task {task}")).small()).on_hover_text("Opens it on the Tasks screen.").clicked() {
                open = Some(task.clone());
            }
        }
    });
    if let Some(task) = open {
        open_task(state, &task);
    }
}

fn judge_panel(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>, nodes: &[Node], judge: &str, v: &RecipeVerdict) {
    let t = TOKENS;
    let Some(view) = state.recipes.run.as_ref() else { return };
    let run_id = view.id().to_owned();
    let picking = view.picking.clone();
    let picked = view.picked.clone();
    let online = state.connection.shows_content();
    // The candidates: the steps the judge compared.
    let mut candidates: Vec<String> = nodes.iter().find(|n| n.plan.id == judge).map(|n| n.plan.needs.clone()).unwrap_or_default();
    if candidates.is_empty() {
        candidates.push(v.winner.clone());
    }
    let mut pick: Option<String> = None;
    let mut open: Option<String> = None;
    kit::card().stroke(Stroke::new(1.0, mix(t.accent, t.bg, 0.6))).inner_margin(Margin::same(12)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 6.0;
        ui.label(kit::text(format!("JUDGE'S DECISION · step {judge}"), font::caption(), t.muted));
        ui.label(kit::text(format!("The judge suggests: {}", v.winner.to_uppercase()), font::subheading(), t.ok));
        for r in &v.reasons {
            ui.add(egui::Label::new(kit::text(format!("• {r}"), font::body(), t.text)).wrap());
        }
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            for c in &candidates {
                let done = nodes.iter().find(|n| &n.plan.id == c).is_some_and(|n| n.state() == RecipeStepState::Done);
                let label = if picking.as_deref() == Some(c.as_str()) { "Opening…".to_owned() } else { format!("Pick {}", c.to_uppercase()) };
                // The judge's choice is the primary button.
                let button = if c == &v.winner { Button::primary(label) } else { Button::secondary(label) };
                let response = ui
                    .add_enabled(done && picking.is_none() && online, button)
                    .on_hover_text(format!("Opens the result of step `{c}` as a new document in the app with a window."));
                if response.clicked() {
                    pick = Some(c.clone());
                }
            }
        });
        match &picked {
            Some(Ok(started)) => {
                let app = started.task.apps.last().map_or("the app", |a| a.display_name());
                ui.horizontal(|ui| {
                    ui.label(kit::text(format!("The result opens in {app}."), font::body(), t.ok));
                    if ui.add(Button::ghost("Open task").small()).clicked() {
                        open = Some(started.task.id.clone());
                    }
                });
            }
            Some(Err(e)) => {
                ui.add(egui::Label::new(kit::text(e, font::small(), t.danger_text)).wrap());
            }
            None => {}
        }
    });
    if let Some(step) = pick
        && let Some(view) = state.recipes.run.as_mut()
    {
        view.picking = Some(step.clone());
        view.picked = None;
        actions.push(Action::Recipes(RecipeCall::Pick { id: run_id, step }));
    }
    if let Some(task) = open {
        open_task(state, &task);
    }
}

#[cfg(test)]
mod tests {
    /// The run view is drawn with the kit and the theme like every other screen: no button, text
    /// style, font size or colour of its own (and the kit's file tile takes its colours from the
    /// theme).
    #[test]
    fn the_run_view_is_on_the_kit() {
        let code = |source: &'static str| source.split("#[cfg(test)]").next().unwrap_or_default();
        let view = code(include_str!("recipe_run.rs"));
        for raw in [
            "RichText::new",
            "ui.button(",
            "egui::Button::new",
            "small_button(",
            "FontId::proportional",
            "FontId::monospace",
            "Color32::from_rgb",
            "Frame::NONE",
        ] {
            assert!(!view.contains(raw), "recipe_run.rs still has `{raw}`");
        }
        assert!(view.contains("kit::card()") && view.contains("Button::primary(") && view.contains("font::body()"));
        assert!(!code(include_str!("kit.rs")).contains("Color32::from_rgb"), "the kit's colours are the theme's");
    }
}
