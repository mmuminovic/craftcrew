//! The link to the daemon against an in-process `craftcrew-ipc` server standing in for it.

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use craftcrew_ipc::{Ctx, Handler, Server, ServerHandle};
use craftcrew_proto::ipc::{PROTOCOL_VERSION, Push, TaskSummary};
use craftcrew_proto::{AgentKind, PermissionMode, TaskKind, TaskState};
use craftcrew_ui_egui::link::{DaemonLink, LinkConfig};
use craftcrew_ui_egui::state::{Connection, LinkEvent, UiState};
use serde_json::{Value, json};

/// Records the methods asked for.
#[derive(Clone, Default)]
struct FakeDaemon {
    asked: Arc<Mutex<Vec<String>>>,
}

impl Handler for FakeDaemon {
    fn handle(&self, _: &mut Ctx, method: &str, _: Value) -> Result<Value, String> {
        self.asked.lock().unwrap().push(method.to_owned());
        match method {
            "hello" => Ok(json!({"protocol": PROTOCOL_VERSION, "version": "test", "pid": 4242})),
            "tasks.list" | "apps.list" | "tasks.cancel_all" => Ok(json!([])),
            "doctor" => Ok(json!({"agents": [], "apps": [], "updates": [], "shell_api_vars": [], "daemon_api_vars": []})),
            other => Err(format!("unknown method \"{other}\"")),
        }
    }
}

fn serve(socket: &PathBuf, daemon: &FakeDaemon) -> ServerHandle {
    // As the daemon does: the socket of one that went away is stale.
    let _ = std::fs::remove_file(socket);
    let server = Server::bind(socket).unwrap();
    let handle = server.handle();
    let daemon = daemon.clone();
    std::thread::spawn(move || server.run(daemon));
    handle
}

/// Events until `until` matches one, applying them to `state`.
fn wait(link: &DaemonLink, state: &mut UiState, seen: &mut Vec<LinkEvent>, until: impl Fn(&LinkEvent) -> bool) {
    let started = Instant::now();
    loop {
        for e in link.drain() {
            state.apply(e.clone());
            let done = until(&e);
            seen.push(e);
            if done {
                return;
            }
        }
        assert!(started.elapsed() < Duration::from_secs(10), "{seen:?}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn task() -> TaskSummary {
    TaskSummary {
        id: "abc123".into(),
        kind: TaskKind::Agent,
        state: TaskState::Running,
        apps: vec![],
        agent: Some(AgentKind::Claude),
        permission: PermissionMode::Standard,
        title: "x".into(),
        created_at: 0,
        started_at: None,
        finished_at: None,
        session: None,
        fresh_reason: None,
        crew_role: None,
        crew_step: None,
        intent: None,
        phase: None,
        template: None,
        end_reason: None,
    }
}

#[test]
fn starts_the_daemon_forwards_pushes_and_reconnects() {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("craftcrew.sock");
    let daemon = FakeDaemon::default();
    let servers: Arc<Mutex<Vec<ServerHandle>>> = Arc::default();
    let starts = Arc::new(Mutex::new(0));
    let starter = {
        let (socket, daemon, servers, starts) = (socket.clone(), daemon.clone(), Arc::clone(&servers), Arc::clone(&starts));
        Box::new(move || {
            *starts.lock().unwrap() += 1;
            servers.lock().unwrap().push(serve(&socket, &daemon));
            Ok(())
        })
    };
    let ctx = egui::Context::default();
    let link = DaemonLink::spawn(
        LinkConfig { socket: socket.clone(), client: "test".into(), starter: Some(starter), retry: Duration::from_millis(50) },
        ctx,
    );
    let (mut state, mut seen) = (UiState::default(), Vec::new());

    // Nothing answered: started, then connected, then the first state.
    wait(&link, &mut state, &mut seen, |e| matches!(e, LinkEvent::Doctor(_)));
    assert_eq!(seen.first(), Some(&LinkEvent::Connecting));
    assert!(seen.contains(&LinkEvent::Starting));
    assert_eq!(state.connection, Connection::Connected { version: "test".into(), pid: 4242 });
    assert!(seen.iter().any(|e| matches!(e, LinkEvent::Tasks(_))) && seen.iter().any(|e| matches!(e, LinkEvent::Apps(_))));
    assert_eq!(*starts.lock().unwrap(), 1);

    // A push reaches the window.
    servers.lock().unwrap()[0].push(&Push::Task(task()));
    wait(&link, &mut state, &mut seen, |e| matches!(e, LinkEvent::Push(_)));
    assert_eq!(state.active_tasks(), 1);

    // A request from the window reaches the daemon.
    link.request("tasks.cancel_all", json!({}));
    let started = Instant::now();
    while !daemon.asked.lock().unwrap().contains(&"tasks.cancel_all".to_owned()) {
        assert!(started.elapsed() < Duration::from_secs(5));
        std::thread::sleep(Duration::from_millis(10));
    }
    link.request("no.method", Value::Null);
    wait(&link, &mut state, &mut seen, |e| matches!(e, LinkEvent::Failed { .. }));
    // In plain words, with what to do; what the daemon said is kept for "Details".
    assert_eq!(
        state.notices.last_text(),
        Some("A request to the daemon did not work. The daemon is an older version than this window; restart CraftCrew so both are the same.")
    );
    assert_eq!(state.notices.last().and_then(|n| n.details.as_deref()), Some("no.method: unknown method \"no.method\""));

    // The daemon goes away: the window hears it, and the link starts it again.
    servers.lock().unwrap()[0].stop();
    wait(&link, &mut state, &mut seen, |e| matches!(e, LinkEvent::Unavailable(_)));
    assert_eq!(state.connection, Connection::Unavailable("the daemon closed the connection".into()));
    wait(&link, &mut state, &mut seen, |e| matches!(e, LinkEvent::Connected(_)));
    assert_eq!(*starts.lock().unwrap(), 2);
}

#[test]
fn without_a_starter_it_only_says_why() {
    let dir = tempfile::tempdir().unwrap();
    let link = DaemonLink::spawn(
        LinkConfig { socket: dir.path().join("craftcrew.sock"), client: "test".into(), starter: None, retry: Duration::from_secs(60) },
        egui::Context::default(),
    );
    let (mut state, mut seen) = (UiState::default(), Vec::new());
    wait(&link, &mut state, &mut seen, |e| matches!(e, LinkEvent::Unavailable(_)));
    let Connection::Unavailable(why) = &state.connection else { panic!("{:?}", state.connection) };
    assert!(why.contains("craftcrew.sock"), "{why}");
    assert!(!link.is_connected());
    link.request("tasks.cancel_all", json!({}));
    wait(&link, &mut state, &mut seen, |e| matches!(e, LinkEvent::Failed { .. }));
    assert_eq!(
        state.notices.last_text(),
        Some("Could not stop the tasks. The daemon is not connected; CraftCrew reconnects by itself, then try again.")
    );
    // A second failure is a second notice: the first is not lost.
    link.request("sessions.rename", json!({}));
    wait(&link, &mut state, &mut seen, |e| matches!(e, LinkEvent::Failed { method, .. } if method == "sessions.rename"));
    assert_eq!(state.notices.len(), 2);
    assert_eq!(state.notices.last().and_then(|n| n.details.as_deref()), Some("sessions.rename: the daemon is not connected"));
}
