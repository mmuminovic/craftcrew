//! The Updates screen with `egui_kittest`, linked to a fake daemon (an in-process `orkestar-ipc`
//! server): the table, nothing without a confirmation, live progress, rollback, the CLI, the count.

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Pravila).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use orkestar_ipc::{Ctx, Handler, Server};
use orkestar_proto::ipc::{InstallProgress, PROTOCOL_VERSION, Push};
use orkestar_proto::{CraftApp, InstallAction};
use orkestar_ui_egui::OrkestarApp;
use orkestar_ui_egui::link::{DaemonLink, LinkConfig};
use orkestar_ui_egui::state::{Dialog, Screen, UiState};
use orkestar_ui_egui::updates_screen::available;
use serde_json::{Value, json};

fn harness(app: OrkestarApp) -> Harness<'static, OrkestarApp> {
    Harness::builder().with_size(egui::vec2(1400.0, 900.0)).build_ui_state(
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
        assert!(started.elapsed() < Duration::from_secs(10), "{what}: {:?} {:?}", h.state().state.busy, h.state().state.app_results);
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn release(version: &str) -> Value {
    json!({"tag": format!("v{version}"), "version": version, "name": null, "published_at": null, "url": null, "dmg": null, "cli_zip": null, "sums": null})
}

fn update(app: &str, installed: Option<&str>, latest: Option<&str>, state: &str, previous: Option<&str>) -> Value {
    json!({"app": app, "installed": installed, "latest": latest.map(release), "state": state, "checked_at": 1, "error": null,
        "cached": true, "previous": previous})
}

fn status(app: &str, version: Option<&str>, running: bool, cli: Option<&str>) -> Value {
    let installed = version.is_some();
    json!({"app": app, "state": if running { "running_with_channel" } else if installed { "not_running" } else { "not_installed" },
        "installed": installed, "path": installed.then(|| format!("/Applications/{app}.app")), "version": version, "running": running,
        "pid": null, "control_port": 7979, "channel": "no_answer", "cli_version": cli, "problem": null})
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
            "config.get" => Err("nema".into()),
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
                update("photocraft", Some("0.7.0"), Some("0.7.0"), "up_to_date", None),
                update("lightcraft", None, Some("0.6.0"), "available", None),
                update("designcraft", None, None, "unknown", None),
                update("effectcraft", None, None, "unknown", None),
                update("filmcraft", None, None, "unknown", None),
            ])),
            "updates.prepare" => {
                let action = params["action"].as_str().unwrap_or_default();
                let (from, to, steps) = match action {
                    "rollback" => ("0.9.0", "0.8.0", vec!["Vratiću VectorCraft-0.8.0.app na njegovo mesto."]),
                    "install_cli" => ("0.9.0", "0.9.0", vec!["Raspakovaću vectorcraft-cli 0.9.0."]),
                    _ => (
                        "0.9.0",
                        "0.10.0",
                        vec![
                            "Premestiću VectorCraft.app (0.9.0) u ~/.orkestar/stare-verzije/VectorCraft-0.9.0.app.",
                            "Kopiraću VectorCraft 0.10.0 iz DMG-a na njegovo mesto.",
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
                    "old_path": "/h/stare-verzije/VectorCraft-0.9.0.app", "cli_path": null, "cli_version": null, "restarted": true,
                    "warnings": ["Gatekeeper (spctl) ne prihvata VectorCraft"]}))
            }
            other => Err(format!("nepoznata metoda „{other}“")),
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
    let socket = dir.path().join("ork.sock");
    let server = Server::bind(&socket).unwrap();
    let handle = server.handle();
    let daemon = FakeDaemon::default();
    let served = daemon.clone();
    std::thread::spawn(move || server.run(served));
    let link =
        DaemonLink::spawn(LinkConfig { socket, client: "test".into(), starter: None, retry: Duration::from_millis(50) }, egui::Context::default());
    let mut h = harness(OrkestarApp::new(UiState::default()).with_link(link));
    until(&mut h, "connected", |a| a.state.connection.is_connected() && a.state.apps.len() == 6);
    h.state_mut().state.screen = Screen::Updates;
    // Opening the screen asks `updates.list`.
    until(&mut h, "updates", |a| a.state.updates.len() == 6);
    assert_eq!(daemon.last("updates.list").unwrap(), json!({"refresh": false}));
    // The menu's count: one update, one install.
    assert_eq!(available(&h.state().state), 2);

    // The table.
    for head in ["Aplikacija", "Instalirano", "Najnovije zvanično", "MCP CLI"] {
        h.get_by_label(head);
    }
    h.get_by_label("photocraft-cli 0.7.0");
    h.get_by_label("Najnovije");
    h.get_by_role_and_label(Role::Button, "Instaliraj 0.6.0");
    h.get_by_role_and_label(Role::Button, "Vrati prethodnu (0.8.0)");

    // Update: downloaded and checked first, the plan shown, nothing done before the answer.
    h.get_by_role_and_label(Role::Button, "Ažuriraj na 0.10.0").click();
    until(&mut h, "plan", |a| matches!(a.state.dialog, Some(Dialog::Install(_))));
    assert_eq!(daemon.last("updates.prepare").unwrap(), json!({"app": "vectorcraft", "action": "update"}));
    h.get_by_label("Ažurirati VectorCraft sa 0.9.0 na 0.10.0?");
    h.get_by_label("vectorcraft-0.10.0-macos-universal.dmg · 265 kB · SHA256 4082ea61446676b8…");
    h.get_by_label("2. Kopiraću VectorCraft 0.10.0 iz DMG-a na njegovo mesto.");
    h.get_by_label("VectorCraft je otvoren: Orkestar ga zatvara regularno (pitaće te za nesačuvane izmene), pa ga posle ponovo pokreće.");
    h.run_steps(20);
    assert_eq!(daemon.count("updates.apply"), 0, "nothing without the confirmation");
    h.get_by_role_and_label(Role::Button, "Potvrdi ažuriranje").click();
    until(&mut h, "applying", |_| daemon.count("updates.apply") == 1);
    assert_eq!(
        daemon.last("updates.apply").unwrap(),
        json!({"app": "vectorcraft", "action": "update", "from_version": "0.9.0", "to_version": "0.10.0"})
    );
    // Live progress.
    handle.push(&Push::Progress(InstallProgress {
        app: CraftApp::VectorCraft,
        action: InstallAction::Update,
        step: "Preuzimam vectorcraft-0.10.0-macos-universal.dmg".into(),
        done: Some(132_500),
        total: Some(265_000),
    }));
    until(&mut h, "progress", |a| a.state.progress.contains_key(&CraftApp::VectorCraft));
    h.get_by_label("Preuzimam vectorcraft-0.10.0-macos-universal.dmg");
    // The bar (beside the spinner) is half full (in percent).
    let bars: Vec<Option<f64>> = h.query_all_by_role(Role::ProgressIndicator).map(|n| n.accesskit_node().numeric_value()).collect();
    assert!(bars.iter().any(|v| v.is_some_and(|v| (v - 50.0).abs() < 0.5)), "{bars:?}");
    *daemon.release_apply.lock().unwrap() = true;
    until(&mut h, "done", |a| a.state.busy.is_empty() && a.state.app_results.contains_key(&CraftApp::VectorCraft));
    h.get_by_label("VectorCraft je ažuriran na 0.10.0. Prethodna verzija je u /h/stare-verzije/VectorCraft-0.9.0.app.");
    h.get_by_label("Upozorenje: Gatekeeper (spctl) ne prihvata VectorCraft");
    assert!(h.state().state.progress.is_empty());

    // Rollback: its own question; cancelled, nothing happens.
    h.get_by_role_and_label(Role::Button, "Vrati prethodnu (0.8.0)").click();
    until(&mut h, "rollback plan", |a| matches!(a.state.dialog, Some(Dialog::Install(_))));
    h.get_by_label("Vratiti VectorCraft sa 0.9.0 na 0.8.0?");
    h.get_by_role_and_label(Role::Button, "Otkaži").click();
    h.run_steps(3);
    assert!(h.state().state.dialog.is_none());
    assert_eq!(daemon.count("updates.apply"), 1);

    // The CLI of an installed app.
    h.get_by_role_and_label(Role::Button, "Instaliraj").click();
    until(&mut h, "cli plan", |a| matches!(a.state.dialog, Some(Dialog::Install(_))));
    assert_eq!(daemon.last("updates.prepare").unwrap(), json!({"app": "vectorcraft", "action": "install_cli"}));
    h.get_by_label("Instalirati vectorcraft-cli 0.9.0?");
    h.get_by_role_and_label(Role::Button, "Otkaži").click();
    h.run_steps(3);

    // „Proveri sada“ asks GitHub again.
    h.get_by_role_and_label(Role::Button, "Proveri sada").click();
    until(&mut h, "refresh", |_| daemon.last("updates.list") == Some(json!({"refresh": true})));
    handle.stop();
}
