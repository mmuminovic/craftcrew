//! The Settings screen with `egui_kittest`, linked to a fake daemon (an in-process `craftcrew-ipc`
//! server) that keeps a config the way `config.toml` would.

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use craftcrew_ipc::{Ctx, Handler, Server};
use craftcrew_proto::ipc::PROTOCOL_VERSION;
use craftcrew_proto::{AgentKind, PermissionMode};
use craftcrew_ui_egui::CraftCrewApp;
use craftcrew_ui_egui::link::{DaemonLink, LinkConfig};
use craftcrew_ui_egui::settings_screen::NO_API_KEYS;
use craftcrew_ui_egui::state::{Screen, UiState};
use egui::Key;
use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use egui_kittest::{Harness, Node};
use serde_json::{Value, json};

fn harness(app: CraftCrewApp) -> Harness<'static, CraftCrewApp> {
    Harness::builder().with_size(egui::vec2(1400.0, 2000.0)).build_ui_state(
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
        assert!(started.elapsed() < Duration::from_secs(10), "{what}: {:?}", h.state().state.settings.results);
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// The one of several nodes nearest the top (the screen's, above the prompt bar's).
fn top<'a>(nodes: impl Iterator<Item = Node<'a>>) -> Node<'a> {
    nodes.min_by(|a, b| a.rect().top().total_cmp(&b.rect().top())).unwrap()
}

/// The topmost of `nodes` under the top bar (whose permission chip has the mode's name too).
fn below_top_bar<'a>(nodes: impl Iterator<Item = Node<'a>>) -> Node<'a> {
    top(nodes.filter(|n| n.rect().top() > craftcrew_ui_egui::shell::TOP_BAR_HEIGHT))
}

#[derive(Clone)]
struct FakeDaemon {
    asked: Arc<Mutex<Vec<(String, Value)>>>,
    config: Arc<Mutex<Value>>,
}

fn put(config: &mut Value, key: &str, value: Option<Value>) {
    let parts: Vec<&str> = key.split('.').collect();
    let (last, parents) = parts.split_last().unwrap();
    let mut table = config;
    for p in parents {
        table = table.as_object_mut().unwrap().entry(*p).or_insert_with(|| json!({}));
    }
    match value {
        Some(v) => {
            table[*last] = v;
        }
        None => {
            table.as_object_mut().unwrap().remove(*last);
        }
    }
}

impl Handler for FakeDaemon {
    fn handle(&self, _: &mut Ctx, method: &str, params: Value) -> Result<Value, String> {
        self.asked.lock().unwrap().push((method.to_owned(), params.clone()));
        let app = |name: &str| {
            json!({"app": name, "state": "not_running", "installed": true, "path": format!("/Applications/{name}.app"), "version": "1.0",
                "running": false, "pid": null, "control_port": if name == "photocraft" { 7878 } else { 7979 }, "channel": "no_answer",
                "cli_version": null, "problem": null})
        };
        let agent = |name: &str, method: &str, version: &str| {
            json!({"agent": name, "path": format!("/bin/{name}"), "version": version, "login": "subscription", "auth_method": method,
                "subscription_type": "max", "problem": null})
        };
        let mut config = self.config.lock().unwrap();
        match method {
            "hello" => Ok(json!({"protocol": PROTOCOL_VERSION, "version": "test", "pid": 1})),
            "tasks.list" => Ok(json!([])),
            "apps.list" => Ok(json!([app("vectorcraft"), app("photocraft")])),
            "doctor" => Ok(json!({"agents": [agent("claude", "claude.ai", "2.1.296"), agent("codex", "ChatGPT", "0.162.1")], "apps": [],
            "updates": [], "shell_api_vars": [], "daemon_api_vars": [],
            // Claude Code within the tested versions; Codex updated itself past them.
            "cli_checks": [
                {"agent": "claude", "version": "2.1.296", "tested_from": "2.1.296", "tested_to": "2.1.339", "standing": "tested", "probe": {"state": "ok"}},
                {"agent": "codex", "version": "0.180.0", "tested_from": "0.162.1", "tested_to": "0.171.0", "standing": "newer", "probe": {"state": "ok"}},
            ]})),
            "config.get" => Err("none".into()),
            "config.all" => Ok(json!({"path": "/h/config.toml", "config": config.clone()})),
            "agents.limits" => Ok(json!([{"agent": "claude", "limited_until": null}, {"agent": "codex", "limited_until": 4_102_444_800_000_i64}])),
            "config.set" => {
                let (key, value) = (params["key"].as_str().unwrap(), params["value"].as_str().unwrap());
                let parsed: Value = serde_json::from_str(value).unwrap_or_else(|_| json!(value));
                put(&mut config, key, Some(parsed));
                Ok(json!({"value": value}))
            }
            "config.unset" => {
                put(&mut config, params["key"].as_str().unwrap(), None);
                Ok(json!({"value": null}))
            }
            "apps.always_on" => {
                put(&mut config, &format!("apps.{}.always_on", params["app"].as_str().unwrap()), Some(params["on"].clone()));
                Ok(json!({"app": params["app"], "on": params["on"], "port": 7979, "port_changed": false, "vars": []}))
            }
            "apps.new_token" => Ok(json!({"app": "photocraft", "path": "/h/tokens/photocraft.token", "running": false})),
            "agents.models" => Ok(json!(
                craftcrew_ui_egui::demo::catalogs()
                    .into_values()
                    .filter_map(|c| match c {
                        craftcrew_ui_egui::state::Catalog::Loaded(c) if params["agent"].as_str().is_none_or(|a| a == c.agent.as_str()) => Some(c),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
            )),
            "skills.list" => Ok(json!([
                {"name": "craftcrew-basics", "description": "How to work through CraftCrew.", "builtin": true, "enabled": true},
                {"name": "poster-rules", "description": "Our poster rules.", "builtin": false, "enabled": true}
            ])),
            other => Err(format!("unknown method \"{other}\"")),
        }
    }
}

impl FakeDaemon {
    /// Every `config.set` so far, in the order the daemon got them.
    fn sets(&self) -> Vec<Value> {
        self.asked.lock().unwrap().iter().filter(|(m, _)| m == "config.set").map(|(_, p)| p.clone()).collect()
    }

    fn last(&self, method: &str) -> Option<Value> {
        self.asked.lock().unwrap().iter().rev().find(|(m, _)| m == method).map(|(_, p)| p.clone())
    }
}

#[test]
fn every_setting_is_saved_through_the_daemon() {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("craftcrew.sock");
    let server = Server::bind(&socket).unwrap();
    let handle = server.handle();
    let daemon = FakeDaemon {
        asked: Arc::default(),
        config: Arc::new(Mutex::new(json!({
            "default_agent": "claude", "default_mode": "per_app", "default_permission": "standard", "confirm_dangerous": true,
            "max_turns": 40, "approval_timeout_s": 300, "isolate_mcp": true, "isolate_skills": true,
            "concurrency": {"global": 3, "per_app": 1, "claude": 2, "codex": 2, "gemini": 5},
            "apps": {"photocraft": {"default_permission": "read"}},
            "updates": {"check_every_hours": 6, "keep_old_versions": 2},
            "sessions": {"fresh_after_tokens": 120_000},
            "apps_lifecycle": {"quit_on_daemon_stop": true, "idle_quit_minutes": 45},
        }))),
    };
    let served = daemon.clone();
    std::thread::spawn(move || server.run(served));
    let link =
        DaemonLink::spawn(LinkConfig { socket, client: "test".into(), starter: None, retry: Duration::from_millis(50) }, egui::Context::default());
    let mut h = harness(CraftCrewApp::new(UiState::default()).with_link(link));
    until(&mut h, "connected", |a| a.state.connection.is_connected() && !a.state.agents.is_empty() && a.state.apps.len() == 2);
    h.state_mut().state.screen = Screen::Settings;
    until(&mut h, "settings", |a| a.state.settings.config.is_some());

    // Subscriptions: the note, the agents with their logins and versions, the limits.
    h.get_by_label(NO_API_KEYS);
    h.get_by_label("subscription through claude.ai (max)");
    h.get_by_label("subscription through ChatGPT (max)");
    h.get_by_label("2.1.296 · /bin/claude");
    // A CLI outside the tested versions is said under its row; a tested one says nothing.
    h.get_by_label(
        "Codex 0.180.0 is newer than the versions CraftCrew was tested with (0.162.1–0.171.0); it still takes the arguments CraftCrew starts it with. If its tasks misbehave, update CraftCrew.",
    );
    assert_eq!(h.query_all_by_label_contains("CraftCrew was tested with").count(), 1);
    // Claude and Gemini (its row too, though this daemon does not report it).
    assert_eq!(h.query_all_by_label("Plan limit not reached").count(), 2);
    // Gemini's own concurrency (`concurrency.gemini`).
    assert!(h.query_all_by_label("Antigravity").count() >= 2, "its row and the default agent's choice");
    assert!(h.query_all_by_role(Role::SpinButton).any(|n| n.accesskit_node().numeric_value() == Some(5.0)), "concurrency.gemini");
    assert!(h.query_all(egui_kittest::kittest::By::new().label_contains("Plan limit reached")).count() == 1, "Codex waits");

    // A checkbox is saved at once.
    h.get_by_role_and_label(Role::CheckBox, "Ask before sending in \"Dangerously skip permissions\" mode").click();
    until(&mut h, "confirm_dangerous", |a| !a.state.defaults.confirm_dangerous);
    assert_eq!(daemon.last("config.set").unwrap(), json!({"key": "confirm_dangerous", "value": "false"}));
    h.get_by_label("Saved: false");
    // The restart of an app opened without its channel: not asked in Dangerous mode unless this is on.
    h.get_by_role_and_label(Role::CheckBox, "Ask before restarting an app in \"Dangerously skip permissions\" mode").click();
    until(&mut h, "ask_before_restart_in_dangerous", |_| daemon.last("config.set").is_some_and(|p| p["key"] == "ask_before_restart_in_dangerous"));
    assert_eq!(daemon.last("config.set").unwrap(), json!({"key": "ask_before_restart_in_dangerous", "value": "true"}));

    // The global mode, dangerous too, with `PermissionSelect`; the prompt bar follows.
    below_top_bar(h.query_all_by_role_and_label(Role::Button, "Standard")).click();
    h.run_steps(2);
    top(h.query_all_by_role_and_label(Role::Button, "Dangerously skip permissions")).click();
    until(&mut h, "default_permission", |a| a.state.defaults.permission == PermissionMode::Dangerous);
    assert_eq!(daemon.last("config.set").unwrap(), json!({"key": "default_permission", "value": "dangerous"}));

    // The agent.
    top(h.query_all_by_role_and_label(Role::Button, "Codex")).click();
    until(&mut h, "default_agent", |a| a.state.defaults.agent == AgentKind::Codex);
    top(h.query_all_by_role_and_label(Role::Button, "Antigravity")).click();
    until(&mut h, "default_agent gemini", |a| a.state.defaults.agent == AgentKind::Gemini);
    assert_eq!(daemon.last("config.set").unwrap(), json!({"key": "default_agent", "value": "gemini"}));

    // When a session's conversation is started afresh; the Sessions screen's hint follows it.
    h.get_by_label("Fresh start after (tokens)");
    assert!(h.query_all_by_role(Role::SpinButton).any(|n| n.accesskit_node().numeric_value() == Some(120_000.0)));
    assert_eq!(h.state().state.defaults.fresh_after_tokens, 120_000);
    // How new sessions work: an agent per app unless set otherwise.
    h.get_by_label("New sessions");
    top(h.query_all_by_role_and_label(Role::Button, "One agent")).click();
    until(&mut h, "default_mode", |_| daemon.last("config.set").is_some_and(|p| p["key"] == "sessions.default_mode"));
    assert_eq!(daemon.last("config.set").unwrap(), json!({"key": "sessions.default_mode", "value": "single"}));

    // A number: dragged to the right, saved when the drag ends (not while dragging).
    let at = h.query_all_by_role(Role::SpinButton).find(|n| n.accesskit_node().numeric_value() == Some(300.0)).unwrap().rect().center();
    let press = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
    h.event(egui::Event::PointerMoved(at));
    h.event(press(true));
    h.run_steps(1);
    for dx in [10.0, 20.0, 30.0, 40.0, 50.0] {
        h.event(egui::Event::PointerMoved(at + egui::vec2(dx, 0.0)));
        h.run_steps(1);
    }
    assert!(daemon.last("config.set").is_some_and(|p| p["key"] != "approval_timeout_s"), "not while dragging");
    h.event(egui::Event::PointerButton {
        pos: at + egui::vec2(50.0, 0.0),
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: egui::Modifiers::NONE,
    });
    until(&mut h, "approval_timeout_s", |_| daemon.last("config.set").is_some_and(|p| p["key"] == "approval_timeout_s"));
    let saved: u64 = daemon.last("config.set").unwrap()["value"].as_str().unwrap().parse().unwrap();
    assert!(saved > 300, "{saved}");

    // The apps CraftCrew started: quit with CraftCrew (a checkbox), and after a while idle.
    h.get_by_label("Apps CraftCrew started");
    let quit = h.get_by_role_and_label(Role::CheckBox, "Quit them when CraftCrew stops");
    quit.scroll_to_me();
    h.run();
    h.get_by_role_and_label(Role::CheckBox, "Quit them when CraftCrew stops").click();
    until(&mut h, "quit_on_daemon_stop", |_| daemon.last("config.set").is_some_and(|p| p["key"] == "apps_lifecycle.quit_on_daemon_stop"));
    assert_eq!(daemon.last("config.set").unwrap(), json!({"key": "apps_lifecycle.quit_on_daemon_stop", "value": "false"}));
    h.get_by_label("Quit when idle");
    // Dragged, saved when the drag ends.
    let at = h.query_all_by_role(Role::SpinButton).find(|n| n.accesskit_node().numeric_value() == Some(45.0)).unwrap().rect().center();
    let press = |pressed, pos| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
    h.event(egui::Event::PointerMoved(at));
    h.event(press(true, at));
    h.run_steps(1);
    for dx in [10.0, 20.0, 30.0] {
        h.event(egui::Event::PointerMoved(at + egui::vec2(dx, 0.0)));
        h.run_steps(1);
    }
    h.event(press(false, at + egui::vec2(30.0, 0.0)));
    until(&mut h, "idle_quit_minutes", |_| daemon.last("config.set").is_some_and(|p| p["key"] == "apps_lifecycle.idle_quit_minutes"));
    let minutes: u64 = daemon.last("config.set").unwrap()["value"].as_str().unwrap().parse().unwrap();
    assert!(minutes > 45, "{minutes}");

    // Per app: where an app comes from; the topmost open one is VectorCraft.
    let build = top(h.query_all_by_role_and_label(Role::Button, "Build from source"));
    build.scroll_to_me();
    h.run();
    top(h.query_all_by_role_and_label(Role::Button, "Build from source")).click();
    until(&mut h, "source", |_| daemon.last("config.set").is_some_and(|p| p["key"].as_str().is_some_and(|k| k.ends_with(".source"))));
    assert_eq!(daemon.last("config.set").unwrap(), json!({"key": "apps.vectorcraft.source", "value": "git"}));

    // Per app: PhotoCraft's own mode cleared (the global one applies again).
    let separate: Vec<Node<'_>> = h.query_all_by_role_and_label(Role::CheckBox, "separate for this app").collect();
    assert_eq!(separate.len(), 2);
    separate.into_iter().max_by(|a, b| a.rect().top().total_cmp(&b.rect().top())).unwrap().click();
    until(&mut h, "unset", |_| daemon.last("config.unset").is_some());
    assert_eq!(daemon.last("config.unset").unwrap(), json!({"key": "apps.photocraft.default_permission"}));
    h.get_by_label("Reset to default");

    // VectorCraft: the channel always on; folders it may read.
    let from = format!("also from {}", craftcrew_ui_egui::platform::launchers("and"));
    top(h.query_all_by_role_and_label(Role::CheckBox, &from)).click();
    until(&mut h, "always_on", |_| daemon.last("apps.always_on").is_some());
    assert_eq!(daemon.last("apps.always_on").unwrap(), json!({"app": "vectorcraft", "on": true}));
    h.get_by_label("On: channel on port 7979, also from the Dock");
    // The topmost multiline field is VectorCraft's read roots (the prompt is at the bottom).
    top(h.query_all_by_role(Role::MultilineTextInput)).focus();
    h.run_steps(1);
    top(h.query_all_by_role(Role::MultilineTextInput)).type_text("/Users/ana/Pictures");
    h.run_steps(1);
    h.key_press(Key::Escape);
    until(&mut h, "roots", |_| daemon.last("config.set").is_some_and(|p| p["key"] == "apps.vectorcraft.automation_read_roots"));
    assert_eq!(daemon.last("config.set").unwrap()["value"], r#"["/Users/ana/Pictures"]"#);

    // A new PhotoCraft token.
    h.get_by_role_and_label(Role::Button, "New token").click();
    until(&mut h, "token", |_| daemon.last("apps.new_token").is_some());
    h.get_by_label("The new token is in /h/tokens/photocraft.token; PhotoCraft uses it from its next start.");

    // Skills: each on or off; off ones are in skills.disabled.
    h.get_by_label("poster-rules (yours)");
    let basics = h.get_by_role_and_label(Role::CheckBox, "craftcrew-basics");
    basics.scroll_to_me();
    // The Narrator section below it leaves room to scroll: let the scroll finish.
    h.run();
    h.get_by_role_and_label(Role::CheckBox, "craftcrew-basics").click();
    until(&mut h, "skills", |_| daemon.last("config.set").is_some_and(|p| p["key"] == "skills.disabled"));
    assert_eq!(daemon.last("config.set").unwrap()["value"], r#"["craftcrew-basics"]"#);
    handle.stop();
}

#[test]
fn each_agent_s_default_model_and_effort() {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("craftcrew.sock");
    let server = Server::bind(&socket).unwrap();
    let daemon = FakeDaemon { asked: Arc::default(), config: Arc::new(Mutex::new(json!({"default_agent": "claude", "agents": {}}))) };
    let served = daemon.clone();
    std::thread::spawn(move || server.run(served));
    let link =
        DaemonLink::spawn(LinkConfig { socket, client: "test".into(), starter: None, retry: Duration::from_millis(50) }, egui::Context::default());
    let mut h = harness(CraftCrewApp::new(UiState::default()).with_link(link));
    until(&mut h, "connected", |a| a.state.connection.is_connected() && !a.state.agents.is_empty());
    h.state_mut().state.screen = Screen::Settings;
    until(&mut h, "settings", |a| a.state.settings.config.is_some());
    h.get_by_label("Agents");
    assert!(daemon.last("agents.models").is_none(), "nothing asked before a list is opened");

    // Codex's default model (the second agent's picker), from what its CLI offers.
    h.get_all_by_label("Default (CLI default)  ⏷").nth(1).unwrap().click();
    until(&mut h, "codex's models", |a| a.state.catalog(AgentKind::Codex).is_some());
    h.run_steps(3);
    h.get_by_label("GPT-6-Sol").click();
    until(&mut h, "model saved", |_| daemon.last("config.set").is_some_and(|p| p["key"] == "agents.codex.model"));
    assert_eq!(daemon.last("config.set").unwrap(), json!({"key": "agents.codex.model", "value": "gpt-6-sol"}));
    h.run_steps(2);
    // Its efforts, its default marked; saved too.
    h.get_all_by_label("Effort: Default (CLI default)  ⏷").nth(1).unwrap().click();
    h.run_steps(3);
    h.get_by_label("medium (default)");
    h.get_by_label("ultra").click();
    until(&mut h, "effort saved", |_| daemon.last("config.set").is_some_and(|p| p["key"] == "agents.codex.effort"));
    assert_eq!(daemon.last("config.set").unwrap(), json!({"key": "agents.codex.effort", "value": "ultra"}));
    h.run_steps(2);
    // Another model.
    h.get_by_label("GPT-6-Sol  ⏷").click();
    h.run_steps(3);
    h.get_by_label("GPT-6-Luna").click();
    let luna = json!({"key": "agents.codex.model", "value": "gpt-6-luna"});
    until(&mut h, "luna", |_| daemon.sets().contains(&luna));
    // GPT-6-Luna takes no ultra: the effort went back to the CLI's, and both saves reached the
    // daemon in the order the window made them (the effort first, then the model).
    let sets = daemon.sets();
    assert_eq!(sets.get(sets.len() - 2..).unwrap(), [json!({"key": "agents.codex.effort", "value": ""}), luna], "{sets:?}");
    assert_eq!(h.state().state.agent_defaults.get(&AgentKind::Codex).map(|d| (d.model.as_str(), d.effort.as_str())), Some(("gpt-6-luna", "")));

    // Refresh models: asked again, from the CLI.
    h.get_all_by_label("Refresh models").nth(2).unwrap().click();
    until(&mut h, "refresh", |_| daemon.last("agents.models").is_some_and(|p| p["agent"] == "gemini"));
    assert_eq!(daemon.last("agents.models").unwrap(), json!({"agent": "gemini", "refresh": true}));
    until(&mut h, "gemini's models", |a| a.state.catalog(AgentKind::Gemini).is_some());
    h.get_by_label("3 models from the CLI (1.4.3)");
}

/// Saves go to the daemon one after the other, in the order they were made: of many saves of one
/// key the last one stays (each on a thread of its own, they arrived in any order).
#[test]
fn saves_of_one_key_reach_the_daemon_in_order() {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("craftcrew.sock");
    let server = Server::bind(&socket).unwrap();
    let daemon = FakeDaemon { asked: Arc::default(), config: Arc::new(Mutex::new(json!({}))) };
    let served = daemon.clone();
    std::thread::spawn(move || server.run(served));
    let link =
        DaemonLink::spawn(LinkConfig { socket, client: "test".into(), starter: None, retry: Duration::from_millis(50) }, egui::Context::default());
    let started = Instant::now();
    while !link.is_connected() {
        assert!(started.elapsed() < Duration::from_secs(10), "connected");
        std::thread::sleep(Duration::from_millis(5));
    }
    const SAVES: usize = 60;
    for n in 0..SAVES {
        link.save("default_agent", "config.set", json!({"key": "default_agent", "value": n.to_string()}), |v| v["value"].to_string());
    }
    let mut saved = Vec::new();
    while saved.len() < SAVES {
        assert!(started.elapsed() < Duration::from_secs(20), "saved {} of {SAVES}", saved.len());
        saved.extend(link.drain().into_iter().filter_map(|e| match e {
            craftcrew_ui_egui::state::LinkEvent::Saved { key, result } => Some((key, result)),
            _ => None,
        }));
        std::thread::sleep(Duration::from_millis(5));
    }
    let wanted: Vec<Value> = (0..SAVES).map(|n| json!({"key": "default_agent", "value": n.to_string()})).collect();
    assert_eq!(daemon.sets(), wanted, "the daemon got them in the order they were made");
    assert_eq!(daemon.config.lock().unwrap()["default_agent"], json!(SAVES - 1), "the last save stays");
    let answers: Vec<(String, Result<String, String>)> = (0..SAVES).map(|n| ("default_agent".to_owned(), Ok(format!("\"{n}\"")))).collect();
    assert_eq!(saved, answers, "and the window hears of them in that order");
}
