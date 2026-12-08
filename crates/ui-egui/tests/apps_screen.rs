//! The Apps screen with `egui_kittest`: the demo's made-up state, and a window linked to a fake
//! daemon (an in-process `craftcrew-ipc` server) that answers the app actions and pushes events.

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use craftcrew_ipc::{Ctx, Handler, Server, ServerHandle};
use craftcrew_proto::ipc::{AppState, PROTOCOL_VERSION, Push};
use craftcrew_proto::{AgentEvent, CraftApp};
use craftcrew_ui_egui::CraftCrewApp;
use craftcrew_ui_egui::link::{DaemonLink, LinkConfig};
use craftcrew_ui_egui::state::{Connection, Dialog, UiState};
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use serde_json::{Value, json};

fn harness(app: CraftCrewApp) -> Harness<'static, CraftCrewApp> {
    Harness::builder().with_size(egui::vec2(1440.0, 1400.0)).build_ui_state(
        |ui, app: &mut CraftCrewApp| {
            app.logic(ui.ctx());
            app.ui(ui);
        },
        app,
    )
}

/// Frames until `done` holds (the link answers on its own threads).
fn until(h: &mut Harness<'static, CraftCrewApp>, what: &str, done: impl Fn(&CraftCrewApp) -> bool) {
    let started = Instant::now();
    loop {
        h.step();
        if done(h.state()) {
            h.step();
            return;
        }
        assert!(started.elapsed() < Duration::from_secs(10), "{what}: {:#?}", h.state().state);
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn the_demo_shows_every_app_like_the_sketch() {
    let mut h = harness(CraftCrewApp::demo());
    h.run_steps(4);
    for app in CraftApp::ALL {
        h.get_by_role_and_label(Role::Label, app.display_name());
    }
    // The version, the state with the port.
    h.get_by_label("0.9.0");
    h.get_by_label("Running · :7979");
    h.get_by_label("Running · :7878");
    assert_eq!(h.query_all_by_label("Not installed").count(), CraftApp::ALL.len() - 3);
    // The cards stand in groups, each with its count.
    for g in craftcrew_proto::AppGroup::ALL {
        h.get_by_role_and_label(Role::Label, g.label());
    }
    h.get_by_label("1 of 5 installed");
    // PdfCraft works without a window: no Start for it, and its CLI is what counts.
    h.get_by_label("Ready (headless)");
    h.get_by_label("Works without a window");
    // The group filter shows one group.
    h.get_by_role_and_label(Role::Button, "3D & CAD").click();
    h.run_steps(3);
    assert!(h.query_by_label("VectorCraft").is_none(), "Images are hidden");
    h.get_by_role_and_label(Role::Label, "SolidCraft");
    h.get_by_label("All groups").click();
    h.run_steps(3);
    h.get_by_role_and_label(Role::Label, "VectorCraft");
    h.get_by_label("not installed · port :7980");
    // The task in each running app: agent, mode, the last lines of its stream.
    h.get_by_role_and_label(Role::Label, "Claude");
    h.get_by_role_and_label(Role::Label, "Standard");
    h.get_by_role_and_label(Role::Label, "Codex");
    h.get_by_label("Skip permissions");
    h.get_by_label("→ engine.execute shape.rectangle");
    h.get_by_label("The logo is ready, now tuning the typography.");
    // The buttons the states allow.
    assert_eq!(h.query_all_by_role_and_label(Role::Button, "Stop").count(), 2);
    assert_eq!(h.query_all_by_role_and_label(Role::Button, "Install 0.6.0").count(), 4);
    h.get_by_role_and_label(Role::Button, "Install 0.8.0");
    assert!(h.query_by_label("Start").is_none());
    // Nothing is started in the demo: the card says so.
    h.get_by_role_and_label(Role::Button, "Install 0.8.0").click();
    h.run_steps(2);
    h.get_by_label("sample state: nothing runs");
}

#[derive(Clone)]
struct FakeDaemon {
    asked: Arc<Mutex<Vec<(String, Value)>>>,
    apps: Arc<Mutex<Value>>,
    workdir: PathBuf,
}

fn status(app: &str, state: &str, version: Option<&str>, port: u16) -> Value {
    let installed = state != "not_installed";
    let running = state.starts_with("running");
    json!({"app": app, "state": state, "installed": installed, "path": installed.then(|| format!("/Applications/{app}.app")),
        "version": version, "running": running, "pid": null, "control_port": port,
        "channel": if state == "running_with_channel" { "responds" } else { "no_answer" }, "cli_version": null, "problem": null})
}

impl Handler for FakeDaemon {
    fn handle(&self, _: &mut Ctx, method: &str, params: Value) -> Result<Value, String> {
        self.asked.lock().unwrap().push((method.to_owned(), params.clone()));
        let mut apps = self.apps.lock().unwrap();
        let app = params["app"].as_str().unwrap_or_default().to_owned();
        match method {
            "hello" => Ok(json!({"protocol": PROTOCOL_VERSION, "version": "test", "pid": 1})),
            "tasks.list" => Ok(json!([{"id": "t1", "kind": "agent", "state": "done", "apps": ["vectorcraft"], "agent": "claude",
                "permission": "standard", "title": "x", "created_at": 0, "started_at": 0, "finished_at": 1}])),
            "tasks.get" => Ok(json!({"id": "t1", "kind": "agent", "state": "done", "apps": ["vectorcraft"], "agent": "claude",
                "permission": "standard", "title": "x", "created_at": 0, "started_at": 0, "finished_at": 1, "batch_id": null, "prompt": "x",
                "permission_source": null, "session_id": null, "workdir": self.workdir, "final_text": null, "error": null, "usage": null,
                "model": null, "max_turns": null})),
            "apps.list" => Ok(apps.clone()),
            "doctor" => Ok(json!({"agents": [], "apps": apps.clone(), "shell_api_vars": [], "daemon_api_vars": [], "updates": [
                {"app": "lightcraft", "installed": null, "state": "available", "checked_at": null, "error": null, "cached": true,
                 "latest": {"tag": "v0.6.0", "version": "0.6.0", "name": null, "published_at": null, "url": null, "dmg": null, "cli_zip": null, "sums": null}}]})),
            "apps.start" | "apps.restart" => {
                set(&mut apps, &app, "running_with_channel", None);
                if method == "apps.start" {
                    started(&mut apps, &app);
                }
                Ok(
                    json!({"status": status(&app, "running_with_channel", Some("0.7.0"), 7878), "attached": false, "port": 7878, "port_changed": false}),
                )
            }
            "apps.stop_started" => {
                let ours: Vec<String> = apps
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|a| a["started_by_craftcrew"] == true)
                    .map(|a| a["app"].as_str().unwrap().to_owned())
                    .collect();
                for app in &ours {
                    set(&mut apps, app, "not_running", None);
                }
                Ok(Value::Array(ours.iter().map(|app| json!({"app": app, "pid": 4242, "outcome": "stopped", "message": null})).collect()))
            }
            "apps.stop" => {
                set(&mut apps, &app, "not_running", None);
                Ok(json!({"app": app, "was_running": true, "how": "channel"}))
            }
            "updates.prepare" => Ok(json!({"app": app, "action": "install", "from_version": null, "to_version": "0.6.0",
                "steps": ["Downloaded and checked: lightcraft-0.6.0.dmg", "LightCraft.app in /Applications"], "files": [],
                "warnings": ["The photo library stays yours."]})),
            "updates.apply" => {
                set(&mut apps, &app, "not_running", Some("0.6.0"));
                Ok(json!({"app": app, "action": "install", "from_version": null, "to_version": "0.6.0", "app_path": null,
                    "old_path": null, "cli_path": null, "cli_version": null, "restarted": false, "warnings": []}))
            }
            other => Err(format!("unknown method \"{other}\"")),
        }
    }
}

/// The fake daemon's app was started by CraftCrew.
fn started(apps: &mut Value, app: &str) {
    for a in apps.as_array_mut().unwrap() {
        if a["app"] == app {
            a["started_by_craftcrew"] = json!(true);
        }
    }
}

/// The fake daemon's app now in `state`.
fn set(apps: &mut Value, app: &str, state: &str, version: Option<&str>) {
    for a in apps.as_array_mut().unwrap() {
        if a["app"] == app {
            let version = version.map(str::to_owned).or_else(|| a["version"].as_str().map(str::to_owned));
            *a = status(app, state, version.as_deref(), u16::try_from(a["control_port"].as_u64().unwrap()).unwrap());
        }
    }
}

fn png(path: &Path) {
    let image = egui::ColorImage::new([40, 20], vec![egui::Color32::from_rgb(10, 200, 30); 800]);
    std::fs::write(path, craftcrew_ui_egui::control::encode_png(&image).unwrap()).unwrap();
}

fn asked(daemon: &FakeDaemon, method: &str) -> Option<Value> {
    daemon.asked.lock().unwrap().iter().rev().find(|(m, _)| m == method).map(|(_, p)| p.clone())
}

#[test]
fn actions_go_to_the_daemon_and_pushes_come_back() {
    let dir = tempfile::tempdir().unwrap();
    let workdir = dir.path().join("tasks/t1");
    std::fs::create_dir_all(workdir.join("screenshots")).unwrap();
    png(&workdir.join("screenshots/01-vectorcraft.png"));
    png(&workdir.join("screenshots/02-vectorcraft.png"));
    let daemon = FakeDaemon {
        asked: Arc::default(),
        apps: Arc::new(Mutex::new(json!([
            status("vectorcraft", "running_with_channel", Some("0.9.0"), 7979),
            status("photocraft", "running_without_channel", Some("0.7.0"), 7878),
            status("lightcraft", "not_installed", None, 7980),
            status("designcraft", "not_running", Some("0.6.0"), 7981),
            status("effectcraft", "not_installed", None, 9877),
            status("filmcraft", "not_installed", None, 9876),
            status("figcraft", "not_installed", None, 7982),
            status("soundcraft", "not_installed", None, 7801),
            status("anicraft", "not_installed", None, 7992),
            status("materialcraft", "not_installed", None, 7988),
            status("texturecraft", "not_installed", None, 7987),
            status("solidcraft", "not_installed", None, 7989),
            status("cadcraft", "not_installed", None, 7983),
            status("pdfcraft", "not_installed", None, 7991),
            status("wordcraft", "not_installed", None, 7986),
            status("gridcraft", "not_installed", None, 7985),
            status("deckcraft", "not_installed", None, 7984),
        ]))),
        workdir: workdir.clone(),
    };
    let socket = dir.path().join("craftcrew.sock");
    let server = Server::bind(&socket).unwrap();
    let handle: ServerHandle = server.handle();
    let served = daemon.clone();
    std::thread::spawn(move || server.run(served));

    let ctx = egui::Context::default();
    let mut h = harness(CraftCrewApp::new(UiState::default()));
    let link = DaemonLink::spawn(LinkConfig { socket, client: "test".into(), starter: None, retry: Duration::from_millis(50) }, ctx);
    // The harness has its own context: the link only needs one to wake.
    *h.state_mut() = CraftCrewApp::new(UiState::default()).with_link(link);
    until(&mut h, "connected", |a| a.state.connection.is_connected() && a.state.apps.len() == CraftApp::ALL.len() && !a.state.updates.is_empty());

    // The last screenshot from the folder of the app's last task, as a thumbnail.
    until(&mut h, "shot", |a| a.state.shots.get(&CraftApp::VectorCraft).is_some_and(|p| p.ends_with("02-vectorcraft.png")));
    let shot = workdir.join("screenshots/02-vectorcraft.png").display().to_string();
    until(&mut h, "thumbnail", |a| a.thumbs.loaded(&shot));

    // A state for every card.
    h.get_by_label("Running · :7979");
    h.get_by_label("No channel");
    h.get_by_label("Not running");
    h.get_by_role_and_label(Role::Button, "Install 0.6.0");
    assert_eq!(h.query_all_by_role_and_label(Role::Button, "Install").count(), CraftApp::ALL.len() - 4, "no version known for the rest");

    // Nothing CraftCrew started runs yet: the button waits.
    let quit_started = "Quit apps CraftCrew started";
    assert!(h.get_by_role_and_label(Role::Button, quit_started).accesskit_node().is_disabled());
    assert_eq!(h.query_all_by_label("started by CraftCrew").count(), 0);

    // Start.
    h.get_by_role_and_label(Role::Button, "Start").click();
    until(&mut h, "start", |a| a.state.app(CraftApp::DesignCraft).state == AppState::RunningWithChannel);
    assert_eq!(asked(&daemon, "apps.start").unwrap()["app"], "designcraft");
    h.get_by_label("DesignCraft is running with the channel on port 7878.");

    // CraftCrew started DesignCraft (the daemon says so in the app's status): marked, and it may
    // be quit with the others CraftCrew started.
    let mut designcraft = status("designcraft", "running_with_channel", Some("0.6.0"), 7878);
    designcraft["started_by_craftcrew"] = json!(true);
    handle.push(&Push::App(serde_json::from_value(designcraft).unwrap()));
    until(&mut h, "marked", |a| a.state.app(CraftApp::DesignCraft).started_by_craftcrew);
    h.get_by_label("started by CraftCrew");
    let button = h.get_by_role_and_label(Role::Button, quit_started);
    assert!(!button.accesskit_node().is_disabled());
    button.click();
    until(&mut h, "stop_started", |_| asked(&daemon, "apps.stop_started").is_some());
    assert_eq!(asked(&daemon, "apps.stop_started").unwrap(), json!({}), "the regular way, no force");
    until(&mut h, "notice", |a| a.state.notices.last_text() == Some("Quit: DesignCraft."));
    handle.push(&Push::App(serde_json::from_value(status("designcraft", "not_running", Some("0.6.0"), 7878)).unwrap()));
    until(&mut h, "quit", |a| a.state.app(CraftApp::DesignCraft).state == AppState::NotRunning);
    assert_eq!(h.query_all_by_label("started by CraftCrew").count(), 0);
    assert!(h.get_by_role_and_label(Role::Button, quit_started).accesskit_node().is_disabled());
    // The rest of the test goes on with DesignCraft running.
    h.get_by_role_and_label(Role::Button, "Start").click();
    until(&mut h, "start again", |a| a.state.app(CraftApp::DesignCraft).state == AppState::RunningWithChannel);

    // Restart with the channel: only after the question.
    h.get_by_role_and_label(Role::Button, "Restart with channel").click();
    h.run_steps(2);
    assert_eq!(h.state().state.dialog, Some(Dialog::Restart(CraftApp::PhotoCraft)));
    h.get_by_label("Restart PhotoCraft with the channel?");
    assert!(asked(&daemon, "apps.restart").is_none(), "nothing before the answer");
    h.get_by_role_and_label(Role::Button, "Cancel").click();
    h.run_steps(2);
    assert_eq!(h.state().state.dialog, None);
    h.get_by_role_and_label(Role::Button, "Restart with channel").click();
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, "Restart").click();
    until(&mut h, "restart", |a| a.state.app(CraftApp::PhotoCraft).state == AppState::RunningWithChannel);
    assert_eq!(asked(&daemon, "apps.restart").unwrap(), json!({"app": "photocraft", "confirmed": true}));

    // Stop.
    let stop = h.query_all_by_role_and_label(Role::Button, "Stop").next().unwrap();
    stop.click();
    until(&mut h, "stop", |a| a.state.app(CraftApp::VectorCraft).state == AppState::NotRunning);

    // Install: the plan first, then what it says.
    h.get_by_role_and_label(Role::Button, "Install 0.6.0").click();
    until(&mut h, "plan", |a| matches!(a.state.dialog, Some(Dialog::Install(_))));
    h.get_by_label("Install LightCraft 0.6.0?");
    h.get_by_label("Downloaded and checked: lightcraft-0.6.0.dmg");
    h.get_by_label("The photo library stays yours.");
    assert!(asked(&daemon, "updates.apply").is_none());
    h.get_by_role_and_label(Role::Button, "Confirm install").click();
    until(&mut h, "install", |a| a.state.app(CraftApp::LightCraft).installed);
    assert_eq!(asked(&daemon, "updates.apply").unwrap()["to_version"], "0.6.0");
    h.get_by_label("LightCraft 0.6.0 is installed.");

    // A task's stream and screenshot arrive as pushes.
    handle.push(&Push::Task(
        serde_json::from_value(json!({"id": "t2", "kind": "agent", "state": "running", "apps": ["photocraft"],
        "agent": "codex", "permission": "dangerous", "title": "x", "created_at": 2, "started_at": 2, "finished_at": null}))
        .unwrap(),
    ));
    let event = |e: AgentEvent| Push::Event { task_id: "t2".into(), event: e };
    handle.push(&event(AgentEvent::ToolCall { name: "app_call".into(), input: json!({"app": "photocraft", "method": "document.inspect"}) }));
    handle.push(&event(AgentEvent::Text { text: "Raising the contrast.".into() }));
    handle.push(&event(AgentEvent::Screenshot {
        app: CraftApp::PhotoCraft,
        path: workdir.join("screenshots/01-vectorcraft.png").display().to_string(),
    }));
    until(&mut h, "stream", |a| a.state.stream_tail("t2", 4).len() == 2 && a.state.shots.contains_key(&CraftApp::PhotoCraft));
    h.get_by_label("→ document.inspect");
    h.get_by_label("Raising the contrast.");
    h.get_by_label("Skip permissions");
    assert!(!h.get_by_role_and_label(Role::Button, "Stop all").accesskit_node().is_disabled());
    assert_eq!(h.state().state.connection, Connection::Connected { version: "test".into(), pid: 1 });
    handle.stop();
}

/// An app whose CLI is from another release (the app updated outside CraftCrew): the card says
/// so and offers the install of the matching one; a matching CLI says nothing.
#[test]
fn a_cli_from_another_release_is_said_and_the_matching_one_offered() {
    let dir = tempfile::tempdir().unwrap();
    let with_cli = |app: &str, version: &str, cli: &str| {
        let mut s = status(app, "not_running", Some(version), 7981);
        s["cli_version"] = json!(cli);
        s["cli_matches"] = json!(version == cli);
        s
    };
    let daemon = FakeDaemon {
        asked: Arc::default(),
        apps: Arc::new(Mutex::new(json!([
            with_cli("designcraft", "0.22.0", "0.20.1"),
            with_cli("figcraft", "0.19.0", "0.19.0"),
            status("vectorcraft", "not_running", Some("0.9.0"), 7979),
        ]))),
        workdir: dir.path().to_path_buf(),
    };
    let socket = dir.path().join("craftcrew.sock");
    let server = Server::bind(&socket).unwrap();
    let handle: ServerHandle = server.handle();
    let served = daemon.clone();
    std::thread::spawn(move || server.run(served));
    let link =
        DaemonLink::spawn(LinkConfig { socket, client: "test".into(), starter: None, retry: Duration::from_millis(50) }, egui::Context::default());
    let mut h = harness(CraftCrewApp::new(UiState::default()).with_link(link));
    until(&mut h, "connected", |a| a.state.connection.is_connected() && a.state.apps.len() == 3);
    assert_eq!(h.state().state.app(CraftApp::DesignCraft).cli_matches, Some(false));

    // Only DesignCraft's card: FigCraft's CLI matches, VectorCraft has none.
    assert_eq!(h.query_all_by_label("CLI 0.20.1, app 0.22.0").count(), 1);
    assert_eq!(h.query_all_by_label_contains("CLI 0.19.0").count(), 0);
    let install = "Install matching CLI";
    assert_eq!(h.query_all_by_role_and_label(Role::Button, install).count(), 1);
    assert!(asked(&daemon, "updates.prepare").is_none());
    // Laid out on the card: the words and the button side by side or one under the other, whole
    // and not over each other, under the card's name.
    let (badge, button) = (h.get_by_label("CLI 0.20.1, app 0.22.0").rect(), h.get_by_role_and_label(Role::Button, install).rect());
    let name = h.get_by_role_and_label(Role::Label, "DesignCraft").rect();
    assert!(!badge.intersects(button), "{badge:?} {button:?}");
    assert!(badge.width() > 100.0 && button.width() > 120.0 && badge.height() >= 18.0 && button.height() >= 22.0, "{badge:?} {button:?}");
    assert!(badge.top() > name.bottom() && button.top() > name.bottom(), "{name:?} {badge:?} {button:?}");
    assert!(badge.left() >= 0.0 && button.right() <= 1440.0 && (button.left() - badge.left()).abs() < 520.0, "{badge:?} {button:?}");

    // One click asks for the plan of the CLI of the installed version; it installs once confirmed.
    h.get_by_role_and_label(Role::Button, install).click();
    until(&mut h, "plan", |a| matches!(a.state.dialog, Some(Dialog::Install(_))));
    assert_eq!(asked(&daemon, "updates.prepare").unwrap(), json!({"app": "designcraft", "action": "install_cli"}));
    assert!(asked(&daemon, "updates.apply").is_none());
    h.get_by_role_and_label(Role::Button, "Cancel").click();
    h.run_steps(2);

    // Installed: the daemon says the CLI matches now, and the card says nothing more.
    handle.push(&Push::App(serde_json::from_value(with_cli("designcraft", "0.22.0", "0.22.0")).unwrap()));
    until(&mut h, "matches", |a| a.state.app(CraftApp::DesignCraft).cli_matches == Some(true));
    assert_eq!(h.query_all_by_label("CLI 0.20.1, app 0.22.0").count(), 0);
    assert_eq!(h.query_all_by_role_and_label(Role::Button, install).count(), 0);
    handle.stop();
}

/// AniCraft is used only headless, with the CLI of its own bundle: its card says so and has no
/// Start, and it stands with the video and audio apps.
#[test]
fn anicraft_s_card_is_a_headless_one() {
    let dir = tempfile::tempdir().unwrap();
    let mut anicraft = status("anicraft", "not_running", Some("0.2.1"), 7992);
    anicraft["cli_version"] = json!("0.2.1");
    anicraft["cli_matches"] = json!(true);
    let daemon = FakeDaemon {
        asked: Arc::default(),
        apps: Arc::new(Mutex::new(json!([anicraft, status("filmcraft", "not_running", Some("0.6.0"), 9876)]))),
        workdir: dir.path().to_path_buf(),
    };
    let socket = dir.path().join("craftcrew.sock");
    let server = Server::bind(&socket).unwrap();
    let handle: ServerHandle = server.handle();
    let served = daemon.clone();
    std::thread::spawn(move || server.run(served));
    let link =
        DaemonLink::spawn(LinkConfig { socket, client: "test".into(), starter: None, retry: Duration::from_millis(50) }, egui::Context::default());
    let mut h = harness(CraftCrewApp::new(UiState::default()).with_link(link));
    until(&mut h, "connected", |a| a.state.connection.is_connected() && a.state.apps.len() == 2);

    h.get_by_role_and_label(Role::Label, "AniCraft");
    h.get_by_label("Ready (headless)");
    h.get_by_label("Works without a window");
    assert_eq!(craftcrew_proto::CraftApp::AniCraft.group(), craftcrew_proto::AppGroup::VideoAudio);
    h.get_by_role_and_label(Role::Label, craftcrew_proto::AppGroup::VideoAudio.label());
    // One Start: FilmCraft's. AniCraft's window is never started from here.
    assert_eq!(h.query_all_by_role_and_label(Role::Button, "Start").count(), 1);
    assert_eq!(h.query_all_by_label_contains("CLI 0.2.1").count(), 0, "the CLI of the bundle is the app's own");
    handle.stop();
}
