//! "Both" end to end: Claude and Codex on the same task at once, each in a headless session of
//! the app's official CLI (`fake-craft` installed as `<app>-cli`), on its own copy of the input;
//! the recipe `better-of-two` and `craftcrew recipe pick`.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::path::Path;
use std::time::Duration;

use common::{Sandbox, sandbox_with_apps};
use craftcrew_core::db::Db;
use craftcrew_core::repo::{Task, TaskFilter, list_tasks};
use craftcrew_ipc::Client;
use craftcrew_proto::ipc::{RecipeRunInfo, RecipeRunSummary};
use craftcrew_proto::{AgentKind, CraftApp, RecipeStepState, TaskKind, TaskState};
use craftcrew_testkit::{fake_craft_bin, make_fake_app_bundle};
use serde_json::{Value, json};

/// What each fake agent does through the hub: open its copy of the input, export the result,
/// take a screenshot.
const CALLS: &str = r#"[
  {"tool": "vectorcraft__open_file", "arguments": {"path": "$TASK_DIR/logo.svg"}},
  {"tool": "app_execute", "arguments": {"app": "$APP", "command": "document.export", "params": {"path": "$TASK_DIR/result.svg", "format": "svg"}}},
  {"tool": "app_screenshot", "arguments": {"app": "$APP"}}
]"#;

/// VectorCraft installed, with (or without) its CLI, the daemon started with the fake agents'
/// calls; a `logo.svg` to work on.
fn setup(with_cli: bool) -> (Sandbox, Client, std::path::PathBuf) {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    if with_cli {
        let bin = s.home().join("bin/vectorcraft/0.9.0");
        std::fs::create_dir_all(&bin).unwrap();
        std::os::unix::fs::symlink(fake_craft_bin().unwrap(), bin.join("vectorcraft-cli")).unwrap();
    }
    s.craftcrew(&["daemon", "--stop"]);
    let args = s.tmp.path().join("args.jsonl").display().to_string();
    let out = s.command(&["daemon"]).env("FAKE_MCP_CALLS", CALLS).env("FAKE_DELAY_MS", "150").env("FAKE_ARGS_OUT", &args).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let c = Client::connect(&s.socket()).unwrap().with_timeout(Duration::from_secs(60));
    let logo = s.tmp.path().join("logo.svg");
    std::fs::write(&logo, "<svg>original</svg>").unwrap();
    (s, c, logo)
}

fn tasks(s: &Sandbox) -> Vec<Task> {
    let db = Db::open(s.home().join("craftcrew.db")).unwrap();
    let mut all = db.with(|c| list_tasks(c, &TaskFilter::default())).unwrap();
    all.reverse();
    all
}

fn task_dir(s: &Sandbox, id: &str) -> std::path::PathBuf {
    s.workspace().join("tasks").join(id)
}

/// What the fake apps' logs say: headless sessions' calls, and requests to windows.
fn log(s: &Sandbox) -> (Vec<Value>, Vec<Value>) {
    s.app_requests().into_iter().partition(|e| e.get("headless").is_some())
}

#[test]
fn both_agents_each_in_a_headless_session() {
    let (s, _c, logo) = setup(true);
    let out = s.ok(&["run", "Simplify the logo.", "--apps", "vectorcraft", "--agent", "both", "--input", logo.to_str().unwrap()]);
    assert!(out.contains("vectorcraft·claude") && out.contains("vectorcraft·codex"), "{out}");
    let all = tasks(&s);
    assert_eq!(all.len(), 2, "{all:?}");
    assert_eq!(all.iter().map(|t| t.agent).collect::<Vec<_>>(), [Some(AgentKind::Claude), Some(AgentKind::Codex)]);
    assert!(all.iter().all(|t| t.headless && t.state == TaskState::Done && t.kind == TaskKind::Agent), "{all:?}");
    // At once, in the same app: no window to share.
    let (a, b) = (&all[0], &all[1]);
    assert!(a.started_at.unwrap() < b.finished_at.unwrap() && b.started_at.unwrap() < a.finished_at.unwrap(), "{all:?}");
    for t in &all {
        let dir = task_dir(&s, &t.id);
        // Its own copy, its own result and screenshot.
        assert_eq!(std::fs::read_to_string(dir.join("logo.svg")).unwrap(), "<svg>original</svg>");
        assert!(dir.join("result.svg").is_file(), "{}", dir.display());
        assert!(std::fs::read(dir.join("screenshots/01-vectorcraft.png")).unwrap().starts_with(b"\x89PNG"));
    }
    assert_eq!(std::fs::read_to_string(&logo).unwrap(), "<svg>original</svg>", "the original is not touched");
    // The headless sessions did it; the app's window was never asked for anything.
    let (headless, window) = log(&s);
    assert!(window.is_empty(), "{window:?}");
    let opened: Vec<String> =
        headless.iter().filter(|e| e["tool"] == "open_file").map(|e| e["arguments"]["path"].as_str().unwrap().to_owned()).collect();
    assert_eq!(opened.len(), 2);
    for t in &all {
        assert!(opened.contains(&task_dir(&s, &t.id).join("logo.svg").display().to_string()), "{opened:?}");
    }
    assert!(headless.iter().any(|e| e["tool"] == "command_run" && e["arguments"]["id"] == "document.export"), "{headless:?}");
    // The agents were told they work headless, on copies.
    let prompts = std::fs::read_to_string(s.tmp.path().join("args.jsonl")).unwrap();
    assert!(
        prompts.contains("Headless session")
            || all
                .iter()
                .all(|t| std::fs::read_to_string(s.home().join(format!("prompts/{}.system.md", t.id))).unwrap().contains("## Headless session"))
    );
}

#[test]
fn both_needs_the_apps_cli() {
    let (s, _c, logo) = setup(false);
    let out = s.craftcrew(&["run", "x", "--apps", "vectorcraft", "--agent", "both", "--input", logo.to_str().unwrap()]);
    assert!(!out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stderr)
            .contains("error: \"Both\" and headless sessions need vectorcraft-cli: `craftcrew install-cli vectorcraft`"),
        "{out:?}"
    );
    assert!(tasks(&s).is_empty());
    let out = s.craftcrew(&["transfer", "vectorcraft", "photocraft", "--format", "png", "--as", "open", "--agent", "both"]);
    assert!(String::from_utf8_lossy(&out.stderr).contains("one agent does a transfer: --agent claude, codex or gemini"), "{out:?}");
}

#[test]
fn better_of_two_and_the_pick() {
    let (s, c, logo) = setup(true);
    let input = format!("input={}", logo.display());
    let dry = s.ok(&["recipe", "run", "better-of-two", "--var", &input, "--var", "task=Simplify the logo.", "--dry-run"]);
    assert!(dry.contains("1. a · agent") && dry.contains("2. b · agent") && dry.contains("3. judge · agent (after: a, b)"), "{dry}");
    assert!(dry.contains("agent: claude") && dry.contains("agent: codex"), "{dry}");
    assert!(dry.contains("3. judge · agent (after: a, b)\n   apps: VectorCraft\n   mode: Read only (recipe step)"), "the judge only reads: {dry}");

    let out = s.ok(&["recipe", "run", "better-of-two", "--var", &input, "--var", "task=Simplify the logo."]);
    assert!(out.contains("[judge] done") && out.contains("Recipe \"Better of two\" is done ("), "{out}");
    let runs: Vec<RecipeRunSummary> = c.call("recipes.runs", &json!({"limit": 1})).unwrap();
    let id = runs[0].id.clone();
    let info: RecipeRunInfo = c.call("recipes.get", &json!({"id": id})).unwrap();
    let step = |name: &str| info.steps.iter().find(|s| s.id == name).unwrap().clone();
    let (a, b, judge) = (step("a"), step("b"), step("judge"));
    assert!([&a, &b, &judge].iter().all(|s| s.state == RecipeStepState::Done), "{:?}", info.steps);
    // a and b at once; the judge after both.
    assert!(a.started_at < b.finished_at && b.started_at < a.finished_at, "{:?} {:?}", a, b);
    assert!(judge.started_at >= a.finished_at && judge.started_at >= b.finished_at);
    let all = tasks(&s);
    let task = |id: &str| all.iter().find(|t| t.id == id).unwrap();
    assert_eq!(task(&a.tasks[0]).agent, Some(AgentKind::Claude));
    assert_eq!(task(&b.tasks[0]).agent, Some(AgentKind::Codex));
    assert!(task(&judge.tasks[0]).headless && task(&judge.tasks[0]).permission == craftcrew_proto::PermissionMode::Read);
    // The judge was given both results.
    let b_result = task_dir(&s, &b.tasks[0]).join("result.svg");
    let prompts = std::fs::read_to_string(s.tmp.path().join("args.jsonl")).unwrap();
    let judge_prompt = prompts
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .find(|l| l["stdin"].as_str().unwrap_or_default().contains("Compare the two solutions"))
        .unwrap();
    assert!(judge_prompt["stdin"].as_str().unwrap().contains(&b_result.display().to_string()), "{judge_prompt}");

    // The pick: b's result opened as a new document in VectorCraft's window.
    let out = s.ok(&["recipe", "pick", &id, "b"]);
    assert!(out.contains("picked step `b`: opening its result in VectorCraft") && out.contains("done"), "{out}");
    let (_, window) = log(&s);
    let opened: Vec<&str> = window
        .iter()
        .filter(|e| e["request"]["method"] == "engine.execute" && e["request"]["params"]["command"] == "document.open")
        .filter_map(|e| e["request"]["params"]["params"]["path"].as_str())
        .collect();
    assert_eq!(opened.len(), 1, "{window:?}");
    assert!(Path::new(opened[0]).starts_with(s.workspace().join("exchange")), "a copy in exchange: {opened:?}");
    assert_eq!(std::fs::read_to_string(opened[0]).unwrap(), std::fs::read_to_string(&b_result).unwrap());
    let wrong = s.craftcrew(&["recipe", "pick", &id, "c"]);
    assert!(String::from_utf8_lossy(&wrong.stderr).contains("has no step `c` (steps: a, b, judge)"), "{wrong:?}");
}

#[test]
fn headless_tasks_get_copies_of_the_material() {
    let (s, _c, logo) = setup(true);
    let material = s.tmp.path().join("Concert");
    std::fs::create_dir_all(material.join("raw")).unwrap();
    std::fs::write(material.join("brief.txt"), "Sarajevo Jazz").unwrap();
    std::fs::write(material.join("raw/stage.jpg"), "jpg").unwrap();
    s.ok(&[
        "run",
        "Simplify the logo.",
        "--apps",
        "vectorcraft",
        "--agent",
        "both",
        "--input",
        logo.to_str().unwrap(),
        "--folder",
        material.to_str().unwrap(),
    ]);
    let all = tasks(&s);
    assert_eq!(all.len(), 2);
    for t in &all {
        // The apps of a headless session see only the task folder: the material is copied in.
        let copy = task_dir(&s, &t.id).join("material/Concert");
        assert_eq!(std::fs::read_to_string(copy.join("brief.txt")).unwrap(), "Sarajevo Jazz");
        assert_eq!(std::fs::read_to_string(copy.join("raw/stage.jpg")).unwrap(), "jpg");
        let system = std::fs::read_to_string(s.home().join(format!("prompts/{}.system.md", t.id))).unwrap();
        assert!(system.contains(&format!("### `{}`", copy.display())) && system.contains("- `raw/stage.jpg`"), "{system}");
    }
    assert!(material.join("brief.txt").is_file(), "the original stays");
}

/// The arguments of each agent run the fake agents logged, by agent, newest last.
fn runs_of(s: &Sandbox, agent: &str) -> Vec<Vec<String>> {
    s.agent_calls()
        .iter()
        .filter(|c| c["agent"] == agent)
        .map(|c| c["args"].as_array().unwrap().iter().map(|a| a.as_str().unwrap().to_owned()).collect::<Vec<_>>())
        .filter(|args| args.iter().any(|a| a == "-p" || a == "exec"))
        .collect()
}

fn value_after(args: &[String], flag: &str) -> Vec<String> {
    args.windows(2).filter(|w| w[0] == flag).map(|w| w[1].clone()).collect()
}

#[test]
fn both_agents_each_get_their_own_model_and_effort() {
    let (s, _c, logo) = setup(true);
    let input = logo.to_str().unwrap();
    // One model for both is refused, with what to do.
    let out = s.craftcrew(&["run", "x", "--apps", "vectorcraft", "--agent", "both", "--model", "opus", "--input", input]);
    assert!(!out.status.success());
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(said.contains("with --agent both, give each agent its own: --model claude=… --model codex=…"), "{said}");
    let out = s.craftcrew(&["run", "x", "--apps", "vectorcraft", "--agent", "both", "--effort", "high", "--input", input]);
    assert!(String::from_utf8_lossy(&out.stderr).contains("--effort claude=…"), "{out:?}");
    assert!(tasks(&s).is_empty(), "nothing queued");

    // Each its own.
    s.ok(&["agents", "models"]);
    s.ok(&[
        "run",
        "Simplify the logo.",
        "--apps",
        "vectorcraft",
        "--agent",
        "both",
        "--input",
        input,
        "--model",
        "claude=opus",
        "--model",
        "codex=gpt-6-sol",
        "--effort",
        "codex=high",
    ]);
    let claude = runs_of(&s, "claude");
    let codex = runs_of(&s, "codex");
    assert_eq!((value_after(&claude[0], "--model"), value_after(&claude[0], "--effort")), (vec!["opus".to_owned()], vec![]));
    assert_eq!(value_after(&codex[0], "-m"), ["gpt-6-sol"]);
    assert!(value_after(&codex[0], "-c").contains(&"model_reasoning_effort=\"high\"".to_owned()), "{:?}", codex[0]);
    let all = tasks(&s);
    assert_eq!(
        all.iter().map(|t| (t.model.as_deref(), t.effort.as_deref())).collect::<Vec<_>>(),
        [(Some("opus"), None), (Some("gpt-6-sol"), Some("high"))]
    );

    // Nothing chosen: each agent its own [agents.<agent>].
    s.ok(&["config", "set", "agents.claude.model", "sonnet"]);
    s.ok(&["config", "set", "agents.codex.effort", "xhigh"]);
    s.ok(&["run", "Again.", "--apps", "vectorcraft", "--agent", "both", "--input", input]);
    let (claude, codex) = (runs_of(&s, "claude"), runs_of(&s, "codex"));
    let (claude, codex) = (claude.last().unwrap(), codex.last().unwrap());
    assert_eq!((value_after(claude, "--model"), value_after(claude, "--effort")), (vec!["sonnet".to_owned()], vec![]));
    assert!(value_after(codex, "-m").is_empty() && value_after(codex, "-c").contains(&"model_reasoning_effort=\"xhigh\"".to_owned()), "{codex:?}");

    // An effort the model does not take is refused before anything starts, with the ones it does.
    let before = tasks(&s).len();
    let out = s.craftcrew(&[
        "run",
        "x",
        "--apps",
        "vectorcraft",
        "--agent",
        "both",
        "--input",
        input,
        "--model",
        "codex=gpt-5.6-luna",
        "--effort",
        "codex=ultra",
    ]);
    assert!(!out.status.success());
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(said.contains("gpt-5.6-luna does not support effort ultra; choose one of: low, medium, high, xhigh, max"), "{said}");
    assert_eq!(tasks(&s).len(), before);
}
