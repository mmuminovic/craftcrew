//! The CraftCrew MCP hub end to end: an MCP client over stdio talks to `craftcrew mcp --task <id>`,
//! which goes through the daemon to fake ArtCraft apps.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use common::{BIN, Sandbox, sandbox_with_apps};
use craftcrew_core::db::Db;
use craftcrew_core::repo::{NewTask, insert_task, list_approvals, list_events};
use craftcrew_mcp::{StdioClient, ToolResult};
use craftcrew_proto::{AgentKind, CraftApp, PermissionMode, TaskKind};
use craftcrew_testkit::make_fake_app_bundle;
use serde_json::{Value, json};

fn new_task(s: &Sandbox, apps: &[CraftApp], permission: PermissionMode) -> String {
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
                agent: Some(AgentKind::Claude),
                permission,
                permission_source: Some("explicit".into()),
                prompt: "Draw a logo".into(),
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

fn mcp(s: &Sandbox, task: &str) -> StdioClient {
    StdioClient::start(Path::new(BIN), ["mcp", "--task", task], &s.env(), Duration::from_secs(60)).unwrap()
}

fn text(r: &ToolResult) -> String {
    r.content.iter().filter_map(|c| c["text"].as_str()).collect::<Vec<_>>().join("\n")
}

fn json_of(r: &ToolResult) -> Value {
    assert!(!r.is_error, "{}", text(r));
    serde_json::from_str(&text(r)).unwrap()
}

fn task_dir(s: &Sandbox, task: &str) -> PathBuf {
    s.workspace().join("tasks").join(task)
}

fn events(s: &Sandbox, task: &str) -> Vec<Value> {
    let db = Db::open(s.home().join("craftcrew.db")).unwrap();
    db.with(|c| list_events(c, task, 0, None)).unwrap().into_iter().map(|e| e.payload).collect()
}

#[test]
fn every_tool_against_a_fake_app() {
    let (s, apps, _) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    make_fake_app_bundle(&apps, CraftApp::PhotoCraft, "0.7.0").unwrap();
    s.ok(&["daemon", "--stop"]); // the next start gets FAKE_CRAFT_LOG
    let task = new_task(&s, &[CraftApp::VectorCraft], PermissionMode::Standard);
    let mut c = mcp(&s, &task);

    assert_eq!(c.server["serverInfo"]["name"], "craftcrew");
    assert!(c.server["instructions"].as_str().unwrap().contains("app_commands"));
    let tools = c.list_tools().unwrap();
    let names: Vec<&str> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(
        names,
        [
            "apps_list",
            "app_commands",
            "app_execute",
            "app_call",
            "app_tools",
            "app_tool",
            "app_wait",
            "app_inspect",
            "app_screenshot",
            "app_ui",
            "workspace_info",
            "render_html",
            "generate_image",
            "narrate",
            "narration_voices",
            "captions_merge",
            "transcribe",
            "fetch_file",
            "image_info",
            "images_batch",
            "transfer",
            "media_tools",
            "media_run",
            "media_job"
        ]
    );
    // fetch_file checks the address before anything is downloaded: never this computer.
    let local = c.call_tool("fetch_file", json!({"url": "http://127.0.0.1:7979/x.png"})).unwrap();
    assert!(local.is_error, "{local:?}");
    assert_eq!(tools[2]["inputSchema"]["properties"]["app"]["enum"], json!(["vectorcraft"]));

    let info = json_of(&c.call_tool("workspace_info", json!({})).unwrap());
    assert_eq!(info["task_id"], task.as_str());
    assert_eq!(info["modes"]["vectorcraft"], "standard");
    let listed = json_of(&c.call_tool("apps_list", json!({})).unwrap());
    assert_eq!((listed["apps"][0]["installed"].as_bool(), listed["apps"][0]["running"].as_bool()), (Some(true), Some(false)));

    // The app does not run: the hub starts it with its channel.
    let commands = json_of(&c.call_tool("app_commands", json!({"app": "vectorcraft", "filter": "file.new"})).unwrap());
    assert_eq!(commands["version"], "0.9.0");
    assert!(commands["commands"].as_array().unwrap().iter().any(|c| c["id"] == "file.new"), "{commands}");
    assert_eq!(json_of(&c.call_tool("apps_list", json!({})).unwrap())["apps"][0]["channel"], true);

    let done = c.call_tool("app_execute", json!({"app": "vectorcraft", "command": "file.new", "params": {}})).unwrap();
    assert!(!done.is_error, "{}", text(&done));
    assert!(!c.call_tool("app_call", json!({"app": "vectorcraft", "method": "ui.inspect"})).unwrap().is_error);
    assert!(json_of(&c.call_tool("app_inspect", json!({"app": "vectorcraft"})).unwrap()).is_object());
    for args in [
        json!({"app": "vectorcraft", "action": "click", "x": 10, "y": 20}),
        json!({"app": "vectorcraft", "action": "key", "key": "z", "modifiers": ["cmd"]}),
        json!({"app": "vectorcraft", "action": "menu", "command": "file.new"}),
    ] {
        let r = c.call_tool("app_ui", args.clone()).unwrap();
        assert!(!r.is_error, "{args}: {}", text(&r));
    }

    // A screenshot lands in the task folder and comes back as an image.
    let shot = c.call_tool("app_screenshot", json!({"app": "vectorcraft"})).unwrap();
    assert!(!shot.is_error, "{}", text(&shot));
    let png = task_dir(&s, &task).join("screenshots/01-vectorcraft.png");
    assert!(std::fs::read(&png).unwrap().starts_with(b"\x89PNG"), "{}", png.display());
    let image = shot.content.iter().find(|c| c["type"] == "image").unwrap();
    assert_eq!(image["mimeType"], "image/png");
    assert!(image["data"].as_str().unwrap().starts_with("iVBORw0KGgo"));
    let second = c.call_tool("app_screenshot", json!({"app": "vectorcraft"})).unwrap();
    assert!(text(&second).contains("02-vectorcraft.png"), "{}", text(&second));

    // An app outside the task.
    let other = c.call_tool("app_inspect", json!({"app": "photocraft"})).unwrap();
    assert!(other.is_error && text(&other).contains("is not one of this task's apps (vectorcraft)"), "{}", text(&other));
    c.close();

    // The calls reached the app…
    let methods: Vec<String> = s.app_requests().iter().filter_map(|r| r["request"]["method"].as_str().map(str::to_owned)).collect();
    for m in ["engine.commands", "engine.execute", "ui.inspect", "ui.click", "ui.key", "ui.menu.invoke", "ui.screenshot"] {
        assert!(methods.iter().any(|x| x == m), "{m} not in {methods:?}");
    }
    assert!(!methods.iter().any(|m| m.starts_with("photo")), "nothing went to PhotoCraft");
    // …and every one is an event of the task, the refused one too.
    let events = events(&s, &task);
    let calls: Vec<&str> = events.iter().filter(|e| e["type"] == "tool_call").filter_map(|e| e["name"].as_str()).collect();
    assert_eq!(calls.len(), 14, "{calls:?}");
    assert_eq!(events.iter().filter(|e| e["type"] == "tool_result").count(), 14);
    assert!(events.iter().any(|e| e["type"] == "tool_result" && e["name"] == "fetch_file" && e["ok"] == false));
    assert!(events.iter().any(|e| e["type"] == "tool_result" && e["name"] == "app_inspect" && e["ok"] == false));
    let shots: Vec<&Value> = events.iter().filter(|e| e["type"] == "screenshot").collect();
    assert_eq!(shots.len(), 2);
    assert_eq!(shots[0]["path"], png.display().to_string());
}

#[test]
fn every_call_goes_through_the_policy() {
    let (s, apps, _) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();

    // Standard: quitting needs the user's approval; nobody answers, so it is refused and the app
    // keeps running (answering: tests/approvals.rs).
    s.ok(&["config", "set", "approval_timeout_s", "1"]);
    let task = new_task(&s, &[CraftApp::VectorCraft], PermissionMode::Standard);
    let mut c = mcp(&s, &task);
    let quit = c.call_tool("app_execute", json!({"app": "vectorcraft", "command": "app.quit"})).unwrap();
    assert!(quit.is_error && text(&quit).contains("needs the user's approval") && text(&quit).contains("NOT done"), "{}", text(&quit));
    let again = c.call_tool("app_call", json!({"app": "vectorcraft", "method": "app.quit"})).unwrap();
    assert!(again.is_error);
    assert_eq!(json_of(&c.call_tool("apps_list", json!({})).unwrap())["apps"][0]["running"], true, "not quit");
    c.close();
    let db = Db::open(s.home().join("craftcrew.db")).unwrap();
    let approvals = db.with(|c| list_approvals(c, &task)).unwrap();
    assert_eq!(approvals.iter().map(|a| a.action.as_str()).collect::<Vec<_>>(), ["app.quit", "app.quit"]);
    assert!(approvals.iter().all(|a| a.decision == Some(craftcrew_proto::ApprovalDecision::TimedOut)));
    assert!(events(&s, &task).iter().any(|e| e["type"] == "approval_needed"));

    // Read only: a change is refused, reading works.
    let read = new_task(&s, &[CraftApp::VectorCraft], PermissionMode::Read);
    let mut c = mcp(&s, &read);
    let refused = c.call_tool("app_execute", json!({"app": "vectorcraft", "command": "file.new"})).unwrap();
    assert!(
        refused.is_error && text(&refused).contains("Not allowed in mode \"Read only\": VectorCraft: `file.new` is a modify command"),
        "{}",
        text(&refused)
    );
    assert!(!c.call_tool("app_inspect", json!({"app": "vectorcraft"})).unwrap().is_error);
    c.close();

    // Dangerous: everything goes, here a command the policy would otherwise stop.
    let yolo = new_task(&s, &[CraftApp::VectorCraft], PermissionMode::Dangerous);
    let mut c = mcp(&s, &yolo);
    let close = c.call_tool("app_execute", json!({"app": "vectorcraft", "command": "file.close"})).unwrap();
    assert!(!close.is_error, "{}", text(&close));
    c.close();
}

/// A command in another spelling (`{id}`, the method `command`) is decided as the command it
/// is, and the app receives the one form.
#[test]
fn an_alias_of_a_command_goes_through_the_policy_and_is_sent_in_one_form() {
    let (s, apps, _) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    s.ok(&["daemon", "--stop"]); // the next start gets FAKE_CRAFT_LOG
    s.ok(&["config", "set", "approval_timeout_s", "1"]);
    let task = new_task(&s, &[CraftApp::VectorCraft], PermissionMode::Standard);
    let mut c = mcp(&s, &task);

    // Quitting needs the user's approval however it is spelled; nobody answers.
    for (method, params) in [("engine.execute", json!({"id": "app.quit"})), ("command", json!({"id": "app.quit"}))] {
        let quit = c.call_tool("app_call", json!({"app": "vectorcraft", "method": method, "params": params})).unwrap();
        assert!(quit.is_error && text(&quit).contains("needs the user's approval") && text(&quit).contains("NOT done"), "{method}: {}", text(&quit));
    }
    assert_eq!(json_of(&c.call_tool("apps_list", json!({})).unwrap())["apps"][0]["running"], true, "not quit");
    // An edit goes through, in every spelling.
    for (method, params) in [
        ("engine.execute", json!({"id": "file.new", "params": {"name": "a"}})),
        ("command", json!({"id": "file.new", "params": {"name": "b"}})),
        ("command.run", json!({"id": "file.new", "params": {"name": "c"}})),
    ] {
        let r = c.call_tool("app_call", json!({"app": "vectorcraft", "method": method, "params": params})).unwrap();
        assert!(!r.is_error, "{method}: {}", text(&r));
    }
    let r = c.call_tool("app_ui", json!({"app": "vectorcraft", "action": "menu", "command": "file.new"})).unwrap();
    assert!(!r.is_error, "{}", text(&r));
    // A command call that names no command reaches nothing.
    let none = c.call_tool("app_call", json!({"app": "vectorcraft", "method": "engine.execute", "params": {"params": {}}})).unwrap();
    assert!(none.is_error && text(&none).contains("needs the command's id in `command`"), "{}", text(&none));
    c.close();

    let requests: Vec<Value> = s.app_requests().into_iter().map(|r| r["request"].clone()).collect();
    let commands: Vec<&Value> = requests.iter().filter(|r| r["method"] == "engine.execute").map(|r| &r["params"]).collect();
    assert_eq!(
        commands,
        [
            &json!({"command": "file.new", "params": {"name": "a"}}),
            &json!({"command": "file.new", "params": {"name": "b"}}),
            &json!({"command": "file.new", "params": {"name": "c"}})
        ]
    );
    assert!(!requests.iter().any(|r| matches!(r["method"].as_str(), Some("command" | "command.run" | "app.quit"))), "{requests:?}");
    let menu: Vec<&Value> = requests.iter().filter(|r| r["method"] == "ui.menu.invoke").map(|r| &r["params"]).collect();
    assert_eq!(menu, [&json!({"command": "file.new", "id": "file.new"})]);
    let db = Db::open(s.home().join("craftcrew.db")).unwrap();
    let approvals = db.with(|c| list_approvals(c, &task)).unwrap();
    assert_eq!(approvals.iter().map(|a| a.action.as_str()).collect::<Vec<_>>(), ["app.quit", "app.quit"]);
}

/// A Retina-sized window: the file in the task folder is the whole screenshot, the answer carries
/// a copy a model can afford.
#[test]
fn a_large_screenshot_stays_whole_on_disk_and_comes_back_small() {
    let (s, apps, _) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    s.ok(&["daemon", "--stop"]);
    // The daemon, and so the app it starts, with a 3024 × 1694 window (a 20 MB PNG, stored).
    let started = s.command(&["daemon"]).env("FAKE_SCREENSHOT_SIZE", "3024x1694").output().unwrap();
    assert!(started.status.success(), "{started:?}");
    let task = new_task(&s, &[CraftApp::VectorCraft], PermissionMode::Read);
    let mut c = mcp(&s, &task);

    let picture = |r: &ToolResult| {
        let image = r.content.iter().find(|c| c["type"] == "image").unwrap();
        craftcrew_craft::control::base64_decode(image["data"].as_str().unwrap()).unwrap()
    };
    let shot = c.call_tool("app_screenshot", json!({"app": "vectorcraft"})).unwrap();
    let answer = json_of(&shot);
    let full = std::fs::read(task_dir(&s, &task).join("screenshots/01-vectorcraft.png")).unwrap();
    assert_eq!(craftcrew_craft::control::png_size(&full), Some((3024, 1694)));
    assert!(full.len() > 20_000_000, "{}", full.len());
    assert_eq!((answer["width"].as_u64(), answer["height"].as_u64(), answer["bytes"].as_u64()), (Some(3024), Some(1694), Some(full.len() as u64)));
    let shown = picture(&shot);
    assert!(shown.len() < 400_000, "{}", shown.len());
    assert_eq!(craftcrew_craft::control::png_size(&shown), Some((1568, 878)));
    assert_eq!((answer["shown"]["width"].as_u64(), answer["shown"]["height"].as_u64()), (Some(1568), Some(878)));
    assert_eq!(answer["shown"]["scale"].as_f64(), Some(0.5185));

    // A part of it in its own pixels.
    let part = c.call_tool("app_screenshot", json!({"app": "vectorcraft", "region": [1000, 500, 640, 400], "scale": 1})).unwrap();
    assert_eq!(craftcrew_craft::control::png_size(&picture(&part)), Some((640, 400)));
    let answer = json_of(&part);
    assert_eq!((answer["shown"]["x"].as_u64(), answer["shown"]["y"].as_u64()), (Some(1000), Some(500)));
    assert!(text(&part).contains("02-vectorcraft.png"), "the whole screenshot is saved again: {}", text(&part));

    // The PNG asked for without a path comes back as a file and a picture, not as base64 text.
    let raw = c.call_tool("app_call", json!({"app": "vectorcraft", "method": "ui.screenshot", "params": {}})).unwrap();
    let saved = task_dir(&s, &task).join("replies/01-vectorcraft-ui.screenshot-base64.png");
    assert!(text(&raw).len() < 2000 && text(&raw).contains(&saved.display().to_string()), "{}", text(&raw).len());
    assert_eq!(std::fs::read(&saved).unwrap().len(), full.len());
    assert!(picture(&raw).len() < 400_000);
    c.close();
}

/// An export into a folder of the task that does not exist yet works: the hub makes the folder
/// before the app is asked. Outside the workspace nothing is made, as before. And a quit
/// shortcut is asked about like the quit it is.
#[test]
fn an_export_into_a_new_folder_of_the_task_and_a_quit_shortcut() {
    let (s, apps, _) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    s.ok(&["config", "set", "approval_timeout_s", "1"]);
    let task = new_task(&s, &[CraftApp::VectorCraft], PermissionMode::Standard);
    let mut c = mcp(&s, &task);
    let export = |path: &Path| json!({"app": "vectorcraft", "command": "document.export", "params": {"path": path, "format": "png"}});

    let picture = task_dir(&s, &task).join("a/b/c.png");
    assert!(!picture.parent().unwrap().exists());
    let r = c.call_tool("app_execute", export(&picture)).unwrap();
    assert!(!r.is_error, "{}", text(&r));
    assert_eq!(craftcrew_craft::control::png_size(&std::fs::read(&picture).unwrap()), Some((8, 6)), "the app wrote the file");

    // Outside the workspace: allowed as a new file, and the app's own error when the folder is missing.
    let outside = tempfile::tempdir().unwrap();
    let elsewhere = outside.path().join("new/c.png");
    let r = c.call_tool("app_execute", export(&elsewhere)).unwrap();
    assert!(r.is_error && text(&r).contains("cannot write"), "{}", text(&r));
    assert!(!outside.path().join("new").exists());
    let r = c.call_tool("app_execute", export(&outside.path().join("c.png"))).unwrap();
    assert!(!r.is_error, "{}", text(&r));

    // Cmd+Q is quitting: asked about, and with no answer not sent.
    let before = s.app_requests().len();
    let methods =
        |from: usize| -> Vec<String> { s.app_requests()[from..].iter().filter_map(|r| r["request"]["method"].as_str().map(str::to_owned)).collect() };
    let quit = c.call_tool("app_ui", json!({"app": "vectorcraft", "action": "key", "key": "q", "modifiers": ["cmd"]})).unwrap();
    assert!(quit.is_error && text(&quit).contains("needs the user's approval") && text(&quit).contains("`ui.key` quits the app"), "{}", text(&quit));
    assert!(methods(before).iter().all(|m| m == "ui.inspect"), "the key did not reach the app: {:?}", methods(before));
    let approvals = Db::open(s.home().join("craftcrew.db")).unwrap().with(|c| list_approvals(c, &task)).unwrap();
    assert_eq!(approvals.iter().map(|a| a.action.as_str()).collect::<Vec<_>>(), ["ui.key"]);
    // Another key goes through (the app's state is looked at first: no prompt is open).
    let enter = c.call_tool("app_ui", json!({"app": "vectorcraft", "action": "key", "key": "Enter"})).unwrap();
    assert!(!enter.is_error, "{}", text(&enter));
    let sent = methods(before);
    assert_eq!(sent.iter().filter(|m| *m == "ui.key").count(), 1, "{sent:?}");
    assert_eq!(sent.last().map(String::as_str), Some("ui.key"), "{sent:?}");
    assert!(sent[..sent.len() - 1].iter().all(|m| m == "ui.inspect") && sent.len() >= 2, "{sent:?}");
    c.close();
}

/// An app opened from the Dock is restarted only after a yes; no answer in time is a no. A task
/// in Dangerous mode is asked nothing and restarts it itself
/// (`a_dangerous_task_restarts_the_app_without_asking_unless_the_setting_says_ask` in
/// `approvals.rs`), but only the regular way: an app that stays open is an error, never a kill.
#[test]
fn an_app_without_its_channel_is_not_restarted_behind_the_users_back() {
    let (s, apps, _) = sandbox_with_apps();
    let vc = make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    // Opened from the Dock: no channel.
    let mut child = Command::new(vc.join("Contents/MacOS/VectorCraft")).stderr(Stdio::null()).spawn().unwrap();
    std::thread::sleep(Duration::from_millis(200));
    s.ok(&["config", "set", "approval_timeout_s", "1"]);
    let db = Db::open(s.home().join("craftcrew.db")).unwrap();
    for mode in [PermissionMode::Standard, PermissionMode::Auto] {
        let task = new_task(&s, &[CraftApp::VectorCraft], mode);
        let mut c = mcp(&s, &task);
        let r = c.call_tool("app_inspect", json!({"app": "vectorcraft"})).unwrap();
        assert!(r.is_error && text(&r).contains("without CraftCrew's control channel") && text(&r).contains("none came in time"), "{}", text(&r));
        c.close();
        assert!(child.try_wait().unwrap().is_none(), "still running");
        assert!(s.osascript_log().is_empty(), "nothing was quit");
        let approvals = db.with(|c| list_approvals(c, &task)).unwrap();
        assert_eq!(approvals.len(), 1, "{mode}");
        assert_eq!((approvals[0].action.as_str(), approvals[0].subject.app()), ("apps.restart", Some(CraftApp::VectorCraft)));
        assert_eq!(approvals[0].decision, Some(craftcrew_proto::ApprovalDecision::TimedOut));
    }

    // Dangerous mode asks nothing and quits the app the regular way. This one does not go away
    // (its process is not reaped here, as an app that waits for an answer about unsaved changes
    // stays): the tool fails with that, nothing is forced, and the audit says what was tried.
    let task = new_task(&s, &[CraftApp::VectorCraft], PermissionMode::Dangerous);
    let mut c = mcp(&s, &task);
    let r = c.call_tool("app_inspect", json!({"app": "vectorcraft"})).unwrap();
    let said = text(&r);
    assert!(
        r.is_error
            && said.starts_with("VectorCraft is open without CraftCrew's control channel and could not be restarted with it: ")
            && said.contains("is still running after")
            && said.contains("A task never quits an app by force"),
        "{said}"
    );
    c.close();
    assert!(db.with(|c| list_approvals(c, &task)).unwrap().is_empty(), "nothing was asked");
    let log = s.osascript_log();
    assert!(log.contains("VectorCraft.app\" to quit") && log.matches("to quit").count() == 1, "one regular quit: {log}");
    let row = db.with(|c| craftcrew_core::repo::list_audit(c, Some("app_restart"), None)).unwrap().remove(0);
    assert_eq!(row.task_id.as_deref(), Some(task.as_str()));
    assert_eq!((&row.details["result"], &row.details["asked"], &row.details["mode"]), (&json!("failed"), &json!(false), &json!("dangerous")));
    assert!(row.details["error"].as_str().unwrap().contains("is still running after"), "{row:?}");
    let _ = child.kill();
    let _ = child.wait();
}

/// `image_info` reads what image files are in every mode, inside the workspace and the task's
/// material, and starts no app for it.
#[test]
fn image_info_reads_files_in_a_read_only_task() {
    let s = Sandbox::new();
    let task = new_task(&s, &[CraftApp::PhotoCraft], PermissionMode::Read);
    // The user's material (outside the workspace) and a folder that is not the task's.
    let (material, private) = (s.home().join("shoot"), s.workspace().parent().unwrap().join("private"));
    let results = task_dir(&s, &task).join("out");
    // The smallest GIF header: 3 × 2 pixels, no color table.
    let gif = b"GIF89a\x03\0\x02\0\0\0\0;";
    for (folder, name) in [(&results, "hero.gif"), (&material, "raw.gif"), (&private, "secret.gif")] {
        std::fs::create_dir_all(folder).unwrap();
        std::fs::write(folder.join(name), gif).unwrap();
    }
    let db = Db::open(s.home().join("craftcrew.db")).unwrap();
    db.with(|c| craftcrew_core::repo::set_task_folders(c, &task, std::slice::from_ref(&material))).unwrap();

    let mut c = mcp(&s, &task);
    let tools = c.list_tools().unwrap();
    let tool = tools.iter().find(|t| t["name"] == "image_info").expect("image_info is in tools/list");
    assert_eq!((tool["inputSchema"]["required"].clone(), tool["annotations"]["readOnlyHint"].clone()), (json!(["paths"]), json!(true)));

    // A folder relative to the task folder, and a material file by its path.
    let got = json_of(&c.call_tool("image_info", json!({"paths": ["out", material.join("raw.gif")]})).unwrap());
    assert_eq!(got["count"], 2, "{got}");
    let hero = &got["files"][0];
    assert!(hero["path"].as_str().unwrap().ends_with("out/hero.gif"), "{got}");
    assert_eq!(
        (
            hero["width"].as_u64(),
            hero["height"].as_u64(),
            hero["format"].as_str(),
            hero["mode"].as_str(),
            hero["alpha"].as_bool(),
            hero["bytes"].as_u64()
        ),
        (Some(3), Some(2), Some("gif"), Some("indexed"), Some(false), Some(14))
    );
    assert!(got["files"][1]["path"].as_str().unwrap().ends_with("shoot/raw.gif"), "{got}");

    // Outside both: refused, by path and through `..`.
    for outside in [json!(private.join("secret.gif")), json!("../../../private/secret.gif")] {
        let r = c.call_tool("image_info", json!({"paths": [outside]})).unwrap();
        assert!(r.is_error && text(&r).contains("outside this task's folders"), "{}", text(&r));
    }
    c.close();

    // Nothing was started or asked for it, and the calls are events of the task.
    assert!(s.app_requests().is_empty(), "{:?}", s.app_requests());
    assert!(db.with(|c| list_approvals(c, &task)).unwrap().is_empty());
    let results: Vec<bool> =
        events(&s, &task).iter().filter(|e| e["type"] == "tool_result" && e["name"] == "image_info").filter_map(|e| e["ok"].as_bool()).collect();
    assert_eq!(results, [true, false, false]);
}

#[test]
fn an_unknown_task_is_an_error() {
    let s = Sandbox::new();
    let out = s.craftcrew(&["mcp", "--task", "none00"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("error: no task \"none00\""), "{out:?}");
    assert!(out.stdout.is_empty(), "stdout is only for the protocol");
}

/// The task's bridge does not connect again when the daemon is gone (its task ended with it):
/// the agent is told so, also after another daemon has started, and nothing reaches the apps.
#[test]
fn the_bridge_says_when_the_daemon_stopped() {
    let (s, apps, _) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    let task = new_task(&s, &[CraftApp::VectorCraft], PermissionMode::Standard);
    let mut c = mcp(&s, &task);
    assert_eq!(json_of(&c.call_tool("workspace_info", json!({})).unwrap())["task_id"], task.as_str());

    s.ok(&["daemon", "--stop"]);
    for _ in 0..2 {
        let r = c.call_tool("workspace_info", json!({})).unwrap();
        assert!(r.is_error, "{r:?}");
        let said = text(&r);
        assert!(said.contains(&format!("the CraftCrew daemon stopped, and this run of task {task} stopped with it")), "{said}");
        assert!(said.contains(&format!("craftcrew resume {task}")), "{said}");
        // A daemon that runs again does not bring the old task's bridge back.
        s.ok(&["daemon"]);
    }
}
