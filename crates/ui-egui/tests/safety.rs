//! Dangerous runs in sight, „Zaustavi sve“, notifications and the Audit screen, with
//! `egui_kittest` and a fake daemon (an in-process `orkestar-ipc` server).

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Pravila).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use orkestar_ipc::{Ctx, Handler, Server, ServerHandle};
use orkestar_proto::ipc::{ApprovalRequest, PROTOCOL_VERSION, Push, TaskSummary};
use orkestar_proto::{CraftApp, TaskState};
use orkestar_ui_egui::OrkestarApp;
use orkestar_ui_egui::audit_screen::AuditFilter;
use orkestar_ui_egui::link::{DaemonLink, LinkConfig};
use orkestar_ui_egui::notify::Notice;
use orkestar_ui_egui::state::{Dialog, Screen, UiState};
use serde_json::{Value, json};

fn harness(app: OrkestarApp) -> Harness<'static, OrkestarApp> {
    Harness::builder().with_size(egui::vec2(1400.0, 1000.0)).build_ui_state(
        |ui, app: &mut OrkestarApp| {
            app.logic(ui.ctx());
            app.ui(ui);
        },
        app,
    )
}

fn until(h: &mut Harness<'static, OrkestarApp>, what: &str, done: impl Fn(&OrkestarApp) -> bool) {
    let started = Instant::now();
    loop {
        h.step();
        if done(h.state()) {
            h.run_steps(2);
            return;
        }
        assert!(started.elapsed() < Duration::from_secs(10), "{what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn task(id: &str, state: &str, permission: &str) -> Value {
    json!({"id": id, "kind": "agent", "state": state, "apps": ["vectorcraft"], "agent": "codex", "permission": permission,
        "title": format!("Zadatak {id}"), "created_at": 0, "started_at": 0, "finished_at": null})
}

#[derive(Clone)]
struct FakeDaemon {
    asked: Arc<Mutex<Vec<String>>>,
    notifications: bool,
}

impl Handler for FakeDaemon {
    fn handle(&self, _: &mut Ctx, method: &str, params: Value) -> Result<Value, String> {
        self.asked.lock().unwrap().push(method.to_owned());
        match method {
            "hello" => Ok(json!({"protocol": PROTOCOL_VERSION, "version": "test", "pid": 1})),
            "tasks.list" => Ok(json!([task("t1", "running", "dangerous"), task("t2", "running", "standard"), task("t3", "done", "dangerous")])),
            "apps.list" => {
                Ok(json!([{"app": "vectorcraft", "state": "running_with_channel", "installed": true, "path": "/Applications/VectorCraft.app",
                "version": "0.9.0", "running": true, "pid": 1, "control_port": 7979, "channel": "responds", "cli_version": null, "problem": null}]))
            }
            "doctor" => Ok(json!({"agents": [], "apps": [], "updates": [], "shell_api_vars": [], "daemon_api_vars": []})),
            "config.get" => match params["key"].as_str() {
                Some("ui.notifications") => Ok(json!({"value": self.notifications.to_string()})),
                _ => Err("nema".into()),
            },
            "updates.list" => Ok(json!([{"app": "vectorcraft", "installed": "0.9.0", "state": "update_available", "checked_at": 1, "error": null,
                "cached": true, "previous": null, "latest": {"tag": "v0.10.0", "version": "0.10.0", "name": null, "published_at": null,
                "url": null, "dmg": null, "cli_zip": null, "sums": null}}])),
            "tasks.cancel_all" => Ok(json!([task("t1", "cancelled", "dangerous"), task("t2", "cancelled", "standard")])),
            "audit.list" => Ok(json!([
                {"id": 5, "ts": 1_791_830_051_000_i64, "action": "update", "task_id": null,
                 "details": {"app": "vectorcraft", "from": "0.9.0", "to": "0.10.0", "result": "ok"}},
                {"id": 4, "ts": 1_791_830_000_000_i64, "action": "approval", "task_id": "t2",
                 "details": {"app": "vectorcraft", "action": "file.close", "decision": "denied", "by": "desktop"}},
                {"id": 3, "ts": 1_791_829_000_000_i64, "action": "dangerous_run", "task_id": "t1",
                 "details": {"agent": "codex", "apps": ["vectorcraft"], "source": "explicit"}},
                {"id": 2, "ts": 1_791_828_000_000_i64, "action": "install", "task_id": null,
                 "details": {"app": "lightcraft", "from": null, "to": "0.6.0", "result": "ok"}},
            ])),
            other => Err(format!("nepoznata metoda „{other}“")),
        }
    }
}

/// What a test is told: the notifications shown.
type Told = Arc<Mutex<Vec<Notice>>>;

fn start(notifications: bool) -> (tempfile::TempDir, FakeDaemon, ServerHandle, Harness<'static, OrkestarApp>, Told) {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("ork.sock");
    let server = Server::bind(&socket).unwrap();
    let handle = server.handle();
    let daemon = FakeDaemon { asked: Arc::default(), notifications };
    let served = daemon.clone();
    std::thread::spawn(move || server.run(served));
    let link =
        DaemonLink::spawn(LinkConfig { socket, client: "test".into(), starter: None, retry: Duration::from_millis(50) }, egui::Context::default());
    let told: Told = Arc::default();
    let sink = Arc::clone(&told);
    let app = OrkestarApp::new(UiState::default()).with_link(link).with_notifier(move |n: &Notice| sink.lock().unwrap().push(n.clone()));
    let mut h = harness(app);
    until(&mut h, "connected", |a| a.state.connection.is_connected() && a.state.tasks.len() == 3);
    (dir, daemon, handle, h, told)
}

fn summary(id: &str, state: &str) -> TaskSummary {
    serde_json::from_value(task(id, state, "dangerous")).unwrap()
}

#[test]
fn dangerous_runs_are_in_sight_and_stop_all_asks_first() {
    let (_dir, daemon, handle, mut h, _) = start(false);
    // The top bar counts the dangerous tasks still running; the card of the app it works in
    // shows the badge.
    until(&mut h, "apps", |a| a.state.apps.len() == 1);
    h.get_by_label("SKIP PERMISSIONS · 1");
    h.get_by_label("SKIP PERMISSIONS");

    // „Zaustavi sve“: the question first, then `tasks.cancel_all`.
    h.get_by_label("Zaustavi sve").click();
    h.run_steps(2);
    assert_eq!(h.state().state.dialog, Some(Dialog::StopAll));
    h.get_by_label("Zaustaviti sve zadatke (2)?");
    assert!(!daemon.asked.lock().unwrap().contains(&"tasks.cancel_all".to_owned()));
    h.get_by_role_and_label(Role::Button, "Zaustavi sve (2)").click();
    until(&mut h, "stopped", |a| a.state.notice.as_deref() == Some("Zaustavljeno zadataka: 2."));
    handle.stop();
}

#[test]
fn notifications_only_when_turned_on_and_without_document_content() {
    // Off (the default): nothing.
    let (_dir, _daemon, handle, mut h, told) = start(false);
    handle.push(&Push::Task(summary("t1", "done")));
    until(&mut h, "pushed", |a| a.state.tasks.iter().any(|t| t.id == "t1" && t.state == TaskState::Done));
    assert!(told.lock().unwrap().is_empty());
    handle.stop();

    // On: a task done, failed, limited, an approval waiting, a new release (once).
    let (_dir, daemon, handle, mut h, told) = start(true);
    until(&mut h, "release", |_| !told.lock().unwrap().is_empty());
    assert!(daemon.asked.lock().unwrap().contains(&"updates.list".to_owned()), "asked for the releases");
    handle.push(&Push::Task(summary("t1", "done")));
    handle.push(&Push::Task(summary("t2", "failed")));
    handle.push(&Push::Task(summary("t2", "limited")));
    handle.push(&Push::Approval(ApprovalRequest {
        id: 9,
        task_id: "t2".into(),
        app: CraftApp::VectorCraft,
        action: "file.close".into(),
        params: json!({"document": "tajni-ugovor.svg"}),
        reason: Some("Zatvara tajni-ugovor.svg bez čuvanja".into()),
        created_at: 0,
    }));
    until(&mut h, "notices", |_| told.lock().unwrap().len() == 5);
    let told = told.lock().unwrap().clone();
    let titles: Vec<&str> = told.iter().map(|n| n.title.as_str()).collect();
    assert_eq!(titles, ["Novo zvanično izdanje", "Zadatak je završen", "Zadatak nije uspeo", "Limit pretplate", "Čeka odobrenje"]);
    assert_eq!(told[1].body, "Zadatak t1 (VectorCraft · Codex)");
    assert_eq!(told[0].body, "VectorCraft 0.10.0 (instalirano 0.9.0); ažurira se na ekranu Ažuriranja.");
    assert!(told.iter().all(|n| !n.body.contains("tajni")), "never what is in a document: {told:?}");
    handle.stop();
}

#[test]
fn the_audit_screen() {
    let (_dir, _daemon, handle, mut h, _) = start(false);
    h.state_mut().state.screen = Screen::Audit;
    until(&mut h, "audit", |a| a.state.audit.as_ref().is_some_and(|r| r.len() == 4));
    h.get_by_label("2026-10-12 18:34 UTC");
    h.get_by_label("Ažuriranje");
    h.get_by_label("VectorCraft sa 0.9.0 na 0.10.0");
    h.get_by_label("Odobrenje: odbijeno");
    h.get_by_label("VectorCraft file.close (desktop)");
    h.get_by_label("codex · VectorCraft · izabrano za zadatak");
    h.get_by_label("Instalacija");
    // Filters.
    h.get_by_role_and_label(Role::Button, "Dangerous pokretanja").click();
    h.run_steps(2);
    assert_eq!(h.state().state.audit_filter, AuditFilter::Dangerous);
    assert!(h.query_by_label("Ažuriranje").is_none() && h.query_by_label("Odobrenje: odbijeno").is_none());
    h.get_by_label("codex · VectorCraft · izabrano za zadatak");
    h.get_by_role_and_label(Role::Button, "Instalacije i ažuriranja").click();
    h.run_steps(2);
    h.get_by_label("Instalacija");
    assert!(h.query_by_label("codex · VectorCraft · izabrano za zadatak").is_none());
    // A task's id opens it.
    h.get_by_role_and_label(Role::Button, "Sve").click();
    h.run_steps(2);
    h.get_by_label("t1").click();
    h.run_steps(2);
    assert_eq!((h.state().state.screen, h.state().state.open_task.as_deref()), (Screen::Tasks, Some("t1")));
    handle.stop();
}
