//! What an update brought, and the user's reviews of its new commands, end to end: a fake
//! VectorCraft 0.9.0, then 0.10.0 with new commands (two of them suspicious) and a documented risky
//! command gone; the summary and its audit, `craftcrew app … unreviewed|review`, `craftcrew updates`,
//! and an agent's calls through `craftcrew mcp --task` in Standard, Auto and Dangerous.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::path::Path;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use common::{BIN, Sandbox, sandbox_with_apps};
use craftcrew_core::db::Db;
use craftcrew_core::repo::{NewTask, insert_task, list_audit, list_reviews};
use craftcrew_mcp::{StdioClient, ToolResult};
use craftcrew_proto::ipc::ApprovalInfo;
use craftcrew_proto::{AgentKind, CraftApp, PermissionMode, ReviewVerdict, TaskKind, TaskState};
use craftcrew_testkit::{fixture_commands, make_fake_app_bundle, release_fixture, set_fake_bundle_commands, write_releases};
use serde_json::{Value, json};

fn db(s: &Sandbox) -> Db {
    Db::open(s.home().join("craftcrew.db")).unwrap()
}

fn new_task(s: &Sandbox, permission: PermissionMode) -> String {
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
                    permission,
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

fn text(r: &ToolResult) -> String {
    r.content.iter().filter_map(|c| c["text"].as_str()).collect::<Vec<_>>().join("\n")
}

fn agent(s: &Sandbox, task: &str) -> StdioClient {
    StdioClient::start(Path::new(BIN), ["mcp", "--task", task], &s.env(), Duration::from_secs(60)).unwrap()
}

/// `tool args` on a thread of its own: it may wait for an approval.
fn call_in_background(mut client: StdioClient, tool: &'static str, args: Value) -> JoinHandle<(ToolResult, StdioClient)> {
    std::thread::spawn(move || {
        let r = client.call_tool(tool, args).unwrap();
        (r, client)
    })
}

fn wait_pending(s: &Sandbox) -> ApprovalInfo {
    let started = Instant::now();
    loop {
        let pending: Vec<ApprovalInfo> = serde_json::from_str(&s.ok(&["approvals", "--json"])).unwrap();
        if let Some(a) = pending.into_iter().next() {
            return a;
        }
        assert!(started.elapsed() < Duration::from_secs(20), "no approval request");
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn executed(s: &Sandbox) -> Vec<String> {
    s.app_requests()
        .iter()
        .filter(|r| r["request"]["method"] == "engine.execute")
        .filter_map(|r| r["request"]["params"]["command"].as_str().map(str::to_owned))
        .collect()
}

/// VectorCraft 0.10.0 in these tests: 0.9.0's commands without `file.revert` (a documented risky
/// one), with `variable.loadLibrary` and `type.ruby` new (both suspicious, as in the real 0.16.0)
/// and `brush.move` (not).
fn next_version() -> Vec<Value> {
    let mut list: Vec<Value> = fixture_commands(CraftApp::VectorCraft).into_iter().filter(|c| c["id"] != "file.revert").collect();
    list.push(json!({"id": "variable.loadLibrary", "label": "Load Variable Library…", "menu": ["Window", "Variables"], "params": "{path? | xml?} replace the document's variables", "enabled": true}));
    list.push(json!({"id": "type.ruby", "label": "Ruby…", "menu": ["Type"], "params": "{ids?, text?, remove?: bool}", "enabled": true}));
    list.push(json!({"id": "brush.move", "label": "Move Brush", "menu": [], "params": "{name?, to?}", "enabled": true}));
    list
}

/// VectorCraft 0.9.0 known, then updated to 0.10.0 and started again.
fn updated() -> Sandbox {
    let (s, apps, _) = sandbox_with_apps();
    let bundle = make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    s.ok(&["daemon", "--stop"]); // the next start gets FAKE_CRAFT_LOG
    s.ok(&["daemon"]);
    s.ok(&["apps", "start", "vectorcraft"]);
    assert_eq!(s.ok(&["app", "vectorcraft", "unreviewed"]), "VectorCraft 0.9.0: no command waits for review.\n", "a first version has nothing new");
    s.ok(&["apps", "stop", "vectorcraft"]);
    make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.10.0").unwrap();
    set_fake_bundle_commands(&bundle, &next_version()).unwrap();
    s.ok(&["apps", "start", "vectorcraft"]);
    s
}

#[test]
fn an_update_is_summarized_and_its_suspicious_commands_wait_for_review() {
    let s = updated();

    // The summary, in the audit.
    let audit = db(&s).with(|c| list_audit(c, Some("commands_diff"), None)).unwrap();
    let diff = &audit.first().unwrap().details;
    assert_eq!((diff["version"].as_str(), diff["previous"].as_str()), (Some("0.10.0"), Some("0.9.0")));
    assert_eq!((diff["added"].as_u64(), diff["removed"].as_u64(), diff["changed"].as_u64()), (Some(3), Some(1), Some(0)));
    assert_eq!(diff["suspicious"], json!(["type.ruby", "variable.loadLibrary"]));
    assert_eq!(diff["removed_documented"], json!(["file.revert"]));

    let out = s.ok(&["app", "vectorcraft", "unreviewed"]);
    assert!(out.starts_with("VectorCraft 0.10.0: 2 waiting for review (Standard asks before an agent uses them, Auto refuses)\n\n"), "{out}");
    assert!(out.contains("type.ruby             new in 0.10.0, \"remove\" — Ruby…\n"), "{out}");
    assert!(out.contains("variable.loadLibrary  new in 0.10.0, \"load\" — Load Variable Library…\n"), "{out}");
    let commands = s.ok(&["app", "vectorcraft", "commands", "--filter", "variable"]);
    assert!(
        commands.contains("risky    variable.loadLibrary  Load Variable Library… — is new and not reviewed yet: new in 0.10.0 and not reviewed yet"),
        "{commands}"
    );

    // `craftcrew updates`: the line under the table, the commands, the warning.
    let url = write_releases(&s.tmp.path().join("releases"), release_fixture).unwrap();
    s.ok(&["config", "set", "updates.release_url", &url]);
    let out = s.ok(&["updates"]);
    assert!(out.contains("\nVectorCraft: New in 0.10.0: 3 new, 1 removed, 0 changed (since 0.9.0); 2 waiting for review\n"), "{out}");
    assert!(
        out.contains(
            "  to review: variable.loadLibrary (load, new in 0.10.0); `craftcrew app vectorcraft review variable.loadLibrary --as edit|risky`\n"
        ),
        "{out}"
    );
    assert!(out.contains("  warning: documented risky command `file.revert` no longer exists in VectorCraft 0.10.0\n"), "{out}");

    // Reviewed once, for every version; forgotten again.
    assert_eq!(
        s.ok(&["app", "vectorcraft", "review", "type.ruby", "--as", "risky"]),
        "VectorCraft: `type.ruby` is risky from now on: Standard asks, Auto refuses.\n"
    );
    let waiting: Vec<Value> = serde_json::from_str(&s.ok(&["app", "vectorcraft", "unreviewed", "--json"])).unwrap();
    assert_eq!(waiting.iter().map(|u| u["id"].as_str().unwrap()).collect::<Vec<_>>(), ["variable.loadLibrary"]);
    assert_eq!(db(&s).with(|c| list_reviews(c, CraftApp::VectorCraft)).unwrap().get("type.ruby"), Some(&ReviewVerdict::Risky));
    let commands = s.ok(&["app", "vectorcraft", "commands", "--filter", "ruby"]);
    assert!(commands.contains("risky    type.ruby  Ruby… — you marked it risky"), "{commands}");
    s.ok(&["app", "vectorcraft", "review", "--reset", "type.ruby"]);
    assert!(s.ok(&["app", "vectorcraft", "unreviewed"]).contains("2 waiting for review"));
    let e = s.craftcrew(&["app", "vectorcraft", "review", "file.close", "--as", "edit"]);
    assert!(
        String::from_utf8_lossy(&e.stderr)
            .contains("`file.close` is classified by docs/APPS.md (risky); a review applies only to commands the rules do not know"),
        "{e:?}"
    );
    let reviews: Vec<String> = db(&s)
        .with(|c| list_audit(c, Some("command_review"), None))
        .unwrap()
        .iter()
        .map(|a| a.details["command"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(reviews, ["type.ruby", "type.ruby"]);
    s.ok(&["apps", "stop", "vectorcraft"]);
}

#[test]
fn a_command_waiting_for_review_is_asked_about_until_allowed_for_good() {
    let s = updated();
    let task = new_task(&s, PermissionMode::Standard);
    let call = call_in_background(agent(&s, &task), "app_execute", json!({"app": "vectorcraft", "command": "variable.loadLibrary"}));
    let a = wait_pending(&s);
    assert_eq!(a.action, "variable.loadLibrary");
    assert_eq!(a.reason.as_deref(), Some("VectorCraft wants to use `variable.loadLibrary`, new in 0.10.0 and not reviewed yet"));
    assert!(a.about_unreviewed());
    assert!(!executed(&s).contains(&"variable.loadLibrary".to_owned()), "nothing done before the answer");
    let answer = s.ok(&["approve", &a.id.to_string(), "--always-command"]);
    assert!(answer.starts_with(&format!("#{}: allowed", a.id)), "{answer}");
    let (r, client) = call.join().unwrap();
    assert!(!r.is_error, "{}", text(&r));
    assert_eq!(db(&s).with(|c| list_reviews(c, CraftApp::VectorCraft)).unwrap().get("variable.loadLibrary"), Some(&ReviewVerdict::Edit));

    // An edit now: no question, in this task or another.
    let mut client = client;
    let again = client.call_tool("app_execute", json!({"app": "vectorcraft", "command": "variable.loadLibrary"})).unwrap();
    assert!(!again.is_error, "{}", text(&again));
    assert_eq!(executed(&s).iter().filter(|c| *c == "variable.loadLibrary").count(), 2);

    // The other one, as a step of a batch: asked about too; denied, nothing is done.
    let call = call_in_background(
        client,
        "app_execute",
        json!({"app": "vectorcraft", "command": "command.batch", "params": {"commands": [{"command": "brush.move"}, {"command": "type.ruby"}]}}),
    );
    let a = wait_pending(&s);
    assert_eq!(a.reason.as_deref(), Some("VectorCraft wants to use `type.ruby`, new in 0.10.0 and not reviewed yet"));
    s.ok(&["approve", &a.id.to_string(), "--deny"]);
    let (r, _) = call.join().unwrap();
    assert!(r.is_error && text(&r).contains("The user did not allow this"), "{}", text(&r));
    assert!(!executed(&s).contains(&"command.batch".to_owned()));
    assert!(!db(&s).with(|c| list_reviews(c, CraftApp::VectorCraft)).unwrap().contains_key("type.ruby"), "Deny records nothing");

    // Auto refuses it without asking; Dangerously skip permissions allows it.
    let mut auto = agent(&s, &new_task(&s, PermissionMode::Auto));
    let r = auto.call_tool("app_execute", json!({"app": "vectorcraft", "command": "type.ruby"})).unwrap();
    assert!(r.is_error, "{}", text(&r));
    assert!(
        text(&r).contains(
            "VectorCraft wants to use `type.ruby`, new in 0.10.0 and not reviewed yet — in Auto mode risky actions are denied without asking"
        ),
        "{}",
        text(&r)
    );
    let mut dangerous = agent(&s, &new_task(&s, PermissionMode::Dangerous));
    let r = dangerous.call_tool("app_execute", json!({"app": "vectorcraft", "command": "type.ruby"})).unwrap();
    assert!(!r.is_error, "{}", text(&r));
    assert!(executed(&s).contains(&"type.ruby".to_owned()));
    s.ok(&["apps", "stop", "vectorcraft", "--force"]);
}

/// A list read headless from the CLI has no window commands (`"ui": true`), so compared with the
/// app's own list they looked removed: `app.read_commands` (the Updates screen's "Read the full
/// list from …") starts the app, reads its whole list and compares again, and the warning goes.
#[test]
fn a_headless_list_does_not_lose_the_window_commands() {
    use craftcrew_core::repo::{Capabilities, CommandsSource, put_capabilities, put_summary};
    use craftcrew_proto::ipc::WhatsNew;
    let (s, apps, _) = sandbox_with_apps();
    let mut list = fixture_commands(CraftApp::VectorCraft);
    list.retain(|c| c["id"] != "app.quit");
    list.push(json!({"id": "app.quit", "label": "Quit VectorCraft", "menu": null, "params": null, "enabled": true, "ui": true}));
    let bundle = make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    set_fake_bundle_commands(&bundle, &list).unwrap();
    s.ok(&["daemon", "--stop"]);
    s.ok(&["daemon"]);
    s.ok(&["apps", "start", "vectorcraft"]);
    s.ok(&["apps", "stop", "vectorcraft"]);
    make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.10.0").unwrap();
    set_fake_bundle_commands(&bundle, &list).unwrap();
    // 0.10.0 known only headless (as right after an update), with the summary an older CraftCrew
    // made of it: `app.quit` "gone".
    let headless: Vec<Value> = list.iter().filter(|c| c["ui"] != true).cloned().collect();
    let caps = Capabilities {
        app: CraftApp::VectorCraft,
        version: "0.10.0".into(),
        commands: Value::Array(headless),
        tools: None,
        fetched_at: 1,
        source: CommandsSource::Cli,
    };
    let stale = json!({"previous": "0.9.0", "informative": false, "added": [], "removed": ["app.quit"], "changed": [], "suspicious": [],
        "removed_documented": ["app.quit"]});
    db(&s).with(|c| put_capabilities(c, &caps).and_then(|()| put_summary(c, CraftApp::VectorCraft, "0.10.0", &stale))).unwrap();
    let client = craftcrew_ipc::Client::connect(&s.socket()).unwrap();
    let before: Vec<WhatsNew> = client.call("app.whats_new", &json!({"app": "vectorcraft"})).unwrap();
    assert!(before[0].headless && before[0].warnings().len() == 1, "{before:?}");

    // Read from the app (started for it): the whole list, compared again; nothing is gone.
    let after: Vec<WhatsNew> = client.call("app.read_commands", &json!({"app": "vectorcraft"})).unwrap();
    let news = &after[0];
    assert!(!news.headless, "{news:?}");
    assert!(news.warnings().is_empty() && news.summary.removed.is_empty(), "{news:?}");
    assert!(s.ok(&["apps", "status", "vectorcraft"]).starts_with("VectorCraft: running with the channel"));
    s.ok(&["apps", "stop", "vectorcraft"]);
}
