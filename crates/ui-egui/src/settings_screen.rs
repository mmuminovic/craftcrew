//! The Settings screen: everything of `config.toml`, saved through the daemon (`config.set`,
//! `config.unset`) as soon as a choice is made or a field is left.
//!
//! - **Pretplate** (from `doctor`): Claude (claude.ai) and Codex (ChatGPT), their versions, the
//!   subscription limit of each and how many of its tasks may run at once.
//! - **Globalno**: agent, way of working, permission mode (`PermissionSelect`, „Dangerously skip
//!   permissions“ too), `confirm_dangerous`, concurrency, approval timeout, release checks.
//! - **Po aplikaciji**: port, the app's own mode, automation roots, channel always on, a new
//!   PhotoCraft token.

use egui::{CornerRadius, Frame, Margin, RichText, Stroke};
use orkestar_proto::ipc::AgentStatus;
use orkestar_proto::{AgentKind, CraftApp, PermissionMode, RunMode};

use crate::permission_select::permission_select;
use crate::prompt_bar::segmented;
use crate::shell::Action;
use crate::state::{SettingsState, UiState, agent_name};
use crate::theme::TOKENS;

/// The note the subscriptions panel always shows.
pub const NO_API_KEYS: &str =
    "Orkestar ne koristi API ključeve: agenti rade samo preko tvoje pretplate (Claude Code preko claude.ai, Codex preko ChatGPT-a).";

fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

/// „još 2 h 05 min“ until `until`.
pub fn remaining(until: i64, now: i64) -> String {
    let min = ((until - now).max(0) + 59_999) / 60_000;
    if min >= 60 { format!("još {} h {:02} min", min / 60, min % 60) } else { format!("još {min} min") }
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
    ui.label(RichText::new("Podešavanja").heading().strong());
    if let Some(path) = &state.settings.path {
        ui.label(RichText::new(format!("Čuva se u {path}")).size(12.0).color(t.muted));
    }
    ui.add_space(10.0);
    if state.settings.config.is_none() {
        ui.label(RichText::new("Učitavam podešavanja…").color(t.muted));
        return;
    }
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        ui.set_max_width(900.0);
        subscriptions(ui, state, actions);
        global(ui, state, actions);
        per_app(ui, state, actions);
    });
}

fn subscriptions(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let agents = state.agents.clone();
    section(ui, "Pretplate", |ui| {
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
                ui.label(RichText::new("proveravam…").color(t.muted));
            }
            Some(a) if a.ok() => {
                let plan = a.subscription_type.as_deref().map(|p| format!(" ({p})")).unwrap_or_default();
                ui.label(RichText::new(format!("pretplata preko {}{plan}", a.auth_method.as_deref().unwrap_or(login))).color(t.ok));
            }
            Some(a) => {
                ui.label(RichText::new(a.problem.clone().unwrap_or_else(|| format!("nije prijavljen preko {login}"))).color(t.danger));
            }
        }
    });
    if let Some(a) = status {
        let version = [a.version.as_deref(), a.path.as_deref()].into_iter().flatten().collect::<Vec<_>>().join(" · ");
        ui.label(RichText::new(if version.is_empty() { "CLI nije pronađen".to_owned() } else { version }).size(12.0).color(t.muted));
    }
    ui.horizontal(|ui| {
        let limited = s.limits.iter().find(|(a, _)| *a == kind).and_then(|(_, until)| *until).filter(|u| *u > now_ms());
        match limited {
            Some(until) => {
                ui.label(RichText::new(format!("Limit pretplate dostignut: zadaci čekaju ({})", remaining(until, now_ms()))).color(t.warn))
            }
            None => ui.label(RichText::new("Limit pretplate nije dostignut").color(t.muted)),
        };
        ui.add_space(16.0);
        ui.label("Najviše zadataka odjednom:");
        number(ui, s, &format!("concurrency.{}", kind.as_str()), 1..=16, "", actions);
    });
}

fn global(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let s = &mut state.settings;
    section(ui, "Globalno", |ui| {
        egui::Grid::new("settings-global").num_columns(2).spacing([24.0, 12.0]).show(ui, |ui| {
            ui.label("Podrazumevani agent");
            ui.horizontal(|ui| {
                let agent: AgentKind = s.text("default_agent").and_then(|v| v.parse().ok()).unwrap_or(AgentKind::Claude);
                if let Some(a) = segmented(ui, &[(AgentKind::Claude, "Claude", None), (AgentKind::Codex, "Codex", None)], agent) {
                    actions.push(Action::SetConfig("default_agent".into(), a.as_str().into()));
                }
                result(ui, s, "default_agent");
            });
            ui.end_row();

            ui.label("Način rada");
            ui.horizontal(|ui| {
                let mode: RunMode = s.text("default_mode").and_then(|v| v.parse().ok()).unwrap_or(RunMode::PerApp);
                let options = [(RunMode::PerApp, "Agent po aplikaciji", None), (RunMode::Single, "Jedan agent za sve", None)];
                if let Some(m) = segmented(ui, &options, mode) {
                    actions.push(Action::SetConfig("default_mode".into(), m.as_str().into()));
                }
                result(ui, s, "default_mode");
            });
            ui.end_row();

            ui.label("Režim dozvola");
            ui.horizontal(|ui| {
                let mut mode: PermissionMode = s.text("default_permission").and_then(|v| v.parse().ok()).unwrap_or(PermissionMode::Standard);
                if permission_select(ui, "settings-global", &mut mode).changed() {
                    actions.push(Action::SetConfig("default_permission".into(), mode.as_str().into()));
                }
                result(ui, s, "default_permission");
            });
            ui.end_row();

            ui.label("Potvrda za dangerous");
            ui.horizontal(|ui| {
                let mut on = s.flag("confirm_dangerous").unwrap_or(true);
                if ui.checkbox(&mut on, "Pitaj pre slanja u režimu „Dangerously skip permissions“").changed() {
                    actions.push(Action::SetConfig("confirm_dangerous".into(), on.to_string()));
                }
                result(ui, s, "confirm_dangerous");
            });
            ui.end_row();

            ui.label("Paralelizam");
            ui.horizontal(|ui| {
                ui.label("ukupno");
                number(ui, s, "concurrency.global", 1..=32, "", actions);
                ui.label("po aplikaciji");
                number(ui, s, "concurrency.per_app", 1..=8, "", actions);
            });
            ui.end_row();

            ui.label("Najviše koraka agenta");
            ui.horizontal(|ui| number(ui, s, "max_turns", 1..=500, "", actions));
            ui.end_row();

            ui.label("Rok za odobrenja");
            ui.horizontal(|ui| {
                number(ui, s, "approval_timeout_s", 10..=86_400, " s", actions);
                ui.label(RichText::new("posle toga se rizična radnja odbija").size(12.0).color(TOKENS.muted));
            });
            ui.end_row();

            ui.label("Provera izdanja");
            ui.horizontal(|ui| {
                ui.label("na svakih");
                number(ui, s, "updates.check_every_hours", 1..=720, " h", actions);
                ui.label("čuvaj starih verzija");
                number(ui, s, "updates.keep_old_versions", 0..=20, "", actions);
            });
            ui.end_row();

            ui.label("Obaveštenja");
            ui.horizontal(|ui| {
                let mut on = s.flag("ui.notifications").unwrap_or(false);
                let check = ui.checkbox(&mut on, "macOS obaveštenja");
                let hint = "Zadatak završen ili pao, čeka odobrenje, limit pretplate, novo zvanično izdanje. Samo imena aplikacije i zadatka, nikad sadržaj dokumenata.";
                if check.on_hover_text(hint).changed() {
                    actions.push(Action::SetConfig("ui.notifications".into(), on.to_string()));
                }
                result(ui, s, "ui.notifications");
            });
            ui.end_row();

            ui.label("MCP serveri agenata");
            ui.horizontal(|ui| {
                let mut on = s.flag("isolate_mcp").unwrap_or(true);
                if ui.checkbox(&mut on, "Samo Orkestrov hub (bez tvojih MCP servera)").changed() {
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
    section(ui, "Po aplikaciji", |ui| {
        for status in &statuses {
            let app = status.app;
            let id = app.as_str();
            let title = if status.installed { app.display_name().to_owned() } else { format!("{} (nije instalirana)", app.display_name()) };
            egui::CollapsingHeader::new(RichText::new(title).strong()).id_salt(("settings-app", id)).default_open(status.installed).show(ui, |ui| {
                egui::Grid::new(("settings-app-grid", id)).num_columns(2).spacing([24.0, 10.0]).show(ui, |ui| {
                    ui.label("Port kanala");
                    ui.horizontal(|ui| {
                        let key = format!("apps.{id}.control_port");
                        if s.number(&key).is_none() && !s.drafts.contains_key(&key) {
                            // Not set: the port in use (the app's default) as a start.
                            if let Some(port) = status.control_port {
                                s.drafts.insert(key.clone(), port.to_string());
                            }
                        }
                        number(ui, s, &key, 1024..=65_535, "", actions);
                        if s.number(&key).is_some() && ui.small_button("Podrazumevani").on_hover_text("Briše port iz config.toml.").clicked() {
                            actions.push(Action::UnsetConfig(key.clone()));
                        }
                    });
                    ui.end_row();

                    ui.label("Režim dozvola");
                    ui.horizontal(|ui| {
                        let key = format!("apps.{id}.default_permission");
                        let own: Option<PermissionMode> = s.text(&key).and_then(|v| v.parse().ok());
                        let mut separate = own.is_some();
                        if ui.checkbox(&mut separate, "poseban za ovu aplikaciju").changed() {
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

                    ui.label("Automation roots (čitanje)");
                    folders(ui, s, &format!("apps.{id}.automation_read_roots"), "podrazumevano: tvoj home; jedan folder po redu", actions);
                    ui.end_row();
                    ui.label("Automation roots (pisanje)");
                    folders(ui, s, &format!("apps.{id}.automation_write_roots"), "podrazumevano: ~/Orkestar; jedan folder po redu", actions);
                    ui.end_row();

                    ui.label("Kanal uvek uključen");
                    ui.horizontal(|ui| {
                        let key = format!("apps.{id}.always_on");
                        let mut on = s.flag(&key).unwrap_or(false);
                        let hint = "I kad otvoriš aplikaciju iz Dock-a ili Finder-a (launchctl setenv; važi do odjave, daemon ga ponovo primenjuje).";
                        let check = ui.add_enabled(status.installed, egui::Checkbox::new(&mut on, "i iz Dock-a i Finder-a"));
                        if check.on_hover_text(hint).on_disabled_hover_text("Aplikacija nije instalirana.").changed() {
                            actions.push(Action::AlwaysOn(app, on));
                        }
                        result(ui, s, &key);
                    });
                    ui.end_row();

                    if app == CraftApp::PhotoCraft {
                        ui.label("Token kanala");
                        ui.horizontal(|ui| {
                            let b = ui.button("Novi token").on_hover_text(
                                "PhotoCraft traži token na kontrolnom kanalu. Novi token zamenjuje stari; aplikacija ga koristi od sledećeg pokretanja.",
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
        ui.label(RichText::new("Izmene se čuvaju u config.toml odmah: izbor čim ga napraviš, polja kad ih napustiš.").size(12.0).color(t.muted));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remaining_reads_well() {
        assert_eq!(remaining(10 * 60_000, 0), "još 10 min");
        assert_eq!(remaining(125 * 60_000, 0), "još 2 h 05 min");
        assert_eq!(remaining(30_000, 0), "još 1 min");
    }
}
