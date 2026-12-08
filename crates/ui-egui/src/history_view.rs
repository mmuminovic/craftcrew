//! The history on the Tasks screen: today's numbers (by agent and app, success, subscription
//! limits), filters (app, agent, state, mode, days), search in the prompts, a table of the tasks
//! (`egui_extras::TableBuilder`) and its pages. A row opens its task.
//!
//! What a task used is what the agent CLI reported: duration, turns, tokens. Never an amount of
//! money: on a subscription a task costs nothing of its own (Claude's `total_cost_usd` is not
//! kept or shown).

use craftcrew_proto::ipc::{HistoryRow, TaskStats};
use craftcrew_proto::{CraftApp, PermissionMode, TaskState};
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
            // One line each: the card is as wide as its longest, and the row of cards wraps.
            ui.add(egui::Label::new(kit::text(title, font::small_strong(), t.faint)).extend());
            ui.add(egui::Label::new(kit::text(value, font::heading(), t.text)).extend());
            if !sub.is_empty() {
                ui.add(egui::Label::new(kit::text(sub, font::small(), t.muted)).extend());
            }
        });
    });
}

/// Today's numbers: cards that wrap onto the next row when the window is narrow.
fn summary(ui: &mut egui::Ui, stats: &TaskStats) {
    let agents: Vec<String> = stats.by_agent.iter().map(|(a, n)| format!("{} {n}", agent_name(*a))).collect();
    let agents = if agents.is_empty() { "—".to_owned() } else { agents.join(" · ") };
    let apps: Vec<String> = stats.by_app.iter().take(3).map(|(a, n)| format!("{} {n}", a.display_name())).collect();
    let apps = if apps.is_empty() { "—".to_owned() } else { apps.join(" · ") };
    let success = stats.success_percent().map_or_else(|| "—".to_owned(), |p| format!("{p} %"));
    let cards = [
        ("Today", stats.total.to_string(), format!("done {} · failed {} · running {}", stats.done, stats.failed, stats.active)),
        ("By agent", agents, String::new()),
        ("By app", apps, String::new()),
        ("Success", success, "done out of finished".to_owned()),
        ("Plan limit", format!("{}×", stats.limit_hits), "hit today".to_owned()),
    ];
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(12.0, 12.0);
        for (title, value, sub) in &cards {
            kit::wrap_block(ui, ("history-card", title), egui::vec2(184.0, 84.0), |ui| card(ui, title, value, sub));
        }
    });
}

const USAGE_NOTE: &str = "Tokens and turns are as the CLI reports them; on a subscription a task has no cost of its own.";

/// Which columns the table shows, by the room it has: the usage columns go first (they stay on
/// hover), then the apps become tiles and the mode a short word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Columns {
    /// All nine.
    Full,
    /// Without Turns and Tokens.
    NoUsage,
    /// Without Turns and Tokens; the apps as tiles, "Skip" for the dangerous mode.
    Compact,
}

impl Columns {
    /// The columns for a table `width` wide inside its card.
    pub fn for_width(width: f32) -> Self {
        if width >= 1060.0 {
            Self::Full
        } else if width >= 840.0 {
            Self::NoUsage
        } else {
            Self::Compact
        }
    }

    pub fn titles(self) -> &'static [&'static str] {
        match self {
            Self::Full => &["Time", "Prompt", "Apps", "Agent", "Mode", "State", "Duration", "Turns", "Tokens (in / out)"],
            Self::NoUsage | Self::Compact => &["Time", "Prompt", "Apps", "Agent", "Mode", "State", "Duration"],
        }
    }
}

/// "12 turns · 12,400 / 830 tokens (in / out)": what the hidden columns would say.
pub fn usage_line(row: &HistoryRow) -> String {
    let turns = row.usage.as_ref().and_then(|u| u.turns).map_or_else(|| "turns —".to_owned(), |n| format!("{n} turns"));
    format!("{turns} · {} tokens (in / out)", tokens(row))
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

/// The least height of the table's rows (about four); a shorter window scrolls the whole screen.
const TABLE_MIN_HEIGHT: f32 = 150.0;

pub fn show(ui: &mut egui::Ui, state: &mut UiState) {
    // A short window (the smallest is 640 high) scrolls the screen, so the pages stay in reach.
    egui::ScrollArea::vertical().id_salt("craftcrew-history-screen").auto_shrink([false, false]).show(ui, |ui| content(ui, state));
}

fn content(ui: &mut egui::Ui, state: &mut UiState) {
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
        // Each filter is a block of the wrapping row: on a narrow window they go to a second row.
        let block = egui::vec2(120.0, 30.0);
        kit::wrap_block(ui, "history-search", egui::vec2(290.0, 30.0), |ui| {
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
                                .desired_width(200.0),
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
        });
        let apps: Vec<(CraftApp, &str)> = CraftApp::ALL.iter().map(|a| (*a, a.display_name())).collect();
        changed |= kit::wrap_block(ui, "history-app", block, |ui| choice(ui, "hist-app", "All apps", &mut h.app, &apps));
        let agents = crate::state::AGENT_NAMES;
        changed |= kit::wrap_block(ui, "history-agent", block, |ui| choice(ui, "hist-agent", "All agents", &mut h.agent, &agents));
        let states: Vec<(TaskState, &str)> = TaskState::ALL.iter().map(|s| (*s, s.label())).collect();
        changed |= kit::wrap_block(ui, "history-state", block, |ui| choice(ui, "hist-state", "All states", &mut h.state, &states));
        let modes: Vec<(PermissionMode, &str)> = PermissionMode::ALL.iter().map(|m| (*m, m.label())).collect();
        changed |= kit::wrap_block(ui, "history-mode", block, |ui| choice(ui, "hist-mode", "All modes", &mut h.permission, &modes));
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
        match state.history.error.clone() {
            Some(error) => {
                if kit::load_error(ui, &error) {
                    state.history.error = None;
                    state.history.dirty = true;
                }
            }
            None => {
                ui.label(kit::text("Loading tasks…", font::body(), t.muted));
            }
        }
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
    // Beside the pages when there is room, else on a line of its own under them.
    let note_below = ui.available_width() < 1000.0;
    // Room below for the pages.
    let height = (ui.available_height() - if note_below { 134.0 } else { 110.0 }).max(TABLE_MIN_HEIGHT);
    kit::card().inner_margin(Margin { left: 16, right: 16, top: 8, bottom: 8 }).show(ui, |ui| {
        ui.set_width(ui.available_width());
        let columns = Columns::for_width(ui.available_width());
        let (full, compact) = (columns == Columns::Full, columns == Columns::Compact);
        let mut table = TableBuilder::new(ui)
            .id_salt("craftcrew-history")
            .striped(true)
            .resizable(false)
            .max_scroll_height(height)
            .cell_layout(Layout::left_to_right(Align::Center))
            .column(Column::exact(86.0))
            .column(Column::remainder().at_least(if compact { 140.0 } else { 220.0 }).clip(true))
            .column(if compact { Column::auto().at_least(44.0) } else { Column::auto().at_least(90.0) })
            .column(Column::exact(64.0))
            .column(Column::auto().at_least(if compact { 72.0 } else { 110.0 }))
            .column(Column::auto().at_least(110.0))
            .column(Column::exact(84.0));
        if full {
            table = table.column(Column::exact(54.0)).column(Column::exact(120.0));
        }
        table
            .header(30.0, |mut header| {
                for title in columns.titles() {
                    header.col(|ui| {
                        ui.label(kit::caption_text(title, t.faint));
                    });
                }
            })
            .body(|mut body| {
                for row in &page.tasks {
                    let s = &row.summary;
                    // What the columns that do not fit would say stays on hover.
                    let usage = (!full).then(|| usage_line(row));
                    body.row(36.0, |mut r| {
                        r.col(|ui| {
                            // Local time, written as everywhere in the window; what the daemon
                            // wrote stands in for a row without a moment.
                            if s.created_at > 0 {
                                ui.label(kit::text(state.clock.short(s.created_at), font::mono(), t.faint))
                                    .on_hover_text(state.clock.hover(s.created_at));
                            } else {
                                ui.label(kit::text(&row.when, font::mono(), t.faint));
                            }
                        });
                        r.col(|ui| {
                            let title: String = s.title.lines().next().unwrap_or_default().to_owned();
                            let link = ui.add(egui::Link::new(kit::text(&title, font::body_strong(), t.text)));
                            let hint = usage.as_ref().map_or_else(|| format!("{} — open task", s.id), |u| format!("{} — open task\n{u}", s.id));
                            if link.on_hover_text(hint).clicked() {
                                open = Some(s.id.clone());
                            }
                        });
                        r.col(|ui| {
                            let names = s.apps.iter().map(|a| a.display_name()).collect::<Vec<_>>().join(", ");
                            if compact {
                                ui.spacing_mut().item_spacing.x = 4.0;
                                for app in &s.apps {
                                    kit::app_tile(ui, *app, 20.0).on_hover_text(app.display_name());
                                }
                            } else {
                                ui.label(kit::text(names, font::body(), t.muted));
                            }
                        });
                        r.col(|ui| {
                            ui.label(kit::text(s.agent.map_or("—", agent_name), font::body(), t.muted));
                        });
                        r.col(|ui| {
                            if s.permission.is_dangerous() && compact {
                                // The same red badge, shorter; its full name and meaning on hover.
                                kit::badge(ui, kit::Tone::Danger, kit::Mark::Icon(Icon::Alert), "Skip").on_hover_text(format!(
                                    "{}\n{}",
                                    crate::danger_badge::SKIP,
                                    crate::permission_select::DANGEROUS_TOOLTIP
                                ));
                            } else if s.permission.is_dangerous() {
                                crate::danger_badge::danger_badge(ui, None);
                            } else {
                                ui.label(kit::text(s.permission.label(), font::body(), t.muted));
                            }
                        });
                        r.col(|ui| {
                            kit::state_badge(ui, s.state);
                        });
                        r.col(|ui| {
                            let duration = ui.label(kit::text(crate::tasks_screen::duration(s).unwrap_or_else(|| "—".into()), font::body(), t.muted));
                            if let Some(usage) = &usage {
                                duration.on_hover_text(usage);
                            }
                        });
                        if full {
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
                        }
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
        if !note_below {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(kit::text(USAGE_NOTE, font::small(), t.faint));
            });
        }
    });
    if note_below {
        ui.add(egui::Label::new(kit::text(USAGE_NOTE, font::small(), t.faint)).wrap());
    }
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
                end_reason: None,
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
