//! Settings › Subscriptions installs a missing agent CLI and opens a sign-in, through a fake daemon
//! (an in-process `craftcrew-ipc` server): nothing is installed, no terminal is opened.

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use craftcrew_ipc::{Ctx, Handler, Server};
use craftcrew_proto::AgentKind;
use craftcrew_proto::ipc::PROTOCOL_VERSION;
use craftcrew_ui_egui::CraftCrewApp;
use craftcrew_ui_egui::link::{DaemonLink, LinkConfig};
use craftcrew_ui_egui::state::{AgentJob, Screen, UiState};
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use serde_json::{Value, json};

#[derive(Clone, Default)]
struct FakeDaemon {
    asked: Arc<Mutex<Vec<(String, Value)>>>,
}

fn agent(name: &str, path: Option<&str>, login: &str, problem: Option<&str>) -> Value {
    json!({"agent": name, "path": path, "version": path.map(|_| "1.0.0"), "login": login,
        "auth_method": if login == "subscription" { Some("claude.ai") } else { None }, "subscription_type": null, "problem": problem})
}

impl Handler for FakeDaemon {
    fn handle(&self, _: &mut Ctx, method: &str, params: Value) -> Result<Value, String> {
        self.asked.lock().unwrap().push((method.to_owned(), params.clone()));
        match method {
            "hello" => Ok(json!({"protocol": PROTOCOL_VERSION, "version": "test", "pid": 1})),
            "tasks.list" | "apps.list" => Ok(json!([])),
            "doctor" => Ok(json!({"agents": [
                    agent("claude", Some("/h/.local/bin/claude"), "subscription", None),
                    agent("codex", None, "unknown", Some("Codex (`codex`) was not found on PATH or in the usual folders.")),
                    agent("gemini", Some("/h/.local/bin/agy"), "not_logged_in", Some("Gemini is not signed in.")),
                ], "apps": [], "updates": [], "shell_api_vars": [], "daemon_api_vars": []})),
            "config.get" => Err("none".into()),
            "config.all" => Ok(json!({"path": "/h/config.toml", "config": {}})),
            "agents.limits" | "skills.list" | "agents.models" => Ok(json!([])),
            "agents.install" => Ok(json!({"agent": "codex", "installed": true, "path_change": "added $HOME/.local/bin to PATH in /h/.zshrc",
                "log": "/h/.craftcrew/logs/agents/codex-install.log",
                "status": {"agent": "codex", "path": "/h/.local/bin/codex", "version": "0.163.0", "login": "not_logged_in",
                    "auth_method": null, "subscription_type": null, "problem": "Codex is not signed in."}})),
            "agents.sign_in" => Ok(json!({"agent": params["agent"], "command": "/h/.local/bin/agy", "opened": true})),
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

fn until(h: &mut Harness<'static, CraftCrewApp>, what: &str, done: impl Fn(&CraftCrewApp) -> bool) {
    let started = Instant::now();
    loop {
        h.step();
        if done(h.state()) {
            h.run_steps(2);
            return;
        }
        assert!(started.elapsed() < Duration::from_secs(10), "{what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn a_missing_cli_installs_with_one_click_and_a_sign_in_opens_a_terminal() {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("craftcrew.sock");
    let server = Server::bind(&socket).unwrap();
    let handle = server.handle();
    let daemon = FakeDaemon::default();
    let served = daemon.clone();
    std::thread::spawn(move || server.run(served));
    let link =
        DaemonLink::spawn(LinkConfig { socket, client: "test".into(), starter: None, retry: Duration::from_millis(50) }, egui::Context::default());
    let mut h = Harness::builder().with_size(egui::vec2(1400.0, 2000.0)).build_ui_state(
        |ui, app: &mut CraftCrewApp| {
            app.logic(ui.ctx());
            app.ui(ui);
        },
        CraftCrewApp::new(UiState::default()).with_link(link),
    );
    until(&mut h, "connected", |a| a.state.agents.len() == 3);
    h.state_mut().state.screen = Screen::Settings;
    until(&mut h, "settings", |a| a.state.settings.config.is_some());

    // Codex is missing: one button installs it; one missing CLI needs no "Install all".
    assert_eq!(h.query_all_by_label("Install all missing (1)").count(), 0);
    assert_eq!(h.query_all_by_role_and_label(Role::Button, "Install Claude Code").count(), 0, "Claude is there");
    h.get_by_role_and_label(Role::Button, "Install Codex").click();
    until(&mut h, "installed", |a| matches!(a.state.agent_jobs.get(&AgentKind::Codex), Some(AgentJob::Installed(_))));
    assert_eq!(daemon.last("agents.install").unwrap(), json!({"agent": "codex"}));
    h.get_by_label("Codex 0.163.0 is installed. Added $HOME/.local/bin to PATH in /h/.zshrc: open a new terminal to use it.");
    // It is there now, but not signed in.
    assert_eq!(h.state().state.agents.iter().find(|a| a.agent == AgentKind::Codex).and_then(|a| a.path.as_deref()), Some("/h/.local/bin/codex"));

    // Gemini is installed but not signed in: "Sign in" opens a terminal.
    let sign_in = h.query_all_by_role_and_label(Role::Button, "Sign in").count();
    assert_eq!(sign_in, 2, "Codex and Gemini");
    h.query_all_by_role_and_label(Role::Button, "Sign in").last().unwrap().click();
    until(&mut h, "signing in", |a| matches!(a.state.agent_jobs.get(&AgentKind::Gemini), Some(AgentJob::SigningIn(_))));
    assert_eq!(daemon.last("agents.sign_in").unwrap(), json!({"agent": "gemini"}));
    h.get_by_label("A terminal is open: sign in there with your subscription, then Check again.");

    // "Check again" asks doctor again.
    let before = daemon.count("doctor");
    h.query_all_by_role_and_label(Role::Button, "Check again").next().unwrap().click();
    let started = Instant::now();
    while daemon.count("doctor") == before {
        h.step();
        assert!(started.elapsed() < Duration::from_secs(10), "doctor again");
        std::thread::sleep(Duration::from_millis(10));
    }
    handle.stop();
}
