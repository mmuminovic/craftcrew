//! Notices and errors that are not lost, with `egui_kittest`: two failures are two notices in
//! plain words, an error keeps what the daemon said under "Details" and stays until dismissed,
//! a confirmation leaves by itself, and a list that could not be loaded says so in its own place
//! with "Retry" instead of "Loading…" for good (against a fake daemon whose lists fail once).

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use craftcrew_ipc::{Ctx, Handler, Server};
use craftcrew_proto::ipc::{HelloReply, PROTOCOL_VERSION};
use craftcrew_ui_egui::CraftCrewApp;
use craftcrew_ui_egui::link::{DaemonLink, LinkConfig};
use craftcrew_ui_egui::notices::{NoticeTone, SHOWN_FOR};
use craftcrew_ui_egui::state::{LinkEvent, Screen, UiState};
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
        assert!(started.elapsed() < Duration::from_secs(10), "{what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn failed(method: &str, error: &str) -> LinkEvent {
    LinkEvent::Failed { method: method.into(), error: error.into() }
}

#[test]
fn two_failures_are_two_notices_with_details_and_a_confirmation_leaves() {
    let mut state = UiState::default();
    state.apply(LinkEvent::Connected(HelloReply { protocol: PROTOCOL_VERSION, version: "test".into(), pid: 1, ..Default::default() }));
    let mut h = harness(CraftCrewApp::new(state));
    h.run_steps(3);
    h.state_mut().state.apply(failed("sessions.rename", "no session \"abc\""));
    h.state_mut().state.apply(failed("tasks.cancel", "the task already ended"));
    h.state_mut().state.apply(LinkEvent::Notice("Tasks stopped: 2.".into()));
    h.run_steps(3);
    // Both errors are on screen, in plain words; no method's name anywhere.
    h.get_by_label("Could not rename the session: no session \"abc\".");
    h.get_by_label("Could not stop the task: the task already ended.");
    h.get_by_label("Tasks stopped: 2.");
    assert!(h.query_by_label_contains("sessions.rename").is_none(), "the method's name only under Details");
    assert_eq!(h.state().state.notices.len(), 3);
    // On the Sessions screen they sit above the composer: Send is never covered.
    h.state_mut().state.screen = Screen::Sessions;
    h.run_steps(3);
    let send = h.get_by_label_contains("Send  ").rect();
    for text in ["Could not rename the session: no session \"abc\".", "Tasks stopped: 2."] {
        let notice = h.get_by_label(text).rect();
        assert!(notice.bottom() < send.top(), "{text} ({notice}) is above Send ({send})");
    }
    // "Details" of the first error: what the daemon said, as it said it.
    h.get_all_by_role_and_label(Role::Button, "Details").next().unwrap().click();
    h.run_steps(3);
    h.get_by_label("sessions.rename: no session \"abc\"");
    h.get_by_role_and_label(Role::Button, "Hide details");
    // The confirmation leaves when its time is over; the errors stay.
    let ok = h.state().state.notices.iter().find(|n| n.tone == NoticeTone::Ok).map(|n| n.id).unwrap();
    h.state_mut().state.notices.get_mut(ok).unwrap().at = Instant::now() - SHOWN_FOR - Duration::from_millis(10);
    h.run_steps(3);
    assert!(h.query_by_label("Tasks stopped: 2.").is_none(), "it left by itself");
    assert_eq!(
        h.state().state.notices.texts(),
        ["Could not rename the session: no session \"abc\".", "Could not stop the task: the task already ended."]
    );
    // An error stays until dismissed.
    h.get_all_by_role_and_label(Role::Button, "Dismiss").next().unwrap().click();
    h.run_steps(3);
    assert_eq!(h.state().state.notices.texts(), ["Could not stop the task: the task already ended."]);
    h.get_by_label("Could not stop the task: the task already ended.");
}

/// A daemon whose `sessions.list`, `recipes.list` and `tasks.history` fail the first time each.
#[derive(Clone, Default)]
struct FlakyDaemon {
    asked: Arc<Mutex<Vec<String>>>,
}

impl FlakyDaemon {
    fn asked(&self, method: &str) -> usize {
        self.asked.lock().unwrap().iter().filter(|m| m.as_str() == method).count()
    }
}

impl Handler for FlakyDaemon {
    fn handle(&self, _: &mut Ctx, method: &str, _: Value) -> Result<Value, String> {
        self.asked.lock().unwrap().push(method.to_owned());
        let first = self.asked(method) == 1;
        match method {
            "hello" => Ok(json!({"protocol": PROTOCOL_VERSION, "version": "test", "pid": 1})),
            "tasks.list" | "apps.list" | "skills.list" | "templates.list" | "recipes.runs" => Ok(json!([])),
            "doctor" => Ok(json!({"agents": [], "apps": [], "updates": [], "shell_api_vars": [], "daemon_api_vars": []})),
            "sessions.list" | "recipes.list" | "tasks.history" if first => Err("the database is locked".into()),
            "sessions.list" | "recipes.list" => Ok(json!([])),
            "tasks.history" => Ok(json!({"tasks": [], "total": 0, "offset": 0})),
            "tasks.stats" => Err("no stats here".into()),
            "config.get" => Err("none".into()),
            other => Err(format!("unknown method \"{other}\"")),
        }
    }
}

fn linked(daemon: &FlakyDaemon) -> (tempfile::TempDir, Harness<'static, CraftCrewApp>) {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("craftcrew.sock");
    let server = Server::bind(&socket).unwrap();
    let handler = daemon.clone();
    std::thread::spawn(move || server.run(handler));
    let link =
        DaemonLink::spawn(LinkConfig { socket, client: "test".into(), starter: None, retry: Duration::from_millis(50) }, egui::Context::default());
    let state = UiState { screen: Screen::Sessions, ..UiState::default() };
    let mut h = harness(CraftCrewApp::new(state).with_link(link));
    until(&mut h, "connected", |a| a.state.connection.is_connected());
    (dir, h)
}

#[test]
fn a_failed_sessions_list_says_so_and_retry_asks_again() {
    let daemon = FlakyDaemon::default();
    let (_dir, mut h) = linked(&daemon);
    until(&mut h, "the failure", |a| a.state.sessions.list_error.is_some());
    // In the list's own place, not "Loading…" for good, and not a notice on top of it.
    h.get_by_label("Could not load the sessions: the database is locked.");
    assert!(h.query_by_label("Loading…").is_none());
    assert!(h.state().state.sessions.list.is_none());
    assert!(!h.state().state.notices.texts().iter().any(|t| t.contains("sessions")), "{:?}", h.state().state.notices.texts());
    assert_eq!(daemon.asked("sessions.list"), 1, "it does not ask again by itself");
    // "Retry" asks again, and the list comes.
    h.get_by_role_and_label(Role::Button, "Retry").click();
    until(&mut h, "the list", |a| a.state.sessions.list.is_some());
    assert_eq!(daemon.asked("sessions.list"), 2);
    assert_eq!(h.state().state.sessions.list_error, None);
    assert!(h.query_by_role_and_label(Role::Button, "Retry").is_none());
    h.get_by_label("No sessions yet. Write the first message in the composer.");
}

#[test]
fn the_recipes_and_the_history_retry_too() {
    let daemon = FlakyDaemon::default();
    let (_dir, mut h) = linked(&daemon);
    h.state_mut().state.screen = Screen::Recipes;
    until(&mut h, "the recipes' failure", |a| a.state.recipes.load_error.is_some());
    h.get_by_label("Could not load the recipes: the database is locked.");
    assert!(h.query_by_label("Loading recipes…").is_none());
    h.get_by_role_and_label(Role::Button, "Retry").click();
    until(&mut h, "the recipes", |a| a.state.recipes.list.is_some());
    assert_eq!((daemon.asked("recipes.list"), h.state().state.recipes.load_error.clone()), (2, None));

    h.state_mut().state.screen = Screen::Tasks;
    until(&mut h, "the history's failure", |a| a.state.history.error.is_some());
    h.get_by_label("Could not load the tasks: the database is locked.");
    assert!(h.query_by_label("Loading tasks…").is_none());
    h.get_by_role_and_label(Role::Button, "Retry").click();
    until(&mut h, "the history", |a| a.state.history.result.is_some());
    assert_eq!(h.state().state.history.error, None);
    assert!(daemon.asked("tasks.history") >= 2);
    // What has no place of its own on the screen (today's numbers) is a notice, in plain words.
    assert!(h.state().state.notices.texts().contains(&"Could not load today's numbers: no stats here."), "{:?}", h.state().state.notices.texts());
}

#[test]
fn a_list_that_is_shown_keeps_its_rows_when_a_refresh_fails() {
    let mut state = UiState::default();
    state.apply(LinkEvent::Sessions(vec![]));
    state.apply(failed("sessions.list", "the database is locked"));
    // Nothing to replace the list with: it stays, and the failure is a notice.
    assert!(state.sessions.list.is_some());
    assert_eq!(state.notices.texts(), ["Could not load the sessions: the database is locked."]);
    assert_eq!(state.notices.last().map(|n| n.tone), Some(NoticeTone::Error));
    // The audit log: empty and failed says so in its place.
    state.audit = Some(vec![]);
    state.apply(failed("audit.list", "the database is locked"));
    assert_eq!(state.audit_error.as_deref(), Some("Could not load the audit log: the database is locked."));
    assert_eq!(state.notices.len(), 1);
}
