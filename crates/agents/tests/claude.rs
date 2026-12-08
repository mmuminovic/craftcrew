//! The Claude adapter end to end with `fake-agent` as `claude`: fixtures through the runner, the
//! environment it gets, real MCP calls; and the installed `claude` accepting every flag.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::io::Read as _;
use std::path::{Path, PathBuf};

use craftcrew_agents::adapter::{AgentAdapter, AgentRunOptions, LineParser as _};
use craftcrew_agents::claude::{ClaudeAdapter, ClaudeParser, mcp_config, write_mcp_config};
use craftcrew_agents::run::{AgentResult, run_adapter};
use craftcrew_agents::spawn::{AgentStdin, SpawnOptions, path_with_bin_dir, spawn_agent_process};
use craftcrew_proto::{AgentEvent, AgentKind, CraftApp, PermissionMode};
use craftcrew_testkit::{agent_fixture, fake_bin_dir, fake_craft_bin, real_agent_fixture, spawn_fake_craft};
use serde_json::{Value, json};

const SESSION: &str = "5f0c2a8e-1b7d-4e39-9a64-2c8d1e7f3b90";

struct Lab {
    bins: tempfile::TempDir,
    work: tempfile::TempDir,
}

impl Lab {
    fn new() -> Self {
        Self { bins: fake_bin_dir().unwrap(), work: tempfile::tempdir().unwrap() }
    }

    fn opts(&self, env: &[(&str, String)]) -> AgentRunOptions {
        let mut o = AgentRunOptions::new(self.work.path(), self.work.path().join("CraftCrew"), "Make a new document", PermissionMode::Standard);
        o.bin = Some(self.bins.path().join("claude"));
        o.extra_env = env.iter().map(|(k, v)| ((*k).to_owned(), v.clone())).collect();
        o
    }

    fn run(&self, env: &[(&str, String)]) -> (Vec<AgentEvent>, AgentResult) {
        let run = run_adapter(&ClaudeAdapter, &self.opts(env)).unwrap();
        let events = run.events.iter().collect();
        (events, run.wait())
    }
}

fn fixture(name: &str) -> String {
    agent_fixture(AgentKind::Claude, name).display().to_string()
}

/// What the real `claude` printed: the cache from `result`, the context from the last request —
/// its two `assistant` lines share one `message.id` and usage, which counts once.
#[test]
fn usage_of_the_real_output() {
    let mut parser = ClaudeParser::default();
    let events: Vec<AgentEvent> =
        std::fs::read_to_string(real_agent_fixture(AgentKind::Claude)).unwrap().lines().flat_map(|l| parser.parse_line(l)).collect();
    let usage: Vec<&AgentEvent> = events.iter().filter(|e| matches!(e, AgentEvent::Usage { .. })).collect();
    assert_eq!(
        usage,
        [&AgentEvent::Usage {
            input_tokens: Some(2 + 15_162 + 10_469),
            output_tokens: Some(56),
            turns: Some(1),
            cache_read_tokens: Some(10_469),
            cache_write_tokens: Some(15_162),
            context_tokens: Some(2 + 15_162 + 10_469),
        }]
    );
}

/// A subagent's requests are not the agent's context; a later request replaces an earlier one.
#[test]
fn the_context_is_the_last_request_of_the_agent_itself() {
    let assistant = |id: &str, parent: Value, read: u64| {
        json!({"type": "assistant", "parent_tool_use_id": parent, "message": {"id": id, "content": [{"type": "text", "text": "…"}],
            "usage": {"input_tokens": 3, "cache_creation_input_tokens": 100, "cache_read_input_tokens": read, "output_tokens": 9}}})
        .to_string()
    };
    let result = json!({"type": "result", "subtype": "success", "num_turns": 3, "result": "OK",
        "usage": {"input_tokens": 9, "cache_creation_input_tokens": 300, "cache_read_input_tokens": 90_000, "output_tokens": 27}})
    .to_string();
    let mut parser = ClaudeParser::default();
    let lines = [assistant("m1", json!(null), 20_000), assistant("m2", json!(null), 40_000), assistant("m3", json!("toolu_1"), 5_000), result];
    let usage = lines.iter().flat_map(|l| parser.parse_line(l)).find(|e| matches!(e, AgentEvent::Usage { .. }));
    assert_eq!(
        usage,
        Some(AgentEvent::Usage {
            input_tokens: Some(90_309),
            output_tokens: Some(27),
            turns: Some(3),
            cache_read_tokens: Some(90_000),
            cache_write_tokens: Some(300),
            context_tokens: Some(40_103),
        })
    );
}

#[test]
fn success() {
    let (events, result) = Lab::new().run(&[("FAKE_FIXTURE", fixture("success"))]);
    assert_eq!(
        events,
        [
            AgentEvent::SessionStarted { session_id: SESSION.into() },
            AgentEvent::Text { text: "OK".into() },
            AgentEvent::Usage {
                input_tokens: Some(12 + 31_407),
                output_tokens: Some(184),
                turns: Some(1),
                cache_read_tokens: Some(31_407),
                cache_write_tokens: Some(0),
                context_tokens: Some(2 + 10_469),
            },
            AgentEvent::Done { ok: true, final_text: Some("OK".into()) },
        ]
    );
    assert!(result.ok);
    assert_eq!((result.session_id.as_deref(), result.final_text.as_deref()), (Some(SESSION), Some("OK")));
}

#[test]
fn mcp_tools_and_a_screenshot() {
    let (events, result) = Lab::new().run(&[("FAKE_FIXTURE", fixture("mcp-tools"))]);
    let shot = "/Users/ana/CraftCrew/tasks/abc123/vectorcraft-20261012-144240.png";
    assert_eq!(
        events,
        [
            AgentEvent::SessionStarted { session_id: SESSION.into() },
            AgentEvent::Text { text: "Making a new document in VectorCraft.".into() },
            AgentEvent::ToolCall {
                name: "mcp__craftcrew__app_execute".into(),
                input: json!({"app": "vectorcraft", "command": "file.new", "params": {}})
            },
            AgentEvent::ToolResult {
                name: Some("mcp__craftcrew__app_execute".into()),
                ok: true,
                summary: r#"{"ok":true,"result":{"document":"Untitled-1"}}"#.into()
            },
            AgentEvent::ToolCall { name: "mcp__craftcrew__app_screenshot".into(), input: json!({"app": "vectorcraft"}) },
            AgentEvent::ToolResult {
                name: Some("mcp__craftcrew__app_screenshot".into()),
                ok: true,
                summary: format!(r#"{{"path":"{shot}","width":1440,"height":900}}"#)
            },
            AgentEvent::Screenshot { app: CraftApp::VectorCraft, path: shot.into() },
            AgentEvent::Text { text: "I made a new document and a screenshot.".into() },
            AgentEvent::Usage {
                input_tokens: Some(12 + 31_407),
                output_tokens: Some(184),
                turns: Some(3),
                cache_read_tokens: Some(31_407),
                cache_write_tokens: Some(0),
                context_tokens: Some(2 + 10_469),
            },
            AgentEvent::Done { ok: true, final_text: Some("I made a new document and a screenshot.".into()) },
        ]
    );
    assert!(result.ok);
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

/// A finished `Write` or `Edit` is a written file; one that failed is not.
#[test]
fn the_agents_own_file_tools_give_written_files() {
    let lab = Lab::new();
    let (events, result) = lab.run(&[("FAKE_FIXTURE", fixture("write-file"))]);
    assert_eq!(
        outside(&events, lab.work.path()),
        [
            "→ Write <task>/assets/notes.md",
            "ok Write: File created successfully at: <task>/assets/notes.md",
            "wrote <task>/assets/notes.md",
            "→ Edit <task>/assets/logo.svg",
            "ok Edit: The file <task>/assets/logo.svg has been updated.",
            "wrote <task>/assets/logo.svg",
            "→ Write /etc/locked.md",
            "failed Write: EACCES: permission denied, open '/etc/locked.md'",
            "says I wrote notes.md and changed logo.svg.",
        ]
    );
    assert!(result.ok);
}

/// The tools the permission mode refused are named once, before the result, and the run stays
/// what Claude Code made of it (`subtype: success`).
#[test]
fn refused_tools_are_named() {
    let lab = Lab::new();
    let (events, result) = lab.run(&[("FAKE_FIXTURE", fixture("denied"))]);
    let lines = outside(&events, lab.work.path());
    assert_eq!(lines.iter().filter(|l| l.starts_with("failed ")).count(), 3, "{lines:?}");
    assert_eq!(
        lines.get(lines.len().saturating_sub(2)..).unwrap(),
        ["says I could not run the commands I needed.", "error 3 tool calls were refused by the permission mode: Bash (2), Write"]
    );
    assert!(!events.iter().any(|e| matches!(e, AgentEvent::FileWritten { .. })), "a refused Write wrote nothing: {events:?}");
    let refusal = events.iter().position(|e| matches!(e, AgentEvent::Error { .. })).unwrap();
    assert!(matches!(events.get(refusal + 1..).unwrap(), [AgentEvent::Usage { .. }, AgentEvent::Done { ok: true, .. }]), "{events:?}");
    assert!(result.ok);
}

#[test]
fn max_turns() {
    let (events, result) = Lab::new().run(&[("FAKE_FIXTURE", fixture("max-turns")), ("FAKE_EXIT", "1".into())]);
    assert!(events.contains(&AgentEvent::ToolResult {
        name: Some("mcp__craftcrew__app_execute".into()),
        ok: false,
        summary: "Denied: the user did not approve the action.".into()
    }));
    assert_eq!(events.last(), Some(&AgentEvent::Done { ok: false, final_text: Some(craftcrew_agents::adapter::turns_exceeded(Some(2))) }));
    assert!(!events.iter().any(|e| matches!(e, AgentEvent::Error { .. } | AgentEvent::LimitReached { .. })), "{events:?}");
    assert!(!result.ok);
    assert_eq!(result.limit, None);
}

#[test]
fn limit() {
    let (events, result) = Lab::new().run(&[("FAKE_FIXTURE", fixture("limit")), ("FAKE_EXIT", "1".into())]);
    let limits: Vec<&AgentEvent> = events.iter().filter(|e| matches!(e, AgentEvent::LimitReached { .. })).collect();
    assert_eq!(limits.len(), 1, "{events:?}");
    assert!(matches!(limits[0], AgentEvent::LimitReached { resets_at_ms: Some(1_791_817_200_000), .. }));
    // The synthetic assistant message is not the agent's text.
    assert!(!events.iter().any(|e| matches!(e, AgentEvent::Text { .. })), "{events:?}");
    let msg = "You've hit your session limit · resets 5pm (Europe/Belgrade)";
    assert_eq!(events.last(), Some(&AgentEvent::Done { ok: false, final_text: Some(msg.into()) }));
    assert_eq!(result.limit.and_then(|l| l.resets_at_ms), Some(1_791_817_200_000));
}

#[test]
fn the_process_gets_no_api_variable_and_the_prompt_on_stdin() {
    let lab = Lab::new();
    let out = lab.work.path().join("args.jsonl");
    let mut env: Vec<(&str, String)> = vec![("FAKE_ARGS_OUT", out.display().to_string())];
    for var in craftcrew_agents::env::REMOVED_VARS {
        env.push((var, "secret".into()));
    }
    env.push(("CLAUDE_CODE_USE_FOUNDRY", "1".into()));
    let mut opts = lab.opts(&env);
    let prompts = lab.work.path().join("prompts");
    opts.mcp_config_path = Some(write_mcp_config(&prompts, "abc123", Path::new("/usr/local/bin/craftcrew")).unwrap());
    let run = run_adapter(&ClaudeAdapter, &opts).unwrap();
    let _: Vec<AgentEvent> = run.events.iter().collect();
    assert!(run.wait().ok);

    let recorded: Value = serde_json::from_str(std::fs::read_to_string(&out).unwrap().trim()).unwrap();
    assert_eq!(recorded["agent"], "claude");
    assert_eq!(recorded["stdin"], "Make a new document");
    let present: Vec<&String> = recorded["api_vars"].as_object().unwrap().iter().filter(|(_, v)| **v == true).map(|(k, _)| k).collect();
    assert!(present.is_empty(), "API variables reached the agent: {present:?}");
    let argv: Vec<String> = serde_json::from_value(recorded["argv"].clone()).unwrap();
    assert_eq!(argv, ClaudeAdapter.build_command(&opts).args);
}

#[test]
fn real_mcp_calls_reach_the_server() {
    let craft = spawn_fake_craft(CraftApp::VectorCraft).unwrap();
    let lab = Lab::new();
    let config = lab.work.path().join("mcp.json");
    let server = json!({"mcpServers": {"craftcrew": {"command": fake_craft_bin().unwrap(), "args": ["mcp", "--connect", craft.port().to_string()]}}});
    std::fs::write(&config, server.to_string()).unwrap();
    let mut opts = lab.opts(&[("FAKE_MCP_CALLS", r#"[{"tool":"command_run","arguments":{"id":"file.new"}}]"#.into())]);
    opts.mcp_config_path = Some(config);
    let run = run_adapter(&ClaudeAdapter, &opts).unwrap();
    let events: Vec<AgentEvent> = run.events.iter().collect();
    assert!(run.wait().ok);
    assert!(events.contains(&AgentEvent::ToolCall { name: "mcp__craftcrew__command_run".into(), input: json!({"id": "file.new"}) }), "{events:?}");
    assert!(events.iter().any(|e| matches!(e, AgentEvent::ToolResult { name: Some(n), ok: true, .. } if n == "mcp__craftcrew__command_run")));
    assert_eq!(craft.executed().unwrap().iter().map(|(id, _)| id.as_str()).collect::<Vec<_>>(), ["file.new"]);
}

#[test]
fn the_mcp_config_names_ork_mcp() {
    assert_eq!(mcp_config(Path::new("/x/craftcrew"), "t1")["mcpServers"]["craftcrew"]["args"], json!(["mcp", "--task", "t1"]));
}

fn on_path(name: &str) -> Option<PathBuf> {
    std::env::split_paths(&std::env::var_os("PATH")?).map(|d| d.join(name)).find(|p| p.is_file())
}

/// Every flag the adapter uses (hidden ones too) passes the installed `claude`'s option parser:
/// with no prompt it stops at "Input must be provided", before asking the model.
#[test]
fn the_installed_claude_accepts_every_flag() {
    let Some(claude) = on_path("claude") else {
        eprintln!("claude is not on PATH: test skipped");
        return;
    };
    let lab = Lab::new();
    let system = lab.work.path().join("system.md");
    std::fs::write(&system, "You are an CraftCrew agent.").unwrap();
    let config = lab.work.path().join("mcp.json");
    std::fs::write(&config, r#"{"mcpServers":{}}"#).unwrap();
    let exchange = lab.work.path().join("CraftCrew/exchange");
    std::fs::create_dir_all(&exchange).unwrap();
    let mut opts = lab.opts(&[]);
    opts.bin = None;
    opts.mcp_config_path = Some(config);
    opts.append_system_prompt_file = Some(system);
    opts.max_turns = Some(3);
    opts.model = Some("sonnet".into());
    // The material and CraftCrew's secrets: deny rules in every mode but dangerous.
    let material = lab.work.path().join("Pictures/Concert");
    std::fs::create_dir_all(&material).unwrap();
    opts.read_dirs = vec![material];
    opts.secret_dirs = vec![lab.work.path().join(".craftcrew/tokens")];
    opts.secret_files = vec![lab.work.path().join(".craftcrew/config.toml")];
    for mode in PermissionMode::ALL {
        opts.permission = *mode;
        let args = ClaudeAdapter.build_command(&opts).args;
        assert!(args.iter().any(|a| a == "--max-turns") && args.iter().any(|a| a == "--append-system-prompt-file"));
        assert_eq!(
            args.iter().any(|a| a.starts_with("Read(//") && a.ends_with("/.craftcrew/tokens/**)")),
            *mode != PermissionMode::Dangerous,
            "{mode}"
        );
        let extra_env = path_with_bin_dir(&claude).into_iter().collect();
        let mut p =
            spawn_agent_process(&claude, &args, SpawnOptions { cwd: Some(lab.work.path().into()), stdin: AgentStdin::Bytes(Vec::new()), extra_env })
                .unwrap();
        let mut out = String::new();
        p.child.stdout.take().unwrap().read_to_string(&mut out).unwrap();
        p.child.stderr.take().unwrap().read_to_string(&mut out).unwrap();
        p.child.wait().unwrap();
        assert!(!out.contains("unknown option"), "{mode}: {out}");
        assert!(out.contains("Input must be provided"), "{mode}: {out}");
    }
}
