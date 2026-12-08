//! An app agents use only headless (PdfCraft, AniCraft; `CraftApp::works_headless`): every task
//! works in a session of its official CLI (`fake-craft` installed as `pdfcraft-cli`, or as
//! `anicraft-cli` in the app's bundle) in the task folder; its window is never started or asked
//! for anything.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::time::Duration;

use common::sandbox_with_apps;
use craftcrew_core::db::Db;
use craftcrew_core::repo::{TaskFilter, list_tasks};
use craftcrew_ipc::Client;
use craftcrew_proto::{CraftApp, TaskState};
use craftcrew_testkit::{fake_craft_bin, make_fake_app_bundle};
use serde_json::Value;

/// What the fake agent does through the hub.
const CALLS: &str = r#"[
  {"tool": "apps_list", "arguments": {}},
  {"tool": "app_execute", "arguments": {"app": "pdfcraft", "command": "page.insert", "params": {"path": "$TASK_DIR/cover.pdf", "at": 0}}},
  {"tool": "app_inspect", "arguments": {"app": "pdfcraft"}}
]"#;

#[test]
fn pdfcraft_works_only_headless() {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::PdfCraft, "0.19.0").unwrap();
    let bin = s.home().join("bin/pdfcraft/0.19.0");
    std::fs::create_dir_all(&bin).unwrap();
    std::os::unix::fs::symlink(fake_craft_bin().unwrap(), bin.join("pdfcraft-cli")).unwrap();

    // Its window is never started with a channel.
    let out = s.craftcrew(&["apps", "start", "pdfcraft"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("PdfCraft works without its window"), "{out:?}");

    s.craftcrew(&["daemon", "--stop"]);
    let out = s.command(&["daemon"]).env("FAKE_MCP_CALLS", CALLS).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let _c = Client::connect(&s.socket()).unwrap().with_timeout(Duration::from_secs(60));
    s.ok(&["run", "Put the cover first.", "--apps", "pdfcraft"]);

    let db = Db::open(s.home().join("craftcrew.db")).unwrap();
    let tasks = db.with(|c| list_tasks(c, &TaskFilter::default())).unwrap();
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0].state, TaskState::Done, "{tasks:?}");
    assert!(!tasks[0].headless, "the task itself is an ordinary one; only the app is used headless");

    let (headless, window): (Vec<Value>, Vec<Value>) = s.app_requests().into_iter().partition(|e| e.get("headless").is_some());
    assert!(window.is_empty(), "the window was asked: {window:?}");
    assert!(headless.iter().any(|e| e["tool"] == "command_run" && e["arguments"]["id"] == "page.insert"), "{headless:?}");
    // The app was not started: nothing of it runs.
    let apps: Value = serde_json::from_str(&s.ok(&["apps", "--json"])).unwrap();
    let pdf = apps.as_array().unwrap().iter().find(|a| a["app"] == "pdfcraft").unwrap();
    assert_eq!(pdf["running"], false, "{pdf}");
}

/// A fake AniCraft with its CLI in the bundle (`AniCraft.app/Contents/MacOS/anicraft-cli`).
fn anicraft_bundle(dir: &std::path::Path, version: &str) {
    let bundle = make_fake_app_bundle(dir, CraftApp::AniCraft, version).unwrap();
    std::os::unix::fs::symlink(fake_craft_bin().unwrap(), bundle.join("Contents/MacOS/anicraft-cli")).unwrap();
}

/// What the fake agent does in AniCraft: draws, scripts an export, looks at a frame.
const ANICRAFT_CALLS: &str = r#"[
  {"tool": "apps_list", "arguments": {}},
  {"tool": "app_execute", "arguments": {"app": "anicraft", "command": "draw.rect", "params": {"x": 10, "y": 10, "w": 50, "h": 40}}},
  {"tool": "anicraft__anicraft_run_script", "arguments": {"steps": [
    {"command": "timeline.insert_keyframe", "params": {"frame": 12}},
    {"command": "file.export_gif", "params": {"path": "$TASK_DIR/intro.gif"}}]}},
  {"tool": "app_screenshot", "arguments": {"app": "anicraft"}},
  {"tool": "app_inspect", "arguments": {"app": "anicraft"}}
]"#;

/// AniCraft 0.2 (the installed one): listed with its CLI from the bundle, and a task's agent
/// draws, exports and renders a frame in a session of `anicraft-cli mcp`, without the window.
#[test]
fn anicraft_is_listed_and_a_task_draws_and_renders_a_frame() {
    let (s, dir, _) = sandbox_with_apps();
    anicraft_bundle(&dir, "0.2.1");

    // `craftcrew apps` lists it, with the CLI of the bundle (always the app's version).
    let listed = s.ok(&["apps"]);
    let line = listed.lines().find(|l| l.contains("AniCraft")).unwrap_or_else(|| panic!("no AniCraft in:\n{listed}"));
    assert!(line.contains("0.2.1"), "{line}");
    let apps: Vec<Value> = serde_json::from_str(&s.ok(&["apps", "--json"])).unwrap();
    assert_eq!(apps.len(), CraftApp::ALL.len());
    let ani = apps.iter().find(|a| a["app"] == "anicraft").unwrap();
    assert_eq!(
        (ani["installed"].as_bool(), ani["version"].as_str(), ani["cli_version"].as_str()),
        (Some(true), Some("0.2.1"), Some("0.2.1")),
        "{ani}"
    );
    assert_eq!((ani["cli_matches"].as_bool(), ani["running"].as_bool()), (Some(true), Some(false)), "{ani}");
    // Its window is never started.
    let out = s.craftcrew(&["apps", "start", "anicraft"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("AniCraft works without its window"), "{out:?}");
    // The command list comes from the CLI (`anicraft_commands`).
    let commands = s.ok(&["app", "anicraft", "commands", "--json"]);
    assert!(commands.contains("file.export_gif") && commands.contains("timeline.create_tween"), "{commands}");

    s.craftcrew(&["daemon", "--stop"]);
    let out = s.command(&["daemon"]).env("FAKE_MCP_CALLS", ANICRAFT_CALLS).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let _c = Client::connect(&s.socket()).unwrap().with_timeout(Duration::from_secs(60));
    s.ok(&["run", "A red square that slides in.", "--apps", "anicraft"]);

    let db = Db::open(s.home().join("craftcrew.db")).unwrap();
    let tasks = db.with(|c| list_tasks(c, &TaskFilter::default())).unwrap();
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0].state, TaskState::Done, "{tasks:?}");
    let task_dir = s.workspace().join("tasks").join(&tasks[0].id);

    let (headless, window): (Vec<Value>, Vec<Value>) = s.app_requests().into_iter().partition(|e| e.get("headless").is_some());
    assert!(window.is_empty(), "the window was asked: {window:?}");
    let ran = |tool: &str| headless.iter().filter(|e| e["headless"] == "anicraft" && e["tool"] == tool).cloned().collect::<Vec<Value>>();
    // The command went to the app's own tool, with the id in its own key.
    let runs = ran("anicraft_run");
    assert!(runs.iter().any(|e| e["arguments"]["command"] == "draw.rect" && e["arguments"]["params"]["w"] == 50), "{headless:?}");
    assert_eq!(ran("anicraft_run_script").len(), 1, "{headless:?}");
    // The exported animation and the rendered frame are in the task folder.
    assert!(std::fs::metadata(task_dir.join("intro.gif")).is_ok_and(|m| m.len() > 0), "{task_dir:?}");
    assert_eq!(ran("anicraft_render").len(), 1, "{headless:?}");
    let shots: Vec<_> = std::fs::read_dir(task_dir.join("screenshots")).unwrap().flatten().map(|e| e.path()).collect();
    let frame = shots.iter().find(|p| p.to_string_lossy().contains("anicraft")).unwrap_or_else(|| panic!("{shots:?}"));
    let png = std::fs::read(frame).unwrap();
    assert_eq!(craftcrew_craft::control::png_size(&png), Some((275, 200)), "the stage at the tool's 50 %");
    assert_eq!(ran("anicraft_document").len(), 1, "app_inspect is the app's document tool: {headless:?}");
    // 0.2 has no roots: the session started as `anicraft-cli mcp`, in the task folder, with no plug-ins.
    let log = std::fs::read_to_string(s.home().join("logs/daemon.log")).unwrap_or_default();
    let started = log.lines().find(|l| l.contains("headless AniCraft")).unwrap_or_else(|| panic!("{log}"));
    assert!(started.trim_end().ends_with("anicraft-cli mcp") && started.contains("AniCraft.app/Contents/MacOS/anicraft-cli"), "{started}");
}

/// AniCraft 0.3 (the current release) does not start `mcp` without the two roots; through the
/// hub its tools answer, a frame comes back as a picture, and its own `confirm: true` is the risk.
#[test]
fn anicraft_s_tools_through_the_hub() {
    use craftcrew_mcp::StdioClient;
    let (s, dir, _) = sandbox_with_apps();
    anicraft_bundle(&dir, "0.3.0");
    s.ok(&["daemon"]);
    let db = Db::open(s.home().join("craftcrew.db")).unwrap();
    let task = db
        .with(|c| {
            let t = craftcrew_core::repo::insert_task(
                c,
                &craftcrew_core::repo::NewTask {
                    batch_id: None,
                    kind: craftcrew_proto::TaskKind::Agent,
                    mode: None,
                    apps: vec![CraftApp::AniCraft],
                    agent: Some(craftcrew_proto::AgentKind::Codex),
                    // Auto: a risky call is refused at once, with no one to ask.
                    permission: craftcrew_proto::PermissionMode::Auto,
                    permission_source: Some("explicit".into()),
                    prompt: "x".into(),
                    workdir: None,
                    parent_task_id: None,
                },
            )?;
            craftcrew_core::repo::set_task_state(c, &t.id, TaskState::Running)?;
            Ok(t.id)
        })
        .unwrap();
    let mut c = StdioClient::start(std::path::Path::new(common::BIN), ["mcp", "--task", &task], &s.env(), Duration::from_secs(60)).unwrap();
    let text = |r: &craftcrew_mcp::ToolResult| r.content.iter().filter_map(|c| c["text"].as_str()).collect::<Vec<_>>().join("\n");
    let names: Vec<String> = c.list_tools().unwrap().iter().filter_map(|t| t["name"].as_str().map(str::to_owned)).collect();
    for tool in ["anicraft_commands", "anicraft_run", "anicraft_run_script", "anicraft_document", "anicraft_render"] {
        assert!(names.contains(&format!("anicraft__{tool}")), "{tool}: {names:?}");
    }
    let listed: Value = serde_json::from_str(&text(&c.call_tool("apps_list", serde_json::json!({})).unwrap())).unwrap();
    assert_eq!((listed["apps"][0]["app"].as_str(), listed["apps"][0]["headless"].as_bool()), (Some("anicraft"), Some(true)), "{listed}");
    let info: Value = serde_json::from_str(&text(&c.call_tool("workspace_info", serde_json::json!({})).unwrap())).unwrap();
    let folder = info["task_folder"].as_str().unwrap().to_owned();

    // The command list, by words.
    let found = text(&c.call_tool("app_commands", serde_json::json!({"app": "anicraft", "filter": "export"})).unwrap());
    assert!(found.contains("file.export_gif") && !found.contains("draw.rect"), "{found}");
    // A command, then an export into the task folder.
    let drawn =
        c.call_tool("anicraft__anicraft_run", serde_json::json!({"command": "draw.rect", "params": {"x": 10, "y": 10, "w": 50, "h": 40}})).unwrap();
    assert!(!drawn.is_error, "{}", text(&drawn));
    let gif = format!("{folder}/intro.gif");
    let export = |c: &mut StdioClient, params: Value| {
        c.call_tool("app_execute", serde_json::json!({"app": "anicraft", "command": "file.export_gif", "params": params}))
    };
    let first = export(&mut c, serde_json::json!({"path": gif})).unwrap();
    assert!(!first.is_error && std::path::Path::new(&gif).is_file(), "{}", text(&first));
    // Again: the app itself refuses to replace the file…
    let again = export(&mut c, serde_json::json!({"path": gif})).map_or_else(|e| e.to_string(), |r| text(&r));
    assert!(again.contains("already exists") && again.contains("confirm"), "{again}");
    // …and `confirm: true` is the risk: not passed on in Auto.
    let before = s.app_requests().len();
    let confirmed = export(&mut c, serde_json::json!({"path": gif, "confirm": true})).map_or_else(|e| e.to_string(), |r| text(&r));
    assert!(confirmed.contains("Auto") && confirmed.contains("file.export_gif"), "{confirmed}");
    assert_eq!(s.app_requests().len(), before, "nothing reached the CLI");
    // A new file outside the workspace is no risk by CraftCrew's rules; the app's own write
    // root (the task folder) refuses it.
    std::fs::create_dir_all(s.tmp.path().join("elsewhere")).unwrap();
    let outside = s.tmp.path().join("elsewhere/x.gif").display().to_string();
    let refused = export(&mut c, serde_json::json!({"path": outside})).map_or_else(|e| e.to_string(), |r| text(&r));
    assert!(refused.contains("outside the automation write root"), "{refused}");
    assert!(!std::path::Path::new(&outside).exists());

    // A frame as a picture, at the scale asked for.
    let frame = c.call_tool("anicraft__anicraft_render", serde_json::json!({"frame": 3, "scale": 0.25})).unwrap();
    let image = frame.content.iter().find(|c| c["type"] == "image").unwrap_or_else(|| panic!("{:?}", frame.content));
    assert_eq!(image["mimeType"], "image/png");
    let png = craftcrew_craft::control::base64_decode(image["data"].as_str().unwrap()).unwrap();
    assert_eq!(craftcrew_craft::control::png_size(&png), Some((138, 100)));
    assert!(text(&frame).contains("Frame 3"), "{}", text(&frame));
    let past = c.call_tool("anicraft__anicraft_render", serde_json::json!({"frame": 99})).map_or_else(|e| e.to_string(), |r| text(&r));
    assert!(past.contains("past the end"), "{past}");
    // No transfers without an agent: there is no window to send to.
    let transfer = c
        .call_tool("transfer", serde_json::json!({"from_file": gif, "to_app": "anicraft", "as": "place"}))
        .map_or_else(|e| e.to_string(), |r| text(&r));
    assert!(transfer.contains("AniCraft works without its window"), "{transfer}");
    c.close();

    // The session got the two roots (the fake 0.3 does not start without them): reads in the
    // whole workspace, writes in the task folder.
    let log = std::fs::read_to_string(s.home().join("logs/daemon.log")).unwrap_or_default();
    let started = log.lines().find(|l| l.contains("headless AniCraft")).unwrap_or_else(|| panic!("{log}"));
    assert!(
        started.contains("mcp --automation-read-root ") && started.trim_end().ends_with(&format!("--automation-write-root {folder}")),
        "{started}"
    );
    let (_, window): (Vec<Value>, Vec<Value>) = s.app_requests().into_iter().partition(|e| e.get("headless").is_some());
    assert!(window.is_empty(), "the window was asked: {window:?}");
}
