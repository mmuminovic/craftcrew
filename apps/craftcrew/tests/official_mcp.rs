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

/// A server as large as LightCraft's (400 tools, a quarter of a megabyte): the tool list stays
/// small, and every tool is still reached, through the permission check.
#[test]
fn a_large_official_server_costs_a_short_tool_list() {
    let (s, apps, _) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::LightCraft, "0.12.0").unwrap();
    install_cli(&s, CraftApp::LightCraft, "0.12.0");
    s.ok(&["daemon", "--stop"]);
    // The daemon, and so the `lightcraft-cli mcp` it starts, with 400 tools.
    let started = s.command(&["daemon"]).env("FAKE_MCP_TOOLS", "400").output().unwrap();
    assert!(started.status.success(), "{started:?}");
    s.ok(&["config", "set", "approval_timeout_s", "1"]);
    let task = new_task(&s, &[CraftApp::LightCraft]);
    s.ok(&["apps", "start", "lightcraft"]);
    let mut c = mcp(&s, &task);

    let tools = c.list_tools().unwrap();
    let db = Db::open(s.home().join("craftcrew.db")).unwrap();
    let stored = db.with(|c| get_capabilities(c, CraftApp::LightCraft, "0.12.0")).unwrap().unwrap().tools.unwrap();
    assert_eq!(stored.as_array().unwrap().len(), 400, "every tool is known");
    assert!(stored.to_string().len() > 200_000, "{}", stored.to_string().len());
    let size = serde_json::to_string(&tools).unwrap().len();
    assert!(size < 40_000, "the tool list an agent gets: {size} bytes");
    let all = names(&tools);
    let official: Vec<&String> = all.iter().filter(|n| n.starts_with("lightcraft__")).collect();
    assert!((8..=12).contains(&official.len()), "{official:?}");
    assert!(official.iter().any(|n| *n == "lightcraft__doc_inspect") && !official.iter().any(|n| n.contains("__cmd_")), "{official:?}");
    assert!(all.iter().any(|n| n == "app_tools") && all.iter().any(|n| n == "app_tool"));
    // The same through IPC, with the instructions.
    let listed = json(&text(&c.call_tool("apps_list", json!({})).unwrap()));
    assert!(listed["apps"][0]["official_mcp"].as_str().unwrap().starts_with("400 tools as lightcraft__<tool>"), "{listed}");

    // All of them by name, and the ones asked for with their arguments.
    let every = json(&text(&c.call_tool("app_tools", json!({"app": "lightcraft"})).unwrap()));
    assert_eq!(every["total"], 400);
    assert_eq!(every["listed"].as_array().unwrap().len(), official.len());
    assert!(every["command_tools"].as_str().unwrap().contains("more are single commands under a tool's name"), "{every}");
    let found = json(&text(&c.call_tool("app_tools", json!({"app": "lightcraft", "filter": "crop"})).unwrap()));
    assert_eq!((found["tools"][0]["name"].as_str(), found["tools"][0]["kind"].as_str()), (Some("crop"), Some("modify")));
    assert_eq!(found["tools"][0]["arguments"]["type"], "object");

    // A tool that is not in the list is called by name.
    let r = c.call_tool("app_tool", json!({"app": "lightcraft", "tool": "cmd_fake_7", "arguments": {"n": 1}})).unwrap();
    assert!(!r.is_error, "{}", text(&r));
    assert_eq!(json(&text(&r)), json!({"tool": "cmd_fake_7", "arguments": {"n": 1}}));
    // A command under a tool's name is decided as the command: importing by moving deletes the
    // sources, so it asks (and nobody answers); rating a photo is a plain change.
    let r =
        c.call_tool("app_tool", json!({"app": "lightcraft", "tool": "cmd_library_import", "arguments": {"paths": ["/p"], "mode": "move"}})).unwrap();
    assert!(r.is_error && text(&r).contains("needs the user's approval"), "{}", text(&r));
    let r = c.call_tool("app_tool", json!({"app": "lightcraft", "tool": "cmd_photo_rate", "arguments": {"rating": 5}})).unwrap();
    assert!(!r.is_error, "{}", text(&r));
    // The save-like tool asks too, by what it is, when it would write over a file outside the workspace.
    let existing = s.home().join("out.jpg");
    std::fs::write(&existing, b"x").unwrap();
    let r = c.call_tool("app_tool", json!({"app": "lightcraft", "tool": "export", "arguments": {"path": existing}})).unwrap();
    assert!(r.is_error && text(&r).contains("needs the user's approval"), "{}", text(&r));
    let r = c.call_tool("lightcraft__export", json!({"path": s.workspace().join("new.jpg")})).unwrap();
    assert!(!r.is_error, "a new file in the workspace is a plain change: {}", text(&r));
    c.close();

    let executed: Vec<Value> =
        s.app_requests().iter().filter(|r| r["request"]["method"] == "engine.execute").map(|r| r["request"]["params"].clone()).collect();
    assert_eq!(executed, [json!({"command": "photo.rate", "params": {"rating": 5}})], "the import was not run");
    let approvals = db.with(|c| list_approvals(c, &task)).unwrap();
    assert_eq!(approvals.iter().map(|a| a.action.as_str()).collect::<Vec<_>>(), ["library.import", "export"]);
    let events = db.with(|c| list_events(c, &task, 0, None)).unwrap();
    assert!(events.iter().any(|e| e.payload["type"] == "tool_call" && e.payload["name"] == "app_tool"));
}

fn json(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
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

/// PhotoCraft's official tools that work only headless (`doc_place` and the like send a `file.*`
/// command the desktop refuses) are not offered to a task that works in the window, and neither
/// are the arguments of `doc_save` that do; a headless task gets them all.
#[test]
fn tools_that_work_only_headless_are_not_offered_with_the_window() {
    let (s, apps, _) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::PhotoCraft, "0.7.0").unwrap();
    install_cli(&s, CraftApp::PhotoCraft, "0.7.0");
    let task = new_task(&s, &[CraftApp::PhotoCraft]);
    s.ok(&["apps", "start", "photocraft"]);
    let only_headless = ["doc_place", "doc_select", "doc_close", "doc_export_layers", "doc_replace_smart_object"];
    let mut c = mcp(&s, &task);
    let listed = c.list_tools().unwrap();
    let all = names(&listed);
    for tool in only_headless {
        assert!(!all.contains(&format!("photocraft__{tool}")), "{tool}: {all:?}");
    }
    assert!(all.iter().any(|n| n == "photocraft__ui_inspect") && all.iter().any(|n| n == "photocraft__doc_save"), "{all:?}");
    let save = listed.iter().find(|t| t["name"] == "photocraft__doc_save").unwrap();
    assert_eq!(save["inputSchema"]["properties"].as_object().unwrap().keys().collect::<Vec<_>>(), ["path"], "{save}");
    // `app_tools` names every tool the task may call: not these either.
    let index = text(&c.call_tool("app_tools", json!({"app": "photocraft"})).unwrap());
    assert!(index.contains("doc_save") && !only_headless.iter().any(|t| index.contains(t)), "{index}");
    // Called anyway (a habit from a headless task): nothing is sent, and it says what works.
    for name in ["photocraft__doc_place", "app_tool"] {
        let args = if name == "app_tool" {
            json!({"app": "photocraft", "tool": "doc_place", "arguments": {"path": "/x.png"}})
        } else {
            json!({"path": "/x.png"})
        };
        let refused = match c.call_tool(name, args) {
            Ok(r) => {
                assert!(r.is_error, "{name}: {}", text(&r));
                text(&r)
            }
            Err(e) => e.to_string(),
        };
        assert!(refused.contains("works only in a headless task") && refused.contains("`transfer` with `from_file`"), "{name}: {refused}");
    }
    c.close();
    // What the server offers is stored whole; only the window's list leaves them out.
    let stored = Db::open(s.home().join("craftcrew.db"))
        .unwrap()
        .with(|c| craftcrew_core::repo::get_capabilities(c, CraftApp::PhotoCraft, "0.7.0"))
        .unwrap()
        .unwrap();
    let stored: Vec<String> = stored.tools.unwrap().as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap().to_owned()).collect();
    assert!(stored.iter().any(|n| n == "doc_place"), "{stored:?}");

    // A headless task works in a session of its own: there they are.
    let headless = new_task(&s, &[CraftApp::PhotoCraft]);
    Db::open(s.home().join("craftcrew.db")).unwrap().with(|c| craftcrew_core::repo::set_task_headless(c, &headless, true)).unwrap();
    let mut c = mcp(&s, &headless);
    let all = names(&c.list_tools().unwrap());
    let index = text(&c.call_tool("app_tools", json!({"app": "photocraft"})).unwrap());
    assert!(all.iter().any(|n| n == "photocraft__doc_place") || index.contains("doc_place"), "{all:?}\n{index}");
    c.close();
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
