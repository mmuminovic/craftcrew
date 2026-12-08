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
use craftcrew_core::db::Db;
use craftcrew_core::repo::session_tasks;
use craftcrew_ipc::Client;
use craftcrew_proto::ending::EndReason;
use craftcrew_proto::ipc::{MessageAnswer, Push, SessionInfo, SessionSent, TaskInfo, TaskSummary};
use craftcrew_proto::progress::{MessageProgress, Waits};
use craftcrew_proto::{CraftApp, TaskState};
use craftcrew_testkit::{claude_out_of_turns, make_fake_app_bundle};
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
    answers(&s.tmp.path().join("answers"), runs);
    s.craftcrew(&["daemon", "--stop"]);
    let c = start(&s, delay_ms, false);
    (s, c)
}

/// Starts the sandbox's daemon (none runs), whose `claude` goes on with the answers left.
/// `gated`: each run says which session it is, then waits until its `go/NN` is there
/// (`FAKE_WAIT_FILE`, `FAKE_WAIT_AFTER`): the agent is in the middle of its work for as long as
/// the test wants.
fn start(s: &Sandbox, delay_ms: u64, gated: bool) -> Client {
    let mut daemon = s.command(&["daemon"]);
    daemon
        .env("FAKE_ARGS_OUT", s.tmp.path().join("args.jsonl"))
        .env("FAKE_FIXTURE_DIR_CLAUDE", s.tmp.path().join("answers"))
        .env("FAKE_DELAY_MS_CLAUDE", delay_ms.to_string());
    if gated {
        daemon.env("FAKE_WAIT_FILE_CLAUDE", s.tmp.path().join("go/{run}")).env("FAKE_WAIT_AFTER_CLAUDE", "1");
    }
    let out = daemon.output().unwrap();
    assert!(out.status.success(), "{out:?}");
    Client::connect(&s.socket()).unwrap().with_timeout(Duration::from_secs(60))
}

/// [`crew_daemon`] whose runs are gated ([`start`]): every run but the `held` ones (from 1) may
/// answer.
fn gated_daemon(runs: &[String], held: &[usize]) -> (Sandbox, Client) {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    make_fake_app_bundle(&dir, CraftApp::PhotoCraft, "0.7.0").unwrap();
    answers(&s.tmp.path().join("answers"), runs);
    std::fs::create_dir_all(s.tmp.path().join("go")).unwrap();
    for n in (1..=runs.len()).filter(|n| !held.contains(n)) {
        std::fs::write(s.tmp.path().join(format!("go/{n:02}")), "").unwrap();
    }
    s.craftcrew(&["daemon", "--stop"]);
    let c = start(&s, 20, true);
    (s, c)
}

/// The session's tasks as they are now, oldest first.
fn tasks_now(c: &Client, session: &str) -> Vec<TaskInfo> {
    let info: SessionInfo = c.call("sessions.get", &json!({"id": session})).unwrap();
    info.messages.into_iter().map(|m| m.task).collect()
}

/// The session's tasks once `ready` says so.
fn wait_tasks(c: &Client, session: &str, what: &str, ready: impl Fn(&[TaskInfo]) -> bool) -> Vec<TaskInfo> {
    let started = Instant::now();
    loop {
        let tasks = tasks_now(c, session);
        if ready(&tasks) {
            return tasks;
        }
        assert!(
            started.elapsed() < Duration::from_secs(60),
            "{what}: {:#?}",
            tasks.iter().map(|t| (&t.summary.crew_role, &t.summary.crew_step, t.summary.state, &t.error)).collect::<Vec<_>>()
        );
        std::thread::sleep(Duration::from_millis(40));
    }
}

/// The session's last message once it has answered (`sessions.answer`: not open any more).
fn answered(c: &Client, session: &str) -> MessageAnswer {
    let started = Instant::now();
    loop {
        let answer: MessageAnswer = c.call("sessions.answer", &json!({"id": session})).unwrap();
        if !answer.open {
            return answer;
        }
        assert!(started.elapsed() < Duration::from_secs(60), "{answer:#?}");
        std::thread::sleep(Duration::from_millis(40));
    }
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
        // It asked a quiz, or answered in words: the message ended there.
        let asked = last_plan
            .and_then(|t| t.final_text.as_deref())
            .is_some_and(|t| craftcrew_proto::questions::parse(t).is_some() || craftcrew_proto::proposal::is_talk(t));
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
    assert_eq!(
        names,
        ["apps_list", "workspace_info", "transcribe", "image_info", "images_batch", "media_tools", "media_run", "media_job"],
        "and the tools that need no app: speech to text, image files and the media tools"
    );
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
        system.contains("You are the coordinator of a CraftCrew session") && system.contains("The first message's apps: VectorCraft, PhotoCraft."),
        "{system}"
    );
    // It is told how much fits in a step: the turns each step gets.
    assert!(system.contains("**A step has a budget.**") && system.contains("at most 80 turns") && !system.contains("{max_turns}"), "{system}");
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
    // A step is work nobody waits on, told with the step: its lane's conversation keeps its
    // instructions for the user's own messages too, so those say how to ask and how to talk.
    let step_run = run_with(&runs(&s), "This is step `logo` of message 2");
    let prompt = step_run["stdin"].as_str().unwrap();
    assert!(prompt.contains("- This is work to do now, not talk. Nobody answers questions while it runs"), "{prompt}");
    assert!(!prompt.contains("- Talk or work:"), "{prompt}");
    // And it has the user's own words, not only the coordinator's reading of them.
    assert!(prompt.contains("The user's message, in their own words") && prompt.contains("> My answers to your questions:"), "{prompt}");
    let system = std::fs::read_to_string(after(&step_run["argv"], "--append-system-prompt-file").unwrap()).unwrap();
    assert!(
        system.contains("## Questions before you start") && system.contains("## Talk or work") && !system.contains("## No questions"),
        "{system}"
    );
}

#[test]
fn a_plan_that_is_not_valid_gets_one_more_try() {
    // A plan block that cannot be used (no step; then a step for an app that is not one of the
    // message's). Words without a block are not a plan that is not valid: they are an answer.
    let (s, c) = crew_daemon(
        &[
            claude("coord-1", &plan(json!([])), true),
            claude("coord-1", &plan(json!([{"id": "cut", "app": "filmcraft", "prompt": "Cut it.", "needs": []}])), true),
            claude("vector-1", "OK", true),
        ],
        10,
    );
    let sent = send_both(&c, "Something for both apps");
    let tasks = message(&c, &sent.session.id, &sent.task.id);
    assert_eq!(roles(&tasks), [("coordinator", None), ("coordinator", None)], "no step, no answer");
    assert_eq!(tasks[0].summary.state, TaskState::Done);
    assert_eq!(tasks[1].summary.state, TaskState::Failed);
    let error = tasks[1].error.as_deref().unwrap();
    assert!(error.contains("The coordinator's plan was not valid twice") && error.contains("FilmCraft is not one of the apps"), "{error}");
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
fn talk_is_answered_by_the_coordinator_and_work_waits_for_a_yes() {
    let offer = "A poster fits that best.\n\nShall I start?\n\n```craftcrew-proposal\n{\"work\": \"A poster in PhotoCraft with a new logo from VectorCraft.\"}\n```";
    let steps = json!([{"id": "logo", "app": "vectorcraft", "prompt": "Draw the logo.", "needs": []}]);
    let (s, c) = crew_daemon(
        &[
            claude("coord-1", "I would go with a poster: one message, one picture.", true),
            claude("coord-1", offer, true),
            claude("coord-1", &plan(steps), true),
            claude("vector-1", "Logo done.", true),
            claude("coord-1", "Done.", true),
        ],
        10,
    );
    // A question: the coordinator's words are the answer; no second try, no step, nothing failed.
    let sent = send_both(&c, "What do you think, a poster or a video for the sale?");
    let tasks = message(&c, &sent.session.id, &sent.task.id);
    assert_eq!(roles(&tasks), [("coordinator", None)]);
    assert_eq!((tasks[0].summary.state, tasks[0].error.as_deref()), (TaskState::Done, None));
    assert_eq!(tasks[0].final_text.as_deref(), Some("I would go with a poster: one message, one picture."));
    let first = run_with(&runs(&s), "What do you think");
    let system = std::fs::read_to_string(after(&first["argv"], "--append-system-prompt-file").unwrap()).unwrap();
    assert!(system.contains("## Talk or work") && system.contains("no ```json block and no steps"), "{system}");
    assert!(system.find("## Talk or work") < system.find("## Questions before you plan"), "talk or work is decided first: {system}");
    // The session is free. Not sure whether to work: it says what it would do and asks.
    let send = |prompt: &str| -> SessionSent {
        c.call("sessions.send", &json!({"id": sent.session.id, "prompt": prompt, "apps": ["vectorcraft", "photocraft"], "agent": "claude"})).unwrap()
    };
    let second = send("A poster for the sale would be nice");
    let tasks = message(&c, &sent.session.id, &second.task.id);
    assert_eq!(roles(&tasks), [("coordinator", None)], "nothing was started");
    let proposal = craftcrew_proto::proposal::parse(tasks[0].final_text.as_deref().unwrap()).unwrap();
    assert_eq!(proposal.work, "A poster in PhotoCraft with a new logo from VectorCraft.");
    // The yes goes on with the coordinator's conversation, and now it plans.
    let third = send(&craftcrew_proto::proposal::go_prompt(&proposal, ""));
    let tasks = message(&c, &sent.session.id, &third.task.id);
    assert_eq!(roles(&tasks), [("coordinator", None), ("step", Some("logo")), ("merge", None)]);
    let go = run_with(&runs(&s), craftcrew_proto::proposal::GO);
    assert_eq!(after(&go["argv"], "--resume").as_deref(), Some("coord-1"));
    assert!(go["stdin"].as_str().unwrap().contains("What you proposed: A poster in PhotoCraft"), "{go}");
    // The talk is in the journal, so the app agents that later do the work know what was agreed.
    let journal = std::fs::read_to_string(Path::new(&sent.session.workdir).join("crew.md")).unwrap();
    assert!(journal.contains("**Result:** I would go with a poster: one message, one picture."), "{journal}");
}

#[test]
fn a_template_reaches_the_coordinator_and_every_step() {
    let steps = json!([{"id": "logo", "app": "vectorcraft", "prompt": "Draw the logo from the brief.", "needs": []}]);
    let (s, c) = crew_daemon(&[claude("coord-1", &plan(steps), true), claude("vector-1", "Logo done.", true), claude("coord-1", "Done.", true)], 10);
    let list: Vec<craftcrew_proto::ipc::TemplateInfo> = c.call("templates.list", &Value::Null).unwrap();
    let t = list.iter().find(|t| !t.plan_first && !t.skills.is_empty()).unwrap();
    let sent: SessionSent = c
        .call(
            "sessions.send",
            &json!({"prompt": "A spot for our perfume Noor", "apps": ["vectorcraft", "photocraft"], "agent": "claude", "mode": "per_app", "template": t.id}),
        )
        .unwrap();
    let tasks = message(&c, &sent.session.id, &sent.task.id);
    assert_eq!(roles(&tasks), [("coordinator", None), ("step", Some("logo")), ("merge", None)]);
    // The message is the user's own words everywhere; the template stays with its tasks.
    assert_eq!(tasks[0].prompt, "A spot for our perfume Noor");
    assert_eq!((tasks[0].summary.template.as_deref(), step(&tasks, "logo").summary.template.as_deref()), (Some(t.id.as_str()), Some(t.id.as_str())));
    let runs = runs(&s);
    let brief = format!("with the template \"{}\": `work/templates/{}.md` in the session folder", t.name, t.id);
    // The coordinator plans from the brief; the step's agent, which does the work, is told of it too.
    let coordinator = run_with(&runs, "A spot for our perfume Noor\n\n---\nCraftCrew's note");
    let told = coordinator["stdin"].as_str().unwrap();
    assert!(told.contains(&brief) && told.contains("plan the steps from it"), "{told}");
    let step_run = run_with(&runs, "This is step `logo` of message 1");
    let told = step_run["stdin"].as_str().unwrap();
    assert!(told.contains(&brief) && told.contains("fill every field") && told.contains("> A spot for our perfume Noor"), "{told}");
    // And it has the template's skills in its folder.
    let skills = Path::new(&sent.session.workdir).join(".claude/skills");
    for skill in &t.skills {
        assert!(skills.join(skill).join("SKILL.md").is_file(), "{skill}");
    }
}

#[test]
fn the_terminal_follows_a_crews_message_to_its_answer_and_a_retry_keeps_what_it_was_sent_with() {
    let steps = json!([{"id": "logo", "app": "vectorcraft", "prompt": "Draw a logo.", "needs": []}]);
    let (s, c) = crew_daemon(
        &[
            claude("coord-1", &plan(steps.clone()), true),
            claude("vector-1", "Logo saved.", true),
            claude("coord-1", "The logo is in vectorcraft/v1.", true),
            claude("coord-2", "the agent stopped", false),
            claude("coord-3", &plan(steps), true),
            claude("vector-1", "Logo saved again.", true),
            claude("coord-3", "Done again.", true),
        ],
        10,
    );
    // The whole message: the plan, the step, the answer; the answer is what is printed as one.
    let out = s.ok(&["session", "send", "--per-app", "--apps", "vectorcraft,photocraft", "--agent", "claude", "A logo for both"]);
    assert!(out.contains("The logo is in vectorcraft/v1.") && out.contains("Next message:"), "{out}");
    assert!(out.find("Logo saved.") < out.find("The logo is in vectorcraft/v1."), "the step, then the answer: {out}");
    let list: Vec<craftcrew_proto::ipc::SessionSummary> = c.call("sessions.list", &Value::Null).unwrap();
    let session = &list[0];
    assert_eq!(session.message_count, 1, "a crew's tasks are one message");
    // The message as one thing.
    let answer: craftcrew_proto::ipc::MessageAnswer = c.call("sessions.answer", &json!({"id": session.id})).unwrap();
    assert_eq!(
        (answer.open, answer.state, answer.text.as_deref(), answer.tasks.len()),
        (false, TaskState::Done, Some("The logo is in vectorcraft/v1."), 3)
    );
    // A message whose plan failed, sent again from its coordinator: with the message's apps and
    // permission, not the coordinator's own (no app, read only).
    let failed: SessionSent =
        c.call("sessions.send", &json!({"id": session.id, "prompt": "Once more", "apps": ["vectorcraft", "photocraft"], "agent": "claude"})).unwrap();
    let tasks = message(&c, &session.id, &failed.task.id);
    assert_eq!(tasks[0].summary.state, TaskState::Failed);
    let answer: craftcrew_proto::ipc::MessageAnswer = c.call("sessions.answer", &json!({"id": session.id})).unwrap();
    assert_eq!((answer.open, answer.state, answer.text, answer.error.as_deref()), (false, TaskState::Failed, None, Some("the agent stopped")));
    let retried: SessionSent = c
        .call(
            "sessions.send",
            &json!({"id": session.id, "prompt": "Once more", "apps": [], "permission": "read", "agent": "claude", "retry_of": failed.task.id}),
        )
        .unwrap();
    let tasks = message(&c, &session.id, &retried.task.id);
    assert_eq!(roles(&tasks), [("coordinator", None), ("step", Some("logo")), ("merge", None)]);
    assert_eq!(step(&tasks, "logo").summary.permission, craftcrew_proto::PermissionMode::Standard, "not the coordinator's read");
}

#[test]
fn a_lane_that_goes_on_is_told_what_the_other_lane_did_meanwhile() {
    let (s, c) =
        crew_daemon(&[claude("vector-1", "Logo done.", true), claude("photo-1", "Photo retouched.", true), claude("vector-1", "Red now.", true)], 10);
    let send = |id: Option<&str>, prompt: &str, app: &str| -> SessionSent {
        let mut p = json!({"prompt": prompt, "apps": [app], "agent": "claude", "mode": "per_app"});
        if let Some(id) = id {
            p["id"] = json!(id);
        }
        c.call("sessions.send", &p).unwrap()
    };
    let ended = |task: &str| {
        let started = Instant::now();
        loop {
            let t: TaskInfo = c.call("tasks.get", &json!({"id": task})).unwrap();
            if t.summary.state.is_terminal() {
                return t;
            }
            assert!(started.elapsed() < Duration::from_secs(60), "{t:?}");
            std::thread::sleep(Duration::from_millis(50));
        }
    };
    let v1 = send(None, "Draw a logo", "vectorcraft");
    ended(&v1.task.id);
    let p1 = send(Some(&v1.session.id), "Retouch the photo", "photocraft");
    ended(&p1.task.id);
    let v2 = send(Some(&v1.session.id), "Make the logo red", "vectorcraft");
    ended(&v2.task.id);
    let runs = runs(&s);
    // The VectorCraft agent's conversation goes on. It keeps the instructions of its first message,
    // so what the PhotoCraft agent did since then comes with the prompt, once.
    let again = run_with(&runs, "Make the logo red");
    assert_eq!(after(&again["argv"], "--resume").as_deref(), Some("vector-1"));
    let prompt = again["stdin"].as_str().unwrap();
    assert!(
        prompt.starts_with("Make the logo red\n\n---\nCraftCrew's note on this message (not the user's words):\n- This is message 3"),
        "{prompt}"
    );
    assert!(prompt.contains("Done in the session meanwhile") && prompt.contains("**Asked:** Retouch the photo"), "{prompt}");
    assert!(prompt.contains(&format!("<!-- craftcrew task {} -->", p1.task.id)), "{prompt}");
    assert!(!prompt.contains(&format!("<!-- craftcrew task {} -->", v1.task.id)), "its own message: {prompt}");
    // A new conversation has the journal in its instructions; its note says only what is this message's.
    let photo = run_with(&runs, "Retouch the photo");
    let prompt = photo["stdin"].as_str().unwrap();
    assert!(prompt.starts_with("Retouch the photo\n\n---\nCraftCrew's note on this message") && prompt.contains("go in `photocraft/v1`"), "{prompt}");
    assert!(!prompt.contains("Done in the session meanwhile"), "{prompt}");
    let system = std::fs::read_to_string(after(&photo["argv"], "--append-system-prompt-file").unwrap()).unwrap();
    assert!(system.contains("## Session journal") && system.contains("**Asked:** Draw a logo"), "{system}");
    // Nothing in a conversation's instructions is about one message: it keeps them for all.
    assert!(!system.contains("photocraft/v1") && !system.contains("Permission mode: Standard"), "{system}");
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

/// A step that uses up its turns is not a failed step: it goes on by itself in its conversation,
/// the step that needs it works, and the answer has both.
#[test]
fn a_step_out_of_turns_goes_on_and_the_message_is_whole() {
    let steps = json!([
        {"id": "logo", "app": "vectorcraft", "prompt": "Draw a fox logo and save it as logo.svg.", "needs": []},
        {"id": "poster", "app": "photocraft", "prompt": "Place logo.svg on a poster and save poster.png.", "needs": ["logo"]}
    ]);
    let (s, c) = crew_daemon(
        &[
            claude("coord-1", &plan(steps), true),
            claude_out_of_turns("vector-1", "Drawing the fox.", 80),
            claude("vector-1", "Logo saved as logo.svg.", true),
            claude("photo-1", "Poster saved as poster.png.", true),
            claude("coord-1", "Done: logo.svg and poster.png are in the session folder.", true),
        ],
        20,
    );
    let sent = send_both(&c, "A fox logo and a poster with it");
    let tasks = message(&c, &sent.session.id, &sent.task.id);
    assert_eq!(roles(&tasks), [("coordinator", None), ("step", Some("logo")), ("step", Some("poster")), ("merge", None)]);
    assert!(
        tasks.iter().all(|t| t.summary.state == TaskState::Done),
        "{:#?}",
        tasks.iter().map(|t| (&t.summary.crew_step, t.summary.state, &t.error)).collect::<Vec<_>>()
    );
    let logo = step(&tasks, "logo");
    // Done in the end, so no reason is left on it; what it used is both runs' (80 turns and 1).
    assert_eq!((logo.final_text.as_deref(), logo.summary.end_reason), (Some("Logo saved as logo.svg."), None));
    assert_eq!(logo.usage.as_ref().map(|u| u["turns"].clone()), Some(json!(81)), "{:?}", logo.usage);

    let runs = runs(&s);
    assert_eq!(runs.len(), 5, "{runs:#?}");
    // Its second run goes on in the same conversation, with CraftCrew's own words and no note.
    let again = runs.get(2).unwrap();
    assert_eq!(again["stdin"].as_str(), Some("Continue the task where you left off. At the end write a short summary."));
    assert_eq!(after(&again["argv"], "--resume").as_deref(), Some("vector-1"));
    // Sessions have their own turn limit.
    assert_eq!(after(&again["argv"], "--max-turns").as_deref(), Some("80"));
    // The poster got the logo's result, and the answer names both steps as done.
    let poster = run_with(&runs, "This is step `poster` of message 1");
    assert!(poster["stdin"].as_str().unwrap().contains("Logo saved as logo.svg."), "{poster}");
    let answer = run_with(&runs, "The steps of your plan have ended.");
    let prompt = answer["stdin"].as_str().unwrap();
    assert!(prompt.contains("### Step `logo` (VectorCraft) — done") && prompt.contains("### Step `poster` (PhotoCraft) — done"), "{prompt}");
    // One journal entry per part: the step is told once, as it ended.
    let journal = std::fs::read_to_string(Path::new(&sent.session.workdir).join("crew.md")).unwrap();
    assert_eq!(journal.matches("## Step logo of message 1 · ").count(), 1, "{journal}");
    assert!(!journal.contains("did not finish") && !journal.contains("maximum number of turns"), "{journal}");
}

/// The coordinator's instructions are those of its conversation's first message, so the apps of
/// a later message (their ids, their version folders) come in CraftCrew's note on that message:
/// it plans a step for an app the first message did not have.
#[test]
fn a_later_message_tells_the_coordinator_its_apps_by_id() {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    make_fake_app_bundle(&dir, CraftApp::PhotoCraft, "0.7.0").unwrap();
    make_fake_app_bundle(&dir, CraftApp::FilmCraft, "0.4.0").unwrap();
    answers(
        &s.tmp.path().join("answers"),
        &[
            claude("coord-1", "A poster first, then a short clip of it.", true),
            claude(
                "coord-1",
                &plan(json!([{"id": "clip", "app": "filmcraft", "prompt": "Cut a five second clip, save clip.mp4.", "needs": []}])),
                true,
            ),
            claude("film-1", "Clip saved as clip.mp4.", true),
            claude("coord-1", "Done: clip.mp4 is in the session folder.", true),
        ],
    );
    s.craftcrew(&["daemon", "--stop"]);
    let c = start(&s, 20, false);
    let sent = send_both(&c, "What would you make for the sale?");
    let sid = sent.session.id.clone();
    assert_eq!(roles(&message(&c, &sid, &sent.task.id)), [("coordinator", None)]);
    let next: SessionSent =
        c.call("sessions.send", &json!({"id": sid, "prompt": "Make the clip", "apps": ["photocraft", "filmcraft"], "agent": "claude"})).unwrap();
    let tasks = message(&c, &sid, &next.task.id);
    assert_eq!(roles(&tasks), [("coordinator", None), ("step", Some("clip")), ("merge", None)]);
    assert!(tasks.iter().all(|t| t.summary.state == TaskState::Done), "{:?}", tasks.iter().map(|t| &t.error).collect::<Vec<_>>());
    assert_eq!(step(&tasks, "clip").summary.apps, [CraftApp::FilmCraft]);

    let runs = runs(&s);
    // The conversation's instructions were written for the first message's apps.
    let first = run_with(&runs, "What would you make for the sale?");
    let system = std::fs::read_to_string(after(&first["argv"], "--append-system-prompt-file").unwrap()).unwrap();
    assert!(system.contains("The first message's apps: VectorCraft, PhotoCraft.") && system.contains("vectorcraft, photocraft"), "{system}");
    assert!(system.contains("CraftCrew's note on each\nmessage names them, each with its id"), "{system}");
    let note = first["stdin"].as_str().unwrap();
    assert!(note.contains("each with the id a step's `app` takes: VectorCraft (`vectorcraft`), PhotoCraft (`photocraft`)."), "{note}");
    // The second message goes on in that conversation; its note names its own apps and folders.
    let second = run_with(&runs, "Make the clip");
    assert_eq!(after(&second["argv"], "--resume").as_deref(), Some("coord-1"));
    let note = second["stdin"].as_str().unwrap();
    assert!(
        note.contains(
            "- The apps of this message, each with the id a step's `app` takes: PhotoCraft (`photocraft`), FilmCraft (`filmcraft`). Plan only \
             for these, whatever an earlier message had. Their results of this message go in `photocraft/v1`, `filmcraft/v1` of the session folder"
        ),
        "{note}"
    );
}

/// The session's last message as `sessions.answer` gives it, once `ready` says so.
fn answer_when(c: &Client, session: &str, what: &str, ready: impl Fn(&MessageAnswer) -> bool) -> MessageAnswer {
    let started = Instant::now();
    loop {
        let answer: MessageAnswer = c.call("sessions.answer", &json!({"id": session})).unwrap();
        if ready(&answer) {
            return answer;
        }
        assert!(started.elapsed() < Duration::from_secs(60), "{what}: {answer:#?}");
        std::thread::sleep(Duration::from_millis(40));
    }
}

/// Lets run `n` of the gated daemon's `claude` answer.
fn release(s: &Sandbox, n: usize) {
    std::fs::write(s.tmp.path().join(format!("go/{n:02}")), "").unwrap();
}

/// A part that has not started says what it waits for: a step of the plan — the steps it needs,
/// or its app while another step works in it — and a message in the queue — the app, and the
/// task that has it.
#[test]
fn a_part_that_waits_says_which_app_or_which_steps_it_waits_for() {
    let steps = json!([
        {"id": "logo", "app": "vectorcraft", "prompt": "Draw the logo, save logo.svg.", "needs": []},
        {"id": "icon", "app": "vectorcraft", "prompt": "Draw the icon, save icon.svg.", "needs": []},
        {"id": "poster", "app": "photocraft", "prompt": "Place both on a poster, save poster.png.", "needs": ["logo", "icon"]}
    ]);
    let runs = [
        claude("coord-1", &plan(steps), true),
        claude("vector-1", "Logo saved.", true),
        claude("vector-1", "Icon saved.", true),
        claude("photo-1", "Poster saved.", true),
        claude("coord-1", "Done: the poster is in the session folder.", true),
    ];
    // The plan is made; the first step, and then the second, works for as long as the test wants.
    let (s, c) = gated_daemon(&runs, &[2, 3]);
    let sent = send_both(&c, "A logo, an icon and a poster with both");
    let sid = sent.session.id.clone();
    // The part `name` of the message is at work: its task is made, and its agent runs.
    let works = |a: &MessageAnswer, name: &str| {
        a.progress.as_ref().is_some_and(|p| p.parts.iter().any(|part| part.name == name && part.task.is_some() && part.state == TaskState::Running))
    };
    // The state the test reads is waited for: the plan is done before the step's task is made,
    // and that task waits in the queue before it runs.
    let at_logo = answer_when(&c, &sid, "the first step works", |a| works(a, "step logo"));
    let progress = at_logo.progress.unwrap();
    assert!(at_logo.open && (progress.done, progress.total) == (0, 3), "{progress:?}");
    let [logo, icon, poster] = progress.parts.as_slice() else { panic!("{progress:?}") };
    let logo_task = step(&tasks_now(&c, &sid), "logo").summary.id.clone();
    assert_eq!(
        (logo.name.as_str(), logo.task.as_deref(), logo.app, logo.waits.as_ref()),
        ("step logo", Some(logo_task.as_str()), Some(CraftApp::VectorCraft), None)
    );
    assert!(logo.state == TaskState::Running && logo.idle_s.is_some() && !logo.stalled, "{logo:?}");
    // Not made yet: one step of an app at a time, and VectorCraft has the logo's.
    assert_eq!((icon.name.as_str(), icon.task.as_deref(), icon.state), ("step icon", None, TaskState::Queued));
    assert_eq!(icon.waits, Some(Waits::App { app: CraftApp::VectorCraft, by: Some(logo_task.clone()) }));
    assert_eq!(icon.line(), "step icon (VectorCraft): waits for VectorCraft (busy with another task)");
    assert_eq!(poster.waits, Some(Waits::Steps { ids: vec!["logo".into(), "icon".into()] }));
    assert_eq!(poster.line(), "step poster (PhotoCraft): waits for step logo, step icon");
    assert_eq!(progress.lines().first().map(String::as_str), Some("0 of 3 done"));
    // The terminal says it under the session.
    let listed = s.ok(&["session", "list"]);
    for line in [
        "        0 of 3 done\n",
        "        step logo (VectorCraft): working",
        "        step icon (VectorCraft): waits for VectorCraft (busy with another task)\n",
    ] {
        assert!(listed.contains(line), "{line}: {listed}");
    }

    // Another session's message for VectorCraft is in the queue behind it, and says so.
    let other: SessionSent =
        c.call("sessions.send", &json!({"prompt": "A banner", "apps": ["vectorcraft"], "agent": "claude", "mode": "single"})).unwrap();
    let waits = |a: &MessageAnswer| a.progress.as_ref().is_some_and(|p| p.parts.first().is_some_and(|part| part.waits.is_some()));
    let queued = answer_when(&c, &other.session.id, "its part waits", waits);
    let progress = queued.progress.unwrap();
    let [banner] = progress.parts.as_slice() else { panic!("{progress:?}") };
    assert_eq!((banner.task.as_deref(), banner.state, progress.total), (Some(other.task.id.as_str()), TaskState::Queued, 1));
    assert_eq!(banner.waits, Some(Waits::App { app: CraftApp::VectorCraft, by: Some(logo_task) }));
    assert_eq!(banner.line(), "message (VectorCraft): waits for VectorCraft (busy with another task)");
    let info: SessionInfo = c.call("sessions.get", &json!({"id": other.session.id})).unwrap();
    assert_eq!(info.summary.progress, Some(progress), "the session's summary has it too");
    // It never ran (the crew's answers stay the crew's).
    let _: TaskSummary = c.call("tasks.cancel", &json!({"id": other.task.id})).unwrap();

    // The logo is done: the icon is made and works (its run is held too, so that it is still at
    // work when the test reads it), the poster waits for it alone.
    release(&s, 2);
    let at_icon = answer_when(&c, &sid, "the second step works", |a| works(a, "step icon"));
    let progress = at_icon.progress.unwrap();
    assert_eq!((progress.done, progress.total), (1, 3), "{progress:?}");
    let names: Vec<(&str, bool, Option<&Waits>)> = progress.parts.iter().map(|p| (p.name.as_str(), p.task.is_some(), p.waits.as_ref())).collect();
    assert_eq!(names, [("step icon", true, None), ("step poster", false, Some(&Waits::Steps { ids: vec!["icon".into()] }))]);
    release(&s, 3);
    let ended = answered(&c, &sid);
    assert_eq!(ended.progress, Some(MessageProgress { done: 3, total: 3, parts: Vec::new() }));
}

/// A crew counts its steps: 1 of 3, 2 of 3, 3 of 3 — in `sessions.answer` and in the session's
/// pushes, as each step ends — and its plan and its answer are parts that are told, not counted.
#[test]
fn a_crew_of_three_steps_counts_them_as_they_end() {
    let steps = json!([
        {"id": "logo", "app": "vectorcraft", "prompt": "Draw the logo, save logo.svg.", "needs": []},
        {"id": "poster", "app": "photocraft", "prompt": "Place it on a poster, save poster.png.", "needs": ["logo"]},
        {"id": "sticker", "app": "vectorcraft", "prompt": "Make a sticker of the poster, save sticker.svg.", "needs": ["poster"]}
    ]);
    let runs = [
        claude("coord-1", &plan(steps), true),
        claude("vector-1", "Logo saved.", true),
        claude("photo-1", "Poster saved.", true),
        claude("vector-1", "Sticker saved.", true),
        claude("coord-1", "Done: all three are in the session folder.", true),
    ];
    let (s, c) = gated_daemon(&runs, &[1, 2, 3, 4, 5]);
    let listener = Client::connect(&s.socket()).unwrap();
    let pushes = listener.subscribe().unwrap();
    let sent = send_both(&c, "A logo, a poster and a sticker");
    let sid = sent.session.id.clone();
    let count = |a: &MessageAnswer| a.progress.as_ref().map(|p| (p.done, p.total));
    let parts = |a: &MessageAnswer| a.progress.as_ref().map(|p| p.parts.iter().map(|p| p.name.clone()).collect::<Vec<_>>()).unwrap_or_default();

    // The plan is being made: no steps to count yet.
    let planning = answer_when(&c, &sid, "planning", |a| parts(a) == ["plan"]);
    assert_eq!(count(&planning), Some((0, 0)));
    release(&s, 1);
    let first = answer_when(&c, &sid, "the plan is made", |a| count(a) == Some((0, 3)) && parts(a).len() == 3);
    assert_eq!(parts(&first), ["step logo", "step poster", "step sticker"]);
    for (run, done, left) in [(2, 1, vec!["step poster", "step sticker"]), (3, 2, vec!["step sticker"])] {
        release(&s, run);
        // The next step's task is made after the one before it ended: that is waited for too.
        let made = |a: &MessageAnswer| a.progress.as_ref().is_some_and(|p| p.parts.first().is_some_and(|part| part.task.is_some()));
        let now = answer_when(&c, &sid, "a step ended and the next is made", |a| count(a) == Some((done, 3)) && made(a));
        assert!(now.open && parts(&now) == left, "{now:#?}");
        assert_eq!(now.progress.unwrap().lines()[0], format!("{done} of 3 done"));
    }
    // Every step is done and the answer is still to come: 3 of 3, and not answered.
    release(&s, 4);
    let merging = answer_when(&c, &sid, "the answer is written", |a| count(a) == Some((3, 3)) && parts(a) == ["answer"]);
    assert!(merging.open && merging.text.is_none(), "{merging:#?}");
    release(&s, 5);
    let ended = answered(&c, &sid);
    assert_eq!(ended.progress, Some(MessageProgress { done: 3, total: 3, parts: Vec::new() }));
    assert_eq!(ended.text.as_deref(), Some("Done: all three are in the session folder."));

    // The session's pushes told the same: each count, in the order it was first told. (Two
    // threads may push at once — the scheduler that starts a step, the step that ends — so a
    // push made before a step ended may arrive after the one that counts it.)
    let mut told: Vec<(u32, u32)> = Vec::new();
    while let Ok(push) = pushes.recv_timeout(Duration::from_millis(500)) {
        if let Push::Session(summary) = push
            && summary.id == sid
            && let Some(p) = summary.progress
            && !told.contains(&(p.done, p.total))
        {
            told.push((p.done, p.total));
        }
    }
    assert_eq!(told, [(0, 0), (0, 3), (1, 3), (2, 3), (3, 3)]);
}

const TWO_STEPS: &str = r#"[
    {"id": "logo", "app": "vectorcraft", "prompt": "Draw a fox logo and save it as logo.svg.", "needs": []},
    {"id": "poster", "app": "photocraft", "prompt": "Place logo.svg on a poster and save poster.png.", "needs": ["logo"]}
]"#;

const GO_ON: &str = "Continue the task where you left off. At the end write a short summary.";

/// The daemon stops while step 1 of 2 works, and starts again: it writes no end for the step, so
/// nothing is skipped and no answer is written over it; at the start the step goes on in its
/// conversation, the second step runs with its result, and the message has its one answer.
#[test]
fn a_daemon_that_stops_under_a_step_goes_on_with_the_message_at_its_next_start() {
    let steps: Value = serde_json::from_str(TWO_STEPS).unwrap();
    let (s, c) = gated_daemon(
        &[
            claude("coord-1", &plan(steps), true),
            // Stopped in the middle: it has said which session it is, and no more.
            claude("vector-1", "Never said.", true),
            claude("vector-1", "Logo saved as logo.svg.", true),
            claude("photo-1", "Poster saved as poster.png.", true),
            claude("coord-1", "Done: logo.svg and poster.png are in the session folder.", true),
        ],
        &[2],
    );
    let sent = send_both(&c, "A fox logo and a poster with it");
    let sid = sent.session.id.clone();
    let tasks = wait_tasks(&c, &sid, "the logo at work", |tasks| tasks.iter().any(|t| t.session_id.as_deref() == Some("vector-1")));
    let logo = step(&tasks, "logo").summary.id.clone();
    drop(c);
    s.ok(&["daemon", "--stop"]);

    // As the daemon left it: the step still "works", and the message has not moved.
    let db = Db::open(s.home().join("craftcrew.db")).unwrap();
    let left = db.with(|c| session_tasks(c, &sid)).unwrap();
    assert_eq!(
        left.iter().map(|t| (t.crew_role.as_deref(), t.state)).collect::<Vec<_>>(),
        [(Some("coordinator"), TaskState::Done), (Some("step"), TaskState::Running)],
        "no end written for the step, nothing skipped, no answer"
    );
    drop(db);

    let c = start(&s, 20, true);
    let tasks = message(&c, &sid, &sent.task.id);
    assert_eq!(roles(&tasks), [("coordinator", None), ("step", Some("logo")), ("step", Some("poster")), ("merge", None)]);
    assert!(
        tasks.iter().all(|t| t.summary.state == TaskState::Done),
        "{:#?}",
        tasks.iter().map(|t| (&t.summary.crew_step, t.summary.state, &t.error)).collect::<Vec<_>>()
    );
    let done = step(&tasks, "logo");
    assert_eq!(done.summary.id, logo, "the same task went on");
    assert_eq!(
        (done.final_text.as_deref(), done.summary.end_reason, done.session_id.as_deref()),
        (Some("Logo saved as logo.svg."), None, Some("vector-1"))
    );
    let answer = answered(&c, &sid);
    assert_eq!(answer.text.as_deref(), Some("Done: logo.svg and poster.png are in the session folder."));

    let runs = runs(&s);
    assert_eq!(runs.len(), 5, "{runs:#?}");
    // The step's second run goes on in its conversation.
    let again = runs.get(2).unwrap();
    assert_eq!((again["stdin"].as_str(), after(&again["argv"], "--resume").as_deref()), (Some(GO_ON), Some("vector-1")));
    let poster = run_with(&runs, "This is step `poster` of message 1");
    assert!(poster["stdin"].as_str().unwrap().contains("Logo saved as logo.svg."), "{poster}");
    let prompt = run_with(&runs, "The steps of your plan have ended.");
    let prompt = prompt["stdin"].as_str().unwrap();
    assert!(prompt.contains("### Step `logo` (VectorCraft) — done") && prompt.contains("### Step `poster` (PhotoCraft) — done"), "{prompt}");
    // One journal entry per part, and none says the step was interrupted.
    let journal = std::fs::read_to_string(Path::new(&sent.session.workdir).join("crew.md")).unwrap();
    assert_eq!(journal.matches("## Step logo of message 1 · ").count(), 1, "{journal}");
    assert!(!journal.contains("interrupted") && !journal.contains("skipped"), "{journal}");
}

/// `tasks.resume` of a step that failed: its message is open again. The step goes on in its
/// conversation, the step that was skipped for it runs, and a new answer replaces the one written
/// over the failure; what happened before stays in the session's history.
#[test]
fn a_step_that_is_resumed_reopens_its_message() {
    let steps: Value = serde_json::from_str(TWO_STEPS).unwrap();
    let (s, c) = crew_daemon(
        &[
            claude("coord-1", &plan(steps), true),
            claude("vector-1", "VectorCraft did not answer.", false),
            claude("coord-1", "The logo was not finished, so there is no poster.", true),
            claude("vector-1", "Logo saved as logo.svg.", true),
            claude("photo-1", "Poster saved as poster.png.", true),
            claude("coord-1", "Done: logo.svg and poster.png are in the session folder.", true),
        ],
        20,
    );
    let sent = send_both(&c, "A fox logo and a poster with it");
    let sid = sent.session.id.clone();
    let tasks = message(&c, &sid, &sent.task.id);
    assert_eq!(roles(&tasks), [("coordinator", None), ("step", Some("logo")), ("step", Some("poster")), ("merge", None)]);
    let logo = step(&tasks, "logo").summary.id.clone();
    assert_eq!(step(&tasks, "logo").summary.state, TaskState::Failed);
    assert_eq!(step(&tasks, "poster").error.as_deref(), Some("skipped: step logo failed"));
    let first = answered(&c, &sid);
    assert_eq!(first.text.as_deref(), Some("The logo was not finished, so there is no poster."));

    let resumed: TaskSummary = c.call("tasks.resume", &json!({"id": logo})).unwrap();
    assert_eq!((resumed.state, resumed.end_reason), (TaskState::Queued, None));
    let answer = answered(&c, &sid);
    assert_eq!(answer.text.as_deref(), Some("Done: logo.svg and poster.png are in the session folder."), "{answer:#?}");
    assert_ne!(answer.task, first.task, "a new answer");
    let tasks = tasks_now(&c, &sid);
    // The skipped step and the first answer are still there; the step and the answer came again.
    assert_eq!(
        tasks.iter().map(|t| (t.summary.crew_role.as_deref().unwrap_or("-"), t.summary.crew_step.as_deref(), t.summary.state)).collect::<Vec<_>>(),
        [
            ("coordinator", None, TaskState::Done),
            ("step", Some("logo"), TaskState::Done),
            ("step", Some("poster"), TaskState::Cancelled),
            ("merge", None, TaskState::Done),
            ("step", Some("poster"), TaskState::Done),
            ("merge", None, TaskState::Done),
        ]
    );
    assert_eq!(tasks.last().map(|t| t.summary.id.clone()), answer.task);
    let runs = runs(&s);
    assert_eq!(runs.len(), 6, "{runs:#?}");
    let again = runs.get(3).unwrap();
    assert_eq!((again["stdin"].as_str(), after(&again["argv"], "--resume").as_deref()), (Some(GO_ON), Some("vector-1")));
    let prompt = runs.last().unwrap()["stdin"].as_str().unwrap();
    assert!(prompt.contains("### Step `logo` (VectorCraft) — done") && prompt.contains("### Step `poster` (PhotoCraft) — done"), "{prompt}");
    // The session is free again, and nothing more starts.
    let next: Result<SessionSent, _> = c.call("sessions.send", &json!({"id": sid, "prompt": "Thanks", "apps": ["vectorcraft"], "agent": "claude"}));
    assert!(next.is_ok(), "{next:?}");
}

/// A step of a message the session has gone on from is not resumed: its answer was built on. The
/// error says what does it instead.
#[test]
fn a_step_of_an_earlier_message_is_not_resumed() {
    let steps: Value = serde_json::from_str(TWO_STEPS).unwrap();
    let (s, c) = crew_daemon(
        &[
            claude("coord-1", &plan(steps), true),
            claude("vector-1", "VectorCraft did not answer.", false),
            claude("coord-1", "The logo was not finished, so there is no poster.", true),
            claude("vector-1", "A circle, saved as circle.svg.", true),
        ],
        20,
    );
    let sent = send_both(&c, "A fox logo and a poster with it");
    let sid = sent.session.id.clone();
    let tasks = message(&c, &sid, &sent.task.id);
    let logo = step(&tasks, "logo").summary.id.clone();
    let next: SessionSent =
        c.call("sessions.send", &json!({"id": sid, "prompt": "Just a circle", "apps": ["vectorcraft"], "agent": "claude"})).unwrap();
    wait_tasks(&c, &sid, "the second message", |tasks| tasks.iter().any(|t| t.summary.id == next.task.id && t.summary.state == TaskState::Done));

    let refused = c.call::<_, TaskSummary>("tasks.resume", &json!({"id": logo})).unwrap_err().to_string();
    assert!(
        refused.contains(&format!("task {logo} is a step of message 1 of its session, and the session has gone on since (message 2)")),
        "{refused}"
    );
    assert!(refused.contains(&format!("`craftcrew session send --id {sid} \"…\"`")), "{refused}");
    // Nothing changed: the step is as it ended, and nothing ran.
    assert_eq!(step(&tasks_now(&c, &sid), "logo").summary.state, TaskState::Failed);
    assert_eq!(runs(&s).len(), 4);
}

/// `sessions.auto_continue = 0`: as it was before: the step fails, what needs it is skipped, and
/// the answer is written about what there is. The task says why it ended.
#[test]
fn with_auto_continue_off_a_step_out_of_turns_fails() {
    let steps = json!([
        {"id": "logo", "app": "vectorcraft", "prompt": "Draw a logo.", "needs": []},
        {"id": "poster", "app": "photocraft", "prompt": "Place logo.svg.", "needs": ["logo"]}
    ]);
    let (s, c) = crew_daemon(
        &[
            claude("coord-1", &plan(steps), true),
            claude_out_of_turns("vector-1", "Drawing the fox.", 80),
            claude("coord-1", "The logo was not finished, so there is no poster.", true),
        ],
        10,
    );
    s.ok(&["config", "set", "sessions.auto_continue", "0"]);
    let sent = send_both(&c, "A logo and a poster");
    let tasks = message(&c, &sent.session.id, &sent.task.id);
    let logo = step(&tasks, "logo");
    assert_eq!((logo.summary.state, logo.summary.end_reason), (TaskState::Failed, Some(EndReason::OutOfTurns)));
    let why = logo.error.as_deref().unwrap();
    assert!(why.starts_with("The agent used up its maximum number of turns (80) before finishing. What it did so far stays"), "{why}");
    assert!(why.contains(&format!("`craftcrew resume {}`", logo.summary.id)) && why.contains("`sessions.max_turns`"), "{why}");
    let poster = step(&tasks, "poster");
    assert_eq!((poster.summary.state, poster.error.as_deref()), (TaskState::Cancelled, Some("skipped: step logo failed")));
    assert_eq!(poster.summary.end_reason, Some(EndReason::Cancelled));
    let merge = tasks.last().unwrap();
    assert_eq!((merge.summary.crew_role.as_deref(), merge.summary.state), (Some("merge"), TaskState::Done));
    assert_eq!(runs(&s).len(), 3, "the step ran once");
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

/// The steps are running at once.
fn both_steps_running(c: &Client, session: &str) {
    let started = Instant::now();
    loop {
        let info: SessionInfo = c.call("sessions.get", &json!({"id": session})).unwrap();
        let running = info
            .messages
            .iter()
            .filter(|m| m.task.summary.crew_role.as_deref() == Some("step") && m.task.summary.state == TaskState::Running)
            .count();
        if running == 2 {
            return;
        }
        assert!(started.elapsed() < Duration::from_secs(30), "the steps did not start");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// "Stop all" with a crew at work: the message is cancelled as a whole, through its coordinator.
/// Its steps cancelled one by one would end it, and the crew would write its answer over them.
#[test]
fn cancel_all_leaves_no_answer_of_a_crew_in_the_queue() {
    let steps = json!([
        {"id": "logo", "app": "vectorcraft", "prompt": "Draw a logo.", "needs": []},
        {"id": "photo", "app": "photocraft", "prompt": "Retouch the photo.", "needs": []}
    ]);
    let (s, c) = crew_daemon(
        &[claude("coord-1", &plan(steps), true), claude("a-1", "Done.", true), claude("b-1", "Done.", true), claude("x-1", "OK", true)],
        700,
    );
    let sent = send_both(&c, "A logo and a photo");
    both_steps_running(&c, &sent.session.id);
    let all: Vec<Value> = c.call("tasks.cancel_all", &json!({})).unwrap();
    assert_eq!(all.len(), 2, "the two steps that were open: {all:#?}");
    let tasks = message(&c, &sent.session.id, &sent.task.id);
    assert_eq!(roles(&tasks), [("coordinator", None), ("step", Some("logo")), ("step", Some("photo"))], "no answer after Stop all");
    assert!(tasks.iter().all(|t| t.summary.state == TaskState::Cancelled), "{:?}", tasks.iter().map(|t| t.summary.state).collect::<Vec<_>>());
    // Nothing waits, and nothing starts later: the three runs that started are all there were.
    std::thread::sleep(Duration::from_millis(1500));
    let open: Vec<Value> = c.call("tasks.list", &json!({})).unwrap();
    let open: Vec<&Value> = open.iter().filter(|t| !matches!(t["state"].as_str(), Some("cancelled" | "done" | "failed"))).collect();
    assert!(open.is_empty(), "{open:#?}");
    let started = runs(&s);
    assert!(started.len() <= 3, "the plan and the two steps at most: {started:#?}");
    assert!(
        !started.iter().any(|r| r["stdin"].as_str().is_some_and(|x| x.contains("The steps of your plan have ended."))),
        "no answer was asked for"
    );
    // The session is free again.
    let next: Result<SessionSent, _> =
        c.call("sessions.send", &json!({"id": sent.session.id, "prompt": "Just the logo", "apps": ["vectorcraft"], "agent": "claude"}));
    assert!(next.is_ok(), "{next:?}");
}

/// Two steps work at once, each in its own app: each one's journal entry and each file's task in
/// the manifest are its own, though both were written while both steps ran.
#[test]
fn steps_working_at_once_do_not_list_each_others_version_folders() {
    let steps = json!([
        {"id": "logo", "app": "vectorcraft", "prompt": "Draw a logo.", "needs": []},
        {"id": "photo", "app": "photocraft", "prompt": "Retouch the photo.", "needs": []}
    ]);
    let (s, c) = crew_daemon(
        &[
            claude("coord-1", &plan(steps), true),
            claude("a-1", "Done.", true),
            claude("b-1", "Done.", true),
            claude("coord-1", "Both are made.", true),
        ],
        400,
    );
    let sent = send_both(&c, "A logo and a photo");
    both_steps_running(&c, &sent.session.id);
    let folder = std::path::PathBuf::from(&sent.session.workdir);
    let started = Instant::now();
    while !(folder.join("vectorcraft/v1").is_dir() && folder.join("photocraft/v1").is_dir()) {
        assert!(started.elapsed() < Duration::from_secs(30), "the steps' folders were not made");
        std::thread::sleep(Duration::from_millis(10));
    }
    std::fs::write(folder.join("vectorcraft/v1/logo.svg"), "<svg/>").unwrap();
    std::fs::write(folder.join("photocraft/v1/photo.jpg"), "jpg").unwrap();
    let tasks = message(&c, &sent.session.id, &sent.task.id);
    assert!(tasks.iter().all(|t| t.summary.state == TaskState::Done), "{:?}", tasks.iter().map(|t| t.summary.state).collect::<Vec<_>>());
    let (logo, photo) = (step(&tasks, "logo"), step(&tasks, "photo"));

    let journal = std::fs::read_to_string(folder.join("crew.md")).unwrap();
    let entry = |id: &str| {
        let from = journal.find(&format!("<!-- craftcrew task {id} -->")).unwrap_or_else(|| panic!("no entry of {id}: {journal}"));
        let rest = &journal[from..];
        let files = rest.find("**Files:**").unwrap();
        rest[files..].lines().next().unwrap().to_owned()
    };
    assert_eq!(entry(&logo.summary.id), "**Files:** `vectorcraft/v1/logo.svg`");
    assert_eq!(entry(&photo.summary.id), "**Files:** `photocraft/v1/photo.jpg`");
    // The plan and the answer made nothing.
    assert_eq!(entry(&sent.task.id), "**Files:** none");

    let results: craftcrew_proto::results::SessionResults =
        c.call("sessions.results", &json!({"id": sent.session.id, "message": logo.summary.id})).unwrap();
    let m = &results.manifests[0];
    assert_eq!(m.message, 1, "one manifest for the whole message");
    assert_eq!(m.tasks.len(), 4, "the plan, both steps, the answer: {:?}", m.tasks);
    assert_eq!(
        m.files.iter().map(|f| (f.path.as_str(), f.task.as_deref())).collect::<Vec<_>>(),
        [("photocraft/v1/photo.jpg", Some(photo.summary.id.as_str())), ("vectorcraft/v1/logo.svg", Some(logo.summary.id.as_str())),]
    );
    // The answer is asked for with each step's own files.
    let merge = run_with(&runs(&s), "The steps of your plan have ended.");
    let asked = merge["stdin"].as_str().unwrap();
    assert!(
        asked.contains("Files it made or changed: `vectorcraft/v1/logo.svg`\n")
            && asked.contains("Files it made or changed: `photocraft/v1/photo.jpg`\n"),
        "{asked}"
    );
}
