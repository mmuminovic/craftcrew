//! The Sessions screen with `egui_kittest`: the list, a session opened as a chat with what its
//! messages did, the composer sending the next message to it (`sessions.send` with its id, one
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
        assert!(started.elapsed() < Duration::from_secs(10), "{what}: {:#?} {:#?}", h.state().state.sessions, h.state().state.prompt);
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Opens the composer's Options (the switches, the permission mode). The composer
/// settles first: a chip row (a template's) makes it taller over a few frames.
fn options(h: &mut Harness<'static, CraftCrewApp>) {
    h.run_steps(6);
    h.get_all_by_role_and_label(Role::Button, "Options").max_by(|a, b| a.rect().min.y.total_cmp(&b.rect().min.y)).unwrap().click();
    h.run_steps(4);
}

fn summary(id: &str, title: &str, count: u32, state: &str) -> Value {
    json!({"id": id, "title": title, "workdir": format!("/tmp/none/sessions/{id}"), "created_at": 0, "updated_at": 1_000,
        "message_count": count, "state": state, "agent": "claude"})
}

/// A message of session `s1`. `t1`, when done, also says what the agent read (context, cache);
/// another one that is done has only the older numbers.
fn message(id: &str, prompt: &str, state: &str, answer: Option<&str>) -> Value {
    let usage = match (state, id) {
        ("done", "t1") => json!({"input_tokens": 48_210, "output_tokens": 3_904, "turns": 14,
            "cache_read_tokens": 45_800, "cache_write_tokens": 2_100, "context_tokens": 41_300}),
        ("done", _) => json!({"input_tokens": 48_210, "output_tokens": 3_904, "turns": 14}),
        _ => json!(null),
    };
    json!({
        "task": {"id": id, "kind": "agent", "state": state, "apps": ["vectorcraft", "photocraft"], "agent": "claude", "permission": "standard",
            "title": prompt, "created_at": 0, "started_at": 0, "finished_at": if state == "done" { json!(125_000) } else { json!(null) }, "session": "s1",
            "batch_id": null, "prompt": prompt, "permission_source": null, "session_id": "abc", "workdir": "/tmp/none/sessions/s1",
            "final_text": answer, "error": null, "model": null, "max_turns": null,
            "usage": usage},
        "events": [
            {"type": "tool_call", "name": "app_inspect", "input": {"app": "vectorcraft"}},
            {"type": "text", "text": "Drawing the fox."}
        ],
        "approvals": []
    })
}

/// Both apps installed, neither running.
fn apps() -> Value {
    json!([
        {"app": "vectorcraft", "state": "not_running", "installed": true, "path": "/Applications/VectorCraft.app",
            "version": "0.9.0", "running": false, "pid": null, "control_port": null, "channel": "no_answer"},
        {"app": "photocraft", "state": "not_running", "installed": true, "path": "/Applications/PhotoCraft.app",
            "version": "0.7.0", "running": false, "pid": null, "control_port": null, "channel": "no_answer"}
    ])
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
            "apps.list" => Ok(apps()),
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
            "skills.list" => Ok(json!([
                {"name": "craftcrew-basics", "description": "How to work through CraftCrew.", "builtin": true, "enabled": true},
                {"name": "brand-kit", "description": "The brand in brand.json.", "builtin": true, "enabled": true},
                {"name": "promo-video", "description": "A short promo video.", "builtin": true, "enabled": false}
            ])),
            "templates.list" => Ok(json!([
                {"id": "spec-hero-reveal", "name": "Hero product reveal (15 s)", "category": "Spec ad",
                    "description": "One-take 2.5D launch spot for a new product.", "skills": ["spec-ad"], "fields": ["PRODUCT", "BRAND"]},
                {"id": "ugc-honest-review", "name": "Honest review (30 s)", "category": "UGC video",
                    "description": "A real creator reviews the product.", "skills": ["ugc-video"]},
                {"id": "campaign-app-launch", "name": "Mobile app launch", "category": "Full campaigns",
                    "description": "A whole launch campaign, phase by phase.", "plan_first": true}
            ])),
            // What a message is given with no choice of the session: the ones that fit it.
            "skills.preview" => Ok(json!({"skills": [
                {"name": "craftcrew-basics", "description": "How to work through CraftCrew.", "why": "core"},
                {"name": "brand-kit", "description": "The brand in brand.json.", "why": "fits"}
            ], "chars": 54, "budget": 6000, "of": 3})),
            "skills.discover" => Ok(json!({"sources": [{"id": "claude", "path": "~/.claude/skills", "found": true, "skills": 2}], "skills": [
                {"id": "claude:poster-rules", "name": "poster-rules", "description": "Our poster rules.", "source": "claude",
                    "path": "~/.claude/skills/poster-rules", "files": 1, "kind": "text", "installed_as": "poster-rules"},
                {"id": "claude:render-kit", "name": "render-kit", "description": "Renders things.", "source": "claude",
                    "path": "~/.claude/skills/render-kit", "files": 3, "kind": "needs_programs",
                    "reason": "it has files that are not text: scripts/render.py", "installed_as": "render-kit"}
            ]})),
            "sessions.set_skills" => {
                let mut s = summary("s1", "Fox poster", 1, "done");
                s["skills"] = params["skills"].clone();
                Ok(s)
            }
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
    // What a session is stays folded until asked for.
    assert!(h.query_by_label("Each session is independent of the others.").is_none());
    h.get_by_role_and_label(Role::Button, "How sessions work").click();
    h.run_steps(3);
    h.get_by_label("Each session is independent of the others.");
    // A new session has an agent per app unless "One agent" is chosen (`sessions.default_mode`);
    // there is no "Both".
    h.get_by_label("One agent");
    h.get_by_label("Agent per app");
    assert_eq!((h.state().state.sessions.new_mode, h.state().state.session_mode()), (None, craftcrew_proto::SessionMode::PerApp));
    assert!(h.query_by_label("Both").is_none());

    // Opened: the chat with what the agent did and said.
    h.get_by_label("Fox poster").click();
    until(&mut h, "opened", |a| a.state.sessions.view.as_ref().is_some_and(|v| v.id() == "s1"));
    h.get_by_label("Draw a fox logo");
    // What the agent did, folded, with the apps it used.
    h.get_by_label("Activity · 2 steps in VectorCraft");
    // The folder is in the session's settings: its name, copy and open.
    h.get_by_role_and_label(Role::Button, "Session settings").click();
    h.run_steps(4);
    h.get_by_role_and_label(Role::Button, "Copy the folder's path");
    h.get_by_role_and_label(Role::Button, "Open the session's folder");
    h.get_by_label("s1");
    h.get_by_role_and_label(Role::Button, "Close").click();
    h.run_steps(2);
    assert!(h.query_by_role_and_label(Role::Button, "Copy the folder's path").is_none());
    assert!(h.query_by_label_contains("logo.svg").is_some(), "the answer, as markdown");
    // Under a message that ended: how long it took and what it used.
    h.get_by_label("Took 2 min 05 s · 52,114 tokens (48,210 in, 3,904 out) · 14 turns");
    h.get_by_label("context 41K · cache 95%");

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
    // The working message says what it does now, the steps so far and how long it has run.
    assert!(h.query_by_label("Working…").is_none(), "the line names the last step instead");
    assert!(h.query_all_by_label("Drawing the fox.").count() >= 1);
    assert_eq!(h.query_all_by_label_contains("2 steps · ").count(), 1);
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
    // One agent for this one (new sessions have an agent per app by default).
    h.get_by_label("One agent").click();
    h.run_steps(2);
    h.state_mut().state.prompt.text = "Holiday cards".into();
    h.state_mut().state.prompt.apps.clear();
    h.run_steps(2);
    // The apps' popover says where the message goes.
    h.get_by_role_and_label(Role::Button, "Apps: Any app").click();
    // A popover settles where it opens in a few frames.
    h.run_steps(4);
    h.get_by_label("No app chosen: the agent may use any installed app and starts only the ones the message needs.");
    h.get_by_role_and_label(Role::Button, "Done").click();
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, &format!("Send  {SEND_KEYS}")).click();
    until(&mut h, "sent again", |_| daemon.calls("sessions.send").len() == 2);
    let sent = daemon.calls("sessions.send").remove(1);
    assert!(sent.get("id").is_none(), "{sent}");
    assert_eq!((sent["apps"].clone(), sent["mode"].clone()), (json!([]), json!("single")));
    until(&mut h, "opened the new one", |a| a.state.sessions.open.as_deref() == Some("s3"));

    // Deleting asks first.
    h.state_mut().state.sessions.open = Some("s1".into());
    *daemon.second.lock().unwrap() = false;
    until(&mut h, "s1 again", |a| a.state.sessions.view.as_ref().is_some_and(|v| v.id() == "s1" && !v.working()));
    // Delete is in the header's "More" menu.
    h.get_by_role_and_label(Role::Button, "More").click();
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, "Delete…").click();
    h.run_steps(2);
    h.get_by_label("Delete \"Fox poster\"?");
    assert!(daemon.calls("sessions.delete").is_empty());
    h.get_by_role_and_label(Role::Button, "Delete session").click();
    until(&mut h, "deleted", |_| !daemon.calls("sessions.delete").is_empty());
    assert_eq!(daemon.calls("sessions.delete")[0], json!({"id": "s1"}));
    handle.stop();
}

/// A daemon whose session `s1` (in `folder`) has a failed message, and after "Retry" a message
/// waiting for an approval.
#[derive(Clone)]
struct FailingDaemon {
    calls: Arc<Mutex<Vec<(String, Value)>>>,
    folder: String,
    retried: Arc<Mutex<bool>>,
}

impl Handler for FailingDaemon {
    fn handle(&self, _: &mut Ctx, method: &str, params: Value) -> Result<Value, String> {
        self.calls.lock().unwrap().push((method.to_owned(), params.clone()));
        let summary = |count: u32, state: &str| {
            json!({"id": "s1", "title": "Fox poster", "workdir": self.folder, "created_at": 0, "updated_at": 1_000,
                "message_count": count, "state": state, "agent": "claude"})
        };
        match method {
            "hello" => Ok(json!({"protocol": PROTOCOL_VERSION, "version": "test", "pid": 1})),
            "tasks.list" | "approvals.list" | "tasks.events" => Ok(json!([])),
            "apps.list" => Ok(apps()),
            "doctor" => Ok(json!({"agents": [], "apps": [], "updates": [], "shell_api_vars": [], "daemon_api_vars": []})),
            "sessions.list" => Ok(json!([summary(1, "failed")])),
            "sessions.get" => {
                let mut failed = message("t1", "Draw a fox logo", "failed", None);
                failed["task"]["error"] = json!("claude exited with status 1");
                failed["task"]["workdir"] = json!(self.folder);
                failed["task"]["model"] = json!("opus");
                failed["task"]["effort"] = json!("high");
                let mut messages = vec![failed];
                if *self.retried.lock().unwrap() {
                    let mut waiting = message("t2", "Draw a fox logo", "waiting_approval", None);
                    waiting["approvals"] = json!([{"id": 7, "task_id": "t2", "app": "vectorcraft", "action": "document.close",
                        "params": {}, "reason": "Closes the open document.", "created_at": 0, "decision": null, "decided_at": null}]);
                    messages.push(waiting);
                }
                let count = u32::try_from(messages.len()).unwrap();
                let mut info = summary(count, if count == 2 { "waiting_approval" } else { "failed" });
                info["messages"] = json!(messages);
                Ok(info)
            }
            "sessions.send" => {
                *self.retried.lock().unwrap() = true;
                Ok(json!({"session": summary(2, "queued"),
                    "task": {"id": "t2", "kind": "agent", "state": "queued", "apps": ["vectorcraft", "photocraft"], "agent": "claude",
                        "permission": "standard", "title": "Draw a fox logo", "created_at": 0, "started_at": null, "finished_at": null, "session": "s1"}}))
            }
            "approvals.decide" => Ok(json!(null)),
            _ => Err(format!("unknown method {method}")),
        }
    }
}

#[test]
fn files_on_the_right_retry_a_failed_message_and_approve_at_the_bottom() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("s1");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("logo.svg"), "<svg/>").unwrap();
    let socket = dir.path().join("craftcrew.sock");
    let server = Server::bind(&socket).unwrap();
    let handle = server.handle();
    let daemon = FailingDaemon { calls: Arc::default(), folder: folder.display().to_string(), retried: Arc::default() };
    let served = daemon.clone();
    std::thread::spawn(move || server.run(served));
    let calls = |method: &str| -> Vec<Value> { daemon.calls.lock().unwrap().iter().filter(|(m, _)| m == method).map(|(_, p)| p.clone()).collect() };
    let link =
        DaemonLink::spawn(LinkConfig { socket, client: "test".into(), starter: None, retry: Duration::from_millis(50) }, egui::Context::default());
    let state = UiState { screen: Screen::Sessions, ..UiState::default() };
    let mut h = harness(CraftCrewApp::new(state).with_link(link));
    until(&mut h, "the list", |a| a.state.sessions.list.as_ref().is_some_and(|l| l.len() == 1) && a.state.prompt.seeded);
    h.get_by_label("Fox poster").click();
    until(&mut h, "opened", |a| a.state.sessions.view.as_ref().is_some_and(|v| v.id() == "s1"));

    // The session's files are hidden until "Files · N" in its header shows them, on the right of
    // the chat. (This daemon keeps no manifests: the folder was read, by the link.)
    until(&mut h, "the folder is read", |a| a.state.sessions.view.as_ref().is_some_and(|v| v.files.count() == 1));
    assert!(h.query_by_label("logo.svg").is_none());
    h.get_by_role_and_label(Role::Button, "Files · 1").click();
    h.run_steps(3);
    let file = h.get_by_label("logo.svg").rect();
    let prompt = h.get_by_label("Draw a fox logo").rect();
    assert!(file.left() > prompt.right(), "{file:?} is not right of {prompt:?}");
    h.get_by_label("Files");
    h.get_by_role_and_label(Role::Button, &craftcrew_ui_egui::platform::in_file_manager("Open folder"));

    // A failed message says why and can be sent again, as it was; what is being typed stays.
    h.get_by_label("Error: claude exited with status 1");
    // Who did it, with what model and effort.
    h.get_by_label("Claude · opus · high");
    h.state_mut().state.prompt.text = "A draft".into();
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, "↻ Retry").click();
    until(&mut h, "retried", |_| !calls("sessions.send").is_empty());
    let sent = calls("sessions.send").remove(0);
    assert_eq!(
        (&sent["id"], &sent["prompt"], &sent["agent"], &sent["permission"], &sent["model"], &sent["effort"]),
        (&json!("s1"), &json!("Draw a fox logo"), &json!("claude"), &json!("standard"), &json!("opus"), &json!("high"))
    );
    assert_eq!(sent["apps"], json!(["vectorcraft", "photocraft"]));
    until(&mut h, "the new message", |a| a.state.sessions.view.as_ref().is_some_and(|v| v.info.messages.len() == 2));
    assert_eq!(h.state().state.prompt.text, "A draft");

    // The approval it waits for, at the bottom of the chat, under the messages.
    let waits = h.get_by_label("The agent waits for your approval").rect();
    let last = h.get_by_label("Waiting for your approval (at the bottom of the chat)…").rect();
    assert!(waits.top() > last.bottom(), "{waits:?} is not below {last:?}");
    h.get_by_label("VectorCraft wants: document.close");
    // While it waits, nothing is sent again.
    assert!(h.query_all_by_label("↻ Retry").all(|b| b.accesskit_node().is_disabled()));
    h.get_by_role_and_label(Role::Button, "Approve").click();
    until(&mut h, "approved", |_| !calls("approvals.decide").is_empty());
    assert_eq!(calls("approvals.decide")[0], json!({"id": 7, "decision": "approved"}));

    // A long prompt scrolls in its field: the rest of the bar stays in the window.
    h.state_mut().state.prompt.text = "line\n".repeat(200);
    h.run_steps(3);
    let folders = h.get_by_role_and_label(Role::Button, "Add files or folders…").rect();
    let send = h.get_by_role_and_label(Role::Button, &format!("Send  {SEND_KEYS}")).rect();
    assert!(folders.top() > 860.0 / 2.0 && send.bottom() < 860.0 - 20.0, "{folders:?} {send:?}");
    handle.stop();
}

/// Every text egui painted in the last frame.
fn painted(h: &Harness<'static, CraftCrewApp>) -> String {
    h.output()
        .shapes
        .iter()
        .filter_map(|c| if let egui::Shape::Text(t) = &c.shape { Some(t.galley.text().to_owned()) } else { None })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn two_answers_with_tables_do_not_share_an_id() {
    use craftcrew_proto::ipc::{HelloReply, SessionInfo};
    use craftcrew_ui_egui::sessions_screen::SessionView;
    use craftcrew_ui_egui::state::LinkEvent;

    let table = |first: &str| format!("Scene by scene\n\n| Time | Scene |\n|---|---|\n| {first} | Text only |\n| 2–8 s | The guide |\n");
    let mut info = summary("s1", "Main ad", 2, "done");
    info["messages"] =
        json!([message("t1", "Plan the ad", "done", Some(&table("0–2 s"))), message("t2", "And the short one", "done", Some(&table("0–1 s")))]);
    let info: SessionInfo = serde_json::from_value(info).unwrap();
    let mut state = UiState { screen: Screen::Sessions, ..UiState::default() };
    state.apply(LinkEvent::Connected(HelloReply { protocol: PROTOCOL_VERSION, version: "test".into(), pid: 1, ..Default::default() }));
    state.sessions.list = Some(vec![info.summary.clone()]);
    state.sessions.open = Some("s1".into());
    state.sessions.view = Some(SessionView::new(info));
    let mut h = harness(CraftCrewApp::new(state));
    h.run_steps(4);
    assert!(h.query_by_label("0–2 s").is_some() && h.query_by_label("0–1 s").is_some(), "both tables are shown");
    // Both say what they took; only the one that reported it, what the agent read.
    assert_eq!(h.query_all_by_label("Took 2 min 05 s · 52,114 tokens (48,210 in, 3,904 out) · 14 turns").count(), 2);
    assert_eq!(h.query_all_by_label("context 41K · cache 95%").count(), 1);
    let text = painted(&h);
    assert!(!text.contains("Second use of"), "an id clash: {text}");
}

#[test]
fn a_fresh_start_is_shown_and_can_be_asked_for() {
    use craftcrew_proto::ipc::{HelloReply, SessionInfo, SessionSent};
    use craftcrew_ui_egui::sessions_screen::SessionView;
    use craftcrew_ui_egui::state::LinkEvent;

    // Message 1 read 281K tokens in its last step; message 2 started afresh for it, message 3
    // because the user asked; message 3's conversation read 281K again.
    let big = json!({"input_tokens": 900_000, "output_tokens": 3_904, "turns": 14, "cache_read_tokens": 850_000, "context_tokens": 281_400});
    let mut m1 = message("t1", "Draw a fox logo", "done", Some("Done."));
    m1["task"]["usage"] = big.clone();
    let mut m2 = message("t2", "Make it red", "done", Some("Red."));
    m2["task"]["fresh_reason"] = json!("context");
    let mut m3 = message("t3", "Start over", "done", Some("Again."));
    m3["task"]["fresh_reason"] = json!("user");
    m3["task"]["usage"] = big;
    let open = |messages: Vec<Value>| {
        let mut info = summary("s1", "Fox poster", u32::try_from(messages.len()).unwrap(), "done");
        info["messages"] = json!(messages);
        let info: SessionInfo = serde_json::from_value(info).unwrap();
        let mut state = UiState { screen: Screen::Sessions, ..UiState::default() };
        state.apply(LinkEvent::Connected(HelloReply { protocol: PROTOCOL_VERSION, version: "test".into(), pid: 1, ..Default::default() }));
        state.sessions.list = Some(vec![info.summary.clone()]);
        state.sessions.open = Some("s1".into());
        state.sessions.view = Some(SessionView::new(info));
        let mut h = harness(CraftCrewApp::new(state));
        h.run_steps(4);
        h
    };

    let mut h = open(vec![m1.clone(), m2, m3]);
    // Above the messages that started afresh: why.
    h.get_by_label("New agent conversation — the last one had 281K tokens of context");
    h.get_by_label("New agent conversation, as you asked");
    assert_eq!(h.query_all_by_label_contains("New agent conversation").count(), 2, "not above the first message");
    // The last conversation is over the limit (150K by default): the next message will start afresh.
    h.get_by_label("The next message starts a fresh agent conversation (context 281K > 150K)");

    // "Fresh start" (in the composer's Options) asks for it; the hint is then not needed; it is off
    // again once sent.
    options(&mut h);
    h.get_by_role_and_label(Role::CheckBox, "Fresh start").click();
    h.run_steps(2);
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    assert!(h.state().state.prompt.fresh);
    assert!(h.query_by_label_contains("The next message starts a fresh").is_none());
    h.state_mut().state.prompt.text = "And now?".into();
    let request = h.state().state.session_request().unwrap();
    assert_eq!((request["id"].clone(), request["fresh"].clone()), (json!("s1"), json!(true)));
    let info = h.state().state.sessions.view.as_ref().unwrap().info.clone();
    let task = info.messages[0].task.summary.clone();
    h.state_mut().state.apply(LinkEvent::SessionSent(Ok(SessionSent { session: info.summary, task, warnings: vec![], missing_deps: vec![] })));
    assert!(!h.state().state.prompt.fresh);
    h.state_mut().state.prompt.text = "And then?".into();
    assert!(h.state().state.session_request().unwrap().get("fresh").is_none());

    // A conversation under the limit: no hint; nothing started afresh: no line.
    let mut small = m1;
    small["task"]["usage"]["context_tokens"] = json!(41_300);
    let mut h = open(vec![small, message("t2", "Make it red", "done", Some("Red."))]);
    assert!(h.query_by_label_contains("fresh agent conversation").is_none());
    assert!(h.query_by_label_contains("New agent conversation").is_none());
    options(&mut h);
    h.get_by_role_and_label(Role::CheckBox, "Fresh start");
}

#[test]
fn each_session_chooses_its_skills() {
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
    until(&mut h, "the list and the skills", |a| a.state.sessions.list.is_some() && a.state.sessions.skills.is_some() && a.state.prompt.seeded);

    // A new session: auto (the skills that fit each message, not "all that are on"), or a
    // choice sent with the first message.
    h.get_by_role_and_label(Role::Button, "Skills · auto").click();
    until(&mut h, "what a message would be given", |a| a.state.skills_view.preview.is_some() && a.state.skills_view.library.is_some());
    h.get_by_label(craftcrew_ui_egui::skills_view::AUTO_NOTE);
    h.get_by_label("With no message yet: 2 of 3 skills.");
    assert_eq!(daemon.calls("skills.preview")[0]["default"], json!(true));
    // The ones the message would get, each with why; every one after "Show all": also the text
    // skills of the user's own library, never one that needs programs.
    h.get_by_role_and_label(Role::CheckBox, "craftcrew-basics");
    h.get_by_label("always");
    h.get_by_label("fits the message");
    assert!(h.query_by_label("promo-video").is_none() && h.query_by_label("claude:poster-rules").is_none());
    h.get_by_role_and_label(Role::Button, "Show all 4").click();
    h.run_steps(2);
    h.get_by_role_and_label(Role::CheckBox, "claude:poster-rules");
    assert!(h.query_by_label("claude:render-kit").is_none());
    h.get_by_label("1 of your skills need programs and cannot be chosen (Settings › Skills says why).");
    h.get_by_role_and_label(Role::CheckBox, "promo-video").click();
    h.run_steps(2);
    h.get_by_label(craftcrew_ui_egui::skills_view::CHOSEN_NOTE);
    assert_eq!(
        h.state().state.sessions.new_skills.as_deref(),
        Some(&["craftcrew-basics".to_owned(), "brand-kit".to_owned(), "promo-video".to_owned()][..])
    );
    h.get_by_role_and_label(Role::Button, "Skills · 3");
    h.state_mut().state.prompt.text = "A promo".into();
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, &format!("Send  {SEND_KEYS}")).click();
    until(&mut h, "sent", |_| !daemon.calls("sessions.send").is_empty());
    assert_eq!(daemon.calls("sessions.send")[0]["skills"], json!(["craftcrew-basics", "brand-kit", "promo-video"]));
    until(&mut h, "opened", |a| a.state.sessions.open.is_some());
    assert_eq!(h.state().state.sessions.new_skills, None, "the next new session starts from the defaults");

    // An open session: a change goes to the daemon at once, for its next message.
    h.state_mut().state.sessions.open = Some("s1".into());
    until(&mut h, "s1", |a| a.state.sessions.view.as_ref().is_some_and(|v| v.id() == "s1"));
    until(&mut h, "the preview for s1", |a| a.state.skills_view.preview.as_ref().is_some_and(|(key, _)| key.contains("\"s1\"")));
    h.get_by_label(craftcrew_ui_egui::skills_view::AUTO_NOTE);
    h.get_by_role_and_label(Role::CheckBox, "brand-kit").click();
    until(&mut h, "set", |_| !daemon.calls("sessions.set_skills").is_empty());
    assert_eq!(daemon.calls("sessions.set_skills")[0], json!({"id": "s1", "skills": ["craftcrew-basics"]}));
    handle.stop();
}

/// A message of session `s9` (an agent per app) for `apps`, maybe a part of crew `batch`.
fn part(id: &str, prompt: &str, apps: &[&str], crew: Option<(&str, Option<&str>)>, state: &str, answer: Option<&str>) -> Value {
    let mut m = message(id, prompt, state, answer);
    m["task"]["session"] = json!("s9");
    m["task"]["apps"] = json!(apps);
    m["task"]["finished_at"] = if state == "running" { json!(null) } else { json!(125_000) };
    if let Some((role, step)) = crew {
        m["task"]["crew_role"] = json!(role);
        m["task"]["crew_step"] = json!(step);
        m["task"]["batch_id"] = json!("c1");
    }
    m
}

/// `s9`: a VectorCraft message; a message for both apps done by a crew (its plan, `badge` failed,
/// `poster` skipped, the answer); a PhotoCraft message (its lane still at work, says the summary).
fn per_app_session(mode: &str) -> Value {
    let mut info = summary("s9", "Festival poster", 6, "running");
    info["mode"] = json!(mode);
    if mode == "per_app" {
        info["agents"] = json!([
            {"app": "vectorcraft", "agent": "claude", "messages": 2, "last_task": "c2", "context_tokens": 31_800, "state": "failed"},
            {"app": "photocraft", "agent": "claude", "messages": 2, "last_task": "p1", "context_tokens": 120_400, "state": "running"}
        ]);
    }
    let plan = "```json\n{\"steps\": [{\"id\": \"badge\", \"app\": \"vectorcraft\", \"prompt\": \"Make a square badge of logo.svg.\", \"needs\": []}, \
                {\"id\": \"poster\", \"app\": \"photocraft\", \"prompt\": \"Place badge.png on the photo.\", \"needs\": [\"badge\"]}]}\n```";
    let mut badge = part("c2", "Make a square badge of logo.svg.", &["vectorcraft"], Some(("step", Some("badge"))), "failed", None);
    badge["task"]["error"] = json!("VectorCraft did not answer");
    let mut poster = part("c3", "Place badge.png on the photo.", &["photocraft"], Some(("step", Some("poster"))), "cancelled", None);
    poster["task"]["error"] = json!("skipped: step badge failed");
    info["messages"] = json!([
        part("v1", "Draw a fox logo", &["vectorcraft"], None, "done", Some("The logo is in **logo.svg**.")),
        part("c1", "A poster with a badge of the logo", &[], Some(("coordinator", None)), "done", Some(plan)),
        badge,
        poster,
        part(
            "c4",
            "The steps of your plan have ended.",
            &[],
            Some(("merge", None)),
            "done",
            Some("The badge could not be made, so there is no poster yet.")
        ),
        part("p1", "Warmer colors", &["photocraft"], None, "done", Some("Warmer now.")),
    ]);
    info
}

#[derive(Clone, Default)]
struct CrewDaemon {
    calls: Arc<Mutex<Vec<(String, Value)>>>,
}

impl CrewDaemon {
    fn calls(&self, method: &str) -> Vec<Value> {
        self.calls.lock().unwrap().iter().filter(|(m, _)| m == method).map(|(_, p)| p.clone()).collect()
    }
}

impl Handler for CrewDaemon {
    fn handle(&self, _: &mut Ctx, method: &str, params: Value) -> Result<Value, String> {
        self.calls.lock().unwrap().push((method.to_owned(), params.clone()));
        let summary_of = |mut info: Value| {
            if let Some(o) = info.as_object_mut() {
                o.remove("messages");
            }
            info
        };
        match method {
            "hello" => Ok(json!({"protocol": PROTOCOL_VERSION, "version": "test", "pid": 1})),
            "tasks.list" | "approvals.list" | "tasks.events" | "skills.list" => Ok(json!([])),
            "apps.list" => Ok(apps()),
            "doctor" => Ok(json!({"agents": [], "apps": [], "updates": [], "shell_api_vars": [], "daemon_api_vars": []})),
            "sessions.list" => Ok(json!([summary_of(per_app_session("per_app"))])),
            "sessions.get" => Ok(per_app_session("per_app")),
            "sessions.set_mode" => Ok(summary_of(per_app_session(params["mode"].as_str().unwrap_or("single")))),
            "sessions.send" => Err("not in this test".into()),
            _ => Err(format!("unknown method {method}")),
        }
    }
}

#[test]
fn an_agent_per_app_its_lanes_and_a_crews_message() {
    use craftcrew_proto::{CraftApp, SessionMode};

    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("craftcrew.sock");
    let server = Server::bind(&socket).unwrap();
    let handle = server.handle();
    let daemon = CrewDaemon::default();
    let served = daemon.clone();
    std::thread::spawn(move || server.run(served));
    let link =
        DaemonLink::spawn(LinkConfig { socket, client: "test".into(), starter: None, retry: Duration::from_millis(50) }, egui::Context::default());
    let state = UiState { screen: Screen::Sessions, ..UiState::default() };
    let mut h = harness(CraftCrewApp::new(state).with_link(link));
    until(&mut h, "the list", |a| a.state.sessions.list.is_some() && a.state.prompt.seeded);
    h.get_by_label("Festival poster").click();
    until(&mut h, "opened", |a| a.state.sessions.view.as_ref().is_some_and(|v| v.id() == "s9"));

    // The crew's message is one: the user's text, the plan's cards with each step's state, the
    // answer.
    assert_eq!(h.query_all_by_label("A poster with a badge of the logo").count(), 1);
    h.get_by_label("Plan · 2 steps");
    h.get_by_label("badge · failed");
    h.get_by_label("poster · skipped");
    h.get_by_label("skipped: step badge failed");
    h.get_by_label("The badge could not be made, so there is no poster yet.");
    assert!(h.query_by_label_contains("Whole message: took").is_some(), "what it took, all together");
    assert!(h.query_by_label("The steps of your plan have ended.").is_none(), "the answer's own prompt is not shown");
    h.get_by_label("Draw a fox logo");
    h.get_by_label("Warmer colors");

    // A step goes on after the answer (Continue on it): the message works again, says how far it
    // is, and the answer under the line is the one so far.
    assert!(h.query_by_label(craftcrew_ui_egui::sessions_screen::EARLIER_ANSWER).is_none());
    let step = |state: &str| {
        let mut again = part("c2", "Make a square badge of logo.svg.", &["vectorcraft"], Some(("step", Some("badge"))), state, None);
        again["task"]["started_at"] = json!(0);
        craftcrew_proto::ipc::Push::Task(serde_json::from_value(again["task"].clone()).unwrap())
    };
    handle.push(&step("running"));
    until(&mut h, "the step works again", |a| a.state.sessions.view.as_ref().is_some_and(craftcrew_ui_egui::sessions_screen::SessionView::working));
    h.get_by_label(craftcrew_ui_egui::sessions_screen::EARLIER_ANSWER);
    h.get_by_label("The badge could not be made, so there is no poster yet.");
    assert_eq!(h.query_all_by_label_contains("0 of 2 steps done").count(), 1);
    // It ends as it was: the session is read again, the line goes.
    handle.push(&step("failed"));
    until(&mut h, "ended", |a| a.state.sessions.view.as_ref().is_some_and(|v| !v.working()));
    h.run_steps(4);
    assert!(h.query_by_label(craftcrew_ui_egui::sessions_screen::EARLIER_ANSWER).is_none());

    // The lanes are in the session's settings: each app's agent with its messages, context and
    // state.
    let settings = |h: &mut Harness<'static, CraftCrewApp>| {
        h.get_by_role_and_label(Role::Button, "Session settings").click();
        h.run_steps(4);
    };
    settings(&mut h);
    h.get_by_label("CONTEXT PER APP");
    h.get_by_label("VectorCraft · 2 messages · 32K context");
    h.get_by_label("PhotoCraft · 2 messages · 120K context");
    // A lane shows only its messages; the line above the chat leads back to all.
    h.get_by_label("PhotoCraft · 2 messages · 120K context").click();
    h.run_steps(3);
    assert_eq!(h.state().state.sessions.lane, Some(CraftApp::PhotoCraft));
    h.get_by_role_and_label(Role::Button, "Close").click();
    h.run_steps(3);
    assert!(h.query_by_label("Draw a fox logo").is_none(), "VectorCraft's message is left out");
    h.get_by_label("Warmer colors");
    h.get_by_label("Plan · 2 steps");
    h.get_by_label("Only PhotoCraft's messages");
    h.get_by_role_and_label(Role::Button, "Show all").click();
    h.run_steps(3);
    assert_eq!(h.state().state.sessions.lane, None);
    h.get_by_label("Draw a fox logo");

    // The composer: no app is not sent; one goes to its agent, several to a coordinator (the
    // apps' popover says which).
    h.state_mut().state.prompt.apps.clear();
    h.state_mut().state.prompt.text = "And now?".into();
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, "Apps: Any app").click();
    // A popover settles where it opens in a few frames.
    h.run_steps(4);
    h.get_by_label("Agent per app: choose the apps for this message.");
    h.get_by_role_and_label(Role::CheckBox, "VectorCraft").click();
    h.run_steps(2);
    h.get_by_label("Goes to the VectorCraft agent.");
    h.get_by_role_and_label(Role::CheckBox, "PhotoCraft").click();
    h.run_steps(2);
    h.get_by_label("A coordinator plans it and the app agents do the steps.");
    h.get_by_role_and_label(Role::Button, "Clear").click();
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, "Done").click();
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, &format!("Send  {SEND_KEYS}")).click();
    h.run_steps(3);
    assert_eq!(h.state().state.prompt.error.as_deref(), Some(craftcrew_ui_egui::state::NO_APP_PER_APP));
    h.get_by_label(craftcrew_ui_egui::state::NO_APP_PER_APP);
    assert!(daemon.calls("sessions.send").is_empty());
    h.state_mut().state.prompt.apps.extend([CraftApp::VectorCraft, CraftApp::PhotoCraft]);

    // The mode, from the session's settings: one agent again (the lanes go).
    settings(&mut h);
    h.get_by_label("One agent").click();
    until(&mut h, "set_mode", |_| !daemon.calls("sessions.set_mode").is_empty());
    assert_eq!(daemon.calls("sessions.set_mode")[0], json!({"id": "s9", "mode": "single"}));
    until(&mut h, "single", |a| a.state.sessions.view.as_ref().is_some_and(|v| v.info.summary.mode == SessionMode::Single));
    assert!(h.query_by_label_contains("VectorCraft · 2 messages").is_none());
    h.get_by_role_and_label(Role::Button, "Close").click();
    h.run_steps(2);

    // A new session: an agent per app by default, or one agent; the mode goes with the first message.
    h.get_by_role_and_label(Role::Button, "New session").click();
    h.run_steps(2);
    h.state_mut().state.prompt.text = "A first message".into();
    let request = h.state().state.session_request().unwrap();
    assert_eq!((request.get("id"), request["mode"].clone()), (None, json!("per_app")));
    h.get_by_label("One agent").click();
    h.run_steps(2);
    assert_eq!(h.state().state.sessions.new_mode, Some(SessionMode::Single));
    assert_eq!(h.state().state.session_request().unwrap()["mode"], json!("single"));
    handle.stop();
}

/// A session whose last message asked a quick quiz before starting (or, with `answer`, said that).
#[derive(Clone, Default)]
struct QuizDaemon {
    calls: Arc<Mutex<Vec<(String, Value)>>>,
    /// The last message's answer; `None`: [`QUIZ`].
    answer: Option<&'static str>,
}

/// The agent was not sure whether to talk or to work: it answered, and offers to start.
const OFFER: &str = "A poster fits the sale best: one message, one picture.\n\nShall I start?\n\n```craftcrew-proposal\n{\"work\": \"A 1080 × 1350 poster for the spring sale, with your logo.\"}\n```";

const QUIZ: &str = "I can open the video two ways.\n\n```craftcrew-questions\n{\"intro\": \"Two quick choices before I start:\", \"questions\": [\
    {\"id\": \"hook\", \"question\": \"How should the video open?\", \"options\": [\"The result first (recommended)\", \"The problem first\"]},\
    {\"id\": \"photo\", \"kind\": \"files\", \"question\": \"Can you add photos of the real product?\", \"why\": \"Your product instead of a generic one.\"}]}\n```";

impl Handler for QuizDaemon {
    fn handle(&self, _: &mut Ctx, method: &str, params: Value) -> Result<Value, String> {
        self.calls.lock().unwrap().push((method.to_owned(), params.clone()));
        match method {
            "hello" => Ok(json!({"protocol": PROTOCOL_VERSION, "version": "test", "pid": 1})),
            "tasks.list" | "approvals.list" | "tasks.events" | "skills.list" => Ok(json!([])),
            "apps.list" => Ok(apps()),
            "doctor" => Ok(json!({"agents": [], "apps": [], "updates": [], "shell_api_vars": [], "daemon_api_vars": []})),
            "sessions.list" => Ok(json!([summary("s1", "Sneaker promo", 1, "done")])),
            "sessions.get" => {
                let mut info = summary("s1", "Sneaker promo", 1, "done");
                info["messages"] = json!([message("t1", "Make a 15 s promo video for our sneaker", "done", Some(self.answer.unwrap_or(QUIZ)))]);
                Ok(info)
            }
            "sessions.send" => Ok(json!({"session": summary("s1", "Sneaker promo", 2, "queued"),
                "task": {"id": "t2", "kind": "agent", "state": "queued", "apps": ["vectorcraft"], "agent": "claude", "permission": "standard",
                    "title": "answers", "created_at": 0, "started_at": null, "finished_at": null, "session": "s1"}})),
            _ => Err(format!("unknown method {method}")),
        }
    }
}

#[test]
fn a_quiz_before_starting_is_answered_in_a_few_clicks() {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("craftcrew.sock");
    let server = Server::bind(&socket).unwrap();
    let daemon = QuizDaemon::default();
    let served = daemon.clone();
    std::thread::spawn(move || server.run(served));
    let link =
        DaemonLink::spawn(LinkConfig { socket, client: "test".into(), starter: None, retry: Duration::from_millis(50) }, egui::Context::default());
    let state = UiState { screen: Screen::Sessions, ..UiState::default() };
    let mut h = harness(CraftCrewApp::new(state).with_link(link));
    until(&mut h, "the list", |a| a.state.sessions.list.is_some() && a.state.prompt.seeded);
    h.get_by_label("Sneaker promo").click();
    until(&mut h, "opened", |a| a.state.sessions.view.as_ref().is_some_and(|v| v.id() == "s1"));
    // What the agent said, then the quiz instead of the raw block.
    h.get_by_label("I can open the video two ways.");
    h.get_by_label("Two quick choices before I start:");
    h.get_by_label("1. How should the video open?");
    h.get_by_label("Your product instead of a generic one.");
    assert!(h.query_by_label_contains("craftcrew-questions").is_none());
    // Every choice question has the way out; every files question too.
    h.get_by_role_and_label(Role::RadioButton, craftcrew_proto::questions::UNSURE);
    h.get_by_role_and_label(Role::RadioButton, craftcrew_proto::questions::SKIP_FILES);
    h.get_by_role_and_label(Role::Button, "Add files…");
    // A long quiz scrolls with the chat (clicked wherever it is).
    h.get_by_role_and_label(Role::RadioButton, "The problem first").click_accesskit();
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, "Send answers").click_accesskit();
    let calls = || daemon.calls.lock().unwrap().iter().filter(|(m, _)| m == "sessions.send").map(|(_, p)| p.clone()).collect::<Vec<_>>();
    until(&mut h, "sent", |_| !calls().is_empty());
    let sent = calls().remove(0);
    let prompt = sent["prompt"].as_str().unwrap();
    assert_eq!(sent["id"], json!("s1"));
    assert!(prompt.contains("- How should the video open?: The problem first\n"), "{prompt}");
    assert!(prompt.contains("- Can you add photos of the real product?: I don't have it"), "{prompt}");
    assert_eq!(sent["reply_to"], json!("t1"), "the answers go to who asked: {sent}");
}

#[test]
fn not_sure_whether_to_work_it_asks_and_one_click_starts() {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("craftcrew.sock");
    let server = Server::bind(&socket).unwrap();
    let daemon = QuizDaemon { answer: Some(OFFER), ..QuizDaemon::default() };
    let served = daemon.clone();
    std::thread::spawn(move || server.run(served));
    let link =
        DaemonLink::spawn(LinkConfig { socket, client: "test".into(), starter: None, retry: Duration::from_millis(50) }, egui::Context::default());
    let state = UiState { screen: Screen::Sessions, ..UiState::default() };
    let mut h = harness(CraftCrewApp::new(state).with_link(link));
    until(&mut h, "the list", |a| a.state.sessions.list.is_some() && a.state.prompt.seeded);
    h.get_by_label("Sneaker promo").click();
    until(&mut h, "opened", |a| a.state.sessions.view.as_ref().is_some_and(|v| v.id() == "s1"));
    // What the agent said, then the card instead of the raw block: nothing was started.
    h.get_by_label("A poster fits the sale best: one message, one picture.");
    h.get_by_label(craftcrew_ui_egui::proposal_card::NOTHING_STARTED);
    h.get_by_label("A 1080 × 1350 poster for the spring sale, with your logo.");
    h.get_by_label(craftcrew_ui_egui::proposal_card::KEEP_TALKING);
    assert!(h.query_by_label_contains("craftcrew-proposal").is_none());
    // One click says yes, with what was proposed and what the user wrote in the composer.
    h.state_mut().state.prompt.text = "in blue".into();
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, craftcrew_ui_egui::proposal_card::START).click_accesskit();
    let calls = || daemon.calls.lock().unwrap().iter().filter(|(m, _)| m == "sessions.send").map(|(_, p)| p.clone()).collect::<Vec<_>>();
    until(&mut h, "sent", |_| !calls().is_empty());
    let sent = calls().remove(0);
    assert_eq!(sent["id"], json!("s1"));
    assert_eq!(sent["reply_to"], json!("t1"), "the yes goes to who offered: {sent}");
    assert_eq!(
        sent["prompt"],
        json!(format!(
            "{}\n\nWhat you proposed: A 1080 × 1350 poster for the spring sale, with your logo.\n\nAlso: in blue",
            craftcrew_proto::proposal::GO
        ))
    );
    until(&mut h, "the composer is empty again", |a| a.state.prompt.text.is_empty() && !a.state.prompt.sending);
}

#[test]
fn a_template_shapes_the_message() {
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
    until(&mut h, "the list and the templates", |a| a.state.sessions.list.is_some() && a.state.sessions.templates.is_some() && a.state.prompt.seeded);

    // The composer's Template button opens the list by category in one click; a chip narrows it; a
    // click chooses one and closes it. (The popover takes its place in its first frames.)
    h.get_by_role_and_label(Role::Button, "Template").click();
    h.run_steps(4);
    h.get_by_label("Honest review (30 s)");
    h.get_by_role_and_label(Role::Button, "UGC video").click();
    h.run_steps(2);
    assert!(h.query_by_label("Hero product reveal (15 s)").is_none(), "only the UGC templates");
    h.get_by_label("Honest review (30 s)");
    h.get_by_role_and_label(Role::Button, "All").click();
    h.run_steps(2);
    h.get_by_label("Hero product reveal (15 s)").click();
    h.run_steps(2);
    assert_eq!(h.state().state.prompt.template.as_deref(), Some("spec-hero-reveal"));
    assert!(!h.state().state.prompt.plan_first);
    // A chip above the controls says it, and the button.
    h.get_by_role_and_label(Role::Label, "Template: Hero product reveal (15 s)");
    h.get_by_role_and_label(Role::Button, "Template: Hero product reveal (15 s)");

    // Sent with the user's words and the template's id; the session's next messages go with it
    // too, until the chip's × takes it off.
    h.state_mut().state.prompt.text = "A spot for our perfume Noor".into();
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, &format!("Send  {SEND_KEYS}")).click();
    until(&mut h, "sent", |_| !daemon.calls("sessions.send").is_empty());
    let sent = &daemon.calls("sessions.send")[0];
    assert_eq!((sent["prompt"].clone(), sent["template"].clone()), (json!("A spot for our perfume Noor"), json!("spec-hero-reveal")));
    until(&mut h, "sent", |a| !a.state.prompt.sending && a.state.prompt.text.is_empty());
    assert_eq!(h.state().state.prompt.template.as_deref(), Some("spec-hero-reveal"));
    h.get_by_role_and_label(Role::Label, "Template: Hero product reveal (15 s)");
    h.get_by_role_and_label(Role::Button, "×").click();
    h.run_steps(2);
    assert_eq!(h.state().state.prompt.template, None);
    h.state_mut().state.prompt.text = "Now without it".into();
    assert_eq!(h.state().state.session_request().unwrap()["template"], json!(""), "taken off for the session's next messages");

    // A template made for phases turns Plan first on.
    // (The composer settles first: without the chip row it gets shorter over a few frames.)
    h.run_steps(6);
    h.get_by_role_and_label(Role::Button, "Template").click();
    h.run_steps(4);
    h.get_by_label("Mobile app launch").click();
    h.run_steps(2);
    assert!(h.state().state.prompt.plan_first);
    handle.stop();
}

/// A daemon whose session `s1` (in `folder`) has one finished message, and manifests saying what
/// it made (`sessions.results`).
#[derive(Clone)]
struct ResultsDaemon {
    calls: Arc<Mutex<Vec<(String, Value)>>>,
    folder: String,
    /// The paths of the message's files, from the session's folder.
    made: Vec<(&'static str, &'static str)>,
}

impl Handler for ResultsDaemon {
    fn handle(&self, _: &mut Ctx, method: &str, params: Value) -> Result<Value, String> {
        self.calls.lock().unwrap().push((method.to_owned(), params.clone()));
        let summary = json!({"id": "s1", "title": "Fox poster", "workdir": self.folder, "created_at": 0, "updated_at": 1_000,
            "message_count": 1, "state": "done", "agent": "claude"});
        match method {
            "hello" => Ok(json!({"protocol": PROTOCOL_VERSION, "version": "test", "pid": 1})),
            "tasks.list" | "approvals.list" | "tasks.events" => Ok(json!([])),
            "apps.list" => Ok(apps()),
            "doctor" => Ok(json!({"agents": [], "apps": [], "updates": [], "shell_api_vars": [], "daemon_api_vars": []})),
            "sessions.list" => Ok(json!([summary])),
            "sessions.get" => {
                let mut done = message("t1", "Make the fox poster", "done", Some("The poster is ready."));
                done["task"]["workdir"] = json!(self.folder);
                let mut info = summary;
                info["messages"] = json!([done]);
                Ok(info)
            }
            "sessions.results" => {
                let files: Vec<Value> =
                    self.made.iter().map(|(path, role)| json!({"path": path, "kind": "image", "bytes": 1_200, "role": role, "task": "t1"})).collect();
                Ok(json!({"session": "s1", "manifests": [{"schema": 1, "session": "s1", "message": 1, "tasks": ["t1"], "files": files}]}))
            }
            _ => Err(format!("unknown method {method}")),
        }
    }
}

fn png(path: &std::path::Path) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let image = egui::ColorImage::new([40, 20], vec![egui::Color32::from_rgb(10, 200, 30); 800]);
    std::fs::write(path, craftcrew_ui_egui::control::encode_png(&image).unwrap()).unwrap();
}

/// The window on session `s1` of a [`ResultsDaemon`] in a folder of its own, opened.
fn with_results(
    size: egui::Vec2,
    made: Vec<(&'static str, &'static str)>,
) -> (Harness<'static, CraftCrewApp>, ResultsDaemon, std::path::PathBuf, tempfile::TempDir, craftcrew_ipc::ServerHandle) {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("s1");
    for (path, _) in &made {
        if path.ends_with(".png") {
            png(&folder.join(path));
        } else {
            std::fs::create_dir_all(folder.join(path).parent().unwrap()).unwrap();
            std::fs::write(folder.join(path), "x").unwrap();
        }
    }
    let socket = dir.path().join("craftcrew.sock");
    let server = Server::bind(&socket).unwrap();
    let handle = server.handle();
    let daemon = ResultsDaemon { calls: Arc::default(), folder: folder.display().to_string(), made };
    let served = daemon.clone();
    std::thread::spawn(move || server.run(served));
    let link =
        DaemonLink::spawn(LinkConfig { socket, client: "test".into(), starter: None, retry: Duration::from_millis(50) }, egui::Context::default());
    let state = UiState { screen: Screen::Sessions, ..UiState::default() };
    let mut h = Harness::builder().with_size(size).build_ui_state(
        |ui, app: &mut CraftCrewApp| {
            app.logic(ui.ctx());
            app.ui(ui);
        },
        CraftCrewApp::new(state).with_link(link),
    );
    until(&mut h, "the list", |a| a.state.sessions.list.as_ref().is_some_and(|l| l.len() == 1) && a.state.prompt.seeded);
    h.get_by_label("Fox poster").click();
    until(&mut h, "opened, its files read", |a| a.state.sessions.view.as_ref().is_some_and(|v| v.id() == "s1" && v.files.made_by("t1").is_some()));
    (h, daemon, folder, dir, handle)
}

#[test]
fn a_message_s_picture_is_shown_in_its_answer_by_name() {
    use craftcrew_ui_egui::sessions_screen::RESULT_PIXELS;
    // A result in a folder below the session's, a vector the window cannot draw, and a draft.
    let made = vec![("work/draft.png", "work"), ("vectorcraft/v1/logo.svg", "result"), ("photocraft/v1/poster.png", "result")];
    let (mut h, daemon, folder, _dir, handle) = with_results(egui::vec2(1280.0, 860.0), made);
    let asked: Vec<Value> = daemon.calls.lock().unwrap().iter().filter(|(m, _)| m == "sessions.results").map(|(_, p)| p.clone()).collect();
    assert_eq!(asked.first(), Some(&json!({"id": "s1"})), "the files come from the daemon's manifests");

    // The poster is in the answer as a picture, under its name; the picture itself was read.
    let poster = folder.join("photocraft/v1/poster.png").display().to_string();
    until(&mut h, "the poster's thumbnail", |a| a.thumbs.loaded_sized(&poster, RESULT_PIXELS));
    let picture = h.get_by_role_and_label(Role::Button, "poster.png").rect();
    assert!(picture.width() > 150.0 && picture.height() > 100.0, "a picture, not a chip: {picture:?}");
    // The results first, then the rest: the draft is right of the poster; the vector is a chip
    // under them (it cannot be drawn here).
    let draft = h.get_by_role_and_label(Role::Button, "draft.png").rect();
    let logo = h.get_by_role_and_label(Role::Button, "logo.svg").rect();
    assert!(draft.left() > picture.right() && logo.top() >= picture.bottom() && logo.height() < 40.0, "{picture:?} {draft:?} {logo:?}");
    let answer = h.get_by_label("The poster is ready.").rect();
    assert!(picture.top() > answer.bottom(), "under the answer's words: {picture:?} {answer:?}");

    // A click enlarges it.
    h.get_by_role_and_label(Role::Button, "poster.png").click();
    h.run_steps(3);
    assert_eq!(h.state().state.viewer.as_ref().and_then(|v| v.current()), Some(poster.as_str()));
    h.state_mut().state.viewer = None;
    h.run_steps(2);

    // "Files · 3" in the session's header shows the folder's files on the right, each with the
    // folder it is in; a picture is a thumbnail there too.
    h.get_by_role_and_label(Role::Button, "Files · 3").click();
    h.run_steps(3);
    assert!(h.state().state.sessions.files_open);
    h.get_by_label("Files");
    for sub in ["photocraft/v1 · ", "vectorcraft/v1 · 1 B", "work · "] {
        assert_eq!(h.query_all_by_label_contains(sub).count(), 1, "{sub}");
    }
    h.get_by_role_and_label(Role::Button, "Enlarge poster.png").click();
    h.run_steps(3);
    assert_eq!(h.state().state.viewer.as_ref().and_then(|v| v.current()), Some(poster.as_str()));
    handle.stop();
}

#[test]
fn ten_results_show_six_and_the_rest_behind_more() {
    let made: Vec<(&'static str, &'static str)> = [
        "photocraft/v1/shot-01.png",
        "photocraft/v1/shot-02.png",
        "photocraft/v1/shot-03.png",
        "photocraft/v1/shot-04.png",
        "photocraft/v1/shot-05.png",
        "photocraft/v1/shot-06.png",
        "photocraft/v1/shot-07.png",
        "photocraft/v1/shot-08.png",
        "photocraft/v1/shot-09.png",
        "photocraft/v1/shot-10.png",
    ]
    .into_iter()
    .map(|path| (path, "result"))
    .collect();
    let (mut h, _daemon, _folder, _dir, handle) = with_results(egui::vec2(1280.0, 860.0), made);
    h.run_steps(3);
    let shown: Vec<String> =
        h.query_all_by_role(Role::Button).filter_map(|b| b.accesskit_node().label()).filter(|l| l.starts_with("shot-")).collect();
    assert_eq!(shown, ["shot-01.png", "shot-02.png", "shot-03.png", "shot-04.png", "shot-05.png", "shot-06.png"]);
    // The rest is a click away: the session's files open.
    assert!(!h.state().state.sessions.files_open);
    h.get_by_role_and_label(Role::Button, "+4 more").click();
    h.run_steps(3);
    assert!(h.state().state.sessions.files_open);
    h.get_by_role_and_label(Role::Button, "Files · 10");
    h.get_by_role_and_label(Role::Button, "Enlarge shot-10.png");
    handle.stop();
}

#[test]
fn on_a_small_window_the_files_open_over_the_chat() {
    let made = vec![("photocraft/v1/poster.png", "result"), ("work/notes.md", "work")];
    let (mut h, _daemon, _folder, _dir, handle) = with_results(egui::vec2(900.0, 640.0), made);
    h.run_steps(3);
    // No room for them beside the chat: the button still opens them.
    h.get_by_role_and_label(Role::Button, "Files · 2").click();
    h.run_steps(4);
    assert!(h.state().state.sessions.files_sheet && !h.state().state.sessions.files_open);
    let sheet = h.get_by_label("Files").rect();
    let row = h.get_by_role_and_label(Role::Button, "Enlarge poster.png").rect();
    assert!(row.top() > sheet.bottom() && row.right() < 900.0 && row.bottom() < 640.0, "{sheet:?} {row:?}");
    // The file is a chip in the answer and a row of the files.
    assert_eq!(h.query_all_by_label("notes.md").count(), 2);
    h.get_by_role_and_label(Role::Button, "Hide files").click();
    h.run_steps(3);
    assert!(!h.state().state.sessions.files_sheet);
    assert_eq!(h.query_all_by_label("notes.md").count(), 1);
    handle.stop();
}
