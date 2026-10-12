//! The Tasks screen with `egui_kittest`, linked to a fake daemon (an in-process `orkestar-ipc`
//! server): the stream by app, approvals, screenshots, files, cancel, continue, live state.

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Pravila).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use orkestar_ipc::{Ctx, Handler, Server};
use orkestar_proto::ipc::{PROTOCOL_VERSION, Push};
use orkestar_proto::{AgentEvent, TaskState};
use orkestar_ui_egui::OrkestarApp;
use orkestar_ui_egui::link::{DaemonLink, LinkConfig};
use orkestar_ui_egui::state::{Screen, UiState};
use serde_json::{Value, json};

fn harness(app: OrkestarApp) -> Harness<'static, OrkestarApp> {
    Harness::builder().with_size(egui::vec2(1400.0, 1100.0)).build_ui_state(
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
        assert!(started.elapsed() < Duration::from_secs(10), "{what}: {:#?}", h.state().state.detail.as_ref().map(|d| &d.info));
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn summary(id: &str, state: &str) -> Value {
    json!({"id": id, "kind": "agent", "state": state, "apps": ["vectorcraft"], "agent": "claude", "permission": "standard",
        "title": "Logo za Sarajevo Jazz", "created_at": 0, "started_at": 0, "finished_at": null})
}

#[derive(Clone)]
struct FakeDaemon {
    asked: Arc<Mutex<Vec<(String, Value)>>>,
    workdir: String,
    /// `t1` is finished (final text, session).
    finished: Arc<Mutex<bool>>,
}

impl Handler for FakeDaemon {
    fn handle(&self, _: &mut Ctx, method: &str, params: Value) -> Result<Value, String> {
        self.asked.lock().unwrap().push((method.to_owned(), params.clone()));
        let finished = *self.finished.lock().unwrap();
        match method {
            "hello" => Ok(json!({"protocol": PROTOCOL_VERSION, "version": "test", "pid": 1})),
            "tasks.list" => Ok(json!([summary("t1", "waiting_approval")])),
            "tasks.history" => {
                let mut row = summary("t1", "waiting_approval");
                row["usage"] = json!({"input_tokens": 12_400, "output_tokens": 830, "turns": 3});
                row["when"] = json!("12.10. 20:34");
                Ok(json!({"total": 1, "offset": 0, "tasks": [row]}))
            }
            "tasks.stats" => Ok(json!({"since": 0, "total": 1, "by_agent": [["claude", 1]], "by_app": [["vectorcraft", 1]], "done": 0,
                "failed": 0, "cancelled": 0, "active": 1, "limit_hits": 0})),
            "apps.list" => Ok(json!([])),
            "doctor" => Ok(json!({"agents": [], "apps": [], "updates": [], "shell_api_vars": [], "daemon_api_vars": []})),
            "config.get" => Err("nema".into()),
            "tasks.get" => {
                let id = params["id"].as_str().unwrap_or_default();
                let mut info = summary(id, if finished || id == "t2" { "done" } else { "waiting_approval" });
                for (k, v) in [
                    ("batch_id", json!(null)),
                    ("prompt", json!("Logo za Sarajevo Jazz: krug i slova, pa zatvori stari nacrt.")),
                    ("permission_source", json!("explicit")),
                    ("session_id", if finished { json!("sesija-1") } else { json!(null) }),
                    ("workdir", json!(self.workdir)),
                    ("final_text", if finished { json!("## Gotovo\n\nLogo je **izvezen** u `logo.svg`.") } else { json!(null) }),
                    ("error", json!(null)),
                    ("usage", json!(null)),
                    ("model", json!(null)),
                    ("max_turns", json!(null)),
                ] {
                    info[k] = v;
                }
                Ok(info)
            }
            "tasks.events" => Ok(json!([
                {"id": 1, "ts": 0, "event": {"type": "text", "text": "Počinjem logo."}},
                {"id": 2, "ts": 0, "event": {"type": "tool_call", "name": "app_execute", "input": {"app": "vectorcraft", "command": "file.new"}}},
                {"id": 3, "ts": 0, "event": {"type": "screenshot", "app": "vectorcraft", "path": format!("{}/snimci/01-vectorcraft.png", self.workdir)}},
                {"id": 4, "ts": 0, "event": {"type": "approval_needed", "request_id": "7", "app": "vectorcraft", "action": "file.close"}},
            ])),
            "approvals.list" => Ok(if finished || self.decided() {
                json!([])
            } else {
                json!([{"id": 7, "task_id": "t1", "app": "vectorcraft", "action": "file.close",
                    "params": {"document": "stari-nacrt.svg"}, "reason": "Zatvara „stari-nacrt.svg“ bez čuvanja.", "created_at": 0,
                    "decision": null, "decided_at": null}])
            }),
            "approvals.decide" => Ok(json!({"id": params["id"], "task_id": "t1", "app": "vectorcraft", "action": "file.close", "params": {},
                "reason": null, "created_at": 0, "decision": params["decision"], "decided_at": 1})),
            "tasks.cancel" => Ok(summary("t1", "cancelled")),
            "tasks.continue" => Ok(summary("t2", "queued")),
            other => Err(format!("nepoznata metoda „{other}“")),
        }
    }
}

impl FakeDaemon {
    fn decided(&self) -> bool {
        self.asked.lock().unwrap().iter().any(|(m, _)| m == "approvals.decide")
    }

    fn last(&self, method: &str) -> Option<Value> {
        self.asked.lock().unwrap().iter().rev().find(|(m, _)| m == method).map(|(_, p)| p.clone())
    }
}

fn png(path: &Path) {
    let image = egui::ColorImage::new([40, 20], vec![egui::Color32::from_rgb(10, 200, 30); 800]);
    std::fs::write(path, orkestar_ui_egui::control::encode_png(&image).unwrap()).unwrap();
}

#[test]
fn the_task_screen_end_to_end() {
    let dir = tempfile::tempdir().unwrap();
    let workdir = dir.path().join("zadaci/t1");
    std::fs::create_dir_all(workdir.join("snimci")).unwrap();
    png(&workdir.join("snimci/01-vectorcraft.png"));
    std::fs::write(workdir.join("logo.svg"), "<svg/>").unwrap();
    // `open` is a script that writes down what it was asked.
    let log = dir.path().join("open.log");
    let tool = dir.path().join("open");
    std::fs::write(&tool, format!("#!/bin/sh\necho \"$@\" >> '{}'\n", log.display())).unwrap();
    std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o755)).unwrap();

    let daemon = FakeDaemon { asked: Arc::default(), workdir: workdir.display().to_string(), finished: Arc::default() };
    let socket = dir.path().join("ork.sock");
    let server = Server::bind(&socket).unwrap();
    let handle = server.handle();
    let served = daemon.clone();
    std::thread::spawn(move || server.run(served));
    let link =
        DaemonLink::spawn(LinkConfig { socket, client: "test".into(), starter: None, retry: Duration::from_millis(50) }, egui::Context::default());
    let mut h = harness(OrkestarApp::new(UiState::default()).with_link(link).with_opener(&tool));
    until(&mut h, "connected", |a| a.state.connection.is_connected() && !a.state.tasks.is_empty());
    h.state_mut().state.screen = Screen::Tasks;
    until(&mut h, "history", |a| a.state.history.result.is_some());

    // Open the task from the history.
    h.get_by_label("Logo za Sarajevo Jazz").click();
    until(&mut h, "loaded", |a| a.state.detail.is_some());
    // Header: agent, mode, app, state.
    h.get_by_label("Logo za Sarajevo Jazz: krug i slova, pa zatvori stari nacrt.");
    h.get_by_role_and_label(Role::Label, "Standardno");
    assert!(h.query_all_by_label("čeka odobrenje").count() >= 1);
    // The stream, by app; a group folds.
    h.get_by_label("VectorCraft · 4 koraka");
    h.get_by_label("→ engine.execute file.new");
    h.get_by_label("Počinjem logo.");
    h.get_by_label("VectorCraft · 4 koraka").click();
    h.run_steps(3);
    assert!(h.query_by_label("→ engine.execute file.new").is_none(), "folded");

    // The approval card: what, where, with what; „Uvek za ovaj zadatak“.
    h.get_by_label("VectorCraft želi: file.close");
    h.get_by_label("Zatvara „stari-nacrt.svg“ bez čuvanja.");
    assert!(h.query_all(egui_kittest::kittest::By::new().label_contains("stari-nacrt.svg")).count() >= 2, "the params");
    h.get_by_role_and_label(Role::Button, "Uvek za ovaj zadatak").click();
    until(&mut h, "decided", |a| a.state.detail.as_ref().is_some_and(|d| d.approvals.is_empty()));
    assert_eq!(daemon.last("approvals.decide").unwrap(), json!({"id": 7, "decision": "always"}));

    // Screenshots: larger on a click.
    let shot = workdir.join("snimci/01-vectorcraft.png").display().to_string();
    until(&mut h, "thumbnail", |a| a.thumbs.loaded(&shot));
    h.get_by_label("01-vectorcraft.png").click();
    h.run_steps(2);
    assert_eq!(h.state().state.zoom.as_deref(), Some(shot.as_str()));
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    assert_eq!(h.state().state.zoom, None);

    // Files: shown in Finder.
    h.get_by_label("logo.svg");
    h.get_by_role_and_label(Role::Button, "Prikaži").click();
    h.run_steps(1);
    h.get_by_role_and_label(Role::Button, "Otvori u Finder-u").click();
    h.run_steps(1);
    let started = Instant::now();
    let opened = loop {
        let text = std::fs::read_to_string(&log).unwrap_or_default();
        if text.lines().count() >= 2 || started.elapsed() > Duration::from_secs(5) {
            break text;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    // Each runs on its own: in any order.
    let mut opened: Vec<&str> = opened.lines().collect();
    opened.sort_unstable();
    let (file, folder) = (format!("-R {}", workdir.join("logo.svg").display()), workdir.display().to_string());
    let mut expected = vec![file.as_str(), folder.as_str()];
    expected.sort_unstable();
    assert_eq!(opened, expected);

    // „Prebaci u…“: the Transfer screen, with the file as the source.
    h.get_by_role_and_label(Role::Button, "Prebaci u…").click();
    h.run_steps(2);
    assert_eq!(h.state().state.screen, orkestar_ui_egui::state::Screen::Transfer);
    assert_eq!(h.state().state.transfer.file, Some(workdir.join("logo.svg").display().to_string()));
    h.state_mut().state.screen = orkestar_ui_egui::state::Screen::Tasks;
    h.run_steps(2);

    // Cancel.
    h.get_by_role_and_label(Role::Button, "Otkaži").click();
    until(&mut h, "cancel", |_| daemon.last("tasks.cancel").is_some());
    assert_eq!(daemon.last("tasks.cancel").unwrap(), json!({"id": "t1"}));

    // Live: the task ends; the window loads its final text (markdown) and offers „Nastavi“.
    *daemon.finished.lock().unwrap() = true;
    let mut done: orkestar_proto::ipc::TaskSummary = serde_json::from_value(summary("t1", "done")).unwrap();
    done.finished_at = Some(1);
    handle.push(&Push::Task(done));
    handle.push(&Push::Event { task_id: "t1".into(), event: AgentEvent::Done { ok: true, final_text: None } });
    until(&mut h, "final text", |a| a.state.detail.as_ref().is_some_and(|d| d.info.final_text.is_some()));
    assert_eq!(h.state().state.detail.as_ref().unwrap().info.summary.state, TaskState::Done);
    h.get_by_label("Gotovo");
    assert!(h.query_by_role_and_label(Role::Button, "Otkaži").is_none(), "nothing to cancel");
    let field = h.get_by_role(Role::TextInput);
    field.focus();
    h.run_steps(1);
    h.get_by_role(Role::TextInput).type_text("Dodaj senku");
    h.run_steps(1);
    h.get_by_role_and_label(Role::Button, "Nastavi").click();
    until(&mut h, "continued", |a| a.state.open_task.as_deref() == Some("t2"));
    assert_eq!(daemon.last("tasks.continue").unwrap(), json!({"id": "t1", "prompt": "Dodaj senku"}));
    until(&mut h, "t2 loaded", |a| a.state.detail.as_ref().is_some_and(|d| d.id() == "t2"));
    assert!(h.state().state.tasks.iter().any(|t| t.id == "t2"));
    handle.stop();
}

#[test]
fn the_demo_tasks_the_dangerous_badge_and_markdown() {
    let mut h = harness(OrkestarApp::demo());
    h.state_mut().state.screen = Screen::Tasks;
    h.state_mut().state.open_task = Some("dmo002".into());
    h.run_steps(4);
    // Dangerous: the mode and the red badge in the header (and the count on top).
    h.get_by_role_and_label(Role::Label, "Dangerously skip permissions");
    h.get_by_label("SKIP PERMISSIONS");
    h.get_by_label("SKIP PERMISSIONS · 1");
    // A finished task: the final text as markdown, its files, and „Nastavi“.
    h.state_mut().state.open_task = Some("dmo000".into());
    h.run_steps(4);
    h.get_by_label("Poster je gotov");
    assert_eq!(h.query_all_by_label("poster.png").count(), 2, "the file list and the final text");
    h.get_by_label("2,4 MB");
    h.get_by_role_and_label(Role::Button, "Nastavi");
    // Nothing reaches a daemon in the demo: the screen says so.
    h.get_by_role(Role::TextInput).focus();
    h.run_steps(1);
    h.get_by_role(Role::TextInput).type_text("Druga boja");
    h.run_steps(1);
    h.get_by_role_and_label(Role::Button, "Nastavi").click();
    h.run_steps(2);
    h.get_by_label("primer stanja: ništa se ne pokreće");
}
