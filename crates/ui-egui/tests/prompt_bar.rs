//! The composer with `egui_kittest`: only on the Sessions screen, its choices (one agent, no way
//! of working, no "Both"), errors, dangerous mode with its question, ⌘ Enter, and what reaches a
//! fake daemon (an in-process `craftcrew-ipc` server) as `sessions.send`.

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use craftcrew_ipc::{Ctx, Handler, Server};
use craftcrew_proto::ipc::{HelloReply, PROTOCOL_VERSION};
use craftcrew_ui_egui::CraftCrewApp;
use craftcrew_ui_egui::link::{DaemonLink, LinkConfig};
use craftcrew_ui_egui::permission_select::DANGEROUS_TOOLTIP;
use craftcrew_ui_egui::prompt_bar::{DANGER_BANNER, SEND_KEYS};
use craftcrew_ui_egui::state::{Connection, LinkEvent, Screen, UiState};
use egui::accesskit::Role;
use egui::{Key, Modifiers};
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

fn send_label() -> String {
    format!("Send  {SEND_KEYS}")
}

/// The lowest of the buttons named `label`: the composer's, under the top bar's (its permission
/// chip has the same name).
fn lowest<'t>(h: &'t Harness<'static, CraftCrewApp>, role: Role, label: &'t str) -> egui_kittest::Node<'t> {
    h.query_all_by_role_and_label(role, label).max_by(|a, b| a.rect().min.y.total_cmp(&b.rect().min.y)).unwrap_or_else(|| panic!("no {label}"))
}

/// The lowest single-line text field: the composer's, under the top bar's search.
fn lowest_input<'t>(h: &'t Harness<'static, CraftCrewApp>) -> egui_kittest::Node<'t> {
    h.query_all_by_role(Role::TextInput).max_by(|a, b| a.rect().min.y.total_cmp(&b.rect().min.y)).unwrap()
}

/// Opens the apps' popover of the composer (it settles where it opens in a few frames).
fn open_apps(h: &mut Harness<'static, CraftCrewApp>) {
    h.get_all_by_label_contains("Apps: ").next().unwrap().click();
    h.run_steps(4);
}

/// Opens the composer's model chip ("Model: Claude · Default · Effort default").
fn open_model(h: &mut Harness<'static, CraftCrewApp>) {
    h.get_all_by_label_contains("Model: ").next().unwrap().click();
    h.run_steps(4);
}

/// The same with a daemon, once the agent's models are in: the popover opens upwards, so the list
/// moves its agent buttons when it comes in.
fn open_model_loaded(h: &mut Harness<'static, CraftCrewApp>) {
    open_model(h);
    until(h, "the agent's models", |a| a.state.catalog(a.state.prompt_agent()).is_some());
}

/// Opens the composer's Options (the template, the switches, the permission mode).
fn open_options(h: &mut Harness<'static, CraftCrewApp>) {
    lowest(h, Role::Button, "Options").click();
    h.run_steps(4);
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
        one("filmcraft", false),
        one("figcraft", false)
    ])
}

/// A connected window on the Sessions screen without a link (nothing reaches a daemon).
fn offline() -> UiState {
    let mut s = UiState { screen: Screen::Sessions, ..UiState::default() };
    s.apply(LinkEvent::Connected(HelloReply { protocol: PROTOCOL_VERSION, version: "test".into(), pid: 1, ..Default::default() }));
    s.apply(LinkEvent::Apps(serde_json::from_value(apps()).unwrap()));
    // One agent for every app (`sessions.default_mode = "single"`): no app chosen is fine.
    s.defaults.session_mode = craftcrew_proto::SessionMode::Single;
    s
}

#[test]
fn only_the_sessions_screen_has_a_prompt() {
    let mut h = harness(CraftCrewApp::new(offline()));
    h.run_steps(3);
    h.get_by_role_and_label(Role::Button, &send_label());
    for screen in Screen::ALL.iter().copied().filter(|s| *s != Screen::Sessions) {
        h.state_mut().state.screen = screen;
        h.run_steps(3);
        assert!(h.query_by_label(&send_label()).is_none(), "{screen:?} has a prompt bar");
        assert!(h.query_by_label("Add files or folders…").is_none(), "{screen:?} has a prompt bar");
    }
    // `ui.prompt {send: true}` elsewhere sends nothing, and says where messages go.
    let mut actions = Vec::new();
    h.state_mut().state.prompt.text = "Draw a logo".into();
    craftcrew_ui_egui::prompt_bar::submit(&mut h.state_mut().state, &mut actions);
    assert!(actions.is_empty());
    assert!(h.state().state.prompt.error.as_deref().unwrap().contains("open the Sessions screen"));
}

#[test]
#[cfg_attr(not(target_os = "macos"), ignore = "macOS only: the labels name the Mac's keys")]
fn choices_and_reasons_not_to_send() {
    let mut h = harness(CraftCrewApp::new(offline()));
    h.run_steps(3);
    // The apps are in a popover: installed ones with a check box (both chosen at first); the others
    // ask to be installed.
    assert_eq!(h.state().state.prompt.apps.len(), 2);
    h.get_by_role_and_label(Role::Button, "Apps: 2 apps");
    open_apps(&mut h);
    h.get_by_role_and_label(Role::CheckBox, "VectorCraft");
    h.get_by_role_and_label(Role::CheckBox, "PhotoCraft");
    // In groups.
    for g in craftcrew_proto::AppGroup::ALL {
        h.get_by_label(g.label());
    }
    // Every other app is not installed here.
    for app in &craftcrew_proto::CraftApp::ALL[2..] {
        h.get_by_role_and_label(Role::Button, &format!("{} · install", app.display_name()));
    }
    h.get_by_role_and_label(Role::Button, "Done").click();
    h.run_steps(2);
    // The bar has no way of working and no "Both" (those are for `craftcrew run` and recipes);
    // "Agent per app" is only the session's own mode, above the chat.
    for gone in ["One agent for all", "Both"] {
        assert!(h.query_by_label(gone).is_none(), "{gone}");
    }
    assert_eq!(h.query_all_by_label("Agent per app").count(), 1, "the new session's mode switch only");
    // The modes of the next message.
    for mode in ["Talk", "Plan first", "Work"] {
        h.get_by_role_and_label(Role::Button, mode);
    }
    // The agent, its model and its effort in one chip; the agents in its popover.
    open_model(&mut h);
    h.get_by_role_and_label(Role::Button, "Claude");
    h.get_by_role_and_label(Role::Button, "Codex");
    h.get_by_role_and_label(Role::Button, "Antigravity");
    h.key_press(Key::Escape);
    h.run_steps(2);
    // The permission mode of this message is in Options.
    open_options(&mut h);
    h.get_by_role_and_label(Role::RadioButton, "Standard");
    h.get_by_role_and_label(Role::RadioButton, "Dangerously skip permissions");
    h.key_press(Key::Escape);
    h.run_steps(2);

    // An empty prompt.
    h.get_by_role_and_label(Role::Button, &send_label()).click();
    h.run_steps(2);
    h.get_by_label("Write a message.");
    // No app chosen is fine in a session: the agent may use any installed one.
    write(&mut h, "Draw a logo");
    open_apps(&mut h);
    h.get_by_role_and_label(Role::CheckBox, "VectorCraft").click();
    h.run_steps(1);
    h.get_by_role_and_label(Role::CheckBox, "PhotoCraft").click();
    h.run_steps(1);
    h.get_by_label("No app chosen: the agent may use any installed app and starts only the ones the message needs.");
    h.get_by_role_and_label(Role::Button, "Done").click();
    h.run_steps(2);
    // Without a daemon nothing goes out, and the bar says so; ⌘ Enter is not a new line.
    h.key_press_modifiers(Modifiers::COMMAND, Key::Enter);
    h.run_steps(2);
    assert_eq!(h.state().state.prompt.text, "Draw a logo", "⌘ Enter is not a new line");
    h.get_by_label("the daemon is not connected");
    // An app that is not installed leads to the Apps screen.
    open_apps(&mut h);
    h.get_by_role_and_label(Role::Button, "LightCraft · install").click();
    h.run_steps(2);
    assert_eq!(h.state().state.screen, Screen::Apps);
}

fn summary(id: &str, count: usize) -> Value {
    json!({"id": id, "title": "Logo", "workdir": format!("/tmp/none/sessions/{id}"), "created_at": 0, "updated_at": 1_000,
        "message_count": count, "state": "done", "agent": "claude"})
}

fn task(id: &str, params: &Value, state: &str) -> Value {
    json!({"id": id, "kind": "agent", "state": state, "apps": params["apps"], "agent": params["agent"],
        "permission": params.get("permission").filter(|p| *p != "default").cloned().unwrap_or(json!("standard")), "title": params["prompt"], "created_at": 0,
        "started_at": null, "finished_at": null, "session": "s1"})
}

/// One session, `s1`, made by the first message; every message is done at once.
#[derive(Clone, Default)]
struct FakeDaemon {
    asked: Arc<Mutex<Vec<(String, Value)>>>,
}

impl Handler for FakeDaemon {
    fn handle(&self, _: &mut Ctx, method: &str, params: Value) -> Result<Value, String> {
        self.asked.lock().unwrap().push((method.to_owned(), params.clone()));
        let sent: Vec<Value> = self.asked.lock().unwrap().iter().filter(|(m, _)| m == "sessions.send").map(|(_, p)| p.clone()).collect();
        match method {
            "hello" => Ok(json!({"protocol": PROTOCOL_VERSION, "version": "test", "pid": 1})),
            "tasks.list" | "approvals.list" | "tasks.events" => Ok(json!([])),
            "apps.list" => Ok(apps()),
            "doctor" => Ok(json!({"agents": [], "apps": apps(), "updates": [], "shell_api_vars": [], "daemon_api_vars": []})),
            "config.get" => Ok(json!({"value": match params["key"].as_str() {
                Some("default_agent") => "claude",
                Some("default_permission") => "standard",
                Some("confirm_dangerous") => "true",
                Some("sessions.fresh_after_tokens") => "150000",
                // These sessions have one agent for every app.
                Some("sessions.default_mode") => "single",
                _ => return Err("unknown key".into()),
            }})),
            "config.set" => Ok(json!({"value": params["value"]})),
            "agents.models" => Ok(json!(catalogs(params["agent"].as_str()))),
            "sessions.list" => Ok(if sent.is_empty() { json!([]) } else { json!([summary("s1", sent.len())]) }),
            "sessions.get" => {
                let messages: Vec<Value> = sent
                    .iter()
                    .enumerate()
                    .map(|(i, p)| {
                        let mut t = task(&format!("t{i}"), p, "done");
                        for (k, v) in [
                            ("batch_id", json!(null)),
                            ("prompt", p["prompt"].clone()),
                            ("permission_source", json!(null)),
                            ("session_id", json!("abc")),
                            ("workdir", json!("/tmp/none/sessions/s1")),
                            ("final_text", json!("Done.")),
                            ("error", json!(null)),
                            ("usage", json!(null)),
                            // "": Default (none named).
                            ("model", p.get("model").filter(|m| *m != "").cloned().unwrap_or(json!(null))),
                            ("effort", p.get("effort").filter(|e| *e != "").cloned().unwrap_or(json!(null))),
                            ("max_turns", json!(null)),
                        ] {
                            t[k] = v;
                        }
                        json!({"task": t, "events": [], "approvals": []})
                    })
                    .collect();
                let mut info = summary("s1", messages.len());
                info["messages"] = json!(messages);
                Ok(info)
            }
            "sessions.send" => Ok(json!({"session": summary("s1", sent.len()), "task": task(&format!("t{}", sent.len() - 1), &params, "queued")})),
            other => Err(format!("unknown method \"{other}\"")),
        }
    }
}

/// `agents.models {agent}`: the demo's catalogs, but `agy` is not installed.
fn catalogs(agent: Option<&str>) -> Vec<Value> {
    craftcrew_ui_egui::demo::catalogs()
        .into_values()
        .filter_map(|c| match c {
            craftcrew_ui_egui::state::Catalog::Loaded(mut c) => {
                if c.agent == craftcrew_proto::AgentKind::Gemini {
                    c.models.clear();
                    c.source = craftcrew_proto::ipc::CatalogSource::Builtin;
                    c.error = Some("agy is not installed".into());
                }
                Some(c)
            }
            _ => None,
        })
        .filter(|c| agent.is_none_or(|a| c.agent.as_str() == a))
        .map(|c| serde_json::to_value(c).unwrap())
        .collect()
}

fn last(daemon: &FakeDaemon, method: &str) -> Option<Value> {
    daemon.asked.lock().unwrap().iter().rev().find(|(m, _)| m == method).map(|(_, p)| p.clone())
}

fn count(daemon: &FakeDaemon, method: &str) -> usize {
    daemon.asked.lock().unwrap().iter().filter(|(m, _)| m == method).count()
}

fn write(h: &mut Harness<'static, CraftCrewApp>, text: &str) {
    let field = h.get_by_role(Role::MultilineTextInput);
    field.focus();
    h.run_steps(1);
    h.get_by_role(Role::MultilineTextInput).type_text(text);
    h.run_steps(1);
}

/// The session the first message made is open, loaded, and not working.
fn session_ready(a: &CraftCrewApp, messages: usize) -> bool {
    a.state.sessions.view.as_ref().is_some_and(|v| v.id() == "s1" && v.info.messages.len() == messages && !v.working())
}

#[test]
#[cfg_attr(not(target_os = "macos"), ignore = "macOS only: the labels name the Mac's keys")]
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
    let state = UiState { screen: Screen::Sessions, ..UiState::default() };
    let mut h = harness(CraftCrewApp::new(state).with_link(link));
    until(&mut h, "connected", |a| a.state.connection.is_connected() && a.state.prompt.seeded && count(&daemon, "config.get") == 16);

    // The defaults of config.toml; the permission is left to the daemon (per app) until picked.
    // No session open: the first message starts one.
    write(&mut h, "Draw a logo");
    h.get_by_role_and_label(Role::Button, &send_label()).click();
    until(&mut h, "the new session", |a| session_ready(a, 1));
    // Every choice is said (the session keeps them for its next messages): Default model and
    // effort, the default permission, no template, work.
    assert_eq!(
        last(&daemon, "sessions.send").unwrap(),
        json!({"prompt": "Draw a logo", "apps": ["vectorcraft", "photocraft"], "agent": "claude", "mode": "single", "model": "", "effort": "",
            "permission": "default", "plan_first": false, "talk": false, "template": ""})
    );
    // Sent: the bar is empty again, and the screen stays on the session.
    assert_eq!(h.state().state.prompt.text, "");
    assert_eq!((h.state().state.screen, h.state().state.sessions.open.as_deref()), (Screen::Sessions, Some("s1")));

    // Codex, dangerous: the next message of the same session.
    open_model_loaded(&mut h);
    h.get_by_role_and_label(Role::Button, "Codex").click();
    h.run_steps(1);
    h.key_press(Key::Escape);
    h.run_steps(2);
    open_options(&mut h);
    h.ctx.global_style_mut(|s| s.interaction.tooltip_delay = 0.0);
    let item = h.get_by_role_and_label(Role::RadioButton, "Dangerously skip permissions");
    item.hover();
    h.run_steps(2);
    h.get_by_label(DANGEROUS_TOOLTIP);
    h.get_by_role_and_label(Role::RadioButton, "Dangerously skip permissions").click();
    h.run_steps(2);
    assert!(h.state().state.prompt.permission.is_some_and(|p| p.is_dangerous()));
    h.key_press(Key::Escape);
    h.run_steps(2);
    // The amber line above the composer says so; its "Change" opens Options again.
    h.get_by_label(DANGER_BANNER);
    write(&mut h, "Close everything");
    // ⌘ Enter: the question first, nothing sent.
    h.key_press_modifiers(Modifiers::COMMAND, Key::Enter);
    h.run_steps(2);
    assert!(h.state().state.prompt.confirming);
    h.get_by_label("Run without asking anything?");
    assert_eq!(count(&daemon, "sessions.send"), 1);
    // Cancelled: still nothing.
    h.get_by_role_and_label(Role::Button, "Cancel").click();
    h.run_steps(2);
    assert!(!h.state().state.prompt.confirming);
    assert_eq!(count(&daemon, "sessions.send"), 1);
    // Again, with "Don't ask again".
    h.key_press_modifiers(Modifiers::COMMAND, Key::Enter);
    h.run_steps(2);
    h.get_by_role_and_label(Role::CheckBox, "Don't ask again").click();
    h.run_steps(1);
    h.get_by_role_and_label(Role::Button, "Send without asking").click();
    until(&mut h, "dangerous sent", |a| count(&daemon, "sessions.send") == 2 && session_ready(a, 2));
    assert_eq!(
        last(&daemon, "sessions.send").unwrap(),
        json!({"id": "s1", "prompt": "Close everything", "apps": ["vectorcraft", "photocraft"], "agent": "codex", "permission": "dangerous",
            "model": "", "effort": "", "plan_first": false, "talk": false, "template": ""})
    );
    until(&mut h, "config.set", |_| last(&daemon, "config.set").is_some());
    assert_eq!(last(&daemon, "config.set").unwrap(), json!({"key": "confirm_dangerous", "value": "false"}));
    assert!(h.state().state.tasks.iter().filter(|t| t.id == "t1").all(|t| t.permission.is_dangerous()));

    // Not asked any more; to Gemini this time.
    open_model_loaded(&mut h);
    h.get_by_role_and_label(Role::Button, "Antigravity").click();
    h.run_steps(1);
    h.key_press(Key::Escape);
    h.run_steps(2);
    write(&mut h, "One more time");
    h.key_press_modifiers(Modifiers::COMMAND, Key::Enter);
    until(&mut h, "third", |_| count(&daemon, "sessions.send") == 3);
    assert!(!h.state().state.prompt.confirming);
    assert_eq!(last(&daemon, "sessions.send").unwrap()["agent"], "gemini");
    assert_eq!(h.state().state.connection, Connection::Connected { version: "test".into(), pid: 1 });
    handle.stop();
}

/// Clicks the first widget labelled `label` (a row of an open popover, a button).
fn click(h: &mut Harness<'static, CraftCrewApp>, label: &str) {
    h.get_all_by_label(label).next().unwrap_or_else(|| panic!("no {label}")).click();
    h.run_steps(3);
}

#[test]
fn a_model_and_an_effort_from_what_the_cli_offers() {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("craftcrew.sock");
    let server = Server::bind(&socket).unwrap();
    let daemon = FakeDaemon::default();
    let served = daemon.clone();
    std::thread::spawn(move || server.run(served));
    let link =
        DaemonLink::spawn(LinkConfig { socket, client: "test".into(), starter: None, retry: Duration::from_millis(50) }, egui::Context::default());
    let state = UiState { screen: Screen::Sessions, ..UiState::default() };
    let mut h = harness(CraftCrewApp::new(state).with_link(link));
    until(&mut h, "connected", |a| a.state.connection.is_connected() && a.state.prompt.seeded && count(&daemon, "config.get") == 16);
    assert_eq!(count(&daemon, "agents.models"), 0, "nothing asked before a list is opened");

    // Codex: its models once the chip is opened (asked once).
    open_model_loaded(&mut h);
    click(&mut h, "Codex");
    until(&mut h, "codex's models", |a| a.state.catalog(craftcrew_proto::AgentKind::Codex).is_some());
    h.run_steps(2);
    assert_eq!(last(&daemon, "agents.models").unwrap(), json!({"agent": "codex", "refresh": false}));
    h.get_by_label("Default (CLI's)");
    click(&mut h, "GPT-6.1-Sol");
    assert_eq!(h.state().state.prompt.model.as_deref(), Some("gpt-6.1-sol"));
    // Its efforts, the CLI's own default named.
    h.get_by_label("Default (low)");
    click(&mut h, "ultra");
    assert_eq!(h.state().state.prompt.effort.as_deref(), Some("ultra"));
    // A model without that effort: back to Default.
    click(&mut h, "GPT-6-Luna");
    assert_eq!((h.state().state.prompt.model.as_deref(), h.state().state.prompt.effort.as_deref()), (Some("gpt-6-luna"), None));
    h.get_by_label("Default (medium)");
    assert!(h.query_by_label("ultra").is_none(), "GPT-6-Luna has no ultra");
    click(&mut h, "high");
    // Asked once for each agent the chip showed (Claude when it opened, then Codex).
    let codex = daemon.asked.lock().unwrap().iter().filter(|(m, p)| m == "agents.models" && p["agent"] == "codex").count();
    assert_eq!(codex, 1, "the catalog is asked for once");
    // The chip says what goes with the message.
    h.key_press(Key::Escape);
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, "Model: Codex · GPT-6-Luna · Effort high");

    // Sent with the message; another agent starts from Default again.
    write(&mut h, "Draw a logo");
    h.get_by_role_and_label(Role::Button, &send_label()).click();
    until(&mut h, "sent", |a| session_ready(a, 1));
    let sent = last(&daemon, "sessions.send").unwrap();
    assert_eq!((sent["agent"].as_str(), sent["model"].as_str(), sent["effort"].as_str()), (Some("codex"), Some("gpt-6-luna"), Some("high")));
    // The message shows who did it with what.
    h.get_by_label("Codex · gpt-6-luna · high");

    // Gemini is not installed: the list says so and offers only Default.
    open_model_loaded(&mut h);
    click(&mut h, "Antigravity");
    assert_eq!((h.state().state.prompt.model.as_deref(), h.state().state.prompt.effort.as_deref()), (None, None));
    until(&mut h, "gemini's catalog", |a| a.state.catalog(craftcrew_proto::AgentKind::Gemini).is_some());
    h.run_steps(2);
    h.get_by_label("agy is not installed — `craftcrew doctor`");
    h.key_press(Key::Escape);
    h.run_steps(2);

    // Claude: a full model name with "Other…"; Default sends no model.
    open_model_loaded(&mut h);
    click(&mut h, "Claude");
    until(&mut h, "claude's models", |a| a.state.catalog(craftcrew_proto::AgentKind::Claude).is_some());
    h.run_steps(2);
    click(&mut h, "Other…");
    // The model's field, under the top bar's search.
    lowest_input(&h).focus();
    h.run_steps(1);
    lowest_input(&h).type_text("claude-opus-4-6-20260101");
    h.run_steps(2);
    assert_eq!(h.state().state.prompt.model.as_deref(), Some("claude-opus-4-6-20260101"));
    h.key_press(Key::Escape);
    h.run_steps(2);
    write(&mut h, "Make it red");
    h.get_by_role_and_label(Role::Button, &send_label()).click();
    until(&mut h, "second", |a| session_ready(a, 2));
    let sent = last(&daemon, "sessions.send").unwrap();
    assert_eq!((sent["model"].as_str(), sent["effort"].as_str()), (Some("claude-opus-4-6-20260101"), Some("")), "{sent}");
}
