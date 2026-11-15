//! The task queue end to end: the daemon runs `fake-agent` tasks in fake apps.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use common::{BIN, Sandbox, sandbox_with_apps};
use craftcrew_core::db::Db;
use craftcrew_core::repo::{NewTask, insert_task, list_events, set_task_session, set_task_state};
use craftcrew_ipc::Client;
use craftcrew_proto::ipc::{TaskInfo, TaskSummary};
use craftcrew_proto::{AgentKind, CraftApp, PermissionMode, TaskKind, TaskState};
use craftcrew_testkit::{agent_fixture, make_fake_app_bundle};
use serde_json::{Value, json};

/// Start the daemon anew with `env` (for the fake agents) and connect to it.
fn restart_daemon(s: &Sandbox, env: &[(&str, String)]) -> Client {
    s.craftcrew(&["daemon", "--stop"]);
    let out = s.command(&["daemon"]).envs(env.iter().map(|(k, v)| (*k, v.as_str()))).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    Client::connect(&s.socket()).unwrap().with_timeout(Duration::from_secs(60))
}

fn enqueue(c: &Client, spec: Value) -> Vec<TaskSummary> {
    c.call::<_, craftcrew_proto::ipc::Enqueued>("tasks.enqueue", &spec).unwrap().tasks
}

fn get(c: &Client, id: &str) -> TaskInfo {
    c.call("tasks.get", &json!({"id": id})).unwrap()
}

fn wait_state(c: &Client, id: &str, states: &[TaskState], secs: u64) -> TaskInfo {
    let started = Instant::now();
    loop {
        let t = get(c, id);
        if states.contains(&t.summary.state) {
            return t;
        }
        assert!(started.elapsed() < Duration::from_secs(secs), "{id}: {:?}, expected {states:?} ({:?})", t.summary.state, t.error);
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn runs(s: &Sandbox) -> Vec<Value> {
    let log = std::fs::read_to_string(s.tmp.path().join("args.jsonl")).unwrap_or_default();
    log.lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}

fn args_out(s: &Sandbox) -> (&'static str, String) {
    ("FAKE_ARGS_OUT", s.tmp.path().join("args.jsonl").display().to_string())
}

fn after(argv: &Value, flag: &str) -> Option<String> {
    let argv = argv.as_array()?;
    let i = argv.iter().position(|a| a == flag)?;
    argv.get(i + 1)?.as_str().map(str::to_owned)
}

#[test]
fn limits_global_per_app_and_per_agent() {
    let (s, dir, _) = sandbox_with_apps();
    for app in [CraftApp::VectorCraft, CraftApp::PhotoCraft, CraftApp::LightCraft] {
        make_fake_app_bundle(&dir, app, "0.9.0").unwrap();
    }
    s.ok(&["config", "set", "concurrency.claude", "1"]);
    let c = restart_daemon(&s, &[("FAKE_DELAY_MS", "250".into())]);

    let both = enqueue(&c, json!({"mode": "per_app", "apps": ["vectorcraft", "photocraft"], "agent": "claude", "prompt": "Draw a logo"}));
    let vc_codex = enqueue(&c, json!({"mode": "single", "apps": ["vectorcraft"], "agent": "codex", "prompt": "Export a PNG"}));
    let lc_codex = enqueue(&c, json!({"mode": "single", "apps": ["lightcraft"], "agent": "codex", "prompt": "Review the photos"}));
    let (t1, t2, t3, t4) = (&both[0].id, &both[1].id, &vc_codex[0].id, &lc_codex[0].id);
    assert_eq!(both.len(), 2);

    // While the first Claude task runs in VectorCraft, the second Claude task and the Codex task
    // for VectorCraft wait; Codex in LightCraft goes on.
    wait_state(&c, t1, &[TaskState::Running], 20);
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(get(&c, t2).summary.state, TaskState::Queued, "one Claude at a time");
    assert_eq!(get(&c, t3).summary.state, TaskState::Queued, "VectorCraft is busy");

    let done: Vec<TaskInfo> = [t1, t2, t3, t4].iter().map(|id| wait_state(&c, id, &[TaskState::Done], 60)).collect();
    let span = |t: &TaskInfo| (t.summary.started_at.unwrap(), t.summary.finished_at.unwrap());
    let (s1, s2, s3, s4) = (span(&done[0]), span(&done[1]), span(&done[2]), span(&done[3]));
    assert!(s2.0 >= s1.1, "claude = 1: {s1:?} {s2:?}");
    assert!(s3.0 >= s1.1, "per_app = 1: {s1:?} {s3:?}");
    assert!(s4.0 < s1.1, "another app, another agent: in parallel {s1:?} {s4:?}");
    assert!(done.iter().all(|t| t.final_text.as_deref() == Some("OK")));
}

#[test]
fn before_the_agent_starts() {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    make_fake_app_bundle(&dir, CraftApp::PhotoCraft, "0.7.0").unwrap();
    let c = restart_daemon(&s, &[args_out(&s)]);
    let claude = enqueue(
        &c,
        json!({"mode": "single", "apps": ["vectorcraft"], "agent": "claude", "prompt": "Draw a logo", "model": "sonnet", "max_turns": 7}),
    );
    let codex = enqueue(&c, json!({"mode": "single", "apps": ["photocraft"], "agent": "codex", "prompt": "Boost the contrast"}));
    let claude = wait_state(&c, &claude[0].id, &[TaskState::Done], 30);
    let codex = wait_state(&c, &codex[0].id, &[TaskState::Done], 30);

    // No app is started before the agent: these agents used none, so none runs.
    for app in ["vectorcraft", "photocraft"] {
        assert!(!s.ok(&["apps", "status", app]).contains("running with the channel"), "{app}");
    }
    // The task folders.
    let folder = s.workspace().join("tasks").join(&claude.summary.id);
    assert_eq!(PathBuf::from(&claude.workdir), folder);
    assert!(folder.join("screenshots").is_dir());

    let runs = runs(&s);
    let claude_run = runs.iter().find(|r| r["agent"] == "claude").unwrap();
    assert_eq!(Path::new(claude_run["cwd"].as_str().unwrap()).canonicalize().unwrap(), folder.canonicalize().unwrap());
    assert_eq!(claude_run["stdin"], "Draw a logo");
    let system = after(&claude_run["argv"], "--append-system-prompt-file").unwrap();
    let text = std::fs::read_to_string(&system).unwrap();
    assert!(
        text.starts_with("# CraftCrew — instructions for the agent") && text.contains("VectorCraft") && text.contains(&folder.display().to_string()),
        "{text}"
    );
    // A task on its own has nobody to answer questions; it may look for references on the web.
    assert!(text.contains("## No questions") && !text.contains("```craftcrew-questions"), "{text}");
    // Nor is it a conversation: `craftcrew run` is an order to work.
    assert!(!text.contains("## Talk or work") && !text.contains("```craftcrew-proposal"), "{text}");
    assert!(text.contains("## Material that makes it better") && text.contains("`fetch_file`"), "{text}");
    let mcp: Value = serde_json::from_str(&std::fs::read_to_string(after(&claude_run["argv"], "--mcp-config").unwrap()).unwrap()).unwrap();
    assert_eq!(mcp["mcpServers"]["craftcrew"]["args"], json!(["mcp", "--task", claude.summary.id]));
    let craftcrew = PathBuf::from(mcp["mcpServers"]["craftcrew"]["command"].as_str().unwrap());
    assert_eq!(craftcrew.canonicalize().unwrap(), Path::new(BIN).canonicalize().unwrap());
    assert_eq!(after(&claude_run["argv"], "--model").as_deref(), Some("sonnet"));
    assert_eq!(after(&claude_run["argv"], "--max-turns").as_deref(), Some("7"));
    assert!(claude_run["argv"].as_array().unwrap().contains(&json!("--strict-mcp-config")));
    assert!(claude_run["api_vars"].as_object().unwrap().values().all(|v| v == false));

    let codex_run = runs.iter().find(|r| r["agent"] == "codex").unwrap();
    let stdin = codex_run["stdin"].as_str().unwrap();
    assert!(stdin.starts_with("# CraftCrew — instructions for the agent") && stdin.ends_with("Boost the contrast"), "{stdin}");
    assert!(codex_run["argv"].as_array().unwrap().contains(&json!(format!(r#"mcp_servers.craftcrew.args=["mcp","--task","{}"]"#, codex.summary.id))));

    // The events are stored.
    let db = Db::open(s.home().join("craftcrew.db")).unwrap();
    let kinds: Vec<String> = db.with(|c| list_events(c, &claude.summary.id, 0, None)).unwrap().into_iter().map(|e| e.kind).collect();
    for k in ["session_started", "text", "usage", "done"] {
        assert!(kinds.iter().any(|x| x == k), "{k} in {kinds:?}");
    }
    assert_eq!(claude.session_id.as_deref(), Some("5f0c2a8e-1b7d-4e39-9a64-2c8d1e7f3b90"));
}

#[test]
fn no_subscription_no_run() {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    s.set_fake_auth("codex=api");
    let c = restart_daemon(&s, &[args_out(&s)]);
    let t = enqueue(&c, json!({"mode": "single", "apps": ["vectorcraft"], "agent": "codex", "prompt": "x"}));
    let t = wait_state(&c, &t[0].id, &[TaskState::Failed], 30);
    assert!(t.error.as_deref().unwrap().contains("Codex"), "{:?}", t.error);
    assert!(runs(&s).is_empty(), "the agent never ran");
}

#[test]
fn only_the_apps_the_agent_uses_are_started() {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    make_fake_app_bundle(&dir, CraftApp::PhotoCraft, "0.7.0").unwrap();
    // The agent may use both, lists them, and works only in VectorCraft.
    let calls = r#"[{"tool": "apps_list", "arguments": {}}, {"tool": "app_inspect", "arguments": {"app": "vectorcraft"}}]"#;
    let c = restart_daemon(&s, &[("FAKE_MCP_CALLS", calls.into())]);
    let t = enqueue(&c, json!({"mode": "single", "apps": ["vectorcraft", "photocraft"], "agent": "claude", "prompt": "A logo"}));
    let done = wait_state(&c, &t[0].id, &[TaskState::Done, TaskState::Failed], 30);
    assert_eq!(done.summary.state, TaskState::Done, "{:?}", done.error);
    assert!(s.ok(&["apps", "status", "vectorcraft"]).contains("running with the channel"));
    assert!(s.ok(&["apps", "status", "photocraft"]).contains("not running"), "{}", s.ok(&["apps", "status", "photocraft"]));
}

#[test]
fn an_app_without_its_channel_waits_for_the_users_approval() {
    let (s, dir, _) = sandbox_with_apps();
    let vc = make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    let mut child = Command::new(vc.join("Contents/MacOS/VectorCraft")).stderr(Stdio::null()).spawn().unwrap();
    let dock = std::thread::spawn(move || child.wait().unwrap());
    std::thread::sleep(Duration::from_millis(200));
    // The restart is asked for when the agent first uses the app.
    let c = restart_daemon(&s, &[("FAKE_MCP_CALLS", r#"[{"tool": "app_inspect", "arguments": {"app": "vectorcraft"}}]"#.into())]);
    let t = enqueue(&c, json!({"mode": "single", "apps": ["vectorcraft"], "agent": "claude", "prompt": "x"}));
    wait_state(&c, &t[0].id, &[TaskState::WaitingApproval], 20);
    let pending: Vec<Value> = serde_json::from_str(&s.ok(&["approvals", "--json"])).unwrap();
    assert_eq!(pending[0]["action"], "apps.restart");
    s.ok(&["approve", &pending[0]["id"].to_string()]);
    wait_state(&c, &t[0].id, &[TaskState::Done], 30);
    assert!(dock.join().unwrap().code().is_none(), "the one from the Dock was quit regularly");
}

#[test]
fn a_limited_agent_waits_and_goes_on_by_itself() {
    let (s, dir, _) = sandbox_with_apps();
    for app in [CraftApp::VectorCraft, CraftApp::PhotoCraft, CraftApp::LightCraft] {
        make_fake_app_bundle(&dir, app, "0.9.0").unwrap();
    }
    // Claude says its limit resets in a few seconds; Codex works.
    let fixture = s.tmp.path().join("claude-limit.jsonl");
    let resets = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() + 4;
    std::fs::write(
        &fixture,
        format!(
            "{}\n{}\n",
            json!({"type": "system", "subtype": "init", "session_id": "s-limit"}),
            json!({"type": "result", "subtype": "success", "is_error": true, "result": format!("Claude AI usage limit reached|{resets}"), "num_turns": 1, "session_id": "s-limit"})
        ),
    )
    .unwrap();
    let c = restart_daemon(&s, &[args_out(&s), ("FAKE_FIXTURE_CLAUDE", fixture.display().to_string())]);
    let first = enqueue(&c, json!({"mode": "single", "apps": ["vectorcraft"], "agent": "claude", "prompt": "First"}))[0].id.clone();
    let codex = enqueue(&c, json!({"mode": "single", "apps": ["photocraft"], "agent": "codex", "prompt": "Codex"}))[0].id.clone();
    let limited = wait_state(&c, &first, &[TaskState::Limited], 20);
    assert!(limited.error.as_deref().unwrap().contains("usage limit reached"), "{:?}", limited.error);
    let second = enqueue(&c, json!({"mode": "single", "apps": ["lightcraft"], "agent": "claude", "prompt": "Second"}))[0].id.clone();

    // The other agent goes on; Claude starts nothing until the reset.
    wait_state(&c, &codex, &[TaskState::Done], 20);
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(get(&c, &second).summary.state, TaskState::Queued);
    assert_eq!(get(&c, &first).summary.state, TaskState::Limited);

    // After the reset (and with the limit gone), both go on by themselves.
    std::fs::copy(agent_fixture(AgentKind::Claude, "success"), &fixture).unwrap();
    let first = wait_state(&c, &first, &[TaskState::Done], 30);
    let second = wait_state(&c, &second, &[TaskState::Done], 30);
    let reset_ms = i64::try_from(resets).unwrap() * 1000;
    assert!(first.summary.finished_at.unwrap() >= reset_ms && second.summary.started_at.unwrap() >= reset_ms - 1000);
    let resumed = runs(&s).into_iter().find(|r| after(&r["argv"], "--resume").as_deref() == Some("s-limit")).expect("resumed its session");
    assert_eq!(resumed["stdin"], craftcrew_core::runner::RESUME_PROMPT);
}

#[test]
fn tasks_running_when_the_daemon_went_down_are_marked_and_can_be_resumed() {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    s.ok(&["daemon", "--stop"]);
    let db = Db::open(s.home().join("craftcrew.db")).unwrap();
    let id = db
        .with(|c| {
            let t = insert_task(
                c,
                &NewTask {
                    batch_id: None,
                    kind: TaskKind::Agent,
                    mode: None,
                    apps: vec![CraftApp::VectorCraft],
                    agent: Some(AgentKind::Claude),
                    permission: PermissionMode::Standard,
                    permission_source: Some("global".into()),
                    prompt: "Draw a logo".into(),
                    workdir: None,
                    parent_task_id: None,
                },
            )?;
            set_task_state(c, &t.id, TaskState::Running)?;
            set_task_session(c, &t.id, "session-1")?;
            Ok(t.id)
        })
        .unwrap();
    let c = restart_daemon(&s, &[args_out(&s)]);
    let t = get(&c, &id);
    assert_eq!(t.summary.state, TaskState::Failed);
    assert!(t.error.as_deref().unwrap().starts_with("interrupted: the CraftCrew daemon stopped while the task was running."), "{:?}", t.error);
    assert_eq!(t.session_id.as_deref(), Some("session-1"));
    assert!(runs(&s).is_empty(), "not run again by itself");

    let _: TaskSummary = c.call("tasks.resume", &json!({"id": id})).unwrap();
    wait_state(&c, &id, &[TaskState::Done], 30);
    assert_eq!(after(&runs(&s)[0]["argv"], "--resume").as_deref(), Some("session-1"));
}

#[test]
fn cancel_one_and_all() {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    let c = restart_daemon(&s, &[("FAKE_DELAY_MS", "3000".into())]);
    let running = enqueue(&c, json!({"mode": "single", "apps": ["vectorcraft"], "agent": "claude", "prompt": "Long"}))[0].id.clone();
    let waiting = enqueue(&c, json!({"mode": "single", "apps": ["vectorcraft"], "agent": "codex", "prompt": "Waits"}))[0].id.clone();
    wait_state(&c, &running, &[TaskState::Running], 20);
    std::thread::sleep(Duration::from_millis(300));
    let started = Instant::now();
    let _: TaskSummary = c.call("tasks.cancel", &json!({"id": running})).unwrap();
    wait_state(&c, &running, &[TaskState::Cancelled], 15);
    assert!(started.elapsed() < Duration::from_secs(8));
    // The next one gets the app, and is cancelled with cancel_all.
    wait_state(&c, &waiting, &[TaskState::Running], 20);
    let all: Vec<TaskSummary> = c.call("tasks.cancel_all", &json!({})).unwrap();
    assert_eq!(all.len(), 1);
    wait_state(&c, &waiting, &[TaskState::Cancelled], 15);
    let err = c.call::<_, TaskSummary>("tasks.cancel", &json!({"id": running})).unwrap_err();
    assert!(err.to_string().contains("has already ended (cancelled)"), "{err}");
}
