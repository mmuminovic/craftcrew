//! Long work in the video apps, end to end: a fake FilmCraft export and a fake EffectCraft render
//! that take 12 s, three times as long as the fake waits for a command that asks it to wait (it
//! answers `timeout` after 4 s, as the apps do after 60). Through the hub's `app_execute` and
//! through `transfer` the answer is the finished file, and the task is told how far the job is
//! meanwhile. The hub never waits inside the app, so the job's length changes nothing but the
//! time the test takes; the client's own deadlines against a slow app are tested in
//! `crates/craft/tests/control.rs`.
//!
//! Each test takes about 15 s; they run side by side.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::path::Path;
use std::time::{Duration, Instant};

use common::{BIN, Sandbox, sandbox_with_apps};
use craftcrew_core::db::Db;
use craftcrew_core::repo::{NewTask, insert_task, list_events};
use craftcrew_mcp::{StdioClient, ToolResult};
use craftcrew_proto::{AgentKind, CraftApp, PermissionMode, RunMode, TaskKind, TaskState};
use craftcrew_testkit::make_fake_app_bundle;
use serde_json::{Value, json};

/// How long the fake apps' exports and renders take here.
const JOB: Duration = Duration::from_secs(12);

/// FilmCraft and EffectCraft whose long work takes [`JOB`], a task with both, and its hub.
/// `permission`: a render whose queue writes into the task's own folders is a plain change, so
/// every test here runs in Standard and nothing is asked.
fn video_apps(permission: PermissionMode) -> (Sandbox, String, StdioClient) {
    let (s, apps, _) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::FilmCraft, "0.20.1").unwrap();
    make_fake_app_bundle(&apps, CraftApp::EffectCraft, "0.25.1").unwrap();
    s.ok(&["daemon", "--stop"]);
    // The daemon, and so the apps it starts, with slow jobs and the apps' reply deadline.
    let started = s.command(&["daemon"]).env("FAKE_JOB_MS", JOB.as_millis().to_string()).env("FAKE_REPLY_DEADLINE_MS", "4000").output().unwrap();
    assert!(started.status.success(), "{started:?}");
    let db = Db::open(s.home().join("craftcrew.db")).unwrap();
    let task = db
        .with(|c| {
            let t = insert_task(
                c,
                &NewTask {
                    batch_id: None,
                    kind: TaskKind::Agent,
                    mode: Some(RunMode::Single),
                    apps: vec![CraftApp::FilmCraft, CraftApp::EffectCraft],
                    agent: Some(AgentKind::Claude),
                    permission,
                    permission_source: Some("explicit".into()),
                    prompt: "Cut the promo".into(),
                    workdir: None,
                    parent_task_id: None,
                },
            )?;
            // Its agent "runs": the queue leaves it alone.
            craftcrew_core::repo::set_task_state(c, &t.id, TaskState::Running)?;
            Ok(t.id)
        })
        .unwrap();
    // The agent's side waits as long as the job takes.
    let hub = StdioClient::start(Path::new(BIN), ["mcp", "--task", &task], &s.env(), Duration::from_secs(240)).unwrap();
    (s, task, hub)
}

fn text(r: &ToolResult) -> String {
    r.content.iter().filter_map(|c| c["text"].as_str()).collect::<Vec<_>>().join("\n")
}

fn json_of(r: &ToolResult) -> Value {
    assert!(!r.is_error, "{}", text(r));
    serde_json::from_str(&text(r)).unwrap()
}

fn events(s: &Sandbox, task: &str) -> Vec<Value> {
    let db = Db::open(s.home().join("craftcrew.db")).unwrap();
    db.with(|c| list_events(c, task, 0, None)).unwrap().into_iter().map(|e| e.payload).collect()
}

/// The parameters of every `command` the fake apps were asked to run.
fn sent(s: &Sandbox, command: &str) -> Vec<Value> {
    s.app_requests()
        .iter()
        .map(|r| &r["request"])
        .filter(|r| r["method"] == "engine.execute" && r["params"]["command"] == command)
        .map(|r| r["params"]["params"].clone())
        .collect()
}

/// The progress events of `task` about `what`, checked: they came while the job ran, before
/// its result, and count up.
fn progress(s: &Sandbox, task: &str, what: &str) -> Vec<Value> {
    let all = events(s, task);
    let told: Vec<Value> =
        all.iter().filter(|e| e["type"] == "progress" && e["text"].as_str().is_some_and(|t| t.starts_with(what))).cloned().collect();
    assert!(told.len() >= 6, "one look at the job after another: {} of {told:?}", told.len());
    let last = all.iter().rposition(|e| e["type"] == "progress").unwrap();
    assert!(all[last + 1..].iter().any(|e| e["type"] == "tool_result" && e["ok"] == true), "the result follows the progress: {:?}", &all[last..]);
    told
}

#[test]
fn a_filmcraft_export_that_outlives_the_reply_deadline_answers_app_execute_with_the_finished_file() {
    let (s, task, mut hub) = video_apps(PermissionMode::Standard);
    let movie = s.workspace().join("promo.mp4");
    let began = Instant::now();
    // Even when the agent asks the command to wait.
    let args =
        json!({"app": "filmcraft", "command": "file.exportMedia", "params": {"path": movie, "format": "h264", "range": "entire", "wait": true}});
    let r = hub.call_tool("app_execute", args).unwrap();
    let took = began.elapsed();
    let answer = json_of(&r);
    assert!(took >= JOB && took < JOB + Duration::from_secs(40), "{took:?}");
    assert_eq!((answer["command"].as_str(), answer["path"].as_str()), (Some("file.exportMedia"), movie.to_str()), "{answer}");
    assert_eq!(std::fs::read_to_string(&movie).unwrap(), "fake-craft filmcraft file.exportMedia\n", "the whole file");

    // Started once, as a job; followed by asking, never by sending it again.
    let exports = sent(&s, "file.exportMedia");
    assert_eq!(exports.len(), 1, "{exports:?}");
    assert_eq!(exports[0]["wait"], false);
    assert!(sent(&s, "jobs.list").len() >= 20);

    let told = progress(&s, &task, "FilmCraft: file.exportMedia ");
    let percents: Vec<u64> = told.iter().filter_map(|e| e["done"].as_u64()).collect();
    assert_eq!(percents.len(), told.len(), "every look says how far: {told:?}");
    assert!(percents.is_sorted() && percents.last().is_some_and(|p| *p > 80) && told.iter().all(|e| e["total"] == 100), "{percents:?}");
    assert!(told.last().unwrap()["text"].as_str().unwrap().contains("(job 1, "), "{:?}", told.last());

    // A job the agent starts itself comes back at once, and app_wait follows it to its end.
    let second = s.workspace().join("teaser.mp4");
    let began = Instant::now();
    let started = json_of(
        &hub.call_tool("app_execute", json!({"app": "filmcraft", "command": "file.exportMedia", "params": {"path": second, "wait": false}})).unwrap(),
    );
    assert!(began.elapsed() < Duration::from_secs(20), "{:?}", began.elapsed());
    assert_eq!((started["job"].as_u64(), started["poll"].as_str()), (Some(2), Some("jobs.list")), "{started}");
    // Too short a wait says that it still runs and how to go on.
    let short = hub.call_tool("app_wait", json!({"app": "filmcraft", "job": 2, "timeout_s": 3})).unwrap();
    assert!(short.is_error && text(&short).contains("job 2 is still running after 3 s") && text(&short).contains("jobs.cancel"), "{}", text(&short));
    // Cancelled from the hub while it is followed: an error, not a result.
    let cancel = hub.call_tool("app_execute", json!({"app": "filmcraft", "command": "jobs.cancel", "params": {"job": 2}})).unwrap();
    assert!(!cancel.is_error, "{}", text(&cancel));
    let ended = hub.call_tool("app_wait", json!({"app": "filmcraft", "job": 2})).unwrap();
    assert!(ended.is_error && text(&ended).contains("job 2 was cancelled"), "{}", text(&ended));
    assert_eq!(sent(&s, "file.exportMedia").len(), 2);
    hub.close();
}

#[test]
fn a_filmcraft_export_that_outlives_the_reply_deadline_goes_through_a_transfer() {
    let (s, task, mut hub) = video_apps(PermissionMode::Standard);
    let began = Instant::now();
    let args = json!({"from_app": "filmcraft", "to_app": "effectcraft", "format": "h264", "as": "place", "name": "promo"});
    let r = hub.call_tool("transfer", args).unwrap();
    let took = began.elapsed();
    let done = json_of(&r);
    assert!(took >= JOB && took < JOB + Duration::from_secs(40), "{took:?}");
    let file = s.workspace().join("exchange/promo.mp4");
    assert_eq!(done["file"], file.display().to_string(), "{done}");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "fake-craft filmcraft file.exportMedia\n");

    let exports = sent(&s, "file.exportMedia");
    assert_eq!(exports.len(), 1, "{exports:?}");
    assert_eq!((exports[0]["wait"].as_bool(), exports[0]["path"].as_str()), (Some(false), file.to_str()));
    // Placed only once the file was whole.
    assert_eq!(sent(&s, "file.import").len(), 1);
    progress(&s, &task, "FilmCraft: file.exportMedia ");
    hub.close();
}

#[test]
fn an_effectcraft_render_that_outlives_the_reply_deadline_answers_app_execute_with_the_finished_queue() {
    let (s, task, mut hub) = video_apps(PermissionMode::Standard);
    // Into the task's own folder: the hub reads the queue and does not ask about the render.
    let folder = s.workspace().join("tasks").join(&task).join("renders");
    std::fs::create_dir_all(&folder).unwrap();
    let movie = folder.join("intro.mp4");
    let add = json!({"app": "effectcraft", "command": "renderQueue.add", "params": {"format": "h264", "output": movie}});
    assert!(!hub.call_tool("app_execute", add).unwrap().is_error);
    let began = Instant::now();
    let r = hub.call_tool("app_execute", json!({"app": "effectcraft", "command": "renderQueue.render", "params": {"wait": true}})).unwrap();
    let took = began.elapsed();
    let answer = json_of(&r);
    assert!(took >= JOB && took < JOB + Duration::from_secs(40), "{took:?}");
    assert_eq!((answer["rendering"].as_bool(), answer["items"][0]["status"].as_str()), (Some(false), Some("done")), "{answer}");
    assert_eq!(answer["items"][0]["output"].as_str(), movie.to_str());
    assert_eq!(std::fs::read_to_string(&movie).unwrap(), "fake-craft effectcraft renderQueue.add\n");

    let renders = sent(&s, "renderQueue.render");
    assert_eq!(renders.len(), 1, "{renders:?}");
    assert_eq!(renders[0]["wait"], false);
    assert!(sent(&s, "renderQueue.list").len() >= 10);
    progress(&s, &task, "EffectCraft: renderQueue.render ");

    // A render that is stopped is an error. It is followed on its own connection, so the stop
    // gets through meanwhile.
    let second = folder.join("outro.mp4");
    assert!(
        !hub.call_tool("app_execute", json!({"app": "effectcraft", "command": "renderQueue.add", "params": {"output": second}})).unwrap().is_error
    );
    let env = s.env();
    let other_task = task.clone();
    let stop = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(4));
        let mut other = StdioClient::start(Path::new(BIN), ["mcp", "--task", &other_task], &env, Duration::from_secs(60)).unwrap();
        let r = other.call_tool("app_execute", json!({"app": "effectcraft", "command": "renderQueue.stop", "params": {}})).unwrap();
        other.close();
        r
    });
    let began = Instant::now();
    let stopped = hub.call_tool("app_execute", json!({"app": "effectcraft", "command": "renderQueue.render"})).unwrap();
    let stop = stop.join().unwrap();
    assert!(!stop.is_error, "{}", text(&stop));
    assert!(began.elapsed() < Duration::from_secs(40), "{:?}", began.elapsed());
    assert!(stopped.is_error && text(&stopped).contains("the render was stopped before it finished"), "{}", text(&stopped));
    hub.close();
}

#[test]
fn an_effectcraft_render_that_outlives_the_reply_deadline_goes_through_a_transfer() {
    let (s, task, mut hub) = video_apps(PermissionMode::Standard);
    let began = Instant::now();
    let args = json!({"from_app": "effectcraft", "to_app": "filmcraft", "format": "h264", "as": "place", "name": "intro"});
    let r = hub.call_tool("transfer", args).unwrap();
    let took = began.elapsed();
    let done = json_of(&r);
    assert!(took >= JOB && took < JOB + Duration::from_secs(40), "{took:?}");
    let file = s.workspace().join("exchange/intro.mp4");
    assert_eq!(done["file"], file.display().to_string(), "{done}");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "fake-craft effectcraft renderQueue.add\n");
    let renders = sent(&s, "renderQueue.render");
    assert_eq!(renders.len(), 1, "{renders:?}");
    assert_eq!(renders[0]["wait"], false);
    assert_eq!(sent(&s, "file.import").len(), 1);
    progress(&s, &task, "EffectCraft: renderQueue.render ");
    hub.close();
}
