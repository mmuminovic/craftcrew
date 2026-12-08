//! How far long work is, with `egui_kittest` and a fake daemon (an in-process `craftcrew-ipc`
//! server): the line of a working message (its steps and time; a followed job's bar, however many
//! reports it sends; what the daemon tells of a stalled part), the Stop button that asks first,
//! the sidebar's list of what works, and Settings › Health.

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use craftcrew_ipc::{Ctx, Handler, Server, ServerHandle};
use craftcrew_proto::AgentEvent;
use craftcrew_proto::ipc::{PROTOCOL_VERSION, Push};
use craftcrew_ui_egui::CraftCrewApp;
use craftcrew_ui_egui::link::{DaemonLink, LinkConfig};
use craftcrew_ui_egui::state::{Dialog, Screen, UiState};
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use serde_json::{Value, json};

fn now_ms() -> i64 {
    i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap()
}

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
            h.run_steps(3);
            return;
        }
        assert!(started.elapsed() < Duration::from_secs(10), "{what}: {:#?}", h.state().state.sessions.view);
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn labels(h: &Harness<'static, CraftCrewApp>) -> Vec<String> {
    h.query_all(egui_kittest::kittest::By::new()).filter_map(|n| n.accesskit_node().label().or_else(|| n.accesskit_node().value())).collect()
}

/// A task of session `s1` (`session` false: a task of its own).
fn task(id: &str, title: &str, state: &str, session: bool, started: i64) -> Value {
    json!({"id": id, "kind": "agent", "state": state, "apps": ["vectorcraft"], "agent": "claude", "permission": "standard",
        "title": title, "created_at": started, "started_at": if state == "queued" { json!(null) } else { json!(started) },
        "finished_at": if state == "done" { json!(started + 125_000) } else { json!(null) },
        "session": if session { json!("s1") } else { json!(null) }})
}

fn summary(progress: Option<Value>) -> Value {
    let mut s = json!({"id": "s1", "title": "Fox film", "workdir": "/tmp/none/sessions/s1", "created_at": 0, "updated_at": 1_000,
        "message_count": 2, "state": "running", "agent": "claude"});
    if let Some(progress) = progress {
        s["progress"] = progress;
    }
    s
}

fn message(id: &str, prompt: &str, state: &str, answer: Option<&str>, started: i64) -> Value {
    let mut info = task(id, prompt, state, true, started);
    for (key, value) in [
        ("batch_id", json!(null)),
        ("prompt", json!(prompt)),
        ("permission_source", json!(null)),
        ("session_id", json!("abc")),
        ("workdir", json!("/tmp/none/sessions/s1")),
        ("final_text", json!(answer)),
        ("error", json!(null)),
        ("model", json!(null)),
        ("max_turns", json!(null)),
        ("usage", json!(null)),
    ] {
        info[key] = value;
    }
    json!({"task": info, "events": [
        {"type": "tool_call", "name": "app_execute", "input": {"app": "vectorcraft", "command": "file.open"}},
        {"type": "text", "text": "Cutting the silences."}
    ], "approvals": []})
}

#[derive(Clone)]
struct FakeDaemon {
    calls: Arc<Mutex<Vec<(String, Value)>>>,
    /// When the working message started.
    started: i64,
    /// What `doctor` says of the narrator's programs and the environment.
    doctor: Value,
}

impl FakeDaemon {
    fn new(doctor: Value) -> Self {
        Self { calls: Arc::default(), started: now_ms() - 75_000, doctor }
    }

    fn calls(&self, method: &str) -> Vec<Value> {
        self.calls.lock().unwrap().iter().filter(|(m, _)| m == method).map(|(_, p)| p.clone()).collect()
    }
}

impl Handler for FakeDaemon {
    fn handle(&self, _: &mut Ctx, method: &str, params: Value) -> Result<Value, String> {
        self.calls.lock().unwrap().push((method.to_owned(), params));
        match method {
            "hello" => Ok(json!({"protocol": PROTOCOL_VERSION, "version": "test", "pid": 1})),
            "tasks.list" => Ok(json!([
                task("t2", "Export the film", "running", true, self.started),
                task("t9", "Convert the catalog", "queued", false, self.started),
                task("t1", "Cut the film", "done", true, 0)
            ])),
            "approvals.list" | "tasks.events" | "skills.list" | "templates.list" => Ok(json!([])),
            "apps.list" => Ok(json!([{"app": "vectorcraft", "state": "not_running", "installed": true, "path": "/Applications/VectorCraft.app",
                "version": "0.9.0", "running": false, "pid": null, "control_port": null, "channel": "no_answer"}])),
            "doctor" => Ok(self.doctor.clone()),
            "agents.limits" | "agents.models" => Ok(json!([])),
            "config.all" => Ok(json!({"path": "/h/config.toml", "config": {"sessions": {"stall_minutes": 20, "max_minutes": 0}}})),
            "sessions.list" => Ok(json!([summary(None)])),
            "sessions.get" => {
                let mut info = summary(None);
                info["messages"] = json!([
                    message("t1", "Cut the film", "done", Some("The film is cut."), 0),
                    message("t2", "Export the film", "running", None, self.started)
                ]);
                Ok(info)
            }
            "tasks.cancel" => Ok(json!({})),
            _ => Err(format!("unknown method {method}")),
        }
    }
}

fn doctor(afplay: bool) -> Value {
    json!({"agents": [], "apps": [], "updates": [], "shell_api_vars": ["ANTHROPIC_API_KEY"], "daemon_api_vars": [],
        "gemini_user_mcp_servers": ["figma"],
        "narration": {"edge_ok": true, "edge_problem": null, "elevenlabs_key_set": false, "afconvert": true, "afplay": afplay}})
}

struct Lab {
    h: Harness<'static, CraftCrewApp>,
    daemon: FakeDaemon,
    handle: ServerHandle,
    _dir: tempfile::TempDir,
}

fn lab(screen: Screen, afplay: bool) -> Lab {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("craftcrew.sock");
    let server = Server::bind(&socket).unwrap();
    let handle = server.handle();
    let daemon = FakeDaemon::new(doctor(afplay));
    let served = daemon.clone();
    std::thread::spawn(move || server.run(served));
    let link =
        DaemonLink::spawn(LinkConfig { socket, client: "test".into(), starter: None, retry: Duration::from_millis(50) }, egui::Context::default());
    let state = UiState { screen, ..UiState::default() };
    let mut h = harness(CraftCrewApp::new(state).with_link(link));
    until(&mut h, "connected", |a| a.state.tasks.len() == 3 && a.state.sessions.list.is_some() && a.state.health.known);
    Lab { h, daemon, handle, _dir: dir }
}

fn report(text: &str, done: u64) -> Push {
    Push::Event { task_id: "t2".into(), event: AgentEvent::Progress { text: text.into(), done: Some(done), total: Some(100) } }
}

fn events(app: &CraftCrewApp) -> Vec<AgentEvent> {
    app.state
        .sessions
        .view
        .as_ref()
        .and_then(|v| v.info.messages.iter().find(|m| m.task.summary.id == "t2"))
        .map(|m| m.events.clone())
        .unwrap_or_default()
}

/// The bar of the working message: how far it says it is, and where its filled part ends.
fn bar(h: &Harness<'static, CraftCrewApp>) -> Option<(f64, egui::Rect)> {
    let node = h.query_all_by_label_contains("Progress: ").next()?;
    Some((node.accesskit_node().numeric_value()?, node.rect()))
}

#[test]
fn a_working_message_says_how_far_it_is() {
    let mut lab = lab(Screen::Sessions, true);
    let (h, daemon, handle) = (&mut lab.h, &lab.daemon, &lab.handle);
    h.get_by_label("Fox film").click();
    until(h, "opened", |a| a.state.sessions.view.as_ref().is_some_and(|v| v.id() == "s1"));

    // Without a followed job: what it does now, the steps so far, and how long it has run.
    assert!(bar(h).is_none(), "no bar without a job: {:?}", labels(h));
    assert!(h.query_all_by_label("Cutting the silences.").count() >= 1);
    assert_eq!(h.query_all_by_label_contains("2 steps · 1 min 1").count(), 1, "{:?}", labels(h));

    // A followed job reports: the bar appears where the job says it is.
    handle.push(&report("FilmCraft: file.exportMedia 42% (job 3, 35 s)", 42));
    until(h, "the report", |a| events(a).len() == 3);
    let (value, at_42) = bar(h).unwrap_or_else(|| panic!("a bar: {:?}", labels(h)));
    assert!((value - 0.42).abs() < 1e-6, "{value}");
    h.get_by_role_and_label(Role::ProgressIndicator, "Progress: 42%");
    h.get_by_label("FilmCraft: file.exportMedia 42% (job 3, 35 s)");
    assert_eq!(h.query_all_by_label_contains("42% · 3 steps · 1 min 1").count(), 1, "{:?}", labels(h));

    // An hour of reports is still one step: the bar moves, the list does not grow.
    for n in 0..780_u64 {
        handle.push(&report(&format!("FilmCraft: file.exportMedia {}% (job 3, {} s)", 43 + n / 15, 40 + n * 5), 43 + n / 15));
    }
    until(h, "the last report", |a| matches!(events(a).last(), Some(AgentEvent::Progress { done: Some(94), .. })));
    assert_eq!(events(h.state()).len(), 3, "one line for the whole job");
    let (value, at_94) = bar(h).unwrap();
    assert!((value - 0.94).abs() < 1e-6, "{value}");
    h.get_by_role_and_label(Role::ProgressIndicator, "Progress: 94%");
    assert_eq!(at_42, at_94, "the bar itself stays where it is; its filled part grows");
    h.get_by_label("Activity · 3 steps in VectorCraft");
    assert_eq!(h.query_all_by_label_contains("94% · 3 steps · ").count(), 1);
    // The sidebar's count is of tasks, not of reports.
    h.get_by_role_and_label(Role::Button, "2 tasks working now: show them");

    // Anything else from the agent: the job is over, the bar goes.
    handle.push(&Push::Event { task_id: "t2".into(), event: AgentEvent::Text { text: "Exported to film.mp4.".into() } });
    until(h, "the next step", |a| events(a).len() == 4);
    assert!(bar(h).is_none());
    assert_eq!(h.query_all_by_label_contains("4 steps · ").count(), 1);

    // What the daemon tells of the message: its agent went silent.
    let stalled = json!({"done": 0, "total": 1, "parts": [{"task": "t2", "name": "message", "app": "vectorcraft", "agent": "claude",
        "state": "running", "tool": "app_execute", "in_call": true, "idle_s": 1260, "stalled": true}]});
    handle.push(&Push::Session(serde_json::from_value(summary(Some(stalled))).unwrap()));
    until(h, "stalled", |a| a.state.sessions.view.as_ref().is_some_and(|v| v.info.summary.progress.is_some()));
    h.get_by_label("message (VectorCraft): stalled — no sign for 21 min, last tool call app_execute");
    // Its next sign takes the mark off.
    handle.push(&Push::Session(
        serde_json::from_value(summary(Some(json!({"done": 0, "total": 1, "parts": [{"task": "t2", "name": "message",
        "app": "vectorcraft", "state": "running", "tool": "app_execute", "in_call": true, "idle_s": 2}]}))))
        .unwrap(),
    ));
    until(h, "a sign", |a| a.state.sessions.view.as_ref().is_some_and(|v| v.info.summary.progress.as_ref().is_some_and(|p| !p.stalled())));
    assert_eq!(h.query_all_by_label_contains("stalled").count(), 0);

    // The message's Stop button asks first, as the shortcut does.
    h.get_by_role_and_label(Role::Button, "Cancel").click();
    h.run_steps(4);
    assert!(matches!(&h.state().state.dialog, Some(Dialog::StopMessage { task, .. }) if task == "t2"));
    h.get_by_label("Stop this message?");
    assert!(daemon.calls("tasks.cancel").is_empty(), "nothing is stopped before the answer");
    h.get_by_role_and_label(Role::Button, "Keep working").click();
    h.run_steps(4);
    assert!(h.state().state.dialog.is_none() && daemon.calls("tasks.cancel").is_empty());
    h.get_by_role_and_label(Role::Button, "Cancel").click();
    h.run_steps(4);
    h.get_by_role_and_label(Role::Button, "Stop the message").click();
    until(h, "stopped", |_| !daemon.calls("tasks.cancel").is_empty());
    assert_eq!(daemon.calls("tasks.cancel"), [json!({"id": "t2"})]);
    handle.stop();
}

#[test]
fn the_sidebar_lists_what_works_and_leads_to_the_session() {
    let mut lab = lab(Screen::Settings, true);
    let (h, handle) = (&mut lab.h, &lab.handle);
    assert_eq!((h.state().state.screen, h.state().state.sessions.open.clone()), (Screen::Settings, None));
    // The job a task follows is told in the list too (the session need not be open).
    handle.push(&report("FilmCraft: file.exportMedia 42% (job 3, 35 s)", 42));
    until(h, "the report", |a| a.state.jobs.contains_key("t2"));

    // The count beside Tasks is a button of its own: Tasks itself still opens the Tasks screen.
    let counter = h.get_by_role_and_label(Role::Button, "2 tasks working now: show them").rect();
    let tasks = h.get_by_label("Tasks").rect();
    assert!(tasks.contains_rect(counter), "{tasks:?} {counter:?}");
    h.get_by_role_and_label(Role::Button, "2 tasks working now: show them").click();
    // A popover takes its place in a few frames.
    h.run_steps(8);
    h.get_by_label("WORKING NOW");
    let running = h.get_by_role_and_label(Role::Button, "Export the film: Running · FilmCraft: file.exportMedia 42% (job 3, 35 s)").rect();
    let queued = h.get_by_role_and_label(Role::Button, "Convert the catalog: Queued").rect();
    assert!(running.bottom() <= queued.top() && running.left() > counter.right(), "beside the sidebar, one under the other: {running:?} {queued:?}");
    assert!(h.query_by_label_contains("Cut the film").is_none(), "a finished task is not listed");

    // A row leads to its session.
    h.get_by_role_and_label(Role::Button, "Export the film: Running · FilmCraft: file.exportMedia 42% (job 3, 35 s)").click();
    until(h, "the session", |a| a.state.sessions.view.as_ref().is_some_and(|v| v.id() == "s1"));
    assert_eq!((h.state().state.screen, h.state().state.sessions.open.as_deref()), (Screen::Sessions, Some("s1")));
    h.run_steps(4);
    assert!(h.query_by_label("WORKING NOW").is_none(), "the list closed");
    assert!(h.query_all_by_label("Cutting the silences.").count() >= 1);

    // A task with no session opens as a task.
    h.get_by_role_and_label(Role::Button, "2 tasks working now: show them").click();
    h.run_steps(8);
    h.get_by_role_and_label(Role::Button, "Convert the catalog: Queued").click();
    h.run_steps(4);
    assert_eq!((h.state().state.screen, h.state().state.open_task.as_deref()), (Screen::Tasks, Some("t9")));

    // When the last of them ends, the count goes.
    for (id, title, session) in [("t2", "Export the film", true), ("t9", "Convert the catalog", false)] {
        handle.push(&Push::Task(serde_json::from_value(task(id, title, "done", session, 0)).unwrap()));
    }
    until(h, "all ended", |a| a.state.active_tasks() == 0);
    assert!(h.query_by_label_contains("working now").is_none());
    assert!(h.state().state.jobs.is_empty(), "a finished task's job is forgotten");
    handle.stop();
}

#[test]
fn health_says_what_is_wrong_on_this_computer() {
    let mut lab = lab(Screen::Settings, false);
    let (h, handle) = (&mut lab.h, &lab.handle);
    until(h, "the settings", |a| a.state.settings.config.is_some());
    h.get_by_label("Health");
    // `afplay` is missing: on a Mac a warning that says what follows from it.
    let play = h.get_by_label("Playing sound (afplay)").rect();
    if cfg!(target_os = "macos") {
        let warning = h.get_by_label_contains("afplay was not found: voice previews and the play button of a sound make no sound.").rect();
        assert!(warning.top() >= play.bottom() - 1.0 && warning.left() >= play.left() - 1.0, "under its name: {play:?} {warning:?}");
        h.get_by_label("2 things need a look");
    } else {
        h.get_by_label_contains("afplay is a macOS program");
        h.get_by_label("1 thing needs a look");
    }
    // What is fine says so; what was found is named.
    h.get_by_label("Found: narration is saved as WAV for the apps.");
    h.get_by_label("The last narration with the free Edge voices worked.");
    h.get_by_label_contains("Found ANTHROPIC_API_KEY where this window was started.");
    h.get_by_label_contains("A Gemini task also loads your own MCP servers (figma)");
    h.get_by_label("config.toml is read as it is written.");
    // The limits of long work are settings here.
    h.get_by_label("Mark as stalled after");
    h.get_by_label("Stop a run after");

    // The settings file became unusable: the card says it the moment the daemon does, and so
    // does a notice on every screen.
    handle.push(&Push::Settings(serde_json::from_value(json!({"error": "line 4: expected a value", "waiting_tasks": 2})).unwrap()));
    until(h, "the push", |a| a.state.health.settings.error.is_some());
    h.get_by_label("config.toml cannot be used: line 4: expected a value. No task starts until it is fixed. 2 tasks wait for it.");
    h.get_by_label(if cfg!(target_os = "macos") { "3 things need a look" } else { "2 things need a look" });
    h.get_by_label("config.toml cannot be used, so no task starts. Settings › Health says what is wrong.");
    // Fixed: the line is fine again.
    handle.push(&Push::Settings(serde_json::from_value(json!({})).unwrap()));
    until(h, "fixed", |a| a.state.health.settings.error.is_none());
    h.get_by_label("config.toml is read as it is written.");

    // "Check again" asks the daemon again.
    let asked = lab.daemon.calls("doctor").len();
    h.get_by_role_and_label(Role::Button, "Check again").scroll_to_me();
    h.run_steps(8);
    h.get_by_role_and_label(Role::Button, "Check again").click();
    until(h, "asked again", |_| lab.daemon.calls("doctor").len() > asked);
    handle.stop();
}
