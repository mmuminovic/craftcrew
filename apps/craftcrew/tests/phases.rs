//! Work in phases end to end ("Plan first", `crate::phases` of the daemon): the plan with no app,
//! checked (one more try when it is not valid), approved, improved or declined; each phase a
//! message of its own with its report in `phases/NN-<id>/report-v<K>.md`, approved (locked by the
//! hashes of its files), improved (a new version) or declined (its folders to `_declined/`); a
//! locked file that changed is reported; the session refuses plain messages meanwhile; every step
//! is in `crew.md`. `fake-agent` answers each run with the next fixture of `FAKE_FIXTURE_DIR`.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use common::{Sandbox, sandbox_with_apps};
use craftcrew_ipc::Client;
use craftcrew_proto::ipc::{PhasePartKind, ProjectInfo, SessionSent, TaskInfo};
use craftcrew_proto::{CraftApp, PermissionMode, PhaseState, ProjectState, TaskState};
use craftcrew_testkit::make_fake_app_bundle;
use serde_json::{Value, json};

/// One run of `claude -p --output-format stream-json`: its session, its answer, whether it
/// succeeded (otherwise `text` is its error).
fn claude(session: &str, text: &str, ok: bool) -> String {
    let usage = json!({"input_tokens": 3, "cache_creation_input_tokens": 0, "cache_read_input_tokens": 9000, "output_tokens": 40, "service_tier": "standard"});
    let lines = [
        json!({"type": "system", "subtype": "init", "cwd": "/tmp", "session_id": session, "tools": ["Read"], "mcp_servers": [], "model": "claude-opus-5-5",
            "permissionMode": "default", "apiKeySource": "none", "claude_code_version": "2.1.296", "output_style": "default", "uuid": "0e1f2a3b-4c5d-4e6f-8a9b-0c1d2e3f4a5b"}),
        json!({"type": "assistant", "message": {"model": "claude-opus-5-5", "id": "msg_01Phase", "type": "message", "role": "assistant",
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

/// A plan answer: a line for people, then the block.
fn plan(phases: Value) -> String {
    format!(
        "Here is the plan in {} phases.\n\n```craftcrew-plan\n{}\n```",
        phases.as_array().map_or(0, Vec::len),
        json!({"brief": "A fox logo and a poster", "phases": phases, "missing": ["The real logo"], "assumptions": ["Orange"]})
    )
}

fn phase(id: &str, apps: &[&str], needs: &[&str]) -> Value {
    json!({"id": id, "title": format!("The {id}"), "deliverable": format!("{id}.png"), "review": "Look at it", "done": ["It is there"],
        "apps": apps, "needs": needs, "preview": format!("{id}.png")})
}

/// A phase's answer with its report.
fn report(summary: &str, files: &[&str]) -> String {
    format!(
        "{summary}\n\n```craftcrew-phase\n{}\n```",
        json!({"summary": summary, "done": ["It is there"], "not_done": [], "files": files, "previews": [], "notes": []})
    )
}

/// A sandbox with VectorCraft and PhotoCraft, whose `claude` answers `runs` one after the other,
/// each line after `delay_ms`. Run `n` (from 1) answers only while `go/NN` is there
/// (`FAKE_WAIT_FILE`): [`hold`] takes it away before the run starts, [`release`] puts it back, so
/// a test does something while the agent "works" without racing its delay.
fn phases_daemon(runs: &[String], delay_ms: u64) -> (Sandbox, Client) {
    let s = phases_sandbox(runs);
    let c = start(&s, delay_ms, 0);
    (s, c)
}

/// The sandbox of [`phases_daemon`], with no daemon running yet ([`start`]).
fn phases_sandbox(runs: &[String]) -> Sandbox {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    make_fake_app_bundle(&dir, CraftApp::PhotoCraft, "0.7.0").unwrap();
    answers(&s.tmp.path().join("answers"), runs);
    std::fs::create_dir_all(s.tmp.path().join("go")).unwrap();
    for n in 1..=runs.len() {
        release(&s, n);
    }
    s.craftcrew(&["daemon", "--stop"]);
    s
}

/// Starts the sandbox's daemon (none runs), whose `claude` goes on with the answers left. A run
/// says `lines_first` lines of its answer before it waits for its `go/NN` (`FAKE_WAIT_AFTER`):
/// with 1 it has said which session it is, so a run that is held is in the middle of its work.
fn start(s: &Sandbox, delay_ms: u64, lines_first: usize) -> Client {
    let out = s
        .command(&["daemon"])
        .env("FAKE_ARGS_OUT", s.tmp.path().join("args.jsonl"))
        .env("FAKE_FIXTURE_DIR_CLAUDE", s.tmp.path().join("answers"))
        .env("FAKE_DELAY_MS_CLAUDE", delay_ms.to_string())
        .env("FAKE_WAIT_FILE_CLAUDE", s.tmp.path().join("go/{run}"))
        .env("FAKE_WAIT_AFTER_CLAUDE", lines_first.to_string())
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    Client::connect(&s.socket()).unwrap().with_timeout(Duration::from_secs(60))
}

/// The task `id` once its agent has said which session it is.
fn at_work(c: &Client, id: &str, session: &str) {
    let started = Instant::now();
    while task(c, id).session_id.as_deref() != Some(session) {
        assert!(started.elapsed() < Duration::from_secs(30), "task {id} never started {session}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// The file run `n` of the sandbox's `claude` waits for.
fn gate(s: &Sandbox, n: usize) -> PathBuf {
    s.tmp.path().join(format!("go/{n:02}"))
}

/// Run `n` (not started yet) will wait until [`release`].
fn hold(s: &Sandbox, n: usize) {
    std::fs::remove_file(gate(s, n)).unwrap();
}

/// Run `n` may answer.
fn release(s: &Sandbox, n: usize) {
    std::fs::write(gate(s, n), "").unwrap();
}

fn send_plan_first(c: &Client, mode: &str) -> SessionSent {
    c.call(
        "sessions.send",
        &json!({"prompt": "A fox logo and a poster with it", "apps": ["vectorcraft", "photocraft"], "agent": "claude", "mode": mode, "plan_first": true}),
    )
    .unwrap()
}

fn project(c: &Client, session: &str) -> ProjectInfo {
    let p: Option<ProjectInfo> = c.call("phases.get", &json!({"session": session})).unwrap();
    p.expect("the session has a project")
}

/// The project once `ready` says so.
fn wait(c: &Client, session: &str, what: &str, ready: impl Fn(&ProjectInfo) -> bool) -> ProjectInfo {
    let started = Instant::now();
    loop {
        let p = project(c, session);
        if ready(&p) {
            return p;
        }
        assert!(started.elapsed() < Duration::from_secs(60), "{what}: {p:#?}");
        std::thread::sleep(Duration::from_millis(40));
    }
}

fn state_is(state: ProjectState) -> impl Fn(&ProjectInfo) -> bool {
    move |p| p.state == state
}

fn decide(c: &Client, session: &str, target: Value, decision: &str, comment: Option<&str>) -> Result<ProjectInfo, String> {
    c.call("phases.decide", &json!({"session": session, "target": target, "decision": decision, "comment": comment})).map_err(|e| e.to_string())
}

fn plain_send(c: &Client, session: &str) -> Result<SessionSent, String> {
    c.call("sessions.send", &json!({"id": session, "prompt": "Something else", "apps": ["vectorcraft"], "agent": "claude"}))
        .map_err(|e| e.to_string())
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

fn system_prompt(run: &Value) -> String {
    std::fs::read_to_string(after(&run["argv"], "--append-system-prompt-file").unwrap()).unwrap()
}

fn task(c: &Client, id: &str) -> TaskInfo {
    c.call("tasks.get", &json!({"id": id})).unwrap()
}

/// Writes `name` in `folder/dir` as soon as the folder is there (made before the agent starts),
/// while the phase's agent works.
fn write_when_there(folder: &Path, dir: &str, name: &str) -> PathBuf {
    let started = Instant::now();
    while !folder.join(dir).is_dir() {
        assert!(started.elapsed() < Duration::from_secs(30), "{dir} never appeared");
        std::thread::sleep(Duration::from_millis(10));
    }
    let file = folder.join(dir).join(name);
    std::fs::write(&file, name).unwrap();
    file
}

#[test]
fn a_plan_then_its_phases_one_by_one() {
    let phases = json!([phase("brief", &[], &[]), phase("poster", &["photocraft"], &["brief"])]);
    let (s, c) = phases_daemon(
        &[
            claude("plan-1", &plan(phases), true),
            claude("work-1", &report("The brief is in assets/brief.md.", &["assets/brief.md"]), true),
            claude("work-2", &report("The poster is in photocraft/v1.", &[]), true),
            claude("work-3", "Something else, done.", true),
        ],
        20,
    );
    let sent = send_plan_first(&c, "single");
    let sid = sent.session.id.clone();
    let folder = PathBuf::from(&sent.session.workdir);
    // The plan works in no app and only reads.
    assert_eq!((sent.task.apps.len(), sent.task.permission), (0, PermissionMode::Read));
    let hub: Value = c.call("hub.list", &json!({"task_id": sent.task.id})).unwrap();
    let names: Vec<&str> = hub["tools"].as_array().unwrap().iter().filter_map(|t| t["name"].as_str()).collect();
    assert_eq!(
        names,
        ["apps_list", "workspace_info", "transcribe", "image_info", "images_batch", "media_tools", "media_run", "media_job"],
        "and the tools that need no app: speech to text, image files and the media tools"
    );
    assert_eq!(sent.session.project.as_ref().map(|p| p.state), Some(ProjectState::Planning));

    let p = wait(&c, &sid, "the plan", state_is(ProjectState::PlanReview));
    let plan_info = p.plan.as_ref().unwrap();
    assert_eq!(plan_info.phases.iter().map(|ph| ph.id.as_str()).collect::<Vec<_>>(), ["brief", "poster"]);
    assert_eq!(p.phases.iter().map(|ph| (ph.n, ph.state)).collect::<Vec<_>>(), [(1, PhaseState::Pending), (2, PhaseState::Pending)]);
    let plan_md = std::fs::read_to_string(folder.join("plan.md")).unwrap();
    assert!(plan_md.starts_with("Here is the plan in 2 phases.") && plan_md.contains("```craftcrew-plan"), "{plan_md}");
    let planner = system_prompt(&run_with(&runs(&s), "A fox logo and a poster with it"));
    assert!(planner.contains("you plan the work in phases") && planner.contains("The apps the phases may use: VectorCraft, PhotoCraft"), "{planner}");
    // It is told how much fits in a phase: the turns each phase gets.
    assert!(planner.contains("**A phase has a budget.**") && planner.contains("at most 80 turns") && !planner.contains("{max_turns}"), "{planner}");
    // (A plain message now is talk about the plan: `talk_while_a_decision_waits`.)
    assert!(decide(&c, &sid, json!(1), "approve", None).unwrap_err().contains("decide on the plan first"));
    // The plan's task carries what it is, so nothing has to read it off its prompt.
    assert_eq!(sent.task.phase.as_ref().map(|part| (part.kind, part.project.as_str())), Some((PhasePartKind::Plan, p.id.as_str())));

    // Approving the plan starts phase 1.
    let p = decide(&c, &sid, json!("plan"), "approve", None).unwrap();
    assert_eq!((p.state, p.current), (ProjectState::Running, Some(1)));
    let p = wait(&c, &sid, "phase 1", state_is(ProjectState::PhaseReview));
    let first = p.phases.first().unwrap();
    assert_eq!((first.state, first.iteration), (PhaseState::Review, 1));
    assert_eq!(first.report.as_ref().map(|r| r.summary.as_str()), Some("The brief is in assets/brief.md."));
    assert_eq!(first.report_file.as_deref(), Some("phases/01-brief/report-v1.md"));
    let report_md = std::fs::read_to_string(folder.join("phases/01-brief/report-v1.md")).unwrap();
    assert!(report_md.starts_with("# Phase 01 · brief — The brief (v1)\n\nThe brief is in assets/brief.md.\n"), "{report_md}");
    assert!(report_md.contains("## Not done\n\nNothing."), "{report_md}");
    let phase1 = task(&c, first.task.as_deref().unwrap());
    assert!(phase1.summary.apps.is_empty(), "no app in the plan: the phase only writes");
    assert_eq!(phase1.summary.phase.as_ref().map(|part| (part.kind, part.n, part.run)), Some((PhasePartKind::Phase, 1, 1)));
    let run1 = run_with(&runs(&s), "This is phase 1 of 2");
    let prompt1 = run1["stdin"].as_str().unwrap();
    assert!(prompt1.contains("Do this\nphase, and only this phase.") && prompt1.contains("- Deliverable: brief.png"), "{prompt1}");
    // A phase does not ask, and it has what the user asked for, in their words.
    assert!(prompt1.contains("nobody answers questions while it runs") && prompt1.contains("- Apps: none (this phase works in no app"), "{prompt1}");
    assert!(prompt1.contains("## What the user asked for") && prompt1.contains("> A fox logo and a poster with it\n"), "{prompt1}");
    assert!(prompt1.contains("- This is work to do now, not talk."), "its note: {prompt1}");
    assert!(c.call::<_, ProjectInfo>("phases.start_next", &json!({"session": sid})).unwrap_err().to_string().contains("decide on phase 1 first"));
    assert!(decide(&c, &sid, json!(1), "improve", None).unwrap_err().contains("improve needs a comment"));
    assert!(decide(&c, &sid, json!(2), "approve", None).unwrap_err().contains("phase 2 (poster) has not run yet"));

    // Approved, it is locked by the hashes of its files.
    std::fs::create_dir_all(folder.join("assets")).unwrap();
    std::fs::write(folder.join("assets/brief.md"), "the brief").unwrap();
    let p = decide(&c, &sid, json!(1), "approve", None).unwrap();
    assert_eq!((p.state, p.next, p.phases.first().map(|ph| ph.state)), (ProjectState::PhaseReview, Some(2), Some(PhaseState::Approved)));
    assert_eq!(p.phases.first().unwrap().locked, ["assets/brief.md"]);
    assert!(decide(&c, &sid, json!(1), "approve", None).unwrap_err().contains("approved already"));
    // Someone changes a locked file before the next phase.
    std::fs::write(folder.join("assets/brief.md"), "changed").unwrap();

    let p: ProjectInfo = c.call("phases.start_next", &json!({"session": sid})).unwrap();
    assert_eq!((p.state, p.current), (ProjectState::Running, Some(2)));
    let p = wait(&c, &sid, "phase 2", state_is(ProjectState::PhaseReview));
    let second = p.phases.get(1).unwrap();
    assert_eq!(second.report.as_ref().unwrap().notes, ["Locked file changed: assets/brief.md"]);
    let phase2 = task(&c, second.task.as_deref().unwrap());
    assert_eq!(phase2.summary.apps, [CraftApp::PhotoCraft], "the phase's own apps");
    assert_eq!(phase2.summary.fresh_reason.as_deref(), Some("phase"), "a phase starts a fresh conversation");
    let run2 = run_with(&runs(&s), "This is phase 2 of 2");
    assert_eq!(after(&run2["argv"], "--resume"), None);
    let prompt2 = run2["stdin"].as_str().unwrap();
    assert!(prompt2.contains("### Phase 01 `brief` — The brief (approved, v1)\n\nThe brief is in assets/brief.md."), "{prompt2}");
    assert!(prompt2.contains("## Locked files") && prompt2.contains("- `assets/brief.md`"), "{prompt2}");

    let p = decide(&c, &sid, json!(2), "approve", Some("Nice")).unwrap();
    assert_eq!(p.state, ProjectState::Done);
    // The journal has the plan, each phase and each decision.
    let journal = std::fs::read_to_string(folder.join("crew.md")).unwrap();
    for heading in [
        "## Plan (v1) · ",
        "· approved by the user",
        "## Phase 01 brief (v1) · ",
        "## Phase 02 poster (v1) · ",
        "**Comment:** Nice",
        "`assets/brief.md`",
    ] {
        assert!(journal.contains(heading), "{heading}: {journal}");
    }
    // Over: the session takes plain messages again once its messages go as work (Plan first stays
    // the session's choice until a message changes it).
    let next: SessionSent = c
        .call("sessions.send", &json!({"id": sid, "prompt": "Something else", "apps": ["vectorcraft"], "agent": "claude", "plan_first": false}))
        .unwrap();
    assert_eq!(next.session.project.as_ref().map(|p| p.state), Some(ProjectState::Done));
    assert!(next.task.phase.is_none() && !next.session.settings.plan_first);
}

/// A plan block that cannot be used. (Words with no block are not a plan that is not valid: the
/// planner answered the user.)
const NO_PHASES: &str = "Here.\n\n```craftcrew-plan\n{\"brief\": \"Nothing\", \"phases\": []}\n```";

#[test]
fn a_plan_that_is_not_valid_gets_one_more_try_and_a_declined_plan_ends() {
    let phases = json!([phase("brief", &[], &[]), phase("poster", &["photocraft"], &["brief"])]);
    let corrected = format!("```craftcrew-plan\n{}\n```", json!({"brief": "Fixed", "phases": phases}));
    let (s, c) = phases_daemon(&[claude("plan-1", NO_PHASES, true), claude("plan-1", &corrected, true), claude("other", "Done.", true)], 20);
    let sent = send_plan_first(&c, "single");
    let sid = sent.session.id.clone();
    let folder = PathBuf::from(&sent.session.workdir);
    let p = wait(&c, &sid, "the corrected plan", state_is(ProjectState::PlanReview));
    assert_eq!(p.plan.as_ref().map(|pl| pl.brief.as_str()), Some("Fixed"));
    assert_ne!(p.plan_task.as_deref(), Some(sent.task.id.as_str()), "the retry is the plan's task now");
    let retry = run_with(&runs(&s), "The plan was not valid");
    assert_eq!(
        retry["stdin"].as_str(),
        Some("The plan was not valid: the plan has 0 phases; it needs 1 to 12. Answer with the corrected block only.")
    );
    assert_eq!(after(&retry["argv"], "--resume").as_deref(), Some("plan-1"), "in the plan's conversation");
    // An answer that was only the block: `plan.md` for people, with the block.
    let plan_md = std::fs::read_to_string(folder.join("plan.md")).unwrap();
    assert!(plan_md.starts_with("# Plan\n\nPlan: Fixed\n") && plan_md.contains("```craftcrew-plan\n{"), "{plan_md}");

    let p = decide(&c, &sid, json!("plan"), "decline", None).unwrap();
    assert_eq!(p.state, ProjectState::Declined);
    assert!(!folder.join("plan.md").exists());
    assert!(std::fs::read_to_string(folder.join("_declined/plan-v1.md")).unwrap().contains("```craftcrew-plan"));
    assert!(decide(&c, &sid, json!("plan"), "approve", None).unwrap_err().contains("is over (declined)"));
    plain_send(&c, &sid).unwrap();
}

#[test]
fn a_plan_not_valid_twice_fails_the_project() {
    let later = json!([phase("brief", &[], &["poster"]), phase("poster", &[], &[])]);
    let (_s, c) = phases_daemon(&[claude("plan-1", NO_PHASES, true), claude("plan-1", &plan(later), true), claude("other", "Done.", true)], 20);
    let sent = send_plan_first(&c, "single");
    let sid = sent.session.id.clone();
    let p = wait(&c, &sid, "the failed plan", state_is(ProjectState::Failed));
    let error = p.error.unwrap();
    assert!(error.contains("not valid twice") && error.contains("phase `brief`: needs `poster`, which comes later"), "{error}");
    assert!(p.phases.is_empty());
    plain_send(&c, &sid).unwrap();
}

#[test]
fn improve_decline_and_a_failed_phase_in_an_app_lane() {
    let phases = json!([phase("logo", &["vectorcraft"], &[])]);
    let (s, c) = phases_daemon(
        &[
            claude("plan-1", &plan(phases), true),
            claude("vector-1", &report("A fox logo.", &[]), true),
            claude("vector-1", &report("The logo, red.", &[]), true),
            claude("vector-2", "the agent stopped", false),
            claude("vector-3", "Here it is, but no report.", true),
            claude("vector-4", &report("Again.", &[]), true),
            claude("other", "Done.", true),
            claude("other", "Done.", true),
        ],
        20,
    );
    // Runs 2 and 3 answer once their file is saved, run 6 never: it is cancelled while it works.
    for run in [2, 3, 6] {
        hold(&s, run);
    }
    let sent = send_plan_first(&c, "per_app");
    let sid = sent.session.id.clone();
    let folder = PathBuf::from(&sent.session.workdir);
    wait(&c, &sid, "the plan", state_is(ProjectState::PlanReview));

    // v1, in VectorCraft's lane: the agent saves into vectorcraft/v1.
    decide(&c, &sid, json!("plan"), "approve", None).unwrap();
    write_when_there(&folder, "vectorcraft/v1", "logo.svg");
    release(&s, 2);
    let p = wait(&c, &sid, "v1", state_is(ProjectState::PhaseReview));
    let v1 = task(&c, p.phases[0].task.as_deref().unwrap());
    assert_eq!((v1.summary.apps.as_slice(), v1.summary.crew_role.as_deref()), (&[CraftApp::VectorCraft][..], None), "its app's lane");

    // Improve: v2 goes on with v1's conversation, with the comment and the report before.
    let p = decide(&c, &sid, json!(1), "improve", Some("Make it red")).unwrap();
    assert_eq!((p.state, p.phases[0].iteration), (ProjectState::Running, 2));
    write_when_there(&folder, "vectorcraft/v2", "logo.svg");
    release(&s, 3);
    let p = wait(&c, &sid, "v2", state_is(ProjectState::PhaseReview));
    assert_eq!(p.phases[0].report_file.as_deref(), Some("phases/01-logo/report-v2.md"));
    assert!(folder.join("phases/01-logo/report-v1.md").is_file(), "the report before stays");
    let run2 = run_with(&runs(&s), "## The user's changes (run v2)");
    assert_eq!(after(&run2["argv"], "--resume").as_deref(), Some("vector-1"));
    assert!(run2["stdin"].as_str().unwrap().contains("asked: Make it red\n\nIts report:\n\nA fox logo."), "{}", run2["stdin"]);

    // Decline: v2's folder goes to _declined, nothing deleted.
    let p = decide(&c, &sid, json!(1), "decline", None).unwrap();
    assert_eq!(p.phases[0].state, PhaseState::Declined);
    assert!(folder.join("_declined/vectorcraft/v2/logo.svg").is_file() && !folder.join("vectorcraft/v2").exists());
    assert!(folder.join("vectorcraft/v1/logo.svg").is_file());
    assert!(decide(&c, &sid, json!(1), "approve", None).unwrap_err().contains("was declined"));

    // Improve after a decline starts over, fresh, in the next version (no clash with the declined v2).
    decide(&c, &sid, json!(1), "improve", Some("Start again, simpler")).unwrap();
    let p = wait(&c, &sid, "v3", state_is(ProjectState::PhaseReview));
    assert_eq!((p.phases[0].state, p.phases[0].iteration), (PhaseState::Failed, 3), "its task failed");
    assert!(p.phases[0].report.as_ref().unwrap().summary.starts_with("The phase did not finish (failed: "));
    let run3 = run_with(&runs(&s), "## Start over (run v3)");
    assert_eq!(after(&run3["argv"], "--resume"), None);
    assert!(run3["stdin"].as_str().unwrap().contains("go in `vectorcraft/v3`"), "the next version folder, told with the run: {}", run3["stdin"]);
    assert!(decide(&c, &sid, json!(1), "approve", None).unwrap_err().contains("did not finish; improve it to run it again (no comment needed)"));

    // An answer without a report: one that says so.
    decide(&c, &sid, json!(1), "improve", Some("Try once more")).unwrap();
    let p = wait(&c, &sid, "v4", state_is(ProjectState::PhaseReview));
    let r = p.phases[0].report.as_ref().unwrap();
    assert_eq!((r.not_done.as_slice(), r.summary.as_str()), (&["The agent did not report".to_owned()][..], "Here it is, but no report."));
    assert_eq!(p.phases[0].state, PhaseState::Review);

    // Cancelling the phase's task fails the phase; the project waits.
    let p = decide(&c, &sid, json!(1), "improve", Some("Once more")).unwrap();
    let id = p.phases[0].task.clone().unwrap();
    // Cancelled while its agent works: run 6 has started and waits for a file that never comes.
    let started = Instant::now();
    while runs(&s).len() < 6 {
        assert!(started.elapsed() < Duration::from_secs(30), "run 6 never started: {} runs", runs(&s).len());
        std::thread::sleep(Duration::from_millis(20));
    }
    c.call::<_, Value>("tasks.cancel", &json!({"id": id})).unwrap();
    let p = wait(&c, &sid, "cancelled", |p| p.state == ProjectState::PhaseReview && p.phases[0].iteration == 5);
    assert_eq!(p.phases[0].state, PhaseState::Failed);
    assert_eq!(task(&c, &id).summary.state, TaskState::Cancelled);

    // `phases.cancel` closes the project: the session is free.
    let p: ProjectInfo = c.call("phases.cancel", &json!({"session": sid})).unwrap();
    assert_eq!(p.state, ProjectState::Cancelled);
    plain_send(&c, &sid).unwrap();
    let journal = std::fs::read_to_string(folder.join("crew.md")).unwrap();
    for heading in
        ["## Phase 01 logo (v1) · ", "## Phase 01 logo (v2) · ", "· declined by the user", "`_declined/vectorcraft/v2`", "## Phase 01 logo (v3) · "]
    {
        assert!(journal.contains(heading), "{heading}: {journal}");
    }
}

fn send(c: &Client, session: &str, prompt: &str) -> SessionSent {
    c.call("sessions.send", &json!({"id": session, "prompt": prompt, "agent": "claude"})).unwrap()
}

/// The task `id` once it has ended.
fn ended(c: &Client, id: &str) -> TaskInfo {
    let started = Instant::now();
    loop {
        let t = task(c, id);
        if t.summary.state.is_terminal() {
            return t;
        }
        assert!(started.elapsed() < Duration::from_secs(60), "{:?}", t.summary.state);
        std::thread::sleep(Duration::from_millis(40));
    }
}

#[test]
fn talk_while_a_decision_waits() {
    let offer = "A poster after the logo would round it off.\n\n```craftcrew-proposal\n{\"work\": \"Add a poster phase after the logo.\"}\n```";
    let v1 = json!([phase("logo", &["vectorcraft"], &[])]);
    let v2 = json!([phase("logo", &["vectorcraft"], &[]), phase("poster", &["photocraft"], &["logo"])]);
    let (s, c) = phases_daemon(
        &[
            // The planner answers in words first: the request was a question.
            claude("plan-1", "A logo and a poster are two phases. What is the brand called?", true),
            claude("plan-1", &plan(v1), true),
            // Talk about the plan: an answer, then a change handed to Improve.
            claude("plan-1", "The logo comes first because the poster uses it.", true),
            claude("plan-1", offer, true),
            claude("plan-1", &plan(v2), true),
            claude("vector-1", &report("A fox logo.", &[]), true),
            // Talk about the phase that waits, in its own conversation.
            claude("vector-1", "It is orange because foxes are.", true),
        ],
        20,
    );
    let sent = send_plan_first(&c, "per_app");
    let sid = sent.session.id.clone();
    // No plan block and no quiz: the planner talked, and waits for the user's reply.
    let p = wait(&c, &sid, "the planner's words", |p| p.asking);
    assert_eq!((p.state, p.plan.is_none(), p.error.is_none()), (ProjectState::Planning, true, true));
    assert!(system_prompt(&run_with(&runs(&s), "A fox logo and a poster with it")).contains("## Talk first, when it is talk"));
    // The reply goes on with the planner, even with Plan first still on.
    let reply: SessionSent =
        c.call("sessions.send", &json!({"id": sid, "prompt": "Lisica. Just the logo for now.", "agent": "claude", "plan_first": true})).unwrap();
    assert_eq!(reply.task.phase.as_ref().map(|part| part.kind), Some(PhasePartKind::Plan));
    let p = wait(&c, &sid, "the plan", state_is(ProjectState::PlanReview));
    let plan_task = p.plan_task.clone().unwrap();

    // A question about the plan: answered in the plan's conversation, read only, nothing changed.
    let asked = send(&c, &sid, "Why is the logo first?");
    assert_eq!((asked.task.apps.len(), asked.task.permission, asked.task.intent.as_deref()), (0, PermissionMode::Read, Some("review")));
    assert_eq!(asked.task.phase.as_ref().map(|part| part.kind), Some(PhasePartKind::Talk));
    assert_eq!(ended(&c, &asked.task.id).final_text.as_deref(), Some("The logo comes first because the poster uses it."));
    let p = project(&c, &sid);
    assert_eq!((p.state, p.plan_version, p.plan_task.as_deref()), (ProjectState::PlanReview, 1, Some(plan_task.as_str())), "the plan still waits");
    let talk = run_with(&runs(&s), "Why is the logo first?");
    assert_eq!(after(&talk["argv"], "--resume").as_deref(), Some("plan-1"));
    let prompt = talk["stdin"].as_str().unwrap();
    assert!(prompt.starts_with("Why is the logo first?\n\n---\nCraftCrew's note on this message (not the user's words):"), "{prompt}");
    assert!(prompt.contains("its plan (v1; `plan.md` in the session folder) waits for the user's decision"), "{prompt}");
    assert!(prompt.contains("Change nothing now") && prompt.contains("runs the plan again with your words as the comment of Improve"), "{prompt}");
    // Another plan cannot start meanwhile.
    let second = c.call::<_, SessionSent>("sessions.send", &json!({"id": sid, "prompt": "Another job", "plan_first": true})).unwrap_err().to_string();
    assert!(second.contains("another plan can start when this work is over"), "{second}");

    // A change the user asks for is not made: the agent offers it, and the yes is Improve.
    let wish = send(&c, &sid, "Could it have a poster too?");
    let offered = craftcrew_proto::proposal::parse(ended(&c, &wish.task.id).final_text.as_deref().unwrap()).unwrap();
    assert_eq!((project(&c, &sid).state, project(&c, &sid).plan_version), (ProjectState::PlanReview, 1));
    let go = send(&c, &sid, &craftcrew_proto::proposal::go_prompt(&offered, "in the same colors"));
    assert_eq!(go.task.phase.as_ref().map(|part| part.kind), Some(PhasePartKind::Plan), "the plan's next version");
    let p = wait(&c, &sid, "the plan v2", |p| p.state == ProjectState::PlanReview && p.plan_version == 2);
    assert_eq!(p.phases.len(), 2);
    let improve = run_with(&runs(&s), "The user wants the plan changed:");
    assert!(
        improve["stdin"].as_str().unwrap().contains("changed: Add a poster phase after the logo.\n\nAlso: in the same colors"),
        "{}",
        improve["stdin"]
    );

    // The same while a phase waits: its own conversation, its report named, nothing changed.
    decide(&c, &sid, json!("plan"), "approve", None).unwrap();
    let p = wait(&c, &sid, "phase 1", state_is(ProjectState::PhaseReview));
    let asked = send(&c, &sid, "Why orange?");
    assert_eq!(ended(&c, &asked.task.id).final_text.as_deref(), Some("It is orange because foxes are."));
    let talk = run_with(&runs(&s), "Why orange?");
    assert_eq!(after(&talk["argv"], "--resume").as_deref(), Some("vector-1"));
    let prompt = talk["stdin"].as_str().unwrap();
    assert!(prompt.contains("phase 1 \"The logo\" (run v1) ended with its report and waits for the user's decision"), "{prompt}");
    assert!(prompt.contains("`phases/01-logo/report-v1.md`") && prompt.contains("runs this phase again"), "{prompt}");
    let now = project(&c, &sid);
    assert_eq!((now.state, now.phases[0].state, now.phases[0].iteration), (p.state, PhaseState::Review, 1));
    // The talk is a plain message in the journal, not a run of the phase.
    let journal = std::fs::read_to_string(Path::new(&sent.session.workdir).join("crew.md")).unwrap();
    assert!(journal.contains("**Asked:** Why orange?") && journal.matches("## Phase 01 logo (v1) · ").count() == 1, "{journal}");
}

#[test]
fn a_template_made_for_phases_plans_first_and_every_phase_gets_its_brief() {
    let (s, c) = phases_daemon(
        &[claude("plan-1", &plan(json!([phase("logo", &["vectorcraft"], &[])])), true), claude("w-1", &report("The logo.", &[]), true)],
        20,
    );
    let list: Vec<craftcrew_proto::ipc::TemplateInfo> = c.call("templates.list", &Value::Null).unwrap();
    let campaign = list.iter().find(|t| t.plan_first).expect("a template made for phases");
    // No `plan_first` in the request: the template says so (from the window, the CLI or MCP alike).
    let sent: SessionSent = c
        .call(
            "sessions.send",
            &json!({"prompt": "Launch of our app Lisica", "apps": ["vectorcraft"], "agent": "claude", "mode": "single", "template": campaign.id}),
        )
        .unwrap();
    let sid = sent.session.id.clone();
    assert_eq!(sent.task.phase.as_ref().map(|part| part.kind), Some(PhasePartKind::Plan));
    wait(&c, &sid, "the plan", state_is(ProjectState::PlanReview));
    let brief = format!("with the template \"{}\": `work/templates/{}.md` in the session folder", campaign.name, campaign.id);
    let planner = run_with(&runs(&s), "Launch of our app Lisica");
    let told = planner["stdin"].as_str().unwrap();
    assert!(told.starts_with("Launch of our app Lisica\n\n---\nCraftCrew's note on this message"), "{told}");
    assert!(told.contains(&brief) && told.contains("plan the phases from the brief's own phases") && told.contains("You only plan"), "{told}");
    // The phase's agent, in a fresh conversation, is told of the brief and has the request.
    decide(&c, &sid, json!("plan"), "approve", None).unwrap();
    wait(&c, &sid, "phase 1", state_is(ProjectState::PhaseReview));
    let run = run_with(&runs(&s), "This is phase 1 of 1");
    let told = run["stdin"].as_str().unwrap();
    assert!(told.contains(&brief) && told.contains("fill every field") && told.contains("> Launch of our app Lisica"), "{told}");
    // A request that says no gets no plan.
    let plain: SessionSent = c
        .call("sessions.send", &json!({"prompt": "Just a banner", "apps": ["vectorcraft"], "agent": "claude", "mode": "single", "template": campaign.id, "plan_first": false}))
        .unwrap();
    assert!(plain.task.phase.is_none() && plain.session.project.is_none());
}

#[test]
fn a_crew_phase_is_judged_by_what_its_steps_did() {
    let phases = json!([phase("set", &["vectorcraft", "photocraft"], &[]), phase("ad", &["vectorcraft", "photocraft"], &[])]);
    let steps = json!({"steps": [
        {"id": "logo", "app": "vectorcraft", "prompt": "Draw the logo.", "needs": []},
        {"id": "photo", "app": "photocraft", "prompt": "Retouch the photo.", "needs": []}]});
    let no_app = json!({"steps": [{"id": "cut", "app": "filmcraft", "prompt": "Cut it.", "needs": []}]});
    let (_s, c) = phases_daemon(
        &[
            claude("plan-1", &plan(phases), true),
            // Phase 1: one step fails; the answer still ends with a tidy report.
            claude("coord-1", &format!("```json\n{steps}\n```"), true),
            claude("vector-1", "VectorCraft did not answer", false),
            claude("photo-1", "Photo done.", true),
            claude("coord-1", &report("The logo and the photo.", &[]), true),
            // Phase 2: a plan that is not valid, twice.
            claude("coord-2", &format!("```json\n{no_app}\n```"), true),
            claude("coord-2", &format!("```json\n{no_app}\n```"), true),
        ],
        20,
    );
    let sent: SessionSent = c
        .call(
            "sessions.send",
            &json!({"prompt": "A logo and a photo", "apps": ["vectorcraft", "photocraft"], "agent": "claude", "mode": "per_app", "plan_first": true,
                "auto_accept": true, "auto_next": true}),
        )
        .unwrap();
    let sid = sent.session.id.clone();
    // The automatic run stops: a step did not finish, whatever the answer's report says.
    let p = wait(&c, &sid, "phase 1", |p| p.state == ProjectState::PhaseReview && p.stopped_reason.is_some());
    assert_eq!(p.phases[0].state, PhaseState::Review, "not approved by itself");
    let r = p.phases[0].report.as_ref().unwrap();
    assert_eq!(r.summary, "The logo and the photo.");
    // (The two steps run at once: whichever started first got the answer that fails.)
    assert!(r.not_done.iter().any(|x| x.starts_with("Step `") && x.contains("did not finish: VectorCraft did not answer")), "{r:?}");
    assert!(p.stopped_reason.as_deref().unwrap().contains("left work not done: Step `"), "{:?}", p.stopped_reason);
    assert_eq!(p.phases[1].state, PhaseState::Pending, "the next phase did not start");
    // The user approves it as it is; the next phase's crew never gets a plan: it failed, with why.
    decide(&c, &sid, json!(1), "approve", None).unwrap();
    let p =
        wait(&c, &sid, "phase 2", |p| p.state == ProjectState::PhaseReview && p.phases[1].state != PhaseState::Running && p.phases[1].iteration == 1);
    assert_eq!(p.phases[1].state, PhaseState::Failed);
    let r = p.phases[1].report.as_ref().unwrap();
    assert!(r.summary.contains("The coordinator's plan was not valid twice"), "{r:?}");
    // It simply runs again: no comment is needed for a run that did not finish.
    assert!(decide(&c, &sid, json!(1), "improve", None).unwrap_err().contains("improve needs a comment: what should change in phase 1 (set)"));
    let p = decide(&c, &sid, json!(2), "improve", None).unwrap();
    assert_eq!((p.state, p.phases[1].iteration), (ProjectState::Running, 2));
    let p: ProjectInfo = c.call("phases.cancel", &json!({"session": sid})).unwrap();
    assert_eq!((p.state, p.phases[1].state), (ProjectState::Cancelled, PhaseState::Failed), "no phase is left working");
}

#[test]
fn a_phase_for_several_apps_is_done_by_a_crew() {
    let phases = json!([phase("set", &["vectorcraft", "photocraft"], &[])]);
    let steps = json!({"steps": [
        {"id": "logo", "app": "vectorcraft", "prompt": "Draw the logo.", "needs": []},
        {"id": "poster", "app": "photocraft", "prompt": "Make the poster.", "needs": ["logo"]}]});
    let (s, c) = phases_daemon(
        &[
            claude("plan-1", &plan(phases), true),
            claude("coord-1", &format!("```json\n{steps}\n```"), true),
            claude("vector-1", "Logo done.", true),
            claude("photo-1", "Poster done.", true),
            claude("coord-1", &report("The logo and the poster.", &[]), true),
        ],
        20,
    );
    let sent = send_plan_first(&c, "per_app");
    let sid = sent.session.id.clone();
    wait(&c, &sid, "the plan", state_is(ProjectState::PlanReview));
    decide(&c, &sid, json!("plan"), "approve", None).unwrap();
    let p = wait(&c, &sid, "the crew's phase", state_is(ProjectState::PhaseReview));
    let lead = task(&c, p.phases[0].task.as_deref().unwrap());
    assert_eq!((lead.summary.crew_role.as_deref(), lead.summary.apps.len()), (Some("coordinator"), 0));
    assert_eq!(p.phases[0].report.as_ref().map(|r| r.summary.as_str()), Some("The logo and the poster."));
    let coordinator = run_with(&runs(&s), "This is phase 1 of 1");
    assert!(coordinator["stdin"].as_str().unwrap().contains("First plan the steps"), "{}", coordinator["stdin"]);
    let merge = run_with(&runs(&s), "The steps of your plan have ended.");
    assert!(merge["stdin"].as_str().unwrap().contains("This message is a phase of work in phases"), "{}", merge["stdin"]);
    let journal = std::fs::read_to_string(Path::new(&sent.session.workdir).join("crew.md")).unwrap();
    assert!(journal.contains("## Step logo of phase 01 set (v1) · ") && journal.contains("## Phase 01 set (v1) · "), "{journal}");
}

#[test]
fn the_plan_may_ask_first_and_be_improved() {
    let quiz = "One question first.\n\n```craftcrew-questions\n{\"questions\": [{\"id\": \"look\", \"question\": \"Which look?\", \"options\": [\"Calm\", \"Bold\"]}]}\n```";
    let v1 = json!([phase("brief", &[], &[])]);
    let v2 = json!([phase("brief", &[], &[]), phase("poster", &["photocraft"], &["brief"])]);
    let (s, c) = phases_daemon(
        &[
            claude("plan-1", quiz, true),
            claude("plan-1", &plan(v1), true),
            claude("plan-1", &plan(v2.clone()), true),
            claude("plan-2", &plan(v2), true),
        ],
        20,
    );
    let sent = send_plan_first(&c, "single");
    let sid = sent.session.id.clone();
    let folder = PathBuf::from(&sent.session.workdir);
    let p = wait(&c, &sid, "the questions", |p| p.asking);
    assert_eq!(p.state, ProjectState::Planning);
    assert!(system_prompt(&run_with(&runs(&s), "A fox logo and a poster with it")).contains("## Questions before you start"));
    // The next message answers them, in the plan's conversation.
    let answered: SessionSent = c.call("sessions.send", &json!({"id": sid, "prompt": "Bold, please"})).unwrap();
    assert_eq!((answered.task.apps.len(), answered.task.permission), (0, PermissionMode::Read));
    let p = wait(&c, &sid, "the plan", state_is(ProjectState::PlanReview));
    assert_eq!(after(&run_with(&runs(&s), "Bold, please")["argv"], "--resume").as_deref(), Some("plan-1"));
    assert_eq!((p.plan_version, p.phases.len()), (1, 1));

    // Improve: the next version in the plan's conversation; the one before stays.
    let p = decide(&c, &sid, json!("plan"), "improve", Some("Add a poster")).unwrap();
    assert_eq!((p.state, p.plan_version, p.plan.is_none()), (ProjectState::Planning, 2, true));
    let p = wait(&c, &sid, "the plan v2", state_is(ProjectState::PlanReview));
    assert_eq!(p.phases.len(), 2);
    let improve = run_with(&runs(&s), "The user wants the plan changed: Add a poster");
    assert_eq!(after(&improve["argv"], "--resume").as_deref(), Some("plan-1"));
    assert!(folder.join("phases/plan-v1.md").is_file());
    let journal = std::fs::read_to_string(folder.join("crew.md")).unwrap();
    assert!(journal.contains("## Plan (v1) · ") && journal.contains("· improve by the user") && journal.contains("## Plan (v2) · "), "{journal}");
    let p: ProjectInfo = c.call("phases.cancel", &json!({"session": sid})).unwrap();
    assert_eq!(p.state, ProjectState::Cancelled);

    // With Auto-accept the plan does not ask: it writes its assumptions.
    let auto: SessionSent = c
        .call(
            "sessions.send",
            &json!({"id": sid, "prompt": "Now a banner", "apps": ["photocraft"], "agent": "claude", "plan_first": true, "auto_accept": true}),
        )
        .unwrap();
    // Approved by itself: its first phase starts at once.
    let p = wait(&c, &auto.session.id, "the auto plan", |p| p.plan.is_some() && p.state != ProjectState::Planning);
    assert!(p.auto_accept && !p.auto_next);
    assert!(std::fs::read_to_string(folder.join("crew.md")).unwrap().contains("approved automatically (Auto-accept)"));
    let system = system_prompt(&run_with(&runs(&s), "Now a banner"));
    assert!(!system.contains("## Questions before you start") && system.contains("## Auto-accept"), "{system}");
    // The earlier project's plan went aside.
    assert!(std::fs::read_dir(&folder).unwrap().filter_map(Result::ok).any(|e| e.file_name().to_string_lossy().starts_with("plan-")));
}

/// What the user answers the planner, and attaches with the answer, is the phases' request and
/// material too: it is stored with the project, not only shown to the planner.
#[test]
fn the_answer_to_the_planner_and_its_material_reach_the_phases() {
    let quiz = "One question first.\n\n```craftcrew-questions\n{\"questions\": [{\"id\": \"look\", \"question\": \"Which look?\", \"options\": [\"Calm\", \"Bold\"]}]}\n```";
    let (s, c) = phases_daemon(
        &[
            claude("plan-1", quiz, true),
            claude("plan-1", &plan(json!([phase("brief", &[], &[])])), true),
            claude("work-1", &report("The brief is in assets/brief.md.", &[]), true),
        ],
        20,
    );
    let material = s.tmp.path().join("Material");
    std::fs::create_dir_all(&material).unwrap();
    std::fs::write(material.join("logo.svg"), "<svg/>").unwrap();
    let material = material.canonicalize().unwrap();
    let sent = send_plan_first(&c, "single");
    let sid = sent.session.id.clone();
    wait(&c, &sid, "the questions", |p| p.asking);
    let answered: SessionSent =
        c.call("sessions.send", &json!({"id": sid, "prompt": "Bold, with our logo from the folder", "folders": [material]})).unwrap();
    assert_eq!(answered.task.phase.as_ref().map(|part| part.kind), Some(PhasePartKind::Plan));
    wait(&c, &sid, "the plan", state_is(ProjectState::PlanReview));
    decide(&c, &sid, json!("plan"), "approve", None).unwrap();
    let p = wait(&c, &sid, "phase 1", state_is(ProjectState::PhaseReview));
    // The phase is asked for what the user said both times…
    let run = run_with(&runs(&s), "This is phase 1 of 1");
    let prompt = run["stdin"].as_str().unwrap();
    assert!(prompt.contains("> A fox logo and a poster with it\n"), "{prompt}");
    assert!(prompt.contains("The user then said (to the plan's questions):") && prompt.contains("Bold, with our logo from the folder"), "{prompt}");
    // …and works from what they attached with the answer.
    let phase1 = task(&c, p.phases.first().and_then(|ph| ph.task.as_deref()).unwrap());
    assert_eq!(phase1.folders, [material.display().to_string()]);
    assert!(prompt.contains(&material.display().to_string()), "its note names the material: {prompt}");
}

/// What a phase's report calls a result and a preview is that in the message's results manifest,
/// with the phase and the run that made it.
#[test]
fn a_phases_report_names_its_results_and_previews_in_the_manifest() {
    let said = "The brief is written.";
    let answer = format!(
        "{said}\n\n```craftcrew-phase\n{}\n```",
        json!({"summary": said, "done": ["It is there"], "not_done": [], "files": ["assets/brief.md"], "previews": ["work/brief.png"], "notes": []})
    );
    let (_s, c) = phases_daemon(&[claude("plan-1", &plan(json!([phase("brief", &[], &[])])), true), claude("work-1", &answer, true)], 300);
    let sent = send_plan_first(&c, "single");
    let sid = sent.session.id.clone();
    let folder = PathBuf::from(&sent.session.workdir);
    wait(&c, &sid, "the plan", state_is(ProjectState::PlanReview));
    decide(&c, &sid, json!("plan"), "approve", None).unwrap();
    // While the phase's agent works (a file from before its task started is not its own).
    let p = wait(&c, &sid, "phase 1 to start", |p| p.phases.first().is_some_and(|ph| ph.task.is_some()));
    let running = p.phases.first().and_then(|ph| ph.task.clone()).unwrap();
    let started = Instant::now();
    while task(&c, &running).summary.state == TaskState::Queued {
        assert!(started.elapsed() < Duration::from_secs(30), "the phase never started");
        std::thread::sleep(Duration::from_millis(10));
    }
    std::thread::sleep(Duration::from_millis(20));
    write_when_there(&folder, "assets", "brief.md");
    write_when_there(&folder, "work", "brief.png");
    write_when_there(&folder, "work", "notes.txt");
    let p = wait(&c, &sid, "phase 1", state_is(ProjectState::PhaseReview));
    let task_id = p.phases.first().and_then(|ph| ph.task.clone()).unwrap();
    let results: craftcrew_proto::results::SessionResults = c.call("sessions.results", &json!({"id": sid, "message": task_id})).unwrap();
    let files = &results.manifests[0].files;
    let of =
        |path: &str| files.iter().find(|f| f.path == path).map(|f| (f.role, f.named, f.phase, f.run, f.task.as_deref() == Some(task_id.as_str())));
    use craftcrew_proto::results::FileRole;
    assert_eq!(of("assets/brief.md"), Some((FileRole::Result, true, Some(1), Some(1), true)), "{files:#?}");
    assert_eq!(of("work/brief.png"), Some((FileRole::Preview, true, Some(1), Some(1), true)), "{files:#?}");
    assert_eq!(of("work/notes.txt"), Some((FileRole::Work, false, Some(1), Some(1), true)), "{files:#?}");
    // The journal names what the report named first.
    let journal = std::fs::read_to_string(folder.join("crew.md")).unwrap();
    assert!(journal.contains("**Files:** `assets/brief.md`, `work/brief.png`, `work/notes.txt`\n"), "{journal}");
}

/// A phase that uses up its turns goes on by itself in its conversation and ends with its report:
/// one run of the phase for the user, one entry in the journal.
#[test]
fn a_phase_out_of_turns_goes_on_and_reports_once() {
    let (s, c) = phases_daemon(
        &[
            claude("plan-1", &plan(json!([phase("brief", &[], &[])])), true),
            craftcrew_testkit::claude_out_of_turns("work-1", "Writing the brief.", 80),
            claude("work-1", &report("The brief is written.", &[]), true),
        ],
        20,
    );
    let sent = send_plan_first(&c, "single");
    let sid = sent.session.id.clone();
    wait(&c, &sid, "the plan", state_is(ProjectState::PlanReview));
    decide(&c, &sid, json!("plan"), "approve", None).unwrap();
    let p = wait(&c, &sid, "phase 1", state_is(ProjectState::PhaseReview));
    let ph = p.phases.first().unwrap();
    assert_eq!((ph.state, ph.iteration), (PhaseState::Review, 1), "still its first run: {ph:#?}");
    assert_eq!(ph.report.as_ref().map(|r| r.summary.as_str()), Some("The brief is written."));
    let t = task(&c, ph.task.as_deref().unwrap());
    assert_eq!((t.summary.state, t.summary.end_reason), (TaskState::Done, None));
    let runs = runs(&s);
    assert_eq!(runs.len(), 3, "{runs:#?}");
    // It goes on in its conversation, told how a phase's answer ends.
    let again = runs.last().unwrap();
    assert_eq!(again["stdin"].as_str(), Some(GO_ON_PHASE));
    assert_eq!(after(&again["argv"], "--resume").as_deref(), Some("work-1"));
    let journal = std::fs::read_to_string(Path::new(&sent.session.workdir).join("crew.md")).unwrap();
    assert_eq!(journal.matches("## Phase 01 brief (v1) · ").count(), 1, "{journal}");
    assert!(!journal.contains("maximum number of turns"), "{journal}");
}

const GO_ON_PLAN: &str =
    "Continue where you left off. End with the plan in its ```craftcrew-plan block (or your questions for the user), as your instructions say.";
const GO_ON_PHASE: &str =
    "Continue where you left off. End with the phase's report in its ```craftcrew-phase block, as you were told when it started.";

/// The daemon stops while the plan is written, and again while a phase works. Each time it writes
/// no end for the task; at its next start the task goes on in its conversation, told how its
/// answer ends, and the work is where it was: the project still `planning`, the phase still
/// working, one report in the end.
#[test]
fn a_daemon_that_stops_under_a_plan_or_a_phase_goes_on_at_its_next_start() {
    let s = phases_sandbox(&[
        // Each stopped in the middle: it has said which session it is, and no more.
        claude("plan-1", "Never said.", true),
        claude("plan-1", &plan(json!([phase("brief", &[], &[])])), true),
        claude("work-1", "Never said.", true),
        claude("work-1", &report("The brief is written.", &[]), true),
    ]);
    // Every run is held: the two the daemon stops under, and the two that go on after its next
    // start, until the test has read how that start left the work.
    for run in 1..=4 {
        hold(&s, run);
    }
    let c = start(&s, 20, 1);
    let sent = send_plan_first(&c, "single");
    let sid = sent.session.id.clone();
    at_work(&c, &sent.task.id, "plan-1");
    drop(c);
    s.ok(&["daemon", "--stop"]);

    let c = start(&s, 20, 1);
    // Not failed, and not started over: the same task writes on.
    let p = project(&c, &sid);
    assert_eq!((p.state, p.error.as_deref(), p.plan_task.as_deref()), (ProjectState::Planning, None, Some(sent.task.id.as_str())));
    release(&s, 2);
    let p = wait(&c, &sid, "the plan", state_is(ProjectState::PlanReview));
    assert_eq!(p.plan_task.as_deref(), Some(sent.task.id.as_str()));
    let t = task(&c, &sent.task.id);
    assert_eq!((t.summary.state, t.summary.end_reason), (TaskState::Done, None));

    decide(&c, &sid, json!("plan"), "approve", None).unwrap();
    let p = wait(&c, &sid, "phase 1 at work", |p| p.phases.first().is_some_and(|ph| ph.task.is_some()));
    let work = p.phases.first().unwrap().task.clone().unwrap();
    at_work(&c, &work, "work-1");
    drop(c);
    s.ok(&["daemon", "--stop"]);

    let c = start(&s, 20, 1);
    let p = project(&c, &sid);
    let ph = p.phases.first().unwrap();
    assert_eq!((p.state, ph.state, ph.iteration, ph.task.as_deref()), (ProjectState::Running, PhaseState::Running, 1, Some(work.as_str())));
    release(&s, 4);
    let p = wait(&c, &sid, "phase 1", state_is(ProjectState::PhaseReview));
    let ph = p.phases.first().unwrap();
    assert_eq!((ph.state, ph.iteration, ph.task.as_deref()), (PhaseState::Review, 1, Some(work.as_str())), "still its first run: {ph:#?}");
    assert_eq!(ph.report.as_ref().map(|r| r.summary.as_str()), Some("The brief is written."));

    let runs = runs(&s);
    assert_eq!(runs.len(), 4, "{runs:#?}");
    let said: Vec<(Option<&str>, Option<String>)> = runs.iter().map(|r| (r["stdin"].as_str(), after(&r["argv"], "--resume"))).collect();
    assert_eq!(said.get(1), Some(&(Some(GO_ON_PLAN), Some("plan-1".to_owned()))));
    assert_eq!(said.get(3), Some(&(Some(GO_ON_PHASE), Some("work-1".to_owned()))));
    let journal = std::fs::read_to_string(Path::new(&sent.session.workdir).join("crew.md")).unwrap();
    // One entry for the plan's task and one for the phase's: each is told once, as it ended.
    assert_eq!(journal.matches(" · Claude · no app · done").count(), 2, "{journal}");
    assert_eq!(journal.matches("## Phase 01 brief (v1) · ").count(), 1, "{journal}");
    assert!(!journal.contains("interrupted"), "{journal}");
}

/// What the daemon's start finds of a run that was only marked: a phase "working" whose run has
/// no task (the one it names is the run before's, or it names none). Nothing would ever end it,
/// so it is marked as not finished, with a report that says so, and can be run again.
#[test]
fn a_phase_marked_as_working_with_no_task_is_repaired_at_the_start() {
    use craftcrew_core::repo::{latest_project, list_phases, update_phase, update_project};
    let (s, c) = phases_daemon(
        &[
            claude("plan-1", &plan(line(&["brief", "voice"])), true),
            claude("w-1", &report("Brief.", &[]), true),
            claude("w-1", &report("Brief, again.", &[]), true),
        ],
        20,
    );
    let sent = send_plan_first(&c, "single");
    let sid = sent.session.id.clone();
    wait(&c, &sid, "the plan", state_is(ProjectState::PlanReview));
    decide(&c, &sid, json!("plan"), "approve", None).unwrap();
    let p = wait(&c, &sid, "phase 1", state_is(ProjectState::PhaseReview));
    let first = p.phases.first().unwrap().task.clone();
    drop(c);

    // As a daemon that stopped inside a move leaves it: phase `n` marked as working on its next
    // run, the project with it, and no task made.
    let mark = |n: usize| {
        s.ok(&["daemon", "--stop"]);
        let db = craftcrew_core::db::Db::open(s.home().join("craftcrew.db")).unwrap();
        db.with(|c| {
            let mut p = latest_project(c, &sid)?.unwrap();
            let mut row = list_phases(c, &p.id)?.remove(n - 1);
            row.state = PhaseState::Running;
            row.iteration += 1;
            row.report_json = None;
            p.state = ProjectState::Running;
            update_phase(c, &row)?;
            update_project(c, &p)
        })
        .unwrap();
    };
    let never_started = "The phase did not start: CraftCrew stopped before its run began. Nothing was done.";

    // Phase 1 still names the task of its first run.
    mark(1);
    let c = start(&s, 20, 0);
    let p = project(&c, &sid);
    let ph = p.phases.first().unwrap();
    assert_eq!((p.state, ph.state, ph.iteration, &ph.task), (ProjectState::PhaseReview, PhaseState::Failed, 2, &first), "{p:#?}");
    assert_eq!(ph.report.as_ref().map(|r| r.summary.as_str()), Some(never_started));
    assert_eq!(p.stopped_reason.as_deref(), Some("phase 1 (brief) did not start: CraftCrew stopped before its run began"));
    assert_eq!(runs(&s).len(), 2, "nothing ran by itself");
    // It runs again like any phase that did not finish.
    decide(&c, &sid, json!(1), "improve", None).unwrap();
    let p = wait(&c, &sid, "phase 1 again", state_is(ProjectState::PhaseReview));
    let ph = p.phases.first().unwrap();
    assert_eq!((ph.state, ph.iteration, ph.report.as_ref().map(|r| r.summary.as_str())), (PhaseState::Review, 3, Some("Brief, again.")));
    drop(c);

    // Phase 2 has never run: it names no task.
    mark(2);
    let c = start(&s, 20, 0);
    let p = project(&c, &sid);
    let ph = p.phases.get(1).unwrap();
    assert_eq!((p.state, ph.state, ph.iteration, &ph.task), (ProjectState::PhaseReview, PhaseState::Failed, 1, &None), "{p:#?}");
    assert_eq!(ph.report.as_ref().map(|r| r.summary.as_str()), Some(never_started));
    assert_eq!(runs(&s).len(), 3);
}

/// `tasks.resume` of a task of work in phases puts the work back where that task's end took it
/// from: the plan's task, the project to `planning`; a task of a phase's latest run, the phase to
/// work. A task of a run the phase has left behind is refused, with what runs the phase again.
#[test]
fn a_resumed_task_takes_its_plan_or_its_phase_back_to_work() {
    let (s, c) = phases_daemon(
        &[
            claude("plan-1", "The planner could not read the folder.", false),
            claude("plan-1", &plan(json!([phase("brief", &[], &[])])), true),
            claude("work-1", "The disk is full.", false),
            claude("work-1", "The disk is still full.", false),
            claude("work-1", &report("The brief is written.", &[]), true),
        ],
        20,
    );
    let resume = |id: &str| c.call::<_, craftcrew_proto::ipc::TaskSummary>("tasks.resume", &json!({"id": id})).map_err(|e| e.to_string());
    let sent = send_plan_first(&c, "single");
    let sid = sent.session.id.clone();
    let p = wait(&c, &sid, "the plan failed", state_is(ProjectState::Failed));
    assert!(p.error.as_deref().is_some_and(|e| e.starts_with("The plan could not be made:")), "{p:#?}");

    // The plan's task goes on: the project is planning again, and its plan is read.
    resume(&sent.task.id).unwrap();
    let p = wait(&c, &sid, "the plan", state_is(ProjectState::PlanReview));
    assert_eq!((p.error, p.phases.len()), (None, 1));
    decide(&c, &sid, json!("plan"), "approve", None).unwrap();
    let p = wait(&c, &sid, "phase 1 failed", state_is(ProjectState::PhaseReview));
    let v1 = p.phases.first().unwrap().task.clone().unwrap();
    assert_eq!(p.phases.first().map(|ph| (ph.state, ph.iteration)), Some((PhaseState::Failed, 1)));
    // Run again, it fails again: its first run's task is of a run the phase has left behind.
    decide(&c, &sid, json!(1), "improve", None).unwrap();
    let p = wait(&c, &sid, "phase 1 failed again", |p| p.state == ProjectState::PhaseReview && p.phases.first().is_some_and(|ph| ph.iteration == 2));
    let v2 = p.phases.first().unwrap().task.clone().unwrap();
    assert_eq!(p.phases.first().map(|ph| ph.state), Some(PhaseState::Failed));
    let refused = resume(&v1).unwrap_err();
    assert!(
        refused.contains(&format!("task {v1} is a part of run v1 of phase 1 (brief), and the phase has run again since (v2), so it cannot go on")),
        "{refused}"
    );
    assert!(refused.contains(&format!("improve the phase to run it again (`craftcrew session decide {sid} 1 improve`)")), "{refused}");
    assert_eq!(project(&c, &sid).state, ProjectState::PhaseReview, "nothing changed");

    // The task of its latest run goes on: the phase works again, and its report is written.
    resume(&v2).unwrap();
    let p = wait(&c, &sid, "phase 1", |p| p.state == ProjectState::PhaseReview && p.phases.first().is_some_and(|ph| ph.state == PhaseState::Review));
    let ph = p.phases.first().unwrap();
    assert_eq!(
        (ph.iteration, ph.task.as_deref(), ph.report.as_ref().map(|r| r.summary.as_str())),
        (2, Some(v2.as_str()), Some("The brief is written."))
    );
    let runs = runs(&s);
    assert_eq!(runs.len(), 5, "{runs:#?}");
    assert_eq!(runs.get(1).and_then(|r| r["stdin"].as_str()), Some(GO_ON_PLAN));
    assert_eq!(runs.get(4).and_then(|r| r["stdin"].as_str()), Some(GO_ON_PHASE));
}

/// `ids` in a straight line: each builds on the one before.
fn line(ids: &[&str]) -> Value {
    Value::Array(ids.iter().map(|id| phase(id, &[], &[])).collect())
}

fn send_auto(c: &Client, auto_accept: Option<bool>, auto_next: Option<bool>) -> SessionSent {
    let mut params = json!({"prompt": "A fox logo and a poster with it", "apps": ["vectorcraft", "photocraft"], "agent": "claude", "mode": "single",
        "plan_first": true});
    if let Some(on) = auto_accept {
        params["auto_accept"] = json!(on);
    }
    if let Some(on) = auto_next {
        params["auto_next"] = json!(on);
    }
    c.call("sessions.send", &params).unwrap()
}

fn states(p: &ProjectInfo) -> Vec<(PhaseState, u32)> {
    p.phases.iter().map(|ph| (ph.state, ph.iteration)).collect()
}

fn stopped_with(text: &'static str) -> impl Fn(&ProjectInfo) -> bool {
    move |p| p.state == ProjectState::PhaseReview && p.stopped_reason.as_deref().is_some_and(|r| r.contains(text))
}

#[test]
fn both_modes_run_to_the_end_and_a_later_look_runs_only_the_dependents_again() {
    let (s, c) = phases_daemon(
        &[
            claude("plan-1", &plan(line(&["brief", "voice", "cut", "finals"])), true),
            claude("w-1", &report("Brief.", &[]), true),
            claude("w-2", &report("Voice.", &[]), true),
            claude("w-3", &report("Cut.", &[]), true),
            claude("w-4", &report("Finals.", &[]), true),
            claude("w-5", &report("Voice, slower.", &[]), true),
            claude("w-6", &report("Cut on the new voice.", &[]), true),
            claude("w-7", &report("Finals on the new cut.", &[]), true),
        ],
        20,
    );
    let sent = send_auto(&c, Some(true), Some(true));
    let sid = sent.session.id.clone();
    let folder = PathBuf::from(&sent.session.workdir);
    // From the plan to the last phase with no decision.
    let p = wait(&c, &sid, "the whole run", state_is(ProjectState::Done));
    assert_eq!(states(&p), [(PhaseState::Approved, 1); 4]);
    assert!(p.phases.iter().all(|ph| ph.auto_approved) && p.auto_approved_count == 4, "{p:#?}");
    assert_eq!(p.stopped_reason, None);
    let journal = std::fs::read_to_string(folder.join("crew.md")).unwrap();
    assert!(journal.contains("## Plan (v1) · ") && journal.matches("· approved automatically (Auto-accept)").count() == 5, "{journal}");
    assert!(!journal.contains("by the user"), "{journal}");

    // A later look: phase 2 improved runs again, then 3 and 4 (they build on it), not 1.
    let p = decide(&c, &sid, json!(2), "improve", Some("Slower")).unwrap();
    assert_eq!(p.state, ProjectState::Running);
    assert_eq!(states(&p), [(PhaseState::Approved, 1), (PhaseState::Running, 2), (PhaseState::Stale, 1), (PhaseState::Stale, 1)]);
    assert!(p.phases[2].locked.is_empty() && p.phases[3].locked.is_empty(), "the dependents are unlocked");
    let p = wait(&c, &sid, "the second run", state_is(ProjectState::Done));
    assert_eq!(states(&p), [(PhaseState::Approved, 1), (PhaseState::Approved, 2), (PhaseState::Approved, 2), (PhaseState::Approved, 2)]);
    let all = runs(&s);
    assert_eq!(all.iter().filter(|r| r["stdin"].as_str().is_some_and(|x| x.starts_with("This is phase 1 of 4"))).count(), 1, "phase 1 ran once");
    let cut = run_with(&all, "## Again, on new results (run v2)");
    assert!(cut["stdin"].as_str().unwrap().starts_with("This is phase 3 of 4"), "{}", cut["stdin"]);

    // Confirming an automatic approval takes it off the count; a second confirmation is refused.
    assert_eq!(p.auto_approved_count, 4);
    let p = decide(&c, &sid, json!(1), "approve", None).unwrap();
    assert_eq!((p.auto_approved_count, p.phases[0].auto_approved, p.state), (3, false, ProjectState::Done));
    assert!(decide(&c, &sid, json!(1), "approve", None).unwrap_err().contains("approved already"));

    // Declining an approved phase: its folders go, the ones after it wait (stale), nothing runs.
    let p = decide(&c, &sid, json!(2), "decline", None).unwrap();
    assert_eq!(p.state, ProjectState::PhaseReview);
    assert_eq!(states(&p), [(PhaseState::Approved, 1), (PhaseState::Declined, 2), (PhaseState::Stale, 2), (PhaseState::Stale, 2)]);
    let refused = c.call::<_, ProjectInfo>("phases.start_next", &json!({"session": sid})).unwrap_err().to_string();
    assert!(refused.contains("decide on phase 2 first"), "{refused}");
    // A stale phase is kept as it is only once what it builds on is approved again.
    assert!(decide(&c, &sid, json!(3), "approve", None).unwrap_err().contains("which is not approved yet"));
    assert!(decide(&c, &sid, json!(3), "decline", None).unwrap_err().contains("has to run again"));
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(runs(&s).len(), 8, "nothing ran on the declined phase");
}

#[test]
fn auto_next_waits_for_the_approval_then_starts_by_itself() {
    let (s, c) = phases_daemon(
        &[
            claude("plan-1", &plan(line(&["brief", "poster"])), true),
            claude("w-1", &report("Brief.", &[]), true),
            claude("w-2", &report("Poster.", &[]), true),
            claude("spare", &report("Spare.", &[]), true),
        ],
        20,
    );
    let sent = send_auto(&c, Some(false), Some(true));
    let sid = sent.session.id.clone();
    let p = wait(&c, &sid, "the plan", state_is(ProjectState::PlanReview));
    assert!(p.auto_next && !p.auto_accept);
    decide(&c, &sid, json!("plan"), "approve", None).unwrap();
    let p = wait(&c, &sid, "phase 1", state_is(ProjectState::PhaseReview));
    assert_eq!((p.phases[0].state, p.stopped_reason.as_deref()), (PhaseState::Review, None), "it waits: no Auto-accept");
    // The same decision twice at once starts phase 2 once.
    let socket = s.socket();
    let both: Vec<_> = (0..2)
        .map(|_| {
            let (socket, sid) = (socket.clone(), sid.clone());
            std::thread::spawn(move || {
                let c = Client::connect(&socket).unwrap().with_timeout(Duration::from_secs(60));
                decide(&c, &sid, json!(1), "approve", None)
            })
        })
        .collect();
    let results: Vec<Result<ProjectInfo, String>> = both.into_iter().map(|t| t.join().unwrap()).collect();
    assert_eq!(results.iter().filter(|r| r.is_ok()).count(), 1, "{results:?}");
    let p = wait(&c, &sid, "phase 2", state_is(ProjectState::PhaseReview));
    assert_eq!(states(&p), [(PhaseState::Approved, 1), (PhaseState::Review, 1)]);
    let phase2 = runs(&s).iter().filter(|r| r["stdin"].as_str().is_some_and(|x| x.starts_with("This is phase 2 of 2"))).count();
    assert_eq!(phase2, 1);
    let p = decide(&c, &sid, json!(2), "approve", None).unwrap();
    assert_eq!((p.state, p.auto_approved_count), (ProjectState::Done, 0));
}

#[test]
fn auto_accept_from_the_settings_waits_to_start_the_next_until_auto_next_is_on() {
    let (s, c) = phases_daemon(
        &[
            claude("plan-1", &plan(line(&["brief", "voice", "finals"])), true),
            claude("w-1", &report("Brief.", &[]), true),
            claude("w-2", &report("Voice.", &[]), true),
            claude("w-3", &report("Finals.", &[]), true),
        ],
        20,
    );
    s.ok(&["config", "set", "sessions.auto_accept", "true"]);
    let sent = send_auto(&c, None, None);
    let sid = sent.session.id.clone();
    // Approved by itself, then it waits for the next start.
    let p = wait(&c, &sid, "phase 1", |p| p.state == ProjectState::PhaseReview && p.phases[0].state == PhaseState::Approved);
    assert!(p.auto_accept && !p.auto_next, "the settings' default");
    assert_eq!((p.next, p.auto_approved_count, p.phases[1].state), (Some(2), 1, PhaseState::Pending));
    let planner = system_prompt(&run_with(&runs(&s), "A fox logo and a poster with it"));
    assert!(planner.contains("## Auto-accept") && planner.contains("write your assumptions in plan.md"), "{planner}");
    assert!(!planner.contains("## Questions before you start"), "{planner}");
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(project(&c, &sid).phases[1].state, PhaseState::Pending, "no Auto-next: it waits");

    // Auto-next turned on in the middle: from the next start on it goes to the end.
    let p: ProjectInfo = c.call("phases.set_auto", &json!({"session": sid, "auto_next": true})).unwrap();
    assert!(p.auto_accept && p.auto_next);
    let _: ProjectInfo = c.call("phases.start_next", &json!({"session": sid})).unwrap();
    let p = wait(&c, &sid, "the rest", state_is(ProjectState::Done));
    assert_eq!((p.auto_approved_count, states(&p)), (3, vec![(PhaseState::Approved, 1); 3]));
}

#[test]
fn an_automatic_run_stops_on_a_failure_a_quiz_no_report_and_a_changed_locked_file() {
    let quiz = "Before I go on:\n\n```craftcrew-questions\n{\"questions\": [{\"id\": \"tone\", \"question\": \"Which tone?\", \"options\": [\"Calm\", \"Bold\"]}]}\n```";
    let (s, c) = phases_daemon(
        &[
            claude("plan-1", &plan(line(&["brief", "poster"])), true),
            claude("w-1", "the agent stopped", false),
            claude("w-1", quiz, true),
            claude("w-1", "Done, no report.", true),
            claude("w-1", &report("Brief.", &["assets/brief.md"]), true),
            claude("w-2", &report("Poster.", &[]), true),
        ],
        20,
    );
    // Phase 2 (run 6) answers once the locked file was changed under it.
    hold(&s, 6);
    let sent = send_auto(&c, Some(true), Some(true));
    let sid = sent.session.id.clone();
    let folder = PathBuf::from(&sent.session.workdir);
    std::fs::create_dir_all(folder.join("assets")).unwrap();
    std::fs::write(folder.join("assets/brief.md"), "the brief").unwrap();

    let p = wait(&c, &sid, "the failure", stopped_with("failed"));
    assert_eq!(p.phases[0].state, PhaseState::Failed);
    decide(&c, &sid, json!(1), "improve", Some("Again")).unwrap();
    let p = wait(&c, &sid, "the quiz", stopped_with("asked questions: Which tone?"));
    assert_eq!(p.phases[0].state, PhaseState::Review, "not approved");
    decide(&c, &sid, json!(1), "improve", Some("Calm; no more questions")).unwrap();
    let p = wait(&c, &sid, "no report", stopped_with("has no valid report"));
    assert_eq!(p.phases[0].report.as_ref().unwrap().not_done, ["The agent did not report"]);
    // A good run: approved by itself and locked; phase 2 starts by itself.
    decide(&c, &sid, json!(1), "improve", Some("With the report")).unwrap();
    let p = wait(&c, &sid, "phase 2 running", |p| p.phases.get(1).is_some_and(|ph| ph.state == PhaseState::Running));
    assert_eq!((p.phases[0].state, p.phases[0].locked.as_slice()), (PhaseState::Approved, &["assets/brief.md".to_owned()][..]));
    std::fs::write(folder.join("assets/brief.md"), "changed while phase 2 works").unwrap();
    release(&s, 6);
    let p = wait(&c, &sid, "the locked file", stopped_with("locked file changed: assets/brief.md"));
    assert_eq!(p.phases[1].state, PhaseState::Review, "not approved by itself");
    assert_eq!(p.phases[1].report.as_ref().unwrap().notes, ["Locked file changed: assets/brief.md"]);
    // The user's decision goes on.
    let p = decide(&c, &sid, json!(2), "approve", None).unwrap();
    assert_eq!((p.state, p.stopped_reason.as_deref(), p.auto_approved_count), (ProjectState::Done, None, 1));
}

#[test]
fn auto_modes_never_approve_a_risky_action() {
    let (s, c) = phases_daemon(&[claude("plan-1", &plan(json!([phase("close", &["vectorcraft"], &[])])), true)], 20);
    let sent = send_auto(&c, Some(false), Some(false));
    let sid = sent.session.id.clone();
    wait(&c, &sid, "the plan", state_is(ProjectState::PlanReview));
    // The phase's agent closes a document without saving: risky in the standard mode.
    drop(c);
    s.craftcrew(&["daemon", "--stop"]);
    let out = s
        .command(&["daemon"])
        .env("FAKE_MCP_CALLS", r#"[{"tool": "app_execute", "arguments": {"app": "vectorcraft", "command": "file.close"}}]"#)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let c = Client::connect(&s.socket()).unwrap().with_timeout(Duration::from_secs(60));
    let p: ProjectInfo = c.call("phases.set_auto", &json!({"session": sid, "auto_accept": true, "auto_next": true})).unwrap();
    assert!(p.auto_accept && p.auto_next);
    let p = decide(&c, &sid, json!("plan"), "approve", None).unwrap();
    let id = p.phases[0].task.clone().unwrap();
    let started = Instant::now();
    while task(&c, &id).summary.state != TaskState::WaitingApproval {
        assert!(started.elapsed() < Duration::from_secs(30), "{:?}", task(&c, &id).summary.state);
        std::thread::sleep(Duration::from_millis(50));
    }
    std::thread::sleep(Duration::from_millis(1500));
    // Still waiting for the user: the auto modes do not decide approvals.
    assert_eq!(task(&c, &id).summary.state, TaskState::WaitingApproval);
    let approvals: Vec<Value> = c.call("approvals.list", &json!({})).unwrap();
    assert!(approvals.iter().any(|a| a["action"] == "file.close" && a["task_id"] == id.as_str()), "{approvals:#?}");
    let p = project(&c, &sid);
    assert_eq!((p.state, p.phases[0].state), (ProjectState::Running, PhaseState::Running));
    let p: ProjectInfo = c.call("phases.cancel", &json!({"session": sid})).unwrap();
    assert_eq!(p.state, ProjectState::Cancelled);
}
