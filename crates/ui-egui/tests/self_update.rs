//! CraftCrew's own update in the window, with `egui_kittest` and a fake daemon: "Update to …" in
//! the top bar only when a newer release is out; its dialog; "Update and restart" asks the daemon,
//! then opens the new app; a release without a built app shows the command instead.

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::os::unix::fs::PermissionsExt as _;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use craftcrew_ipc::{Ctx, Handler, Server};
use craftcrew_proto::ipc::{PROTOCOL_VERSION, SelfUpdate, SelfUpdateState};
use craftcrew_ui_egui::CraftCrewApp;
use craftcrew_ui_egui::link::{DaemonLink, LinkConfig};
use craftcrew_ui_egui::state::{Dialog, UiState};
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use serde_json::{Value, json};

fn harness(app: CraftCrewApp) -> Harness<'static, CraftCrewApp> {
    Harness::builder().with_size(egui::vec2(1280.0, 800.0)).build_ui_state(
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
        assert!(started.elapsed() < Duration::from_secs(10), "{what}: {:?}", h.state().state.self_update);
        std::thread::sleep(Duration::from_millis(10));
    }
}

const NEW_APP: &str = "/tmp/craftcrew-test/CraftCrew.app";

/// 0.2.0 is out (this is 0.1.0); once asked, the update is done.
#[derive(Clone, Default)]
struct FakeDaemon {
    applied: Arc<Mutex<bool>>,
}

impl FakeDaemon {
    fn status(&self) -> Value {
        let ready = *self.applied.lock().unwrap();
        json!({"current": "0.1.0", "latest": "0.2.0", "newer": true, "notes": "Agents per app.", "page": "https://example.com/v0.2.0",
            "asset": "CraftCrew-macos-universal.zip", "state": if ready { "ready" } else { "idle" }, "app": if ready { json!(NEW_APP) } else { json!(null) }})
    }
}

impl Handler for FakeDaemon {
    fn handle(&self, _: &mut Ctx, method: &str, _params: Value) -> Result<Value, String> {
        match method {
            "hello" => Ok(json!({"protocol": PROTOCOL_VERSION, "version": "test", "pid": 1})),
            "tasks.list" | "approvals.list" | "apps.list" | "sessions.list" | "skills.list" => Ok(json!([])),
            "doctor" => Ok(json!({"agents": [], "apps": [], "updates": [], "shell_api_vars": [], "daemon_api_vars": []})),
            "updates.self" => Ok(self.status()),
            "updates.self_apply" => {
                std::thread::sleep(Duration::from_millis(200));
                *self.applied.lock().unwrap() = true;
                Ok(self.status())
            }
            _ => Err(format!("unknown method {method}")),
        }
    }
}

#[test]
fn update_to_a_newer_release_and_restart() {
    let dir = tempfile::tempdir().unwrap();
    // `open` is a script that writes down what it was asked.
    let log = dir.path().join("open.log");
    let opener = dir.path().join("open");
    std::fs::write(&opener, format!("#!/bin/sh\necho \"$@\" >> '{}'\n", log.display())).unwrap();
    std::fs::set_permissions(&opener, std::fs::Permissions::from_mode(0o755)).unwrap();
    let socket = dir.path().join("craftcrew.sock");
    let server = Server::bind(&socket).unwrap();
    let handle = server.handle();
    let daemon = FakeDaemon::default();
    let served = daemon.clone();
    std::thread::spawn(move || server.run(served));
    let link =
        DaemonLink::spawn(LinkConfig { socket, client: "test".into(), starter: None, retry: Duration::from_millis(50) }, egui::Context::default());
    let mut h = harness(CraftCrewApp::new(UiState::default()).with_link(link).with_opener(&opener));
    until(&mut h, "the release", |a| a.state.self_update.is_some());

    // In the top bar; nothing happens until asked.
    h.get_by_role_and_label(Role::Button, "Update to 0.2.0").click();
    h.run_steps(2);
    assert_eq!(h.state().state.dialog, Some(Dialog::SelfUpdate));
    h.get_by_label("CraftCrew 0.2.0 is out");
    h.get_by_label("You have 0.1.0.");
    h.get_by_label("Agents per app.");
    assert!(!*daemon.applied.lock().unwrap());

    // Asked: the daemon updates, then the new app opens.
    h.get_by_role_and_label(Role::Button, "Update and restart").click();
    until(&mut h, "ready", |a| a.state.self_update.as_ref().is_some_and(|u| u.state == SelfUpdateState::Ready));
    h.get_by_label("CraftCrew 0.2.0 is in place; it opens now.");
    let started = Instant::now();
    let opened = loop {
        let text = std::fs::read_to_string(&log).unwrap_or_default();
        if !text.is_empty() || started.elapsed() > Duration::from_secs(8) {
            break text;
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    assert_eq!(opened.trim(), format!("-n {NEW_APP}"));
    handle.stop();
}

#[test]
fn no_button_without_a_newer_release_and_the_command_without_a_built_app() {
    let current = SelfUpdate { current: "0.2.0".into(), latest: Some("0.2.0".into()), ..SelfUpdate::default() };
    let mut h = harness(CraftCrewApp::new(UiState { self_update: Some(current), ..UiState::default() }));
    h.run_steps(3);
    assert!(h.query_by_label_contains("Update to").is_none(), "up to date");

    let command = "curl -fsSL https://raw.githubusercontent.com/mmuminovic/craftcrew/v0.3.0/install.sh | sh -s -- --ref v0.3.0";
    let source =
        SelfUpdate { current: "0.2.0".into(), latest: Some("0.3.0".into()), newer: true, command: Some(command.into()), ..SelfUpdate::default() };
    h.state_mut().state.self_update = Some(source);
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, "Update to 0.3.0").click();
    h.run_steps(2);
    h.get_by_label("This release has no built app for this computer. Update from its source in a terminal:");
    h.get_by_label(command);
    h.get_by_role_and_label(Role::Button, "Copy the command");
    assert!(h.query_by_label("Update and restart").is_none());
}
