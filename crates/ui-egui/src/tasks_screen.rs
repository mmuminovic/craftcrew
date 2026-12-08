//! The Tasks screen, after the redesign (`03-tasks`): the list of tasks (filter chips by state, a
//! status icon, "App · Agent · State", a red warning icon for a task in dangerous mode) and the open
//! one. Its header (state, agent, apps, duration as chips; the id, the folder chip, "Ran with Skip
//! permissions" once), the approvals waiting (Approve / Deny / Always for this task), the activity
//! as a timeline grouped by app (collapsible; each step in plain words with its tool as a tag, a
//! command in a folded code block, an end node), the final text as markdown, what it took (time,
//! tokens, turns; the context and the cache when the agent said), "Continue" / "Cancel", and beside
//! it the screenshots (larger on a click) and the files of its folder (shown in Finder).

use craftcrew_proto::ipc::{ApprovalInfo, TaskInfo, TaskSummary, TaskUsage};
use craftcrew_proto::{ApprovalDecision, CraftApp, PermissionMode, TaskKind, TaskState};
use egui::{Align, Align2, Color32, CornerRadius, FontId, Frame, Layout, Margin, Rect, RichText, Sense, Shape, Stroke, StrokeKind, Vec2, pos2, vec2};
use egui_commonmark::{CommonMarkCache, CommonMarkViewer};

use crate::icons::{self, Icon};
use crate::kit::{self, Button, Mark, Tone};
use crate::shell::Action;
use crate::state::{StreamLine, UiState, agent_name};
use crate::task_detail::{TaskDetail, duration_text, size_text};
use crate::theme::{RADIUS, TOKENS, font, mix};
use crate::thumbs::Thumbnails;

const LIST_WIDTH: f32 = 320.0;
/// The column of screenshots and files beside the open task.
const SIDE_WIDTH: f32 = 260.0;
/// Files listed before "+ N more files".
const FILES_SHOWN: usize = 8;
/// The most of a task's files drawn when all are asked for; the folder has the rest.
const FILES_ALL: usize = 200;
/// The width a file row's thumbnail is decoded at.
const FILE_PIXELS: usize = 96;
pub(crate) const SHOT_SIZE: Vec2 = Vec2::new(132.0, 80.0);
/// The widest a screenshot is shown large.
const ZOOM_WIDTH: usize = 1800;

/// Now, unix ms.
fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

/// How long a task ran (or runs).
pub fn duration(t: &TaskSummary) -> Option<String> {
    let start = t.started_at?;
    let end = t.finished_at.unwrap_or_else(now_ms);
    Some(duration_text(end - start))
}

/// What a task that ended took: "Took 1 min 05 s · 52,114 tokens (48,210 in, 3,904 out) · 14
/// turns" — as the agent CLI reported it; `None` while it runs.
pub fn spent_text(task: &TaskInfo) -> Option<String> {
    let s = &task.summary;
    if !s.state.is_terminal() || s.state == TaskState::Limited {
        return None;
    }
    let grouped = crate::history_view::grouped;
    let mut parts = Vec::new();
    if let Some(time) = duration(s) {
        parts.push(format!("Took {time}"));
    }
    if s.kind == TaskKind::Agent {
        let usage = usage(task);
        parts.push(match usage.as_ref().map(|u| (u.input_tokens, u.output_tokens)) {
            Some((Some(i), Some(o))) => format!("{} tokens ({} in, {} out)", grouped(i.saturating_add(o)), grouped(i), grouped(o)),
            Some((Some(i), None)) => format!("{} tokens in", grouped(i)),
            Some((None, Some(o))) => format!("{} tokens out", grouped(o)),
            _ => "tokens not reported".into(),
        });
        match usage.and_then(|u| u.turns) {
            Some(1) => parts.push("1 turn".into()),
            Some(n) => parts.push(format!("{n} turns")),
            None => {}
        }
    }
    (!parts.is_empty()).then(|| parts.join(" · "))
}

fn usage(task: &TaskInfo) -> Option<TaskUsage> {
    task.usage.clone().and_then(|u| serde_json::from_value(u).ok())
}

/// A token count at a glance: `950`, `2.4K`, `46K`, `1.2M`.
pub fn short_tokens(n: u64) -> String {
    let tenths = |tenth: u64| {
        let t = n.saturating_add(tenth / 2) / tenth;
        if t.is_multiple_of(10) { (t / 10).to_string() } else { format!("{}.{}", t / 10, t % 10) }
    };
    match n {
        0..1_000 => n.to_string(),
        1_000..9_950 => format!("{}K", tenths(100)),
        9_950..999_500 => format!("{}K", n.saturating_add(500) / 1_000),
        999_500..9_950_000 => format!("{}M", tenths(100_000)),
        _ => format!("{}M", n.saturating_add(500_000) / 1_000_000),
    }
}

/// What the agent read in its last step and how much of all it read came from the prompt cache:
/// "context 281K · cache 95%" — each only when the agent CLI reported it (Codex has no context).
pub fn context_text(task: &TaskInfo) -> Option<String> {
    let u = usage(task)?;
    let mut parts = Vec::new();
    if let Some(context) = u.context_tokens {
        parts.push(format!("context {}", short_tokens(context)));
    }
    if let (Some(read), Some(all)) = (u.cache_read_tokens, u.input_tokens)
        && all > 0
    {
        let percent = read.min(all).saturating_mul(100).saturating_add(all / 2) / all;
        parts.push(format!("cache {percent}%"));
    }
    (!parts.is_empty()).then(|| parts.join(" · "))
}

/// [`spent_text`] (and [`context_text`]) as a quiet line, with what the numbers mean on hover.
pub(crate) fn spent(ui: &mut egui::Ui, task: &TaskInfo) {
    let Some(text) = spent_text(task) else { return };
    let hint = "What the agent CLI reported for this task. \"In\" includes the context read again from the cache (Claude). \
The tokens count against your subscription's limits; nothing is billed per token.";
    let quiet = |text: String| RichText::new(text).font(font::caption_regular()).color(TOKENS.faint);
    let Some(context) = context_text(task) else {
        ui.label(quiet(text)).on_hover_text(hint);
        return;
    };
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.label(quiet(text)).on_hover_text(hint);
        ui.label(quiet(" · ".into()));
        ui.label(quiet(context))
            .on_hover_text("Context: what the agent read in its last step. Cache: the share of all it read that came from the prompt cache.");
    });
}

pub(crate) fn state_color(state: TaskState) -> Color32 {
    let t = TOKENS;
    match state {
        TaskState::Running | TaskState::Queued => t.info,
        TaskState::WaitingApproval | TaskState::Limited => t.warn,
        TaskState::Failed => t.danger,
        TaskState::Done => t.ok,
        TaskState::Cancelled => t.faint,
    }
}

/// The mode badge: dangerous is red with its warning icon, the others a quiet outline.
pub fn mode_badge(ui: &mut egui::Ui, mode: PermissionMode) -> egui::Response {
    if mode.is_dangerous() {
        kit::badge(ui, Tone::Danger, Mark::Icon(Icon::Alert), mode.label()).on_hover_text(crate::permission_select::DANGEROUS_TOOLTIP)
    } else {
        info_chip(ui, ChipLead::Icon(Icon::Shield), mode.label()).on_hover_text(mode.description())
    }
}

pub(crate) fn first_line(text: &str, max: usize) -> String {
    let line = text.lines().next().unwrap_or_default();
    if line.chars().count() > max { format!("{}…", line.chars().take(max).collect::<String>()) } else { line.to_owned() }
}

/// What an [`info_chip`] shows before its text.
#[derive(Clone, Copy)]
enum ChipLead {
    Icon(Icon),
    App(CraftApp),
}

/// A quiet outlined chip of the task header (`✦ Claude`, `Fg FigCraft`, `◷ 3 min 39 s`).
fn info_chip(ui: &mut egui::Ui, lead: ChipLead, text: &str) -> egui::Response {
    let t = TOKENS;
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font::small_strong(), Color32::PLACEHOLDER);
    let (rect, response) = ui.allocate_exact_size(vec2(10.0 + 18.0 + 6.0 + galley.size().x + 12.0, 28.0), Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, text));
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(14), t.panel);
    painter.rect_stroke(rect, CornerRadius::same(14), Stroke::new(1.0, t.line_strong), StrokeKind::Inside);
    let lead_rect = Rect::from_min_size(pos2(rect.left() + 10.0, rect.center().y - 9.0), Vec2::splat(18.0));
    match lead {
        ChipLead::Icon(icon) => icons::paint(painter, lead_rect.shrink(2.0), icon, t.muted, 1.6),
        ChipLead::App(app) => kit::paint_app_tile(painter, lead_rect, app),
    }
    painter.galley(pos2(lead_rect.right() + 6.0, rect.center().y - galley.size().y / 2.0), galley, t.text);
    response
}

/// The states the list's chips filter by.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum ListFilter {
    #[default]
    All,
    Active,
    Done,
    Failed,
    Cancelled,
}

impl ListFilter {
    const STATES: [ListFilter; 4] = [ListFilter::Active, ListFilter::Done, ListFilter::Failed, ListFilter::Cancelled];

    fn shows(self, state: TaskState) -> bool {
        match self {
            ListFilter::All => true,
            ListFilter::Active => !state.is_terminal(),
            ListFilter::Done => state == TaskState::Done,
            ListFilter::Failed => matches!(state, TaskState::Failed | TaskState::Limited),
            ListFilter::Cancelled => state == TaskState::Cancelled,
        }
    }

    /// The chip's icon, its colour and its name (for the hover and the tests).
    fn look(self) -> (Icon, Color32, &'static str) {
        let t = TOKENS;
        match self {
            ListFilter::All => (Icon::Tasks, t.muted, "All"),
            ListFilter::Active => (Icon::Clock, t.info, "Running or waiting"),
            ListFilter::Done => (Icon::CheckCircle, t.ok, "Done"),
            ListFilter::Failed => (Icon::XCircle, t.danger, "Failed or at the plan limit"),
            ListFilter::Cancelled => (Icon::SlashCircle, t.faint, "Cancelled"),
        }
    }
}

/// A filter chip with only a status icon and a count (`◷ 0`, `✓ 8`).
fn status_chip(ui: &mut egui::Ui, filter: ListFilter, count: usize, selected: bool) -> egui::Response {
    let t = TOKENS;
    let (icon, color, name) = filter.look();
    let galley = ui.painter().layout_no_wrap(count.to_string(), FontId::new(12.0, crate::theme::weight::semibold()), Color32::PLACEHOLDER);
    let (rect, response) = ui.allocate_exact_size(vec2(12.0 + 14.0 + 8.0 + galley.size().x + 12.0, 28.0), Sense::click());
    let label = format!("Filter: {name}");
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, &label));
    let painter = ui.painter();
    if selected {
        painter.rect_filled(rect, CornerRadius::same(14), mix(t.accent, t.bg, 0.2));
        painter.rect_stroke(rect, CornerRadius::same(14), Stroke::new(1.0, mix(t.accent, t.bg, 0.7)), StrokeKind::Inside);
    } else {
        if response.hovered() {
            painter.rect_filled(rect, CornerRadius::same(14), t.raised);
        }
        painter.rect_stroke(rect, CornerRadius::same(14), Stroke::new(1.0, t.line_strong), StrokeKind::Inside);
    }
    icons::paint(painter, Rect::from_center_size(pos2(rect.left() + 19.0, rect.center().y), Vec2::splat(14.0)), icon, color, 1.6);
    painter.galley(pos2(rect.left() + 34.0, rect.center().y - galley.size().y / 2.0), galley, if selected { t.accent_text } else { t.muted });
    response.on_hover_text(name).on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn show(ui: &mut egui::Ui, state: &mut UiState, thumbs: &mut Thumbnails, markdown: &mut CommonMarkCache, actions: &mut Vec<Action>) {
    // No task open: the history (filters, table, today's numbers).
    if state.open_task.is_none() {
        crate::history_view::show(ui, state);
        return;
    }
    egui::Panel::left("craftcrew-task-list")
        .exact_size(LIST_WIDTH)
        .resizable(false)
        .frame(Frame::NONE.inner_margin(Margin { left: 0, right: 16, top: 0, bottom: 0 }))
        .show(ui, |ui| list(ui, state));
    egui::CentralPanel::default().frame(Frame::NONE.inner_margin(Margin { left: 24, right: 0, top: 0, bottom: 0 })).show(ui, |ui| {
        match state.detail.take() {
            Some(mut detail) => {
                detail_view(ui, state, &mut detail, thumbs, markdown, actions);
                // Something above may have opened another task.
                if state.open_task.as_deref() == Some(detail.id()) {
                    state.detail = Some(detail);
                }
            }
            None => {
                let text = if state.open_task.is_some() { "Loading task…" } else { "Pick a task from the list." };
                ui.label(RichText::new(text).color(TOKENS.muted));
            }
        }
    });
    zoom(ui.ctx(), state, thumbs);
}

/// `text` on one line of at most `width` points, ending in "…" when it is cut.
fn one_line(painter: &egui::Painter, text: &str, font: FontId, color: egui::Color32, width: f32) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap = egui::text::TextWrapping { max_width: width, max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
    painter.layout_job(job)
}

fn list(ui: &mut egui::Ui, state: &mut UiState) {
    let t = TOKENS;
    let filter_id = egui::Id::new("craftcrew-task-list-filter");
    let mut filter: ListFilter = ui.data(|d| d.get_temp(filter_id)).unwrap_or_default();
    ui.horizontal(|ui| {
        ui.label(kit::text("Tasks", font::heading(), t.text));
        ui.label(kit::text(state.tasks.len().to_string(), font::body(), t.faint));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui
                .add(Button::ghost("All tasks").icon(Icon::Filter).small())
                .on_hover_text("The history: search, filters and today's numbers")
                .clicked()
            {
                state.open_task = None;
                state.history.dirty = true;
            }
        });
    });
    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
        if ui.add(kit::Chip::new("All").count(state.tasks.len()).selected(filter == ListFilter::All)).clicked() {
            filter = ListFilter::All;
        }
        for f in ListFilter::STATES {
            let count = state.tasks.iter().filter(|x| f.shows(x.state)).count();
            if status_chip(ui, f, count, filter == f).clicked() {
                filter = f;
            }
        }
    });
    ui.data_mut(|d| d.insert_temp(filter_id, filter));
    ui.add_space(8.0);
    if state.tasks.is_empty() {
        ui.label(kit::text("No tasks yet. Write a message on the Sessions screen.", font::small(), t.muted));
        return;
    }
    egui::ScrollArea::vertical().id_salt("task-list").auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        let mut open = None;
        for task in state.tasks.iter().filter(|x| filter.shows(x.state)) {
            let selected = state.open_task.as_deref() == Some(task.id.as_str());
            let title = first_line(&task.title, 60);
            let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 58.0), Sense::click());
            response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, &title));
            let painter = ui.painter();
            if selected {
                painter.rect_filled(rect, CornerRadius::same(RADIUS), mix(t.accent, t.bg, 0.2));
            } else if response.hovered() {
                painter.rect_filled(rect, CornerRadius::same(RADIUS), t.panel);
            }
            let (_, _, _, icon) = kit::task_state(task.state);
            icons::paint(
                painter,
                Rect::from_center_size(pos2(rect.left() + 24.0, rect.center().y), Vec2::splat(20.0)),
                icon,
                state_color(task.state),
                1.7,
            );
            let left = rect.left() + 48.0;
            let right = rect.right() - 10.0;
            let danger = if task.permission.is_dangerous() { 24.0 } else { 0.0 };
            let title_text = one_line(painter, &title, font::body_strong(), t.text, (right - left - danger).max(20.0));
            let title_width = title_text.size().x;
            let title_top = rect.top() + 10.0;
            painter.galley(pos2(left, title_top), title_text, t.text);
            if danger > 0.0 {
                crate::danger_badge::paint(painter, pos2(left + title_width + 8.0, title_top + 8.0));
            }
            let apps = task.apps.iter().map(|a| a.display_name()).collect::<Vec<_>>().join(" + ");
            let sub = [apps.as_str(), task.agent.map_or("", agent_name), kit::task_state(task.state).2]
                .into_iter()
                .filter(|p| !p.is_empty())
                .collect::<Vec<_>>()
                .join(" · ");
            let sub_text = one_line(painter, &sub, font::small(), t.faint, (right - left).max(20.0));
            painter.galley(pos2(left, rect.bottom() - 10.0 - sub_text.size().y), sub_text, t.faint);
            let response = response.on_hover_text(&task.title);
            if response.clicked() {
                open = Some(task.id.clone());
            }
        }
        if let Some(id) = open {
            state.open_task = Some(id);
        }
    });
}

/// `sessions/bzi4h3` of `/…/CraftCrew/sessions/bzi4h3`: the folder's last two parts.
fn folder_name(path: &str) -> String {
    let parts: Vec<&str> = path.trim_end_matches(['/', '\\']).rsplit(['/', '\\']).take(2).collect();
    parts.into_iter().rev().collect::<Vec<_>>().join("/")
}

fn detail_view(
    ui: &mut egui::Ui,
    state: &mut UiState,
    d: &mut TaskDetail,
    thumbs: &mut Thumbnails,
    markdown: &mut CommonMarkCache,
    actions: &mut Vec<Action>,
) {
    let task = d.info.summary.clone();
    if !task.state.is_terminal() {
        // The duration goes on.
        ui.ctx().request_repaint_after(std::time::Duration::from_secs(1));
    }
    let wide = ui.available_width() > 700.0;
    if wide {
        egui::Panel::right("craftcrew-task-side")
            .exact_size(SIDE_WIDTH)
            .resizable(false)
            .frame(Frame::NONE.inner_margin(Margin { left: 20, right: 0, top: 0, bottom: 0 }))
            .show(ui, |ui| {
                egui::ScrollArea::vertical().id_salt("task-side").auto_shrink([false, false]).show(ui, |ui| {
                    side(ui, state, d, thumbs, actions);
                });
            });
    }
    egui::CentralPanel::default().frame(Frame::NONE.inner_margin(Margin { left: 0, right: if wide { 20 } else { 0 }, top: 0, bottom: 0 })).show(
        ui,
        |ui| {
            egui::ScrollArea::vertical().id_salt("task-detail").auto_shrink([false, false]).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 10.0;
                header(ui, d, actions);
                for approval in &d.approvals {
                    approval_card(ui, approval, actions);
                }
                ui.add_space(4.0);
                stream(ui, d);
                // The end.
                if let Some(text) = &d.info.final_text {
                    ui.add_space(4.0);
                    section(ui, "Final text");
                    kit::card().show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        CommonMarkViewer::new().show(ui, markdown, text);
                    });
                }
                if let Some(error) = &d.info.error
                    && task.state != TaskState::Done
                {
                    kit::banner(ui, Tone::Danger, Icon::XCircle, format!("Error: {error}"), None);
                }
                spent(ui, &d.info);
                continue_row(ui, d, actions);
                if !wide {
                    ui.add_space(8.0);
                    side(ui, state, d, thumbs, actions);
                }
            });
        },
    );
}

/// The open task's title, its chips (state, agent, apps, duration, mode), its id and folder.
fn header(ui: &mut egui::Ui, d: &TaskDetail, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let task = &d.info.summary;
    let prompt = if d.info.prompt.trim().is_empty() { task.title.clone() } else { d.info.prompt.clone() };
    ui.horizontal_top(|ui| {
        let cancel = !task.state.is_terminal();
        let width = ui.available_width() - if cancel { 96.0 } else { 0.0 };
        let mut job = egui::text::LayoutJob::single_section(
            prompt.trim().to_owned(),
            egui::TextFormat { font_id: font::heading(), color: t.text, ..Default::default() },
        );
        job.wrap = egui::text::TextWrapping { max_width: width, max_rows: 2, break_anywhere: false, overflow_character: Some('…') };
        ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.add(egui::Label::new(job)).on_hover_text(prompt.clone());
        });
        if cancel {
            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                if ui.add(Button::danger("Cancel").icon(Icon::Stop).small()).on_hover_text("Stops the agent (Ctrl+C, then SIGTERM).").clicked() {
                    actions.push(Action::Cancel(task.id.clone()));
                }
            });
        }
    });
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
        let (tone, mark, label, _) = kit::task_state(task.state);
        Frame::NONE.inner_margin(Margin::symmetric(0, 3)).show(ui, |ui| kit::badge(ui, tone, mark, label));
        if let Some(agent) = task.agent {
            let label = crate::state::agent_label(agent, d.info.model.as_deref(), d.info.effort.as_deref());
            info_chip(ui, ChipLead::Icon(Icon::Spark), &label);
        }
        for app in &task.apps {
            info_chip(ui, ChipLead::App(*app), app.display_name());
        }
        if let Some(time) = duration(task) {
            info_chip(ui, ChipLead::Icon(Icon::Clock), &time);
        }
        if !task.permission.is_dangerous() {
            info_chip(ui, ChipLead::Icon(Icon::Shield), task.permission.label()).on_hover_text(task.permission.description());
        }
    });
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        ui.label(kit::text("Task", font::small(), t.faint));
        ui.label(kit::text(&task.id, font::mono(), t.muted));
        ui.add_space(4.0);
        if kit::path_chip(ui, &folder_name(&d.info.workdir), &d.info.workdir).is_some() {
            actions.push(Action::OpenFolder(d.info.workdir.clone()));
        }
        if task.permission.is_dangerous() {
            kit::badge(ui, Tone::Danger, Mark::Icon(Icon::Alert), "Ran with Skip permissions")
                .on_hover_text(crate::permission_select::DANGEROUS_TOOLTIP);
        }
    });
    if let Some((ok, text)) = &d.message {
        ui.label(kit::text(text, font::small(), if *ok { t.ok } else { t.danger }));
    }
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::ZERO, t.line);
}

pub(crate) fn section(ui: &mut egui::Ui, title: &str) {
    kit::caption(ui, title);
}

pub(crate) fn approval_card(ui: &mut egui::Ui, a: &ApprovalInfo, actions: &mut Vec<Action>) {
    let t = TOKENS;
    Frame::NONE
        .fill(mix(t.warn, t.bg, 0.1))
        .stroke(Stroke::new(1.0, mix(t.warn, t.bg, 0.4)))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 8.0;
            ui.horizontal(|ui| {
                icons::show(ui, Icon::Alert, 16.0, t.warn);
                ui.label(kit::text(format!("{} wants: {}", a.app.display_name(), a.action), font::body_strong(), mix(t.warn, Color32::WHITE, 0.6)));
            });
            if let Some(reason) = &a.reason {
                ui.label(kit::text(reason, font::body(), t.text));
            }
            if !a.params.is_null() && a.params != serde_json::json!({}) {
                let params = serde_json::to_string_pretty(&a.params).unwrap_or_default();
                Frame::NONE
                    .fill(t.bg)
                    .stroke(Stroke::new(1.0, t.line))
                    .corner_radius(CornerRadius::same(RADIUS))
                    .inner_margin(Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new(params).font(font::mono()).color(t.muted));
                    });
            }
            ui.horizontal(|ui| {
                if ui.add(Button::primary("Approve").icon(Icon::Check).small()).clicked() {
                    actions.push(Action::Decide(a.id, ApprovalDecision::Approved));
                }
                if ui.add(Button::secondary("Deny").icon(Icon::X).small()).clicked() {
                    actions.push(Action::Decide(a.id, ApprovalDecision::Denied));
                }
                let always = ui.add(Button::ghost("Always for this task").small()).on_hover_text(format!(
                    "Allows \"{}\" in {} until this task ends, without asking.",
                    a.action,
                    a.app.display_name()
                ));
                if always.clicked() {
                    actions.push(Action::Decide(a.id, ApprovalDecision::Always));
                }
                // A command new in this version: allowed for good, as an edit, once reviewed.
                if a.about_unreviewed() {
                    let for_good = ui.add(Button::ghost("Allow always for this command").small()).on_hover_text(format!(
                        "Allows it now and marks {}'s new command an edit, in every task and version from now on.",
                        a.app.display_name()
                    ));
                    if for_good.clicked() {
                        actions.push(Action::DecideAlwaysCommand(a.id));
                    }
                }
            });
        });
}

/// What a step of the stream shows under its words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum StepDetail {
    None,
    /// A command, folded to its first lines.
    Code(String),
    /// A file it read, wrote or took.
    File(String),
}

/// A tool line in plain words: what it did, the tool as a tag, and what to show under it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Step {
    pub title: String,
    pub tag: String,
    pub detail: StepDetail,
}

/// `→ engine.execute file.new` (or `→ vectorcraft engine.execute file.new`, `→ Bash ls -la`) in
/// plain words.
pub(crate) fn plain_step(line: &str) -> Step {
    let rest = line.trim().trim_start_matches('→').trim();
    let step = |title: String, tag: &str, detail: StepDetail| Step { title, tag: tag.to_owned(), detail };
    if let Some(file) = rest.strip_prefix("screenshot: ") {
        return step("Took a screenshot".into(), "screenshot", StepDetail::File(file.to_owned()));
    }
    let (mut first, mut args) = rest.split_once(' ').unwrap_or((rest, ""));
    let mut app = None;
    if let Ok(a) = first.parse::<CraftApp>() {
        app = Some(a.display_name());
        (first, args) = args.split_once(' ').unwrap_or((args, ""));
    }
    let args = args.trim();
    let in_app = app.map(|a| format!(" in {a}")).unwrap_or_default();
    let code = |a: &str| if a.is_empty() { StepDetail::None } else { StepDetail::Code(a.to_owned()) };
    match first {
        "engine.execute" | "command_run" => {
            step(format!("Ran {}{in_app}", if args.is_empty() { "a command" } else { args }), first, StepDetail::None)
        }
        "engine.commands" => step(format!("Read the list of commands{in_app}"), first, StepDetail::None),
        "ui.screenshot" => step(format!("Took a screenshot{in_app}"), "screenshot", StepDetail::None),
        "ui.inspect" => step(format!("Looked at the window{in_app}"), first, StepDetail::None),
        "ui.menu.invoke" => step(format!("Chose {args} from the menu{in_app}"), first, StepDetail::None),
        "document.inspect" => step(format!("Inspected the document{in_app}"), first, StepDetail::None),
        "auth" => step(format!("Connected to the app{in_app}"), first, StepDetail::None),
        "transfer" => step("Moved the document between apps".into(), first, code(args)),
        "narrate" => step("Recorded a narration".into(), first, code(args)),
        "narration_voices" => step("Looked up the narrator's voices".into(), first, StepDetail::None),
        "captions_merge" => step("Merged the clips' subtitles".into(), first, code(args)),
        "apps_list" => step("Listed the apps".into(), first, StepDetail::None),
        "workspace_info" => step("Read the workspace's folders".into(), first, StepDetail::None),
        "Bash" => step("Ran a command".into(), first, StepDetail::Code(format!("$ {args}"))),
        "Read" => step("Read a file".into(), first, StepDetail::File(args.to_owned())),
        "Write" => step("Wrote a file".into(), first, StepDetail::File(args.to_owned())),
        "Edit" | "MultiEdit" => step("Edited a file".into(), first, StepDetail::File(args.to_owned())),
        "Glob" => step("Looked for files".into(), first, code(args)),
        "Grep" => step("Searched in files".into(), first, code(args)),
        "ToolSearch" => step("Looked up the tools it needs".into(), first, StepDetail::None),
        "WebFetch" | "WebSearch" => step("Looked something up on the web".into(), first, code(args)),
        "TodoWrite" => step("Updated its plan".into(), first, StepDetail::None),
        "Task" | "Agent" => step("Asked a helper agent".into(), first, StepDetail::None),
        "Skill" => step(format!("Used the skill {args}"), first, StepDetail::None),
        x if x.starts_with("ui.") => step(format!("Used the window ({}){in_app}", x.trim_start_matches("ui.")), x, StepDetail::None),
        other => {
            // An MCP tool: `mcp__figcraft__get_node` → `get_node`.
            let tool = other.rsplit("__").next().unwrap_or(other);
            step(format!("Used {}{in_app}", tool.replace('_', " ")), tool, code(args))
        }
    }
}

/// What the end of the timeline says, with its icon and colour.
fn end_node(task: &TaskSummary) -> (Icon, Color32, String) {
    let t = TOKENS;
    let after = duration(task).map(|d| format!(" after {d}")).unwrap_or_default();
    match task.state {
        TaskState::Done => (Icon::CheckCircle, t.ok, format!("Done{after}")),
        TaskState::Failed => (Icon::XCircle, t.danger, format!("Failed{after}")),
        TaskState::Cancelled => (Icon::SlashCircle, t.faint, format!("Cancelled{after}")),
        TaskState::Limited => (Icon::Gauge, t.warn, "Waiting for the plan limit".into()),
        TaskState::WaitingApproval => (Icon::Alert, t.warn, "Waiting for your approval".into()),
        TaskState::Queued => (Icon::Clock, t.faint, "Waiting for its turn".into()),
        TaskState::Running => (Icon::Clock, t.info, format!("Working{}", duration(task).map(|d| format!(" · {d}")).unwrap_or_default())),
    }
}

/// The activity: a group per app, each a timeline of steps; an end node.
fn stream(ui: &mut egui::Ui, d: &TaskDetail) {
    let t = TOKENS;
    section(ui, "Activity");
    let groups = d.groups();
    if groups.is_empty() {
        ui.label(kit::text("The agent has not reported anything yet.", font::small(), t.muted));
        return;
    }
    let closed_id = egui::Id::new(("craftcrew-task-groups", d.id()));
    let mut closed: Vec<usize> = ui.data(|m| m.get_temp(closed_id)).unwrap_or_default();
    let last = groups.len() - 1;
    for (i, group) in groups.iter().enumerate() {
        let open = !closed.contains(&i);
        let name = group.app.map_or("Agent", |a| a.display_name());
        let title = format!("{name} · {} {}", group.lines.len(), if group.lines.len() == 1 { "step" } else { "steps" });
        // The group's header: a raised row; the first one also folds them all.
        let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 42.0), Sense::click());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &title));
        let painter = ui.painter();
        painter.rect_filled(rect, CornerRadius::same(10), if response.hovered() { t.raised } else { t.panel });
        painter.rect_stroke(rect, CornerRadius::same(10), Stroke::new(1.0, t.line), StrokeKind::Inside);
        let chevron = if open { Icon::ChevronDown } else { Icon::ChevronRight };
        icons::paint(painter, Rect::from_center_size(pos2(rect.left() + 22.0, rect.center().y), Vec2::splat(16.0)), chevron, t.muted, 1.6);
        let tile = Rect::from_center_size(pos2(rect.left() + 50.0, rect.center().y), Vec2::splat(20.0));
        match group.app {
            Some(app) => kit::paint_app_tile(painter, tile, app),
            None => icons::paint(painter, tile.shrink(2.0), Icon::Agent, t.muted, 1.6),
        }
        painter.text(pos2(tile.right() + 10.0, rect.center().y), Align2::LEFT_CENTER, &title, font::subheading(), t.text);
        let mut all_clicked = false;
        if i == 0 {
            let all_open = closed.is_empty();
            let label = if all_open { "Collapse all" } else { "Expand all" };
            let galley = painter.layout_no_wrap(label.to_owned(), font::body_strong(), t.accent_text);
            let link = Rect::from_min_size(pos2(rect.right() - 14.0 - galley.size().x, rect.center().y - galley.size().y / 2.0), galley.size());
            let r = ui.interact(link.expand(4.0), ui.id().with(("collapse-all", d.id())), Sense::click());
            r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
            ui.painter().galley(link.min, galley, if r.hovered() { t.accent } else { t.accent_text });
            if r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                all_clicked = true;
                closed = if all_open { (0..groups.len()).collect() } else { Vec::new() };
            }
        }
        if response.clicked() && !all_clicked {
            if open {
                closed.push(i);
            } else {
                closed.retain(|c| *c != i);
            }
        }
        if !closed.contains(&i) {
            ui.add_space(2.0);
            let own = group.app.map(|a| format!("→ {} ", a.as_str()));
            timeline(ui, d, i, &group.lines, own.as_deref(), (i == last).then(|| end_node(&d.info.summary)));
        } else if i == last && d.info.summary.state.is_terminal() {
            timeline(ui, d, i, &[], None, Some(end_node(&d.info.summary)));
        }
    }
    ui.data_mut(|m| m.insert_temp(closed_id, closed));
}

/// The steps of a group on a vertical line, each with its node; `end` closes the line.
fn timeline(ui: &mut egui::Ui, d: &TaskDetail, group: usize, lines: &[StreamLine], own: Option<&str>, end: Option<(Icon, Color32, String)>) {
    let t = TOKENS;
    let line_shape = ui.painter().add(Shape::Noop);
    let mut nodes: Vec<egui::Pos2> = Vec::new();
    let node = |ui: &mut egui::Ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(28.0, 22.0), Sense::hover());
        pos2(rect.left() + 12.0, rect.center().y)
    };
    for (k, line) in lines.iter().enumerate() {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let center = node(ui);
            nodes.push(center);
            let painter = ui.painter().clone();
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                match line {
                    StreamLine::Say(text) => {
                        painter.circle_filled(center, 5.0, t.bg);
                        painter.circle_stroke(center, 4.5, Stroke::new(1.5, t.faint));
                        ui.add(egui::Label::new(kit::text(text, font::body(), t.muted)).wrap());
                    }
                    StreamLine::Error(text) => {
                        // A wait (an approval, the plan limit) is a warning; the rest are errors.
                        let wait = text.starts_with("waiting for approval") || text.starts_with("plan limit");
                        let (color, icon) = if wait { (t.warn, Icon::Clock) } else { (t.danger, Icon::X) };
                        painter.circle_filled(center, 9.0, mix(color, t.bg, 0.25));
                        icons::paint(&painter, Rect::from_center_size(center, Vec2::splat(11.0)), icon, color, 2.2);
                        ui.add(egui::Label::new(kit::text(text, font::body(), color)).wrap());
                    }
                    StreamLine::Tool(raw) => {
                        let raw = own.map_or_else(|| raw.clone(), |own| raw.replacen(own, "→ ", 1));
                        painter.circle_filled(center, 9.0, mix(t.ok, t.bg, 0.85));
                        icons::paint(&painter, Rect::from_center_size(center, Vec2::splat(11.0)), Icon::Check, t.bg, 2.4);
                        let step = plain_step(&raw);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            ui.add(egui::Label::new(kit::text(&step.title, font::body(), t.text)).wrap())
                                .on_hover_text(raw.trim_start_matches('→').trim());
                            tag(ui, &step.tag);
                        });
                        match &step.detail {
                            StepDetail::None => {}
                            StepDetail::Code(code) => code_block(ui, egui::Id::new(("craftcrew-step-code", d.id(), group, k)), code),
                            StepDetail::File(path) => file_ref(ui, path),
                        }
                    }
                }
            });
        });
        ui.add_space(4.0);
    }
    if let Some((icon, color, text)) = end {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let center = node(ui);
            nodes.push(center);
            ui.painter().circle_filled(center, 10.0, t.bg);
            icons::paint(ui.painter(), Rect::from_center_size(center, Vec2::splat(18.0)), icon, color, 1.7);
            ui.label(kit::text(text, font::body(), t.muted));
        });
    }
    if let (Some(first), Some(last)) = (nodes.first(), nodes.last())
        && nodes.len() > 1
    {
        ui.painter().set(line_shape, Shape::line_segment([*first, pos2(first.x, last.y)], Stroke::new(2.0, t.line_strong)));
    }
}

/// A tool's name as a small mono tag.
fn tag(ui: &mut egui::Ui, text: &str) {
    let t = TOKENS;
    Frame::NONE.fill(t.raised).stroke(Stroke::new(1.0, t.line)).corner_radius(CornerRadius::same(5)).inner_margin(Margin::symmetric(6, 1)).show(
        ui,
        |ui| {
            ui.label(kit::text(text, FontId::new(11.0, egui::FontFamily::Monospace), t.muted));
        },
    );
}

/// A command in a dark box, folded to two lines; a link shows all of it.
fn code_block(ui: &mut egui::Ui, id: egui::Id, code: &str) {
    let t = TOKENS;
    let mut full: bool = ui.data(|m| m.get_temp(id)).unwrap_or(false);
    let lines: Vec<&str> = code.lines().collect();
    let long = lines.len() > 2 || code.chars().count() > 160;
    let shown = if full || !long {
        code.to_owned()
    } else {
        let two: String = lines.iter().take(2).copied().collect::<Vec<_>>().join("\n");
        if two.chars().count() > 160 { format!("{}…", two.chars().take(159).collect::<String>()) } else { format!("{two}…") }
    };
    Frame::NONE
        .fill(t.bg)
        .stroke(Stroke::new(1.0, t.line_strong))
        .corner_radius(CornerRadius::same(RADIUS))
        .inner_margin(Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add(egui::Label::new(kit::text(shown, font::mono(), t.muted)).wrap());
        });
    if long {
        let label = if full { "Show less" } else { "Show the full command" };
        if ui
            .add(egui::Label::new(kit::text(label, font::small_strong(), t.accent_text)).sense(Sense::click()))
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
        {
            full = !full;
            ui.data_mut(|m| m.insert_temp(id, full));
        }
    }
}

/// A file a step read or wrote: its tile and its path, quiet.
fn file_ref(ui: &mut egui::Ui, path: &str) {
    let t = TOKENS;
    if path.is_empty() {
        return;
    }
    Frame::NONE.fill(t.raised).stroke(Stroke::new(1.0, t.line)).corner_radius(CornerRadius::same(RADIUS)).inner_margin(Margin::symmetric(8, 4)).show(
        ui,
        |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                kit::file_tile(ui, path, false, 18.0);
                ui.label(kit::text(kit::middle_truncate(path, 56), font::mono(), t.muted)).on_hover_text(path);
            });
        },
    );
}

/// The part of `size` an image of `image` covers, centred (`cover` in CSS).
fn cover_uv(image: Vec2, area: Vec2) -> Rect {
    if image.x <= 0.0 || image.y <= 0.0 || area.x <= 0.0 || area.y <= 0.0 {
        return Rect::from_min_max(egui::Pos2::ZERO, pos2(1.0, 1.0));
    }
    let (have, wanted) = (image.x / image.y, area.x / area.y);
    let (w, h) = if have > wanted { (wanted / have, 1.0) } else { (1.0, have / wanted) };
    Rect::from_center_size(pos2(0.5, 0.5), Vec2::new(w, h))
}

/// Beside the task: its screenshots, the folders it was given and the files of its folder.
fn side(ui: &mut egui::Ui, state: &mut UiState, d: &TaskDetail, thumbs: &mut Thumbnails, actions: &mut Vec<Action>) {
    let t = TOKENS;
    ui.spacing_mut().item_spacing.y = 8.0;
    section(ui, &format!("Screenshots · {}", d.shots.len()));
    if d.shots.is_empty() {
        ui.label(kit::text("No screenshots yet.", font::small(), t.faint));
    }
    let w = ((ui.available_width() - 10.0) / 2.0).floor().max(60.0);
    let size = vec2(w, (w * 0.66).round());
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(10.0);
        for path in &d.shots {
            let (rect, response) = ui.allocate_exact_size(size, Sense::click());
            let name = std::path::Path::new(path).file_name().and_then(|n| n.to_str()).unwrap_or(path).to_owned();
            response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &name));
            ui.painter().rect_filled(rect, CornerRadius::same(RADIUS), t.raised);
            match thumbs.get(ui.ctx(), path) {
                Some(texture) => {
                    let inner = rect.shrink(1.0);
                    let uv = cover_uv(texture.size_vec2(), inner.size());
                    egui::Image::new((texture.id(), inner.size())).uv(uv).corner_radius(CornerRadius::same(RADIUS - 1)).paint_at(ui, inner);
                }
                None => crate::thumbs::paint_placeholder(ui.painter(), rect, thumbs.failed(path)),
            }
            ui.painter().rect_stroke(
                rect,
                CornerRadius::same(RADIUS),
                Stroke::new(1.0, if response.hovered() { t.accent } else { t.line_strong }),
                StrokeKind::Inside,
            );
            if response.on_hover_text(format!("{name} — click to enlarge")).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                state.zoom = Some(path.clone());
            }
        }
    });
    ui.add_space(8.0);
    if !d.info.folders.is_empty() {
        section(ui, &format!("Material · {}", d.info.folders.len()));
        for folder in &d.info.folders {
            ui.horizontal(|ui| {
                kit::file_tile(ui, folder, true, 22.0);
                ui.add(egui::Label::new(kit::text(kit::short_name(folder), font::body(), t.text)).truncate()).on_hover_text(folder);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.add(kit::IconButton::new(Icon::Reveal, crate::platform::in_file_manager("Open the folder")).size(24.0)).clicked() {
                        actions.push(Action::OpenFolder(folder.clone()));
                    }
                });
            });
        }
        ui.add_space(8.0);
    }
    section(ui, &format!("Files · {}", d.files.len() + d.files_more));
    if d.files.is_empty() {
        let none = if d.scanning || d.stale { "Reading the folder…" } else { "The agent has not made any files yet." };
        ui.label(kit::text(none, font::small(), t.faint));
    }
    let more_id = egui::Id::new(("craftcrew-task-files-all", d.id()));
    let all: bool = ui.data(|m| m.get_temp(more_id)).unwrap_or(false);
    let shown = d.files.len().min(if all { FILES_ALL } else { FILES_SHOWN });
    ui.spacing_mut().item_spacing.y = 2.0;
    for f in d.files.iter().take(shown) {
        ui.horizontal(|ui| {
            ui.set_min_height(30.0);
            ui.spacing_mut().item_spacing.x = 8.0;
            // A picture is its thumbnail (a click enlarges it); any other file a tile by type.
            if f.is_picture() {
                let (tile, r) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::click());
                r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("Enlarge {}", f.name)));
                crate::sessions_screen::paint_preview(ui, thumbs, &f.path, FILE_PIXELS, tile, r.hovered(), true);
                if r.on_hover_text("Click to enlarge").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    state.zoom = Some(f.path.clone());
                }
            } else if f.kind == crate::files::FileKind::Video {
                crate::media::video_tile(ui, state, thumbs, f, 26.0, actions);
            } else if f.kind == crate::files::FileKind::Audio {
                crate::media::sound_button(ui, state, f, 26.0, actions);
            } else {
                let (tile, _) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::hover());
                kit::paint_file_tile(ui.painter(), tile.shrink(2.0), &f.name, false);
            }
            let hovered = ui.rect_contains_pointer(Rect::from_min_size(ui.min_rect().min, vec2(ui.available_width() + 34.0, 30.0)));
            let right = if hovered {
                64.0
            } else if f.kind.is_media() && !f.is_picture() {
                100.0
            } else {
                52.0
            };
            let chars = (((ui.available_width() - right) / 7.0) as usize).max(8);
            ui.label(kit::text(kit::middle_truncate(&f.rel(), chars), font::body(), t.text)).on_hover_text(&f.path);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                if hovered {
                    if ui.add(kit::IconButton::new(Icon::Reveal, crate::platform::in_file_manager("Show")).size(24.0)).clicked() {
                        actions.push(Action::Reveal(f.path.clone()));
                    }
                    if ui
                        .add(kit::IconButton::new(Icon::Swap, "Transfer to…").size(24.0))
                        .on_hover_text("Opens Transfer with this file: place it into or open it in another app.")
                        .clicked()
                    {
                        crate::transfer_screen::open_with_file(state, &f.path);
                    }
                } else {
                    // A video's and a sound's length before its size.
                    let size = match crate::media::length_of(state, f) {
                        Some(length) => format!("{length} · {}", size_text(f.size)),
                        None => size_text(f.size),
                    };
                    ui.label(kit::text(size, font::small(), t.faint));
                }
            });
        });
    }
    ui.spacing_mut().item_spacing.y = 8.0;
    if d.files.len() > FILES_SHOWN {
        let label = if all { "Show fewer files".to_owned() } else { format!("+ {} more files", d.files.len() + d.files_more - FILES_SHOWN) };
        if ui
            .add(egui::Label::new(kit::text(label, font::small_strong(), t.accent_text)).sense(Sense::click()))
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
        {
            ui.data_mut(|m| m.insert_temp(more_id, !all));
        }
    }
    ui.add_space(4.0);
    if ui
        .add(Button::secondary(crate::platform::in_file_manager("Open")).icon(Icon::Folder).width(ui.available_width()))
        .on_hover_text(d.info.workdir.clone())
        .clicked()
    {
        actions.push(Action::OpenFolder(d.info.workdir.clone()));
    }
}

fn continue_row(ui: &mut egui::Ui, d: &mut TaskDetail, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let task = &d.info.summary;
    if !task.state.is_terminal() {
        return;
    }
    ui.add_space(4.0);
    section(ui, "Continue");
    if d.info.session_id.is_none() {
        ui.label(kit::text("The task has no agent session, so it cannot be continued.", font::small(), t.muted));
        return;
    }
    ui.horizontal(|ui| {
        let ready = !d.continue_text.trim().is_empty();
        let mut enter = false;
        Frame::NONE
            .fill(t.raised)
            .stroke(Stroke::new(1.0, t.line_strong))
            .corner_radius(CornerRadius::same(RADIUS))
            .inner_margin(Margin::symmetric(10, 0))
            .show(ui, |ui| {
                ui.set_height(32.0);
                ui.horizontal_centered(|ui| {
                    let field = egui::TextEdit::singleline(&mut d.continue_text)
                        .id_salt(("continue", task.id.as_str()))
                        .hint_text(kit::text("What next? The agent continues the same session in the same folder.", font::body(), t.faint))
                        .frame(Frame::NONE)
                        .font(font::body())
                        .desired_width(ui.available_width() - 130.0);
                    let response = ui.add(field);
                    enter = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                });
            });
        if (ui.add_enabled(ready, Button::primary("Continue").icon(Icon::Send)).clicked() || (enter && ready)) && ready {
            actions.push(Action::Continue(task.id.clone(), d.continue_text.trim().to_owned()));
            d.continue_text.clear();
        }
    });
}

/// A screenshot shown large; a click or Esc closes it.
pub(crate) fn zoom(ctx: &egui::Context, state: &mut UiState, thumbs: &mut Thumbnails) {
    let Some(path) = state.zoom.clone() else { return };
    let screen = ctx.content_rect();
    let response = egui::Modal::new(egui::Id::new("craftcrew-zoom"))
        .frame(
            Frame::NONE
                .fill(TOKENS.panel)
                .stroke(Stroke::new(1.0, TOKENS.line_strong))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(Margin::same(8)),
        )
        .show(ctx, |ui| {
            let max = screen.size() * 0.85;
            match thumbs.get_sized(ctx, &path, ZOOM_WIDTH) {
                Some(texture) => {
                    let size = texture.size_vec2();
                    let scale = (max.x / size.x).min(max.y / size.y).min(1.0);
                    ui.add(egui::Image::new((texture.id(), size * scale)).corner_radius(CornerRadius::same(8)).sense(Sense::click()))
                        .on_hover_text(path.clone())
                        .clicked()
                }
                None => {
                    let text = if thumbs.failed_sized(&path, ZOOM_WIDTH) { "Could not read the picture." } else { "Loading the picture…" };
                    ui.label(RichText::new(text).color(TOKENS.muted));
                    ui.label(RichText::new(path.as_str()).font(font::small()).color(TOKENS.faint));
                    ui.add(Button::secondary("Close")).clicked()
                }
            }
        });
    if response.inner || response.should_close() {
        state.zoom = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// A question about a command waiting for review offers "Allow always for this command";
    /// others do not.
    #[test]
    fn an_approval_of_a_command_not_reviewed_can_allow_it_for_good() {
        use egui_kittest::kittest::Queryable as _;
        let approval = |reason: &str| -> ApprovalInfo {
            serde_json::from_value(json!({"id": 3, "task_id": "t1", "app": "vectorcraft", "action": "variable.loadLibrary", "params": {},
                "reason": reason, "created_at": 0, "decision": null, "decided_at": null}))
            .unwrap()
        };
        for (reason, offered) in [
            ("VectorCraft wants to use `variable.loadLibrary`, new in 0.16.0 and not reviewed yet", true),
            ("close the document without saving (`file.close`)", false),
        ] {
            let a = approval(reason);
            let actions = std::cell::RefCell::new(Vec::new());
            // The fonts are bound from the frame after `theme::apply`.
            let themed = std::cell::Cell::new(false);
            let mut h = egui_kittest::Harness::new_ui(|ui| {
                if themed.replace(true) {
                    approval_card(ui, &a, &mut actions.borrow_mut());
                } else {
                    crate::theme::apply(ui.ctx());
                }
            });
            h.run();
            let button = h.query_by_label("Allow always for this command");
            assert_eq!(button.is_some(), offered, "{reason}");
            if let Some(button) = button {
                button.click();
                h.run();
                drop(h);
                assert_eq!(actions.into_inner(), [Action::DecideAlwaysCommand(3)]);
            }
        }
    }

    fn info(state: &str, kind: &str, usage: serde_json::Value) -> TaskInfo {
        serde_json::from_value(json!({
            "id": "t1", "kind": kind, "state": state, "apps": ["vectorcraft"], "agent": "claude", "permission": "standard",
            "title": "x", "created_at": 0, "started_at": 1_000, "finished_at": 66_000,
            "batch_id": null, "prompt": "x", "permission_source": null, "session_id": null, "workdir": "/w",
            "final_text": null, "error": null, "usage": usage, "model": null, "max_turns": null
        }))
        .unwrap()
    }

    #[test]
    fn what_a_task_took() {
        let usage = json!({"input_tokens": 48_210, "output_tokens": 3_904, "turns": 14});
        assert_eq!(
            spent_text(&info("done", "agent", usage.clone())).as_deref(),
            Some("Took 1 min 05 s · 52,114 tokens (48,210 in, 3,904 out) · 14 turns")
        );
        assert_eq!(spent_text(&info("failed", "agent", json!(null))).as_deref(), Some("Took 1 min 05 s · tokens not reported"));
        assert_eq!(
            spent_text(&info("done", "agent", json!({"output_tokens": 10, "turns": 1}))).as_deref(),
            Some("Took 1 min 05 s · 10 tokens out · 1 turn")
        );
        // A transfer has no agent, so no tokens; a task still running or waiting for its limit shows nothing yet.
        assert_eq!(spent_text(&info("done", "transfer", json!(null))).as_deref(), Some("Took 1 min 05 s"));
        assert_eq!(spent_text(&info("running", "agent", usage.clone())), None);
        assert_eq!(spent_text(&info("limited", "agent", usage)), None);
    }

    #[test]
    fn the_context_and_the_cache() {
        let claude = json!({"input_tokens": 1_250_000, "output_tokens": 3_904, "turns": 14,
            "cache_read_tokens": 1_190_000, "cache_write_tokens": 55_000, "context_tokens": 281_400});
        assert_eq!(context_text(&info("done", "agent", claude)).as_deref(), Some("context 281K · cache 95%"));
        // Codex: the cache, but no context.
        let codex = json!({"input_tokens": 14_259, "output_tokens": 5, "turns": 1, "cache_read_tokens": 12_288, "cache_write_tokens": 0});
        assert_eq!(context_text(&info("done", "agent", codex)).as_deref(), Some("cache 86%"));
        // Stored before these were kept, or not reported: nothing.
        assert_eq!(context_text(&info("done", "agent", json!({"input_tokens": 48_210, "output_tokens": 3_904, "turns": 14}))), None);
        assert_eq!(context_text(&info("done", "agent", json!(null))), None);
        assert_eq!(context_text(&info("done", "agent", json!({"input_tokens": 0, "cache_read_tokens": 0}))), None);
    }

    #[test]
    fn token_counts_at_a_glance() {
        let all: Vec<String> =
            [0, 950, 999, 1_000, 2_449, 9_949, 9_950, 46_000, 281_400, 999_499, 999_500, 1_200_000, 9_949_999, 12_345_678, u64::MAX]
                .into_iter()
                .map(short_tokens)
                .collect();
        assert_eq!(all, ["0", "950", "999", "1K", "2.4K", "9.9K", "10K", "46K", "281K", "999K", "1M", "1.2M", "9.9M", "12M", "18446744073709M"]);
    }
}
