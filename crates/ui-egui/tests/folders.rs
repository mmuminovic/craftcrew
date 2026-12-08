//! The material in the prompt bar with `egui_kittest`: "+" › "Add folders…" asks Finder's chooser
//! (a fake one here), files and folders show as chips that can be removed, go to `sessions.send`
//! with the message and are cleared once it is sent; a path that is gone is refused; a task's
//! folders show in its detail.

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::os::unix::fs::PermissionsExt;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use craftcrew_ipc::{Ctx, Handler, Server};
use craftcrew_proto::ipc::PROTOCOL_VERSION;
use craftcrew_ui_egui::CraftCrewApp;
use craftcrew_ui_egui::link::{DaemonLink, LinkConfig};
use craftcrew_ui_egui::state::{Screen, UiState};
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use serde_json::{Value, json};

fn harness(app: CraftCrewApp) -> Harness<'static, CraftCrewApp> {
    Harness::builder().with_size(egui::vec2(1280.0, 860.0)).build_ui_state(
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
        assert!(started.elapsed() < Duration::from_secs(10), "{what}: {:#?}", h.state().state.prompt);
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn session() -> Value {
    json!({"id": "s1", "title": "Retouch", "workdir": "/tmp/none/sessions/s1", "created_at": 0, "updated_at": 1_000,
        "message_count": 1, "state": "queued", "agent": "claude"})
}

#[derive(Clone, Default)]
struct FakeDaemon {
    sent: Arc<Mutex<Vec<Value>>>,
}

impl Handler for FakeDaemon {
    fn handle(&self, _: &mut Ctx, method: &str, params: Value) -> Result<Value, String> {
        match method {
            "hello" => Ok(json!({"protocol": PROTOCOL_VERSION, "version": "test", "pid": 1})),
            "tasks.list" => Ok(json!([])),
            "apps.list" => Ok(json!([{"app": "photocraft", "state": "not_running", "installed": true, "path": "/Applications/PhotoCraft.app",
                "version": "0.7.0", "running": false, "pid": null, "control_port": null, "channel": "no_answer"}])),
            "doctor" => Ok(json!({"agents": [], "apps": [], "updates": [], "shell_api_vars": [], "daemon_api_vars": []})),
            "sessions.list" => Ok(json!([])),
            "sessions.send" => {
                self.sent.lock().unwrap().push(params);
                Ok(json!({"session": session(), "task": {"id": "m00001", "kind": "agent", "state": "queued", "apps": ["photocraft"],
                    "agent": "claude", "permission": "standard", "title": "Retouch", "created_at": 0, "started_at": null, "finished_at": null}}))
            }
            "sessions.get" => {
                let mut info = session();
                info["messages"] = json!([]);
                Ok(info)
            }
            "tasks.get" => Ok(json!({"id": "m00001", "kind": "agent", "state": "queued", "apps": ["photocraft"], "agent": "claude",
                "permission": "standard", "title": "Retouch", "created_at": 0, "started_at": null, "finished_at": null,
                "batch_id": null, "prompt": "Retouch", "permission_source": null, "session_id": null, "workdir": "/tmp/none",
                "final_text": null, "error": null, "usage": null, "model": null, "max_turns": null,
                "folders": ["/Users/ana/Pictures/Concert"]})),
            "tasks.events" | "approvals.list" => Ok(json!([])),
            _ => Err("unknown".into()),
        }
    }
}

/// "+" › "Add folders…".
fn pick_folders(h: &mut Harness<'static, CraftCrewApp>) {
    h.get_by_role_and_label(Role::Button, "Add files or folders…").click();
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, "Add folders…").click();
}

#[test]
#[cfg_attr(not(target_os = "macos"), ignore = "macOS only: the labels name the Mac's keys")]
fn folders_chosen_shown_sent_and_cleared() {
    let dir = tempfile::tempdir().unwrap();
    let (concert, notes) = (dir.path().join("Concert"), dir.path().join("Notes"));
    std::fs::create_dir_all(&concert).unwrap();
    std::fs::create_dir_all(&notes).unwrap();
    // Finder's chooser, as osascript answers: POSIX paths with a trailing slash, one per line.
    let picker = dir.path().join("pick.sh");
    std::fs::write(&picker, format!("#!/bin/sh\nprintf '%s/\\n%s/\\n' '{}' '{}'\n", concert.display(), notes.display())).unwrap();
    std::fs::set_permissions(&picker, std::fs::Permissions::from_mode(0o755)).unwrap();

    let socket = dir.path().join("craftcrew.sock");
    let server = Server::bind(&socket).unwrap();
    let handle = server.handle();
    let daemon = FakeDaemon::default();
    let served = daemon.clone();
    std::thread::spawn(move || server.run(served));
    let link =
        DaemonLink::spawn(LinkConfig { socket, client: "test".into(), starter: None, retry: Duration::from_millis(50) }, egui::Context::default());
    let state = UiState { screen: Screen::Sessions, ..UiState::default() };
    let mut h = harness(CraftCrewApp::new(state).with_link(link).with_material_picker(&picker));
    until(&mut h, "connected", |a| a.state.connection.is_connected() && a.state.prompt.seeded);
    // No material yet: no chips, only the "+" that adds them.
    assert!(h.query_by_label_contains("Folder: ").is_none());

    pick_folders(&mut h);
    until(&mut h, "picked", |a| a.state.prompt.folders.len() == 2);
    let (c, n) = (concert.display().to_string(), notes.display().to_string());
    assert_eq!(h.state().state.prompt.folders, [c.clone(), n.clone()], "without the trailing slash");
    h.get_by_label("Folder: Concert");
    h.get_by_label("Folder: Notes");
    // The same ones again: each once.
    pick_folders(&mut h);
    // The click is taken in the next frame, which starts the chooser; then its answer.
    h.run_steps(1);
    std::thread::sleep(Duration::from_millis(300));
    h.run_steps(3);
    assert_eq!(h.state().state.prompt.folders.len(), 2);
    // Removed with ×.
    let removes: Vec<_> = h.query_all_by_role_and_label(Role::Button, "×").collect();
    assert_eq!(removes.len(), 2);
    removes.into_iter().max_by(|a, b| a.rect().min.x.total_cmp(&b.rect().min.x)).unwrap().click();
    h.run_steps(2);
    assert_eq!(h.state().state.prompt.folders, std::slice::from_ref(&c));
    // A file is material too; a path that is gone is not.
    let brief = dir.path().join("brief.txt");
    std::fs::write(&brief, "Sarajevo Jazz").unwrap();
    h.state_mut().state.add_material([brief.clone()]);
    h.run_steps(2);
    h.get_by_label("File: brief.txt");
    assert_eq!(h.state_mut().state.prompt.folders.pop(), Some(brief.display().to_string()));
    let gone = dir.path().join("gone");
    h.state_mut().state.add_material([gone.clone()]);
    h.run_steps(2);
    h.get_by_label(&format!("{} is not a file or folder: drop or pick the material again.", gone.display()));
    assert_eq!(h.state().state.prompt.folders, std::slice::from_ref(&c));

    // Sent with the message, then cleared.
    h.state_mut().state.prompt.text = "Retouch every photo".into();
    h.get_by_role_and_label(Role::Button, &format!("Send  {}", craftcrew_ui_egui::prompt_bar::SEND_KEYS)).click();
    until(&mut h, "sent", |_| !daemon.sent.lock().unwrap().is_empty());
    assert_eq!(daemon.sent.lock().unwrap()[0]["folders"], json!([c]));
    until(&mut h, "cleared", |a| a.state.prompt.folders.is_empty() && a.state.sessions.open.as_deref() == Some("s1"));

    // The message's task, opened on the Tasks screen, shows its material.
    h.state_mut().state.open_task = Some("m00001".into());
    h.state_mut().state.screen = Screen::Tasks;
    until(&mut h, "detail", |a| a.state.detail.as_ref().is_some_and(|d| !d.info.folders.is_empty()));
    h.get_by_label("MATERIAL · 1");
    h.get_by_label("Concert"); // the folder's name; the whole path on hover
    handle.stop();
}
