//! What an agent does outside the hub reaches the session: a file it wrote with its own tool
//! (Claude Code's `Write`, Codex's patch, agy's `write_to_file`) is a `FileWritten` event of the
//! message, which the window's file chips and the results read; the tools its permission mode
//! refused are named in the message and in `craftcrew run`. The daemon runs `fake-agent`, which
//! writes the file and prints the fixture of that agent with `<cwd>` filled in.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::path::Path;
use std::time::{Duration, Instant};

use common::{Sandbox, sandbox_with_apps};
use craftcrew_ipc::Client;
use craftcrew_proto::ipc::{SessionInfo, SessionSent, TaskInfo};
use craftcrew_proto::results::SessionResults;
use craftcrew_proto::{AgentEvent, AgentKind, CraftApp, TaskState};
use craftcrew_testkit::{agent_fixture, make_fake_app_bundle};
use serde_json::json;

/// VectorCraft installed, `agy` signed in, and the daemon started anew with `env`.
fn lab(env: &[(&str, String)]) -> (Sandbox, Client) {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    std::fs::create_dir_all(s.tmp.path().join(".gemini/antigravity-cli")).unwrap();
    s.craftcrew(&["daemon", "--stop"]);
    let out = s.command(&["daemon"]).envs(env.iter().map(|(k, v)| (*k, v.as_str()))).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let c = Client::connect(&s.socket()).unwrap().with_timeout(Duration::from_secs(60));
    (s, c)
}

fn fixture(agent: AgentKind, name: &str) -> String {
    agent_fixture(agent, name).display().to_string()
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
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// For each agent: the file it wrote is a `FileWritten` of the message, by its whole path in the
/// session folder, and one of the message's results.
#[test]
fn a_file_the_agent_wrote_is_one_of_the_sessions_files() {
    let (s, c) = lab(&[
        ("FAKE_FIXTURE_CLAUDE", fixture(AgentKind::Claude, "write-file")),
        ("FAKE_FIXTURE_CODEX", fixture(AgentKind::Codex, "file-change")),
        ("FAKE_FIXTURE_GEMINI", fixture(AgentKind::Gemini, "write-file")),
        ("FAKE_WRITE_FILES", r#"{"assets/notes.md": "text:# Notes\n", "assets/logo.svg": "text:<svg/>"}"#.into()),
    ]);
    for agent in ["claude", "codex", "gemini"] {
        let sent: SessionSent = c.call("sessions.send", &json!({"prompt": "Write the notes", "agent": agent, "apps": ["vectorcraft"]})).unwrap();
        done(&c, &sent.task.id);
        let folder = s.workspace().join("sessions").join(&sent.session.id).canonicalize().unwrap();
        let info: SessionInfo = c.call("sessions.get", &json!({"id": sent.session.id})).unwrap();
        let message = info.messages.iter().find(|m| m.task.summary.id == sent.task.id).unwrap();
        let written: Vec<&Path> = message
            .events
            .iter()
            .filter_map(|e| if let AgentEvent::FileWritten { path } = e { Some(Path::new(path.as_str())) } else { None })
            .collect();
        assert_eq!(written, [folder.join("assets/notes.md"), folder.join("assets/logo.svg")], "{agent}: {:?}", message.events);
        assert!(written.iter().all(|p| p.is_file()), "{agent}: {written:?}");
        // The call that wrote it is in the message's stream, as the window and `craftcrew run` show it.
        let calls: Vec<String> = message
            .events
            .iter()
            .filter_map(|e| if let AgentEvent::ToolCall { name, input } = e { craftcrew_proto::text::tool_line(name, input) } else { None })
            .collect();
        assert!(calls.iter().any(|l| l.contains("assets/notes.md")), "{agent}: {calls:?}");
        // And it is one of the message's results.
        let results: SessionResults = c.call("sessions.results", &json!({"id": sent.session.id, "message": 1})).unwrap();
        let files: Vec<&str> = results.manifests.iter().flat_map(|m| m.files.iter()).map(|f| f.path.as_str()).collect();
        assert!(files.contains(&"assets/notes.md") && files.contains(&"assets/logo.svg"), "{agent}: {files:?}");
    }
}

/// A run whose tools were refused says so: in the message's events and in what `craftcrew run`
/// prints; the task is still what the CLI made of it.
#[test]
fn a_run_with_refused_tools_shows_them() {
    let (s, c) = lab(&[
        ("FAKE_FIXTURE_CLAUDE", fixture(AgentKind::Claude, "denied")),
        ("FAKE_FIXTURE_CODEX", fixture(AgentKind::Codex, "command")),
        ("FAKE_FIXTURE_GEMINI", fixture(AgentKind::Gemini, "denied")),
    ]);
    let expected = [
        ("claude", "3 tool calls were refused by the permission mode: Bash (2), Write"),
        ("codex", "1 tool call was refused by the permission mode: shell"),
        ("gemini", "3 tool calls were refused by the permission mode: run_command (2), write_to_file"),
    ];
    for (agent, refused) in expected {
        let sent: SessionSent = c.call("sessions.send", &json!({"prompt": "List the assets", "agent": agent, "apps": ["vectorcraft"]})).unwrap();
        let task = done(&c, &sent.task.id);
        assert_eq!(task.summary.state, TaskState::Done);
        let info: SessionInfo = c.call("sessions.get", &json!({"id": sent.session.id})).unwrap();
        let events = &info.messages.iter().find(|m| m.task.summary.id == sent.task.id).unwrap().events;
        assert!(events.contains(&AgentEvent::Error { message: refused.to_owned() }), "{agent}: {events:?}");

        // From the terminal: the same line, and the command still ends well.
        let out = s.ok(&["run", "List the assets", "--agent", agent, "--apps", "vectorcraft"]);
        assert!(out.contains(&format!("error: {refused}")), "{agent}: {out}");
    }
    // Codex's own commands are lines of the stream too, the failed one with what it printed.
    let out = s.ok(&["run", "List the assets", "--agent", "codex", "--apps", "vectorcraft"]);
    assert!(out.contains("→ shell /bin/zsh -lc 'ls assets'"), "{out}");
    assert!(out.contains("✗ shell: cat: missing.txt: No such file or directory"), "{out}");
}
