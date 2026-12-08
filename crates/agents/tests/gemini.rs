//! The Gemini adapter end to end with `fake-agent` as `agy`: fixtures through the runner, what the
//! process gets (the prompt only on stdin, no Google keys), the step limit, and a run that is not
//! signed in.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::PathBuf;

use craftcrew_agents::adapter::AgentRunOptions;
use craftcrew_agents::auth::GEMINI_NOT_LOGGED_IN;
use craftcrew_agents::gemini::GeminiAdapter;
use craftcrew_agents::run::{AgentResult, run_adapter};
use craftcrew_proto::{AgentEvent, AgentKind, CraftApp, PermissionMode};
use craftcrew_testkit::{agent_fixture, fake_bin_dir};
use serde_json::Value;

struct Lab {
    bins: tempfile::TempDir,
    work: tempfile::TempDir,
}

impl Lab {
    fn new() -> Self {
        Self { bins: fake_bin_dir().unwrap(), work: tempfile::tempdir().unwrap() }
    }

    fn opts(&self, env: &[(&str, String)]) -> AgentRunOptions {
        let task = self.work.path().join("CraftCrew/tasks/abc123");
        std::fs::create_dir_all(&task).unwrap();
        let mut o = AgentRunOptions::new(task, self.work.path().join("CraftCrew"), "Make a new document", PermissionMode::Standard);
        o.bin = Some(self.bins.path().join("agy"));
        o.extra_env = env.iter().map(|(k, v)| ((*k).to_owned(), v.clone())).collect();
        o
    }

    fn run(&self, opts: &AgentRunOptions) -> (Vec<AgentEvent>, AgentResult) {
        let run = run_adapter(&GeminiAdapter, opts).unwrap();
        let events = run.events.iter().collect();
        (events, run.wait())
    }
}

fn fixture(name: &str) -> String {
    agent_fixture(AgentKind::Gemini, name).display().to_string()
}

#[test]
fn success_and_what_the_process_gets() {
    let lab = Lab::new();
    let args_out = lab.work.path().join("args.jsonl");
    let opts =
        lab.opts(&[("FAKE_ARGS_OUT", args_out.display().to_string()), ("GEMINI_API_KEY", "AIza-x".into()), ("GOOGLE_API_KEY", "AIza-y".into())]);
    let (events, result) = lab.run(&opts);
    assert!(result.ok, "{result:?} {events:?}");
    assert_eq!(result.session_id.as_deref(), Some("c3b66b04-872b-4fbe-a3a4-058a026ef20a"));
    assert_eq!(result.final_text.as_deref(), Some("OK"));
    assert!(events.contains(&AgentEvent::Text { text: "OK".into() }));

    let got: Value = serde_json::from_str(std::fs::read_to_string(&args_out).unwrap().lines().next().unwrap()).unwrap();
    let argv: Vec<&str> = got["argv"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert_eq!(argv.get(..6).unwrap(), ["--input-format", "stream-json", "--output-format", "stream-json", "--print-timeout", "24h"]);
    assert!(!argv.iter().any(|a| a.contains("Make a new document")), "{argv:?}");
    let stdin: Value = serde_json::from_str(got["stdin"].as_str().unwrap().trim_end()).unwrap();
    assert_eq!((stdin["event"].as_str(), stdin["message"]["content"].as_str()), (Some("user"), Some("Make a new document")));
    for var in ["GEMINI_API_KEY", "GOOGLE_API_KEY"] {
        assert_eq!(got["api_vars"][var], false, "{var} reached agy");
    }
}

#[test]
fn mcp_tools_and_a_screenshot() {
    let lab = Lab::new();
    let (events, result) = lab.run(&lab.opts(&[("FAKE_FIXTURE", fixture("mcp-tools"))]));
    assert!(result.ok);
    assert!(
        events.contains(&AgentEvent::Screenshot { app: CraftApp::VectorCraft, path: "/Users/ana/CraftCrew/tasks/abc123/screenshots/01.png".into() })
    );
    assert_eq!(events.iter().filter(|e| matches!(e, AgentEvent::ToolResult { ok: true, .. })).count(), 2);
}

#[test]
fn a_failed_result_and_the_usage_limit() {
    let lab = Lab::new();
    let (events, result) = lab.run(&lab.opts(&[("FAKE_FIXTURE", fixture("error")), ("FAKE_EXIT", "1".into())]));
    assert!(!result.ok);
    assert!(events.contains(&AgentEvent::Error { message: "model gemini-9 is not available".into() }));
    assert!(result.limit.is_none());

    let (events, result) = lab.run(&lab.opts(&[("FAKE_FIXTURE", fixture("limit")), ("FAKE_EXIT", "1".into())]));
    assert!(!result.ok);
    assert_eq!(events.iter().filter(|e| matches!(e, AgentEvent::LimitReached { .. })).count(), 1, "{events:?}");
    assert!(result.limit.as_ref().is_some_and(|l| l.agent == AgentKind::Gemini && l.resets_at_ms.is_some()), "{:?}", result.limit);
}

#[test]
fn not_signed_in_says_how_to_sign_in() {
    let lab = Lab::new();
    let (events, result) = lab.run(&lab.opts(&[("FAKE_AUTH_GEMINI", "none".into())]));
    assert!(!result.ok);
    assert_eq!(result.exit_code, Some(1));
    assert!(events.contains(&AgentEvent::Error { message: GEMINI_NOT_LOGGED_IN.into() }), "{events:?}");
    // Both of the real CLI's texts mean the same and are reported once: the `result` line on
    // stdout ("authentication failed or timed out") and stderr ("Authentication required. …").
    assert_eq!(events.iter().filter(|e| matches!(e, AgentEvent::Error { .. })).count(), 1, "{events:?}");
    assert_eq!(result.final_text.as_deref(), Some(GEMINI_NOT_LOGGED_IN));
    assert!(result.limit.is_none() && result.session_id.is_none(), "{result:?}");
    assert!(result.stderr_tail.iter().any(|l| l.starts_with("Authentication required.")), "{:?}", result.stderr_tail);
}

/// A run that printed no `result` at all (only the sign-in on stderr) is the same error.
#[test]
fn a_sign_in_on_stderr_alone_is_the_same_error() {
    let lab = Lab::new();
    let script = lab.work.path().join("agy");
    std::fs::write(
        &script,
        "#!/bin/sh\ncat > /dev/null\necho 'Authentication required. Please visit the URL to log in:' >&2\necho '  https://accounts.google.com/o/oauth2/auth' >&2\nexit 1\n",
    )
    .unwrap();
    std::fs::set_permissions(&script, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let mut opts = lab.opts(&[]);
    opts.bin = Some(script);
    let (events, result) = lab.run(&opts);
    assert!(!result.ok);
    assert_eq!(
        events.iter().filter(|e| matches!(e, AgentEvent::Error { .. })).collect::<Vec<_>>(),
        [&AgentEvent::Error { message: GEMINI_NOT_LOGGED_IN.into() }]
    );
    assert_eq!(result.final_text.as_deref(), Some(GEMINI_NOT_LOGGED_IN));
}

#[test]
fn too_many_steps_stop_the_process() {
    let lab = Lab::new();
    let mut opts = lab.opts(&[("FAKE_FIXTURE", fixture("mcp-tools")), ("FAKE_DELAY_MS", "50".into())]);
    opts.max_turns = Some(1);
    let (events, result) = lab.run(&opts);
    assert!(!result.ok);
    assert!(result.out_of_turns, "{result:?}");
    let why = craftcrew_agents::adapter::turns_exceeded(Some(1));
    assert!(events.contains(&AgentEvent::Done { ok: false, final_text: Some(why) }), "{events:?}");
    assert!(!events.iter().any(|e| matches!(e, AgentEvent::Done { ok: true, .. })), "stopped before its result");
}

#[test]
fn the_bin_is_agy_by_default() {
    let lab = Lab::new();
    let mut opts = lab.opts(&[]);
    opts.bin = None;
    let spec = craftcrew_agents::adapter::AgentAdapter::build_command(&GeminiAdapter, &opts);
    assert_eq!(spec.bin, PathBuf::from("agy"));
}
