//! The Tasks screen: the list of tasks, and the open one. Its header (apps, agent, the mode
//! badge — dangerous always red —, state, duration), the approvals waiting (Approve / Deny /
//! Always for this task), the stream grouped by app (collapsible), the screenshots (larger on a
//! click), the files of its folder (shown in Finder), the final text as markdown, what it took
//! (time, tokens, turns; the context and the cache when the agent said) once it ended, and
//! "Continue" / "Cancel".

use craftcrew_proto::ipc::{ApprovalInfo, TaskInfo, TaskSummary, TaskUsage};
use craftcrew_proto::{AgentKind, ApprovalDecision, PermissionMode, TaskKind, TaskState};
use egui::{Align, Align2, Color32, CornerRadius, FontId, Frame, Layout, Margin, RichText, Sense, Stroke, Vec2};
use egui_commonmark::{CommonMarkCache, CommonMarkViewer};

use crate::shell::Action;
use crate::state::{StreamLine, UiState, agent_name};
use crate::task_detail::{TaskDetail, duration_text, size_text};
use crate::theme::{RADIUS, TOKENS};
use crate::thumbs::Thumbnails;

const LIST_WIDTH: f32 = 270.0;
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
    let quiet = |text: String| RichText::new(text).size(11.5).color(TOKENS.muted);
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
        TaskState::Running | TaskState::Queued => t.ok,
        TaskState::WaitingApproval | TaskState::Limited => t.warn,
        TaskState::Failed => t.danger,
        TaskState::Done | TaskState::Cancelled => t.muted,
    }
}

pub(crate) fn pill(ui: &mut egui::Ui, text: &str, color: Color32, fill: bool) -> egui::Response {
    let border = if color == TOKENS.muted { TOKENS.line } else { color.gamma_multiply(0.5) };
    Frame::NONE
        .fill(if fill { color.gamma_multiply(0.15) } else { Color32::TRANSPARENT })
        .stroke(Stroke::new(1.0, border))
        .corner_radius(CornerRadius::same(255))
        .inner_margin(Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(11.5).color(color));
        })
        .response
}

pub(crate) fn agent_color(agent: AgentKind) -> Color32 {
    match agent {
        AgentKind::Claude => TOKENS.claude,
        AgentKind::Codex => TOKENS.codex,
        AgentKind::Gemini => TOKENS.gemini,
    }
}

/// The mode badge: dangerous is red, filled and always shown.
pub fn mode_badge(ui: &mut egui::Ui, mode: PermissionMode) -> egui::Response {
    if mode.is_dangerous() {
        pill(ui, mode.label(), TOKENS.danger, true).on_hover_text(crate::permission_select::DANGEROUS_TOOLTIP)
    } else {
        pill(ui, mode.label(), TOKENS.muted, false).on_hover_text(mode.description())
    }
}

pub(crate) fn first_line(text: &str, max: usize) -> String {
    let line = text.lines().next().unwrap_or_default();
    if line.chars().count() > max { format!("{}…", line.chars().take(max).collect::<String>()) } else { line.to_owned() }
}

pub fn show(ui: &mut egui::Ui, state: &mut UiState, thumbs: &mut Thumbnails, markdown: &mut CommonMarkCache, actions: &mut Vec<Action>) {
    // No task open: the history (filters, table, today's numbers).
    if state.open_task.is_none() {
        crate::history_view::show(ui, state);
        return;
    }
    ui.horizontal(|ui| {
        if ui.button("All tasks").on_hover_text("Back to the history with filters").clicked() {
            state.open_task = None;
            state.history.dirty = true;
        }
        ui.label(RichText::new("Tasks").heading().strong());
    });
    ui.add_space(8.0);
    egui::Panel::left("craftcrew-task-list")
        .exact_size(LIST_WIDTH)
        .resizable(false)
        .frame(Frame::NONE.inner_margin(Margin { left: 0, right: 12, top: 0, bottom: 0 }))
        .show(ui, |ui| list(ui, state));
    egui::CentralPanel::default().frame(Frame::NONE.inner_margin(Margin { left: 16, right: 0, top: 0, bottom: 0 })).show(ui, |ui| {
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
    if state.tasks.is_empty() {
        ui.label(RichText::new("No tasks yet. Write a prompt in the bar below.").size(12.0).color(t.muted));
        return;
    }
    egui::ScrollArea::vertical().id_salt("task-list").auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        let mut open = None;
        for task in &state.tasks {
            let selected = state.open_task.as_deref() == Some(task.id.as_str());
            let title = first_line(&task.title, 34);
            let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 46.0), Sense::click());
            response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, &title));
            let painter = ui.painter();
            if selected || response.hovered() {
                painter.rect_filled(rect, CornerRadius::same(RADIUS), if selected { t.raised } else { t.panel });
            }
            // On the right: the state's dot and, on the title's line, the dangerous mode's badge; the
            // texts end before them ("…" when cut).
            let dot = rect.right_center() - Vec2::new(12.0, 0.0);
            painter.circle_filled(dot, 3.5, state_color(task.state));
            let left = rect.left() + 10.0;
            let title_top = rect.top() + 7.0;
            let badge = if task.permission.is_dangerous() {
                crate::danger_badge::paint(painter, egui::pos2(dot.x - 10.0, title_top + 8.0)) + 6.0
            } else {
                0.0
            };
            let title_width = (dot.x - 10.0 - badge - left).max(20.0);
            let title_text = one_line(painter, &title, FontId::proportional(13.0), t.text, title_width);
            painter.galley(egui::pos2(left, title_top), title_text, t.text);
            let apps: Vec<&str> = task.apps.iter().map(|a| a.display_name()).collect();
            let sub = format!("{} · {} · {}", apps.join(" + "), task.agent.map_or("—", agent_name), task.state.label());
            let sub_text = one_line(painter, &sub, FontId::proportional(11.0), t.muted, (dot.x - 10.0 - left).max(20.0));
            painter.galley(egui::pos2(left, rect.bottom() - 7.0 - sub_text.size().y), sub_text, t.muted);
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

fn detail_view(
    ui: &mut egui::Ui,
    state: &mut UiState,
    d: &mut TaskDetail,
    thumbs: &mut Thumbnails,
    markdown: &mut CommonMarkCache,
    actions: &mut Vec<Action>,
) {
    let t = TOKENS;
    let task = d.info.summary.clone();
    if !task.state.is_terminal() {
        // The duration goes on.
        ui.ctx().request_repaint_after(std::time::Duration::from_secs(1));
    }
    egui::ScrollArea::vertical().id_salt("task-detail").auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 10.0;
        // Header.
        ui.add(egui::Label::new(RichText::new(first_line(&d.info.prompt, 120)).size(15.0).strong()).truncate()).on_hover_text(d.info.prompt.clone());
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if let Some(agent) = task.agent {
                Frame::NONE
                    .fill(agent_color(agent).gamma_multiply(0.15))
                    .corner_radius(CornerRadius::same(4))
                    .inner_margin(Margin::symmetric(7, 1))
                    .show(ui, |ui| {
                        let label = crate::state::agent_label(agent, d.info.model.as_deref(), d.info.effort.as_deref());
                        ui.label(RichText::new(label).size(12.0).strong().color(agent_color(agent)));
                    });
            }
            mode_badge(ui, task.permission);
            if task.permission.is_dangerous() {
                crate::danger_badge::danger_badge(ui, None);
            }
            for app in &task.apps {
                pill(ui, app.display_name(), t.text, false);
            }
            pill(ui, task.state.label(), state_color(task.state), false);
            if let Some(time) = duration(&task) {
                ui.label(RichText::new(time).size(12.0).color(t.muted));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if !task.state.is_terminal()
                    && ui
                        .add(egui::Button::new(RichText::new("Cancel").color(t.danger)).stroke(Stroke::new(1.0, t.danger.gamma_multiply(0.55))))
                        .on_hover_text("Stops the agent (Ctrl+C, then SIGTERM).")
                        .clicked()
                {
                    actions.push(Action::Cancel(task.id.clone()));
                }
            });
        });
        ui.label(RichText::new(format!("{} · {}", task.id, d.info.workdir)).size(11.0).color(t.muted));
        if let Some((ok, text)) = &d.message {
            ui.label(RichText::new(text).size(12.0).color(if *ok { t.ok } else { t.danger }));
        }
        for approval in &d.approvals {
            approval_card(ui, approval, actions);
        }
        // The stream, and beside it the screenshots and files.
        let wide = ui.available_width() > 760.0;
        let side_width = if wide { 300.0 } else { ui.available_width() };
        if wide {
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(Vec2::new(ui.available_width() - side_width - 16.0, 0.0), Layout::top_down(Align::Min), |ui| {
                    stream(ui, d);
                });
                ui.add_space(8.0);
                ui.allocate_ui_with_layout(Vec2::new(side_width, 0.0), Layout::top_down(Align::Min), |ui| {
                    shots_and_files(ui, state, d, thumbs, actions);
                });
            });
        } else {
            stream(ui, d);
            shots_and_files(ui, state, d, thumbs, actions);
        }
        // The end.
        if let Some(text) = &d.info.final_text {
            section(ui, "Final text");
            Frame::NONE.fill(t.panel).stroke(Stroke::new(1.0, t.line)).corner_radius(CornerRadius::same(8)).inner_margin(Margin::same(12)).show(
                ui,
                |ui| {
                    ui.set_width(ui.available_width());
                    CommonMarkViewer::new().show(ui, markdown, text);
                },
            );
        }
        if let Some(error) = &d.info.error
            && task.state != TaskState::Done
        {
            ui.label(RichText::new(format!("Error: {error}")).color(t.danger));
        }
        spent(ui, &d.info);
        continue_row(ui, d, actions);
    });
}

pub(crate) fn section(ui: &mut egui::Ui, title: &str) {
    ui.label(RichText::new(title.to_uppercase()).size(11.0).color(TOKENS.muted));
}

pub(crate) fn approval_card(ui: &mut egui::Ui, a: &ApprovalInfo, actions: &mut Vec<Action>) {
    let t = TOKENS;
    Frame::NONE
        .fill(t.warn.gamma_multiply(0.08))
        .stroke(Stroke::new(1.0, t.warn.gamma_multiply(0.6)))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 6.0;
            ui.label(RichText::new(format!("{} wants: {}", a.app.display_name(), a.action)).strong().color(t.warn));
            if let Some(reason) = &a.reason {
                ui.label(reason);
            }
            if !a.params.is_null() && a.params != serde_json::json!({}) {
                let params = serde_json::to_string_pretty(&a.params).unwrap_or_default();
                Frame::NONE.fill(t.bg).corner_radius(CornerRadius::same(RADIUS)).inner_margin(Margin::symmetric(8, 6)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(params).font(FontId::monospace(11.5)).color(t.muted));
                });
            }
            ui.horizontal(|ui| {
                let primary =
                    egui::Button::new(RichText::new("Approve").strong().color(t.on_accent)).fill(t.accent).corner_radius(CornerRadius::same(7));
                if ui.add(primary).clicked() {
                    actions.push(Action::Decide(a.id, ApprovalDecision::Approved));
                }
                if ui.add(egui::Button::new("Deny").corner_radius(CornerRadius::same(7))).clicked() {
                    actions.push(Action::Decide(a.id, ApprovalDecision::Denied));
                }
                let always = ui.add(egui::Button::new("Always for this task").corner_radius(CornerRadius::same(7))).on_hover_text(format!(
                    "Allows \"{}\" in {} until this task ends, without asking.",
                    a.action,
                    a.app.display_name()
                ));
                if always.clicked() {
                    actions.push(Action::Decide(a.id, ApprovalDecision::Always));
                }
            });
        });
}

fn stream(ui: &mut egui::Ui, d: &TaskDetail) {
    let t = TOKENS;
    section(ui, "Activity");
    let groups = d.groups();
    if groups.is_empty() {
        ui.label(RichText::new("The agent has not reported anything yet.").size(12.0).color(t.muted));
        return;
    }
    for (i, group) in groups.iter().enumerate() {
        let name = group.app.map_or("Agent", |a| a.display_name());
        let title = RichText::new(format!("{name} · {} {}", group.lines.len(), if group.lines.len() == 1 { "step" } else { "steps" }))
            .strong()
            .color(if group.app.is_some() { t.accent } else { t.text });
        egui::CollapsingHeader::new(title).id_salt(("group", d.id(), i)).default_open(true).show(ui, |ui| {
            Frame::NONE.fill(t.bg).corner_radius(CornerRadius::same(RADIUS)).inner_margin(Margin::symmetric(10, 8)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 3.0;
                // The group says the app; its tool lines need not.
                let own = group.app.map(|a| format!("→ {} ", a.as_str()));
                for line in &group.lines {
                    let text = match line {
                        StreamLine::Say(s) => RichText::new(s).size(12.5).color(t.text),
                        StreamLine::Tool(s) => {
                            let s = own.as_deref().map_or_else(|| s.clone(), |own| s.replacen(own, "→ ", 1));
                            RichText::new(s).font(FontId::monospace(11.5)).color(t.muted)
                        }
                        StreamLine::Error(s) => RichText::new(s).size(12.0).color(t.danger),
                    };
                    ui.add(egui::Label::new(text).wrap());
                }
            });
        });
    }
}

fn shots_and_files(ui: &mut egui::Ui, state: &mut UiState, d: &TaskDetail, thumbs: &mut Thumbnails, actions: &mut Vec<Action>) {
    let t = TOKENS;
    section(ui, &format!("Screenshots ({})", d.shots.len()));
    if d.shots.is_empty() {
        ui.label(RichText::new("No screenshots.").size(12.0).color(t.muted));
    }
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(8.0);
        for path in &d.shots {
            let (rect, response) = ui.allocate_exact_size(SHOT_SIZE, Sense::click());
            let name = std::path::Path::new(path).file_name().and_then(|n| n.to_str()).unwrap_or(path).to_owned();
            response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &name));
            ui.painter().rect(
                rect,
                CornerRadius::same(RADIUS),
                t.bg,
                Stroke::new(1.0, if response.hovered() { t.accent } else { t.line }),
                egui::StrokeKind::Inside,
            );
            match thumbs.get(ui.ctx(), path) {
                Some(texture) => {
                    let inner = rect.shrink(1.0);
                    let uv = crate::apps_screen::cover_uv(texture.size_vec2(), inner.size());
                    egui::Image::new((texture.id(), inner.size())).uv(uv).corner_radius(CornerRadius::same(RADIUS - 1)).paint_at(ui, inner);
                }
                None => {
                    ui.painter().text(rect.center(), Align2::CENTER_CENTER, "…", FontId::proportional(12.0), t.muted);
                }
            }
            if response.on_hover_text(format!("{name} — click to enlarge")).clicked() {
                state.zoom = Some(path.clone());
            }
        }
    });
    ui.add_space(4.0);
    if !d.info.folders.is_empty() {
        section(ui, &format!("Material ({})", d.info.folders.len()));
        for folder in &d.info.folders {
            ui.horizontal(|ui| {
                ui.label(RichText::new(folder).font(FontId::monospace(12.0)));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.small_button("Open").on_hover_text("Opens the folder in Finder.").clicked() {
                        actions.push(Action::OpenFolder(folder.clone()));
                    }
                });
            });
        }
        ui.add_space(4.0);
    }
    section(ui, &format!("Files ({})", d.files.len()));
    if d.files.is_empty() {
        ui.label(RichText::new("The agent has not made any files yet.").size(12.0).color(t.muted));
    }
    for f in &d.files {
        ui.horizontal(|ui| {
            let name = if f.dir { format!("{}/", f.name) } else { f.name.clone() };
            ui.label(RichText::new(name).font(FontId::monospace(12.0)));
            if !f.dir {
                ui.label(RichText::new(size_text(f.size)).size(11.0).color(t.muted));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.small_button("Show").on_hover_text("Shows the file in Finder.").clicked() {
                    actions.push(Action::Reveal(f.path.clone()));
                }
                if !f.dir
                    && ui
                        .small_button("Transfer to…")
                        .on_hover_text("Opens Transfer with this file: place it into or open it in another app.")
                        .clicked()
                {
                    crate::transfer_screen::open_with_file(state, &f.path);
                }
            });
        });
    }
    if ui.button("Open in Finder").on_hover_text(d.info.workdir.clone()).clicked() {
        actions.push(Action::OpenFolder(d.info.workdir.clone()));
    }
}

fn continue_row(ui: &mut egui::Ui, d: &mut TaskDetail, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let task = &d.info.summary;
    if !task.state.is_terminal() {
        return;
    }
    section(ui, "Continue");
    if d.info.session_id.is_none() {
        ui.label(RichText::new("The task has no agent session, so it cannot be continued.").size(12.0).color(t.muted));
        return;
    }
    ui.horizontal(|ui| {
        let field = egui::TextEdit::singleline(&mut d.continue_text)
            .id_salt(("continue", task.id.as_str()))
            .hint_text("What next? The agent continues the same session in the same folder.")
            .desired_width(ui.available_width() - 110.0);
        let response = ui.add(field);
        let enter = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        let ready = !d.continue_text.trim().is_empty();
        let button = egui::Button::new(RichText::new("Continue").strong().color(t.on_accent)).fill(t.accent).corner_radius(CornerRadius::same(7));
        if (ui.add_enabled(ready, button).clicked() || (enter && ready)) && ready {
            actions.push(Action::Continue(task.id.clone(), d.continue_text.trim().to_owned()));
            d.continue_text.clear();
        }
    });
}

/// A screenshot shown large; a click or Esc closes it.
pub(crate) fn zoom(ctx: &egui::Context, state: &mut UiState, thumbs: &mut Thumbnails) {
    let Some(path) = state.zoom.clone() else { return };
    let screen = ctx.content_rect();
    let response =
        egui::Modal::new(egui::Id::new("craftcrew-zoom")).frame(Frame::NONE.fill(TOKENS.bg).inner_margin(Margin::same(8))).show(ctx, |ui| {
            let max = screen.size() * 0.85;
            match thumbs.get_sized(ctx, &path, ZOOM_WIDTH) {
                Some(texture) => {
                    let size = texture.size_vec2();
                    let scale = (max.x / size.x).min(max.y / size.y).min(1.0);
                    ui.add(egui::Image::new((texture.id(), size * scale)).sense(Sense::click())).on_hover_text(path.clone()).clicked()
                }
                None => {
                    let text = if thumbs.failed_sized(&path, ZOOM_WIDTH) { "Could not read the screenshot." } else { "Loading screenshot…" };
                    ui.label(RichText::new(text).color(TOKENS.muted));
                    ui.label(RichText::new(path.as_str()).size(11.0).color(TOKENS.muted));
                    ui.button("Close").clicked()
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
