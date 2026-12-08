//! `craftcrew mcp`: CraftCrew as an MCP server for the user's own Claude. Over stdio, as Claude
//! Code would: hand a task (with a material folder) to CraftCrew, follow it through an approval,
//! get its result with the last screenshot, continue it; run a recipe; the errors the model reads.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::path::Path;
use std::time::Duration;

use common::{BIN, Sandbox, sandbox_with_apps};
use craftcrew_mcp::{StdioClient, ToolResult};
use craftcrew_proto::CraftApp;
use craftcrew_testkit::make_fake_app_bundle;
use serde_json::{Value, json};

fn text(r: &ToolResult) -> String {
    r.content.iter().filter_map(|c| c["text"].as_str()).collect::<Vec<_>>().join("\n")
}

fn json_of(r: &ToolResult) -> Value {
    assert!(!r.is_error, "{}", text(r));
    serde_json::from_str(&text(r)).unwrap()
}

/// VectorCraft installed; every agent takes a screenshot and closes the document (risky: in the
/// standard mode it waits for an approval).
fn lab() -> (Sandbox, StdioClient) {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    s.craftcrew(&["daemon", "--stop"]);
    let calls = json!([
        {"tool": "app_screenshot", "arguments": {"app": "vectorcraft"}},
        {"tool": "app_execute", "arguments": {"app": "vectorcraft", "command": "file.close"}}
    ]);
    let out = s.command(&["daemon"]).env("FAKE_MCP_CALLS", calls.to_string()).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let client = StdioClient::start(Path::new(BIN), ["mcp"], &s.env(), Duration::from_secs(120)).unwrap();
    (s, client)
}

#[test]
fn a_task_handed_over_and_followed() {
    let (s, mut c) = lab();
    let names: Vec<String> = c.list_tools().unwrap().iter().map(|t| t["name"].as_str().unwrap().to_owned()).collect();
    for tool in [
        "apps_status",
        "run_task",
        "task_status",
        "task_result",
        "continue_task",
        "cancel_task",
        "list_tasks",
        "list_recipes",
        "run_recipe",
        "recipe_status",
        "transfer",
        "list_approvals",
        "decide_approval",
        "session_send",
        "session_phases",
        "decide_phase",
    ] {
        assert!(names.contains(&tool.to_owned()), "{tool} in {names:?}");
    }
    let apps = json_of(&c.call_tool("apps_status", json!({})).unwrap());
    assert!(apps.as_array().unwrap().iter().any(|a| a["app"] == "vectorcraft" && a["installed"] == true), "{apps}");

    // What the model reads when something is missing.
    let r = c.call_tool("run_task", json!({"prompt": "Draw a logo"})).unwrap();
    assert!(r.is_error && text(&r).contains("name the apps"), "{}", text(&r));

    // Handed over with its material; it stops at the approval.
    let material = s.tmp.path().join("Pictures/Concert");
    std::fs::create_dir_all(&material).unwrap();
    std::fs::write(material.join("logo.svg"), "<svg/>").unwrap();
    let started = json_of(
        &c.call_tool("run_task", json!({"prompt": "Make a poster", "apps": ["vectorcraft"], "folders": [material], "wait_seconds": 60})).unwrap(),
    );
    let task = &started["tasks"][0];
    let id = task["id"].as_str().unwrap().to_owned();
    assert_eq!(task["state"], "waiting_approval", "{started}");
    assert_eq!(task["folders"], json!([material.canonicalize().unwrap()]));
    let waiting = &task["waiting_for_approval"][0];
    assert_eq!((waiting["app"].as_str(), waiting["action"].as_str()), (Some("vectorcraft"), Some("file.close")), "{task}");
    let approvals = json_of(&c.call_tool("list_approvals", json!({})).unwrap());
    assert_eq!(approvals[0]["task"], json!(id));
    // The user said yes.
    let r = c.call_tool("decide_approval", json!({"id": waiting["id"], "decision": "approve"})).unwrap();
    assert_eq!(json_of(&r)["decision"], "approved");
    let done = json_of(&c.call_tool("task_status", json!({"id": id, "wait_seconds": 60})).unwrap());
    assert_eq!(done["state"], "done", "{done}");
    assert!(done["final_text"].as_str().unwrap().contains("Called 2 MCP tool(s)"), "{done}");
    assert_eq!(done["screenshots"].as_array().unwrap().len(), 1, "{done}");

    // The result with the last screenshot as an image.
    let result = c.call_tool("task_result", json!({"id": id})).unwrap();
    assert!(!result.is_error);
    let image = result.content.iter().find(|b| b["type"] == "image").unwrap();
    assert_eq!(image["mimeType"], "image/png");
    assert!(!image["data"].as_str().unwrap().is_empty());
    let listed = json_of(&c.call_tool("list_tasks", json!({"limit": 5})).unwrap());
    assert!(listed.as_array().unwrap().iter().any(|t| t["id"] == json!(id)), "{listed}");

    // Continued in the same session; denied this time.
    let next = json_of(&c.call_tool("continue_task", json!({"id": id, "prompt": "A square version", "wait_seconds": 60})).unwrap());
    let child = &next["tasks"][0];
    assert_eq!((child["parent"].as_str(), child["state"].as_str()), (Some(id.as_str()), Some("waiting_approval")), "{next}");
    let r = c.call_tool("decide_approval", json!({"id": child["waiting_for_approval"][0]["id"], "decision": "deny"})).unwrap();
    assert_eq!(json_of(&r)["decision"], "denied");
    let ended = json_of(&c.call_tool("task_status", json!({"id": child["id"], "wait_seconds": 60})).unwrap());
    assert!(matches!(ended["state"].as_str(), Some("done" | "failed")), "{ended}");
    let r = c.call_tool("task_status", json!({"id": "nope00"})).unwrap();
    assert!(r.is_error && text(&r).contains("nope00"), "{}", text(&r));
    c.close();
}

#[test]
fn recipes_through_mcp() {
    let (s, mut c) = lab();
    let listed = json_of(&c.call_tool("list_recipes", json!({})).unwrap());
    let keys: Vec<&str> = listed.as_array().unwrap().iter().filter_map(|r| r["recipe"].as_str()).collect();
    assert!(keys.contains(&"better-of-two") && keys.contains(&"raw-to-pdf"), "{keys:?}");
    let r = c.call_tool("run_recipe", json!({"recipe": "nope"})).unwrap();
    assert!(r.is_error && text(&r).contains("no recipe \"nope\"") && text(&r).contains("better-of-two"), "{}", text(&r));

    // The user's recipe, its step in dangerous mode: nothing is asked.
    std::fs::create_dir_all(s.home().join("recipes")).unwrap();
    std::fs::write(
        s.home().join("recipes/hello.toml"),
        "name = \"Hello\"\n\n[vars.what]\ndefault = \"a logo\"\n\n[[steps]]\nid = \"draw\"\nkind = \"agent\"\napps = [\"vectorcraft\"]\nprompt = \"Draw {{vars.what}}\"\npermission = \"dangerous\"\n",
    )
    .unwrap();
    let run = json_of(&c.call_tool("run_recipe", json!({"recipe": "hello", "vars": {"what": "a star"}, "wait_seconds": 60})).unwrap());
    assert_eq!(run["state"], "done", "{run}");
    assert_eq!((run["steps"][0]["step"].as_str(), run["steps"][0]["state"].as_str()), (Some("draw"), Some("done")), "{run}");
    let again = json_of(&c.call_tool("recipe_status", json!({"id": run["id"]})).unwrap());
    assert_eq!(again["name"], "Hello");
    c.close();
}

#[test]
fn work_in_phases_through_mcp() {
    use common::{claude_run, plan_answer, plan_phase, report_answer, sandbox_answering};
    let phases = json!([plan_phase("logo", &["vectorcraft"]), plan_phase("poster", &["photocraft"])]);
    let s = sandbox_answering(&[
        claude_run("plan-1", &plan_answer(phases), true),
        claude_run("w-1", &report_answer("The logo is drawn.", &["The dark version"], &["vectorcraft/v1/logo.svg"]), true),
        claude_run("w-2", &report_answer("The poster.", &[], &[]), true),
    ]);
    let mut c = StdioClient::start(Path::new(BIN), ["mcp"], &s.env(), Duration::from_secs(120)).unwrap();
    let tools = c.list_tools().unwrap();
    let decide = tools.iter().find(|t| t["name"] == "decide_phase").unwrap();
    assert!(decide["description"].as_str().unwrap().contains("Ask the user before deciding, unless they told you to decide."), "{decide}");

    // The auto modes go with plan_first only.
    let r = c.call_tool("session_send", json!({"prompt": "A logo", "auto_accept": true})).unwrap();
    assert!(r.is_error && text(&r).contains("go with plan_first"), "{}", text(&r));
    // In phases: it stops at the plan.
    let sent = json_of(
        &c.call_tool(
            "session_send",
            json!({"prompt": "A fox logo and a poster", "apps": ["vectorcraft", "photocraft"], "agent": "claude", "plan_first": true, "wait_seconds": 60}),
        )
        .unwrap(),
    );
    let session = sent["session"].as_str().unwrap().to_owned();
    let project = &sent["project"];
    assert_eq!(project["state"], "plan_review", "{sent}");
    assert_eq!(project["plan"]["phases"].as_array().unwrap().len(), 2);
    assert!(project["next"].as_str().unwrap().contains("decide_phase with target \"plan\""), "{project}");

    // Approved; it stops again at phase 1's report, its files as full paths.
    let p = json_of(&c.call_tool("decide_phase", json!({"session": session, "target": "plan", "decision": "approve", "wait_seconds": 60})).unwrap());
    assert_eq!(p["state"], "phase_review", "{p}");
    let report = &p["phases"][0]["report"];
    assert_eq!(report["not_done"], json!(["The dark version"]));
    let file = report["files"][0].as_str().unwrap();
    assert!(file.ends_with(&format!("{session}/vectorcraft/v1/logo.svg")) && Path::new(file).is_absolute(), "{file}");
    assert!(p["next"].as_str().unwrap().contains("phase 1"), "{p}");
    let r = c.call_tool("decide_phase", json!({"session": session, "target": 1, "decision": "improve"})).unwrap();
    assert!(r.is_error && text(&r).contains("improve needs a `comment`"), "{}", text(&r));

    // Approved without Auto-next: `next` starts phase 2.
    let p = json_of(&c.call_tool("decide_phase", json!({"session": session, "target": "1", "decision": "approve"})).unwrap());
    assert_eq!((p["state"].as_str(), p["next"].as_str().map(|n| n.contains("\"next\""))), (Some("phase_review"), Some(true)), "{p}");
    let p = json_of(&c.call_tool("decide_phase", json!({"session": session, "decision": "next", "wait_seconds": 60})).unwrap());
    assert_eq!((p["state"].as_str(), p["phases"][1]["state"].as_str()), (Some("phase_review"), Some("review")), "{p}");
    let seen = json_of(&c.call_tool("session_phases", json!({"session": session})).unwrap());
    assert_eq!(seen["phases"][1]["report"]["summary"], "The poster.");
    let p = json_of(&c.call_tool("decide_phase", json!({"session": session, "target": 2, "decision": "approve"})).unwrap());
    assert_eq!(p["state"], "done", "{p}");
    // A daemon's refusal reaches the model as text.
    let r = c.call_tool("decide_phase", json!({"session": session, "target": 9, "decision": "approve"})).unwrap();
    assert!(r.is_error && text(&r).contains("there is no phase 9"), "{}", text(&r));
    c.close();
}

/// The server lives as long as its MCP client; the daemon may be stopped, replaced or gone in
/// between. The next tool call connects again (starting the daemon when none runs) and answers
/// as if nothing had happened.
#[test]
fn the_server_connects_again_after_the_daemon_restarts() {
    let (s, mut c) = lab();
    let before = json_of(&c.call_tool("apps_status", json!({})).unwrap());
    let first = s.daemon_pid().unwrap();

    // Stopped and started again by someone else.
    s.ok(&["daemon", "--stop"]);
    s.ok(&["daemon"]);
    let second = s.daemon_pid().unwrap();
    assert_ne!(first, second);
    let after = c.call_tool("apps_status", json!({})).unwrap();
    assert!(!after.is_error, "the second call answers normally: {}", text(&after));
    assert_eq!(json_of(&after), before);

    // Stopped and not started: the server starts it, as any `craftcrew` command would.
    s.ok(&["daemon", "--stop"]);
    assert_eq!(s.daemon_pid(), None);
    let listed = c.call_tool("list_tasks", json!({})).unwrap();
    assert!(!listed.is_error, "{}", text(&listed));
    let third = s.daemon_pid().expect("the server started the daemon");
    assert_ne!(second, third);

    // A call that does something is carried out once, on the new daemon.
    s.ok(&["daemon", "--stop"]);
    s.ok(&["daemon"]);
    let started = json_of(&c.call_tool("run_task", json!({"prompt": "Draw a logo", "apps": ["vectorcraft"], "agent": "claude"})).unwrap());
    let id = started["tasks"][0]["id"].as_str().unwrap_or_else(|| panic!("{started}")).to_owned();
    let tasks = json_of(&c.call_tool("list_tasks", json!({})).unwrap());
    assert_eq!(tasks.as_array().unwrap().iter().filter(|t| t["id"] == id.as_str()).count(), 1, "{tasks}");
    assert_eq!(tasks.as_array().unwrap().len(), 1, "started once: {tasks}");
    let ended = json_of(&c.call_tool("task_status", json!({"id": id, "wait_seconds": 60})).unwrap());
    assert_eq!(ended["state"], "done", "{ended}");
}
