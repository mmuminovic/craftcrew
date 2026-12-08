//! The Gemini adapter end to end with `fake-agent` as `agy`: fixtures through the runner, what the
//! process gets (the prompt only on stdin, no Google keys), the step limit, and a run that is not
//! signed in.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::PathBuf;

use craftcrew_agents::adapter::{AgentAdapter as _, AgentRunOptions};
use craftcrew_agents::auth::GEMINI_NOT_LOGGED_IN;
use craftcrew_agents::gemini::GeminiAdapter;
use craftcrew_agents::run::{AgentResult, run_adapter};
use craftcrew_proto::{AgentEvent, AgentKind, CraftApp, PermissionMode};
use craftcrew_testkit::{agent_fixture, fake_bin_dir};
use serde_json::{Value, json};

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

/// What a run did, a line for each event that is not the session, the usage or the end, with
/// the task folder (`folder`, which the fake fills in for `<cwd>`) written `<task>`.
fn outside(events: &[AgentEvent], folder: &std::path::Path) -> Vec<String> {
    let folder = folder.canonicalize().unwrap().display().to_string();
    events
        .iter()
        .filter_map(|e| match e {
            AgentEvent::ToolCall { name, input } => Some(craftcrew_proto::text::tool_line(name, input).unwrap_or_else(|| format!("(hub) {name}"))),
            AgentEvent::ToolResult { name, ok, summary } => {
                Some(format!("{} {}: {summary}", if *ok { "ok" } else { "failed" }, name.as_deref().unwrap_or("?")))
            }
            AgentEvent::FileWritten { path } => Some(format!("wrote {path}")),
            AgentEvent::Error { message } => Some(format!("error {message}")),
            AgentEvent::Text { text } => Some(format!("says {text}")),
            _ => None,
        })
        .map(|line| line.replace(&folder, "<task>"))
        .collect()
}

/// `agy` takes no pictures with a prompt: its prompt names the files and asks it to look at them,
/// and nothing else of the command changes.
#[test]
fn pictures_are_named_in_the_prompt() {
    use craftcrew_agents::adapter::PromptImage;
    let lab = Lab::new();
    let out = lab.work.path().join("args.jsonl");
    let mut opts = lab.opts(&[("FAKE_ARGS_OUT", out.display().to_string())]);
    let without = GeminiAdapter.build_command(&opts);
    opts.images = vec![PromptImage { file: "/w/.craftcrew/attachments/t-1.jpg".into(), source: "/Users/ana/Pictures/photo.jpg".into() }];
    assert_eq!(GeminiAdapter.build_command(&opts).args, without.args);
    let (_, result) = lab.run(&opts);
    assert!(result.ok);
    let r: Value = serde_json::from_str(std::fs::read_to_string(&out).unwrap().lines().next().unwrap()).unwrap();
    assert_eq!(r["images"], json!([]), "nothing is attached");
    let event: Value = serde_json::from_str(r["stdin"].as_str().unwrap()).unwrap();
    let content = event["message"]["content"].as_str().unwrap();
    assert!(
        content.ends_with(
            "Make a new document\n\n---\nPictures sent with this message (not attached: open each with your file viewer before you answer), in this order:\n1. `/Users/ana/Pictures/photo.jpg`\n"
        ),
        "{content}"
    );
}

/// A finished `write_to_file` or `replace_file_content` is a written file; one that failed is not.
#[test]
fn the_agents_own_file_tools_give_written_files() {
    let lab = Lab::new();
    let opts = lab.opts(&[("FAKE_FIXTURE", fixture("write-file"))]);
    let (events, result) = lab.run(&opts);
    assert_eq!(
        outside(&events, &opts.cwd),
        [
            "→ write_to_file <task>/assets/notes.md",
            "ok write_to_file: Created file <task>/assets/notes.md",
            "wrote <task>/assets/notes.md",
            "→ replace_file_content <task>/assets/logo.svg",
            "ok replace_file_content: The file was updated.",
            "wrote <task>/assets/logo.svg",
            "→ write_to_file /etc/locked.md",
            "failed write_to_file: permission denied: /etc/locked.md",
            "says I wrote notes.md and changed logo.svg.",
        ]
    );
    assert!(result.ok);
}

/// The actions a headless run was not permitted to take (`denied_actions`) are named once,
/// before the result; the run stays what `agy` made of it.
#[test]
fn refused_actions_are_named() {
    let lab = Lab::new();
    let opts = lab.opts(&[("FAKE_FIXTURE", fixture("denied"))]);
    let (events, result) = lab.run(&opts);
    assert_eq!(
        outside(&events, &opts.cwd),
        ["says I could not run the commands I needed.", "error 3 tool calls were refused by the permission mode: run_command (2), write_to_file"]
    );
    assert!(matches!(events.last(), Some(AgentEvent::Done { ok: true, .. })), "{events:?}");
    assert!(result.ok);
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

/// The installed `agy` answers an empty prompt as the tested versions do, with everything a
/// task gets, in every permission mode (`craftcrew_agents::drift::probe`). Skipped without
/// `agy`, and when it is not signed in: asking then would start its sign-in in the browser. No
/// prompt is sent; the empty conversations `agy` opens for the four starts are deleted again by
/// the probe (`agy conversations clean --yes <id>…`).
#[test]
fn the_installed_agy_takes_a_tasks_arguments() {
    let Some(agy) = std::env::var_os("PATH").and_then(|path| std::env::split_paths(&path).map(|d| d.join("agy")).find(|p| p.is_file())) else {
        eprintln!("agy is not on PATH: test skipped");
        return;
    };
    let status = craftcrew_agents::auth::check_at(AgentKind::Gemini, Some(&agy), &[]);
    if !status.ok() {
        eprintln!("agy is not signed in ({:?}): test skipped, asking would start its sign-in", status.login);
        return;
    }
    let work = tempfile::tempdir().unwrap();
    let got = craftcrew_agents::drift::probe(AgentKind::Gemini, &agy, true, work.path(), &[]);
    assert_eq!(got.state, craftcrew_proto::drift::ProbeState::Ok, "{got:?}");
    let stands = craftcrew_agents::drift::standing(AgentKind::Gemini, status.version.as_deref());
    eprintln!("agy {:?}: {stands:?} against {:?}; notes: {:?}", status.version, craftcrew_agents::drift::tested(AgentKind::Gemini), got.notes);
}
