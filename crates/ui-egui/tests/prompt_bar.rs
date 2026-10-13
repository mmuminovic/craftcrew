//! The prompt bar with `egui_kittest`: choices, errors, dangerous mode with its question, ⌘ Enter,
//! and what reaches a fake daemon (an in-process `craftcrew-ipc` server).

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use craftcrew_ipc::{Ctx, Handler, Server};
use craftcrew_proto::ipc::{HelloReply, PROTOCOL_VERSION};
use craftcrew_ui_egui::CraftCrewApp;
use craftcrew_ui_egui::link::{DaemonLink, LinkConfig};
use craftcrew_ui_egui::permission_select::DANGEROUS_TOOLTIP;
use craftcrew_ui_egui::prompt_bar::DANGER_NOTE;
use craftcrew_ui_egui::state::{Connection, LinkEvent, Screen, UiState};
use egui::accesskit::Role;
use egui::{Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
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

fn apps() -> Value {
    let one = |app: &str, installed: bool| {
        json!({"app": app, "state": if installed { "not_running" } else { "not_installed" }, "installed": installed,
            "path": installed.then(|| format!("/Applications/{app}.app")), "version": installed.then_some("1.0"), "running": false,
            "pid": null, "control_port": null, "channel": "no_answer", "cli_version": null, "problem": null})
    };
    json!([
        one("vectorcraft", true),
        one("photocraft", true),
        one("lightcraft", false),
        one("designcraft", false),
        one("effectcraft", false),
        one("filmcraft", false)
    ])
}

/// A connected window without a link (nothing reaches a daemon).
fn offline() -> UiState {
    let mut s = UiState::default();
    s.apply(LinkEvent::Connected(HelloReply { protocol: PROTOCOL_VERSION, version: "test".into(), pid: 1 }));
    s.apply(LinkEvent::Apps(serde_json::from_value(apps()).unwrap()));
    s
}

fn prompt_field<'a>(h: &'a Harness<'static, CraftCrewApp>) -> egui_kittest::Node<'a> {
    h.get_by_role(Role::MultilineTextInput)
}

#[test]
fn choices_and_reasons_not_to_send() {
    let mut h = harness(CraftCrewApp::new(offline()));
    h.run_steps(3);
    // Installed apps are chips (both chosen at first); the others ask to be installed.
    assert_eq!(h.state().state.prompt.apps.len(), 2);
    h.get_by_role_and_label(Role::Button, "VectorCraft");
    h.get_by_role_and_label(Role::Button, "PhotoCraft");
    for app in ["LightCraft", "DesignCraft", "EffectCraft", "FilmCraft"] {
        h.get_by_role_and_label(Role::Button, &format!("{app} · install"));
    }
    h.get_by_role_and_label(Role::Button, "One agent for all");
    h.get_by_role_and_label(Role::Button, "Agent per app");
    h.get_by_role_and_label(Role::Button, "Claude");
    h.get_by_role_and_label(Role::Button, "Codex");
    assert!(h.get_by_role_and_label(Role::Button, "Both").accesskit_node().is_disabled(), "\"Both\" needs the apps' CLIs");
    h.get_by_role_and_label(Role::Button, "Standard  ⏷");

    // An empty prompt.
    h.get_by_role_and_label(Role::Button, "Send  ⌘ Enter").click();
    h.run_steps(2);
    h.get_by_label("Write what the agent should do.");
    // No app.
    prompt_field(&h).focus();
    h.run_steps(1);
    prompt_field(&h).type_text("Draw a logo");
    h.run_steps(1);
    h.get_by_role_and_label(Role::Button, "VectorCraft").click();
    h.run_steps(1);
    h.get_by_role_and_label(Role::Button, "PhotoCraft").click();
    h.run_steps(1);
    h.key_press_modifiers(Modifiers::COMMAND, Key::Enter);
    h.run_steps(2);
    assert_eq!(h.state().state.prompt.text, "Draw a logo", "⌘ Enter is not a new line");
    h.get_by_label("Pick at least one installed app.");
    // Without a daemon nothing goes out, and the bar says so.
    h.get_by_role_and_label(Role::Button, "PhotoCraft").click();
    h.run_steps(1);
    h.key_press_modifiers(Modifiers::COMMAND, Key::Enter);
    h.run_steps(2);
    h.get_by_label("The daemon is not connected.");
    // A chip of an app that is not installed leads to the Apps screen.
    h.state_mut().state.screen = Screen::Tasks;
    h.get_by_role_and_label(Role::Button, "LightCraft · install").click();
    h.run_steps(2);
    assert_eq!(h.state().state.screen, Screen::Apps);
}

#[derive(Clone, Default)]
struct FakeDaemon {
    asked: Arc<Mutex<Vec<(String, Value)>>>,
}

impl Handler for FakeDaemon {
    fn handle(&self, _: &mut Ctx, method: &str, params: Value) -> Result<Value, String> {
        self.asked.lock().unwrap().push((method.to_owned(), params.clone()));
        match method {
            "hello" => Ok(json!({"protocol": PROTOCOL_VERSION, "version": "test", "pid": 1})),
            "tasks.list" => Ok(json!([])),
            "apps.list" => Ok(apps()),
            "doctor" => Ok(json!({"agents": [], "apps": apps(), "updates": [], "shell_api_vars": [], "daemon_api_vars": []})),
            "config.get" => Ok(json!({"value": match params["key"].as_str() {
                Some("default_agent") => "claude",
                Some("default_mode") => "single",
                Some("default_permission") => "standard",
                Some("confirm_dangerous") => "true",
                _ => return Err("unknown key".into()),
            }})),
            "config.set" => Ok(json!({"value": params["value"]})),
            "tasks.enqueue" => {
                let n = self.asked.lock().unwrap().iter().filter(|(m, _)| m == "tasks.enqueue").count();
                let apps: Vec<Value> = params["apps"].as_array().cloned().unwrap_or_default();
                let per_app = params["mode"] == "per_app";
                let groups: Vec<Vec<Value>> = if per_app { apps.into_iter().map(|a| vec![a]).collect() } else { vec![apps] };
                Ok(Value::Array(
                    groups
                        .into_iter()
                        .enumerate()
                        .map(|(i, apps)| {
                            json!({"id": format!("t{n}{i}"), "kind": "agent", "state": "queued", "apps": apps, "agent": params["agent"],
                                "permission": params.get("permission").cloned().unwrap_or(json!("standard")), "title": "x", "created_at": 0,
                                "started_at": null, "finished_at": null})
                        })
                        .collect(),
                ))
            }
            other => Err(format!("unknown method \"{other}\"")),
        }
    }
}

fn last(daemon: &FakeDaemon, method: &str) -> Option<Value> {
    daemon.asked.lock().unwrap().iter().rev().find(|(m, _)| m == method).map(|(_, p)| p.clone())
}

fn count(daemon: &FakeDaemon, method: &str) -> usize {
    daemon.asked.lock().unwrap().iter().filter(|(m, _)| m == method).count()
}

fn write(h: &mut Harness<'static, CraftCrewApp>, text: &str) {
    prompt_field(h).focus();
    h.run_steps(1);
    prompt_field(h).type_text(text);
    h.run_steps(1);
}

#[test]
fn sending_standard_then_dangerous_with_its_question() {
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
    until(&mut h, "connected", |a| a.state.connection.is_connected() && a.state.prompt.seeded && count(&daemon, "config.get") == 5);

    // The defaults of config.toml; the permission is left to the daemon (per app) until picked.
    write(&mut h, "Draw a logo");
    h.get_by_role_and_label(Role::Button, "Send  ⌘ Enter").click();
    until(&mut h, "sent", |a| a.state.prompt.sent.is_some());
    assert_eq!(
        last(&daemon, "tasks.enqueue").unwrap(),
        json!({"prompt": "Draw a logo", "apps": ["vectorcraft", "photocraft"], "mode": "single", "agent": "claude"})
    );
    // Sent: the bar says so, is empty again, and the task is opened.
    h.get_by_label("Sent: task t10 (VectorCraft + PhotoCraft · Claude)");
    assert_eq!(h.state().state.prompt.text, "");
    assert_eq!((h.state().state.screen, h.state().state.open_task.as_deref()), (Screen::Tasks, Some("t10")));

    // Agent per app, Codex, dangerous.
    h.get_by_role_and_label(Role::Button, "Agent per app").click();
    h.get_by_role_and_label(Role::Button, "Codex").click();
    h.run_steps(1);
    h.get_by_role_and_label(Role::Button, "Standard  ⏷").click();
    h.run_steps(2);
    h.ctx.global_style_mut(|s| s.interaction.tooltip_delay = 0.0);
    let item = h.get_by_role_and_label(Role::Button, "Dangerously skip permissions");
    item.hover();
    h.run_steps(2);
    h.get_by_label(DANGEROUS_TOOLTIP);
    h.get_by_role_and_label(Role::Button, "Dangerously skip permissions").click();
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, "Dangerously skip permissions  ⏷");
    h.get_by_label(DANGER_NOTE);
    write(&mut h, "Close everything");
    // ⌘ Enter: the question first, nothing sent.
    h.key_press_modifiers(Modifiers::COMMAND, Key::Enter);
    h.run_steps(2);
    assert!(h.state().state.prompt.confirming);
    h.get_by_label("Run without asking anything?");
    assert_eq!(count(&daemon, "tasks.enqueue"), 1);
    // Cancelled: still nothing.
    h.get_by_role_and_label(Role::Button, "Cancel").click();
    h.run_steps(2);
    assert!(!h.state().state.prompt.confirming);
    assert_eq!(count(&daemon, "tasks.enqueue"), 1);
    // Again, with "Don't ask again".
    h.key_press_modifiers(Modifiers::COMMAND, Key::Enter);
    h.run_steps(2);
    h.get_by_role_and_label(Role::CheckBox, "Don't ask again").click();
    h.run_steps(1);
    h.get_by_role_and_label(Role::Button, "Send without asking").click();
    until(&mut h, "dangerous sent", |a| count(&daemon, "tasks.enqueue") == 2 && a.state.prompt.sent.is_some());
    assert_eq!(
        last(&daemon, "tasks.enqueue").unwrap(),
        json!({"prompt": "Close everything", "apps": ["vectorcraft", "photocraft"], "mode": "per_app", "agent": "codex", "permission": "dangerous"})
    );
    until(&mut h, "config.set", |_| last(&daemon, "config.set").is_some());
    assert_eq!(last(&daemon, "config.set").unwrap(), json!({"key": "confirm_dangerous", "value": "false"}));
    h.get_by_label("Sent: 2 tasks: t20 (VectorCraft · Codex), t21 (PhotoCraft · Codex)");
    assert!(h.state().state.tasks.iter().filter(|t| t.id.starts_with("t2")).all(|t| t.permission.is_dangerous()));

    // Not asked any more.
    write(&mut h, "One more time");
    h.key_press_modifiers(Modifiers::COMMAND, Key::Enter);
    until(&mut h, "third", |_| count(&daemon, "tasks.enqueue") == 3);
    assert!(!h.state().state.prompt.confirming);
    assert_eq!(h.state().state.connection, Connection::Connected { version: "test".into(), pid: 1 });
    handle.stop();
}

#[test]
fn both_agents_when_the_apps_cli_is_there() {
    let mut state = offline();
    // Only VectorCraft chosen, and its CLI is not installed: "Both" says why not.
    state.prompt.apps = [craftcrew_proto::CraftApp::VectorCraft].into_iter().collect();
    let mut h = harness(CraftCrewApp::new(state));
    h.ctx.global_style_mut(|s| s.interaction.tooltip_delay = 0.0);
    h.run_steps(3);
    assert!(h.get_by_role_and_label(Role::Button, "Both").accesskit_node().is_disabled());
    assert_eq!(
        craftcrew_ui_egui::prompt_bar::both_unavailable(&h.state().state).as_deref(),
        Some("\"Both\" needs the official CLI (vectorcraft-cli): `craftcrew install-cli vectorcraft`.")
    );
    // With vectorcraft-cli: enabled; chosen, the request asks for both agents.
    let mut apps = apps();
    apps[0]["cli_version"] = json!("1.0");
    h.state_mut().state.apply(LinkEvent::Apps(serde_json::from_value(apps).unwrap()));
    h.run_steps(2);
    let both = h.get_by_role_and_label(Role::Button, "Both");
    assert!(!both.accesskit_node().is_disabled());
    both.click();
    h.run_steps(2);
    assert!(h.state().state.prompt.both);
    h.state_mut().state.prompt.text = "Simplify the logo".into();
    let params = h.state().state.prompt_request().unwrap();
    assert_eq!(params["both"], true);
    assert_eq!(params["apps"], json!(["vectorcraft"]));
    // PhotoCraft added (no CLI): not sent, and why.
    h.state_mut().state.prompt.apps.insert(craftcrew_proto::CraftApp::PhotoCraft);
    assert!(h.state().state.prompt_request().unwrap_err().contains("photocraft-cli"));
    // Back to one agent.
    h.state_mut().state.prompt.apps.remove(&craftcrew_proto::CraftApp::PhotoCraft);
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, "Codex").click();
    h.run_steps(2);
    assert!(!h.state().state.prompt.both);
    assert!(h.state().state.prompt_request().unwrap().get("both").is_none());
}
