//! The Audit screen, after the redesign (`08-audit`): what CraftCrew wrote to its audit log
//! (`audit.list`): every dangerous run, every answer to an approval (or its timeout), installs,
//! updates, rollbacks, apps it quit, new tokens. Filter chips with counts and a search; a table
//! grouped by day, each event in words with an icon, a type badge, its task (which opens it) and the
//! time; newest first, a few days at a time.

use craftcrew_proto::ipc::AuditRecord;
use egui::{Align, Color32, CornerRadius, Frame, Layout, Margin, Rect, Sense, Shape, Stroke, Vec2, vec2};
use serde_json::Value;

use crate::icons::{self, Icon};
use crate::kit::{self, Button, Chip, Mark, Tone};
use crate::shell::Action;
use crate::state::{Screen, UiState};
use crate::theme::{TOKENS, font, mix};

/// Days shown before "Show N more from …".
const DAYS_SHOWN: usize = 3;
const ROW_HEIGHT: f32 = 40.0;

/// Which records the screen shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AuditFilter {
    #[default]
    All,
    Dangerous,
    Approvals,
    Installs,
}

impl AuditFilter {
    pub const ALL: [AuditFilter; 4] = [AuditFilter::All, AuditFilter::Dangerous, AuditFilter::Approvals, AuditFilter::Installs];

    pub const fn label(self) -> &'static str {
        match self {
            AuditFilter::All => "All",
            AuditFilter::Dangerous => "Dangerous runs",
            AuditFilter::Approvals => "Approvals",
            AuditFilter::Installs => "Installs and updates",
        }
    }

    const fn icon(self) -> Option<Icon> {
        match self {
            AuditFilter::All => None,
            AuditFilter::Dangerous => Some(Icon::Alert),
            AuditFilter::Approvals => Some(Icon::Check),
            AuditFilter::Installs => Some(Icon::Download),
        }
    }

    pub fn shows(self, action: &str) -> bool {
        match self {
            AuditFilter::All => true,
            AuditFilter::Dangerous => action == "dangerous_run",
            AuditFilter::Approvals => action == "approval",
            AuditFilter::Installs => matches!(action, "install" | "update" | "install_cli" | "rollback" | "build"),
        }
    }
}

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("?")
}

fn app_name(v: &Value) -> String {
    let id = s(v, "app");
    id.parse::<craftcrew_proto::CraftApp>().map_or_else(|_| id.to_owned(), |a| a.display_name().to_owned())
}

/// `codex` → `Codex`.
fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect())
}

/// One record in words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub icon: Icon,
    /// The icon's colour and the type badge's; danger titles are red too.
    pub tone: Tone,
    pub title: String,
    /// Quiet, after the title.
    pub detail: String,
    /// The type badge.
    pub kind: String,
}

/// Who did it: the program that asked (`by`) and, when a task's agent started it, the task.
fn by(d: &Value) -> String {
    match (d.get("by").and_then(Value::as_str), d.get("by_task").and_then(Value::as_str)) {
        (Some(by), Some(task)) => format!("by {by} (task {task})"),
        (Some(by), None) => format!("by {by}"),
        _ => String::new(),
    }
}

/// What a record says, for people.
pub fn describe(r: &AuditRecord) -> Event {
    let d = &r.details;
    let event = |icon, tone, title: String, detail: String, kind: &str| Event { icon, tone, title, detail, kind: kind.to_owned() };
    match r.action.as_str() {
        "dangerous_run" => {
            let apps: Vec<String> = d
                .get("apps")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(|a| a.parse::<craftcrew_proto::CraftApp>().map_or_else(|_| a.to_owned(), |x| x.display_name().to_owned()))
                .collect();
            let source = d.get("source").and_then(Value::as_str).and_then(|x| x.parse::<craftcrew_proto::PermissionSource>().ok()).map(|x| x.label());
            let agent = d.get("agent").and_then(Value::as_str).map_or_else(|| "An agent".to_owned(), capitalized);
            let title =
                if apps.is_empty() { format!("{agent} ran without asking") } else { format!("{agent} ran in {} without asking", apps.join(" + ")) };
            event(Icon::Alert, crate::danger_badge::TONE, title, source.unwrap_or_default().to_owned(), crate::danger_badge::SKIP)
        }
        "approval" => {
            let (what, tone, icon) = match s(d, "decision") {
                "approved" => ("Allowed", Tone::Success, Icon::Check),
                "always" => ("Allowed for the task", Tone::Success, Icon::Check),
                "denied" => ("Denied", Tone::Danger, Icon::X),
                "timed_out" => ("Timed out, denied", Tone::Warning, Icon::Clock),
                other => (other, Tone::Neutral, Icon::Info),
            };
            event(icon, tone, format!("{what}: {} {}", app_name(d), s(d, "action")), by(d), "Approval")
        }
        // A task in Dangerous mode restarted an app that was open without its channel.
        "app_restart" => {
            let failed = d.get("error").and_then(Value::as_str);
            let detail = match failed {
                None => "it was open without the control channel · it quit the regular way".to_owned(),
                Some(e) => format!("it was open without the control channel · {e}"),
            };
            let title = if failed.is_some() {
                format!("{} could not be restarted", app_name(d))
            } else {
                format!("{} restarted without asking", app_name(d))
            };
            event(Icon::Alert, crate::danger_badge::TONE, title, detail, "App restart")
        }
        // A setting that decides what agents may do without asking was changed.
        "permission_setting" => {
            let shown = |key: &str| d.get(key).and_then(Value::as_str).unwrap_or("not set");
            let dangerous = shown("to") == "dangerous" || (s(d, "key") == "confirm_dangerous" && shown("to") == "false");
            let tone = if dangerous { crate::danger_badge::TONE } else { Tone::Neutral };
            event(Icon::Lock, tone, format!("{}: {} → {}", s(d, "key"), shown("from"), shown("to")), by(d), "Permission setting")
        }
        "install" | "update" | "install_cli" | "rollback" | "build" => {
            let ok = s(d, "result") == "ok";
            let app = app_name(d);
            let (done, failed, kind, icon) = match r.action.as_str() {
                "install" => ("installed", "install failed", "Install", Icon::Download),
                "update" => ("updated", "update failed", "Update", Icon::Download),
                "install_cli" => ("CLI installed", "CLI install failed", "CLI", Icon::Terminal),
                "rollback" => ("rolled back", "rollback failed", "Rollback", Icon::Undo),
                _ => ("built from source", "build failed", "Build", Icon::Wand),
            };
            let versions = match d.get("from").and_then(Value::as_str) {
                Some(from) => format!("{from} → {}", s(d, "to")),
                None => s(d, "to").to_owned(),
            };
            if ok {
                event(icon, Tone::Info, format!("{app} {done}"), versions, kind)
            } else {
                event(Icon::XCircle, Tone::Danger, format!("{app} {failed}"), versions, &format!("{kind} failed"))
            }
        }
        "app_stop" => {
            let stopped = s(d, "outcome") == "stopped" || d.get("outcome").is_none();
            let mut detail = vec!["started by CraftCrew".to_owned()];
            if let Some(pid) = d.get("pid").and_then(Value::as_u64) {
                detail.push(format!("pid {pid}"));
            }
            if d.get("force").and_then(Value::as_bool) == Some(true) {
                detail.push("forced".into());
            }
            if let Some(message) = d.get("message").and_then(Value::as_str) {
                detail.push(message.to_owned());
            }
            let title = if stopped { format!("{} stopped", app_name(d)) } else { format!("{} still open", app_name(d)) };
            event(Icon::Stop, if stopped { Tone::Neutral } else { Tone::Warning }, title, detail.join(" · "), "App stop")
        }
        "token" => event(Icon::Lock, Tone::Neutral, format!("New {} token", app_name(d)), kit::short_name(s(d, "path")).to_owned(), "Token"),
        "tts_key" => {
            if s(d, "action") == "clear" {
                event(Icon::Lock, Tone::Neutral, "ElevenLabs key removed".into(), String::new(), "Narrator key")
            } else {
                event(Icon::Lock, Tone::Neutral, "ElevenLabs key saved".into(), s(d, "masked").to_owned(), "Narrator key")
            }
        }
        "narrate" => {
            let chars = d.get("chars").and_then(Value::as_u64).map(|c| format!("{c} characters")).unwrap_or_default();
            let detail =
                [s(d, "provider"), s(d, "voice"), chars.as_str()].into_iter().filter(|x| !x.is_empty() && *x != "?").collect::<Vec<_>>().join(" · ");
            event(Icon::Bell, Tone::Neutral, "Narration recorded".into(), detail, "Narration")
        }
        "exchange_clean" => {
            let files = d.get("files").and_then(Value::as_u64).unwrap_or(0);
            let days = d.get("older_than_days").and_then(Value::as_u64).map(|n| format!(" · older than {n} days")).unwrap_or_default();
            event(Icon::Trash, Tone::Neutral, "Exchange folder cleaned".into(), format!("{files} files{days}"), "Cleanup")
        }
        other => event(Icon::Info, Tone::Neutral, other.replace('_', " "), d.to_string(), other),
    }
}

/// The column widths of the table: event, type, task, time.
fn columns(width: f32) -> [f32; 4] {
    let time = 96.0;
    let task = (width * 0.17).max(110.0);
    let kind = (width * 0.19).max(150.0);
    [(width - time - task - kind).max(160.0), kind, task, time]
}

pub fn show(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    kit::page_header(ui, "Audit", Some("What CraftCrew did without asking or on your decision · newest first"), |ui| {
        if ui.add_enabled(state.connection.is_connected(), Button::ghost("Refresh").icon(Icon::Refresh)).clicked() {
            actions.push(Action::LoadAudit);
        }
    });
    let records = state.audit.clone().unwrap_or_default();
    let search_id = egui::Id::new("craftcrew-audit-search");
    let mut query: String = ui.data(|d| d.get_temp(search_id)).unwrap_or_default();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        for f in AuditFilter::ALL {
            let count = records.iter().filter(|r| f.shows(&r.action)).count();
            let mut chip = Chip::new(f.label()).count(count).selected(state.audit_filter == f);
            if let Some(icon) = f.icon() {
                chip = if f == AuditFilter::Dangerous { chip.icon_colored(icon, crate::danger_badge::look().strong) } else { chip.icon(icon) };
            }
            if ui.add(chip).clicked() {
                state.audit_filter = f;
            }
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            Frame::NONE
                .fill(t.raised)
                .stroke(Stroke::new(1.0, t.line_strong))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::symmetric(10, 0))
                .show(ui, |ui| {
                    ui.set_height(32.0);
                    ui.set_width(260.0);
                    // Left to right inside the row's right-to-left end: the icon first.
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        icons::show(ui, Icon::Search, 16.0, t.faint);
                        ui.add(
                            egui::TextEdit::singleline(&mut query)
                                .id_salt("audit-search")
                                .hint_text(kit::text("Filter by app or task", font::body(), t.faint))
                                .frame(Frame::NONE)
                                .font(font::body())
                                .desired_width(220.0),
                        );
                    });
                });
        });
    });
    ui.data_mut(|d| d.insert_temp(search_id, query.clone()));
    ui.add_space(14.0);
    if let Some(error) = state.audit_error.clone().filter(|_| state.audit.as_ref().is_none_or(Vec::is_empty)) {
        // Nothing to show and the last ask failed: say so; "Retry" asks again.
        if kit::load_error(ui, &error) {
            state.audit_error = None;
            state.audit = None;
        }
        return;
    }
    if state.audit.is_none() {
        ui.label(kit::text("Loading the audit log…", font::body(), t.muted));
        return;
    }
    let q = query.trim().to_lowercase();
    let shown: Vec<(&AuditRecord, Event)> = records
        .iter()
        .filter(|r| state.audit_filter.shows(&r.action))
        .map(|r| (r, describe(r)))
        .filter(|(r, e)| {
            q.is_empty()
                || e.title.to_lowercase().contains(&q)
                || e.detail.to_lowercase().contains(&q)
                || r.task_id.as_deref().is_some_and(|id| id.to_lowercase().contains(&q))
        })
        .collect();
    if shown.is_empty() {
        kit::card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            kit::empty_state(ui, Icon::Shield, "No records", "Nothing CraftCrew did matches these filters.");
        });
        return;
    }
    // By day of the computer's own time zone, newest first.
    let clock = state.clock.clone();
    let mut days: Vec<(i64, Vec<(&AuditRecord, Event)>)> = Vec::new();
    for (r, e) in shown {
        let day = clock.day(r.ts);
        match days.last_mut() {
            Some((d, rows)) if *d == day => rows.push((r, e)),
            _ => days.push((day, vec![(r, e)])),
        }
    }
    let today = clock.day(crate::clock::now_ms());
    let days_id = egui::Id::new("craftcrew-audit-days");
    let mut days_shown: usize = ui.data(|d| d.get_temp(days_id)).unwrap_or(DAYS_SHOWN);
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        Frame::NONE.fill(t.panel).stroke(Stroke::new(1.0, t.line)).corner_radius(CornerRadius::same(12)).inner_margin(Margin::symmetric(0, 4)).show(
            ui,
            |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 0.0;
                let width = ui.available_width() - 48.0;
                let cols = columns(width);
                // The header.
                row(ui, 34.0, None, |ui| {
                    for (title, w) in ["Event", "Type", "Task", "Time"].into_iter().zip(cols) {
                        cell(ui, w, |ui| {
                            kit::caption(ui, title);
                        });
                    }
                });
                for (day, rows) in days.iter().take(days_shown) {
                    // The day's band.
                    row(ui, 30.0, Some(mix(t.raised, t.panel, 0.55)), |ui| {
                        ui.label(kit::text(crate::clock::day_label(*day, today), font::body_strong(), t.text));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let n = rows.len();
                            ui.label(kit::text(if n == 1 { "1 event".to_owned() } else { format!("{n} events") }, font::small(), t.faint));
                        });
                    });
                    for (i, (r, e)) in rows.iter().enumerate() {
                        if i > 0 {
                            let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
                            ui.painter().rect_filled(line.shrink2(vec2(24.0, 0.0)), CornerRadius::ZERO, t.line);
                        }
                        event_row(ui, state, r, e, cols);
                    }
                }
                if let Some((day, rows)) = days.get(days_shown) {
                    let (year_less, _) = crate::clock::day_label(*day, today)
                        .split_once(" 20")
                        .map_or((crate::clock::day_label(*day, today), ""), |(a, b)| (a.to_owned(), b));
                    let label =
                        format!("Show {} more from {}", rows.len(), year_less.trim_start_matches("Today · ").trim_start_matches("Yesterday · "));
                    ui.add_space(4.0);
                    ui.vertical_centered(|ui| {
                        if ui.add(Button::ghost(label).icon(Icon::ChevronDown).small()).clicked() {
                            days_shown += 1;
                        }
                    });
                    ui.add_space(4.0);
                }
            },
        );
    });
    ui.data_mut(|d| d.insert_temp(days_id, days_shown));
}

/// A table row of `height`, 24 in from the card's sides, with an optional band colour.
fn row(ui: &mut egui::Ui, height: f32, band: Option<Color32>, content: impl FnOnce(&mut egui::Ui)) -> egui::Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    if let Some(band) = band {
        ui.painter().rect_filled(rect, CornerRadius::ZERO, band);
    }
    let inner = rect.shrink2(vec2(24.0, 0.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(inner).layout(Layout::left_to_right(Align::Center)), content);
    response
}

/// A cell of `width` in a row.
fn cell(ui: &mut egui::Ui, width: f32, content: impl FnOnce(&mut egui::Ui)) {
    ui.allocate_ui_with_layout(vec2(width, ui.available_height()), Layout::left_to_right(Align::Center), |ui| {
        ui.set_width(width);
        ui.spacing_mut().item_spacing.x = 10.0;
        content(ui);
    });
}

/// One event: its icon and words, its type, its task, its time.
fn event_row(ui: &mut egui::Ui, state: &mut UiState, r: &AuditRecord, e: &Event, cols: [f32; 4]) {
    let t = TOKENS;
    let hover = ui.painter().add(Shape::Noop);
    let danger = e.tone == Tone::Danger;
    let response = row(ui, ROW_HEIGHT, None, |ui| {
        cell(ui, cols[0], |ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::hover());
            ui.painter().circle_filled(rect.center(), 13.0, e.tone.soft(t.panel));
            icons::paint(ui.painter(), Rect::from_center_size(rect.center(), Vec2::splat(14.0)), e.icon, e.tone.color(), 1.7);
            ui.label(kit::text(&e.title, font::body_strong(), if danger { mix(t.danger, Color32::WHITE, 0.75) } else { t.text }));
            if !e.detail.is_empty() {
                ui.add(egui::Label::new(kit::text(&e.detail, font::small(), t.faint)).truncate());
            }
        });
        cell(ui, cols[1], |ui| {
            kit::badge(ui, e.tone, Mark::Dot, &e.kind);
        });
        cell(ui, cols[2], |ui| match &r.task_id {
            Some(id) => {
                let link = ui.add(egui::Label::new(kit::text(id, font::mono(), t.muted)).sense(Sense::click()));
                link.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Link, true, id));
                if link.on_hover_text("Opens the task").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    state.open_task = Some(id.clone());
                    state.screen = Screen::Tasks;
                }
            }
            None => {
                ui.label(kit::text("–", font::body(), t.faint));
            }
        });
        cell(ui, cols[3], |ui| {
            // Local time, as everywhere in the window; the record's moment in UTC on hover.
            ui.label(kit::text(state.clock.time(r.ts), font::mono(), t.muted)).on_hover_text(state.clock.hover(r.ts));
        });
    });
    if ui.rect_contains_pointer(response.rect) {
        ui.painter().set(hover, Shape::rect_filled(response.rect, CornerRadius::ZERO, mix(t.raised, t.panel, 0.5)));
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn records_read_well() {
        let r = |action: &str, details: Value| AuditRecord { id: 1, ts: 0, action: action.into(), task_id: None, details };
        let e = describe(&r("dangerous_run", json!({"agent": "codex", "apps": ["vectorcraft"], "source": "explicit"})));
        assert_eq!(
            (e.title.as_str(), e.detail.as_str(), e.kind.as_str(), e.tone),
            ("Codex ran in VectorCraft without asking", "chosen for the task", "Skip permissions", Tone::Danger)
        );
        let e = describe(&r("approval", json!({"app": "photocraft", "action": "file.close", "decision": "denied", "by": "desktop"})));
        assert_eq!((e.title.as_str(), e.detail.as_str()), ("Denied: PhotoCraft file.close", "by desktop"));
        let e = describe(&r(
            "approval",
            json!({"app": "photocraft", "action": "file.close", "decision": "approved", "by": "craftcrew", "by_task": "ab12cd"}),
        ));
        assert_eq!((e.title.as_str(), e.detail.as_str()), ("Allowed: PhotoCraft file.close", "by craftcrew (task ab12cd)"));
        let e =
            describe(&r("permission_setting", json!({"key": "default_permission", "from": "standard", "to": "dangerous", "by": "craftcrew-app"})));
        assert_eq!(
            (e.title.as_str(), e.detail.as_str(), e.kind.as_str(), e.tone),
            ("default_permission: standard → dangerous", "by craftcrew-app", "Permission setting", Tone::Danger)
        );
        let e =
            describe(&r("permission_setting", json!({"key": "apps.photocraft.default_permission", "from": "read", "to": null, "by": "craftcrew"})));
        assert_eq!((e.title.as_str(), e.tone), ("apps.photocraft.default_permission: read → not set", Tone::Neutral));
        let e = describe(&r(
            "app_restart",
            json!({"app": "photocraft", "mode": "dangerous", "asked": false, "why": "open without the control channel", "result": "ok", "error": null}),
        ));
        assert_eq!(
            (e.title.as_str(), e.detail.as_str(), e.kind.as_str(), e.tone),
            ("PhotoCraft restarted without asking", "it was open without the control channel · it quit the regular way", "App restart", Tone::Danger)
        );
        let e = describe(&r("update", json!({"app": "vectorcraft", "from": "0.9.0", "to": "0.10.0", "result": "ok"})));
        assert_eq!((e.title.as_str(), e.detail.as_str(), e.kind.as_str()), ("VectorCraft updated", "0.9.0 → 0.10.0", "Update"));
        let e = describe(&r("update", json!({"app": "vectorcraft", "from": "0.12.0", "to": "0.14.0", "result": "failed"})));
        assert_eq!((e.title.as_str(), e.kind.as_str(), e.tone), ("VectorCraft update failed", "Update failed", Tone::Danger));
        let e = describe(&r("install", json!({"app": "lightcraft", "from": null, "to": "0.6.0", "result": "ok"})));
        assert_eq!((e.title.as_str(), e.detail.as_str()), ("LightCraft installed", "0.6.0"));
        let e = describe(&r(
            "app_stop",
            json!({"app": "vectorcraft", "pid": 17782, "reason": "started_by_craftcrew", "force": false, "outcome": "stopped", "message": null}),
        ));
        assert_eq!((e.title.as_str(), e.detail.as_str(), e.kind.as_str()), ("VectorCraft stopped", "started by CraftCrew · pid 17782", "App stop"));
        assert!(AuditFilter::Installs.shows("rollback") && !AuditFilter::Installs.shows("approval"));
        assert!(AuditFilter::Dangerous.shows("dangerous_run") && !AuditFilter::Dangerous.shows("token"));
    }
}
