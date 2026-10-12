//! The Audit screen: what Orkestar wrote to its audit log (`audit.list`): every dangerous run,
//! every answer to an approval (or its timeout), installs, updates, rollbacks and new tokens.
//! Newest first; a task's id opens it.

use egui::{Align, Color32, FontId, Layout, RichText};
use orkestar_proto::ipc::AuditRecord;
use serde_json::Value;

use crate::shell::Action;
use crate::state::{Screen, UiState};
use crate::theme::TOKENS;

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
            AuditFilter::All => "Sve",
            AuditFilter::Dangerous => "Dangerous pokretanja",
            AuditFilter::Approvals => "Odobrenja",
            AuditFilter::Installs => "Instalacije i ažuriranja",
        }
    }

    pub fn shows(self, action: &str) -> bool {
        match self {
            AuditFilter::All => true,
            AuditFilter::Dangerous => action == "dangerous_run",
            AuditFilter::Approvals => action == "approval",
            AuditFilter::Installs => matches!(action, "install" | "update" | "install_cli" | "rollback"),
        }
    }
}

/// `2026-10-12 18:34 UTC` for unix ms (days to a civil date: Howard Hinnant's algorithm).
pub fn utc(ms: i64) -> String {
    let secs = ms.div_euclid(1000);
    let (days, rest) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02} {:02}:{:02} UTC", rest / 3600, (rest % 3600) / 60)
}

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("?")
}

fn app_name(v: &Value) -> String {
    let id = s(v, "app");
    id.parse::<orkestar_proto::CraftApp>().map_or_else(|_| id.to_owned(), |a| a.display_name().to_owned())
}

/// What a record says: its kind (with a color) and its details.
pub fn describe(r: &AuditRecord) -> (String, Color32, String) {
    let t = TOKENS;
    let d = &r.details;
    match r.action.as_str() {
        "dangerous_run" => {
            let apps: Vec<String> = d
                .get("apps")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(|a| a.parse::<orkestar_proto::CraftApp>().map_or_else(|_| a.to_owned(), |x| x.display_name().to_owned()))
                .collect();
            let source =
                d.get("source").and_then(Value::as_str).and_then(|x| x.parse::<orkestar_proto::PermissionSource>().ok()).map(|x| x.label_sr());
            (
                "Dangerously skip permissions".into(),
                t.danger,
                format!("{} · {}{}", s(d, "agent"), apps.join(" + "), source.map(|x| format!(" · {x}")).unwrap_or_default()),
            )
        }
        "approval" => {
            let (what, color) = match s(d, "decision") {
                "approved" => ("dozvoljeno", t.ok),
                "always" => ("uvek za zadatak", t.ok),
                "denied" => ("odbijeno", t.danger),
                "timed_out" => ("isteklo vreme, odbijeno", t.warn),
                other => (other, t.muted),
            };
            let by = d.get("by").and_then(Value::as_str).map(|b| format!(" ({b})")).unwrap_or_default();
            (format!("Odobrenje: {what}"), color, format!("{} {}{by}", app_name(d), s(d, "action")))
        }
        "install" | "update" | "install_cli" | "rollback" => {
            let kind = match r.action.as_str() {
                "install" => "Instalacija",
                "update" => "Ažuriranje",
                "install_cli" => "CLI",
                _ => "Vraćanje",
            };
            let ok = s(d, "result") == "ok";
            let versions = match d.get("from").and_then(Value::as_str) {
                Some(from) => format!("sa {from} na {}", s(d, "to")),
                None => s(d, "to").to_owned(),
            };
            let detail = format!("{} {versions}{}", app_name(d), if ok { String::new() } else { " · neuspešno".into() });
            (kind.into(), if ok { t.accent } else { t.danger }, detail)
        }
        "token" => ("Nov token".into(), t.muted, app_name(d)),
        other => (other.to_owned(), t.muted, d.to_string()),
    }
}

pub fn show(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    ui.horizontal(|ui| {
        ui.label(RichText::new("Audit").heading().strong());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.add_enabled(state.connection.is_connected(), egui::Button::new("Osveži")).clicked() {
                actions.push(Action::LoadAudit);
            }
            ui.label(RichText::new("Šta je Orkestar uradio bez pitanja ili uz tvoju odluku; najnovije prvo.").size(12.0).color(t.muted));
        });
    });
    ui.add_space(8.0);
    let options: Vec<(AuditFilter, &str, Option<&str>)> = AuditFilter::ALL.iter().map(|f| (*f, f.label(), None)).collect();
    if let Some(f) = crate::prompt_bar::segmented(ui, &options, state.audit_filter) {
        state.audit_filter = f;
    }
    ui.add_space(10.0);
    let Some(records) = state.audit.clone() else {
        ui.label(RichText::new("Učitavam audit…").color(t.muted));
        return;
    };
    let shown: Vec<&AuditRecord> = records.iter().filter(|r| state.audit_filter.shows(&r.action)).collect();
    if shown.is_empty() {
        ui.label(RichText::new("Nema zapisa.").color(t.muted));
        return;
    }
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        egui::Grid::new("orkestar-audit").num_columns(4).spacing([24.0, 8.0]).striped(true).show(ui, |ui| {
            for head in ["Vreme", "Šta", "Zadatak", "Detalji"] {
                ui.label(RichText::new(head).size(12.0).color(t.muted));
            }
            ui.end_row();
            for r in shown {
                let (kind, color, detail) = describe(r);
                ui.label(RichText::new(utc(r.ts)).font(FontId::monospace(11.5)).color(t.muted));
                if r.action == "dangerous_run" {
                    crate::danger_badge::danger_badge(ui, None);
                } else {
                    ui.label(RichText::new(kind).color(color));
                }
                match &r.task_id {
                    Some(id) => {
                        if ui.link(RichText::new(id).font(FontId::monospace(12.0))).on_hover_text("Otvara zadatak").clicked() {
                            state.open_task = Some(id.clone());
                            state.screen = Screen::Tasks;
                        }
                    }
                    None => {
                        ui.label(RichText::new("—").color(t.muted));
                    }
                }
                ui.label(detail);
                ui.end_row();
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn utc_dates() {
        assert_eq!(utc(0), "1970-01-01 00:00 UTC");
        assert_eq!(utc(1_791_830_051_000), "2026-10-12 18:34 UTC");
        assert_eq!(utc(951_782_400_000), "2000-02-29 00:00 UTC");
    }

    #[test]
    fn records_read_well() {
        let r = |action: &str, details: Value| AuditRecord { id: 1, ts: 0, action: action.into(), task_id: None, details };
        let (kind, _, detail) = describe(&r("dangerous_run", json!({"agent": "codex", "apps": ["vectorcraft"], "source": "explicit"})));
        assert_eq!((kind.as_str(), detail.as_str()), ("Dangerously skip permissions", "codex · VectorCraft · izabrano za zadatak"));
        let (kind, _, detail) = describe(&r("approval", json!({"app": "photocraft", "action": "file.close", "decision": "denied", "by": "desktop"})));
        assert_eq!((kind.as_str(), detail.as_str()), ("Odobrenje: odbijeno", "PhotoCraft file.close (desktop)"));
        let (kind, _, detail) = describe(&r("update", json!({"app": "vectorcraft", "from": "0.9.0", "to": "0.10.0", "result": "ok"})));
        assert_eq!((kind.as_str(), detail.as_str()), ("Ažuriranje", "VectorCraft sa 0.9.0 na 0.10.0"));
        let (_, _, detail) = describe(&r("install", json!({"app": "lightcraft", "from": null, "to": "0.6.0", "result": "failed"})));
        assert_eq!(detail, "LightCraft 0.6.0 · neuspešno");
        assert!(AuditFilter::Installs.shows("rollback") && !AuditFilter::Installs.shows("approval"));
        assert!(AuditFilter::Dangerous.shows("dangerous_run") && !AuditFilter::Dangerous.shows("token"));
    }
}
