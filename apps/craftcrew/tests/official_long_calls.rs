//! A long call to an app's official server, through the daemon: cancelling the task gives the
//! call up and stops the server with what it started. The server is `fake-craft` installed as
//! `pdfcraft-cli` (a headless session), with its test tools listed.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::path::Path;
use std::time::{Duration, Instant};

use common::{BIN, Sandbox, sandbox_with_apps};
use craftcrew_core::db::Db;
use craftcrew_core::repo::{NewTask, insert_task};
use craftcrew_mcp::{StdioClient, ToolResult};
use craftcrew_proto::{AgentKind, CraftApp, PermissionMode, TaskKind};
use craftcrew_testkit::{fake_craft_bin, make_fake_app_bundle};
use serde_json::json;

/// A task of PdfCraft whose agent "runs" (the queue leaves it alone).
fn new_task(s: &Sandbox) -> String {
    let db = Db::open(s.home().join("craftcrew.db")).unwrap();
    db.with(|c| {
        let t = insert_task(
            c,
            &NewTask {
                batch_id: None,
                kind: TaskKind::Agent,
                mode: None,
                apps: vec![CraftApp::PdfCraft],
                agent: Some(AgentKind::Codex),
                permission: PermissionMode::Standard,
                permission_source: Some("explicit".into()),
                prompt: "x".into(),
                workdir: None,
                parent_task_id: None,
            },
        )?;
        craftcrew_core::repo::set_task_state(c, &t.id, craftcrew_proto::TaskState::Running)?;
        Ok(t.id)
    })
    .unwrap()
}

fn text(r: &ToolResult) -> String {
    r.content.iter().filter_map(|c| c["text"].as_str()).collect::<Vec<_>>().join("\n")
}

/// Whether the process `pid` runs (a zombie waiting to be reaped does not count).
fn runs(pid: u32) -> bool {
    let out = std::process::Command::new("ps").args(["-o", "stat=", "-p", &pid.to_string()]).output().unwrap();
    let stat = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    !stat.is_empty() && !stat.starts_with('Z')
}

fn gone_within(pid: u32, time: Duration) -> bool {
    let until = Instant::now() + time;
    while runs(pid) {
        if Instant::now() > until {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    true
}

#[test]
fn cancelling_a_task_stops_its_long_official_call_with_the_server_and_its_child() {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::PdfCraft, "0.19.0").unwrap();
    let bin = s.home().join("bin/pdfcraft/0.19.0");
    std::fs::create_dir_all(&bin).unwrap();
    std::os::unix::fs::symlink(fake_craft_bin().unwrap(), bin.join("pdfcraft-cli")).unwrap();
    s.craftcrew(&["daemon", "--stop"]);
    let out = s.command(&["daemon"]).env("FAKE_CRAFT_TEST_TOOLS", "1").output().unwrap();
    assert!(out.status.success(), "{out:?}");

    let task = new_task(&s);
    let mut hub = StdioClient::start(Path::new(BIN), ["mcp", "--task", task.as_str()], &s.env(), Duration::from_secs(120)).unwrap();
    // A short call first: the session works, and a call that ends is not disturbed.
    let waited = hub.call_tool("pdfcraft__test_wait", json!({"ms": 50})).unwrap();
    assert!(!waited.is_error, "{}", text(&waited));

    let pid_file = s.home().join("pids");
    let started = Instant::now();
    let (result, child, server) = std::thread::scope(|scope| {
        let call = scope.spawn(|| hub.call_tool("pdfcraft__test_spawn", json!({"seconds": 300, "pid_file": pid_file})));
        // Once the server's child runs, the user cancels the task.
        let until = Instant::now() + Duration::from_secs(30);
        let (child, server) = loop {
            if let Ok(pids) = std::fs::read_to_string(&pid_file)
                && let Some((child, server)) = pids.split_once(' ')
                && let (Ok(child), Ok(server)) = (child.parse::<u32>(), server.trim().parse::<u32>())
            {
                break (child, server);
            }
            assert!(Instant::now() < until, "the server never started its child");
            std::thread::sleep(Duration::from_millis(20));
        };
        assert!(runs(child) && runs(server));
        s.ok(&["cancel", &task]);
        (call.join().unwrap(), child, server)
    });
    // The call ends soon after the cancel, not five minutes later, and says why.
    assert!(started.elapsed() < Duration::from_secs(60), "{:?}", started.elapsed());
    let said = match result {
        Ok(r) => {
            assert!(r.is_error, "{}", text(&r));
            text(&r)
        }
        Err(e) => e.to_string(),
    };
    assert!(said.contains("cancelled"), "{said}");
    assert!(gone_within(server, Duration::from_secs(10)), "pdfcraft-cli still runs");
    assert!(gone_within(child, Duration::from_secs(10)), "its child still runs");
}
