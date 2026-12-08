//! `craftcrew transfer`, the hub's `transfer` tool and `craftcrew exchange clean` end to end, against fake
//! apps and fake agents.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use common::{BIN, Sandbox, sandbox_with_apps};
use craftcrew_core::db::Db;
use craftcrew_core::repo::{NewTask, Task, TaskFilter, insert_task, list_approvals, list_audit, list_events, list_tasks};
use craftcrew_mcp::{StdioClient, ToolResult};
use craftcrew_proto::{AgentKind, CraftApp, PermissionMode, RunMode, TaskKind, TaskState};
use craftcrew_testkit::make_fake_app_bundle;
use serde_json::{Value, json};

fn db(s: &Sandbox) -> Db {
    Db::open(s.home().join("craftcrew.db")).unwrap()
}

fn tasks(s: &Sandbox) -> Vec<Task> {
    let mut all = db(s).with(|c| list_tasks(c, &TaskFilter::default())).unwrap();
    all.reverse(); // oldest first
    all
}

fn events(s: &Sandbox, task: &str) -> Vec<Value> {
    db(s).with(|c| list_events(c, task, 0, None)).unwrap().into_iter().map(|e| e.payload).collect()
}

fn exchange(s: &Sandbox) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> =
        std::fs::read_dir(s.workspace().join("exchange")).map(|d| d.filter_map(|e| e.ok()).map(|e| e.path()).collect()).unwrap_or_default();
    files.sort();
    files
}

/// `(method or command id, params)` of every request the fake apps got, except reads.
fn done_in_apps(s: &Sandbox) -> Vec<(String, Value)> {
    s.app_requests()
        .iter()
        .filter_map(|r| {
            let req = &r["request"];
            match req["method"].as_str()? {
                "engine.execute" => Some((req["params"]["command"].as_str()?.to_owned(), req["params"]["params"].clone())),
                m @ ("app.open" | "app.save" | "app.export") => Some((m.to_owned(), req["params"].clone())),
                _ => None,
            }
        })
        .collect()
}

fn with_apps() -> Sandbox {
    let (s, apps, _) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    make_fake_app_bundle(&apps, CraftApp::PhotoCraft, "0.7.0").unwrap();
    s.ok(&["daemon", "--stop"]); // the next start gets FAKE_CRAFT_LOG
    s
}

#[test]
fn photocraft_into_vectorcraft_without_ai() {
    let s = with_apps();
    let out = s.ok(&["transfer", "photocraft", "vectorcraft", "--format", "png", "--as", "place"]);

    // One transfer task, done, nothing for an agent.
    let all = tasks(&s);
    assert_eq!(all.len(), 1, "{all:?}");
    let t = &all[0];
    assert_eq!((t.kind, t.state, t.agent), (TaskKind::Transfer, TaskState::Done, None), "{:?}", t.error);
    assert_eq!(t.apps, [CraftApp::PhotoCraft, CraftApp::VectorCraft]);
    assert_eq!(t.prompt, "Transfer PhotoCraft → VectorCraft: png, place into the active document");
    assert!(s.agent_calls().is_empty(), "no agent");

    // The file: named after the document, in exchange, a PNG.
    let files = exchange(&s);
    assert_eq!(files.len(), 1, "{files:?}");
    let file = &files[0];
    let name = file.file_name().unwrap().to_str().unwrap();
    assert!(name.starts_with("Untitled-2") && name.ends_with(".png") && name.len() == "Untitled-20261012-203400.png".len(), "{name}");
    assert!(std::fs::read(file).unwrap().starts_with(b"\x89PNG"));
    assert!(t.final_text.as_deref().unwrap().contains(&file.display().to_string()), "{:?}", t.final_text);
    assert!(out.contains("placed into the active document"), "{out}");

    // PhotoCraft saved it there, VectorCraft placed it.
    let path = file.display().to_string();
    let done: Vec<(String, Value)> = done_in_apps(&s).into_iter().map(|(what, p)| (what, p["path"].clone())).collect();
    assert_eq!(done, [("app.save".to_owned(), json!(path)), ("file.place".to_owned(), json!(path))]);

    // Events: each step, the file, a screenshot of the destination, the end.
    let events = events(&s, &t.id);
    let calls: Vec<String> = events
        .iter()
        .filter(|e| e["type"] == "tool_call")
        .map(|e| format!("{} {}", e["input"]["app"].as_str().unwrap(), e["input"]["method"].as_str().or(e["input"]["command"].as_str()).unwrap()))
        .collect();
    assert_eq!(calls, ["photocraft ui.inspect", "photocraft app.save", "vectorcraft file.place"]);
    assert!(events.iter().filter(|e| e["type"] == "tool_result").all(|e| e["ok"] == true));
    assert!(events.iter().any(|e| e["type"] == "file_written" && e["path"] == path.as_str()));
    let shot = events.iter().find(|e| e["type"] == "screenshot").unwrap();
    assert_eq!(shot["app"], "vectorcraft");
    let png = s.workspace().join("tasks").join(&t.id).join("screenshots/01-vectorcraft.png");
    assert_eq!(shot["path"], png.display().to_string());
    assert!(std::fs::read(&png).unwrap().starts_with(b"\x89PNG"));
    assert_eq!(events.last().unwrap()["type"], "done");

    // `--as open`: a new document, from a new file (never over the first).
    s.ok(&["transfer", "photocraft", "vectorcraft", "--format", "png", "--as", "open"]);
    let files = exchange(&s);
    assert_eq!(files.len(), 2, "{files:?}");
    let (_, last) = done_in_apps(&s).pop().unwrap();
    let opened = PathBuf::from(last["path"].as_str().unwrap());
    assert_ne!(&opened, file);
    assert!(files.contains(&opened));
    assert_eq!(done_in_apps(&s).last().unwrap().0, "document.open");
    assert_eq!(tasks(&s)[1].state, TaskState::Done);
}

#[test]
fn an_agent_does_what_cannot_be_done_without_ai() {
    let s = with_apps();
    // PhotoCraft's automation cannot place: found out once the apps are asked, so the transfer
    // task hands it to an agent, which `craftcrew transfer` follows next.
    let out = s.ok(&["transfer", "vectorcraft", "photocraft", "--format", "png", "--as", "place"]);
    let all = tasks(&s);
    assert_eq!(all.len(), 2, "{all:?}");
    let (transfer, agent) = (&all[0], &all[1]);
    assert_eq!((transfer.kind, transfer.state), (TaskKind::Transfer, TaskState::Failed));
    let error = transfer.error.as_deref().unwrap();
    assert!(error.contains("an agent does the placing") && error.contains(&format!("an agent continues in task {}", agent.id)), "{error}");
    assert_eq!((agent.kind, agent.mode, agent.agent), (TaskKind::Agent, Some(RunMode::Single), Some(AgentKind::Claude)));
    assert_eq!(agent.apps, [CraftApp::VectorCraft, CraftApp::PhotoCraft]);
    assert_eq!(agent.parent_task_id.as_deref(), Some(transfer.id.as_str()));
    assert_eq!(agent.state, TaskState::Done, "{:?}", agent.error);
    assert!(agent.prompt.starts_with("Transfer the active document from VectorCraft to PhotoCraft."), "{}", agent.prompt);
    assert!(agent.prompt.contains("place it into the active document of PhotoCraft") && agent.prompt.contains("app_screenshot"));
    assert!(agent.prompt.contains(&s.workspace().join("exchange").display().to_string()));
    assert!(out.contains("An agent continues the transfer ("), "{out}");
    // Nothing was exported for it.
    assert!(done_in_apps(&s).is_empty(), "{:?}", done_in_apps(&s));
    assert!(exchange(&s).is_empty());

    // Now the commands of both versions are known: the agent gets it at once.
    let out = s.ok(&["transfer", "vectorcraft", "photocraft", "--format", "png", "--as", "place", "--agent", "codex"]);
    assert!(out.contains("An agent does the transfer: transfer without AI is not supported"), "{out}");
    let all = tasks(&s);
    assert_eq!(all.len(), 3);
    assert_eq!((all[2].kind, all[2].agent, all[2].parent_task_id.as_deref()), (TaskKind::Agent, Some(AgentKind::Codex), None));

    // `--with-agent`: an agent even where it is not needed.
    let out = s.ok(&["transfer", "photocraft", "vectorcraft", "--format", "png", "--as", "open", "--with-agent", "--read-only"]);
    assert!(out.contains("An agent does the transfer: a transfer with an agent was chosen."), "{out}");
    let t = tasks(&s).pop().unwrap();
    assert_eq!((t.kind, t.mode, t.permission), (TaskKind::Agent, Some(RunMode::Single), PermissionMode::Read));
    assert!(t.prompt.contains("open it in VectorCraft as a new document"), "{}", t.prompt);
    assert!(!t.prompt.contains("cannot do this without an agent"));
}

#[test]
fn the_policy_holds_for_transfers() {
    let s = with_apps();
    // Read only: nothing is exported.
    let out = s.craftcrew(&["transfer", "photocraft", "vectorcraft", "--format", "png", "--as", "place", "--read-only"]);
    assert!(!out.status.success());
    let t = tasks(&s).pop().unwrap();
    assert_eq!((t.state, t.permission), (TaskState::Failed, PermissionMode::Read));
    assert!(t.error.as_deref().unwrap().contains("the Read only mode allows only reading"), "{:?}", t.error);
    assert!(exchange(&s).is_empty());

    // A format the app does not export: nothing is done without AI, an agent is told why.
    let out = s.ok(&["transfer", "photocraft", "vectorcraft", "--format", "mp4", "--as", "place"]);
    assert!(out.contains("PhotoCraft does not export the format \"mp4\""), "{out}");
    assert_eq!(tasks(&s).pop().unwrap().kind, TaskKind::Agent);
    assert!(exchange(&s).is_empty());
    // Dangerous: written to the audit log.
    s.ok(&["transfer", "photocraft", "vectorcraft", "--format", "jpg", "--as", "place", "--yolo"]);
    let audit = db(&s).with(|c| list_audit(c, Some("dangerous_run"), Some(10))).unwrap();
    assert_eq!(audit.len(), 1);
    assert_eq!(audit[0].details["kind"], "transfer");
    assert!(exchange(&s).iter().any(|f| f.extension().is_some_and(|e| e == "jpg")));

    let bad = s.craftcrew(&["transfer", "photocraft", "vectorcraft", "--format", "png", "--as", "paste"]);
    assert!(String::from_utf8_lossy(&bad.stderr).contains("allowed values: place, open"), "{bad:?}");
}

fn hub_task(s: &Sandbox, permission: PermissionMode) -> String {
    s.ok(&["daemon"]);
    db(s)
        .with(|c| {
            let t = insert_task(
                c,
                &NewTask {
                    batch_id: None,
                    kind: TaskKind::Agent,
                    mode: Some(RunMode::Single),
                    apps: vec![CraftApp::PhotoCraft, CraftApp::VectorCraft],
                    agent: Some(AgentKind::Claude),
                    permission,
                    permission_source: Some("explicit".into()),
                    prompt: "Move the photo into the logo".into(),
                    workdir: None,
                    parent_task_id: None,
                },
            )?;
            craftcrew_core::repo::set_task_state(c, &t.id, TaskState::Running)?;
            Ok(t.id)
        })
        .unwrap()
}

fn text(r: &ToolResult) -> String {
    r.content.iter().filter_map(|c| c["text"].as_str()).collect::<Vec<_>>().join("\n")
}

#[test]
fn the_hub_tool() {
    let s = with_apps();
    s.ok(&["config", "set", "approval_timeout_s", "1"]);
    let task = hub_task(&s, PermissionMode::Standard);
    let mut c = StdioClient::start(Path::new(BIN), ["mcp", "--task", &task], &s.env(), Duration::from_secs(60)).unwrap();
    let tools = c.list_tools().unwrap();
    let transfer = tools.iter().find(|t| t["name"] == "transfer").unwrap();
    assert_eq!(transfer["inputSchema"]["required"], json!(["from_app", "to_app", "format", "as"]));

    let args = json!({"from_app": "photocraft", "to_app": "vectorcraft", "format": "png", "as": "place", "name": "logo"});
    let r = c.call_tool("transfer", args.clone()).unwrap();
    assert!(!r.is_error, "{}", text(&r));
    let done: Value = serde_json::from_str(&text(&r)).unwrap();
    let file = s.workspace().join("exchange/logo.png");
    assert_eq!(done["file"], file.display().to_string());
    assert!(r.content.iter().any(|c| c["type"] == "image"), "the destination, as an image");
    let shot = s.workspace().join("tasks").join(&task).join("screenshots/01-vectorcraft.png");
    assert_eq!(done["screenshot"], shot.display().to_string());

    // The same name again: over an existing file is risky. Nobody answers, so it is refused and
    // nothing is written.
    let before = std::fs::metadata(&file).unwrap().modified().unwrap();
    let again = c.call_tool("transfer", args.clone()).unwrap();
    assert!(again.is_error && text(&again).contains("needs the user's approval"), "{}", text(&again));
    assert!(text(&again).contains("saving over the existing file"), "{}", text(&again));
    assert_eq!(std::fs::metadata(&file).unwrap().modified().unwrap(), before);
    let approvals = db(&s).with(|c| list_approvals(c, &task)).unwrap();
    assert_eq!(approvals.iter().map(|a| (a.action.as_str(), a.subject.app())).collect::<Vec<_>>(), [("transfer", Some(CraftApp::PhotoCraft))]);

    // Without a name, a new file every time.
    let fresh = c.call_tool("transfer", json!({"from_app": "photocraft", "to_app": "vectorcraft", "format": "png", "as": "open"})).unwrap();
    assert!(!fresh.is_error, "{}", text(&fresh));
    assert_eq!(exchange(&s).len(), 2);
    // Only the task's apps.
    let other = c.call_tool("transfer", json!({"from_app": "photocraft", "to_app": "lightcraft", "format": "png", "as": "place"})).unwrap();
    assert!(other.is_error && text(&other).contains("not one of this task's apps"), "{}", text(&other));
    c.close();

    // Dangerous: written over without asking.
    let yolo = hub_task(&s, PermissionMode::Dangerous);
    let mut c = StdioClient::start(Path::new(BIN), ["mcp", "--task", &yolo], &s.env(), Duration::from_secs(60)).unwrap();
    let over = c.call_tool("transfer", args).unwrap();
    assert!(!over.is_error, "{}", text(&over));
    c.close();
    let events = events(&s, &yolo);
    assert_eq!(events.first().unwrap()["name"], "transfer");
    assert!(events.iter().any(|e| e["type"] == "tool_call" && e["name"] == "app_call" && e["input"]["method"] == "app.save"));
}

fn aged(path: &Path, days: u64) {
    std::fs::write(path, "x").unwrap();
    let file = std::fs::File::options().write(true).open(path).unwrap();
    file.set_modified(SystemTime::now() - Duration::from_secs(days * 86_400)).unwrap();
}

#[test]
fn cleaning_the_exchange_folder() {
    let s = Sandbox::new();
    let dir = s.workspace().join("exchange");
    std::fs::create_dir_all(dir.join("folder")).unwrap();
    aged(&dir.join("old.png"), 40);
    aged(&dir.join("middle.png"), 10);
    aged(&dir.join("new.png"), 0);

    // Scripts must say yes.
    let out = s.craftcrew(&["exchange", "clean", "--older-than", "7"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("confirmation needed: run it in a terminal or add --yes"), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("2 files ("), "{out:?}");
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 4, "nothing deleted");

    let out = s.ok(&["exchange", "clean", "--older-than", "30d", "--yes"]);
    assert!(out.contains("Deleted: 1 file ("), "{out}");
    assert!(!dir.join("old.png").exists() && dir.join("middle.png").exists() && dir.join("new.png").exists());
    let none = s.ok(&["exchange", "clean", "--older-than", "30", "--yes"]);
    assert!(none.contains("No files older than 30 days in "), "{none}");
    let json: Value = serde_json::from_str(&s.ok(&["exchange", "clean", "--older-than", "7", "--yes", "--json"])).unwrap();
    assert_eq!((json["files"].as_array().unwrap().len(), json["deleted"].as_bool()), (1, Some(true)));
    assert!(dir.join("new.png").exists() && dir.join("folder").is_dir(), "newer files and folders stay");

    let audit = db(&s).with(|c| list_audit(c, Some("exchange_clean"), Some(10))).unwrap();
    assert_eq!(audit.len(), 2);
    assert!(!s.craftcrew(&["exchange", "clean", "--older-than", "a-week"]).status.success());
}

#[test]
fn what_the_transfer_screen_is_offered_and_a_file_as_the_source() {
    use craftcrew_proto::ipc::{TaskInfo, TransferOptions, TransferStarted};
    let s = with_apps();
    s.ok(&["daemon"]);
    let c = craftcrew_ipc::Client::connect(&s.socket()).unwrap().with_timeout(Duration::from_secs(60));
    // Not running: no documents (it is not started for this), what the adapter can do.
    let pc: TransferOptions = c.call("transfer.options", &json!({"app": "photocraft"})).unwrap();
    assert!(
        pc.documents.is_empty() && pc.documents_note.as_deref().unwrap().contains("PhotoCraft is not running; the transfer starts it."),
        "{pc:?}"
    );
    assert!(pc.place_unsupported.is_some() && pc.open_unsupported.is_none() && pc.formats.contains(&"png".to_owned()));
    assert!(s.app_requests().is_empty(), "nothing was asked of an app");
    // Running: its documents (`ui.inspect`), checked against its version's commands.
    s.ok(&["apps", "start", "vectorcraft"]);
    let vc: TransferOptions = c.call("transfer.options", &json!({"app": "vectorcraft"})).unwrap();
    assert_eq!(vc.documents.iter().map(|d| (d.title.as_str(), d.active)).collect::<Vec<_>>(), [("Untitled", true)]);
    assert!(vc.checked && vc.place_unsupported.is_none() && vc.formats.contains(&"svg".to_owned()), "{vc:?}");
    assert!(tasks(&s).is_empty(), "looking is not a task");

    // A file a task made, into VectorCraft as a new document: copied into exchange first.
    let made = s.workspace().join("tasks/abc123/logo.svg");
    std::fs::create_dir_all(made.parent().unwrap()).unwrap();
    std::fs::write(&made, "<svg/>").unwrap();
    let started: TransferStarted = c.call("transfer", &json!({"file": made, "to": "vectorcraft", "as": "open"})).unwrap();
    assert_eq!((started.task.kind, started.task.apps.as_slice()), (TaskKind::Transfer, [CraftApp::VectorCraft].as_slice()));
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    let info = loop {
        let info: TaskInfo = c.call("tasks.get", &json!({"id": started.task.id})).unwrap();
        if info.summary.state.is_terminal() {
            break info;
        }
        assert!(std::time::Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(50));
    };
    assert_eq!(info.summary.state, TaskState::Done, "{:?}", info.error);
    assert_eq!(info.prompt, "Transfer: file logo.svg → VectorCraft, open as a new document");
    let files = exchange(&s);
    assert_eq!(files.len(), 1);
    assert!(files[0].file_name().unwrap().to_str().unwrap().starts_with("logo-"));
    assert_eq!(std::fs::read_to_string(&files[0]).unwrap(), "<svg/>");
    assert!(made.exists(), "the task's file stays");
    let (what, params) = done_in_apps(&s).pop().unwrap();
    assert_eq!((what.as_str(), params["path"].as_str()), ("document.open", files[0].to_str()));

    // Both sources, or none: refused.
    assert!(c.call::<_, TransferStarted>("transfer", &json!({"from": "photocraft", "file": made, "to": "vectorcraft", "as": "open"})).is_err());
    assert!(c.call::<_, TransferStarted>("transfer", &json!({"to": "vectorcraft", "as": "open"})).is_err());
}
