//! A crew end to end (a session with an agent per app, a message for several apps): the
//! coordinator plans with no app's tools, the apps' lanes do the steps in the order their needs
//! say (independent ones at once), a step that failed skips the ones that need it, the answer goes
//! on with the coordinator's conversation; a plan that is not valid gets one more try; cancelling
//! the coordinator cancels the message. `fake-agent` answers each run with the next fixture of
//! `FAKE_FIXTURE_DIR`.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::path::Path;
use std::time::{Duration, Instant};

use common::{Sandbox, sandbox_with_apps};
use craftcrew_ipc::Client;
use craftcrew_proto::ipc::{SessionInfo, SessionSent, TaskInfo};
use craftcrew_proto::{CraftApp, TaskState};
use craftcrew_testkit::make_fake_app_bundle;
use serde_json::{Value, json};

/// One run of `claude -p --output-format stream-json`: its session, its answer, whether it
/// succeeded (otherwise `text` is its error).
fn claude(session: &str, text: &str, ok: bool) -> String {
    let usage = json!({"input_tokens": 3, "cache_creation_input_tokens": 0, "cache_read_input_tokens": 9000, "output_tokens": 40, "service_tier": "standard"});
    let lines = [
        json!({"type": "system", "subtype": "init", "cwd": "/tmp", "session_id": session, "tools": ["Read"], "mcp_servers": [], "model": "claude-opus-5-5",
            "permissionMode": "default", "apiKeySource": "none", "claude_code_version": "2.1.296", "output_style": "default", "uuid": "0e1f2a3b-4c5d-4e6f-8a9b-0c1d2e3f4a5b"}),
        json!({"type": "assistant", "message": {"model": "claude-opus-5-5", "id": "msg_01Crew", "type": "message", "role": "assistant",
            "content": [{"type": "text", "text": text}], "stop_reason": null, "stop_sequence": null, "usage": usage},
            "parent_tool_use_id": null, "session_id": session, "uuid": "00000000-0000-4000-8000-000000000001"}),
        if ok {
            json!({"type": "result", "subtype": "success", "is_error": false, "duration_ms": 900, "duration_api_ms": 850, "num_turns": 1, "result": text,
                "stop_reason": "end_turn", "session_id": session, "total_cost_usd": 0, "usage": usage})
        } else {
            json!({"type": "result", "subtype": "error_during_execution", "is_error": true, "duration_ms": 900, "duration_api_ms": 850, "num_turns": 1,
                "session_id": session, "total_cost_usd": 0, "usage": usage, "errors": [text]})
        },
    ];
    lines.iter().map(Value::to_string).collect::<Vec<_>>().join("\n") + "\n"
}

/// The answers of the runs, in order: `01.jsonl`, `02.jsonl`, … in `dir`.
fn answers(dir: &Path, runs: &[String]) {
    std::fs::create_dir_all(dir).unwrap();
    for (i, run) in runs.iter().enumerate() {
        std::fs::write(dir.join(format!("{:02}.jsonl", i + 1)), run).unwrap();
    }
}

/// A plan in a ```json block, as the coordinator answers.
fn plan(steps: Value) -> String {
    format!("Here is the plan.\n\n```json\n{}\n```", json!({"steps": steps, "note": "test"}))
}

/// A sandbox with VectorCraft and PhotoCraft, whose `claude` answers `runs` one after the other.
fn crew_daemon(runs: &[String], delay_ms: u64) -> (Sandbox, Client) {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    make_fake_app_bundle(&dir, CraftApp::PhotoCraft, "0.7.0").unwrap();
    let fixtures = s.tmp.path().join("answers");
    answers(&fixtures, runs);
    s.craftcrew(&["daemon", "--stop"]);
    let out = s
        .command(&["daemon"])
        .env("FAKE_ARGS_OUT", s.tmp.path().join("args.jsonl"))
        .env("FAKE_FIXTURE_DIR_CLAUDE", &fixtures)
        .env("FAKE_DELAY_MS_CLAUDE", delay_ms.to_string())
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let c = Client::connect(&s.socket()).unwrap().with_timeout(Duration::from_secs(60));
    (s, c)
}

/// A message for both apps in a new session with an agent per app.
fn send_both(c: &Client, prompt: &str) -> SessionSent {
    c.call("sessions.send", &json!({"prompt": prompt, "apps": ["vectorcraft", "photocraft"], "agent": "claude", "mode": "per_app"})).unwrap()
}

/// The tasks of the message `batch` (oldest first) once it is over: every task ended, and it
/// answered (or its plan failed or it was cancelled).
fn message(c: &Client, session: &str, batch: &str) -> Vec<TaskInfo> {
    let started = Instant::now();
    loop {
        let info: SessionInfo = c.call("sessions.get", &json!({"id": session})).unwrap();
        let tasks: Vec<TaskInfo> = info.messages.into_iter().map(|m| m.task).filter(|t| t.batch_id.as_deref() == Some(batch)).collect();
        let open = tasks.iter().any(|t| !t.summary.state.is_terminal() || t.summary.state == TaskState::Limited);
        let answered = tasks.iter().any(|t| t.summary.crew_role.as_deref() == Some("merge"));
        let last_plan = tasks.iter().rev().find(|t| t.summary.crew_role.as_deref() == Some("coordinator"));
        let asked = last_plan.and_then(|t| t.final_text.as_deref()).and_then(craftcrew_proto::questions::parse).is_some();
        let plan_over = last_plan.is_some_and(|t| t.summary.state != TaskState::Done) || asked;
        if !open && (answered || plan_over) {
            return tasks;
        }
        assert!(
            started.elapsed() < Duration::from_secs(60),
            "{:#?}",
            tasks.iter().map(|t| (&t.summary.crew_role, &t.summary.crew_step, t.summary.state)).collect::<Vec<_>>()
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn runs(s: &Sandbox) -> Vec<Value> {
    let log = std::fs::read_to_string(s.tmp.path().join("args.jsonl")).unwrap_or_default();
    log.lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}

/// The run whose prompt contains `text`.
fn run_with(runs: &[Value], text: &str) -> Value {
    runs.iter().find(|r| r["stdin"].as_str().is_some_and(|x| x.contains(text))).cloned().unwrap_or_else(|| panic!("{text}: {runs:#?}"))
}

fn after(argv: &Value, flag: &str) -> Option<String> {
    let argv = argv.as_array()?;
    let i = argv.iter().position(|a| a == flag)?;
    argv.get(i + 1)?.as_str().map(str::to_owned)
}

fn step<'a>(tasks: &'a [TaskInfo], id: &str) -> &'a TaskInfo {
    tasks.iter().find(|t| t.summary.crew_step.as_deref() == Some(id)).unwrap_or_else(|| panic!("no step {id}"))
}

fn roles(tasks: &[TaskInfo]) -> Vec<(&str, Option<&str>)> {
    tasks.iter().map(|t| (t.summary.crew_role.as_deref().unwrap_or("-"), t.summary.crew_step.as_deref())).collect()
}

#[test]
fn a_plan_whose_steps_need_each_other() {
    let steps = json!([
        {"id": "logo", "app": "vectorcraft", "prompt": "Draw a fox logo and save it as logo.svg.", "needs": []},
        {"id": "poster", "app": "photocraft", "prompt": "Place logo.svg on a poster and save poster.png.", "needs": ["logo"]}
    ]);
    let (s, c) = crew_daemon(
        &[
            claude("coord-1", &plan(steps), true),
            claude("vector-1", "Logo saved as logo.svg.", true),
            claude("photo-1", "Poster saved as poster.png.", true),
            claude("coord-1", "Done: logo.svg and poster.png are in the session folder.", true),
            claude("vector-1", "It is red now.", true),
        ],
        30,
    );
    let sent = send_both(&c, "A fox logo and a poster with it");
    let coordinator = sent.task.id.clone();
    assert_eq!((sent.task.crew_role.as_deref(), sent.task.apps.len()), (Some("coordinator"), 0), "the coordinator works in no app");
    // It has no app's tools.
    let hub: Value = c.call("hub.list", &json!({"task_id": coordinator})).unwrap();
    let names: Vec<&str> = hub["tools"].as_array().unwrap().iter().filter_map(|t| t["name"].as_str()).collect();
    assert_eq!(names, ["apps_list", "workspace_info"]);
    // While the message goes on, the session is busy.
    let busy = c.call::<_, SessionSent>("sessions.send", &json!({"id": sent.session.id, "prompt": "Too soon", "apps": ["vectorcraft"]})).unwrap_err();
    assert!(busy.to_string().contains("still working on the previous message"), "{busy}");

    let tasks = message(&c, &sent.session.id, &coordinator);
    assert_eq!(roles(&tasks), [("coordinator", None), ("step", Some("logo")), ("step", Some("poster")), ("merge", None)]);
    assert!(tasks.iter().all(|t| t.summary.state == TaskState::Done), "{:?}", tasks.iter().map(|t| &t.error).collect::<Vec<_>>());
    let (logo, poster) = (step(&tasks, "logo"), step(&tasks, "poster"));
    assert_eq!((logo.summary.apps.as_slice(), poster.summary.apps.as_slice()), (&[CraftApp::VectorCraft][..], &[CraftApp::PhotoCraft][..]));
    assert!(poster.summary.started_at.unwrap() >= logo.summary.finished_at.unwrap(), "the poster waits for the logo");
    let merge = tasks.last().unwrap();
    assert_eq!(merge.final_text.as_deref(), Some("Done: logo.svg and poster.png are in the session folder."));

    let runs = runs(&s);
    // The coordinator: its own instructions, the apps it may plan for.
    let first = run_with(&runs, "A fox logo and a poster with it");
    let system = std::fs::read_to_string(after(&first["argv"], "--append-system-prompt-file").unwrap()).unwrap();
    assert!(
        system.contains("You are the coordinator of a CraftCrew session") && system.contains("The apps of this message: VectorCraft, PhotoCraft."),
        "{system}"
    );
    // Each step in its own lane; the poster's prompt has the logo's result.
    let logo_run = run_with(&runs, "This is step `logo` of message 1");
    assert_eq!(after(&logo_run["argv"], "--resume"), None);
    let poster_run = run_with(&runs, "This is step `poster` of message 1");
    let prompt = poster_run["stdin"].as_str().unwrap();
    assert!(
        prompt.starts_with("Place logo.svg on a poster") && prompt.contains("The result of step `logo` (VectorCraft):\n\nLogo saved as logo.svg."),
        "{prompt}"
    );
    // The answer goes on with the coordinator's conversation.
    let merge_run = run_with(&runs, "The steps of your plan have ended.");
    assert_eq!(after(&merge_run["argv"], "--resume").as_deref(), Some("coord-1"));
    assert!(merge_run["stdin"].as_str().unwrap().contains("### Step `poster` (PhotoCraft) — done"));
    // Every part is in the journal.
    let journal = std::fs::read_to_string(Path::new(&sent.session.workdir).join("crew.md")).unwrap();
    for heading in ["· Claude · the plan · done", "## Step logo of message 1 · ", "## Step poster of message 1 · ", "· Claude · the answer · done"]
    {
        assert!(journal.contains(heading), "{heading}: {journal}");
    }

    // The next message, for one app: no coordinator, straight to its lane (which goes on from the step).
    let next: SessionSent =
        c.call("sessions.send", &json!({"id": sent.session.id, "prompt": "Make the logo red", "apps": ["vectorcraft"], "agent": "claude"})).unwrap();
    assert_eq!((next.task.crew_role.as_deref(), next.task.apps.as_slice()), (None, &[CraftApp::VectorCraft][..]));
    let started = Instant::now();
    while !c.call::<_, TaskInfo>("tasks.get", &json!({"id": next.task.id})).unwrap().summary.state.is_terminal() {
        assert!(started.elapsed() < Duration::from_secs(30));
        std::thread::sleep(Duration::from_millis(50));
    }
    let red = run_with(&self::runs(&s), "Make the logo red");
    assert_eq!(after(&red["argv"], "--resume").as_deref(), Some("vector-1"), "VectorCraft's lane");
}

#[test]
fn steps_that_do_not_need_each_other_run_at_once() {
    let steps = json!([
        {"id": "logo", "app": "vectorcraft", "prompt": "Draw a logo.", "needs": []},
        {"id": "photo", "app": "photocraft", "prompt": "Retouch the photo.", "needs": []}
    ]);
    // Each run takes about a second.
    let (_s, c) = crew_daemon(
        &[claude("coord-1", &plan(steps), true), claude("a-1", "Done.", true), claude("b-1", "Done.", true), claude("coord-1", "Both done.", true)],
        250,
    );
    let sent = send_both(&c, "A logo and a retouched photo");
    let tasks = message(&c, &sent.session.id, &sent.task.id);
    let (logo, photo) = (step(&tasks, "logo"), step(&tasks, "photo"));
    let (a, b) = (&logo.summary, &photo.summary);
    assert!(a.started_at.unwrap() < b.finished_at.unwrap() && b.started_at.unwrap() < a.finished_at.unwrap(), "at the same time: {a:?} {b:?}");
    assert_eq!(tasks.last().unwrap().final_text.as_deref(), Some("Both done."));
}

#[test]
fn the_coordinator_may_ask_first_and_plans_with_the_answers() {
    let quiz = "Two quick choices first.\n\n```craftcrew-questions\n{\"questions\": [{\"id\": \"style\", \"question\": \"Which look?\", \"options\": [\"Minimal\", \"Bold\"]}, {\"id\": \"logo\", \"kind\": \"files\", \"question\": \"Your logo file?\"}]}\n```";
    let steps = json!([{"id": "logo", "app": "vectorcraft", "prompt": "Draw a minimal logo.", "needs": []}]);
    let (s, c) = crew_daemon(
        &[
            claude("coord-1", quiz, true),
            claude("coord-1", &plan(steps), true),
            claude("vector-1", "Logo done.", true),
            claude("coord-1", "Done.", true),
        ],
        10,
    );
    let sent = send_both(&c, "A logo and a poster");
    let tasks = message(&c, &sent.session.id, &sent.task.id);
    assert_eq!(roles(&tasks), [("coordinator", None)], "it asked: no step, no answer, no second try");
    assert_eq!(tasks[0].summary.state, TaskState::Done, "{:?}", tasks[0].error);
    let questions = craftcrew_proto::questions::parse(tasks[0].final_text.as_deref().unwrap()).unwrap();
    assert_eq!(questions.questions.len(), 2);
    // Its instructions said it may ask.
    let first = run_with(&runs(&s), "A logo and a poster");
    let system = std::fs::read_to_string(after(&first["argv"], "--append-system-prompt-file").unwrap()).unwrap();
    assert!(system.contains("## Questions before you plan"), "{system}");
    // The session is free; the answers go on with the coordinator's conversation and get planned.
    let answers = craftcrew_proto::questions::answers_prompt(
        &questions,
        &[("style".into(), craftcrew_proto::questions::Answer::Chosen(vec!["Minimal".into()]))],
    );
    let next: SessionSent = c
        .call("sessions.send", &json!({"id": sent.session.id, "prompt": answers, "apps": ["vectorcraft", "photocraft"], "agent": "claude"}))
        .unwrap();
    let tasks = message(&c, &sent.session.id, &next.task.id);
    assert_eq!(roles(&tasks), [("coordinator", None), ("step", Some("logo")), ("merge", None)]);
    let answered = run_with(&runs(&s), "My answers to your questions:");
    assert_eq!(after(&answered["argv"], "--resume").as_deref(), Some("coord-1"));
    assert!(answered["stdin"].as_str().unwrap().contains("- Your logo file?: I don't have it"), "{answered}");
    // A step is told it cannot ask.
    let step_run = run_with(&runs(&s), "This is step `logo` of message 2");
    let system = std::fs::read_to_string(after(&step_run["argv"], "--append-system-prompt-file").unwrap()).unwrap();
    assert!(system.contains("## No questions") && !system.contains("## Questions before you start"), "{system}");
}

#[test]
fn a_plan_that_is_not_valid_gets_one_more_try() {
    let (s, c) = crew_daemon(
        &[claude("coord-1", "I will just do it myself.", true), claude("coord-1", "Still no plan, sorry.", true), claude("vector-1", "OK", true)],
        10,
    );
    let sent = send_both(&c, "Something for both apps");
    let tasks = message(&c, &sent.session.id, &sent.task.id);
    assert_eq!(roles(&tasks), [("coordinator", None), ("coordinator", None)], "no step, no answer");
    assert_eq!(tasks[0].summary.state, TaskState::Done);
    assert_eq!(tasks[1].summary.state, TaskState::Failed);
    let error = tasks[1].error.as_deref().unwrap();
    assert!(error.contains("The coordinator's plan was not valid twice") && error.contains("no ```json block"), "{error}");
    // The second try goes on with the coordinator's conversation, told what was wrong.
    let retry = run_with(&runs(&s), "The plan was not valid:");
    assert!(retry["stdin"].as_str().unwrap().ends_with("Answer with the corrected JSON only."));
    assert_eq!(after(&retry["argv"], "--resume").as_deref(), Some("coord-1"));
    // The session is free again.
    let next: Result<SessionSent, _> =
        c.call("sessions.send", &json!({"id": sent.session.id, "prompt": "Just the logo", "apps": ["vectorcraft"], "agent": "claude"}));
    assert!(next.is_ok(), "{next:?}");
}

#[test]
fn a_step_that_failed_skips_the_steps_that_need_it() {
    // `logo` fails; `poster` needs it; `icon` (VectorCraft too, after `logo`) does not.
    let steps = json!([
        {"id": "logo", "app": "vectorcraft", "prompt": "Draw a logo.", "needs": []},
        {"id": "poster", "app": "photocraft", "prompt": "Place logo.svg.", "needs": ["logo"]},
        {"id": "icon", "app": "vectorcraft", "prompt": "Draw an icon.", "needs": []}
    ]);
    let (s, c) = crew_daemon(
        &[
            claude("coord-1", &plan(steps), true),
            claude("vector-1", "VectorCraft did not answer", false),
            claude("vector-2", "Icon saved as icon.svg.", true),
            claude("coord-1", "The icon is done; the logo and the poster are not.", true),
        ],
        10,
    );
    let sent = send_both(&c, "A logo, a poster and an icon");
    let tasks = message(&c, &sent.session.id, &sent.task.id);
    assert_eq!(step(&tasks, "logo").summary.state, TaskState::Failed);
    let poster = step(&tasks, "poster");
    assert_eq!((poster.summary.state, poster.error.as_deref()), (TaskState::Cancelled, Some("skipped: step logo failed")));
    assert_eq!(step(&tasks, "icon").summary.state, TaskState::Done);
    let merge = tasks.last().unwrap();
    assert_eq!((merge.summary.crew_role.as_deref(), merge.summary.state), (Some("merge"), TaskState::Done));
    let answer = run_with(&runs(&s), "The steps of your plan have ended.");
    let prompt = answer["stdin"].as_str().unwrap();
    assert!(prompt.contains("### Step `poster` (PhotoCraft) — cancelled") && prompt.contains("skipped: step logo failed"), "{prompt}");
    assert!(prompt.contains("### Step `icon` (VectorCraft) — done"), "{prompt}");
    let journal = std::fs::read_to_string(Path::new(&sent.session.workdir).join("crew.md")).unwrap();
    assert!(
        journal.contains("## Step poster of message 1 · ") && journal.contains("**Result:** did not finish: skipped: step logo failed"),
        "{journal}"
    );
}

#[test]
fn cancelling_the_coordinator_cancels_the_message() {
    let steps = json!([
        {"id": "logo", "app": "vectorcraft", "prompt": "Draw a logo.", "needs": []},
        {"id": "photo", "app": "photocraft", "prompt": "Retouch the photo.", "needs": []}
    ]);
    // Slow runs (a few seconds each), so the steps are cancelled while they work.
    let (_s, c) = crew_daemon(
        &[claude("coord-1", &plan(steps), true), claude("a-1", "Done.", true), claude("b-1", "Done.", true), claude("x-1", "OK", true)],
        700,
    );
    let sent = send_both(&c, "A logo and a photo");
    let started = Instant::now();
    loop {
        let info: SessionInfo = c.call("sessions.get", &json!({"id": sent.session.id})).unwrap();
        let running = info
            .messages
            .iter()
            .filter(|m| m.task.summary.crew_role.as_deref() == Some("step") && m.task.summary.state == TaskState::Running)
            .count();
        if running == 2 {
            break;
        }
        assert!(started.elapsed() < Duration::from_secs(30), "the steps did not start");
        std::thread::sleep(Duration::from_millis(50));
    }
    let _: Value = c.call("tasks.cancel", &json!({"id": sent.task.id})).unwrap();
    let tasks = message(&c, &sent.session.id, &sent.task.id);
    assert!(tasks.iter().all(|t| t.summary.state == TaskState::Cancelled), "{:?}", tasks.iter().map(|t| t.summary.state).collect::<Vec<_>>());
    assert!(!tasks.iter().any(|t| t.summary.crew_role.as_deref() == Some("merge")), "no answer after a cancel");
    // The session is free again.
    let next: Result<SessionSent, _> =
        c.call("sessions.send", &json!({"id": sent.session.id, "prompt": "Just the logo", "apps": ["vectorcraft"], "agent": "claude"}));
    assert!(next.is_ok(), "{next:?}");
}
