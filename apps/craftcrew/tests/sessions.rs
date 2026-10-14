//! Sessions end to end: every message of a session works in its one folder and resumes the agent's
//! session of the message before; another session is independent; the next message waits for the
//! last one; deleting a session keeps its files.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::path::Path;
use std::time::{Duration, Instant};

use common::{Sandbox, sandbox_with_apps};
use craftcrew_ipc::Client;
use craftcrew_proto::ipc::{SessionInfo, SessionSent, SessionSummary, TaskInfo};
use craftcrew_proto::{AgentKind, CraftApp, TaskState};
use craftcrew_testkit::make_fake_app_bundle;
use serde_json::{Value, json};

/// The session id in Claude's `success.jsonl`.
const CLAUDE_SESSION: &str = "5f0c2a8e-1b7d-4e39-9a64-2c8d1e7f3b90";

fn daemon(s: &Sandbox, env: &[(&str, String)]) -> Client {
    s.craftcrew(&["daemon", "--stop"]);
    let out = s.command(&["daemon"]).envs(env.iter().map(|(k, v)| (*k, v.as_str()))).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    Client::connect(&s.socket()).unwrap().with_timeout(Duration::from_secs(60))
}

fn send(c: &Client, params: Value) -> SessionSent {
    c.call("sessions.send", &params).unwrap()
}

fn done(c: &Client, id: &str) -> TaskInfo {
    let started = Instant::now();
    loop {
        let t: TaskInfo = c.call("tasks.get", &json!({"id": id})).unwrap();
        if t.summary.state.is_terminal() {
            assert_eq!(t.summary.state, TaskState::Done, "{id}: {:?}", t.error);
            return t;
        }
        assert!(started.elapsed() < Duration::from_secs(30), "{id}: {:?}", t.summary.state);
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn runs(s: &Sandbox) -> Vec<Value> {
    let log = std::fs::read_to_string(s.tmp.path().join("args.jsonl")).unwrap_or_default();
    log.lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}

fn after(argv: &Value, flag: &str) -> Option<String> {
    let argv = argv.as_array()?;
    let i = argv.iter().position(|a| a == flag)?;
    argv.get(i + 1)?.as_str().map(str::to_owned)
}

fn same(a: &str, b: &Path) -> bool {
    Path::new(a).canonicalize().unwrap() == b.canonicalize().unwrap()
}

#[test]
fn a_session_goes_on_in_one_folder_and_another_is_independent() {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    make_fake_app_bundle(&dir, CraftApp::PhotoCraft, "0.7.0").unwrap();
    let args = ("FAKE_ARGS_OUT", s.tmp.path().join("args.jsonl").display().to_string());
    let c = daemon(&s, &[args, ("FAKE_DELAY_MS", "100".into())]);

    // The first message makes the session, named after it, with its own folder.
    let first = send(&c, json!({"prompt": "Draw a logo\nwith a fox", "agent": "claude"}));
    assert_eq!(first.session.title, "Draw a logo");
    let folder = s.workspace().join("sessions").join(&first.session.id);
    assert!(same(&first.session.workdir, &folder));
    assert_eq!(first.task.session.as_deref(), Some(first.session.id.as_str()));
    // No app chosen: it may use every installed app (and starts none by itself).
    assert_eq!(first.task.apps, [CraftApp::VectorCraft, CraftApp::PhotoCraft]);
    // One message at a time.
    let busy = c.call::<_, SessionSent>("sessions.send", &json!({"id": first.session.id, "prompt": "Too soon"})).unwrap_err();
    assert!(busy.to_string().contains("still working on the previous message"), "{busy}");
    let t1 = done(&c, &first.task.id);
    assert!(same(&t1.workdir, &folder));

    // The next message resumes the agent's session, in the same folder.
    let second = send(&c, json!({"id": first.session.id, "prompt": "Make it red", "apps": ["vectorcraft"], "agent": "claude"}));
    assert_eq!(second.session.id, first.session.id);
    assert_eq!(second.session.message_count, 2);
    let t2 = done(&c, &second.task.id);
    assert!(same(&t2.workdir, &folder));
    assert_eq!(t2.parent.as_deref(), Some(first.task.id.as_str()));

    // Another session knows nothing of the first.
    let other = send(&c, json!({"prompt": "A poster", "agent": "claude"}));
    assert_ne!(other.session.id, first.session.id);
    done(&c, &other.task.id);

    // The same session with the other agent: a new agent session, told what was said before.
    let third = send(&c, json!({"id": first.session.id, "prompt": "Now a PNG", "agent": "codex"}));
    done(&c, &third.task.id);

    let runs = runs(&s);
    let run =
        |stdin: &str| runs.iter().find(|r| r["stdin"].as_str().is_some_and(|x| x.ends_with(stdin))).unwrap_or_else(|| panic!("{stdin}: {runs:#?}"));
    let (r1, r2, r3, r4) = (run("Draw a logo\nwith a fox"), run("Make it red"), run("A poster"), run("Now a PNG"));
    for r in [r1, r2, r4] {
        assert!(same(r["cwd"].as_str().unwrap(), &folder), "{r}");
    }
    assert_eq!(after(&r1["argv"], "--resume"), None);
    assert_eq!(after(&r2["argv"], "--resume").as_deref(), Some(CLAUDE_SESSION), "the second message resumes the first one's session");
    assert_eq!(after(&r3["argv"], "--resume"), None, "another session starts fresh");
    assert!(!same(r3["cwd"].as_str().unwrap(), &folder));
    // Codex is not resumed (it was never in this session) and reads what came before.
    let codex = r4["stdin"].as_str().unwrap();
    assert!(!r4["argv"].as_array().unwrap().contains(&json!("resume")), "{r4}");
    assert!(codex.contains("## Session") && codex.contains("This is message 3 of a session"), "{codex}");
    assert!(codex.contains("The user: Make it red") && codex.contains("The answer: OK"), "{codex}");
    assert!(codex.contains(&folder.canonicalize().unwrap().display().to_string()) || codex.contains(&folder.display().to_string()), "{codex}");
    // Claude got the session's rules with the first message; a resumed session keeps them.
    let system = std::fs::read_to_string(after(&r1["argv"], "--append-system-prompt-file").unwrap()).unwrap();
    assert!(system.contains("message 1 of a session") && system.contains("save every file you make there"), "{system}");
    assert_eq!(after(&r2["argv"], "--append-system-prompt-file"), None);
    assert!(after(&r2["argv"], "--mcp-config").unwrap().contains(&second.task.id), "the hub of the new message");

    // The whole session: its messages in order, with what they reported.
    let info: SessionInfo = c.call("sessions.get", &json!({"id": first.session.id})).unwrap();
    let prompts: Vec<&str> = info.messages.iter().map(|m| m.task.prompt.as_str()).collect();
    assert_eq!(prompts, ["Draw a logo\nwith a fox", "Make it red", "Now a PNG"]);
    assert_eq!(info.messages[2].task.summary.agent, Some(AgentKind::Codex));
    assert!(info.messages.iter().all(|m| !m.events.is_empty()));
    assert_eq!(info.summary.state, Some(TaskState::Done));
    let list: Vec<SessionSummary> = c.call("sessions.list", &json!(null)).unwrap();
    assert_eq!(list.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(), [first.session.id.as_str(), other.session.id.as_str()]);

    // Renamed; deleted: off the list, its folder and tasks stay.
    let renamed: SessionSummary = c.call("sessions.rename", &json!({"id": first.session.id, "title": "Fox logo"})).unwrap();
    assert_eq!(renamed.title, "Fox logo");
    std::fs::write(folder.join("logo.svg"), "<svg/>").unwrap();
    let _: SessionSummary = c.call("sessions.delete", &json!({"id": first.session.id})).unwrap();
    assert!(folder.join("logo.svg").is_file());
    let list: Vec<SessionSummary> = c.call("sessions.list", &json!(null)).unwrap();
    assert_eq!(list.len(), 1);
    let kept: TaskInfo = c.call("tasks.get", &json!({"id": first.task.id})).unwrap();
    assert_eq!(kept.summary.session, None);
    assert!(c.call::<_, SessionInfo>("sessions.get", &json!({"id": first.session.id})).is_err());

    // From the terminal.
    assert!(s.ok(&["session", "list"]).contains("A poster"));
    let out = s.ok(&["session", "send", "--id", &other.session.id, "Bigger letters", "--agent", "claude"]);
    assert!(out.contains(&format!("session {} \"A poster\" · message 2", other.session.id)), "{out}");
    assert!(out.contains(&format!("craftcrew session send --id {}", other.session.id)), "{out}");
}

#[test]
fn files_moved_between_apps_stay_in_the_session_folder() {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    let calls = r#"[{"tool": "workspace_info", "arguments": {}}]"#;
    let c = daemon(&s, &[("FAKE_MCP_CALLS", calls.into())]);
    let sent = send(&c, json!({"prompt": "Where do files go?", "apps": ["vectorcraft"]}));
    done(&c, &sent.task.id);
    let events: Vec<Value> = c.call("tasks.events", &json!({"id": sent.task.id})).unwrap();
    let info = events.iter().find(|e| e["event"]["type"] == "tool_result").unwrap();
    let summary = info["event"]["summary"].as_str().unwrap();
    let folder = s.workspace().join("sessions").join(&sent.session.id);
    assert!(summary.contains(&format!("\"exchange\": \"{}\"", folder.display())), "{summary}");
    // Nothing was started: workspace_info needs no app.
    assert!(s.ok(&["apps", "status", "vectorcraft"]).contains("not running"));
}
