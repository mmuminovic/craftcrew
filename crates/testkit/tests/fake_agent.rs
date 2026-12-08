//! `fake-agent` as `claude` and `codex` running a task: fixtures replayed, what it was given
//! recorded, and real MCP calls to a real MCP server (`fake-craft mcp`).

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

use craftcrew_proto::{AgentKind, CraftApp};
use craftcrew_testkit::{agent_fixture, fake_bin_dir, fake_craft_bin, spawn_fake_craft};
use serde_json::{Value, json};

/// Run `<dir>/<agent> args` with `env`, `stdin` and `cwd`.
fn run(bin: &Path, args: &[&str], env: &[(&str, &str)], stdin: &str, cwd: &Path) -> (Output, Duration) {
    let mut cmd = Command::new(bin);
    cmd.args(args).envs(env.iter().copied()).current_dir(cwd).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    for var in
        ["FAKE_FIXTURE", "FAKE_MCP_CALLS", "FAKE_EXIT", "FAKE_DELAY_MS", "FAKE_STDERR", "FAKE_EMPTY_PROMPT", "FAKE_ARGS_OUT", "ANTHROPIC_API_KEY"]
    {
        if !env.iter().any(|(k, _)| *k == var) {
            cmd.env_remove(var);
        }
    }
    let started = Instant::now();
    let mut child = cmd.spawn().unwrap();
    child.stdin.take().unwrap().write_all(stdin.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    (out, started.elapsed())
}

fn agent_bin(dir: &tempfile::TempDir, agent: AgentKind) -> PathBuf {
    dir.path().join(agent.as_str())
}

fn read_jsonl(path: &Path) -> Vec<Value> {
    std::fs::read_to_string(path).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}

#[test]
fn replays_a_fixture_as_claude_and_records_what_it_got() {
    let bins = fake_bin_dir().unwrap();
    let work = tempfile::tempdir().unwrap();
    let args_out = work.path().join("args.jsonl");
    let fixture = agent_fixture(AgentKind::Claude, "mcp-tools");
    let (out, took) = run(
        &agent_bin(&bins, AgentKind::Claude),
        &["-p", "--output-format", "stream-json", "--verbose"],
        &[
            ("FAKE_FIXTURE", fixture.to_str().unwrap()),
            ("FAKE_DELAY_MS", "20"),
            ("FAKE_EXIT", "3"),
            ("FAKE_STDERR", "warning"),
            ("FAKE_ARGS_OUT", args_out.to_str().unwrap()),
            ("ANTHROPIC_API_KEY", "sk-ant-x"),
        ],
        "Make a new document",
        work.path(),
    );
    assert_eq!(out.status.code(), Some(3));
    assert_eq!(String::from_utf8(out.stdout).unwrap(), std::fs::read_to_string(&fixture).unwrap());
    assert_eq!(String::from_utf8(out.stderr).unwrap(), "warning\n");
    let lines = std::fs::read_to_string(&fixture).unwrap().lines().count();
    assert!(took >= Duration::from_millis(20 * lines as u64), "{took:?} for {lines} lines");

    let recorded = read_jsonl(&args_out);
    assert_eq!(recorded.len(), 1);
    let r = &recorded[0];
    assert_eq!(r["agent"], "claude");
    assert_eq!(r["argv"], json!(["-p", "--output-format", "stream-json", "--verbose"]));
    assert_eq!(Path::new(r["cwd"].as_str().unwrap()).canonicalize().unwrap(), work.path().canonicalize().unwrap());
    assert_eq!(r["stdin"], "Make a new document");
    // It reports which API variables it saw (here one was passed on purpose).
    assert_eq!(r["api_vars"]["ANTHROPIC_API_KEY"], true);
    assert_eq!(r["api_vars"]["OPENAI_API_KEY"], false);
}

#[test]
fn replays_as_codex_and_by_default_the_success_fixture() {
    let bins = fake_bin_dir().unwrap();
    let work = tempfile::tempdir().unwrap();
    let codex = agent_bin(&bins, AgentKind::Codex);
    let limit = agent_fixture(AgentKind::Codex, "limit");
    let args = ["-c", "forced_login_method=\"chatgpt\"", "exec", "--json", "-"];
    let (out, _) = run(&codex, &args, &[("FAKE_FIXTURE", limit.to_str().unwrap()), ("FAKE_EXIT", "1")], "x", work.path());
    assert_eq!((out.status.code(), String::from_utf8(out.stdout).unwrap()), (Some(1), std::fs::read_to_string(&limit).unwrap()));

    let (out, _) = run(&codex, &args, &[], "x", work.path());
    assert_eq!(String::from_utf8(out.stdout).unwrap(), std::fs::read_to_string(agent_fixture(AgentKind::Codex, "success")).unwrap());
    let (out, _) = run(&agent_bin(&bins, AgentKind::Claude), &["-p"], &[], "x", work.path());
    assert_eq!(String::from_utf8(out.stdout).unwrap(), std::fs::read_to_string(agent_fixture(AgentKind::Claude, "success")).unwrap());
    // Asking about the login still works as before.
    let (out, _) = run(&codex, &["login", "status"], &[], "", work.path());
    assert_eq!(String::from_utf8(out.stderr).unwrap(), "Logged in using ChatGPT\n");
}

#[test]
fn a_missing_fixture_is_an_error() {
    let bins = fake_bin_dir().unwrap();
    let work = tempfile::tempdir().unwrap();
    let (out, _) = run(&agent_bin(&bins, AgentKind::Claude), &["-p"], &[("FAKE_FIXTURE", "/missing.jsonl")], "Draw a logo", work.path());
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("/missing.jsonl"));
}

/// Started for a task with nothing on stdin, each answers as its real CLI does and runs
/// nothing; `FAKE_EMPTY_PROMPT` makes it refuse an argument instead.
#[test]
fn an_empty_prompt_is_answered_as_the_real_cli_does() {
    let bins = fake_bin_dir().unwrap();
    let work = tempfile::tempdir().unwrap();
    let args_out = work.path().join("args.jsonl");
    let recorded = [("FAKE_ARGS_OUT", args_out.to_str().unwrap())];
    let said = |agent, args: &[&str], env: &[(&str, &str)]| {
        // The Gemini agent's program is `agy`.
        let bin = if agent == AgentKind::Gemini { bins.path().join("agy") } else { agent_bin(&bins, agent) };
        let (out, _) = run(&bin, args, env, "", work.path());
        (out.status.code(), String::from_utf8(out.stdout).unwrap(), String::from_utf8(out.stderr).unwrap())
    };
    let (code, out, err) = said(AgentKind::Claude, &["-p", "--output-format", "stream-json"], &recorded);
    assert_eq!((code, out.as_str()), (Some(1), ""));
    assert_eq!(err, "Error: Input must be provided either through stdin or as a prompt argument when using --print\n");
    assert_eq!(said(AgentKind::Claude, &["-p", "--input-format", "stream-json"], &recorded), (Some(0), String::new(), String::new()));
    let (code, _, err) = said(AgentKind::Codex, &["exec", "--json", "-"], &recorded);
    assert_eq!((code, err.as_str()), (Some(1), "Reading prompt from stdin...\nNo prompt provided via stdin.\n"));
    let (code, out, err) = said(AgentKind::Gemini, &["--input-format", "stream-json", "--output-format", "stream-json"], &recorded);
    let init: Value = serde_json::from_str(out.trim()).unwrap();
    assert_eq!((code, init["event"].as_str(), err.as_str()), (Some(0), Some("init"), ""));
    assert!(!args_out.exists(), "an empty prompt is not a run");
    // The prompt among the arguments is a run.
    let (code, out, _) = said(AgentKind::Gemini, &["-p", "Draw a logo", "--output-format", "stream-json"], &[]);
    assert!(code == Some(0) && out.lines().count() > 1, "{out}");
    // A CLI that dropped a flag, and an account without the Auto mode.
    let refusal = [("FAKE_EMPTY_PROMPT", "error: unexpected argument '--json' found")];
    assert_eq!(
        said(AgentKind::Codex, &["exec", "--json", "-"], &refusal),
        (Some(2), String::new(), "error: unexpected argument '--json' found\n".to_owned())
    );
    let no_auto = [("FAKE_EMPTY_PROMPT", "auto-unavailable")];
    let (code, out, err) = said(AgentKind::Gemini, &["--input-format", "stream-json", "--mode", "auto"], &no_auto);
    assert!(code == Some(0) && out.contains("\"init\""), "{out}");
    assert_eq!(err, "warning: --mode auto is not available for this account; continuing in the default mode.\n");
    assert_eq!(said(AgentKind::Gemini, &["--input-format", "stream-json", "--mode", "plan"], &no_auto).2, "");
}

const CALLS: &str =
    r#"[{"tool":"ui_inspect","arguments":{}},{"tool":"command_run","arguments":{"id":"file.new","params":{}}},{"tool":"no_such_tool"}]"#;

#[test]
fn claude_calls_the_mcp_server_from_its_mcp_config() {
    let craft = spawn_fake_craft(CraftApp::VectorCraft).unwrap();
    let bins = fake_bin_dir().unwrap();
    let work = tempfile::tempdir().unwrap();
    let config = work.path().join("mcp.json");
    let server = json!({"mcpServers": {"vectorcraft": {"command": fake_craft_bin().unwrap(), "args": ["mcp", "--connect", craft.port().to_string(), "--app", "vectorcraft"]}}});
    std::fs::write(&config, server.to_string()).unwrap();
    let (out, _) = run(
        &agent_bin(&bins, AgentKind::Claude),
        &["-p", "--output-format", "stream-json", "--mcp-config", config.to_str().unwrap(), "--strict-mcp-config"],
        &[("FAKE_MCP_CALLS", CALLS)],
        "x",
        work.path(),
    );
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let lines: Vec<Value> = String::from_utf8(out.stdout).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    assert_eq!(lines[0]["subtype"], "init");
    assert_eq!(lines[0]["mcp_servers"], json!([{"name": "vectorcraft", "status": "connected"}]));
    let uses: Vec<&Value> = lines
        .iter()
        .filter(|l| l["type"] == "assistant")
        .filter_map(|l| l["message"]["content"].get(0))
        .filter(|c| c["type"] == "tool_use")
        .collect();
    assert_eq!(
        uses.iter().map(|u| u["name"].as_str().unwrap()).collect::<Vec<_>>(),
        ["mcp__vectorcraft__ui_inspect", "mcp__vectorcraft__command_run", "mcp__vectorcraft__no_such_tool"]
    );
    let results: Vec<&Value> = lines.iter().filter(|l| l["type"] == "user").map(|l| &l["message"]["content"][0]).collect();
    assert_eq!(results.iter().map(|r| r["is_error"].as_bool().unwrap()).collect::<Vec<_>>(), [false, false, true]);
    assert!(results[2]["content"][0]["text"].as_str().unwrap().contains("unknown tool"), "{:?}", results[2]);
    assert_eq!(lines.last().unwrap()["type"], "result");
    // The calls really reached the app.
    let executed = craft.executed().unwrap();
    assert_eq!(executed.iter().map(|(id, _)| id.as_str()).collect::<Vec<_>>(), ["file.new"]);
    assert!(craft.requests().unwrap().iter().any(|r| r["method"] == "ui.inspect"));
}

#[test]
fn codex_calls_the_mcp_server_from_its_config_overrides() {
    let craft = spawn_fake_craft(CraftApp::VectorCraft).unwrap();
    let bins = fake_bin_dir().unwrap();
    let work = tempfile::tempdir().unwrap();
    let command = format!("mcp_servers.vectorcraft.command={}", json!(fake_craft_bin().unwrap()));
    let args = format!("mcp_servers.vectorcraft.args={}", json!(["mcp", "--connect", craft.port().to_string()]));
    let (out, _) = run(
        &agent_bin(&bins, AgentKind::Codex),
        &["-c", "forced_login_method=\"chatgpt\"", "exec", "-c", &command, "-c", &args, "--json", "-"],
        &[("FAKE_MCP_CALLS", CALLS)],
        "x",
        work.path(),
    );
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let lines: Vec<Value> = String::from_utf8(out.stdout).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    let done: Vec<&Value> =
        lines.iter().filter(|l| l["type"] == "item.completed" && l["item"]["type"] == "mcp_tool_call").map(|l| &l["item"]).collect();
    assert_eq!(
        done.iter().map(|i| (i["tool"].as_str().unwrap(), i["status"].as_str().unwrap())).collect::<Vec<_>>(),
        [("ui_inspect", "completed"), ("command_run", "completed"), ("no_such_tool", "failed")]
    );
    assert_eq!(done[0]["server"], "vectorcraft");
    assert!(done[2]["error"]["message"].as_str().unwrap().contains("unknown tool"));
    assert_eq!(lines.first().unwrap()["type"], "thread.started");
    assert_eq!(lines.last().unwrap()["type"], "turn.completed");
    assert_eq!(craft.executed().unwrap().len(), 1);
}

#[test]
fn mcp_calls_without_a_server_fail() {
    let bins = fake_bin_dir().unwrap();
    let work = tempfile::tempdir().unwrap();
    let (out, _) = run(&agent_bin(&bins, AgentKind::Claude), &["-p"], &[("FAKE_MCP_CALLS", CALLS)], "x", work.path());
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("has no MCP servers"), "{out:?}");
}

#[test]
fn agy_answers_its_version_runs_a_fixture_and_needs_a_sign_in() {
    let bins = fake_bin_dir().unwrap();
    let work = tempfile::tempdir().unwrap();
    let agy = bins.path().join("agy");
    let (out, _) = run(&agy, &["--version"], &[], "", work.path());
    assert_eq!(String::from_utf8(out.stdout).unwrap(), "agy 1.4.3\n");
    let (out, _) = run(&agy, &["--version"], &[("FAKE_AGENT_VERSION", "1.3.0")], "", work.path());
    assert_eq!(String::from_utf8(out.stdout).unwrap(), "agy 1.3.0\n");

    // The prompt as a stream-json event on stdin; by default `gemini/ok.jsonl`.
    let args_out = work.path().join("args.jsonl");
    let stdin = "{\"event\":\"user\",\"message\":{\"content\":\"Draw\"}}\n";
    let argv = ["--input-format", "stream-json", "--output-format", "stream-json", "--print-timeout", "24h"];
    let (out, _) = run(&agy, &argv, &[("FAKE_ARGS_OUT", args_out.to_str().unwrap()), ("GEMINI_API_KEY", "AIza-x")], stdin, work.path());
    assert_eq!(out.status.code(), Some(0));
    // `<cwd>` in a fixture is filled in with the folder the agent runs in.
    let here = work.path().canonicalize().unwrap().display().to_string();
    let fixture = std::fs::read_to_string(agent_fixture(AgentKind::Gemini, "ok")).unwrap();
    assert!(fixture.contains("\"cwd\":\"<cwd>\""));
    assert_eq!(String::from_utf8(out.stdout).unwrap(), fixture.replace("<cwd>", &here));
    let r = &read_jsonl(&args_out)[0];
    assert_eq!((r["agent"].as_str(), r["stdin"].as_str()), (Some("gemini"), Some(stdin)));
    assert_eq!(r["api_vars"]["GEMINI_API_KEY"], true, "it reports Google's key when it gets one");

    // `-p … --output-format stream-json` and a fixture of its own.
    let fixture = agent_fixture(AgentKind::Gemini, "mcp-tools");
    let (out, _) = run(&agy, &["-p", "hi", "--output-format", "stream-json"], &[("FAKE_FIXTURE_GEMINI", fixture.to_str().unwrap())], "", work.path());
    assert_eq!(String::from_utf8(out.stdout).unwrap(), std::fs::read_to_string(&fixture).unwrap().replace("<cwd>", &here));

    // Not signed in, as agy 1.5.25: exit 1, an `ERROR` result on stdout, the sign-in on stderr.
    for state in [("FAKE_AUTH_GEMINI", "none"), ("FAKE_AGENT_STATE", "gemini=none")] {
        let (out, _) = run(&agy, &argv, &[state], stdin, work.path());
        assert_eq!(out.status.code(), Some(1), "{state:?}");
        assert_eq!(String::from_utf8(out.stdout).unwrap(), std::fs::read_to_string(agent_fixture(AgentKind::Gemini, "signed-out")).unwrap());
        let stderr = String::from_utf8(out.stderr).unwrap();
        assert!(stderr.starts_with("Authentication required. Please visit the URL to log in:"), "{state:?}: {stderr}");
        // `agy usage --json`, the sign-in question, says so at once.
        let (out, _) = run(&agy, &["usage", "--json"], &[state], "", work.path());
        assert_eq!(out.status.code(), Some(1), "{state:?}");
        assert!(out.stdout.is_empty());
        assert_eq!(String::from_utf8(out.stderr).unwrap().trim_end(), craftcrew_testkit::fake_agent::GEMINI_USAGE_SIGNED_OUT);
    }
    let (out, _) = run(&agy, &["usage", "--json"], &[], "", work.path());
    assert_eq!(out.status.code(), Some(0));
    assert!(serde_json::from_slice::<Value>(&out.stdout).is_ok(), "signed in: JSON");
    // Another agent's state is not Gemini's.
    let (out, _) = run(&agy, &argv, &[("FAKE_AGENT_STATE", "claude=none")], stdin, work.path());
    assert_eq!(out.status.code(), Some(0));
}
