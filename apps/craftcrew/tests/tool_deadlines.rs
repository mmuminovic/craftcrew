//! Each agent CLI waits for one answer of the hub a little longer than the hub can take (the wait
//! for an approval, `approval_timeout_s`, then the work: `[hub] job_minutes` for a followed
//! export, never less than the ten minutes of one media call), plus five minutes: Codex with
//! the hub's `tool_timeout_sec`, Claude Code with the hub's `timeout` in its MCP configuration
//! and both of its environment limits, `agy` with `timeoutSeconds` in the workspace's MCP
//! configuration. The daemon runs `fake-agent`, which records what it was started with.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::path::Path;

use common::{Sandbox, sandbox_with_apps};
use craftcrew_proto::CraftApp;
use craftcrew_testkit::make_fake_app_bundle;
use serde_json::{Value, json};

fn lab() -> Sandbox {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    std::fs::create_dir_all(s.tmp.path().join(".gemini/antigravity-cli")).unwrap();
    s.craftcrew(&["daemon", "--stop"]);
    let args = s.tmp.path().join("args.jsonl").display().to_string();
    let out = s.command(&["daemon"]).env("FAKE_ARGS_OUT", &args).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    s
}

/// What the last run of an agent was started with.
fn last_run(s: &Sandbox) -> Value {
    let text = std::fs::read_to_string(s.tmp.path().join("args.jsonl")).unwrap();
    serde_json::from_str(text.lines().last().unwrap()).unwrap()
}

fn json_file(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))).unwrap()
}

/// The deadline (seconds) each of the three agents gets for the hub, one task each.
fn deadlines(s: &Sandbox) -> (u64, u64, u64) {
    // Codex: among the hub's settings.
    s.ok(&["run", "Draw a logo", "--agent", "codex", "--apps", "vectorcraft"]);
    let argv: Vec<String> = serde_json::from_value(last_run(s)["argv"].clone()).unwrap();
    let setting = argv.iter().find_map(|a| a.strip_prefix("mcp_servers.craftcrew.tool_timeout_sec=")).unwrap_or_else(|| panic!("{argv:?}"));
    let codex: u64 = setting.parse().unwrap();

    // Claude Code: the hub's entry in its MCP configuration, and its environment.
    s.ok(&["run", "Draw a logo", "--agent", "claude", "--apps", "vectorcraft"]);
    let run = last_run(s);
    let argv: Vec<String> = serde_json::from_value(run["argv"].clone()).unwrap();
    let config = argv.iter().position(|a| a == "--mcp-config").and_then(|i| argv.get(i + 1)).unwrap();
    let claude_ms = json_file(Path::new(config))["mcpServers"]["craftcrew"]["timeout"].as_u64().unwrap();
    let ms = claude_ms.to_string();
    assert_eq!(run["tool_env"], json!({"MCP_TOOL_TIMEOUT": ms, "CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT": ms}));
    assert_eq!(claude_ms % 1000, 0);

    // Gemini: the hub's entry in the workspace's MCP configuration.
    s.ok(&["run", "Draw a logo", "--agent", "gemini", "--apps", "vectorcraft"]);
    let run = last_run(s);
    assert_eq!(run["tool_env"], json!({}), "agy reads no such variable");
    let workspace = json_file(&Path::new(run["cwd"].as_str().unwrap()).join(".agents/mcp_config.json"));
    let agy = workspace["mcpServers"]["craftcrew"]["timeoutSeconds"].as_u64().unwrap();
    (codex, claude_ms / 1000, agy)
}

#[test]
fn each_agent_waits_a_little_longer_than_the_hub() {
    let s = lab();
    // As installed: 5 minutes for an approval, 60 for a followed job, 5 to spare.
    assert_eq!(deadlines(&s), (4200, 4200, 4200));
    // A longer limit for long renders.
    s.ok(&["config", "set", "hub.job_minutes", "90"]);
    assert_eq!(deadlines(&s), (6000, 6000, 6000));
    // A short one: a media call (or one wait of `media_job`) may still take its ten minutes.
    s.ok(&["config", "set", "hub.job_minutes", "1"]);
    assert_eq!(deadlines(&s), (1200, 1200, 1200));
    // A longer wait for the user's approval comes before the work.
    s.ok(&["config", "set", "approval_timeout_s", "1800"]);
    assert_eq!(deadlines(&s), (2700, 2700, 2700));
}
