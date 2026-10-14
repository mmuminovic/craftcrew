//! The Sessions screen with `egui_kittest`: the list, a session opened as a chat with what its
//! messages did, the prompt bar sending the next message to it (`sessions.send` with its id, one
//! agent, no way of working), a new session, a message pushed while it runs, and deleting one after
//! the question.

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use craftcrew_ipc::{Ctx, Handler, Server};
use craftcrew_proto::ipc::PROTOCOL_VERSION;
use craftcrew_ui_egui::CraftCrewApp;
use craftcrew_ui_egui::link::{DaemonLink, LinkConfig};
use craftcrew_ui_egui::prompt_bar::SEND_KEYS;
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
        assert!(started.elapsed() < Duration::from_secs(10), "{what}: {:#?} {:#?}", h.state().state.sessions, h.state().state.prompt);
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn summary(id: &str, title: &str, count: u32, state: &str) -> Value {
    json!({"id": id, "title": title, "workdir": format!("/tmp/none/sessions/{id}"), "created_at": 0, "updated_at": 1_000,
        "message_count": count, "state": state, "agent": "claude"})
}

fn message(id: &str, prompt: &str, state: &str, answer: Option<&str>) -> Value {
    json!({
        "task": {"id": id, "kind": "agent", "state": state, "apps": ["vectorcraft", "photocraft"], "agent": "claude", "permission": "standard",
            "title": prompt, "created_at": 0, "started_at": 0, "finished_at": null, "session": "s1",
            "batch_id": null, "prompt": prompt, "permission_source": null, "session_id": "abc", "workdir": "/tmp/none/sessions/s1",
            "final_text": answer, "error": null, "usage": null, "model": null, "max_turns": null},
        "events": [
            {"type": "tool_call", "name": "app_inspect", "input": {"app": "vectorcraft"}},
            {"type": "text", "text": "Drawing the fox."}
        ],
        "approvals": []
    })
}

#[derive(Clone, Default)]
struct FakeDaemon {
    calls: Arc<Mutex<Vec<(String, Value)>>>,
    /// After a message was sent, the session has it too.
    second: Arc<Mutex<bool>>,
}

impl FakeDaemon {
    fn calls(&self, method: &str) -> Vec<Value> {
        self.calls.lock().unwrap().iter().filter(|(m, _)| m == method).map(|(_, p)| p.clone()).collect()
    }
}

impl Handler for FakeDaemon {
    fn handle(&self, _: &mut Ctx, method: &str, params: Value) -> Result<Value, String> {
        self.calls.lock().unwrap().push((method.to_owned(), params.clone()));
        match method {
            "hello" => Ok(json!({"protocol": PROTOCOL_VERSION, "version": "test", "pid": 1})),
            "tasks.list" | "approvals.list" | "tasks.events" => Ok(json!([])),
            "apps.list" => Ok(json!([
                {"app": "vectorcraft", "state": "not_running", "installed": true, "path": "/Applications/VectorCraft.app",
                    "version": "0.9.0", "running": false, "pid": null, "control_port": null, "channel": "no_answer"},
                {"app": "photocraft", "state": "not_running", "installed": true, "path": "/Applications/PhotoCraft.app",
                    "version": "0.7.0", "running": false, "pid": null, "control_port": null, "channel": "no_answer"}
            ])),
            "doctor" => Ok(json!({"agents": [], "apps": [], "updates": [], "shell_api_vars": [], "daemon_api_vars": []})),
            "sessions.list" => Ok(json!([summary("s1", "Fox poster", 1, "done"), summary("s2", "Holiday photos", 3, "done")])),
            "sessions.get" => {
                let mut messages = vec![message("t1", "Draw a fox logo", "done", Some("The logo is in **logo.svg**."))];
                if *self.second.lock().unwrap() {
                    messages.push(message("t2", "Make it red", "running", None));
                }
                let count = u32::try_from(messages.len()).unwrap();
                let mut info = summary("s1", "Fox poster", count, if count == 2 { "running" } else { "done" });
                info["messages"] = json!(messages);
                Ok(info)
            }
            "sessions.send" => {
                *self.second.lock().unwrap() = params.get("id").is_some();
                let id = params.get("id").and_then(Value::as_str).unwrap_or("s3").to_owned();
                Ok(json!({"session": summary(&id, "Fox poster", 2, "queued"),
                    "task": {"id": "t2", "kind": "agent", "state": "queued", "apps": ["vectorcraft"], "agent": "claude", "permission": "standard",
                        "title": "Make it red", "created_at": 0, "started_at": null, "finished_at": null, "session": id}}))
            }
            "sessions.delete" => Ok(summary("s1", "Fox poster", 2, "done")),
            _ => Err(format!("unknown method {method}")),
        }
    }
}

#[test]
fn a_session_is_a_conversation() {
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
    until(&mut h, "the list", |a| a.state.sessions.list.as_ref().is_some_and(|l| l.len() == 2) && a.state.prompt.seeded);
    h.get_by_role_and_label(Role::Button, "New session");
    h.get_by_label("Each session is independent of the others.");
    // A session's way of working is one agent: no "Agent per app", no "Both".
    assert!(h.query_by_label("Agent per app").is_none());
    assert!(h.query_by_label("Both").is_none());

    // Opened: the chat with what the agent did and said.
    h.get_by_label("Fox poster").click();
    until(&mut h, "opened", |a| a.state.sessions.view.as_ref().is_some_and(|v| v.id() == "s1"));
    h.get_by_label("Draw a fox logo");
    h.get_by_label("used VectorCraft");
    h.get_by_label("Folder: /tmp/none/sessions/s1");
    assert!(h.query_by_label_contains("logo.svg").is_some(), "the answer, as markdown");

    // The next message goes to this session.
    h.state_mut().state.prompt.text = "Make it red".into();
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, &format!("Send  {SEND_KEYS}")).click();
    until(&mut h, "sent", |_| !daemon.calls("sessions.send").is_empty());
    let sent = daemon.calls("sessions.send").remove(0);
    assert_eq!((sent["id"].clone(), sent["prompt"].clone(), sent["agent"].clone()), (json!("s1"), json!("Make it red"), json!("claude")));
    assert_eq!(sent["apps"], json!(["vectorcraft", "photocraft"]));
    assert!(sent.get("mode").is_none() && sent.get("both").is_none(), "{sent}");
    // Loaded again with the new message, still on the Sessions screen.
    until(&mut h, "the new message", |a| a.state.sessions.view.as_ref().is_some_and(|v| v.info.messages.len() == 2));
    assert_eq!(h.state().state.screen, Screen::Sessions);
    assert!(h.state().state.prompt.text.is_empty());
    h.get_by_label("Working…");
    // While it works, the next one waits.
    h.state_mut().state.prompt.text = "And bigger".into();
    h.get_by_role_and_label(Role::Button, &format!("Send  {SEND_KEYS}")).click();
    h.run_steps(2);
    h.get_by_label("The agent is still working on the last message; wait for it or cancel it.");
    assert_eq!(daemon.calls("sessions.send").len(), 1);

    // A new session: no id, so the daemon makes one.
    h.get_by_role_and_label(Role::Button, "New session").click();
    h.run_steps(2);
    assert_eq!(h.state().state.sessions.open, None);
    h.state_mut().state.prompt.text = "Holiday cards".into();
    h.state_mut().state.prompt.apps.clear();
    h.run_steps(2);
    h.get_by_label("No app chosen: the agent may use any installed app and starts only the ones the message needs.");
    h.get_by_role_and_label(Role::Button, &format!("Send  {SEND_KEYS}")).click();
    until(&mut h, "sent again", |_| daemon.calls("sessions.send").len() == 2);
    let sent = daemon.calls("sessions.send").remove(1);
    assert!(sent.get("id").is_none(), "{sent}");
    assert_eq!(sent["apps"], json!([]));
    until(&mut h, "opened the new one", |a| a.state.sessions.open.as_deref() == Some("s3"));

    // Deleting asks first.
    h.state_mut().state.sessions.open = Some("s1".into());
    *daemon.second.lock().unwrap() = false;
    until(&mut h, "s1 again", |a| a.state.sessions.view.as_ref().is_some_and(|v| v.id() == "s1" && !v.working()));
    h.get_by_role_and_label(Role::Button, "Delete").click();
    h.run_steps(2);
    h.get_by_label("Delete \"Fox poster\"?");
    assert!(daemon.calls("sessions.delete").is_empty());
    h.get_by_role_and_label(Role::Button, "Delete session").click();
    until(&mut h, "deleted", |_| !daemon.calls("sessions.delete").is_empty());
    assert_eq!(daemon.calls("sessions.delete")[0], json!({"id": "s1"}));
    handle.stop();
}
