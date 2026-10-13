//! `craftcrew tasks`, `show`, `attach`, `continue`, `cancel`, `open` against the daemon running
//! `fake-agent` tasks in fake apps.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::Output;
use std::time::{Duration, Instant};

use common::{Sandbox, sandbox_with_apps};
use craftcrew_core::db::Db;
use craftcrew_core::repo::{Task, TaskFilter, list_tasks};
use craftcrew_proto::{CraftApp, TaskState};
use craftcrew_testkit::make_fake_app_bundle;
use serde_json::{Value, json};

fn lab(env: impl Fn(&Sandbox) -> Vec<(&'static str, String)>) -> Sandbox {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    make_fake_app_bundle(&dir, CraftApp::PhotoCraft, "0.7.0").unwrap();
    s.craftcrew(&["daemon", "--stop"]);
    let vars = env(&s);
    assert!(s.command(&["daemon"]).envs(vars.iter().map(|(k, v)| (*k, v.as_str()))).output().unwrap().status.success());
    s
}

fn text(out: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr))
}

fn tasks(s: &Sandbox) -> Vec<Task> {
    let mut all = Db::open(s.home().join("craftcrew.db")).unwrap().with(|c| list_tasks(c, &TaskFilter::default())).unwrap();
    all.reverse();
    all
}

fn wait(s: &Sandbox, id: &str, state: TaskState) -> Task {
    let started = Instant::now();
    loop {
        if let Some(t) = tasks(s).into_iter().find(|t| t.id == id && t.state == state) {
            return t;
        }
        assert!(started.elapsed() < Duration::from_secs(30), "{id} not {state}: {:?}", tasks(s).iter().map(|t| (&t.id, t.state)).collect::<Vec<_>>());
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn args_out(s: &Sandbox) -> (&'static str, String) {
    ("FAKE_ARGS_OUT", s.tmp.path().join("args.jsonl").display().to_string())
}

fn runs(s: &Sandbox) -> Vec<Value> {
    std::fs::read_to_string(s.tmp.path().join("args.jsonl")).unwrap_or_default().lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}

fn after(argv: &Value, flag: &str) -> Option<String> {
    let argv = argv.as_array()?;
    let i = argv.iter().position(|a| a == flag)?;
    argv.get(i + 1)?.as_str().map(str::to_owned)
}

fn same_dir(a: &str, b: &Path) -> bool {
    Path::new(a).canonicalize().unwrap() == b.canonicalize().unwrap()
}

#[test]
fn tasks_show_and_attach() {
    let s = lab(|_| vec![("FAKE_DELAY_MS", "300".into())]);
    let out = s.ok(&["run", "Draw a logo", "--apps", "vectorcraft,photocraft", "--mode", "per_app", "--agent", "claude", "--detach"]);
    let batch = out.split_whitespace().nth(1).unwrap().trim_end_matches(':').to_owned();
    assert!(batch.starts_with('r'), "{out}");

    // Attach to the batch by a prefix of its id: both tasks live, then the table.
    let attached = s.craftcrew(&["attach", &batch[..batch.len() - 2]]);
    let shown = text(&attached);
    assert!(attached.status.success(), "{shown}");
    assert!(shown.contains("[vectorcraft·claude]") && shown.contains("[photocraft·claude]"), "{shown}");
    assert!(shown.lines().any(|l| l.starts_with("app ")), "{shown}");

    let all = tasks(&s);
    assert_eq!(all.len(), 2);
    let listed = s.ok(&["tasks"]);
    assert!(listed.lines().next().unwrap().starts_with("id"), "{listed}");
    assert_eq!(listed.lines().count(), 3, "{listed}");
    assert_eq!(s.ok(&["tasks", "--app", "photocraft"]).lines().count(), 2);
    assert_eq!(s.ok(&["tasks", "--state", "done"]).lines().count(), 3);
    assert_eq!(s.ok(&["tasks", "--state", "running"]), "No tasks.\n");
    let as_json: Vec<Value> = serde_json::from_str(&s.ok(&["tasks", "--json"])).unwrap();
    assert_eq!(as_json.len(), 2);

    // Show by a prefix of the id, with a file the agent left in the folder.
    let vc = &all[0];
    let folder = s.workspace().join("tasks").join(&vc.id);
    std::fs::write(folder.join("logo.svg"), "<svg/>").unwrap();
    std::fs::write(folder.join("screenshots/01-vectorcraft.png"), "png").unwrap();
    let shown = s.ok(&["show", &vc.id[..4]]);
    for part in [
        format!("Task {} — done", vc.id),
        "prompt:       Draw a logo".into(),
        "apps:         VectorCraft".into(),
        "agent:        claude".into(),
        "mode:         Standard (standard) — global default".into(),
        format!("folder:       {}", folder.display()),
        "screenshots (1):".into(),
        format!("{}", folder.join("screenshots/01-vectorcraft.png").display()),
        format!("{}", folder.join("logo.svg").display()),
        "Final text:".into(),
        format!("Continue the same session: `craftcrew continue {} \"…\"`", vc.id),
    ] {
        assert!(shown.contains(&part), "{part}\n---\n{shown}");
    }
    let info: Value = serde_json::from_str(&s.ok(&["show", &vc.id, "--json"])).unwrap();
    assert_eq!(info["state"], "done");

    // Attach to a finished task: its table right away.
    let again = s.ok(&["attach", &vc.id]);
    assert!(again.contains("done"), "{again}");

    let missing = s.craftcrew(&["show", "zzzz"]);
    assert!(!missing.status.success() && text(&missing).contains("zzzz"), "{}", text(&missing));
}

#[test]
fn continue_resumes_the_same_session_in_the_same_folder() {
    let s = lab(|s| vec![args_out(s)]);
    s.ok(&["run", "Draw a logo", "--apps", "vectorcraft", "--agent", "claude"]);
    s.ok(&["run", "Boost the contrast", "--apps", "photocraft", "--agent", "codex"]);
    let (claude, codex) = (tasks(&s)[0].clone(), tasks(&s)[1].clone());
    let claude_dir = s.workspace().join("tasks").join(&claude.id);
    let codex_dir = s.workspace().join("tasks").join(&codex.id);

    let out = s.craftcrew(&["continue", &claude.id[..4], "Add a shadow"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(text(&out).contains("[vectorcraft·claude] OK"), "{}", text(&out));
    let out = s.craftcrew(&["continue", &codex.id, "A bit more"]);
    assert!(out.status.success(), "{}", text(&out));

    let runs = runs(&s);
    assert_eq!(runs.len(), 4);
    // Claude: --resume <session>, the new prompt, the same folder; no system prompt again.
    let c = &runs[2];
    assert_eq!(after(&c["argv"], "--resume").as_deref(), claude.session_id.as_deref());
    assert_eq!(c["stdin"], "Add a shadow");
    assert!(same_dir(c["cwd"].as_str().unwrap(), &claude_dir));
    assert!(!c["argv"].as_array().unwrap().contains(&json!("--append-system-prompt-file")));
    // Codex: exec resume <thread>, the new prompt alone, the same folder.
    let x = &runs[3];
    let argv: Vec<&str> = x["argv"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    let resume = argv.iter().position(|a| *a == "resume").unwrap();
    assert_eq!((argv[resume - 1], argv[resume + 1]), ("exec", codex.session_id.as_deref().unwrap()));
    assert_eq!(x["stdin"], "A bit more");
    assert!(same_dir(x["cwd"].as_str().unwrap(), &codex_dir));

    let all = tasks(&s);
    assert_eq!(all.len(), 4);
    assert_eq!(all[2].parent_task_id.as_deref(), Some(claude.id.as_str()));
    assert_eq!(all[2].workdir.as_deref(), Some(claude_dir.as_path()));
    assert!(s.ok(&["show", &claude.id]).contains(&format!("continued by: {} (done)", all[2].id)));
    assert!(s.ok(&["show", &all[2].id]).contains(&format!("continues:    task {}", claude.id)));
}

#[test]
fn continue_needs_a_finished_task_with_a_session() {
    let s = lab(|_| vec![("FAKE_DELAY_MS", "3000".into())]);
    s.ok(&["run", "Long", "--apps", "vectorcraft", "--agent", "claude", "--detach"]);
    let id = tasks(&s)[0].id.clone();
    wait(&s, &id, TaskState::Running);
    let out = s.craftcrew(&["continue", &id, "x"]);
    assert!(text(&out).contains("is still running (running); wait for it or cancel it"), "{}", text(&out));
    s.ok(&["cancel", "--all"]);
}

#[test]
fn cancel_and_open() {
    let s = lab(|_| vec![("FAKE_DELAY_MS", "3000".into())]);
    s.ok(&["run", "Long", "--apps", "vectorcraft", "--agent", "claude", "--detach"]);
    s.ok(&["run", "Waits", "--apps", "vectorcraft", "--agent", "codex", "--detach"]);
    let (first, second) = (tasks(&s)[0].id.clone(), tasks(&s)[1].id.clone());
    wait(&s, &first, TaskState::Running);
    // The folder is made once the task's apps are up.
    let folder = s.workspace().join("tasks").join(&first);
    let started = Instant::now();
    while !folder.is_dir() {
        assert!(started.elapsed() < Duration::from_secs(20));
        std::thread::sleep(Duration::from_millis(50));
    }

    // Open: the folder of the running task; the waiting one has none yet.
    let log = s.tmp.path().join("open.log");
    let tool = s.tmp.path().join("open");
    std::fs::write(&tool, format!("#!/bin/sh\necho \"$@\" >> '{}'\n", log.display())).unwrap();
    std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o755)).unwrap();
    let out = s.command(&["open", &first[..4]]).env("CRAFTCREW_OPEN", &tool).output().unwrap();
    assert!(out.status.success(), "{}", text(&out));
    let opened = PathBuf::from(std::fs::read_to_string(&log).unwrap().trim());
    assert_eq!(opened, s.workspace().join("tasks").join(&first));
    let out = s.command(&["open", &second]).env("CRAFTCREW_OPEN", &tool).output().unwrap();
    assert!(!out.status.success() && text(&out).contains("does not exist yet: task"), "{}", text(&out));

    // Cancel one by a prefix, then all.
    let out = s.ok(&["cancel", &first[..4]]);
    assert!(out.contains(&first), "{out}");
    wait(&s, &first, TaskState::Cancelled);
    wait(&s, &second, TaskState::Running);
    let out = s.ok(&["cancel", "--all"]);
    assert!(out.contains(&second), "{out}");
    wait(&s, &second, TaskState::Cancelled);
    assert_eq!(s.ok(&["cancel", "--all"]), "No task is running or waiting.\n");
    let done = s.craftcrew(&["cancel", &first]);
    assert!(text(&done).contains("has already ended (cancelled)"), "{}", text(&done));
}

#[test]
fn the_events_of_a_task_in_order_and_after_one() {
    let s = lab(|_| vec![]);
    s.ok(&["run", "Draw a logo", "--apps", "vectorcraft", "--agent", "claude"]);
    let id = tasks(&s)[0].id.clone();
    let client = craftcrew_ipc::Client::connect(&s.socket()).unwrap();
    let all: Vec<craftcrew_proto::ipc::TaskEvent> = client.call("tasks.events", &json!({"id": &id[..4]})).unwrap();
    assert!(all.len() > 2, "{all:?}");
    assert!(all.windows(2).all(|w| w[0].id < w[1].id));
    assert!(matches!(all.first().map(|e| &e.event), Some(craftcrew_proto::AgentEvent::SessionStarted { .. })), "{all:?}");
    assert!(matches!(all.last().map(|e| &e.event), Some(craftcrew_proto::AgentEvent::Done { ok: true, .. })), "{all:?}");
    let rest: Vec<craftcrew_proto::ipc::TaskEvent> = client.call("tasks.events", &json!({"id": id, "after": all[0].id, "limit": 1})).unwrap();
    assert_eq!(rest, all[1..2]);
    assert!(client.request("tasks.events", json!({"id": "zzzz"})).is_err());
}

#[test]
fn history_with_filters_pages_usage_and_todays_numbers() {
    let s = lab(|_| vec![]);
    s.ok(&["run", "Draw a logo", "--apps", "vectorcraft", "--agent", "claude"]);
    s.ok(&["run", "Boost the contrast", "--apps", "photocraft", "--agent", "codex", "--dangerously-skip-permissions"]);
    s.ok(&["run", "Draw a poster", "--apps", "vectorcraft", "--agent", "codex"]);
    let client = craftcrew_ipc::Client::connect(&s.socket()).unwrap();
    let page = |params: Value| -> craftcrew_proto::ipc::HistoryPage { client.call("tasks.history", &params).unwrap() };
    let titles = |p: &craftcrew_proto::ipc::HistoryPage| p.tasks.iter().map(|t| t.summary.title.clone()).collect::<Vec<_>>();

    let all = page(json!({}));
    assert_eq!(all.total, 3);
    assert_eq!(titles(&page(json!({"app": "vectorcraft"}))), ["Draw a poster", "Draw a logo"]);
    assert_eq!(titles(&page(json!({"agent": "codex", "permission": "dangerous"}))), ["Boost the contrast"]);
    assert_eq!(titles(&page(json!({"query": "DRAW A", "state": "done"}))).len(), 2);
    let today = page(json!({"from": "2000-01-01", "to": "2999-12-31"}));
    assert_eq!(today.total, 3);
    assert_eq!(page(json!({"to": "2000-01-01"})).total, 0);
    assert_eq!(page(json!({"days": 1})).total, 3, "today");
    let when = &all.tasks[0].when;
    assert!(when.len() == 12 && when.as_bytes()[2] == b'.' && when.as_bytes()[9] == b':', "{when}");
    assert!(
        client.request("tasks.history", json!({"from": "yesterday"})).unwrap_err().to_string().contains("\"yesterday\" is not a date (YYYY-MM-DD)")
    );
    // Pages.
    let second = page(json!({"limit": 2, "offset": 2}));
    assert_eq!((second.total, second.offset, titles(&second)), (3, 2, vec!["Draw a logo".to_owned()]));
    // What the CLI reported: tokens and turns, never money.
    let claude = all.tasks.iter().find(|t| t.summary.title == "Draw a logo").unwrap();
    let usage = claude.usage.clone().unwrap();
    assert!(usage.input_tokens.is_some() && usage.output_tokens.is_some(), "{usage:?}");
    let raw = client.request("tasks.history", json!({})).unwrap().to_string();
    assert!(!raw.contains("cost") && !raw.contains("usd"), "{raw}");

    // Today's numbers.
    let stats: craftcrew_proto::ipc::TaskStats = client.call("tasks.stats", &json!({})).unwrap();
    assert_eq!((stats.total, stats.done, stats.failed, stats.limit_hits), (3, 3, 0, 0));
    assert_eq!(stats.by_agent, [(craftcrew_proto::AgentKind::Codex, 2), (craftcrew_proto::AgentKind::Claude, 1)]);
    assert_eq!(stats.by_app, [(CraftApp::VectorCraft, 2), (CraftApp::PhotoCraft, 1)]);
    assert_eq!(stats.success_percent(), Some(100));
}
