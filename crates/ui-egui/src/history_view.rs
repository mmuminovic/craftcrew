//! The history on the Tasks screen: today's numbers (by agent and app, success, subscription
//! limits), filters (app, agent, state, mode, days), search in the prompts, a table of the tasks
//! (`egui_extras::TableBuilder`) and its pages. A row opens its task.
//!
//! What a task used is what the agent CLI reported: duration, turns, tokens. Never an amount of
//! money: on a subscription a task costs nothing of its own (Claude's `total_cost_usd` is not
//! kept or shown).

use craftcrew_proto::ipc::{HistoryRow, TaskStats};
use craftcrew_proto::{AgentKind, CraftApp, PermissionMode, TaskState};
use egui::{Align, CornerRadius, Frame, Layout, Margin, RichText, Stroke};
use egui_extras::{Column, TableBuilder};

use crate::state::{Period, UiState, agent_name};
use crate::theme::TOKENS;

/// `12,400` (thousands grouped with a comma).
pub fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// "12,400 / 830" (in / out), or "—" when the CLI did not say.
pub fn tokens(row: &HistoryRow) -> String {
    match row.usage.as_ref().map(|u| (u.input_tokens, u.output_tokens)) {
        Some((Some(i), Some(o))) => format!("{} / {}", grouped(i), grouped(o)),
        Some((Some(i), None)) => grouped(i),
        Some((None, Some(o))) => format!("— / {}", grouped(o)),
        _ => "—".into(),
    }
}

fn card(ui: &mut egui::Ui, title: &str, value: &str, sub: &str) {
    let t = TOKENS;
    Frame::NONE.fill(t.panel).stroke(Stroke::new(1.0, t.line)).corner_radius(CornerRadius::same(8)).inner_margin(Margin::symmetric(12, 8)).show(
        ui,
        |ui| {
            ui.vertical(|ui| {
                ui.set_min_width(130.0);
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(RichText::new(title).size(11.0).color(t.muted));
                ui.label(RichText::new(value).size(17.0).strong());
                if !sub.is_empty() {
                    ui.label(RichText::new(sub).size(11.0).color(t.muted));
                }
            });
        },
    );
}

/// Today's numbers.
fn summary(ui: &mut egui::Ui, stats: &TaskStats) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(10.0, 10.0);
        card(ui, "Today", &stats.total.to_string(), &format!("done {} · failed {} · running {}", stats.done, stats.failed, stats.active));
        let agents: Vec<String> = stats.by_agent.iter().map(|(a, n)| format!("{} {n}", agent_name(*a))).collect();
        let agents = if agents.is_empty() { "—".to_owned() } else { agents.join(" · ") };
        card(ui, "By agent", &agents, "");
        let apps: Vec<String> = stats.by_app.iter().take(3).map(|(a, n)| format!("{} {n}", a.display_name())).collect();
        let apps = if apps.is_empty() { "—".to_owned() } else { apps.join(" · ") };
        card(ui, "By app", &apps, "");
        let success = stats.success_percent().map_or_else(|| "—".to_owned(), |p| format!("{p} %"));
        card(ui, "Success", &success, "done out of finished");
        card(ui, "Plan limit", &format!("{}×", stats.limit_hits), "hit today");
    });
}

/// A choice among `options` (`None` for all) in a combo box; `true` when it changed.
fn choice<T: Copy + PartialEq>(ui: &mut egui::Ui, id: &str, all: &str, value: &mut Option<T>, options: &[(T, &str)]) -> bool {
    let before = *value;
    let shown = options.iter().find(|(v, _)| Some(*v) == *value).map_or(all, |(_, l)| *l);
    egui::ComboBox::from_id_salt(id).selected_text(shown).show_ui(ui, |ui| {
        ui.selectable_value(value, None, all);
        for (v, label) in options {
            ui.selectable_value(value, Some(*v), *label);
        }
    });
    *value != before
}

pub fn show(ui: &mut egui::Ui, state: &mut UiState) {
    let t = TOKENS;
    ui.label(RichText::new("Tasks").heading().strong());
    ui.add_space(8.0);
    if let Some(stats) = &state.history.stats {
        summary(ui, stats);
        ui.add_space(10.0);
    }
    // Filters.
    let h = &mut state.history;
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        let apps: Vec<(CraftApp, &str)> = CraftApp::ALL.iter().map(|a| (*a, a.display_name())).collect();
        changed |= choice(ui, "hist-app", "All apps", &mut h.app, &apps);
        changed |= choice(
            ui,
            "hist-agent",
            "All agents",
            &mut h.agent,
            &[(AgentKind::Claude, "Claude"), (AgentKind::Codex, "Codex"), (AgentKind::Gemini, "Gemini")],
        );
        let states: Vec<(TaskState, &str)> = TaskState::ALL.iter().map(|s| (*s, s.label())).collect();
        changed |= choice(ui, "hist-state", "All states", &mut h.state, &states);
        let modes: Vec<(PermissionMode, &str)> = PermissionMode::ALL.iter().map(|m| (*m, m.label())).collect();
        changed |= choice(ui, "hist-mode", "All modes", &mut h.permission, &modes);
        let periods = [
            (Period::All, "All", None),
            (Period::Today, "Today", None),
            (Period::Week, "7 days", None),
            (Period::Month, "30 days", None),
            (Period::Dates, "Dates", None),
        ];
        if let Some(p) = crate::prompt_bar::segmented(ui, &periods, h.period) {
            h.period = p;
            changed = true;
        }
        if h.period == Period::Dates {
            ui.label("from");
            let from = ui.add(egui::TextEdit::singleline(&mut h.from).hint_text("YYYY-MM-DD").desired_width(96.0));
            ui.label("to");
            let to = ui.add(egui::TextEdit::singleline(&mut h.to).hint_text("YYYY-MM-DD").desired_width(96.0));
            changed |= from.lost_focus() || to.lost_focus();
        }
    });
    ui.horizontal(|ui| {
        let search = ui.add(egui::TextEdit::singleline(&mut h.query).hint_text("Search prompts…").desired_width(320.0));
        if search.changed() {
            changed = true;
        }
        if !h.query.is_empty() && ui.small_button("Clear").clicked() {
            h.query.clear();
            changed = true;
        }
    });
    if changed {
        h.changed();
    }
    ui.add_space(8.0);
    let Some(page) = state.history.result.clone() else {
        ui.label(RichText::new("Loading tasks…").color(t.muted));
        return;
    };
    if page.tasks.is_empty() {
        ui.label(RichText::new("No task matches the filters.").color(t.muted));
        return;
    }
    let mut open = None;
    let height = (ui.available_height() - 40.0).max(120.0);
    TableBuilder::new(ui)
        .id_salt("craftcrew-history")
        .striped(true)
        .resizable(false)
        .max_scroll_height(height)
        .cell_layout(Layout::left_to_right(Align::Center))
        .column(Column::exact(86.0))
        .column(Column::remainder().at_least(220.0).clip(true))
        .column(Column::auto().at_least(90.0))
        .column(Column::exact(60.0))
        .column(Column::auto().at_least(100.0))
        .column(Column::auto().at_least(80.0))
        .column(Column::exact(80.0))
        .column(Column::exact(54.0))
        .column(Column::exact(110.0))
        .header(22.0, |mut header| {
            for title in ["Time", "Prompt", "Apps", "Agent", "Mode", "State", "Duration", "Turns", "Tokens (in / out)"] {
                header.col(|ui| {
                    ui.label(RichText::new(title).size(12.0).color(t.muted));
                });
            }
        })
        .body(|mut body| {
            for row in &page.tasks {
                let s = &row.summary;
                body.row(26.0, |mut r| {
                    r.col(|ui| {
                        ui.label(RichText::new(&row.when).size(12.0).color(t.muted));
                    });
                    r.col(|ui| {
                        let title: String = s.title.lines().next().unwrap_or_default().to_owned();
                        if ui.add(egui::Link::new(RichText::new(&title).color(t.text))).on_hover_text(format!("{} — open task", s.id)).clicked() {
                            open = Some(s.id.clone());
                        }
                    });
                    r.col(|ui| {
                        ui.label(s.apps.iter().map(|a| a.display_name()).collect::<Vec<_>>().join(", "));
                    });
                    r.col(|ui| {
                        ui.label(s.agent.map_or("—", agent_name));
                    });
                    r.col(|ui| {
                        if s.permission.is_dangerous() {
                            crate::danger_badge::danger_badge(ui, None);
                        } else {
                            ui.label(RichText::new(s.permission.label()).color(t.muted));
                        }
                    });
                    r.col(|ui| {
                        let color = match s.state {
                            TaskState::Done => t.ok,
                            TaskState::Failed => t.danger,
                            TaskState::Limited | TaskState::WaitingApproval => t.warn,
                            _ => t.muted,
                        };
                        ui.label(RichText::new(s.state.label()).color(color));
                    });
                    r.col(|ui| {
                        ui.label(crate::tasks_screen::duration(s).unwrap_or_else(|| "—".into()));
                    });
                    r.col(|ui| {
                        ui.label(row.usage.as_ref().and_then(|u| u.turns).map_or_else(|| "—".into(), |n| n.to_string()));
                    });
                    r.col(|ui| {
                        ui.label(tokens(row));
                    });
                });
            }
        });
    // Pages.
    let h = &mut state.history;
    let first = u64::from(h.page * h.page_size) + 1;
    let last = first + page.tasks.len() as u64 - 1;
    ui.horizontal(|ui| {
        ui.label(RichText::new(format!("{first}–{last} of {}", page.total)).color(t.muted));
        if ui.add_enabled(h.page > 0, egui::Button::new("Previous")).clicked() {
            h.page -= 1;
            h.dirty = true;
        }
        ui.label(RichText::new(format!("page {} / {}", h.page + 1, h.pages())).size(12.0).color(t.muted));
        if ui.add_enabled(h.page + 1 < h.pages(), egui::Button::new("Next")).clicked() {
            h.page += 1;
            h.dirty = true;
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new("Tokens and turns are as the CLI reports them; on a subscription a task has no cost of its own.")
                    .size(11.5)
                    .color(t.muted),
            );
        });
    });
    if let Some(id) = open {
        state.open_task = Some(id);
    }
}

#[cfg(test)]
mod tests {
    use craftcrew_proto::ipc::{TaskSummary, TaskUsage};
    use craftcrew_proto::{PermissionMode, TaskKind};

    use super::*;

    #[test]
    fn numbers_read_well() {
        assert_eq!((grouped(0), grouped(999), grouped(12_400), grouped(1_234_567)), ("0".into(), "999".into(), "12,400".into(), "1,234,567".into()));
        let row = |usage| HistoryRow {
            summary: TaskSummary {
                id: "t".into(),
                kind: TaskKind::Agent,
                state: TaskState::Done,
                apps: vec![],
                agent: None,
                permission: PermissionMode::Standard,
                title: "x".into(),
                created_at: 0,
                started_at: None,
                finished_at: None,
                session: None,
                fresh_reason: None,
                crew_role: None,
                crew_step: None,
            },
            usage,
            when: String::new(),
        };
        assert_eq!(tokens(&row(None)), "—");
        assert_eq!(
            tokens(&row(Some(TaskUsage { input_tokens: Some(12_400), output_tokens: Some(830), turns: Some(3), ..TaskUsage::default() }))),
            "12,400 / 830"
        );
    }
}
