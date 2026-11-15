//! `[apps_lifecycle]`: the apps CraftCrew started are quit when the daemon stops and after a while
//! with nothing to do; the ones the user opened never are. Fake apps, a temporary `CRAFTCREW_HOME`.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use common::{BIN, Sandbox, sandbox_with_apps};
use craftcrew_core::db::Db;
use craftcrew_core::repo::{NewTask, insert_task, list_audit, list_started_apps, set_task_state};
use craftcrew_mcp::StdioClient;
use craftcrew_proto::{AgentKind, CraftApp, PermissionMode, TaskKind, TaskState};
use craftcrew_testkit::make_fake_app_bundle;
use serde_json::{Value, json};

/// The state `craftcrew apps --json` gives `app`.
fn state(s: &Sandbox, app: CraftApp) -> String {
    let all: Vec<Value> = serde_json::from_str(&s.ok(&["apps", "--json"])).unwrap();
    all.iter().find(|a| a["app"] == app.as_str()).unwrap()["state"].as_str().unwrap().to_owned()
}

fn until(what: &str, secs: u64, done: impl Fn() -> bool) {
    let started = Instant::now();
    while !done() {
        assert!(started.elapsed() < Duration::from_secs(secs), "{what}");
        std::thread::sleep(Duration::from_millis(200));
    }
}

/// Start the daemon with extra variables (it keeps them until it stops).
fn daemon_with(s: &Sandbox, env: &[(&str, &str)]) {
    let out = s.command(&["daemon"]).envs(env.iter().copied()).output().unwrap();
    assert!(out.status.success(), "{out:?}");
}

fn db(s: &Sandbox) -> Db {
    Db::open(s.home().join("craftcrew.db")).unwrap()
}

#[test]
fn stopping_the_daemon_quits_what_it_started() {
    let (s, apps, ports) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    let lc = make_fake_app_bundle(&apps, CraftApp::LightCraft, "0.6.0").unwrap();
    // The user's own LightCraft, with its channel: CraftCrew only attaches to it.
    let mut mine =
        Command::new(lc.join("Contents/MacOS/LightCraft")).args(["--control", &ports[2].to_string()]).stderr(Stdio::piped()).spawn().unwrap();
    let mut line = String::new();
    BufReader::new(mine.stderr.take().unwrap()).read_line(&mut line).unwrap();
    assert!(line.contains("listening"), "{line}");
    s.ok(&["apps", "start", "vectorcraft"]);
    s.ok(&["apps", "start", "lightcraft"]);

    // On by default: VectorCraft is quit with the daemon, the user's LightCraft is not.
    s.ok(&["daemon", "--stop"]);
    assert_eq!(state(&s, CraftApp::VectorCraft), "not_running");
    assert!(mine.try_wait().unwrap().is_none(), "the user's app stays");
    assert_eq!(state(&s, CraftApp::LightCraft), "running_with_channel");
    let audit = db(&s).with(|c| list_audit(c, Some("app_stop"), None)).unwrap();
    assert_eq!((audit.len(), &audit[0].details["app"], &audit[0].details["outcome"]), (1, &json!("vectorcraft"), &json!("stopped")));

    // Off: it stays open, still CraftCrew's.
    s.ok(&["config", "set", "apps_lifecycle.quit_on_daemon_stop", "false"]);
    s.ok(&["apps", "start", "vectorcraft"]);
    s.ok(&["daemon", "--stop"]);
    assert_eq!(state(&s, CraftApp::VectorCraft), "running_with_channel");
    assert_eq!(db(&s).with(list_started_apps).unwrap().len(), 1);

    // An app asking about unsaved changes is left open, never killed; the audit says so.
    s.ok(&["daemon", "--stop"]);
    daemon_with(&s, &[("CRAFTCREW_STOP_TIMEOUT_MS", "1500")]);
    s.ok(&["config", "set", "apps_lifecycle.quit_on_daemon_stop", "true"]);
    s.ok(&["app", "vectorcraft", "call", "engine.execute", r#"{"command": "shape.rectangle", "params": {"x": 1}}"#]);
    let pid = {
        let all: Vec<Value> = serde_json::from_str(&s.ok(&["apps", "--json"])).unwrap();
        all[0]["pid"].as_u64().unwrap()
    };
    let started = Instant::now();
    s.ok(&["daemon", "--stop"]);
    assert!(started.elapsed() < Duration::from_secs(10), "it waited only the stop timeout");
    assert!(craftcrew_craft::process::is_alive(u32::try_from(pid).unwrap()), "still asking, still open");
    let audit = db(&s).with(|c| list_audit(c, Some("app_stop"), None)).unwrap();
    assert_eq!(&audit[0].details["outcome"], &json!("still_running"), "{:?}", audit[0].details);
    let log = std::fs::read_to_string(s.home().join("logs/daemon.log")).unwrap_or_default();
    assert!(log.contains("vectorcraft: started by CraftCrew") && log.contains("still open"), "{log}");

    mine.kill().unwrap();
    mine.wait().unwrap();
}

fn running_task(s: &Sandbox) -> String {
    db(s)
        .with(|c| {
            let t = insert_task(
                c,
                &NewTask {
                    batch_id: None,
                    kind: TaskKind::Agent,
                    mode: None,
                    apps: vec![CraftApp::VectorCraft],
                    agent: Some(AgentKind::Claude),
                    permission: PermissionMode::Standard,
                    permission_source: Some("explicit".into()),
                    prompt: "Draw a logo".into(),
                    workdir: None,
                    parent_task_id: None,
                },
            )?;
            // Its agent "runs": the queue leaves it alone.
            set_task_state(c, &t.id, TaskState::Running)?;
            Ok(t.id)
        })
        .unwrap()
}

#[test]
fn idle_apps_are_quit_and_the_next_task_starts_them_again() {
    let (s, apps, _) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    s.ok(&["daemon", "--stop"]);
    // 1.5 s instead of `idle_quit_minutes`.
    daemon_with(&s, &[("CRAFTCREW_IDLE_QUIT_MS", "1500")]);

    s.ok(&["apps", "start", "vectorcraft"]);
    assert_eq!(state(&s, CraftApp::VectorCraft), "running_with_channel");
    until("quit when idle", 15, || state(&s, CraftApp::VectorCraft) == "not_running");
    // The process is gone a moment before the daemon writes the audit.
    let audit = || db(&s).with(|c| list_audit(c, Some("app_stop"), None)).unwrap();
    until("audited", 5, || !audit().is_empty());
    assert_eq!(&audit()[0].details["outcome"], &json!("stopped"));

    // A task needs VectorCraft: the hub starts it again, and nothing is quit while the task runs.
    let task = running_task(&s);
    let mut mcp = StdioClient::start(Path::new(BIN), ["mcp", "--task", task.as_str()], &s.env(), Duration::from_secs(60)).unwrap();
    // What the version can do is stored since it first ran: asking it starts nothing (a question
    // about an app does not open the app).
    let commands = mcp.call_tool("app_commands", json!({"app": "vectorcraft", "filter": "file.new"})).unwrap();
    assert!(!commands.is_error, "{commands:?}");
    assert_eq!(state(&s, CraftApp::VectorCraft), "not_running", "reading the stored list starts nothing");
    let seen = mcp.call_tool("app_inspect", json!({"app": "vectorcraft"})).unwrap();
    assert!(!seen.is_error, "{seen:?}");
    assert_eq!(state(&s, CraftApp::VectorCraft), "running_with_channel");
    std::thread::sleep(Duration::from_secs(3));
    assert_eq!(state(&s, CraftApp::VectorCraft), "running_with_channel", "the task runs");

    // The task is over: quit again after the idle time.
    db(&s).with(|c| set_task_state(c, &task, TaskState::Done)).unwrap();
    until("quit after the task", 15, || state(&s, CraftApp::VectorCraft) == "not_running");
    drop(mcp);
}
