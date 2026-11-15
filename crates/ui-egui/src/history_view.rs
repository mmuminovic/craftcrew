//! The history on the Tasks screen: today's numbers (by agent and app, success, subscription
//! limits), filters (app, agent, state, mode, days), search in the prompts, a table of the tasks
//! (`egui_extras::TableBuilder`) and its pages. A row opens its task.
//!
//! What a task used is what the agent CLI reported: duration, turns, tokens. Never an amount of
//! money: on a subscription a task costs nothing of its own (Claude's `total_cost_usd` is not
//! kept or shown).

use craftcrew_proto::ipc::{HistoryRow, TaskStats};
use craftcrew_proto::{AgentKind, CraftApp, PermissionMode, TaskState};
use egui::{Align, CornerRadius, Frame, Layout, Margin, Stroke};
use egui_extras::{Column, TableBuilder};

use crate::icons::{self, Icon};
use crate::kit::{self, Button};
use crate::state::{Period, UiState, agent_name};
use crate::theme::{TOKENS, font};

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
    kit::card().inner_margin(Margin::symmetric(16, 12)).show(ui, |ui| {
        ui.vertical(|ui| {
            ui.set_min_width(150.0);
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.label(kit::text(title, font::small_strong(), t.faint));
            ui.label(kit::text(value, font::heading(), t.text));
            if !sub.is_empty() {
                ui.label(kit::text(sub, font::small(), t.muted));
            }
        });
    });
}

/// Today's numbers.
fn summary(ui: &mut egui::Ui, stats: &TaskStats) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(12.0, 12.0);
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
    egui::ComboBox::from_id_salt(id).selected_text(kit::text(shown, font::body(), TOKENS.text)).height(320.0).show_ui(ui, |ui| {
        ui.selectable_value(value, None, all);
        for (v, label) in options {
            ui.selectable_value(value, Some(*v), *label);
        }
    });
    *value != before
}

pub fn show(ui: &mut egui::Ui, state: &mut UiState) {
    let t = TOKENS;
    kit::page_header(ui, "Tasks", Some("Every task, newest first · a row opens its task"), |_| {});
    if let Some(stats) = &state.history.stats {
        summary(ui, stats);
        ui.add_space(16.0);
    }
    // Filters.
    let h = &mut state.history;
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
        Frame::NONE
            .fill(t.raised)
            .stroke(Stroke::new(1.0, t.line_strong))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::symmetric(10, 0))
            .show(ui, |ui| {
                ui.set_height(30.0);
                ui.horizontal_centered(|ui| {
                    icons::show(ui, Icon::Search, 16.0, t.faint);
                    let search = ui.add(
                        egui::TextEdit::singleline(&mut h.query)
                            .hint_text(kit::text("Search prompts…", font::body(), t.faint))
                            .frame(Frame::NONE)
                            .font(font::body())
                            .desired_width(240.0),
                    );
                    if search.changed() {
                        changed = true;
                    }
                    if !h.query.is_empty() && ui.add(kit::IconButton::new(Icon::X, "Clear").size(22.0)).clicked() {
                        h.query.clear();
                        changed = true;
                    }
                });
            });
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
        let periods = [Period::All, Period::Today, Period::Week, Period::Month, Period::Dates];
        let labels = ["All", "Today", "7 days", "30 days", "Dates"];
        let selected = periods.iter().position(|p| *p == h.period).unwrap_or(0);
        if let Some(i) = kit::segmented_sized(ui, &labels, selected, 30.0)
            && let Some(p) = periods.get(i)
        {
            h.period = *p;
            changed = true;
        }
        if h.period == Period::Dates {
            ui.label(kit::text("from", font::small(), t.muted));
            let from = ui.add(egui::TextEdit::singleline(&mut h.from).hint_text("YYYY-MM-DD").desired_width(96.0));
            ui.label(kit::text("to", font::small(), t.muted));
            let to = ui.add(egui::TextEdit::singleline(&mut h.to).hint_text("YYYY-MM-DD").desired_width(96.0));
            changed |= from.lost_focus() || to.lost_focus();
        }
    });
    if changed {
        h.changed();
    }
    ui.add_space(12.0);
    let Some(page) = state.history.result.clone() else {
        ui.label(kit::text("Loading tasks…", font::body(), t.muted));
        return;
    };
    if page.tasks.is_empty() {
        kit::card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            kit::empty_state(ui, Icon::Tasks, "No tasks", "No task matches the filters.");
        });
        return;
    }
    let mut open = None;
    // Room below for the pages.
    let height = (ui.available_height() - 110.0).max(120.0);
    kit::card().inner_margin(Margin { left: 16, right: 16, top: 8, bottom: 8 }).show(ui, |ui| {
        ui.set_width(ui.available_width());
        TableBuilder::new(ui)
            .id_salt("craftcrew-history")
            .striped(true)
            .resizable(false)
            .max_scroll_height(height)
            .cell_layout(Layout::left_to_right(Align::Center))
            .column(Column::exact(86.0))
            .column(Column::remainder().at_least(220.0).clip(true))
            .column(Column::auto().at_least(90.0))
            .column(Column::exact(64.0))
            .column(Column::auto().at_least(110.0))
            .column(Column::auto().at_least(110.0))
            .column(Column::exact(84.0))
            .column(Column::exact(54.0))
            .column(Column::exact(120.0))
            .header(30.0, |mut header| {
                for title in ["Time", "Prompt", "Apps", "Agent", "Mode", "State", "Duration", "Turns", "Tokens (in / out)"] {
                    header.col(|ui| {
                        ui.label(kit::caption_text(title, t.faint));
                    });
                }
            })
            .body(|mut body| {
                for row in &page.tasks {
                    let s = &row.summary;
                    body.row(36.0, |mut r| {
                        r.col(|ui| {
                            ui.label(kit::text(&row.when, font::mono(), t.faint));
                        });
                        r.col(|ui| {
                            let title: String = s.title.lines().next().unwrap_or_default().to_owned();
                            let link = ui.add(egui::Link::new(kit::text(&title, font::body_strong(), t.text)));
                            if link.on_hover_text(format!("{} — open task", s.id)).clicked() {
                                open = Some(s.id.clone());
                            }
                        });
                        r.col(|ui| {
                            ui.label(kit::text(s.apps.iter().map(|a| a.display_name()).collect::<Vec<_>>().join(", "), font::body(), t.muted));
                        });
                        r.col(|ui| {
                            ui.label(kit::text(s.agent.map_or("—", agent_name), font::body(), t.muted));
                        });
                        r.col(|ui| {
                            if s.permission.is_dangerous() {
                                crate::danger_badge::danger_badge(ui, None);
                            } else {
                                ui.label(kit::text(s.permission.label(), font::body(), t.muted));
                            }
                        });
                        r.col(|ui| {
                            kit::state_badge(ui, s.state);
                        });
                        r.col(|ui| {
                            ui.label(kit::text(crate::tasks_screen::duration(s).unwrap_or_else(|| "—".into()), font::body(), t.muted));
                        });
                        r.col(|ui| {
                            ui.label(kit::text(
                                row.usage.as_ref().and_then(|u| u.turns).map_or_else(|| "—".into(), |n| n.to_string()),
                                font::body(),
                                t.muted,
                            ));
                        });
                        r.col(|ui| {
                            ui.label(kit::text(tokens(row), font::mono(), t.muted));
                        });
                    });
                }
            });
    });
    // Pages.
    ui.add_space(8.0);
    let h = &mut state.history;
    let first = u64::from(h.page * h.page_size) + 1;
    let last = first + page.tasks.len() as u64 - 1;
    ui.horizontal(|ui| {
        ui.label(kit::text(format!("{first}–{last} of {}", page.total), font::body(), t.muted));
        if ui.add_enabled(h.page > 0, Button::secondary("Previous").small()).clicked() {
            h.page -= 1;
            h.dirty = true;
        }
        ui.label(kit::text(format!("page {} / {}", h.page + 1, h.pages()), font::small(), t.faint));
        if ui.add_enabled(h.page + 1 < h.pages(), Button::secondary("Next").small()).clicked() {
            h.page += 1;
            h.dirty = true;
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(kit::text(
                "Tokens and turns are as the CLI reports them; on a subscription a task has no cost of its own.",
                font::small(),
                t.faint,
            ));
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
                intent: None,
                phase: None,
                template: None,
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
