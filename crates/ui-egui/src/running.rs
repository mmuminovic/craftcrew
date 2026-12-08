//! What works right now, from anywhere: the count beside Tasks in the sidebar is a button, and
//! its popover lists every task that runs or waits (what it does now, how far a followed job is,
//! how long it has run). A row leads to the task's session, or to the task itself when it has none.

use craftcrew_proto::TaskState;
use craftcrew_proto::ipc::TaskSummary;
use egui::{CornerRadius, Rect, Sense, Stroke, StrokeKind, Vec2, pos2, vec2};

use crate::kit;
use crate::state::{Screen, StreamLine, UiState};
use crate::theme::{RADIUS, TOKENS, font, mix};

/// The popover's id.
pub const POPUP: &str = "craftcrew-running";

/// How many rows the popover shows before it scrolls.
const ROWS_SHOWN: usize = 6;
const ROW_HEIGHT: f32 = 54.0;
const WIDTH: f32 = 340.0;

/// One task that works or waits.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub task: String,
    /// The session it belongs to (`None`: a task of its own: a recipe's, a transfer's).
    pub session: Option<String>,
    /// The task's own first line.
    pub title: String,
    /// "Running · FilmCraft: file.exportMedia 42% (job 3, 35 s)".
    pub doing: String,
    /// "1 min 15 s".
    pub elapsed: Option<String>,
    /// How far its followed job is, when it says.
    pub fraction: Option<f32>,
    pub state: TaskState,
    /// Its agent has been silent for longer than the stall limit.
    pub stalled: bool,
}

impl Row {
    /// What a screen reader and a test call the row.
    pub fn label(&self) -> String {
        format!("{}: {}", self.title, self.doing)
    }
}

/// What the task does now: its followed job, else its last line, else its state alone.
fn doing(state: &UiState, task: &TaskSummary) -> String {
    let (_, _, label, _) = kit::task_state(task.state);
    // What the daemon tells of it comes first: stalled, or what holds it.
    if let Some(part) = told(state, &task.id) {
        return format!("{label} · {}", part.text);
    }
    if task.state != TaskState::Running {
        return label.to_owned();
    }
    let now = state.jobs.get(&task.id).map(|job| job.text.clone()).or_else(|| {
        state.stream_tail(&task.id, 1).into_iter().next().map(|line| match line {
            StreamLine::Say(s) | StreamLine::Tool(s) | StreamLine::Error(s) => s.lines().next().unwrap_or_default().to_owned(),
        })
    });
    match now.filter(|s| !s.trim().is_empty()) {
        Some(now) => format!("{label} · {now}"),
        None => label.to_owned(),
    }
}

/// What the daemon tells of `task` that is worth saying first (its session's progress).
fn told(state: &UiState, task: &str) -> Option<crate::progress::Part> {
    state.sessions.list.iter().flatten().filter_map(|s| s.progress.as_ref()).find_map(|p| crate::progress::notable(p, task))
}

/// The tasks that work or wait, in the list's order (newest first).
pub fn rows(state: &UiState) -> Vec<Row> {
    state
        .working_tasks()
        .into_iter()
        .map(|task| {
            let title = task.title.lines().next().unwrap_or_default().trim();
            // A step of a crew says whose it is: its title is the step's, not the message's.
            let title = match task.crew_role.as_deref() {
                Some(role) if !role.is_empty() && !title.is_empty() => format!("{title} ({role})"),
                _ if title.is_empty() => "Untitled task".to_owned(),
                _ => title.to_owned(),
            };
            Row {
                task: task.id.clone(),
                session: task.session.clone(),
                title,
                doing: doing(state, task),
                elapsed: crate::tasks_screen::duration(task),
                fraction: state.jobs.get(&task.id).and_then(|job| job.fraction).filter(|_| task.state == TaskState::Running),
                state: task.state,
                stalled: told(state, &task.id).is_some_and(|p| p.state == crate::progress::PartState::Stalled),
            }
        })
        .collect()
}

/// Go where a row leads: its session (the chat with the working message), or the task itself.
pub fn open(state: &mut UiState, row: &Row) {
    match &row.session {
        Some(session) => state.open_session(session),
        None => {
            state.screen = Screen::Tasks;
            state.open_task = Some(row.task.clone());
        }
    }
}

/// The count beside Tasks, on the right of the sidebar's `row`: a button that opens the list.
pub fn counter(ui: &mut egui::Ui, state: &mut UiState, row: Rect) {
    let t = TOKENS;
    let rows = rows(state);
    if rows.is_empty() {
        return;
    }
    let text = rows.len().to_string();
    let galley = ui.painter().layout_no_wrap(text, font::small(), t.accent_text);
    let size = vec2((galley.size().x + 16.0).max(28.0), 22.0);
    let rect = Rect::from_center_size(pos2(row.right() - 8.0 - size.x / 2.0, row.center().y), size);
    let id = egui::Id::new(POPUP);
    let response = ui.interact(rect, id.with("button"), Sense::click());
    let label = format!("{} working now: show them", if rows.len() == 1 { "1 task".to_owned() } else { format!("{} tasks", rows.len()) });
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &label));
    let shown = egui::Popup::is_id_open(ui.ctx(), id);
    let painter = ui.painter();
    let fill = if shown || response.hovered() { mix(t.accent, t.sidebar, 0.28) } else { mix(t.accent, t.sidebar, 0.14) };
    painter.rect_filled(rect, CornerRadius::same(11), fill);
    if response.has_focus() {
        painter.rect_stroke(rect, CornerRadius::same(11), Stroke::new(1.0, t.accent), StrokeKind::Inside);
    }
    painter.galley(rect.center() - galley.size() / 2.0, galley, t.accent_text);
    let response = response.on_hover_text("What works right now, and the way to each session.");
    let mut go: Option<Row> = None;
    let mut all = false;
    egui::Popup::menu(&response).id(id).align(egui::RectAlign::RIGHT_START).gap(10.0).show(|ui| {
        ui.set_width(WIDTH);
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            ui.add_space(6.0);
            kit::caption(ui, "Working now");
        });
        ui.add_space(2.0);
        egui::ScrollArea::vertical().id_salt("running").max_height(ROW_HEIGHT * ROWS_SHOWN as f32).auto_shrink([false, true]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            for row in &rows {
                if task_row(ui, state, row).clicked() {
                    go = Some(row.clone());
                }
            }
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if ui.add(kit::Button::ghost("All tasks").icon(crate::icons::Icon::Tasks).small()).clicked() {
                all = true;
            }
        });
    });
    if let Some(row) = go {
        open(state, &row);
        egui::Popup::close_id(ui.ctx(), id);
    }
    if all {
        state.screen = Screen::Tasks;
        egui::Popup::close_id(ui.ctx(), id);
    }
    // The times in the list move.
    if shown {
        ui.ctx().request_repaint_after(std::time::Duration::from_secs(1));
    }
}

/// One row: the task's title with its time on the right, what it does under it, and a thin bar
/// when its job says how far it is.
fn task_row(ui: &mut egui::Ui, state: &UiState, row: &Row) -> egui::Response {
    let t = TOKENS;
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), Sense::click());
    let label = row.label();
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &label));
    let painter = ui.painter_at(rect);
    if response.hovered() || response.has_focus() {
        painter.rect_filled(rect, CornerRadius::same(RADIUS), t.raised);
    }
    let dot = match row.state {
        _ if row.stalled => t.warn,
        TaskState::Running => t.accent,
        TaskState::WaitingApproval | TaskState::Limited => t.warn,
        _ => t.faint,
    };
    painter.circle_filled(pos2(rect.left() + 14.0, rect.top() + 16.0), 4.0, dot);
    let left = rect.left() + 28.0;
    let right = rect.right() - 10.0;
    let time_width = row.elapsed.as_ref().map_or(0.0, |elapsed| {
        let galley = painter.layout_no_wrap(elapsed.clone(), font::caption_regular(), t.faint);
        let width = galley.size().x;
        painter.galley(pos2(right - width, rect.top() + 9.0), galley, t.faint);
        width + 10.0
    });
    let cut = |text: &str, font: egui::FontId, color: egui::Color32, width: f32| {
        let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, color);
        job.wrap = egui::text::TextWrapping { max_width: width, max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
        painter.layout_job(job)
    };
    painter.galley(pos2(left, rect.top() + 7.0), cut(&row.title, font::body_strong(), t.text, right - left - time_width), t.text);
    painter.galley(pos2(left, rect.top() + 27.0), cut(&row.doing, font::caption_regular(), t.muted, right - left), t.muted);
    if let Some(fraction) = row.fraction {
        let bar = Rect::from_min_size(pos2(left, rect.bottom() - 7.0), Vec2::new(right - left, 3.0));
        painter.rect_filled(bar, CornerRadius::same(2), t.line);
        painter.rect_filled(Rect::from_min_size(bar.min, Vec2::new(bar.width() * fraction, bar.height())), CornerRadius::same(2), t.accent);
    }
    let session = row.session.as_ref().and_then(|id| state.sessions.list.as_ref()?.iter().find(|s| &s.id == id)).map(|s| s.title.clone());
    let hint = match (&row.session, session) {
        (Some(_), Some(title)) if !title.trim().is_empty() => format!("{}\nOpens the session “{}”.", row.doing, title.trim()),
        (Some(_), _) => format!("{}\nOpens its session.", row.doing),
        (None, _) => format!("{}\nOpens the task (it has no session).", row.doing),
    };
    response.on_hover_text(hint)
}
