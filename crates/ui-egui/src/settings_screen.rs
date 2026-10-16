//! The Settings screen: everything of `config.toml`, saved through the daemon (`config.set`,
//! `config.unset`) as soon as a choice is made or a field is left.
//!
//! - **Subscriptions** (from `doctor`): Claude (claude.ai) and Codex (ChatGPT), their versions, the
//!   subscription limit of each and how many of its tasks may run at once.
//! - **Global**: agent, way of working, permission mode (`PermissionSelect`, "Dangerously skip
//!   permissions" too), `confirm_dangerous`, concurrency, approval timeout, release checks.
//! - **Per app**: port, the app's own mode, automation roots, channel always on, a new
//!   PhotoCraft token.
//! - **Skills**: the how-tos agents get in their working folder, each on or off
//!   (`skills.disabled`).

use craftcrew_proto::ipc::AgentStatus;
use craftcrew_proto::{AgentKind, CraftApp, PermissionMode, RunMode};
use egui::{CornerRadius, Frame, Margin, RichText, Stroke};

use crate::permission_select::permission_select;
use crate::prompt_bar::segmented;
use crate::shell::Action;
use crate::state::{SettingsState, UiState, agent_name};
use crate::theme::TOKENS;

/// The note the subscriptions panel always shows.
pub const NO_API_KEYS: &str =
    "CraftCrew uses no API keys: the agents run only on your subscription (Claude Code through claude.ai, Codex through ChatGPT).";

fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

/// "2 h 05 min left" until `until`.
pub fn remaining(until: i64, now: i64) -> String {
    let min = ((until - now).max(0) + 59_999) / 60_000;
    if min >= 60 { format!("{} h {:02} min left", min / 60, min % 60) } else { format!("{min} min left") }
}

fn section(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    let t = TOKENS;
    ui.label(RichText::new(title).size(14.0).strong());
    Frame::NONE.fill(t.panel).stroke(Stroke::new(1.0, t.line)).corner_radius(CornerRadius::same(9)).inner_margin(Margin::same(14)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui);
    });
    ui.add_space(14.0);
}

/// How saving `key` went, beside its field.
fn result(ui: &mut egui::Ui, s: &SettingsState, key: &str) {
    if let Some((ok, text)) = s.results.get(key) {
        ui.label(RichText::new(text).size(11.5).color(if *ok { TOKENS.ok } else { TOKENS.danger }));
    }
}

/// A whole number saved when the field is left (or a drag ends).
fn number(ui: &mut egui::Ui, s: &mut SettingsState, key: &str, range: std::ops::RangeInclusive<u64>, suffix: &str, actions: &mut Vec<Action>) {
    let saved = s.number(key).unwrap_or(*range.start());
    let mut value: u64 = s.drafts.get(key).and_then(|d| d.parse().ok()).unwrap_or(saved);
    let before = value;
    let response = ui.add(egui::DragValue::new(&mut value).range(range).suffix(suffix).speed(0.2));
    // (While typing or with the arrow keys the response need not say `changed`.)
    if value != before {
        s.drafts.insert(key.to_owned(), value.to_string());
    }
    let done = response.drag_stopped() || response.lost_focus() || (value != before && !response.dragged() && !response.has_focus());
    if done && value != saved {
        actions.push(Action::SetConfig(key.to_owned(), value.to_string()));
    }
    result(ui, s, key);
}

/// A list of folders, one per line, saved when the field is left; empty clears it.
fn folders(ui: &mut egui::Ui, s: &mut SettingsState, key: &str, hint: &str, actions: &mut Vec<Action>) {
    let saved = s.list(key).join("\n");
    let mut text = s.drafts.get(key).cloned().unwrap_or_else(|| saved.clone());
    let response = ui.add(egui::TextEdit::multiline(&mut text).hint_text(hint).desired_rows(1).desired_width(420.0).font(egui::TextStyle::Monospace));
    if response.changed() {
        s.drafts.insert(key.to_owned(), text.clone());
    }
    if response.lost_focus() && text != saved {
        let list: Vec<&str> = text.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
        if list.is_empty() {
            actions.push(Action::UnsetConfig(key.to_owned()));
        } else {
            actions.push(Action::SetConfig(key.to_owned(), serde_json::json!(list).to_string()));
        }
    }
    result(ui, s, key);
}

pub fn show(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    ui.label(RichText::new("Settings").heading().strong());
    if let Some(path) = &state.settings.path {
        ui.label(RichText::new(format!("Saved in {path}")).size(12.0).color(t.muted));
    }
    ui.add_space(10.0);
    if state.settings.config.is_none() {
        ui.label(RichText::new("Loading settings…").color(t.muted));
        return;
    }
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        ui.set_max_width(900.0);
        subscriptions(ui, state, actions);
        global(ui, state, actions);
        per_app(ui, state, actions);
        skills(ui, state, actions);
    });
}

/// The skills, each with a check box: off ones are in `skills.disabled`.
fn skills(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let s = &mut state.settings;
    section(ui, "Skills", |ui| {
        ui.label(
            RichText::new("How-tos agents get in their working folder (.claude/skills). Add your own in ~/.craftcrew/skills/<name>/SKILL.md.")
                .size(12.0)
                .color(t.muted),
        );
        if s.skills.is_empty() {
            ui.label(RichText::new("No skills.").size(12.0).color(t.muted));
        }
        let disabled = s.list("skills.disabled");
        let mut changed = None;
        for skill in &s.skills {
            ui.horizontal(|ui| {
                let mut on = !disabled.contains(&skill.name);
                let label = if skill.builtin { skill.name.clone() } else { format!("{} (yours)", skill.name) };
                if ui.checkbox(&mut on, label).on_hover_text(&skill.description).changed() {
                    let mut list: Vec<String> = disabled.iter().filter(|n| **n != skill.name).cloned().collect();
                    if !on {
                        list.push(skill.name.clone());
                    }
                    changed = Some(list);
                }
                ui.add(egui::Label::new(RichText::new(&skill.description).size(11.5).color(t.muted)).truncate());
            });
        }
        if let Some(list) = changed {
            let value = format!("[{}]", list.iter().map(|n| format!("\"{n}\"")).collect::<Vec<_>>().join(", "));
            actions.push(Action::SetConfig("skills.disabled".into(), value));
        }
        result(ui, s, "skills.disabled");
    });
}

fn subscriptions(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let agents = state.agents.clone();
    section(ui, "Subscriptions", |ui| {
        ui.label(RichText::new(NO_API_KEYS).color(t.ok));
        ui.add_space(6.0);
        for kind in AgentKind::ALL {
            let status = agents.iter().find(|a| a.agent == *kind);
            agent_row(ui, &mut state.settings, *kind, status, actions);
            ui.add_space(6.0);
        }
    });
}

fn agent_row(ui: &mut egui::Ui, s: &mut SettingsState, kind: AgentKind, status: Option<&AgentStatus>, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let name = agent_name(kind);
    let login = match kind {
        AgentKind::Claude => "claude.ai",
        AgentKind::Codex => "ChatGPT",
    };
    ui.horizontal(|ui| {
        ui.label(RichText::new(name).strong());
        match status {
            None => {
                ui.label(RichText::new("checking…").color(t.muted));
            }
            Some(a) if a.ok() => {
                let plan = a.subscription_type.as_deref().map(|p| format!(" ({p})")).unwrap_or_default();
                ui.label(RichText::new(format!("subscription through {}{plan}", a.auth_method.as_deref().unwrap_or(login))).color(t.ok));
            }
            Some(a) => {
                ui.label(RichText::new(a.problem.clone().unwrap_or_else(|| format!("not logged in through {login}"))).color(t.danger));
            }
        }
    });
    if let Some(a) = status {
        let version = [a.version.as_deref(), a.path.as_deref()].into_iter().flatten().collect::<Vec<_>>().join(" · ");
        ui.label(RichText::new(if version.is_empty() { "CLI not found".to_owned() } else { version }).size(12.0).color(t.muted));
    }
    ui.horizontal(|ui| {
        let limited = s.limits.iter().find(|(a, _)| *a == kind).and_then(|(_, until)| *until).filter(|u| *u > now_ms());
        match limited {
            Some(until) => ui.label(RichText::new(format!("Plan limit reached: tasks are waiting ({})", remaining(until, now_ms()))).color(t.warn)),
            None => ui.label(RichText::new("Plan limit not reached").color(t.muted)),
        };
        ui.add_space(16.0);
        ui.label("Most tasks at once:");
        number(ui, s, &format!("concurrency.{}", kind.as_str()), 1..=16, "", actions);
    });
}

fn global(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let s = &mut state.settings;
    section(ui, "Global", |ui| {
        egui::Grid::new("settings-global").num_columns(2).spacing([24.0, 12.0]).show(ui, |ui| {
            ui.label("Default agent");
            ui.horizontal(|ui| {
                let agent: AgentKind = s.text("default_agent").and_then(|v| v.parse().ok()).unwrap_or(AgentKind::Claude);
                if let Some(a) = segmented(ui, &[(AgentKind::Claude, "Claude", None), (AgentKind::Codex, "Codex", None)], agent) {
                    actions.push(Action::SetConfig("default_agent".into(), a.as_str().into()));
                }
                result(ui, s, "default_agent");
            });
            ui.end_row();

            ui.label("Way of working (CLI)").on_hover_text(
                "How `craftcrew run` works without --mode. A session in this window is always one agent who uses the apps it needs.",
            );
            ui.horizontal(|ui| {
                let mode: RunMode = s.text("default_mode").and_then(|v| v.parse().ok()).unwrap_or(RunMode::PerApp);
                let options = [(RunMode::PerApp, "Agent per app", None), (RunMode::Single, "One agent for all", None)];
                if let Some(m) = segmented(ui, &options, mode) {
                    actions.push(Action::SetConfig("default_mode".into(), m.as_str().into()));
                }
                result(ui, s, "default_mode");
            });
            ui.end_row();

            ui.label("Permission mode");
            ui.horizontal(|ui| {
                let mut mode: PermissionMode = s.text("default_permission").and_then(|v| v.parse().ok()).unwrap_or(PermissionMode::Standard);
                if permission_select(ui, "settings-global", &mut mode).changed() {
                    actions.push(Action::SetConfig("default_permission".into(), mode.as_str().into()));
                }
                result(ui, s, "default_permission");
            });
            ui.end_row();

            ui.label("Confirm dangerous");
            ui.horizontal(|ui| {
                let mut on = s.flag("confirm_dangerous").unwrap_or(true);
                if ui.checkbox(&mut on, "Ask before sending in \"Dangerously skip permissions\" mode").changed() {
                    actions.push(Action::SetConfig("confirm_dangerous".into(), on.to_string()));
                }
                result(ui, s, "confirm_dangerous");
            });
            ui.end_row();

            ui.label("Concurrency");
            ui.horizontal(|ui| {
                ui.label("total");
                number(ui, s, "concurrency.global", 1..=32, "", actions);
                ui.label("per app");
                number(ui, s, "concurrency.per_app", 1..=8, "", actions);
            });
            ui.end_row();

            ui.label("Max agent turns");
            ui.horizontal(|ui| number(ui, s, "max_turns", 1..=500, "", actions));
            ui.end_row();

            ui.label("New sessions");
            ui.horizontal(|ui| {
                use craftcrew_proto::SessionMode;
                let mode: SessionMode = s.text("sessions.default_mode").and_then(|v| v.parse().ok()).unwrap_or(SessionMode::PerApp);
                let options = [(SessionMode::PerApp, "Agent per app", None), (SessionMode::Single, "One agent", None)];
                if let Some(m) = segmented(ui, &options, mode) {
                    actions.push(Action::SetConfig("sessions.default_mode".into(), m.as_str().into()));
                }
                ui.label(
                    RichText::new("each app its own agent (several apps through a coordinator), or one agent for every app")
                        .size(12.0)
                        .color(TOKENS.muted),
                );
                result(ui, s, "sessions.default_mode");
            });
            ui.end_row();

            ui.label("Fresh start after (tokens)");
            ui.horizontal(|ui| {
                number(ui, s, "sessions.fresh_after_tokens", 0..=2_000_000, "", actions);
                ui.label(
                    RichText::new("a session's next message starts a fresh agent conversation when the last one read more; 0: never")
                        .size(12.0)
                        .color(TOKENS.muted),
                );
            });
            ui.end_row();

            ui.label("Approval timeout");
            ui.horizontal(|ui| {
                number(ui, s, "approval_timeout_s", 10..=86_400, " s", actions);
                ui.label(RichText::new("after that the risky action is denied").size(12.0).color(TOKENS.muted));
            });
            ui.end_row();

            ui.label("Release checks");
            ui.horizontal(|ui| {
                ui.label("every");
                number(ui, s, "updates.check_every_hours", 1..=720, " h", actions);
                ui.label("old versions to keep");
                number(ui, s, "updates.keep_old_versions", 0..=20, "", actions);
            });
            ui.end_row();

            ui.label("Notifications");
            ui.horizontal(|ui| {
                let mut on = s.flag("ui.notifications").unwrap_or(false);
                let check = ui.checkbox(&mut on, "macOS notifications");
                let hint = "Task done or failed, waiting for approval, plan limit, new official release. Only the app and task names, never document contents.";
                if check.on_hover_text(hint).changed() {
                    actions.push(Action::SetConfig("ui.notifications".into(), on.to_string()));
                }
                result(ui, s, "ui.notifications");
            });
            ui.end_row();

            ui.label("Agent MCP servers");
            ui.horizontal(|ui| {
                let mut on = s.flag("isolate_mcp").unwrap_or(true);
                if ui.checkbox(&mut on, "Only CraftCrew's hub (without your MCP servers)").changed() {
                    actions.push(Action::SetConfig("isolate_mcp".into(), on.to_string()));
                }
                result(ui, s, "isolate_mcp");
            });
            ui.end_row();
        });
    });
}

fn per_app(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let statuses: Vec<_> = CraftApp::ALL.iter().map(|&a| state.app(a)).collect();
    let s = &mut state.settings;
    section(ui, "Per app", |ui| {
        for status in &statuses {
            let app = status.app;
            let id = app.as_str();
            let title = if status.installed { app.display_name().to_owned() } else { format!("{} (not installed)", app.display_name()) };
            egui::CollapsingHeader::new(RichText::new(title).strong()).id_salt(("settings-app", id)).default_open(status.installed).show(ui, |ui| {
                egui::Grid::new(("settings-app-grid", id)).num_columns(2).spacing([24.0, 10.0]).show(ui, |ui| {
                    ui.label("Channel port");
                    ui.horizontal(|ui| {
                        let key = format!("apps.{id}.control_port");
                        if s.number(&key).is_none() && !s.drafts.contains_key(&key) {
                            // Not set: the port in use (the app's default) as a start.
                            if let Some(port) = status.control_port {
                                s.drafts.insert(key.clone(), port.to_string());
                            }
                        }
                        number(ui, s, &key, 1024..=65_535, "", actions);
                        if s.number(&key).is_some() && ui.small_button("Default").on_hover_text("Removes the port from config.toml.").clicked() {
                            actions.push(Action::UnsetConfig(key.clone()));
                        }
                    });
                    ui.end_row();

                    ui.label("Permission mode");
                    ui.horizontal(|ui| {
                        let key = format!("apps.{id}.default_permission");
                        let own: Option<PermissionMode> = s.text(&key).and_then(|v| v.parse().ok());
                        let mut separate = own.is_some();
                        if ui.checkbox(&mut separate, "separate for this app").changed() {
                            if separate {
                                let global = s.text("default_permission").unwrap_or("standard").to_owned();
                                actions.push(Action::SetConfig(key.clone(), global));
                            } else {
                                actions.push(Action::UnsetConfig(key.clone()));
                            }
                        }
                        if let Some(mut mode) = own
                            && permission_select(ui, &key, &mut mode).changed()
                        {
                            actions.push(Action::SetConfig(key.clone(), mode.as_str().into()));
                        }
                        result(ui, s, &key);
                    });
                    ui.end_row();

                    ui.label("Automation roots (read)");
                    folders(ui, s, &format!("apps.{id}.automation_read_roots"), "default: your home; one folder per line", actions);
                    ui.end_row();
                    ui.label("Automation roots (write)");
                    folders(ui, s, &format!("apps.{id}.automation_write_roots"), "default: ~/CraftCrew; one folder per line", actions);
                    ui.end_row();

                    ui.label("Channel always on");
                    ui.horizontal(|ui| {
                        let key = format!("apps.{id}.always_on");
                        let mut on = s.flag(&key).unwrap_or(false);
                        let hint = "Also when you open the app from the Dock or Finder (launchctl setenv; lasts until logout, the daemon applies it again).";
                        let check = ui.add_enabled(status.installed, egui::Checkbox::new(&mut on, "also from the Dock and Finder"));
                        if check.on_hover_text(hint).on_disabled_hover_text("The app is not installed.").changed() {
                            actions.push(Action::AlwaysOn(app, on));
                        }
                        result(ui, s, &key);
                    });
                    ui.end_row();

                    if app == CraftApp::PhotoCraft {
                        ui.label("Channel token");
                        ui.horizontal(|ui| {
                            let b = ui.button("New token").on_hover_text(
                                "PhotoCraft asks for a token on the control channel. A new token replaces the old one; the app uses it from its next start.",
                            );
                            if b.clicked() {
                                actions.push(Action::NewToken(app));
                            }
                            result(ui, s, &format!("apps.{id}.token"));
                        });
                        ui.end_row();
                    }
                });
            });
        }
        ui.add_space(4.0);
        ui.label(
            RichText::new("Changes are saved to config.toml right away: a choice as soon as you make it, fields when you leave them.")
                .size(12.0)
                .color(t.muted),
        );
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remaining_reads_well() {
        assert_eq!(remaining(10 * 60_000, 0), "10 min left");
        assert_eq!(remaining(125 * 60_000, 0), "2 h 05 min left");
        assert_eq!(remaining(30_000, 0), "1 min left");
    }
}
