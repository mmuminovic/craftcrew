//! The Tasks screen with `egui_kittest`, linked to a fake daemon (an in-process `craftcrew-ipc`
//! server): the stream by app, approvals, screenshots, files, cancel, continue, live state.

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use craftcrew_ipc::{Ctx, Handler, Server};
use craftcrew_proto::ipc::{PROTOCOL_VERSION, Push};
use craftcrew_proto::{AgentEvent, TaskState};
use craftcrew_ui_egui::CraftCrewApp;
use craftcrew_ui_egui::link::{DaemonLink, LinkConfig};
use craftcrew_ui_egui::state::{Screen, UiState};
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use serde_json::{Value, json};

fn harness(app: CraftCrewApp) -> Harness<'static, CraftCrewApp> {
    Harness::builder().with_size(egui::vec2(1400.0, 1100.0)).build_ui_state(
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
        assert!(started.elapsed() < Duration::from_secs(10), "{what}: {:#?}", h.state().state.detail.as_ref().map(|d| &d.info));
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn summary(id: &str, state: &str) -> Value {
    json!({"id": id, "kind": "agent", "state": state, "apps": ["vectorcraft"], "agent": "claude", "permission": "standard",
        "title": "Logo for Sarajevo Jazz", "created_at": 0, "started_at": 0, "finished_at": null})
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
            "config.get" => Err("none".into()),
            "tasks.get" => {
                let id = params["id"].as_str().unwrap_or_default();
                let mut info = summary(id, if finished || id == "t2" { "done" } else { "waiting_approval" });
                // `t1` ends with what the agent read (context, cache); `t2` has only the older numbers.
                let usage = match (finished, id) {
                    (true, "t1") => json!({"input_tokens": 1_250_000, "output_tokens": 3_904, "turns": 14,
                        "cache_read_tokens": 1_190_000, "cache_write_tokens": 55_000, "context_tokens": 281_400}),
                    (_, "t2") => json!({"input_tokens": 12_400, "output_tokens": 830, "turns": 3}),
                    _ => json!(null),
                };
                for (k, v) in [
                    ("batch_id", json!(null)),
                    ("prompt", json!("Logo for Sarajevo Jazz: a circle and lettering, then close the old draft.")),
                    ("permission_source", json!("explicit")),
                    ("session_id", if finished { json!("session-1") } else { json!(null) }),
                    ("workdir", json!(self.workdir)),
                    ("final_text", if finished { json!("## Done\n\nThe logo is **exported** to `logo.svg`.") } else { json!(null) }),
                    ("error", json!(null)),
                    ("usage", usage),
                    ("model", json!(null)),
                    ("max_turns", json!(null)),
                ] {
                    info[k] = v;
                }
                Ok(info)
            }
            "tasks.events" => Ok(json!([
                {"id": 1, "ts": 0, "event": {"type": "text", "text": "Starting the logo."}},
                {"id": 2, "ts": 0, "event": {"type": "tool_call", "name": "app_execute", "input": {"app": "vectorcraft", "command": "file.new"}}},
                {"id": 3, "ts": 0, "event": {"type": "screenshot", "app": "vectorcraft", "path": format!("{}/screenshots/01-vectorcraft.png", self.workdir)}},
                {"id": 4, "ts": 0, "event": {"type": "approval_needed", "request_id": "7", "app": "vectorcraft", "action": "file.close"}},
            ])),
            "approvals.list" => Ok(if finished || self.decided() {
                json!([])
            } else {
                json!([{"id": 7, "task_id": "t1", "app": "vectorcraft", "action": "file.close",
                    "params": {"document": "old-draft.svg"}, "reason": "Closes \"old-draft.svg\" without saving.", "created_at": 0,
                    "decision": null, "decided_at": null}])
            }),
            "approvals.decide" => Ok(json!({"id": params["id"], "task_id": "t1", "app": "vectorcraft", "action": "file.close", "params": {},
                "reason": null, "created_at": 0, "decision": params["decision"], "decided_at": 1})),
            "tasks.cancel" => Ok(summary("t1", "cancelled")),
            "tasks.continue" => Ok(summary("t2", "queued")),
            other => Err(format!("unknown method \"{other}\"")),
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
    std::fs::write(path, craftcrew_ui_egui::control::encode_png(&image).unwrap()).unwrap();
}

#[test]
fn the_task_screen_end_to_end() {
    let dir = tempfile::tempdir().unwrap();
    let workdir = dir.path().join("tasks/t1");
    std::fs::create_dir_all(workdir.join("screenshots")).unwrap();
    png(&workdir.join("screenshots/01-vectorcraft.png"));
    std::fs::write(workdir.join("logo.svg"), "<svg/>").unwrap();
    std::fs::create_dir_all(workdir.join("exports")).unwrap();
    png(&workdir.join("exports/poster.png"));
    // `open` is a script that writes down what it was asked.
    let log = dir.path().join("open.log");
    let tool = dir.path().join("open");
    std::fs::write(&tool, format!("#!/bin/sh\necho \"$@\" >> '{}'\n", log.display())).unwrap();
    std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o755)).unwrap();

    let daemon = FakeDaemon { asked: Arc::default(), workdir: workdir.display().to_string(), finished: Arc::default() };
    let socket = dir.path().join("craftcrew.sock");
    let server = Server::bind(&socket).unwrap();
    let handle = server.handle();
    let served = daemon.clone();
    std::thread::spawn(move || server.run(served));
    let link =
        DaemonLink::spawn(LinkConfig { socket, client: "test".into(), starter: None, retry: Duration::from_millis(50) }, egui::Context::default());
    let mut h = harness(CraftCrewApp::new(UiState::default()).with_link(link).with_opener(&tool));
    until(&mut h, "connected", |a| a.state.connection.is_connected() && !a.state.tasks.is_empty());
    h.state_mut().state.screen = Screen::Tasks;
    until(&mut h, "history", |a| a.state.history.result.is_some());

    // Open the task from the history.
    h.get_by_label("Logo for Sarajevo Jazz").click();
    until(&mut h, "loaded", |a| a.state.detail.is_some());
    // Header: agent, mode, app, state.
    h.get_by_label("Logo for Sarajevo Jazz: a circle and lettering, then close the old draft.");
    h.get_by_role_and_label(Role::Label, "Standard");
    h.get_by_label("Needs approval");
    // The activity, by app, each tool call in words with its tool; a group folds.
    h.get_by_label("VectorCraft · 4 steps");
    h.get_by_label("Ran file.new");
    h.get_by_label("engine.execute");
    h.get_by_label("Starting the logo.");
    h.get_by_label("VectorCraft · 4 steps").click();
    h.run_steps(3);
    assert!(h.query_by_label("Ran file.new").is_none(), "folded");

    // The approval card: what, where, with what; "Always for this task".
    h.get_by_label("VectorCraft wants: file.close");
    h.get_by_label("Closes \"old-draft.svg\" without saving.");
    assert!(h.query_all(egui_kittest::kittest::By::new().label_contains("old-draft.svg")).count() >= 2, "the params");
    h.get_by_role_and_label(Role::Button, "Always for this task").click();
    until(&mut h, "decided", |a| a.state.detail.as_ref().is_some_and(|d| d.approvals.is_empty()));
    assert_eq!(daemon.last("approvals.decide").unwrap(), json!({"id": 7, "decision": "always"}));

    // Screenshots: larger on a click.
    let shot = workdir.join("screenshots/01-vectorcraft.png").display().to_string();
    until(&mut h, "thumbnail", |a| a.thumbs.loaded(&shot));
    h.get_by_label("01-vectorcraft.png").click();
    h.run_steps(2);
    assert_eq!(h.state().state.viewer.as_ref().and_then(|v| v.current()), Some(shot.as_str()));
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    assert_eq!(h.state().state.viewer, None);

    // Files: the folder with what is below it (read by the link); a picture is its thumbnail,
    // larger on a click.
    h.get_by_label("FILES · 2");
    h.get_by_label("exports/poster.png");
    h.get_by_role_and_label(Role::Button, "Enlarge poster.png").click();
    h.run_steps(2);
    let poster = workdir.join("exports/poster.png").display().to_string();
    assert_eq!(h.state().state.viewer.as_ref().and_then(|v| v.current()), Some(poster.as_str()));
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    assert_eq!(h.state().state.viewer, None);

    // Shown in the file manager (the row's buttons show under the pointer).
    h.get_by_label("logo.svg").hover();
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, &craftcrew_ui_egui::platform::in_file_manager("Show")).click();
    h.run_steps(1);
    h.get_by_role_and_label(Role::Button, &craftcrew_ui_egui::platform::in_file_manager("Open")).click();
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
    // Selected in its folder on macOS (`open -R`); elsewhere the folder opens.
    let file = if cfg!(target_os = "macos") { format!("-R {}", workdir.join("logo.svg").display()) } else { workdir.display().to_string() };
    let folder = workdir.display().to_string();
    let mut expected = vec![file.as_str(), folder.as_str()];
    expected.sort_unstable();
    assert_eq!(opened, expected);

    // "Transfer to…": the Transfer screen, with the file as the source.
    h.get_by_label("logo.svg").hover();
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, "Transfer to…").click();
    h.run_steps(2);
    assert_eq!(h.state().state.screen, craftcrew_ui_egui::state::Screen::Transfer);
    assert_eq!(h.state().state.transfer.file, Some(workdir.join("logo.svg").display().to_string()));
    h.state_mut().state.screen = craftcrew_ui_egui::state::Screen::Tasks;
    h.run_steps(2);

    // Cancel.
    h.get_by_role_and_label(Role::Button, "Cancel").click();
    until(&mut h, "cancel", |_| daemon.last("tasks.cancel").is_some());
    assert_eq!(daemon.last("tasks.cancel").unwrap(), json!({"id": "t1"}));

    // Live: the task ends; the window loads its final text (markdown) and offers "Continue".
    *daemon.finished.lock().unwrap() = true;
    let mut done: craftcrew_proto::ipc::TaskSummary = serde_json::from_value(summary("t1", "done")).unwrap();
    done.finished_at = Some(1);
    handle.push(&Push::Task(done));
    handle.push(&Push::Event { task_id: "t1".into(), event: AgentEvent::Done { ok: true, final_text: None } });
    until(&mut h, "final text", |a| a.state.detail.as_ref().is_some_and(|d| d.info.final_text.is_some()));
    assert_eq!(h.state().state.detail.as_ref().unwrap().info.summary.state, TaskState::Done);
    // The state's badge (the final text's heading says "Done" too) and the timeline's end.
    assert!(h.query_all_by_label("Done").count() >= 2);
    assert!(h.query_by_label_contains("Done after").is_some());
    assert!(h.query_by_role_and_label(Role::Button, "Cancel").is_none(), "nothing to cancel");
    // What it took, and what the agent read.
    assert!(h.query_by_label_contains("1,253,904 tokens (1,250,000 in, 3,904 out) · 14 turns").is_some());
    h.get_by_label("context 281K · cache 95%");
    // The last text field: the first is the top bar's search.
    h.query_all_by_role(Role::TextInput).last().unwrap().focus();
    h.run_steps(1);
    h.query_all_by_role(Role::TextInput).last().unwrap().type_text("Add a shadow");
    h.run_steps(1);
    // Below the fold of the task's scroll area: through accessibility.
    h.get_by_role_and_label(Role::Button, "Continue").click_accesskit();
    until(&mut h, "continued", |a| a.state.open_task.as_deref() == Some("t2"));
    assert_eq!(daemon.last("tasks.continue").unwrap(), json!({"id": "t1", "prompt": "Add a shadow"}));
    until(&mut h, "t2 loaded", |a| a.state.detail.as_ref().is_some_and(|d| d.id() == "t2"));
    // A task with only the older numbers: no context or cache.
    assert!(h.query_by_label_contains("13,230 tokens (12,400 in, 830 out) · 3 turns").is_some());
    assert!(h.query_by_label_contains("context").is_none() && h.query_by_label_contains("cache").is_none());
    assert!(h.state().state.tasks.iter().any(|t| t.id == "t2"));
    handle.stop();
}

#[test]
fn the_demo_tasks_the_dangerous_badge_and_markdown() {
    let mut h = harness(CraftCrewApp::demo());
    h.state_mut().state.screen = Screen::Tasks;
    h.state_mut().state.open_task = Some("dmo002".into());
    h.run_steps(4);
    // Dangerous: the red badge in the header, once (and the count on top).
    h.get_by_label("Ran with Skip permissions");
    h.get_by_label("Standard · 1 skip");
    // A finished task: the final text as markdown, its files, and "Continue".
    h.state_mut().state.open_task = Some("dmo000".into());
    h.run_steps(4);
    h.get_by_label("The poster is done");
    assert_eq!(h.query_all_by_label("poster.png").count(), 2, "the file list and the final text");
    h.get_by_label("2.4 MB");
    h.get_by_role_and_label(Role::Button, "Continue");
    // Nothing reaches a daemon in the demo: the screen says so.
    h.query_all_by_role(Role::TextInput).last().unwrap().focus();
    h.run_steps(1);
    h.query_all_by_role(Role::TextInput).last().unwrap().type_text("Another color");
    h.run_steps(1);
    // Below the fold of the task's scroll area: through accessibility.
    h.get_by_role_and_label(Role::Button, "Continue").click_accesskit();
    h.run_steps(2);
    h.get_by_label("sample state: nothing runs");
}
