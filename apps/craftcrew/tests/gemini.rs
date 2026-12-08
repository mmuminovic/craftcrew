//! Gemini (`agy`, the Antigravity CLI) end to end: the daemon runs `fake-agent` as `agy` (on the
//! sandbox's `PATH`), signed in when the sandbox home has `~/.gemini/antigravity-cli/` and the fake
//! answers `agy usage --json` (it does unless its state is `gemini=none`).

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::path::{Path, PathBuf};

use common::{Sandbox, sandbox_with_apps};
use craftcrew_core::db::Db;
use craftcrew_core::repo::{Task, TaskFilter, list_events, list_tasks};
use craftcrew_proto::{AgentKind, CraftApp, TaskState};
use craftcrew_testkit::make_fake_app_bundle;
use serde_json::{Value, json};

/// The conversation id in `gemini/ok.jsonl`.
const CONVERSATION: &str = "c3b66b04-872b-4fbe-a3a4-058a026ef20a";

/// VectorCraft installed; `agy` signed in (or not); the daemon started anew with `env`.
fn lab(signed_in: bool, env: &[(&str, String)]) -> Sandbox {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    if signed_in {
        std::fs::create_dir_all(s.tmp.path().join(".gemini/antigravity-cli")).unwrap();
    }
    s.craftcrew(&["daemon", "--stop"]);
    let mut env: Vec<(&str, String)> = env.to_vec();
    env.push(("FAKE_ARGS_OUT", s.tmp.path().join("args.jsonl").display().to_string()));
    let out = s.command(&["daemon"]).envs(env.iter().map(|(k, v)| (*k, v.as_str()))).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    s
}

fn text(out: &std::process::Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr))
}

fn db(s: &Sandbox) -> Db {
    Db::open(s.home().join("craftcrew.db")).unwrap()
}

/// Every task, oldest first.
fn tasks(s: &Sandbox) -> Vec<Task> {
    let mut all = db(s).with(|c| list_tasks(c, &TaskFilter::default())).unwrap();
    all.reverse();
    all
}

/// What each run of the fake `agy` got: `{agent, argv, cwd, stdin, api_vars}`.
fn runs(s: &Sandbox) -> Vec<Value> {
    std::fs::read_to_string(s.tmp.path().join("args.jsonl")).unwrap_or_default().lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}

/// The deny rules for CraftCrew's tokens and settings: each path as the daemon has it, and where
/// it really is when that differs (`/var/…` is `/private/var/…` on macOS), whether or not the
/// path is there yet (the home folder is).
fn secret_rules(s: &Sandbox) -> Vec<String> {
    let mut rules = Vec::new();
    let real_home = s.home().canonicalize().unwrap();
    for name in ["tokens", "config.toml"] {
        let path = s.home().join(name);
        let real = Some(real_home.join(name)).filter(|real| *real != path);
        for p in std::iter::once(path.clone()).chain(real) {
            rules.extend([format!("read_file({})", p.display()), format!("write_file({})", p.display())]);
        }
    }
    rules
}

fn argv(run: &Value) -> Vec<String> {
    run["argv"].as_array().unwrap().iter().map(|a| a.as_str().unwrap().to_owned()).collect()
}

fn after(argv: &[String], flag: &str) -> Option<String> {
    argv.iter().position(|a| a == flag).and_then(|i| argv.get(i + 1)).cloned()
}

/// The prompt `agy` read: the `user` event on its stdin.
fn prompt(run: &Value) -> String {
    let event: Value = serde_json::from_str(run["stdin"].as_str().unwrap().trim_end()).unwrap();
    assert_eq!(event["event"], "user");
    event["message"]["content"].as_str().unwrap().to_owned()
}

fn read_json(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))).unwrap()
}

#[test]
fn a_task_runs_with_the_hub_its_settings_instructions_and_skills() {
    let s = lab(true, &[]);
    let out = s.craftcrew(&["run", "Draw a fox logo", "--agent", "gemini", "--apps", "vectorcraft"]);
    let shown = text(&out);
    assert!(out.status.success(), "{shown}");
    assert!(shown.contains("[vectorcraft·gemini] OK"), "{shown}");

    // Done, with its conversation, final text and usage.
    let all = tasks(&s);
    let task = all.last().unwrap();
    assert_eq!((task.agent, task.state), (Some(AgentKind::Gemini), TaskState::Done), "{:?}", task.error);
    assert_eq!(task.final_text.as_deref(), Some("OK"));
    assert_eq!(task.session_id.as_deref(), Some(CONVERSATION));
    let usage = task.usage.clone().unwrap();
    assert_eq!(
        (usage["input_tokens"].as_u64(), usage["output_tokens"].as_u64(), usage["cache_read_tokens"].as_u64()),
        (Some(9120), Some(2), Some(4096))
    );
    let events = db(&s).with(|c| list_events(c, &task.id, 0, None)).unwrap();
    assert!(events.iter().any(|e| e.kind == "text" && e.payload.to_string().contains("OK")), "{events:?}");

    // The folder: the hub as the only MCP server, and the settings that let its tools run.
    let dir = s.workspace().join("tasks").join(&task.id);
    let mcp = read_json(&dir.join(".agents/mcp_config.json"));
    let server = &mcp["mcpServers"]["craftcrew"];
    assert_eq!(mcp["mcpServers"].as_object().unwrap().len(), 1);
    assert!(Path::new(server["command"].as_str().unwrap()).is_absolute(), "{server}");
    assert_eq!(server["args"], json!(["mcp", "--task", task.id]));
    // The hub is allowed; CraftCrew's tokens and settings are neither read nor written.
    assert_eq!(read_json(&dir.join(".agents/settings.json")), json!({"permissions": {"allow": ["mcp(craftcrew/*)"], "deny": secret_rules(&s)}}));
    assert!(std::fs::read_to_string(dir.join(".agents/.craftcrew-managed")).unwrap().contains("mcp_config.json"));

    // The prompt only on stdin: CraftCrew's instructions first, with the skills in `.agents/skills`.
    let run = runs(&s).into_iter().find(|r| r["agent"] == "gemini").unwrap();
    let args = argv(&run);
    assert!(!args.iter().any(|a| a.contains("Draw a fox logo")), "{args:?}");
    assert_eq!(after(&args, "--output-format").as_deref(), Some("stream-json"));
    assert_eq!(after(&args, "--conversation"), None, "a new conversation");
    let text = prompt(&run);
    assert!(text.ends_with("---\n\nDraw a fox logo"), "{text}");
    let skills = dir.join(".agents/skills");
    let basics = skills.join("craftcrew-basics/SKILL.md");
    assert!(basics.is_file());
    assert!(text.contains("## Skills") && text.contains(&format!("(`{}`)", basics.display())), "{text}");
    assert!(Path::new(run["cwd"].as_str().unwrap()).canonicalize().unwrap() == dir.canonicalize().unwrap());
    for var in ["GEMINI_API_KEY", "GOOGLE_API_KEY"] {
        assert_eq!(run["api_vars"][var], false);
    }
}

#[test]
fn material_is_added_and_never_writable() {
    let s = lab(true, &[]);
    let material = s.tmp.path().join("Concert");
    std::fs::create_dir_all(&material).unwrap();
    std::fs::write(material.join("a.jpg"), "x").unwrap();
    let out = s.craftcrew(&["run", "Retouch them", "--agent", "gemini", "--apps", "vectorcraft", "--folder", material.to_str().unwrap()]);
    assert!(out.status.success(), "{}", text(&out));
    let real = material.canonicalize().unwrap();
    let args = argv(&runs(&s)[0]);
    assert!(args.windows(2).any(|w| w[0] == "--add-dir" && Path::new(&w[1]) == real), "{args:?}");
    let task = tasks(&s).pop().unwrap();
    let settings = read_json(&s.workspace().join("tasks").join(&task.id).join(".agents/settings.json"));
    // The material may not be written, CraftCrew's tokens and settings neither read nor written.
    assert_eq!(settings["permissions"]["deny"], json!([vec![format!("write_file({})", real.display())], secret_rules(&s)].concat()));
    // "Dangerously skip permissions" is complete: the folder is added, and nothing is denied.
    let out = s.craftcrew(&[
        "run",
        "Anything goes",
        "--agent",
        "gemini",
        "--apps",
        "vectorcraft",
        "--folder",
        material.to_str().unwrap(),
        "--dangerously-skip-permissions",
    ]);
    assert!(out.status.success(), "{}", text(&out));
    let args = argv(&runs(&s)[1]);
    assert!(args.windows(2).any(|w| w[0] == "--add-dir" && Path::new(&w[1]) == real), "{args:?}");
    assert_eq!(args.last().map(String::as_str), Some("--dangerously-skip-permissions"));
    let task = tasks(&s).pop().unwrap();
    let settings = read_json(&s.workspace().join("tasks").join(&task.id).join(".agents/settings.json"));
    assert_eq!(settings["permissions"], json!({"allow": ["mcp(craftcrew/*)"]}), "no deny rule");
}

#[test]
fn a_session_with_gemini_goes_on_with_its_conversation() {
    let s = lab(true, &[]);
    let out = s.craftcrew(&["session", "send", "--agent", "gemini", "--app", "vectorcraft", "Draw a fox logo"]);
    assert!(out.status.success(), "{}", text(&out));
    let first = tasks(&s).pop().unwrap();
    assert_eq!((first.agent, first.state), (Some(AgentKind::Gemini), TaskState::Done), "{:?}", first.error);
    let session = first.crew_session.clone().unwrap();
    let out = s.craftcrew(&["session", "send", "--id", &session, "--agent", "gemini", "--app", "vectorcraft", "Make it red"]);
    assert!(out.status.success(), "{}", text(&out));
    let second = tasks(&s).pop().unwrap();
    assert_eq!(second.state, TaskState::Done, "{:?}", second.error);

    let runs = runs(&s);
    assert_eq!(runs.len(), 2);
    assert_eq!(after(&argv(&runs[0]), "--conversation"), None);
    assert_eq!(after(&argv(&runs[1]), "--conversation").as_deref(), Some(CONVERSATION), "the same conversation");
    // A continued conversation keeps its instructions: only the new message, with what is its own
    // under it (which message it is, where its results go).
    let second = prompt(&runs[1]);
    assert!(
        second.starts_with("Make it red\n\n---\nCraftCrew's note on this message (not the user's words):\n- This is message 2 of the session."),
        "{second}"
    );
    assert!(!second.contains("# CraftCrew — instructions for the agent"), "{second}");
    let folder = s.workspace().join("sessions").join(&session);
    for r in &runs {
        assert_eq!(PathBuf::from(r["cwd"].as_str().unwrap()).canonicalize().unwrap(), folder.canonicalize().unwrap(), "one folder");
    }
    // The fake `agy` log saw the conversation too.
    let calls = s.agent_calls();
    assert!(calls.iter().any(|c| c["agent"] == "gemini" && c["args"].as_array().unwrap().iter().any(|a| a == CONVERSATION)), "{calls:?}");
}

#[test]
fn the_default_agent_and_its_concurrency() {
    let s = lab(true, &[]);
    let config = s.config();
    assert!(config.contains("# Agent when a task does not say otherwise: claude | codex | gemini\n"), "{config}");
    assert!(config.contains("# Gemini (Antigravity CLI) agents\ngemini = 1\n"), "{config}");
    s.ok(&["config", "set", "default_agent", "gemini"]);
    assert_eq!(s.ok(&["config", "get", "default_agent"]), "gemini\n");
    s.ok(&["config", "set", "concurrency.gemini", "2"]);
    let out = s.craftcrew(&["run", "Draw a logo", "--apps", "vectorcraft"]);
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(tasks(&s).pop().unwrap().agent, Some(AgentKind::Gemini));
}

#[test]
fn without_a_sign_in_the_task_fails_with_what_to_do() {
    // Never signed in: no `~/.gemini/antigravity-cli`, so the check before the run refuses.
    let s = lab(false, &[]);
    let out = s.craftcrew(&["run", "Draw a logo", "--agent", "gemini", "--apps", "vectorcraft"]);
    assert!(!out.status.success());
    let task = tasks(&s).pop().unwrap();
    assert_eq!(task.state, TaskState::Failed);
    assert!(task.error.as_deref().unwrap().contains("sign in by running `agy` once"), "{:?}", task.error);
    assert!(runs(&s).is_empty(), "agy was not started");

    // `agy` ran here once (its folder is there) but is signed out: `agy usage --json` says so, the
    // task fails with the same advice and no run starts (a real one would wait a minute for a
    // sign-in in a browser).
    let s = lab(true, &[]);
    s.set_fake_auth("gemini=none");
    let out = s.craftcrew(&["run", "Draw a logo", "--agent", "gemini", "--apps", "vectorcraft"]);
    assert!(!out.status.success());
    let task = tasks(&s).pop().unwrap();
    assert_eq!(task.state, TaskState::Failed);
    assert!(task.error.as_deref().unwrap().contains("sign in by running `agy` once"), "{:?}", task.error);
    assert!(runs(&s).is_empty(), "agy was not started");
}

#[test]
fn doctor_has_a_gemini_line_and_a_missing_agy_is_a_warning() {
    let s = lab(true, &[]);
    std::fs::create_dir_all(s.tmp.path().join(".gemini/config")).unwrap();
    std::fs::write(s.tmp.path().join(".gemini/config/mcp_config.json"), r#"{"mcpServers": {"github": {"command": "gh"}}}"#).unwrap();
    let out = s.ok(&["doctor"]);
    let line = out.lines().find(|l| l.trim_start().starts_with("Gemini:")).unwrap();
    assert!(line.contains(craftcrew_testkit::fake_agent::GEMINI_VERSION) && line.contains("✓ Google account") && line.ends_with("/agy"), "{line}");
    assert!(out.contains("Gemini tasks also load your own agy MCP servers (github)"), "{out}");

    // Without `agy` on PATH: a warning with how to install it, and doctor still passes.
    let bin = s.tmp.path().join("agents-bin/agy");
    std::fs::remove_file(&bin).unwrap();
    let out = s.craftcrew(&["doctor"]);
    let shown = text(&out);
    assert!(out.status.success(), "{shown}");
    assert!(shown.contains("curl -fsSL https://antigravity.google/cli/install.sh | bash"), "{shown}");
}
