//! The Updates screen with `egui_kittest`, linked to a fake daemon (an in-process `craftcrew-ipc`
//! server): the table, nothing without a confirmation, live progress, rollback, the CLI, the count.

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use craftcrew_ipc::{Ctx, Handler, Server};
use craftcrew_proto::ipc::{InstallProgress, PROTOCOL_VERSION, Push, UpdateState};
use craftcrew_proto::{CraftApp, InstallAction};
use craftcrew_ui_egui::CraftCrewApp;
use craftcrew_ui_egui::link::{DaemonLink, LinkConfig};
use craftcrew_ui_egui::state::{Dialog, Screen, UiState};
use craftcrew_ui_egui::updates_screen::available;
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use serde_json::{Value, json};

fn harness(app: CraftCrewApp) -> Harness<'static, CraftCrewApp> {
    Harness::builder().with_size(egui::vec2(1400.0, 900.0)).build_ui_state(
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
        assert!(started.elapsed() < Duration::from_secs(10), "{what}: {:?} {:?}", h.state().state.busy, h.state().state.app_results);
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn release(version: &str) -> Value {
    let dmg = format!("vectorcraft-{version}-macos-universal.dmg");
    json!({"tag": format!("v{version}"), "version": version, "name": null, "published_at": null, "url": null,
        "dmg": {"name": dmg, "url": "https://x/dmg", "size": 1}, "cli_zip": null, "sums": null})
}

/// A release read for Linux on RISC-V, which has no package for it.
fn release_without_package(version: &str) -> Value {
    json!({"tag": format!("v{version}"), "version": version, "name": null, "published_at": null, "url": null, "dmg": null,
        "cli_zip": null, "sums": null, "portable": null, "platform": {"os": "linux", "arch": "riscv64"}})
}

fn update(app: &str, installed: Option<&str>, latest: Option<&str>, state: &str, previous: Option<&str>) -> Value {
    json!({"app": app, "installed": installed, "latest": latest.map(release), "state": state, "checked_at": 1, "error": null,
        "cached": true, "previous": previous})
}

/// EffectCraft 0.8.0 is out, but has no package for this platform.
fn effectcraft_without_package() -> Value {
    let mut u = update("effectcraft", None, None, "available", None);
    u["latest"] = release_without_package("0.8.0");
    u
}

fn status(app: &str, version: Option<&str>, running: bool, cli: Option<&str>) -> Value {
    let installed = version.is_some();
    json!({"app": app, "state": if running { "running_with_channel" } else if installed { "not_running" } else { "not_installed" },
        "installed": installed, "path": installed.then(|| format!("/Applications/{app}.app")), "version": version, "running": running,
        "pid": null, "control_port": 7979, "channel": "no_answer", "cli_version": cli, "problem": null})
}

/// What PhotoCraft 0.7.0 brought (as after the real 0.12.0 → 0.15.1, shortened): two commands
/// to review until `reviewed`, and a documented risky one gone.
fn whats_new(reviewed: bool) -> Value {
    let waiting = [
        json!({"id": "layer.layerStyle.contours.delete", "label": "Delete Contour", "version": "0.7.0", "word": "delete"}),
        json!({"id": "layer.layerStyle.contours.load", "label": "Load Contours…", "version": "0.7.0", "word": "load"}),
    ];
    json!({"app": "photocraft", "version": "0.7.0", "updated_at": 1,
        "summary": {"previous": "0.6.0", "added": ["layer.layerStyle.contours.delete", "layer.layerStyle.contours.load", "tools.nextBrush"],
            "removed": ["file.closeOthers"], "changed": ["file.new"], "suspicious": ["layer.layerStyle.contours.delete", "layer.layerStyle.contours.load"],
            "removed_documented": ["file.closeOthers"]},
        "unreviewed": if reviewed { waiting[1..].to_vec() } else { waiting.to_vec() }})
}

fn photocraft_updated() -> Value {
    let mut u = update("photocraft", Some("0.7.0"), Some("0.7.0"), "up_to_date", None);
    u["whats_new"] = whats_new(false);
    u
}

#[derive(Clone, Default)]
struct FakeDaemon {
    asked: Arc<Mutex<Vec<(String, Value)>>>,
    /// `updates.apply` waits until this is true.
    release_apply: Arc<Mutex<bool>>,
}

impl Handler for FakeDaemon {
    fn handle(&self, _: &mut Ctx, method: &str, params: Value) -> Result<Value, String> {
        self.asked.lock().unwrap().push((method.to_owned(), params.clone()));
        match method {
            "hello" => Ok(json!({"protocol": PROTOCOL_VERSION, "version": "test", "pid": 1})),
            "tasks.list" | "approvals.list" => Ok(json!([])),
            "config.get" => Err("none".into()),
            "apps.list" => Ok(json!([
                status("vectorcraft", Some("0.9.0"), true, None),
                status("photocraft", Some("0.7.0"), false, Some("0.7.0")),
                status("lightcraft", None, false, None),
                status("designcraft", None, false, None),
                status("effectcraft", None, false, None),
                status("filmcraft", None, false, None),
            ])),
            "doctor" => Ok(json!({"agents": [], "apps": [], "updates": [], "shell_api_vars": [], "daemon_api_vars": []})),
            "updates.list" => Ok(json!([
                update("vectorcraft", Some("0.9.0"), Some("0.10.0"), "update_available", Some("0.8.0")),
                photocraft_updated(),
                update("lightcraft", None, Some("0.6.0"), "available", None),
                update("designcraft", None, None, "unknown", None),
                effectcraft_without_package(),
                update("filmcraft", None, None, "unknown", None),
            ])),
            "updates.prepare" => {
                let action = params["action"].as_str().unwrap_or_default();
                let (from, to, steps) = match action {
                    "rollback" => ("0.9.0", "0.8.0", vec!["I will put VectorCraft-0.8.0.app back in its place."]),
                    "install_cli" => ("0.9.0", "0.9.0", vec!["I will unpack vectorcraft-cli 0.9.0."]),
                    _ => (
                        "0.9.0",
                        "0.10.0",
                        vec![
                            "I will move VectorCraft.app (0.9.0) to ~/.craftcrew/old-versions/VectorCraft-0.9.0.app.",
                            "I will copy VectorCraft 0.10.0 from the DMG into its place.",
                        ],
                    ),
                };
                let files = if action == "rollback" {
                    json!([])
                } else {
                    json!([{"name": "vectorcraft-0.10.0-macos-universal.dmg", "path": "/c/v.dmg", "sha256": "4082ea61446676b8aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "size": 265_000}])
                };
                Ok(
                    json!({"app": params["app"], "action": action, "from_version": from, "to_version": to, "steps": steps, "files": files, "warnings": []}),
                )
            }
            "updates.apply" => {
                let started = Instant::now();
                while !*self.release_apply.lock().unwrap() && started.elapsed() < Duration::from_secs(10) {
                    std::thread::sleep(Duration::from_millis(10));
                }
                Ok(json!({"app": params["app"], "action": params["action"], "from_version": params["from_version"],
                    "to_version": params["to_version"], "app_path": "/Applications/VectorCraft.app",
                    "old_path": "/h/old-versions/VectorCraft-0.9.0.app", "cli_path": null, "cli_version": null, "restarted": true,
                    "warnings": ["Gatekeeper (spctl) does not accept VectorCraft", "the command list of VectorCraft 0.10.0 was not read: vectorcraft-cli mcp: closed; it is read when the app first runs with its channel"],
                    "channel_check": "ok"}))
            }
            "app.review" => Ok(json!([whats_new(true)])),
            // Read from the app, `file.closeOthers` is there after all: no warning.
            "app.read_commands" => {
                let mut news = whats_new(true);
                news["summary"]["removed"] = json!([]);
                news["summary"]["removed_documented"] = json!([]);
                Ok(json!([news]))
            }
            other => Err(format!("unknown method \"{other}\"")),
        }
    }
}

impl FakeDaemon {
    fn count(&self, method: &str) -> usize {
        self.asked.lock().unwrap().iter().filter(|(m, _)| m == method).count()
    }

    fn last(&self, method: &str) -> Option<Value> {
        self.asked.lock().unwrap().iter().rev().find(|(m, _)| m == method).map(|(_, p)| p.clone())
    }
}

#[test]
fn updates_need_a_confirmation_and_show_their_progress() {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("craftcrew.sock");
    let server = Server::bind(&socket).unwrap();
    let handle = server.handle();
    let daemon = FakeDaemon::default();
    let served = daemon.clone();
    std::thread::spawn(move || server.run(served));
    let link =
        DaemonLink::spawn(LinkConfig { socket, client: "test".into(), starter: None, retry: Duration::from_millis(50) }, egui::Context::default());
    let mut h = harness(CraftCrewApp::new(UiState::default()).with_link(link));
    until(&mut h, "connected", |a| a.state.connection.is_connected() && a.state.apps.len() == 6);
    h.state_mut().state.screen = Screen::Updates;
    // Opening the screen asks `updates.list`.
    until(&mut h, "updates", |a| a.state.updates.len() == 6);
    assert_eq!(daemon.last("updates.list").unwrap(), json!({"refresh": false}));
    // The menu's count: the one upgrade. The two apps that are not installed are not counted.
    assert_eq!(available(&h.state().state), 1);
    let waiting = |s: UpdateState| h.state().state.updates.iter().filter(|u| u.state == s).count();
    assert_eq!((waiting(UpdateState::UpdateAvailable), waiting(UpdateState::Available)), (1, 2));

    // The table.
    for head in ["APP", "INSTALLED", "LATEST OFFICIAL", "MCP CLI", "STATUS", "PREVIOUS"] {
        h.get_by_label(head);
    }
    h.get_by_label("photocraft-cli 0.7.0");
    h.get_by_label("Up to date");
    h.get_by_label("kept");
    h.get_by_role_and_label(Role::Button, "Install 0.6.0");
    // A release with no package for this platform is marked (the reason is in the hover text).
    h.get_by_label("No package");

    // Update: downloaded and checked first, the plan shown, nothing done before the answer.
    h.get_by_role_and_label(Role::Button, "Update to 0.10.0").click();
    until(&mut h, "plan", |a| matches!(a.state.dialog, Some(Dialog::Install(_))));
    assert_eq!(daemon.last("updates.prepare").unwrap(), json!({"app": "vectorcraft", "action": "update"}));
    h.get_by_label("Update VectorCraft from 0.9.0 to 0.10.0?");
    h.get_by_label("vectorcraft-0.10.0-macos-universal.dmg");
    h.get_by_label("265 kB · SHA256 4082ea61446676b8…");
    h.get_by_label("I will copy VectorCraft 0.10.0 from the DMG into its place.");
    h.get_by_label("VectorCraft is open: CraftCrew closes it normally (it will ask you about unsaved changes), then starts it again.");
    h.run_steps(20);
    assert_eq!(daemon.count("updates.apply"), 0, "nothing without the confirmation");
    h.get_by_role_and_label(Role::Button, "Confirm update").click();
    until(&mut h, "applying", |_| daemon.count("updates.apply") == 1);
    assert_eq!(
        daemon.last("updates.apply").unwrap(),
        json!({"app": "vectorcraft", "action": "update", "from_version": "0.9.0", "to_version": "0.10.0"})
    );
    // Live progress.
    handle.push(&Push::Progress(InstallProgress {
        app: CraftApp::VectorCraft,
        action: InstallAction::Update,
        step: "Downloading vectorcraft-0.10.0-macos-universal.dmg".into(),
        done: Some(132_500),
        total: Some(265_000),
    }));
    until(&mut h, "progress", |a| a.state.progress.contains_key(&CraftApp::VectorCraft));
    h.get_by_label("Downloading vectorcraft-0.10.0-macos-universal.dmg");
    // The bar (beside the spinner) is half full (in percent).
    let bars: Vec<Option<f64>> = h.query_all_by_role(Role::ProgressIndicator).map(|n| n.accesskit_node().numeric_value()).collect();
    assert!(bars.iter().any(|v| v.is_some_and(|v| (v - 50.0).abs() < 0.5)), "{bars:?}");
    *daemon.release_apply.lock().unwrap() = true;
    until(&mut h, "done", |a| a.state.busy.is_empty() && a.state.app_results.contains_key(&CraftApp::VectorCraft));
    h.get_by_label(
        "VectorCraft is updated to 0.10.0. The previous version is in /h/old-versions/VectorCraft-0.9.0.app. VectorCraft runs again and its control channel answers.",
    );
    h.get_by_label("Warning: Gatekeeper (spctl) does not accept VectorCraft");
    h.get_by_label(
        "Warning: the command list of VectorCraft 0.10.0 was not read: vectorcraft-cli mcp: closed; it is read when the app first runs with its channel",
    );
    assert!(h.state().state.progress.is_empty());

    // Rollback, from the row's More menu: its own question; cancelled, nothing happens.
    h.get_by_role_and_label(Role::Button, "More actions for VectorCraft").click();
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, &craftcrew_ui_egui::platform::in_file_manager("Reveal"));
    h.get_by_role_and_label(Role::Button, "Roll back to 0.8.0").click();
    until(&mut h, "rollback plan", |a| matches!(a.state.dialog, Some(Dialog::Install(_))));
    h.get_by_label("Roll back VectorCraft from 0.9.0 to 0.8.0?");
    h.get_by_role_and_label(Role::Button, "Cancel").click();
    h.run_steps(3);
    assert!(h.state().state.dialog.is_none());
    assert_eq!(daemon.count("updates.apply"), 1);

    // The CLI of an installed app.
    h.get_by_role_and_label(Role::Button, "Install").click();
    until(&mut h, "cli plan", |a| matches!(a.state.dialog, Some(Dialog::Install(_))));
    assert_eq!(daemon.last("updates.prepare").unwrap(), json!({"app": "vectorcraft", "action": "install_cli"}));
    h.get_by_label("Install vectorcraft-cli 0.9.0?");
    h.get_by_role_and_label(Role::Button, "Cancel").click();
    h.run_steps(3);

    // "Check now" asks GitHub again.
    h.get_by_role_and_label(Role::Button, "Check now").click();
    until(&mut h, "refresh", |_| daemon.last("updates.list") == Some(json!({"refresh": true})));
    handle.stop();
}

/// What an update brought, under the app's row: the badge opens the list; a command waiting for
/// review is decided with Allow / Ask me first; a documented risky command that is gone is a
/// warning, and "Read the full list" compares again.
#[test]
fn what_an_update_brought_and_its_reviews() {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("craftcrew.sock");
    let server = Server::bind(&socket).unwrap();
    let daemon = FakeDaemon::default();
    let served = daemon.clone();
    std::thread::spawn(move || server.run(served));
    let link =
        DaemonLink::spawn(LinkConfig { socket, client: "test".into(), starter: None, retry: Duration::from_millis(50) }, egui::Context::default());
    let mut h = harness(CraftCrewApp::new(UiState::default()).with_link(link));
    until(&mut h, "connected", |a| a.state.connection.is_connected() && a.state.apps.len() == 6);
    h.state_mut().state.screen = Screen::Updates;
    until(&mut h, "updates", |a| a.state.updates.len() == 6);

    h.get_by_label("3 new · 2 to review");
    h.get_by_label("New in 0.7.0: 3 new, 1 removed, 1 changed (since 0.6.0); 2 waiting for review");
    h.get_by_label("Warning: documented risky command `file.closeOthers` no longer exists in PhotoCraft 0.7.0");
    assert_eq!(h.query_all_by_label("layer.layerStyle.contours.delete").count(), 0, "closed until asked");
    h.get_by_role_and_label(Role::Button, "What's new in PhotoCraft 0.7.0").click();
    h.run_steps(3);
    h.get_by_label("TO REVIEW");
    h.get_by_label("layer.layerStyle.contours.delete");
    h.get_by_label("Delete Contour · new in 0.7.0 · \"delete\"");
    h.get_by_label("NEW (3)");
    h.get_by_label("layer.layerStyle.contours.delete, layer.layerStyle.contours.load, tools.nextBrush");
    h.get_by_label("REMOVED (1)");

    // Allow (an edit) for the first: asked of the daemon, and the list follows its answer.
    let allows: Vec<_> = h.query_all_by_role_and_label(Role::Button, "Allow").collect();
    assert_eq!(allows.len(), 2);
    allows.into_iter().next().unwrap().click();
    until(&mut h, "reviewed", |a| a.state.updates.iter().any(|u| u.whats_new.as_ref().is_some_and(|n| n.unreviewed.len() == 1)));
    assert_eq!(daemon.last("app.review").unwrap(), json!({"app": "photocraft", "command": "layer.layerStyle.contours.delete", "verdict": "edit"}));
    h.get_by_label("3 new · 1 to review");
    assert_eq!(h.query_all_by_role_and_label(Role::Button, "Ask me first").count(), 1);

    // The warning goes once the full list, read from the app, has the command.
    h.get_by_role_and_label(Role::Button, "Read the full list from PhotoCraft").click();
    until(&mut h, "read", |a| a.state.updates.iter().any(|u| u.whats_new.as_ref().is_some_and(|n| n.summary.removed_documented.is_empty())));
    assert_eq!(daemon.last("app.read_commands").unwrap(), json!({"app": "photocraft"}));
    h.run_steps(2);
    assert_eq!(h.query_all_by_label("Warning: documented risky command `file.closeOthers` no longer exists in PhotoCraft 0.7.0").count(), 0);
    h.get_by_label("Read PhotoCraft's full command list and compared it again.");
    assert_eq!(h.query_all_by_role_and_label(Role::Button, "Read the full list from PhotoCraft").count(), 0, "nothing left to settle");
}

/// An app built from source: marked, its update builds the new tag, the build's steps show while
/// it runs, and its log opens.
#[test]
fn an_app_built_from_source() {
    let dir = tempfile::tempdir().unwrap();
    let opened = dir.path().join("opened.txt");
    let opener = dir.path().join("open");
    std::fs::write(&opener, format!("#!/bin/sh\necho \"$@\" >> {}\n", opened.display())).unwrap();
    std::fs::set_permissions(&opener, <std::fs::Permissions as std::os::unix::fs::PermissionsExt>::from_mode(0o755)).unwrap();

    let mut state = UiState::default();
    state.screen = Screen::Updates;
    state.connection = craftcrew_ui_egui::state::Connection::Connected { version: "test".into(), pid: 1 };
    let mut status: craftcrew_proto::ipc::AppStatus = serde_json::from_value(status("designcraft", Some("0.6.0"), false, Some("0.6.0"))).unwrap();
    status.source = craftcrew_proto::AppSource::Git;
    status.commit = Some("abc1234".into());
    state.apps = vec![status];
    let log = "/h/logs/build/designcraft-0.7.0.log";
    let mut update = update("designcraft", Some("0.6.0"), Some("0.7.0"), "update_available", Some("0.5.0-src"));
    update["source"] = json!("git");
    update["commit"] = json!("abc1234");
    update["build_log"] = json!(log);
    state.updates = vec![serde_json::from_value(update).unwrap()];
    let mut h = harness(CraftCrewApp::new(state).with_opener(&opener));
    h.run_steps(3);

    h.get_by_label("from source");
    h.get_by_role_and_label(Role::Button, "Build v0.7.0");
    assert_eq!(h.query_all_by_role_and_label(Role::Button, "Update to 0.7.0").count(), 0);

    // While it builds: the step the daemon pushes.
    h.state_mut().state.busy.insert(CraftApp::DesignCraft, "Updating…".into());
    h.state_mut().state.progress.insert(
        CraftApp::DesignCraft,
        InstallProgress {
            app: CraftApp::DesignCraft,
            action: InstallAction::Update,
            step: "Building DesignCraft 0.7.0 (cargo build --release --locked; this takes minutes)".into(),
            done: None,
            total: None,
        },
    );
    h.run_steps(2);
    h.get_by_label("Building DesignCraft 0.7.0 (cargo build --release --locked; this takes minutes)");

    h.get_by_label("Open build log").click();
    h.run_steps(2);
    // `open` runs on its own.
    let started = Instant::now();
    while !opened.exists() && started.elapsed() < Duration::from_secs(5) {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(std::fs::read_to_string(&opened).unwrap().trim(), log);
}

/// The Updates table marks a CLI that is not from the installed app's release and offers the
/// matching one in its row.
#[test]
fn a_cli_from_another_release_is_marked_in_its_row() {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("craftcrew.sock");
    let server = Server::bind(&socket).unwrap();
    let handle = server.handle();
    let daemon = FakeDaemon::default();
    let served = daemon.clone();
    std::thread::spawn(move || server.run(served));
    let link =
        DaemonLink::spawn(LinkConfig { socket, client: "test".into(), starter: None, retry: Duration::from_millis(50) }, egui::Context::default());
    let mut h = harness(CraftCrewApp::new(UiState::default()).with_link(link));
    until(&mut h, "connected", |a| a.state.connection.is_connected() && a.state.apps.len() == 6);
    h.state_mut().state.screen = Screen::Updates;
    until(&mut h, "updates", |a| a.state.updates.len() == 6);
    // PhotoCraft's CLI is its release's: nothing to say.
    assert_eq!(h.query_all_by_role_and_label(Role::Button, "Install matching").count(), 0);

    // DesignCraft was updated outside CraftCrew: its CLI stayed behind.
    let mut designcraft = status("designcraft", Some("0.22.0"), false, Some("0.20.1"));
    designcraft["cli_matches"] = json!(false);
    handle.push(&Push::App(serde_json::from_value(designcraft).unwrap()));
    until(&mut h, "stale", |a| a.state.app(CraftApp::DesignCraft).cli_matches == Some(false));
    h.get_by_label("designcraft-cli 0.20.1");
    h.get_by_label("CLI 0.20.1, app 0.22.0");
    h.get_by_role_and_label(Role::Button, "Install matching").click();
    until(&mut h, "plan", |a| matches!(a.state.dialog, Some(Dialog::Install(_))));
    assert_eq!(daemon.last("updates.prepare").unwrap(), json!({"app": "designcraft", "action": "install_cli"}));
    assert_eq!(daemon.count("updates.apply"), 0, "nothing before the answer");
    handle.stop();
}
