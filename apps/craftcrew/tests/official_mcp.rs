//! The hub forwarding an app's official MCP server (`<app>-cli mcp`); the CLI here is
//! `fake-craft` installed as `<app>-cli`.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::path::Path;
use std::process::Command;
use std::time::Duration;

use common::{BIN, Sandbox, sandbox_with_apps};
use craftcrew_core::db::Db;
use craftcrew_core::repo::{NewTask, get_capabilities, insert_task, list_approvals, list_events};
use craftcrew_mcp::{StdioClient, ToolResult};
use craftcrew_proto::{AgentKind, CraftApp, PermissionMode, TaskKind};
use craftcrew_testkit::{fake_craft_bin, make_fake_app_bundle};
use serde_json::{Value, json};

fn new_task(s: &Sandbox, apps: &[CraftApp]) -> String {
    // The daemon first: one starting later would take the running task for an interrupted one.
    s.ok(&["daemon"]);
    let db = Db::open(s.home().join("craftcrew.db")).unwrap();
    db.with(|c| {
        let t = insert_task(
            c,
            &NewTask {
                batch_id: None,
                kind: TaskKind::Agent,
                mode: None,
                apps: apps.to_vec(),
                agent: Some(AgentKind::Codex),
                permission: PermissionMode::Standard,
                permission_source: Some("explicit".into()),
                prompt: "x".into(),
                workdir: None,
                parent_task_id: None,
            },
        )?;
        // Its agent "runs": the queue leaves it alone.
        craftcrew_core::repo::set_task_state(c, &t.id, craftcrew_proto::TaskState::Running)?;
        Ok(t.id)
    })
    .unwrap()
}

/// `fake-craft` as `~/.craftcrew/bin/<app>/<version>/<app>-cli`.
fn install_cli(s: &Sandbox, app: CraftApp, version: &str) {
    let dir = s.home().join("bin").join(app.as_str()).join(version);
    std::fs::create_dir_all(&dir).unwrap();
    std::os::unix::fs::symlink(fake_craft_bin().unwrap(), dir.join(format!("{app}-cli"))).unwrap();
}

fn mcp(s: &Sandbox, task: &str) -> StdioClient {
    StdioClient::start(Path::new(BIN), ["mcp", "--task", task], &s.env(), Duration::from_secs(60)).unwrap()
}

fn text(r: &ToolResult) -> String {
    r.content.iter().filter_map(|c| c["text"].as_str()).collect::<Vec<_>>().join("\n")
}

fn names(tools: &[Value]) -> Vec<String> {
    tools.iter().filter_map(|t| t["name"].as_str().map(str::to_owned)).collect()
}

/// Running `<app>-cli mcp` processes of this sandbox.
fn cli_pids(s: &Sandbox, app: CraftApp) -> Vec<u32> {
    let ps = Command::new("ps").args(["-axww", "-o", "pid=,command="]).output().unwrap();
    let bin = s.home().join("bin").join(app.as_str()).display().to_string();
    String::from_utf8_lossy(&ps.stdout)
        .lines()
        .filter(|l| l.contains(&bin) && l.contains(" mcp "))
        .filter_map(|l| l.split_whitespace().next()?.parse().ok())
        .collect()
}

#[test]
fn vectorcraft_cli_tools_through_the_hub() {
    let (s, apps, _) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    install_cli(&s, CraftApp::VectorCraft, "0.9.0");
    s.ok(&["daemon", "--stop"]);
    let task = new_task(&s, &[CraftApp::VectorCraft]);
    let mut c = mcp(&s, &task);

    // Listing the tools starts no app: without the app running (and nothing stored for its
    // version) there are only CraftCrew's own.
    let before = names(&c.list_tools().unwrap());
    assert!(!before.iter().any(|n| n.starts_with("vectorcraft__")), "{before:?}");
    assert!(s.ok(&["apps", "status", "vectorcraft"]).contains("not running"));
    // The first use starts it, and its official tools are stored for the next tasks.
    assert!(!c.call_tool("app_inspect", json!({"app": "vectorcraft"})).unwrap().is_error);
    c.close();
    let mut c = mcp(&s, &task);

    let tools = c.list_tools().unwrap();
    let all = names(&tools);
    for name in ["vectorcraft__command_list", "vectorcraft__command_run", "vectorcraft__ui_inspect", "vectorcraft__ui_screenshot"] {
        assert!(all.iter().any(|n| n == name), "{name} not in {all:?}");
    }
    assert!(all.iter().any(|n| n == "app_execute"), "CraftCrew's own tools stay");
    let inspect = tools.iter().find(|t| t["name"] == "vectorcraft__ui_inspect").unwrap();
    assert!(inspect["description"].as_str().unwrap().starts_with("[VectorCraft, official vectorcraft-cli] "));
    assert!(inspect.get("craftcrew").is_none());

    // Classified and stored with the version's commands.
    let db = Db::open(s.home().join("craftcrew.db")).unwrap();
    let stored = db.with(|c| get_capabilities(c, CraftApp::VectorCraft, "0.9.0")).unwrap().unwrap().tools.unwrap();
    let kinds: Vec<(String, String)> =
        stored.as_array().unwrap().iter().map(|t| (t["name"].as_str().unwrap().into(), t["craftcrew"]["kind"].as_str().unwrap().into())).collect();
    assert!(kinds.contains(&("command_list".into(), "read".into())), "{kinds:?}");
    assert!(kinds.contains(&("ui_inspect".into(), "read".into())), "{kinds:?}");
    assert!(kinds.contains(&("command_run".into(), "modify".into())), "destructiveHint alone is a change: {kinds:?}");

    let listed: Value = serde_json::from_str(&text(&c.call_tool("apps_list", json!({})).unwrap())).unwrap();
    assert!(listed["apps"][0]["official_mcp"].as_str().unwrap().contains("tools as vectorcraft__<tool>"), "{listed}");

    let r = c.call_tool("vectorcraft__ui_inspect", json!({})).unwrap();
    assert!(!r.is_error, "{}", text(&r));
    let r = c.call_tool("vectorcraft__command_run", json!({"id": "file.new"})).unwrap();
    assert!(!r.is_error, "{}", text(&r));
    // command_run is decided as the command it runs: closing without saving asks first.
    s.ok(&["config", "set", "approval_timeout_s", "1"]);
    let r = c.call_tool("vectorcraft__command_run", json!({"id": "file.close"})).unwrap();
    assert!(r.is_error && text(&r).contains("needs the user's approval"), "{}", text(&r));
    let r = c.call_tool("vectorcraft__nope", json!({})).unwrap();
    assert!(r.is_error && text(&r).contains("has no tool `nope`"), "{}", text(&r));

    // The server crashed: the next call starts it again.
    let pids = cli_pids(&s, CraftApp::VectorCraft);
    assert_eq!(pids.len(), 1, "{pids:?}");
    Command::new("kill").args(["-9", &pids[0].to_string()]).status().unwrap();
    std::thread::sleep(Duration::from_millis(200));
    let r = c.call_tool("vectorcraft__ui_inspect", json!({})).unwrap();
    assert!(!r.is_error, "{}", text(&r));
    let again = cli_pids(&s, CraftApp::VectorCraft);
    assert_eq!(again.len(), 1);
    assert_ne!(again, pids);

    // A second task of the app shares the same server.
    let other = new_task(&s, &[CraftApp::VectorCraft]);
    let mut c2 = mcp(&s, &other);
    assert!(!c2.call_tool("vectorcraft__command_list", json!({})).unwrap().is_error);
    assert_eq!(cli_pids(&s, CraftApp::VectorCraft), again);
    c2.close();
    c.close();

    // What reached the app, and what was recorded.
    let executed: Vec<String> = s
        .app_requests()
        .iter()
        .filter(|r| r["request"]["method"] == "engine.execute")
        .filter_map(|r| r["request"]["params"]["command"].as_str().map(str::to_owned))
        .collect();
    assert_eq!(executed, ["file.new"], "file.close was not run");
    let events = db.with(|c| list_events(c, &task, 0, None)).unwrap();
    assert!(events.iter().any(|e| e.payload["type"] == "tool_call" && e.payload["name"] == "vectorcraft__ui_inspect"));
    let approvals = db.with(|c| list_approvals(c, &task)).unwrap();
    assert_eq!(approvals.len(), 1);
    assert_eq!(approvals[0].params, json!({"command": "file.close", "params": {}}));
}

#[test]
fn photocraft_cli_through_the_bridge_with_the_token() {
    let (s, apps, _) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::PhotoCraft, "0.7.0").unwrap();
    install_cli(&s, CraftApp::PhotoCraft, "0.7.0");
    let task = new_task(&s, &[CraftApp::PhotoCraft]);
    // Already running: its official tools are asked of it.
    s.ok(&["apps", "start", "photocraft"]);
    let mut c = mcp(&s, &task);
    let all = names(&c.list_tools().unwrap());
    assert!(all.iter().any(|n| n == "photocraft__ui_inspect"), "{all:?}");
    let r = c.call_tool("photocraft__ui_inspect", json!({})).unwrap();
    assert!(!r.is_error, "{}", text(&r));
    c.close();
    let pids = cli_pids(&s, CraftApp::PhotoCraft);
    let ps = Command::new("ps").args(["-o", "command=", "-p", &pids[0].to_string()]).output().unwrap();
    let command = String::from_utf8_lossy(&ps.stdout).into_owned();
    assert!(command.contains(" mcp --bridge 127.0.0.1:") && command.contains("--control-token-file"), "{command}");
}

#[test]
fn filmcraft_cli_through_the_bridge_with_the_token_in_its_environment() {
    let (s, apps, _) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::FilmCraft, "0.15.0").unwrap();
    install_cli(&s, CraftApp::FilmCraft, "0.15.0");
    let task = new_task(&s, &[CraftApp::FilmCraft]);
    s.ok(&["apps", "start", "filmcraft"]);
    let mut c = mcp(&s, &task);
    let all = names(&c.list_tools().unwrap());
    assert!(all.iter().any(|n| n == "filmcraft__ui_inspect"), "{all:?}");
    // The hub's own channel and the bridge both get through the app's token check.
    let r = c.call_tool("app_execute", json!({"app": "filmcraft", "command": "sequence.addEdit", "params": {}})).unwrap();
    assert!(!r.is_error, "{}", text(&r));
    let r = c.call_tool("filmcraft__ui_inspect", json!({})).unwrap();
    assert!(!r.is_error, "{}", text(&r));
    c.close();
    let pids = cli_pids(&s, CraftApp::FilmCraft);
    let ps = Command::new("ps").args(["-o", "command=", "-p", &pids[0].to_string()]).output().unwrap();
    let command = String::from_utf8_lossy(&ps.stdout).into_owned();
    let token = std::fs::read_to_string(s.home().join("tokens/filmcraft.token")).unwrap().trim().to_owned();
    assert!(command.contains(" mcp --bridge 127.0.0.1:") && !command.contains("token") && !command.contains(&token), "{command}");
}

#[test]
fn a_cli_from_another_release_is_not_used() {
    let (s, apps, _) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    install_cli(&s, CraftApp::VectorCraft, "0.8.0");
    let task = new_task(&s, &[CraftApp::VectorCraft]);
    let mut c = mcp(&s, &task);
    let all = names(&c.list_tools().unwrap());
    assert!(!all.iter().any(|n| n.starts_with("vectorcraft__")), "{all:?}");
    let listed: Value = serde_json::from_str(&text(&c.call_tool("apps_list", json!({})).unwrap())).unwrap();
    let note = listed["apps"][0]["official_mcp"].as_str().unwrap().to_owned();
    assert!(
        note.contains("not used: vectorcraft-cli 0.8.0 is not from the release of VectorCraft 0.9.0")
            && note.contains("craftcrew install-cli vectorcraft"),
        "{note}"
    );
    let r = c.call_tool("vectorcraft__ui_inspect", json!({})).unwrap();
    assert!(r.is_error && text(&r).contains("craftcrew install-cli vectorcraft"), "{}", text(&r));
    c.close();
    assert!(cli_pids(&s, CraftApp::VectorCraft).is_empty(), "never started");
    let log = std::fs::read_to_string(s.home().join("logs/daemon.log")).unwrap_or_default();
    assert!(log.contains("vectorcraft-cli 0.8.0 is not from the app's release 0.9.0"), "{log}");
}
