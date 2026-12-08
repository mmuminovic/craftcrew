//! Dangerous runs in sight, "Stop all", notifications and the Audit screen, with
//! `egui_kittest` and a fake daemon (an in-process `craftcrew-ipc` server).

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use craftcrew_ipc::{Ctx, Handler, Server, ServerHandle};
use craftcrew_proto::ipc::{ApprovalRequest, PROTOCOL_VERSION, Push, TaskSummary};
use craftcrew_proto::{CraftApp, TaskState};
use craftcrew_ui_egui::CraftCrewApp;
use craftcrew_ui_egui::audit_screen::AuditFilter;
use craftcrew_ui_egui::link::{DaemonLink, LinkConfig};
use craftcrew_ui_egui::notify::Notice;
use craftcrew_ui_egui::state::{Dialog, Screen, UiState};
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use serde_json::{Value, json};

fn harness(app: CraftCrewApp) -> Harness<'static, CraftCrewApp> {
    Harness::builder().with_size(egui::vec2(1400.0, 1000.0)).build_ui_state(
        |ui, app: &mut CraftCrewApp| {
            app.logic(ui.ctx());
            app.ui(ui);
        },
        app,
    )
}

fn until(h: &mut Harness<'static, CraftCrewApp>, what: &str, done: impl Fn(&CraftCrewApp) -> bool) {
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
        "title": format!("Task {id}"), "created_at": 0, "started_at": 0, "finished_at": null})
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
                _ => Err("none".into()),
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
            other => Err(format!("unknown method \"{other}\"")),
        }
    }
}

/// What a test is told: the notifications shown.
type Told = Arc<Mutex<Vec<Notice>>>;

fn start(notifications: bool) -> (tempfile::TempDir, FakeDaemon, ServerHandle, Harness<'static, CraftCrewApp>, Told) {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("craftcrew.sock");
    let server = Server::bind(&socket).unwrap();
    let handle = server.handle();
    let daemon = FakeDaemon { asked: Arc::default(), notifications };
    let served = daemon.clone();
    std::thread::spawn(move || server.run(served));
    let link =
        DaemonLink::spawn(LinkConfig { socket, client: "test".into(), starter: None, retry: Duration::from_millis(50) }, egui::Context::default());
    let told: Told = Arc::default();
    let sink = Arc::clone(&told);
    let app = CraftCrewApp::new(UiState::default()).with_link(link).with_notifier(move |n: &Notice| sink.lock().unwrap().push(n.clone()));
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
    h.get_by_label("Standard · 1 skip");
    h.get_by_label("Skip permissions");

    // "Stop all": the question first, then `tasks.cancel_all`.
    h.get_by_role_and_label(Role::Button, "Stop all").click();
    h.run_steps(2);
    assert_eq!(h.state().state.dialog, Some(Dialog::StopAll));
    h.get_by_label("Stop all tasks (2)?");
    assert!(!daemon.asked.lock().unwrap().contains(&"tasks.cancel_all".to_owned()));
    h.get_by_role_and_label(Role::Button, "Stop all (2)").click();
    until(&mut h, "stopped", |a| a.state.notices.last_text() == Some("Tasks stopped: 2."));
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
        subject: CraftApp::VectorCraft.into(),
        action: "file.close".into(),
        params: json!({"document": "secret-contract.svg"}),
        reason: Some("Closes secret-contract.svg without saving".into()),
        created_at: 0,
    }));
    until(&mut h, "notices", |_| told.lock().unwrap().len() == 5);
    let told = told.lock().unwrap().clone();
    let titles: Vec<&str> = told.iter().map(|n| n.title.as_str()).collect();
    assert_eq!(titles, ["New official release", "Task done", "Task failed", "Plan limit", "Waiting for approval"]);
    assert_eq!(told[1].body, "Task t1 (VectorCraft · Codex)");
    assert_eq!(told[0].body, "VectorCraft 0.10.0 (installed 0.9.0); update it on the Updates screen.");
    assert!(told.iter().all(|n| !n.body.contains("secret")), "never what is in a document: {told:?}");
    handle.stop();
}

#[test]
fn the_audit_screen() {
    let (_dir, _daemon, handle, mut h, _) = start(false);
    h.state_mut().state.screen = Screen::Audit;
    until(&mut h, "audit", |a| a.state.audit.as_ref().is_some_and(|r| r.len() == 4));
    // By day; each event in words, its type and time. The time is the computer's own: the
    // records are from 18:34 UTC, which is 20:34 two hours east.
    h.state_mut().state.clock = craftcrew_ui_egui::clock::Clock::fixed(2);
    h.run_steps(2);
    h.get_by_label("12 Oct 2026");
    h.get_by_label("4 events");
    h.get_by_label("20:34");
    assert!(h.query_by_label("18:34").is_none(), "not UTC");
    h.get_by_label("TIME");
    assert!(h.query_by_label_contains("UTC").is_none(), "UTC is on hover only");
    // Nine hours east the same records are already on the next day.
    h.state_mut().state.clock = craftcrew_ui_egui::clock::Clock::fixed(9);
    h.run_steps(2);
    h.get_by_label("13 Oct 2026");
    h.get_by_label("03:34");
    assert!(h.query_by_label("12 Oct 2026").is_none());
    h.state_mut().state.clock = craftcrew_ui_egui::clock::Clock::fixed(2);
    h.run_steps(2);
    h.get_by_label("Update");
    h.get_by_label("VectorCraft updated");
    h.get_by_label("0.9.0 → 0.10.0");
    h.get_by_label("Denied: VectorCraft file.close");
    h.get_by_label("by desktop");
    h.get_by_label("Codex ran in VectorCraft without asking");
    h.get_by_label("chosen for the task");
    h.get_by_label("Install");
    // Filters.
    h.get_by_role_and_label(Role::Button, "Dangerous runs").click();
    h.run_steps(2);
    assert_eq!(h.state().state.audit_filter, AuditFilter::Dangerous);
    assert!(h.query_by_label("Update").is_none() && h.query_by_label("Denied: VectorCraft file.close").is_none());
    h.get_by_label("Codex ran in VectorCraft without asking");
    h.get_by_role_and_label(Role::Button, "Installs and updates").click();
    h.run_steps(2);
    h.get_by_label("Install");
    assert!(h.query_by_label("Codex ran in VectorCraft without asking").is_none());
    // A task's id opens it.
    h.get_by_role_and_label(Role::Button, "All").click();
    h.run_steps(2);
    h.get_by_label("t1").click();
    h.run_steps(2);
    assert_eq!((h.state().state.screen, h.state().state.open_task.as_deref()), (Screen::Tasks, Some("t1")));
    handle.stop();
}
