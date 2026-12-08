//! `craftcrew mcp`: CraftCrew as an MCP server for the user's own Claude. Over stdio, as Claude
//! Code would: hand a task (with a material folder) to CraftCrew, follow it through an approval,
//! get its result with the last screenshot, continue it; run a recipe; the errors the model reads.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Stdio};
use std::time::{Duration, Instant};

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
    // The audit says through what the answer came: this server, not the window or the command.
    let audit: Vec<Value> = serde_json::from_str(&s.ok(&["audit", "--json"])).unwrap();
    let decided = audit.iter().find(|r| r["action"] == "approval").unwrap();
    assert_eq!((decided["details"]["decision"].as_str(), decided["details"]["by"].as_str()), (Some("approved"), Some("craftcrew-mcp")), "{decided}");
    assert!(s.ok(&["audit"]).contains("vectorcraft file.close → approved · by craftcrew-mcp"));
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

/// `craftcrew mcp` as a process with its two pipes: messages can be sent while an answer is
/// still awaited, which `StdioClient` (one request at a time) cannot do.
struct Raw {
    child: Child,
    stdin: Option<ChildStdin>,
    stdout: BufReader<ChildStdout>,
}

impl Raw {
    fn start(s: &Sandbox) -> Self {
        let mut child = s.command(&["mcp"]).env("CRAFTCREW_MCP_PROGRESS_MS", "100").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        let stdin = child.stdin.take();
        let stdout = BufReader::new(child.stdout.take().unwrap());
        let mut raw = Self { child, stdin, stdout };
        raw.send(&json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {"protocolVersion": "2025-11-25", "capabilities": {},
            "clientInfo": {"name": "test", "version": "1"}}}));
        let init = raw.next();
        assert_eq!(init["result"]["protocolVersion"], "2025-11-25", "{init}");
        raw.send(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
        raw
    }

    fn send(&mut self, message: &Value) {
        let stdin = self.stdin.as_mut().unwrap();
        stdin.write_all(format!("{message}\n").as_bytes()).unwrap();
        stdin.flush().unwrap();
    }

    fn next(&mut self) -> Value {
        let mut line = String::new();
        assert!(self.stdout.read_line(&mut line).unwrap() > 0, "the server closed its output");
        serde_json::from_str(&line).unwrap()
    }

    /// The messages up to and including the response to `id`.
    fn until(&mut self, id: u64) -> Vec<Value> {
        let mut seen = Vec::new();
        loop {
            let message = self.next();
            let found = message["id"] == json!(id);
            seen.push(message);
            if found {
                return seen;
            }
        }
    }

    fn call(&mut self, id: u64, tool: &str, arguments: Value, token: Option<&str>) {
        let mut params = json!({"name": tool, "arguments": arguments});
        if let Some(token) = token {
            params["_meta"] = json!({"progressToken": token});
        }
        self.send(&json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": params}));
    }

    /// Close its input; the process ends by itself.
    fn close(mut self) -> std::process::ExitStatus {
        drop(self.stdin.take());
        self.child.wait().unwrap()
    }
}

fn result_json(message: &Value) -> Value {
    assert_eq!(message["result"]["isError"], false, "{message}");
    serde_json::from_str(message["result"]["content"][0]["text"].as_str().unwrap()).unwrap()
}

#[test]
fn the_server_answers_while_a_tool_waits() {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    // The agent prints nothing until the test lets it: the task stays `running`.
    let go = s.tmp.path().join("go");
    s.craftcrew(&["daemon", "--stop"]);
    let out = s.command(&["daemon"]).env("FAKE_WAIT_FILE", &go).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let mut c = Raw::start(&s);

    c.call(1, "run_task", json!({"prompt": "Draw a logo", "apps": ["vectorcraft"], "agent": "claude"}), None);
    let started = c.until(1);
    let id = result_json(started.last().unwrap())["tasks"][0]["id"].as_str().unwrap().to_owned();

    // A wait of ten minutes: `ping` and another tool are answered meanwhile, and the request,
    // which carries a progress token, is told what the task is doing.
    let asked = Instant::now();
    c.call(2, "task_status", json!({"id": id, "wait_seconds": 600}), Some("follow-1"));
    c.send(&json!({"jsonrpc": "2.0", "id": 3, "method": "ping"}));
    let seen = c.until(3);
    assert!(seen.iter().all(|m| m["id"] != 2), "the wait has not ended: {seen:?}");
    assert_eq!(seen.last().unwrap(), &json!({"jsonrpc": "2.0", "id": 3, "result": {}}));
    c.call(4, "list_tasks", json!({"limit": 5}), None);
    let seen = c.until(4);
    assert!(seen.iter().all(|m| m["id"] != 2), "{seen:?}");
    assert!(result_json(seen.last().unwrap()).as_array().unwrap().iter().any(|t| t["id"] == json!(id)));
    let mut progress = Vec::new();
    while progress.len() < 2 {
        let message = c.next();
        assert_eq!(message["method"], "notifications/progress", "{message}");
        assert_eq!(message["params"]["progressToken"], "follow-1");
        let said = message["params"]["message"].as_str().unwrap().to_owned();
        assert!(said.starts_with(&format!("task {id}: ")) && said.ends_with(" s"), "{said}");
        progress.push(message["params"]["progress"].as_u64().unwrap());
    }
    assert!(progress[1] > progress[0], "{progress:?}");

    // Cancelled: the wait ends at once and sends no response; the task itself goes on.
    c.send(&json!({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {"requestId": 2, "reason": "the user moved on"}}));
    c.call(5, "task_status", json!({"id": id}), None);
    let seen = c.until(5);
    assert!(seen.iter().all(|m| m["id"] != 2), "a cancelled request gets no response: {seen:?}");
    assert_eq!(result_json(seen.last().unwrap())["state"], "running");
    assert!(asked.elapsed() < Duration::from_secs(60), "nothing waited the ten minutes: {:?}", asked.elapsed());

    // A wait without a token gets no notifications, and ends when the task does.
    c.call(6, "task_status", json!({"id": id, "wait_seconds": 600}), None);
    std::thread::sleep(Duration::from_millis(400));
    std::fs::write(&go, "").unwrap();
    let seen = c.until(6);
    assert_eq!(seen.len(), 1, "{seen:?}");
    assert_eq!(result_json(&seen[0])["state"], "done");

    // The two corrections: a tool that does not exist is the client's mistake (-32602), and the
    // revision of November 2025 is answered with itself (checked when the session started).
    c.call(7, "no_such_tool", json!({}), None);
    let unknown = c.until(7).pop().unwrap();
    assert_eq!(unknown["error"]["code"], -32602, "{unknown}");
    assert!(unknown["error"]["message"].as_str().unwrap().contains("unknown tool `no_such_tool`"), "{unknown}");

    // The client goes away while a tool waits: the server ends by itself.
    c.call(8, "task_status", json!({"id": id, "wait_seconds": 0}), None);
    c.until(8);
    let closing = Instant::now();
    assert!(c.close().success());
    assert!(closing.elapsed() < Duration::from_secs(10), "{:?}", closing.elapsed());
}

/// While a session's message works, the tools say how far it is, in the words `craftcrew
/// session list` prints: the list of sessions, the message, and the status of its task.
#[test]
fn a_working_session_says_how_far_it_is() {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    // The agent prints nothing until the test lets it.
    let go = s.tmp.path().join("go");
    s.craftcrew(&["daemon", "--stop"]);
    let out = s.command(&["daemon"]).env("FAKE_WAIT_FILE", &go).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let mut c = StdioClient::start(Path::new(BIN), ["mcp"], &s.env(), Duration::from_secs(120)).unwrap();

    let sent =
        json_of(&c.call_tool("session_send", json!({"prompt": "A logo", "apps": ["vectorcraft"], "agent": "claude", "wait_seconds": 0})).unwrap());
    let (session, task) = (sent["session"].as_str().unwrap().to_owned(), sent["task"].as_str().unwrap().to_owned());
    assert_eq!(sent["message"]["open"], true, "{sent}");
    // The task starts in a moment; then its part is named with what it does.
    let started = std::time::Instant::now();
    let message = loop {
        let message = json_of(&c.call_tool("session_message", json!({"session": session})).unwrap());
        if message["progress"]["parts"][0]["state"] == "running" {
            break message;
        }
        assert!(started.elapsed() < Duration::from_secs(20), "{message}");
        std::thread::sleep(Duration::from_millis(50));
    };
    let lines = message["progress"]["lines"].as_array().unwrap();
    assert_eq!((message["progress"]["done"].as_u64(), message["progress"]["total"].as_u64(), lines.len()), (Some(0), Some(1), 1), "{message}");
    let printed = s.ok(&["session", "list"]);
    assert!(printed.contains(lines[0].as_str().unwrap()), "the same words as the terminal's: {printed}\n{message}");

    let listed = json_of(&c.call_tool("list_sessions", json!({})).unwrap());
    let one = &listed["sessions"][0];
    assert_eq!((one["session"].as_str(), one["progress"]["total"].as_u64()), (Some(session.as_str()), Some(1)), "{listed}");
    assert_eq!(one["progress"]["lines"].as_array().map(Vec::len), Some(1), "{listed}");
    assert!(one["progress"].get("parts").is_none(), "the list stays short: {listed}");
    let status = json_of(&c.call_tool("task_status", json!({"id": task})).unwrap());
    assert_eq!((status["state"].as_str(), status["progress"]["parts"][0]["task"].as_str()), (Some("running"), Some(task.as_str())), "{status}");
    assert_eq!(status["progress"]["lines"].as_array().map(Vec::len), Some(1), "{status}");

    // Done: nothing is in progress any more.
    std::fs::write(&go, "").unwrap();
    let done = json_of(&c.call_tool("session_message", json!({"session": session, "wait_seconds": 60})).unwrap());
    assert_eq!(done["open"], false, "{done}");
    assert!(done["progress"]["parts"].as_array().is_none_or(Vec::is_empty), "{done}");
    let status = json_of(&c.call_tool("task_status", json!({"id": task})).unwrap());
    assert!(status.get("progress").is_none(), "{status}");
    let listed = json_of(&c.call_tool("list_sessions", json!({})).unwrap());
    assert!(listed["sessions"][0].get("progress").is_none(), "{listed}");
    c.close();
}
