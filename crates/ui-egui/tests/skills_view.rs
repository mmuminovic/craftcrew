//! Settings › Skills with `egui_kittest`, linked to a fake daemon: CraftCrew's skills, and "Your
//! Claude skills" — off until turned on, then the list with what each skill is made of and its
//! search.

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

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
    Harness::builder().with_size(egui::vec2(1400.0, 2400.0)).build_ui_state(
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
        assert!(started.elapsed() < Duration::from_secs(10), "{what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[derive(Clone, Default)]
struct FakeDaemon {
    asked: Arc<Mutex<Vec<(String, Value)>>>,
    sources: Arc<Mutex<Vec<String>>>,
}

impl FakeDaemon {
    fn asked(&self, method: &str) -> Vec<Value> {
        self.asked.lock().unwrap().iter().filter(|(m, _)| m == method).map(|(_, p)| p.clone()).collect()
    }
}

fn found(id: &str, description: &str, kind: &str, extra: Value) -> Value {
    let (source, name) = id.split_once(':').unwrap();
    let mut skill = json!({"id": id, "name": name, "description": description, "source": source, "path": format!("~/.{source}/skills/{name}"),
        "files": 2, "kind": kind, "installed_as": name});
    for (key, value) in extra.as_object().unwrap() {
        skill[key] = value.clone();
    }
    skill
}

impl Handler for FakeDaemon {
    fn handle(&self, _: &mut Ctx, method: &str, params: Value) -> Result<Value, String> {
        self.asked.lock().unwrap().push((method.to_owned(), params.clone()));
        let mut sources = self.sources.lock().unwrap();
        match method {
            "hello" => Ok(json!({"protocol": PROTOCOL_VERSION, "version": "test", "pid": 1})),
            "doctor" => Ok(json!({"agents": [], "apps": [], "updates": [], "shell_api_vars": [], "daemon_api_vars": []})),
            "config.all" => Ok(json!({"path": "/h/config.toml", "config": {"skills": {"disabled": [], "sources": sources.clone()}}})),
            "config.set" => {
                assert_eq!(params["key"], "skills.sources");
                *sources = serde_json::from_str(params["value"].as_str().unwrap()).unwrap();
                Ok(json!({"value": params["value"]}))
            }
            "skills.list" => Ok(json!([
                {"name": "craftcrew-basics", "description": "How to work through CraftCrew.", "builtin": true, "enabled": true},
                {"name": "house-rules", "description": "Our house rules.", "builtin": false, "enabled": true}
            ])),
            // Nothing is looked at until a source is on.
            "skills.discover" if sources.is_empty() => Ok(json!({})),
            "skills.discover" => Ok(json!({
                "sources": [{"id": "claude", "path": "~/.claude/skills", "found": true, "skills": 3},
                    {"id": "agents", "path": "~/.agents/skills", "found": true, "skills": 1}],
                "skills": [
                    found("claude:poster-rules", "Our poster rules.", "text", json!({"left_out": ["allowed-tools", "hooks"]})),
                    found("claude:render-kit", "Renders things.", "needs_programs", json!({"reason": "it has files that are not text: scripts/render.py"})),
                    found("claude:voice-kit", "Voices for videos.", "text", json!({"flags": ["api_key", "sign_in"], "keys": ["ELEVENLABS_API_KEY"]})),
                    found("agents:hook-writer", "Hooks for posts.", "text", json!({})),
                ],
            })),
            "agents.limits" | "tasks.list" | "apps.list" | "approvals.list" | "sessions.list" | "templates.list" | "agents.models" => Ok(json!([])),
            other => Err(format!("unknown method \"{other}\"")),
        }
    }
}

#[test]
fn your_claude_skills_are_listed_and_searched() {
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
    until(&mut h, "connected", |a| a.state.connection.is_connected());
    h.state_mut().state.screen = Screen::Settings;
    until(&mut h, "settings", |a| a.state.settings.config.is_some() && a.state.skills_view.library.is_some());

    // CraftCrew's skills, and what "on" means: not "every task gets it".
    h.get_by_role_and_label(Role::CheckBox, "craftcrew-basics");
    h.get_by_role_and_label(Role::CheckBox, "house-rules (yours)");
    h.get_by_label_contains("On: an agent may be given it for a message it fits");

    // The user's libraries: off until turned on, and it says they are only read.
    h.get_by_label("Your Claude skills");
    h.get_by_label_contains("They are only read, and none is given to an agent unless a session chooses it.");
    assert!(h.query_by_label("claude:poster-rules").is_none());
    h.get_by_role_and_label(Role::Button, "Look in my skill folders").click();
    until(&mut h, "the libraries", |a| a.state.skills_view.library.as_ref().is_some_and(|l| l.skills.len() == 4));
    assert_eq!(daemon.asked("config.set")[0], json!({"key": "skills.sources", "value": "[\"~/.claude/skills\", \"~/.agents/skills\"]"}));

    // Every skill once, with what it is made of and what its text names.
    h.get_by_label("~/.claude/skills · 3 skills");
    h.get_by_label("~/.agents/skills · 1 skill");
    for id in ["claude:poster-rules", "claude:render-kit", "claude:voice-kit", "agents:hook-writer"] {
        h.get_by_label(id);
    }
    assert_eq!(h.query_all_by_label("text").count(), 3);
    h.get_by_label("needs programs");
    h.get_by_label("names an API key");
    h.get_by_label("asks to sign in");
    h.get_by_label_contains("4 of 4 shown; 3 are text.");

    // The search: a name, a word of the description, a kind, a mark.
    let search = |h: &mut Harness<'static, CraftCrewApp>, query: &str| {
        h.state_mut().state.skills_view.search = query.to_owned();
        h.run_steps(2);
        ["claude:poster-rules", "claude:render-kit", "claude:voice-kit", "agents:hook-writer"]
            .into_iter()
            .filter(|id| h.query_by_label(id).is_some())
            .collect::<Vec<_>>()
    };
    assert_eq!(search(&mut h, "poster"), ["claude:poster-rules"]);
    assert_eq!(search(&mut h, "needs programs"), ["claude:render-kit"]);
    assert_eq!(search(&mut h, "elevenlabs"), ["claude:voice-kit"]);
    assert_eq!(search(&mut h, "agents:"), ["agents:hook-writer"]);
    assert!(search(&mut h, "no such thing").is_empty());
    h.get_by_label("No skill matches.");
    assert_eq!(search(&mut h, "").len(), 4);

    // Typed into the field, like any search.
    let heading = h.get_by_label("Your Claude skills").rect().top();
    let field = h
        .query_all_by_role(Role::TextInput)
        .filter(|n| n.rect().top() > heading)
        .min_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
        .expect("the search field under the heading");
    field.focus();
    field.type_text("hooks");
    h.run_steps(3);
    assert_eq!(h.state().state.skills_view.search, "hooks");
    assert!(h.query_by_label("claude:render-kit").is_none());
    h.get_by_label("agents:hook-writer");

    // Turned off again: nothing of the libraries is shown.
    h.get_by_role_and_label(Role::Button, "Stop looking").click();
    until(&mut h, "off", |a| a.state.skills_view.library.as_ref().is_some_and(|l| l.skills.is_empty()));
    assert_eq!(daemon.asked("config.set")[1], json!({"key": "skills.sources", "value": "[]"}));
    assert!(h.query_by_label("claude:poster-rules").is_none());
    h.get_by_role_and_label(Role::Button, "Look in my skill folders");
    handle.stop();
}
