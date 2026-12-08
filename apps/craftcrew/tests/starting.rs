//! Starting an app and knowing it: an app whose channel listens before it is ready is waited
//! for, so its commands are read and the first call is answered; and one hub call looks at the
//! machine's processes once.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use common::{BIN, Sandbox, sandbox_with_apps};
use craftcrew_core::db::Db;
use craftcrew_core::repo::{NewTask, insert_task};
use craftcrew_mcp::{StdioClient, ToolResult};
use craftcrew_proto::{AgentKind, CraftApp, PermissionMode, TaskKind, TaskState};
use craftcrew_testkit::{fake_craft_bin, make_fake_app_bundle};
use serde_json::{Value, json};

/// A task of `apps` whose agent "runs" (the queue leaves it alone); the daemon is up.
fn new_task(s: &Sandbox, apps: &[CraftApp]) -> String {
    let db = Db::open(s.home().join("craftcrew.db")).unwrap();
    db.with(|c| {
        let t = insert_task(
            c,
            &NewTask {
                batch_id: None,
                kind: TaskKind::Agent,
                mode: None,
                apps: apps.to_vec(),
                agent: Some(AgentKind::Claude),
                permission: PermissionMode::Standard,
                permission_source: Some("explicit".into()),
                prompt: "x".into(),
                workdir: None,
                parent_task_id: None,
            },
        )?;
        craftcrew_core::repo::set_task_state(c, &t.id, TaskState::Running)?;
        Ok(t.id)
    })
    .unwrap()
}

fn mcp(s: &Sandbox, task: &str) -> StdioClient {
    StdioClient::start(Path::new(BIN), ["mcp", "--task", task], &s.env(), Duration::from_secs(90)).unwrap()
}

fn text(r: &ToolResult) -> String {
    r.content.iter().filter_map(|c| c["text"].as_str()).collect::<Vec<_>>().join("\n")
}

/// The first folder of the sandbox's `PATH`: where its stand-in programs are.
fn bin_dir(s: &Sandbox) -> PathBuf {
    let path = s.env().into_iter().find(|(name, _)| name == "PATH").map(|(_, value)| value).unwrap();
    PathBuf::from(path.split(':').next().unwrap())
}

/// An app that says "still starting" for 3 s after its channel listens (FilmCraft does, with a
/// large project to load): the hub's first call waits for it, the command list is read, and no
/// call fails.
#[test]
fn a_slow_start_reads_the_commands_and_fails_no_first_call() {
    let (s, apps, _) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::FilmCraft, "0.20.1").unwrap();
    s.ok(&["daemon", "--stop"]);
    // The daemon, and so the app it starts, with a slow start.
    let started = s.command(&["daemon"]).env("FAKE_STARTING_MS", "3000").output().unwrap();
    assert!(started.status.success(), "{started:?}");
    let task = new_task(&s, &[CraftApp::FilmCraft]);
    let mut c = mcp(&s, &task);

    let began = Instant::now();
    let list = c.call_tool("app_commands", json!({"app": "filmcraft"})).unwrap();
    assert!(!list.is_error, "{}", text(&list));
    assert!(text(&list).contains("file.exportMedia"), "the list was read from the app: {}", text(&list));
    assert!(began.elapsed() >= Duration::from_millis(2500), "the start was waited for: {:?}", began.elapsed());
    let cut = c.call_tool("app_execute", json!({"app": "filmcraft", "command": "sequence.addEdit", "params": {"time": 1}})).unwrap();
    assert!(!cut.is_error, "{}", text(&cut));
    c.close();

    // The list is stored for the version, and nothing was given up on.
    let stored = s.ok(&["app", "filmcraft", "commands", "--json"]);
    assert!(stored.contains("sequence.addEdit"), "{stored}");
    let log = std::fs::read_to_string(s.home().join("logs/daemon.log")).unwrap_or_default();
    assert!(!log.contains("commands were not read") && !log.contains("still starting; send"), "{log}");
    // The app itself was told to run the command once.
    let ran = s.app_requests().iter().filter(|r| r["request"]["params"]["command"] == "sequence.addEdit").count();
    assert_eq!(ran, 1);
}

/// One hub call reads the process list once, also when it goes to the app's official tools
/// (that took four: the hub's look, the tool list, the CLI and its server).
#[test]
fn one_process_list_per_hub_call() {
    let (s, apps, _) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    let cli = s.home().join("bin/vectorcraft/0.9.0");
    std::fs::create_dir_all(&cli).unwrap();
    std::os::unix::fs::symlink(fake_craft_bin().unwrap(), cli.join("vectorcraft-cli")).unwrap();
    // `ps` that writes down each time it is asked, in front of the real one.
    let asked = s.home().join("ps-asked.log");
    let ps = bin_dir(&s).join("ps");
    std::fs::write(&ps, format!("#!/bin/sh\necho asked >> '{}'\nexec /bin/ps \"$@\"\n", asked.display())).unwrap();
    std::fs::set_permissions(&ps, std::fs::Permissions::from_mode(0o755)).unwrap();
    let count = || std::fs::read_to_string(&asked).map(|log| log.lines().count()).unwrap_or(0);

    s.ok(&["daemon"]);
    let task = new_task(&s, &[CraftApp::VectorCraft]);
    let mut c = mcp(&s, &task);
    // The first use starts the app and stores its official tools.
    assert!(!c.call_tool("app_inspect", json!({"app": "vectorcraft"})).unwrap().is_error);
    c.close();
    let mut c = mcp(&s, &task);
    assert!(c.list_tools().unwrap().iter().any(|t| t["name"] == "vectorcraft__ui_inspect"));
    assert!(count() > 0, "the stand-in `ps` is the one the daemon runs");

    // The stored command list is read without a look at the app.
    let calls: [(&str, Value, usize); 4] = [
        ("vectorcraft__ui_inspect", json!({}), 1),
        ("app_execute", json!({"app": "vectorcraft", "command": "file.new", "params": {}}), 1),
        ("app_tool", json!({"app": "vectorcraft", "tool": "command_list", "arguments": {}}), 1),
        ("app_commands", json!({"app": "vectorcraft"}), 0),
    ];
    for (tool, args, looks) in calls {
        // Past the moment a status is kept for: each call looks at the app anew.
        std::thread::sleep(Duration::from_millis(1700));
        let before = count();
        let r = c.call_tool(tool, args).unwrap();
        assert!(!r.is_error, "{tool}: {}", text(&r));
        assert_eq!(count() - before, looks, "{tool}");
    }
    // Calls one after another share a look.
    std::thread::sleep(Duration::from_millis(1700));
    let before = count();
    for _ in 0..3 {
        assert!(!c.call_tool("app_inspect", json!({"app": "vectorcraft"})).unwrap().is_error);
    }
    assert_eq!(count() - before, 1);
    // What CraftCrew does to the app is seen at once, not a moment later.
    s.ok(&["apps", "stop", "vectorcraft"]);
    let status = s.ok(&["apps", "status", "vectorcraft"]);
    assert!(status.contains("not running"), "{status}");
    c.close();
}
