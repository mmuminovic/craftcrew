//! The daemon's life beside the window: a daemon of the window's build and the work it does are
//! left alone when the window opens and closes, a daemon of another build is replaced, and a task
//! that was interrupted goes on with `craftcrew resume`.
//!
//! The window's start path is `craftcrew-app daemon --stop --other-build` and its way out
//! `craftcrew-app daemon --stop --if-idle` (`apps/craftcrew-app/src/daemon_start.rs`);
//! `craftcrew-app <command>` is `craftcrew <command>`, which the tests run.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::time::{Duration, Instant};

use common::{Sandbox, sandbox_with_apps};
use craftcrew_ipc::Client;
use craftcrew_proto::ipc::{TaskInfo, TaskSummary};
use craftcrew_proto::{CraftApp, TaskState};
use craftcrew_testkit::make_fake_app_bundle;
use serde_json::json;

/// VectorCraft installed; the daemon started anew with `env` (for itself and its fake agents).
fn lab(env: &[(&str, &str)]) -> Sandbox {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    s.craftcrew(&["daemon", "--stop"]);
    let out = s.command(&["daemon"]).envs(env.iter().copied()).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    s
}

fn client(s: &Sandbox) -> Client {
    Client::connect(&s.socket()).unwrap().with_timeout(Duration::from_secs(60))
}

fn get(c: &Client, id: &str) -> TaskInfo {
    c.call("tasks.get", &json!({"id": id})).unwrap()
}

fn wait_for(c: &Client, id: &str, secs: u64, what: &str, done: impl Fn(&TaskInfo) -> bool) -> TaskInfo {
    let started = Instant::now();
    loop {
        let t = get(c, id);
        if done(&t) {
            return t;
        }
        assert!(started.elapsed() < Duration::from_secs(secs), "{id}: {:?} ({:?}), expected {what}", t.summary.state, t.error);
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// `craftcrew run … --detach` from a terminal; the id of the task it made.
fn run_detached(s: &Sandbox, c: &Client) -> String {
    s.ok(&["run", "Draw a logo", "--apps", "vectorcraft", "--agent", "claude", "--detach"]);
    let tasks: Vec<TaskSummary> = c.call("tasks.list", &json!({})).unwrap();
    assert_eq!(tasks.len(), 1, "{tasks:?}");
    tasks[0].id.clone()
}

#[test]
fn a_task_from_a_terminal_goes_on_while_the_window_opens_and_closes() {
    let s = lab(&[("FAKE_DELAY_MS", "700")]);
    let pid = s.daemon_pid().unwrap();
    let c = client(&s);
    let id = run_detached(&s, &c);
    wait_for(&c, &id, 20, "running", |t| t.summary.state == TaskState::Running);

    // The window opens: its start path finds a daemon of its own build and leaves it.
    assert_eq!(s.ok(&["daemon", "--stop", "--other-build"]), format!("daemon is this build (pid {pid}): left running\n"));
    // The link's starter finds it running.
    assert_eq!(s.ok(&["daemon"]), format!("daemon is already running (pid {pid})\n"));
    assert_eq!(get(&c, &id).summary.state, TaskState::Running);

    // The window closes while the task works: the daemon stays and says what works.
    let out = s.ok(&["daemon", "--stop", "--if-idle"]);
    assert!(out.starts_with(&format!("daemon left running (pid {pid}), still working: 1 task ({id})\n")), "{out}");
    assert!(out.contains("craftcrew cancel --all"), "{out}");
    assert_eq!(s.daemon_pid(), Some(pid));

    // The task ends as if no window had been there, on the daemon it started on.
    let t = wait_for(&c, &id, 60, "done", |t| t.summary.state.is_terminal());
    assert_eq!((t.summary.state, t.error), (TaskState::Done, None));
    assert_eq!(s.daemon_pid(), Some(pid));
    let log = std::fs::read_to_string(s.home().join("logs/daemon.log")).unwrap();
    assert!(log.contains(&format!("staying, still working: 1 task ({id})")), "{log}");

    // With nothing working the window's way out stops the daemon.
    assert_eq!(s.ok(&["daemon", "--stop", "--if-idle"]), format!("daemon stopped (pid {pid})\n"));
    assert_eq!(s.daemon_pid(), None);
}

#[test]
fn a_daemon_of_another_build_is_replaced() {
    let s = lab(&[("CRAFTCREW_BUILD_ID", "0.0.1+0000000000000001")]);
    let old = s.daemon_pid().unwrap();
    assert!(s.ok(&["daemon", "--status"]).contains("build:       0.0.1+0000000000000001\n"));

    // The window opens: the daemon is another build, so it goes; the link starts this build's.
    assert_eq!(s.ok(&["daemon", "--stop", "--other-build"]), format!("daemon stopped (pid {old})\n"));
    let started = s.ok(&["daemon"]);
    let new = s.daemon_pid().unwrap();
    assert_ne!(new, old);
    assert_eq!(started, format!("daemon started (pid {new})\n"));
    assert!(s.ok(&["daemon", "--status"]).contains(&format!("build:       {}\n", craftcrew_daemon::BUILD_ID)));

    // This one is the window's own: it stays.
    assert_eq!(s.ok(&["daemon", "--stop", "--other-build"]), format!("daemon is this build (pid {new}): left running\n"));
    assert_eq!(s.daemon_pid(), Some(new));
    // Nothing runs, nothing to replace.
    s.ok(&["daemon", "--stop"]);
    assert_eq!(s.ok(&["daemon", "--stop", "--other-build"]), "daemon is not running\n");
}

#[test]
fn craftcrew_resume_puts_an_interrupted_task_back_into_the_queue() {
    // A daemon of an older build, with a task that works.
    let s = lab(&[("CRAFTCREW_BUILD_ID", "0.0.1+0000000000000001"), ("FAKE_DELAY_MS", "1500")]);
    let old = s.daemon_pid().unwrap();
    let c = client(&s);
    let id = run_detached(&s, &c);
    // Its agent has said which session it is: that is what a resume goes on with.
    let session = wait_for(&c, &id, 30, "a session", |t| t.session_id.is_some()).session_id.unwrap();
    assert_eq!(get(&c, &id).summary.state, TaskState::Running);
    drop(c);

    // The window of this build opens: the old daemon is replaced, the task interrupted.
    assert_eq!(s.ok(&["daemon", "--stop", "--other-build"]), format!("daemon stopped (pid {old})\n"));
    s.ok(&["daemon"]);
    let c = client(&s);
    let t = get(&c, &id);
    assert_eq!(t.summary.state, TaskState::Failed);
    assert_eq!(
        t.error.as_deref(),
        Some(format!("interrupted: the CraftCrew daemon stopped while the task was running. The agent's session is saved: `craftcrew resume {id}` goes on with it.").as_str())
    );
    assert!(s.ok(&["show", &id]).contains(&format!("`craftcrew resume {id}`")));

    // A prefix of the id is enough; the same task is queued again and ends.
    let out = s.ok(&["resume", &id[..6], "--detach"]);
    assert!(out.contains(&format!("resumed: task {id} is queued")), "{out}");
    let t = wait_for(&c, &id, 60, "done", |t| t.summary.state == TaskState::Done);
    assert_eq!((t.error, t.session_id.as_deref()), (None, Some(session.as_str())));
    let resumed = s.agent_calls().into_iter().filter(|call| call.to_string().contains("--resume")).count();
    assert!(resumed >= 1, "the agent was started with --resume: {:?}", s.agent_calls());

    // What is done is not resumed.
    let out = s.craftcrew(&["resume", &id]);
    assert!(!out.status.success());
    let e = String::from_utf8_lossy(&out.stderr);
    assert!(e.contains("only an interrupted, cancelled or limited task can be resumed"), "{e}");
}
