//! The Codex adapter end to end with `fake-agent` as `codex`: fixtures through the runner, what
//! the process gets, the step limit; and the installed `codex` accepting every combination of
//! flags the adapter makes.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use craftcrew_agents::adapter::{AgentAdapter, AgentRunOptions, LineParser as _, McpHub};
use craftcrew_agents::codex::{CodexAdapter, CodexParser};
use craftcrew_agents::run::{AgentResult, CancelTimings, run_adapter, run_adapter_with};
use craftcrew_agents::spawn::{AgentStdin, SpawnOptions, path_with_bin_dir, spawn_agent_process};
use craftcrew_proto::{AgentEvent, AgentKind, CraftApp, PermissionMode};
use craftcrew_testkit::{agent_fixture, fake_bin_dir, real_agent_fixture};
use serde_json::{Value, json};

const THREAD: &str = "0199d1a2-7c3e-7f10-9b2a-5e8d4c6f1a20";

struct Lab {
    bins: tempfile::TempDir,
    work: tempfile::TempDir,
}

impl Lab {
    fn new() -> Self {
        Self { bins: fake_bin_dir().unwrap(), work: tempfile::tempdir().unwrap() }
    }

    fn task_dir(&self) -> PathBuf {
        let dir = self.work.path().join("CraftCrew/tasks/abc123");
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn opts(&self, env: &[(&str, String)]) -> AgentRunOptions {
        let mut o = AgentRunOptions::new(self.task_dir(), self.work.path().join("CraftCrew"), "Make a new document", PermissionMode::Standard);
        o.bin = Some(self.bins.path().join("codex"));
        o.mcp_hub = Some(McpHub { craftcrew: "/usr/local/bin/craftcrew".into(), task_id: "abc123".into() });
        o.instructions = Some("You are an CraftCrew agent.".into());
        o.extra_env = env.iter().map(|(k, v)| ((*k).to_owned(), v.clone())).collect();
        o
    }

    fn run_with(&self, opts: &AgentRunOptions) -> (Vec<AgentEvent>, AgentResult) {
        let run = run_adapter(&CodexAdapter, opts).unwrap();
        let events = run.events.iter().collect();
        (events, run.wait())
    }

    /// A run that stops itself is given SIGTERM `term_after` after SIGINT.
    fn run_stopping(&self, opts: &AgentRunOptions, term_after: Duration) -> (Vec<AgentEvent>, AgentResult) {
        let stop = CancelTimings { term_after, kill_after: Duration::from_secs(5) };
        let run = run_adapter_with(&CodexAdapter, opts, stop).unwrap();
        let events = run.events.iter().collect();
        (events, run.wait())
    }

    fn run(&self, env: &[(&str, String)]) -> (Vec<AgentEvent>, AgentResult) {
        self.run_with(&self.opts(env))
    }
}

fn fixture(name: &str) -> String {
    agent_fixture(AgentKind::Codex, name).display().to_string()
}

/// What the real `codex` printed: `input_tokens` already includes the cached ones; there is no
/// size of a single request, so no context.
#[test]
fn usage_of_the_real_output() {
    let mut parser = CodexParser::new(None);
    let events: Vec<AgentEvent> =
        std::fs::read_to_string(real_agent_fixture(AgentKind::Codex)).unwrap().lines().flat_map(|l| parser.parse_line(l)).collect();
    let usage: Vec<&AgentEvent> = events.iter().filter(|e| matches!(e, AgentEvent::Usage { .. })).collect();
    assert_eq!(
        usage,
        [&AgentEvent::Usage {
            input_tokens: Some(14_259),
            output_tokens: Some(5),
            turns: Some(1),
            cache_read_tokens: Some(12_288),
            cache_write_tokens: Some(0),
            context_tokens: None,
        }]
    );
}

#[test]
fn success() {
    let (events, result) = Lab::new().run(&[("FAKE_FIXTURE", fixture("success"))]);
    assert_eq!(
        events,
        [
            AgentEvent::SessionStarted { session_id: THREAD.into() },
            AgentEvent::Text { text: "OK".into() },
            AgentEvent::Usage {
                input_tokens: Some(14_259),
                output_tokens: Some(5),
                turns: Some(1),
                cache_read_tokens: Some(12_288),
                cache_write_tokens: Some(0),
                context_tokens: None,
            },
            AgentEvent::Done { ok: true, final_text: Some("OK".into()) },
        ]
    );
    assert!(result.ok);
    assert_eq!(result.session_id.as_deref(), Some(THREAD));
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

/// Pictures go to Codex as `--image <file>`, for a new and a resumed run, and the prompt says
/// which file each one is. The fake records what it was handed.
#[test]
fn pictures_go_with_the_prompt() {
    use craftcrew_agents::adapter::PromptImage;
    let lab = Lab::new();
    let out = lab.work.path().join("args.jsonl");
    let mut opts = lab.opts(&[("FAKE_ARGS_OUT", out.display().to_string())]);
    let (photo, logo) = (craftcrew_testkit::media::media_fixture("image.jpg"), craftcrew_testkit::media::media_fixture("image.png"));
    // The first is a smaller copy of the user's photo, the second the user's own file.
    opts.images = vec![PromptImage { file: photo.clone(), source: "/Users/ana/Pictures/photo.jpg".into() }, PromptImage::of(&logo)];
    let (_, result) = lab.run_with(&opts);
    assert!(result.ok);
    let mut resumed = opts.clone();
    resumed.resume_session_id = Some(THREAD.into());
    assert!(lab.run_with(&resumed).1.ok);

    let recorded: Vec<Value> = std::fs::read_to_string(&out).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    assert_eq!(recorded.len(), 2);
    let note =
        format!("\n\n---\nPictures sent with this message (attached), in this order:\n1. `/Users/ana/Pictures/photo.jpg`\n2. `{}`\n", logo.display());
    for (r, resumed) in recorded.iter().zip([false, true]) {
        assert_eq!(
            r["images"],
            json!([
                {"path": photo.display().to_string(), "media_type": "image/jpeg", "bytes": std::fs::metadata(&photo).unwrap().len()},
                {"path": logo.display().to_string(), "media_type": "image/png", "bytes": std::fs::metadata(&logo).unwrap().len()},
            ]),
            "resumed={resumed}"
        );
        let argv: Vec<String> = serde_json::from_value(r["argv"].clone()).unwrap();
        // Each picture has its own flag, and a flag follows the last one (`--image` takes every
        // word after it): the `-` of the prompt is never taken for a file.
        let at: Vec<usize> = argv.iter().enumerate().filter(|(_, a)| *a == "--image").map(|(i, _)| i).collect();
        assert_eq!(at.len(), 2, "{argv:?}");
        assert_eq!(argv[at[1] + 2], "-c", "{argv:?}");
        assert_eq!(argv.last().map(String::as_str), Some("-"));
        assert_eq!(argv.iter().any(|a| a == "resume"), resumed);
        let stdin = r["stdin"].as_str().unwrap();
        assert!(stdin.ends_with(&format!("Make a new document{note}")), "{stdin}");
    }
    // Without pictures: no flag and the prompt as it is.
    opts.images.clear();
    assert!(lab.run_with(&opts).1.ok);
    let last: Value = serde_json::from_str(std::fs::read_to_string(&out).unwrap().lines().last().unwrap()).unwrap();
    assert_eq!(last["images"], json!([]));
    assert!(!last["argv"].as_array().unwrap().contains(&json!("--image")));
    assert!(last["stdin"].as_str().unwrap().ends_with("Make a new document"));
}

/// A shell command is a call and its result: one that worked, one that failed with its output,
/// and one the approval policy refused, which the end of the turn names.
#[test]
fn shell_commands_are_events() {
    let lab = Lab::new();
    let (events, result) = lab.run(&[("FAKE_FIXTURE", fixture("command"))]);
    assert_eq!(
        outside(&events, &lab.task_dir()),
        [
            "→ shell /bin/zsh -lc 'ls assets'",
            "ok shell: logo.svg notes.md",
            "→ shell /bin/zsh -lc 'cat missing.txt'",
            "failed shell: cat: missing.txt: No such file or directory",
            "→ shell /bin/zsh -lc 'rm -rf ~/Documents'",
            "failed shell: refused by the permission mode",
            "says The folder has logo.svg and notes.md.",
            "error 1 tool call was refused by the permission mode: shell",
        ]
    );
    // The refusal is said; the run is what Codex made of it.
    assert!(result.ok);
    assert!(matches!(events.last(), Some(AgentEvent::Done { ok: true, .. })), "{events:?}");
    assert!(events.iter().any(|e| matches!(e, AgentEvent::Usage { turns: Some(4), .. })), "every finished item is a step: {events:?}");
}

/// A patch gives a call, its result and a written file for each file it added or updated (not
/// for one it deleted, and none when it was not applied).
#[test]
fn a_patch_gives_the_files_it_wrote() {
    let lab = Lab::new();
    let (events, result) = lab.run(&[("FAKE_FIXTURE", fixture("file-change"))]);
    assert_eq!(
        outside(&events, &lab.task_dir()),
        [
            "→ apply_patch <task>/assets/notes.md (+2)",
            "ok apply_patch: add notes.md, update logo.svg, delete old.txt",
            "wrote <task>/assets/notes.md",
            "wrote <task>/assets/logo.svg",
            "→ apply_patch <task>/assets/locked.md",
            "failed apply_patch: the patch was not applied: update locked.md",
            "says I wrote notes.md and changed logo.svg.",
        ]
    );
    assert!(result.ok);
}

#[test]
fn a_web_search_is_an_event() {
    let lab = Lab::new();
    let (events, result) = lab.run(&[("FAKE_FIXTURE", fixture("web-search"))]);
    assert_eq!(outside(&events, &lab.task_dir()), ["→ web_search A3 poster size in millimetres", "ok web_search: ", "says A3 is 297 × 420 mm."]);
    assert!(result.ok);
}

#[test]
fn mcp_tools_and_a_screenshot() {
    let (events, result) = Lab::new().run(&[("FAKE_FIXTURE", fixture("mcp-tools"))]);
    let execute = json!({"app": "vectorcraft", "command": "file.new", "params": {}});
    let shot = "/Users/ana/CraftCrew/tasks/abc123/vectorcraft-20261012-144240.png";
    assert_eq!(
        events,
        [
            AgentEvent::SessionStarted { session_id: THREAD.into() },
            AgentEvent::ToolCall { name: "mcp__craftcrew__app_execute".into(), input: execute },
            AgentEvent::ToolResult {
                name: Some("mcp__craftcrew__app_execute".into()),
                ok: true,
                summary: r#"{"ok":true,"result":{"document":"Untitled-1"}}"#.into()
            },
            AgentEvent::ToolCall { name: "mcp__craftcrew__app_screenshot".into(), input: json!({"app": "vectorcraft"}) },
            AgentEvent::ToolResult { name: Some("mcp__craftcrew__app_screenshot".into()), ok: true, summary: format!(r#"{{"path":"{shot}"}}"#) },
            AgentEvent::Screenshot { app: CraftApp::VectorCraft, path: shot.into() },
            AgentEvent::Text { text: "I made a new document and a screenshot.".into() },
            AgentEvent::Usage {
                input_tokens: Some(31_877),
                output_tokens: Some(212),
                turns: Some(3),
                cache_read_tokens: Some(24_576),
                cache_write_tokens: Some(0),
                context_tokens: None,
            },
            AgentEvent::Done { ok: true, final_text: Some("I made a new document and a screenshot.".into()) },
        ]
    );
    assert!(result.ok);
}

#[test]
fn error() {
    let (events, result) = Lab::new().run(&[("FAKE_FIXTURE", fixture("error")), ("FAKE_EXIT", "1".into())]);
    let msg = "stream disconnected before completion: error sending request for url (https://chatgpt.com/backend-api/codex/responses)";
    assert_eq!(
        events[1..],
        [
            AgentEvent::ToolCall {
                name: "mcp__craftcrew__app_execute".into(),
                input: json!({"app": "vectorcraft", "command": "file.new", "params": {}})
            },
            AgentEvent::ToolResult {
                name: Some("mcp__craftcrew__app_execute".into()),
                ok: false,
                summary: "VectorCraft is not running with a control channel".into()
            },
            AgentEvent::Error { message: msg.into() },
            AgentEvent::Done { ok: false, final_text: Some(msg.into()) },
        ]
    );
    assert!(!result.ok);
    assert_eq!(result.limit, None);
}

#[test]
fn limit() {
    let (events, result) = Lab::new().run(&[("FAKE_FIXTURE", fixture("limit")), ("FAKE_EXIT", "1".into())]);
    let limits: Vec<&AgentEvent> = events.iter().filter(|e| matches!(e, AgentEvent::LimitReached { .. })).collect();
    assert_eq!(limits.len(), 1, "{events:?}");
    assert!(!events.iter().any(|e| matches!(e, AgentEvent::Error { .. })), "{events:?}");
    assert!(matches!(events.last(), Some(AgentEvent::Done { ok: false, .. })));
    // "try again at Oct 14th, 2026 3:05 PM", in the Mac's own time zone.
    assert!(result.limit.and_then(|l| l.resets_at_ms).is_some());
}

#[test]
fn what_the_process_gets() {
    let lab = Lab::new();
    let out = lab.work.path().join("args.jsonl");
    let mut env: Vec<(&str, String)> = vec![("FAKE_ARGS_OUT", out.display().to_string())];
    for var in craftcrew_agents::env::REMOVED_VARS {
        env.push((var, "secret".into()));
    }
    let opts = lab.opts(&env);
    let (_, result) = lab.run_with(&opts);
    assert!(result.ok);

    let mut resumed = opts.clone();
    resumed.resume_session_id = Some(THREAD.into());
    let (_, result) = lab.run_with(&resumed);
    assert!(result.ok);

    let recorded: Vec<Value> = std::fs::read_to_string(&out).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    for (r, o) in recorded.iter().zip([&opts, &resumed]) {
        let present: Vec<&String> = r["api_vars"].as_object().unwrap().iter().filter(|(_, v)| **v == true).map(|(k, _)| k).collect();
        assert!(present.is_empty(), "API variables reached the agent: {present:?}");
        let argv: Vec<String> = serde_json::from_value(r["argv"].clone()).unwrap();
        assert_eq!(argv, CodexAdapter.build_command(o).args);
        // A resumed run has no -C: the process itself starts in the task folder.
        assert_eq!(Path::new(r["cwd"].as_str().unwrap()).canonicalize().unwrap(), lab.task_dir().canonicalize().unwrap());
    }
    assert_eq!(recorded[0]["stdin"], "You are an CraftCrew agent.\n\n---\n\nMake a new document");
    assert_eq!(recorded[1]["stdin"], "Make a new document");
    let resumed_argv = recorded[1]["argv"].as_array().unwrap();
    assert_eq!(resumed_argv.get(2..5), Some(&[json!("exec"), json!("resume"), json!(THREAD)][..]));
    assert!(resumed_argv.contains(&json!(r#"mcp_servers.craftcrew.args=["mcp","--task","abc123"]"#)));
}

#[test]
fn too_many_steps_stop_the_process() {
    let lab = Lab::new();
    // Each line 300 ms after the one before: the stop (SIGINT at once, or SIGTERM 50 ms later when
    // the tests were started with SIGINT ignored) comes long before the next line.
    let mut opts = lab.opts(&[("FAKE_FIXTURE", fixture("mcp-tools")), ("FAKE_DELAY_MS", "300".into())]);
    opts.max_turns = Some(1);
    let (events, result) = lab.run_stopping(&opts, Duration::from_millis(50));
    assert_eq!(events.last(), Some(&AgentEvent::Done { ok: false, final_text: Some(craftcrew_agents::adapter::turns_exceeded(Some(1))) }));
    // The second finished step went over the limit: nothing after it (no final message, no usage).
    assert!(!events.iter().any(|e| matches!(e, AgentEvent::Text { .. } | AgentEvent::Usage { .. })), "{events:?}");
    assert_eq!(events.iter().filter(|e| matches!(e, AgentEvent::ToolResult { .. })).count(), 2, "{events:?}");
    assert!(!result.ok);
    assert!(result.out_of_turns && result.session_id.is_some(), "{result:?}");
    assert!(result.signal.is_some() || result.exit_code != Some(0), "{result:?}");
}

fn on_path(name: &str) -> Option<PathBuf> {
    std::env::split_paths(&std::env::var_os("PATH")?).map(|d| d.join(name)).find(|p| p.is_file())
}

/// Every combination the adapter makes (4 modes × new/resumed, model, output schema) passes the
/// installed `codex`'s argument parser: with an empty prompt it stops at "No prompt provided",
/// before asking the model.
#[test]
fn the_installed_codex_accepts_every_combination() {
    let Some(codex) = on_path("codex") else {
        eprintln!("codex is not on PATH: test skipped");
        return;
    };
    let lab = Lab::new();
    let schema = lab.work.path().join("schema.json");
    std::fs::write(&schema, r#"{"type":"object","properties":{"ok":{"type":"boolean"}},"required":["ok"],"additionalProperties":false}"#).unwrap();
    std::fs::create_dir_all(lab.work.path().join("CraftCrew/exchange")).unwrap();
    for mode in PermissionMode::ALL {
        for resume in [false, true] {
            let mut opts = lab.opts(&[]);
            opts.bin = None;
            opts.permission = *mode;
            opts.model = Some("gpt-5.5-codex".into());
            opts.output_schema = Some(schema.clone());
            opts.resume_session_id = resume.then(|| "00000000-0000-7000-8000-000000000000".into());
            // What the runner adds to keep the user's own skills and MCP servers out.
            (opts.codex_user_skills, opts.codex_user_mcp_servers) = users_own();
            // Two pictures with the prompt.
            opts.images = ["image.jpg", "image.png"]
                .iter()
                .map(|name| craftcrew_agents::adapter::PromptImage::of(craftcrew_testkit::media::media_fixture(name)))
                .collect();
            let args = CodexAdapter.build_command(&opts).args;
            assert!(args.iter().any(|a| a == "features.plugins=false"), "{args:?}");
            assert_eq!(args.iter().filter(|a| *a == "--image").count(), 2, "{args:?}");
            let extra_env = path_with_bin_dir(&codex).into_iter().collect();
            let mut p =
                spawn_agent_process(&codex, &args, SpawnOptions { cwd: Some(lab.task_dir()), stdin: AgentStdin::Bytes(Vec::new()), extra_env })
                    .unwrap();
            let mut out = String::new();
            p.child.stdout.take().unwrap().read_to_string(&mut out).unwrap();
            p.child.stderr.take().unwrap().read_to_string(&mut out).unwrap();
            p.child.wait().unwrap();
            assert!(out.contains("No prompt provided via stdin."), "{mode} resume={resume}: {args:?}\n{out}");
        }
    }
}

/// What the user of this machine has that Codex would load: their skill files and MCP servers.
fn users_own() -> (Vec<PathBuf>, Vec<String>) {
    let Some(home) = std::env::home_dir() else { return (Vec::new(), Vec::new()) };
    let codex_home = craftcrew_agents::codex::codex_home(&home, std::env::var_os("CODEX_HOME").as_deref());
    let extras = craftcrew_agents::codex::user_extras(&home, &codex_home);
    (extras.skills, extras.mcp_servers)
}

/// With the settings the adapter builds, the installed `codex` lists only its own system skills
/// and the working folder's: none of the user's and none of a plugin's. `codex debug prompt-input`
/// renders the prompt as it would be sent and sends nothing.
#[test]
fn the_installed_codex_lists_only_its_own_and_the_folders_skills() {
    let Some(codex) = on_path("codex") else {
        eprintln!("codex is not on PATH: test skipped");
        return;
    };
    let Some(home) = std::env::home_dir() else { return };
    let lab = Lab::new();
    let folder = lab.task_dir().canonicalize().unwrap();
    let probe = folder.join(".agents/skills/craftcrew-probe");
    std::fs::create_dir_all(&probe).unwrap();
    std::fs::write(probe.join("SKILL.md"), "---\nname: craftcrew-probe\ndescription: A skill CraftCrew put in the task folder.\n---\nProbe.\n")
        .unwrap();
    let mut opts = lab.opts(&[]);
    (opts.codex_user_skills, opts.codex_user_mcp_servers) = users_own();
    let (user_skills, user_servers) = (opts.codex_user_skills.len(), opts.codex_user_mcp_servers.clone());
    // The isolation settings exactly as a task gets them (the hub's own are left out: nothing is
    // to be started here).
    let built = CodexAdapter.build_command(&opts).args;
    let mut args: Vec<String> = Vec::new();
    for pair in built.windows(2) {
        let [flag, setting] = pair else { continue };
        let isolating = setting.starts_with("features.") || setting.starts_with("skills.") || setting.starts_with("mcp_servers");
        if flag == "-c" && isolating && !setting.starts_with("mcp_servers.craftcrew.") {
            args.extend([flag.clone(), setting.clone()]);
        }
    }
    assert!(args.contains(&"features.plugins=false".to_owned()), "{built:?}");
    args.extend(["debug".to_owned(), "prompt-input".to_owned()]);
    let extra_env = path_with_bin_dir(&codex).into_iter().collect();
    let mut p =
        spawn_agent_process(&codex, &args, SpawnOptions { cwd: Some(folder.clone()), stdin: AgentStdin::Bytes(Vec::new()), extra_env }).unwrap();
    let (mut out, mut err) = (String::new(), String::new());
    p.child.stdout.take().unwrap().read_to_string(&mut out).unwrap();
    p.child.stderr.take().unwrap().read_to_string(&mut err).unwrap();
    let status = p.child.wait().unwrap();
    assert!(status.success(), "{status}: {err}");

    // The skills block: `- \`r0\` = \`<folder>\`` names a root, `(file: r0/<name>/SKILL.md)` a skill.
    let text = out.replace("\\n", "\n");
    let roots: Vec<(String, PathBuf)> = text
        .lines()
        .filter_map(|l| l.trim().strip_prefix("- `"))
        .filter_map(|l| l.split_once("` = `"))
        .map(|(alias, path)| (alias.to_owned(), PathBuf::from(path.trim_end_matches('`'))))
        .collect();
    let files: Vec<PathBuf> = text
        .lines()
        .filter_map(|l| l.rsplit_once("(file: "))
        .map(|(_, f)| f.trim_end_matches(')').to_owned())
        .map(|f| match f.split_once('/').and_then(|(alias, rest)| roots.iter().find(|(a, _)| a == alias).map(|(_, root)| root.join(rest))) {
            Some(path) => path,
            None => PathBuf::from(f),
        })
        .collect();
    assert!(!files.is_empty(), "no skills block in the output ({} bytes): {err}", out.len());
    let codex_home = craftcrew_agents::codex::codex_home(&home, std::env::var_os("CODEX_HOME").as_deref());
    let system = codex_home.join("skills").join(craftcrew_agents::codex::SYSTEM_SKILLS_DIR);
    let (own, others): (Vec<&PathBuf>, Vec<&PathBuf>) = files.iter().partition(|f| f.starts_with(&system) || f.starts_with(&folder));
    eprintln!(
        "codex debug prompt-input with the isolation settings ({user_skills} user skill files and the servers {user_servers:?} turned off): {} bytes, {} skills listed, {} of them the CLI's own or the folder's",
        out.len(),
        files.len(),
        own.len()
    );
    for f in &files {
        eprintln!("  {}", f.display());
    }
    assert!(others.is_empty(), "skills that are neither Codex's own nor the folder's: {others:?}");
    assert!(files.contains(&probe.join("SKILL.md")), "the folder's own skill stays: {files:?}");
}

/// Codex waits for the hub a little longer than the hub can take (60 s otherwise): the hub's
/// `tool_timeout_sec`, for a new and a resumed session.
#[test]
fn the_deadline_for_the_hubs_answers_is_among_the_hubs_settings() {
    let lab = Lab::new();
    for resume in [false, true] {
        let mut opts = lab.opts(&[]);
        opts.mcp_hub = Some(craftcrew_agents::adapter::McpHub { craftcrew: "/usr/local/bin/craftcrew".into(), task_id: "abc123".into() });
        opts.resume_session_id = resume.then(|| "00000000-0000-7000-8000-000000000000".into());
        let args = CodexAdapter.build_command(&opts).args;
        assert!(args.windows(2).any(|w| w[0] == "-c" && w[1] == "mcp_servers.craftcrew.tool_timeout_sec=3900"), "{args:?}");
        // `[hub] job_minutes = 90`.
        opts.mcp_tool_deadline = craftcrew_agents::adapter::tool_deadline(std::time::Duration::from_secs(90 * 60));
        let args = CodexAdapter.build_command(&opts).args;
        assert!(args.windows(2).any(|w| w[0] == "-c" && w[1] == "mcp_servers.craftcrew.tool_timeout_sec=5700"), "{args:?}");
        // Without a hub there is no server to set it for.
        opts.mcp_hub = None;
        assert!(!CodexAdapter.build_command(&opts).args.iter().any(|a| a.contains("tool_timeout_sec")));
    }
}

/// The installed `codex` reads the hub's deadline from the settings the adapter builds: `codex
/// <the -c settings> mcp get craftcrew --json` shows the server as a run would have it. Nothing
/// is asked of a model.
#[test]
fn the_installed_codex_reads_the_hubs_tool_timeout() {
    let Some(codex) = on_path("codex") else {
        eprintln!("codex is not on PATH: test skipped");
        return;
    };
    let lab = Lab::new();
    let mut opts = lab.opts(&[]);
    opts.bin = None;
    opts.mcp_hub = Some(craftcrew_agents::adapter::McpHub { craftcrew: "/usr/local/bin/craftcrew".into(), task_id: "abc123".into() });
    let built = CodexAdapter.build_command(&opts).args;
    // The hub's settings as built, then the question instead of `exec`.
    let mut args: Vec<String> =
        built.windows(2).filter(|w| w[0] == "-c" && w[1].starts_with("mcp_servers.craftcrew.")).flat_map(|w| w.to_vec()).collect();
    assert_eq!(args.len(), 8, "command, args, env_vars, tool_timeout_sec: {args:?}");
    args.extend(["mcp", "get", "craftcrew", "--json"].map(str::to_owned));
    let extra_env = path_with_bin_dir(&codex).into_iter().collect();
    let mut p =
        spawn_agent_process(&codex, &args, SpawnOptions { cwd: Some(lab.task_dir()), stdin: AgentStdin::Bytes(Vec::new()), extra_env }).unwrap();
    let (mut out, mut err) = (String::new(), String::new());
    p.child.stdout.take().unwrap().read_to_string(&mut out).unwrap();
    p.child.stderr.take().unwrap().read_to_string(&mut err).unwrap();
    assert!(p.child.wait().unwrap().success(), "{out}{err}");
    let server: Value = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out}{err}"));
    assert_eq!(server["tool_timeout_sec"].as_f64(), Some(3900.0), "{server}");
    assert_eq!(server["transport"]["args"], json!(["mcp", "--task", "abc123"]));
}

/// The permission settings among `args`: every `-c` for the sandbox, the reviewer and the profile.
fn permission_settings(args: &[String]) -> Vec<String> {
    let ours = |s: &str| {
        ["sandbox_mode=", "approvals_reviewer=", "approval_policy=", "permissions.", "default_permissions="].iter().any(|k| s.starts_with(k))
    };
    args.windows(2).filter(|w| w[0] == "-c" && ours(&w[1])).flat_map(|w| w.to_vec()).collect()
}

/// A run with CraftCrew's secrets named: the folder and the file, as the daemon gives them.
fn with_secrets(lab: &Lab) -> (AgentRunOptions, PathBuf, PathBuf) {
    let home = lab.work.path().canonicalize().unwrap().join(".craftcrew");
    std::fs::create_dir_all(home.join("tokens")).unwrap();
    std::fs::write(home.join("tokens/control.token"), "SECRET-TOKEN\n").unwrap();
    std::fs::write(home.join("config.toml"), "SECRET-SETTINGS\n").unwrap();
    std::fs::write(home.join("notes.txt"), "not a secret\n").unwrap();
    let mut opts = lab.opts(&[]);
    opts.cwd = lab.task_dir().canonicalize().unwrap();
    opts.workspace_dir = opts.cwd.parent().unwrap().parent().unwrap().to_owned();
    std::fs::create_dir_all(opts.workspace_dir.join("exchange")).unwrap();
    opts.secret_dirs = vec![home.join("tokens")];
    opts.secret_files = vec![home.join("config.toml")];
    (opts, home.join("tokens"), home.join("config.toml"))
}

/// Codex's arguments carry the ban on reading the tokens and `config.toml` in the Read, Standard
/// and Auto modes, for a new and a resumed run, and for the run that makes a picture; the
/// Dangerous mode carries none.
#[test]
fn the_secrets_are_denied_in_every_mode_but_dangerous() {
    let lab = Lab::new();
    let (mut opts, tokens, config) = with_secrets(&lab);
    let deny = |path: &Path| format!("{}=\"deny\"", serde_json::to_string(&path.display().to_string()).unwrap());
    for resume in [false, true] {
        opts.resume_session_id = resume.then(|| THREAD.to_owned());
        for mode in [PermissionMode::Read, PermissionMode::Standard, PermissionMode::Auto] {
            opts.permission = mode;
            let args = CodexAdapter.build_command(&opts).args;
            let settings = permission_settings(&args);
            let profile: Vec<&String> = settings.iter().filter(|s| s.starts_with("permissions.craftcrew=")).collect();
            assert_eq!(profile.len(), 1, "{mode} resume={resume}: {args:?}");
            assert!(profile[0].contains(&deny(&tokens)) && profile[0].contains(&deny(&config)), "{mode} resume={resume}: {profile:?}");
            assert_eq!(settings.last().map(String::as_str), Some("default_permissions=\"craftcrew\""), "{mode} resume={resume}");
            assert!(!args.iter().any(|a| a == "--sandbox"), "{mode} resume={resume}: with the flag the profile would not count: {args:?}");
            let parent = if mode == PermissionMode::Read { ":read-only" } else { ":workspace" };
            assert!(profile[0].contains(&format!("extends=\"{parent}\"")), "{mode}: {profile:?}");
            // The prompt still comes on stdin, last.
            assert_eq!(args.last().map(String::as_str), Some("-"));
        }
        opts.permission = PermissionMode::Dangerous;
        let args = CodexAdapter.build_command(&opts).args;
        assert!(permission_settings(&args).is_empty() && !args.iter().any(|a| a.contains("deny") || a.contains(".craftcrew/")), "{args:?}");
        assert!(args.contains(&"--dangerously-bypass-approvals-and-sandbox".to_owned()));
    }
    // The run that makes a picture: the workspace sandbox with the same ban.
    let run = craftcrew_agents::codex::ImageRun {
        cwd: lab.task_dir(),
        prompt: "A jar".into(),
        secret_dirs: vec![tokens.clone()],
        secret_files: vec![config.clone()],
        ..Default::default()
    };
    let args = craftcrew_agents::codex::image_command(&run).args;
    let settings = permission_settings(&args);
    assert_eq!(settings.len(), 6, "{args:?}");
    assert_eq!(settings[1], "sandbox_mode=\"workspace-write\"");
    assert_eq!(settings[3], format!("permissions.craftcrew={{extends=\":workspace\",filesystem={{{},{}}}}}", deny(&tokens), deny(&config)));
    assert_eq!(settings[5], "default_permissions=\"craftcrew\"");
    assert!(!args.iter().any(|a| a == "--sandbox"), "{args:?}");
    // Without secrets named it is the command as it was.
    let plain = craftcrew_agents::codex::image_command(&craftcrew_agents::codex::ImageRun { cwd: lab.task_dir(), ..Default::default() }).args;
    assert!(plain.windows(2).any(|w| w == ["--sandbox", "workspace-write"]) && permission_settings(&plain).is_empty(), "{plain:?}");
}

/// What the installed `codex` answered to `args` with nothing on stdin: (success, stdout, stderr).
fn ask_codex(codex: &Path, args: &[String], cwd: &Path) -> (bool, String, String) {
    let extra_env = path_with_bin_dir(codex).into_iter().collect();
    let mut p =
        spawn_agent_process(codex, args, SpawnOptions { cwd: Some(cwd.to_owned()), stdin: AgentStdin::Bytes(Vec::new()), extra_env }).unwrap();
    let (mut out, mut err) = (String::new(), String::new());
    p.child.stdout.take().unwrap().read_to_string(&mut out).unwrap();
    p.child.stderr.take().unwrap().read_to_string(&mut err).unwrap();
    (p.child.wait().unwrap().success(), out, err)
}

/// The installed `codex` keeps a run with CraftCrew's settings from the tokens and `config.toml`,
/// asked two ways that send nothing to a model, with the permission settings exactly as
/// [`CodexAdapter`] builds them:
///
/// - `codex <settings> debug prompt-input` renders what the model is told: its filesystem
///   permissions list both paths as `deny` (not escalatable), whatever the mode.
/// - `codex <settings> sandbox -- <command>` runs a command in the sandbox those settings make:
///   reading a token or the settings fails, a file beside them is read, and the task's folder and
///   the exchange folder are still written in the Standard mode (not in the Read mode).
///
/// A new run in the Auto mode gets `--approve-for-me`, which neither subcommand takes: it is asked
/// with the three settings the flag stands for in Codex's source (`approvals_reviewer`,
/// `approval_policy`, `sandbox_mode`).
#[test]
fn the_installed_codex_keeps_the_secrets_out_of_reach() {
    let Some(codex) = on_path("codex") else {
        eprintln!("codex is not on PATH: test skipped");
        return;
    };
    let lab = Lab::new();
    let (mut opts, tokens, config) = with_secrets(&lab);
    let (cwd, exchange) = (opts.cwd.clone(), opts.workspace_dir.join("exchange"));
    let token = tokens.join("control.token");
    let notes = config.with_file_name("notes.txt");
    let sandboxed = |settings: &[String], command: &[&str]| {
        let mut args = settings.to_vec();
        args.extend(["sandbox".to_owned(), "--".to_owned()]);
        args.extend(command.iter().map(|a| (*a).to_owned()));
        ask_codex(&codex, &args, &cwd)
    };
    let mut seen = Vec::new();
    for (mode, resume) in [
        (PermissionMode::Read, false),
        (PermissionMode::Standard, false),
        (PermissionMode::Standard, true),
        (PermissionMode::Auto, false),
        (PermissionMode::Auto, true),
    ] {
        opts.permission = mode;
        opts.resume_session_id = resume.then(|| THREAD.to_owned());
        let built = CodexAdapter.build_command(&opts).args;
        let mut settings = permission_settings(&built);
        if built.iter().any(|a| a == "--approve-for-me") {
            let flag = ["approvals_reviewer=\"auto_review\"", "approval_policy=\"on-request\"", "sandbox_mode=\"workspace-write\""];
            settings = [flag.iter().flat_map(|s| ["-c".to_owned(), (*s).to_owned()]).collect(), settings].concat();
        }
        let what = format!("{mode} resume={resume}");

        // What the model is told.
        let (ok, out, err) = ask_codex(&codex, &[settings.clone(), vec!["debug".into(), "prompt-input".into()]].concat(), &cwd);
        assert!(ok, "{what}: {err}");
        let text = out.replace("\\\"", "\"");
        let entry = |access: &str, path: &Path| format!("<entry access=\"{access}\"><path>{}</path></entry>", path.display());
        for secret in [&tokens, &config] {
            let denied = format!("<entry access=\"deny\" escalatable=\"false\"><path>{}</path></entry>", secret.display());
            assert!(text.contains(&denied), "{what}: {} is not denied in {}", secret.display(), filesystem_of(&text));
        }
        let writes = mode != PermissionMode::Read;
        assert_eq!(text.contains(&entry("write", &cwd)), writes, "{what}: {}", filesystem_of(&text));
        assert_eq!(text.contains(&entry("write", &exchange)), writes, "{what}: {}", filesystem_of(&text));

        // What commands in that sandbox can do (the Auto mode's sandbox is the Standard mode's;
        // a resumed run's settings are a new one's).
        if resume || mode == PermissionMode::Auto {
            seen.push(what);
            continue;
        }
        let made = [cwd.join("made.txt"), exchange.join("made.txt")];
        let script = format!(
            "cat '{token}' && echo READ-TOKEN; cat '{config}' && echo READ-SETTINGS; ls '{tokens}' && echo LISTED; cat '{notes}'; \
             touch '{}' && echo WROTE-TASK; touch '{}' && echo WROTE-EXCHANGE; true",
            made[0].display(),
            made[1].display(),
            token = token.display(),
            config = config.display(),
            tokens = tokens.display(),
            notes = notes.display(),
        );
        let (ok, out, err) = sandboxed(&settings, &["/bin/sh", "-c", &script]);
        assert!(ok, "{what}: {out}{err}");
        assert!(!out.contains("SECRET") && !out.contains("READ-") && !out.contains("LISTED") && !out.contains("control.token"), "{what}: {out}{err}");
        assert_eq!(err.matches("Operation not permitted").count(), if writes { 3 } else { 5 }, "{what}: {err}");
        assert!(out.contains("not a secret"), "{what}: a file beside the secrets is read: {out}{err}");
        assert_eq!((out.contains("WROTE-TASK"), out.contains("WROTE-EXCHANGE")), (writes, writes), "{what}: {out}{err}");
        assert_eq!(made.iter().filter(|f| f.exists()).count(), if writes { 2 } else { 0 }, "{what}");
        for file in &made {
            let _ = std::fs::remove_file(file);
        }
        seen.push(what);
    }
    // Without the profile the same sandbox reads the token: the ban is the profile's doing.
    let (ok, out, _) = sandboxed(&["-c".to_owned(), "sandbox_mode=\"workspace-write\"".to_owned()], &["/bin/cat", token.to_str().unwrap()]);
    assert!(ok && out.contains("SECRET-TOKEN"), "{out}");
    eprintln!("the installed codex denies the tokens and config.toml to the model and to its sandbox: {}", seen.join("; "));
}

/// The `<filesystem>` part of a rendered prompt input, for a failure's message.
fn filesystem_of(text: &str) -> &str {
    let from = text.find("<filesystem>").unwrap_or(0);
    let to = text.find("</filesystem>").map_or(text.len().min(from + 2000), |i| i + "</filesystem>".len());
    text.get(from..to).unwrap_or("")
}
