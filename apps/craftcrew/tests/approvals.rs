//! Approvals of risky actions end to end: an agent's call through `craftcrew mcp --task` waits until the
//! user answers (`craftcrew approve`, or the question in a terminal), or until `approval_timeout_s`.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use common::{BIN, Sandbox, sandbox_with_apps};
use craftcrew_core::db::Db;
use craftcrew_core::repo::{NewTask, get_task, insert_task, list_approvals, list_audit};
use craftcrew_ipc::Client;
use craftcrew_mcp::{StdioClient, ToolResult};
use craftcrew_proto::ipc::{ApprovalInfo, Push};
use craftcrew_proto::{AgentKind, ApprovalDecision, CraftApp, PermissionMode, TaskKind, TaskState};
use craftcrew_testkit::make_fake_app_bundle;
use serde_json::{Value, json};

fn db(s: &Sandbox) -> Db {
    Db::open(s.home().join("craftcrew.db")).unwrap()
}

fn new_task(s: &Sandbox) -> String {
    new_task_in(s, PermissionMode::Standard)
}

fn new_task_in(s: &Sandbox, permission: PermissionMode) -> String {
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

fn lab() -> (Sandbox, String) {
    let (s, apps, _) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    s.ok(&["daemon", "--stop"]); // the next start gets FAKE_CRAFT_LOG
    // Started before the task is added: a daemon starting marks running tasks as interrupted.
    s.ok(&["daemon"]);
    let task = new_task(&s);
    (s, task)
}

/// An agent's MCP session; `call` runs on a thread of its own (it waits for the approval).
struct Agent {
    client: StdioClient,
}

impl Agent {
    fn new(s: &Sandbox, task: &str) -> Self {
        let client = StdioClient::start(Path::new(BIN), ["mcp", "--task", task], &s.env(), Duration::from_secs(60)).unwrap();
        Self { client }
    }

    fn call_in_background(mut self, tool: &'static str, args: Value) -> JoinHandle<(ToolResult, Agent)> {
        std::thread::spawn(move || {
            let r = self.client.call_tool(tool, args).unwrap();
            (r, self)
        })
    }
}

fn pending(s: &Sandbox) -> Vec<ApprovalInfo> {
    serde_json::from_str(&s.ok(&["approvals", "--json"])).unwrap()
}

fn wait_pending(s: &Sandbox) -> ApprovalInfo {
    let started = Instant::now();
    loop {
        if let Some(a) = pending(s).into_iter().next() {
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

fn audit_decisions(s: &Sandbox) -> Vec<(String, String)> {
    let mut rows = db(s).with(|c| list_audit(c, Some("approval"), None)).unwrap();
    rows.reverse();
    rows.iter().map(|r| (r.details["decision"].as_str().unwrap_or("").to_owned(), r.details["by"].as_str().unwrap_or("").to_owned())).collect()
}

#[test]
fn allowed_the_call_goes_on() {
    let (s, task) = lab();
    let agent = Agent::new(&s, &task);
    // Someone listening, like the desktop app.
    let listener = Client::connect(&s.socket()).unwrap();
    let pushes = listener.subscribe().unwrap();

    let call = agent.call_in_background("app_execute", json!({"app": "vectorcraft", "command": "file.close"}));
    let a = wait_pending(&s);
    assert_eq!((a.subject.app(), a.action.as_str(), a.task_id.as_str()), (Some(CraftApp::VectorCraft), "file.close", task.as_str()));
    assert_eq!(a.reason.as_deref(), Some("close the document without saving (`file.close`)"));
    assert_eq!(db(&s).with(|c| get_task(c, &task)).unwrap().unwrap().state, TaskState::WaitingApproval);
    // Events of the task come too; the approval is among them.
    let approval = std::iter::from_fn(|| pushes.recv_timeout(Duration::from_secs(5)).ok()).find(|p| matches!(p, Push::Approval(_)));
    assert!(matches!(&approval, Some(Push::Approval(r)) if r.id == a.id), "{approval:?}");
    assert!(!executed(&s).contains(&"file.close".to_owned()), "nothing done before the answer");
    let listed = s.ok(&["approvals"]);
    assert!(
        listed.contains(&format!("#{}", a.id)) && listed.contains("close the document without saving") && listed.contains("— waiting"),
        "{listed}"
    );

    let answer = s.ok(&["approve", &a.id.to_string()]);
    assert!(answer.starts_with(&format!("#{}: allowed — VectorCraft: close the document without saving", a.id)), "{answer}");
    // Decided: the task works again by the time the answer is back, not a moment later.
    assert_eq!(db(&s).with(|c| get_task(c, &task)).unwrap().unwrap().state, TaskState::Running);
    let (r, agent) = call.join().unwrap();
    assert!(!r.is_error, "{}", text(&r));
    assert!(executed(&s).contains(&"file.close".to_owned()));
    assert_eq!(db(&s).with(|c| get_task(c, &task)).unwrap().unwrap().state, TaskState::Running);
    assert_eq!(audit_decisions(&s), [("approved".to_owned(), "craftcrew".to_owned())]);
    // Answered once: a second answer is refused.
    let again = s.craftcrew(&["approve", &a.id.to_string(), "--deny"]);
    assert!(String::from_utf8_lossy(&again.stderr).contains(&format!("approval #{} is already decided (approved)", a.id)), "{again:?}");
    agent.client.close();
}

/// `craftcrew` run by a task's agent (it inherits `CRAFTCREW_TASK`) does not answer the task's
/// own request, change the settings or ask for Dangerous mode; run by the agent of a task in
/// Dangerous mode it does, and the audit says whose it was.
#[test]
fn an_agent_does_not_answer_its_own_request() {
    let (s, task) = lab();
    // The agent's bridge carries the variable too, as everything the agent starts.
    let mut env = s.env();
    env.push(("CRAFTCREW_TASK".to_owned(), task.clone()));
    let client = StdioClient::start(Path::new(BIN), ["mcp", "--task", &task], &env, Duration::from_secs(60)).unwrap();
    let call = Agent { client }.call_in_background("app_execute", json!({"app": "vectorcraft", "command": "file.close"}));
    let a = wait_pending(&s);
    let id = a.id.to_string();
    let under = |task: &str, args: &[&str]| s.command(args).env("CRAFTCREW_TASK", task).output().unwrap();
    let refused = |args: &[&str], what: &str| {
        let out = under(&task, args);
        let said = String::from_utf8_lossy(&out.stderr).into_owned();
        assert_eq!(out.status.code(), Some(1), "{args:?}: {out:?}");
        assert!(
            said.contains(&format!(
                "this was started by the agent of task {task}, which runs in Standard mode: an agent does not {what} for itself."
            )),
            "{args:?}: {said}"
        );
        said
    };
    let said = refused(&["approve", &id], "decide an approval");
    assert!(said.contains("The user decides, in the window or with `craftcrew approve`."), "{said}");
    refused(&["approve", &id, "--always"], "decide an approval");
    refused(&["config", "set", "default_permission", "dangerous"], "change CraftCrew's settings");
    refused(&["config", "set", "approval_timeout_s", "1"], "change CraftCrew's settings");
    refused(&["permissions"], "ask which mode other work would get");
    refused(&["run", "Close it", "--apps", "vectorcraft", "--dangerously-skip-permissions"], "ask for Dangerous mode");
    assert_eq!(pending(&s).len(), 1, "still waiting for the user");
    assert_eq!(s.ok(&["config", "get", "default_permission"]), "standard\n");
    assert_eq!(db(&s).with(|c| craftcrew_core::repo::list_tasks(c, &craftcrew_core::repo::TaskFilter::default())).unwrap().len(), 1, "no new task");
    assert_eq!(audit_decisions(&s), []);
    // Reading is not refused.
    assert!(String::from_utf8_lossy(&under(&task, &["approvals"]).stdout).contains(&format!("#{id}")));

    // The agent of a task in Dangerous mode is not held back.
    let dangerous = new_task_in(&s, PermissionMode::Dangerous);
    let out = under(&dangerous, &["approve", &id]);
    assert!(out.status.success(), "{out:?}");
    let (r, agent) = call.join().unwrap();
    assert!(!r.is_error, "{}", text(&r));
    let row = db(&s).with(|c| list_audit(c, Some("approval"), None)).unwrap().remove(0);
    assert_eq!((row.details["by"].as_str(), row.details["by_task"].as_str()), (Some("craftcrew"), Some(dangerous.as_str())));
    let shown = s.ok(&["audit"]);
    assert!(shown.contains(&format!("vectorcraft file.close → approved · by craftcrew (task {dangerous})")), "{shown}");
    agent.client.close();
}

#[test]
fn denied_the_agent_is_told_and_nothing_happens() {
    let (s, task) = lab();
    let call = Agent::new(&s, &task).call_in_background("app_execute", json!({"app": "vectorcraft", "command": "file.close"}));
    let a = wait_pending(&s);
    s.ok(&["approve", &a.id.to_string(), "--deny"]);
    let (r, agent) = call.join().unwrap();
    assert!(r.is_error && text(&r).contains("The user did not allow this") && text(&r).contains("NOT done"), "{}", text(&r));
    assert!(!executed(&s).contains(&"file.close".to_owned()));
    assert_eq!(audit_decisions(&s), [("denied".to_owned(), "craftcrew".to_owned())]);
    agent.client.close();
}

#[test]
fn always_for_this_task_covers_the_same_action_in_the_same_app() {
    let (s, task) = lab();
    let call = Agent::new(&s, &task).call_in_background("app_execute", json!({"app": "vectorcraft", "command": "file.close"}));
    let a = wait_pending(&s);
    s.ok(&["approve", &a.id.to_string(), "--always"]);
    let (r, mut agent) = call.join().unwrap();
    assert!(!r.is_error, "{}", text(&r));
    // The same action again: no new question.
    let again = agent.client.call_tool("app_execute", json!({"app": "vectorcraft", "command": "file.close"})).unwrap();
    assert!(!again.is_error, "{}", text(&again));
    assert_eq!(executed(&s).iter().filter(|c| *c == "file.close").count(), 2);
    assert_eq!(db(&s).with(|c| list_approvals(c, &task)).unwrap().len(), 1);
    assert_eq!(
        audit_decisions(&s),
        [("always".to_owned(), "craftcrew".to_owned()), ("always".to_owned(), "earlier \"always for this task\"".to_owned())]
    );
    agent.client.close();

    // Only for this task.
    let other = new_task(&s);
    let call = Agent::new(&s, &other).call_in_background("app_execute", json!({"app": "vectorcraft", "command": "file.close"}));
    let b = wait_pending(&s);
    assert_eq!(b.task_id, other);
    s.ok(&["approve", &b.id.to_string(), "--deny"]);
    call.join().unwrap().1.client.close();
}

/// No request is left waiting for a task that ended: cancelled while it waits, it is refused;
/// an ended task asks nobody; and what waited when the daemon stopped is refused at its start.
#[test]
fn no_approval_is_left_waiting_for_a_task_that_ended() {
    let (s, task) = lab();
    let c = Client::connect(&s.socket()).unwrap().with_timeout(Duration::from_secs(60));
    let state = |id: &str| db(&s).with(|c| get_task(c, id)).unwrap().unwrap().state;
    let call = Agent::new(&s, &task).call_in_background("app_execute", json!({"app": "vectorcraft", "command": "file.close"}));
    let a = wait_pending(&s);
    assert_eq!(state(&task), TaskState::WaitingApproval);
    let _: Value = c.call("tasks.cancel", &json!({"id": task})).unwrap();
    let (r, mut agent) = call.join().unwrap();
    assert!(r.is_error && text(&r).contains("The user did not allow this"), "{}", text(&r));
    assert!(pending(&s).is_empty());
    assert_eq!(db(&s).with(|c| list_approvals(c, &task)).unwrap()[0].decision, Some(ApprovalDecision::Denied));
    assert_eq!(audit_decisions(&s), [("denied".to_owned(), "the task was cancelled".to_owned())]);
    // Coming back from the approval does not make it work again.
    assert_eq!(state(&task), TaskState::Cancelled);

    // Its agent, still stopping, asks again: nobody is asked, and it stays cancelled.
    let again = agent.client.call_tool("app_execute", json!({"app": "vectorcraft", "command": "file.close"})).unwrap();
    assert!(again.is_error && text(&again).contains("has ended (cancelled)"), "{}", text(&again));
    assert!(pending(&s).is_empty());
    assert_eq!((db(&s).with(|c| list_approvals(c, &task)).unwrap().len(), a.id > 0), (1, true));
    assert_eq!(state(&task), TaskState::Cancelled);
    assert!(!executed(&s).contains(&"file.close".to_owned()));
    agent.client.close();

    // The daemon stops under a task that waits for an answer: nobody is there to get it.
    s.ok(&["daemon", "--stop"]);
    let other = new_task(&s);
    let waiting = db(&s)
        .with(|c| {
            craftcrew_core::repo::set_task_state(c, &other, TaskState::WaitingApproval)?;
            craftcrew_core::repo::insert_approval(
                c,
                &craftcrew_core::repo::NewApproval {
                    task_id: other.clone(),
                    subject: CraftApp::VectorCraft.into(),
                    action: "file.close".into(),
                    params: json!({}),
                    reason: Some("close the document without saving".into()),
                },
            )
        })
        .unwrap();
    s.ok(&["daemon"]);
    assert!(pending(&s).is_empty());
    let after = db(&s).with(|c| list_approvals(c, &other)).unwrap();
    assert_eq!(after.iter().map(|a| (a.id, a.decision)).collect::<Vec<_>>(), [(waiting.id, Some(ApprovalDecision::Denied))]);
    assert_eq!(state(&other), TaskState::Failed);
    assert_eq!(audit_decisions(&s).last(), Some(&("denied".to_owned(), "the daemon stopped while it waited".to_owned())));
}

#[test]
fn no_answer_in_time_is_a_refusal() {
    let (s, task) = lab();
    s.ok(&["config", "set", "approval_timeout_s", "1"]);
    let mut agent = Agent::new(&s, &task);
    let started = Instant::now();
    let r = agent.client.call_tool("app_execute", json!({"app": "vectorcraft", "command": "file.close"})).unwrap();
    assert!(started.elapsed() >= Duration::from_secs(1));
    assert!(r.is_error && text(&r).contains("no answer came in time"), "{}", text(&r));
    assert!(!executed(&s).contains(&"file.close".to_owned()));
    assert_eq!(db(&s).with(|c| list_approvals(c, &task)).unwrap()[0].decision, Some(ApprovalDecision::TimedOut));
    assert_eq!(audit_decisions(&s), [("timed_out".to_owned(), "timed out".to_owned())]);
    assert_eq!(db(&s).with(|c| get_task(c, &task)).unwrap().unwrap().state, TaskState::Running);
    assert!(s.ok(&["approvals", "--all"]).contains("— denied (timed out)"));
    agent.client.close();
}

#[test]
#[cfg_attr(not(target_os = "macos"), ignore = "macOS only: needs the macOS `script` for a terminal")]
fn the_question_in_a_terminal() {
    let (s, task) = lab();
    let call = Agent::new(&s, &task).call_in_background("app_execute", json!({"app": "vectorcraft", "command": "file.close"}));
    wait_pending(&s);
    // A real terminal: `script` gives `craftcrew approvals --watch` a pseudo-terminal.
    let mut watch = Command::new("/usr/bin/script")
        .args(["-q", "/dev/null", BIN, "approvals", "--watch"])
        .envs(s.env())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut stdin = watch.stdin.take().unwrap();
    let (tx, rx) = mpsc::channel();
    let stdout = watch.stdout.take().unwrap();
    std::thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        let mut buf = Vec::new();
        // The question has no newline: read byte chunks.
        while reader.read_until(b']', &mut buf).is_ok_and(|n| n > 0) {
            let _ = tx.send(String::from_utf8_lossy(&buf).into_owned());
        }
    });
    let started = Instant::now();
    let question = loop {
        let seen = rx.recv_timeout(Duration::from_secs(20)).unwrap();
        if seen.contains("[y/n/a]") {
            break seen;
        }
        assert!(started.elapsed() < Duration::from_secs(20));
    };
    assert!(question.contains("VectorCraft wants to: close the document without saving (`file.close`). Allow? [y/n/a]"), "{question}");
    stdin.write_all(b"y\n").unwrap();
    let (r, agent) = call.join().unwrap();
    assert!(!r.is_error, "{}", text(&r));
    assert!(executed(&s).contains(&"file.close".to_owned()));
    let _ = watch.kill();
    let _ = watch.wait();
    agent.client.close();
}

/// An app opened from the Dock, and a task in Dangerous mode: the hub restarts it with its
/// channel without asking (the regular quit), and says so in the audit and in the task's
/// events. With `ask_before_restart_in_dangerous` it asks first, as the other modes do.
#[test]
fn a_dangerous_task_restarts_the_app_without_asking_unless_the_setting_says_ask() {
    let (s, apps, _) = sandbox_with_apps();
    let vc = make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    let open_from_the_dock = || {
        let mut child = Command::new(vc.join("Contents/MacOS/VectorCraft")).stderr(Stdio::null()).spawn().unwrap();
        let dock = std::thread::spawn(move || child.wait().unwrap());
        std::thread::sleep(Duration::from_millis(200));
        dock
    };
    let dock = open_from_the_dock();
    let task = new_task_in(&s, PermissionMode::Dangerous);
    let mut agent = Agent::new(&s, &task);
    let r = agent.client.call_tool("app_inspect", json!({"app": "vectorcraft"})).unwrap();
    assert!(!r.is_error, "{}", text(&r));
    assert!(s.ok(&["approvals", "--all"]).contains("No approval requests."), "nothing was asked");
    assert!(s.osascript_log().contains("VectorCraft.app\" to quit"), "quit regularly: {}", s.osascript_log());
    assert!(dock.join().unwrap().code().is_none(), "the one from the Dock was quit");
    let row = db(&s).with(|c| list_audit(c, Some("app_restart"), None)).unwrap().remove(0);
    assert_eq!(row.task_id.as_deref(), Some(task.as_str()));
    assert_eq!(
        row.details,
        json!({"app": "vectorcraft", "mode": "dangerous", "asked": false, "why": "open without the control channel", "result": "ok", "error": null})
    );
    let shown = s.ok(&["audit"]);
    assert!(shown.contains("vectorcraft was open without the control channel: restarted with it, without asking (dangerous mode)"), "{shown}");
    let events = db(&s).with(|c| craftcrew_core::repo::list_events(c, &task, 0, None)).unwrap();
    assert!(
        events.iter().any(|e| e.kind == "progress"
            && e.payload["text"].as_str().is_some_and(
                |t| t.starts_with("VectorCraft was open without CraftCrew's control channel: restarted it with the channel, without asking")
            )),
        "{events:?}"
    );
    agent.client.close();

    // The user who wants the question gets it: the same task asks now.
    s.ok(&["apps", "stop", "vectorcraft"]);
    s.ok(&["config", "set", "ask_before_restart_in_dangerous", "true"]);
    let dock = open_from_the_dock();
    let call = Agent::new(&s, &task).call_in_background("app_inspect", json!({"app": "vectorcraft"}));
    let a = wait_pending(&s);
    assert_eq!((a.action.as_str(), a.task_id.as_str()), ("apps.restart", task.as_str()));
    s.ok(&["approve", &a.id.to_string()]);
    let (r, agent) = call.join().unwrap();
    assert!(!r.is_error, "{}", text(&r));
    assert!(dock.join().unwrap().code().is_none());
    assert_eq!(db(&s).with(|c| list_audit(c, Some("app_restart"), None)).unwrap().len(), 1, "an asked restart is an approval in the audit");
    // The change of the setting is in the audit too.
    assert!(s.ok(&["audit"]).contains("ask_before_restart_in_dangerous: false → true · by craftcrew"));
    agent.client.close();
}

#[test]
fn an_approved_restart_brings_the_app_back_with_its_channel() {
    let (s, apps, _) = sandbox_with_apps();
    let vc = make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    // Opened from the Dock: no channel.
    // (Reaped in the background, so once quit it does not linger as a zombie.)
    let mut child = Command::new(vc.join("Contents/MacOS/VectorCraft")).stderr(Stdio::null()).spawn().unwrap();
    let dock = std::thread::spawn(move || child.wait().unwrap());
    std::thread::sleep(Duration::from_millis(200));
    let task = new_task(&s);
    let call = Agent::new(&s, &task).call_in_background("app_inspect", json!({"app": "vectorcraft"}));
    let a = wait_pending(&s);
    assert_eq!(a.action, "apps.restart");
    assert!(a.reason.as_deref().unwrap().starts_with("restart the app with the control channel"));
    s.ok(&["approve", &a.id.to_string()]);
    let (r, agent) = call.join().unwrap();
    assert!(!r.is_error, "{}", text(&r));
    assert!(s.osascript_log().contains("VectorCraft.app\" to quit"), "quit regularly: {}", s.osascript_log());
    assert!(dock.join().unwrap().code().is_none(), "the old one was quit");
    agent.client.close();
}
