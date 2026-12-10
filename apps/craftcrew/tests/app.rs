// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::path::{Path, PathBuf};
use std::process::Stdio;

use common::{Sandbox, sandbox_with_apps};
use craftcrew_core::db::Db;
use craftcrew_core::repo::{TaskFilter, list_events, list_tasks};
use craftcrew_proto::{CraftApp, TaskKind, TaskState};
use craftcrew_testkit::make_fake_app_bundle;
use serde_json::{Value, json};

/// A sandbox whose daemon (and so every app it starts) logs fake-craft requests to `<tmp>/requests.jsonl`.
fn sandbox_logging_requests() -> (Sandbox, PathBuf, Vec<u16>) {
    let (s, apps, ports) = sandbox_with_apps();
    s.ok(&["daemon", "--stop"]);
    let out = s.command(&["daemon"]).env("FAKE_CRAFT_LOG", s.tmp.path().join("requests.jsonl")).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    (s, apps, ports)
}

/// The requests the fake apps received, in order.
fn requests(s: &Sandbox) -> Vec<Value> {
    std::fs::read_to_string(s.tmp.path().join("requests.jsonl"))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter_map(|e| e.get("request").cloned())
        .collect()
}

fn stderr(out: &std::process::Output) -> String {
    assert!(!out.status.success(), "{out:?}");
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// `<path> (W×H, N B)`
fn shot_path(out: &str) -> PathBuf {
    PathBuf::from(out.trim_end().rsplit_once(" (").unwrap().0)
}

fn is_png(path: &Path) -> bool {
    std::fs::read(path).unwrap().starts_with(b"\x89PNG\r\n\x1a\n")
}

#[test]
fn call_inspect_and_screenshot_through_the_daemon() {
    let (s, apps, _) = sandbox_logging_requests();
    make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    s.ok(&["apps", "start", "vectorcraft"]);

    let inspect: Value = serde_json::from_str(&s.ok(&["app", "vectorcraft", "inspect"])).unwrap();
    assert_eq!(inspect["app"], "vectorcraft");

    let params = r#"{"command": "shape.rectangle", "params": {"x": 1, "y": 2}}"#;
    let result: Value = serde_json::from_str(&s.ok(&["app", "VectorCraft", "call", "engine.execute", params])).unwrap();
    assert_eq!(result["command"], "shape.rectangle");
    // Without JSON the params are `{}`.
    let commands: Value = serde_json::from_str(&s.ok(&["app", "vectorcraft", "call", "engine.commands", "--read"])).unwrap();
    assert!(commands.as_array().is_some_and(|c| !c.is_empty()));

    // Into ~/CraftCrew/screenshots by default, without taking the focus.
    let out = s.ok(&["app", "vectorcraft", "screenshot"]);
    let shot = shot_path(&out);
    assert!(out.contains(" (8×6, ") && out.ends_with(" B)\n"), "{out}");
    assert_eq!(shot.parent().unwrap(), s.workspace().join("screenshots"));
    let name = shot.file_name().unwrap().to_str().unwrap();
    assert!(name.starts_with("vectorcraft-") && name.ends_with(".png") && name.len() == "vectorcraft-20261012-120000.png".len(), "{name}");
    assert!(is_png(&shot));

    // `--out` relative to the working directory; nothing is left in screenshots.
    let cwd = s.tmp.path().join("here");
    std::fs::create_dir_all(&cwd).unwrap();
    let out = s.command(&["app", "vectorcraft", "screenshot", "--out", "window.png"]).current_dir(&cwd).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    assert_eq!(shot_path(&String::from_utf8(out.stdout).unwrap()), cwd.canonicalize().unwrap().join("window.png"));
    assert!(is_png(&cwd.join("window.png")));
    assert_eq!(std::fs::read_dir(s.workspace().join("screenshots")).unwrap().count(), 1);

    let shots: Vec<Value> = requests(&s).into_iter().filter(|r| r["method"] == "ui.screenshot").collect();
    assert_eq!(shots.len(), 2);
    assert!(shots.iter().all(|r| r["params"]["focus"] == false), "{shots:?}");

    // Every call is a finished `app_command` task with a tool call and its result.
    let db = Db::open(s.home().join("craftcrew.db")).unwrap();
    let tasks = db.with(|c| list_tasks(c, &TaskFilter::default())).unwrap();
    assert_eq!(tasks.len(), 5, "{tasks:?}");
    assert!(tasks.iter().all(|t| t.kind == TaskKind::AppCommand && t.state == TaskState::Done && t.apps == [CraftApp::VectorCraft]));
    let execute = tasks.iter().find(|t| t.prompt.starts_with("vectorcraft:engine.execute")).unwrap();
    let events = db.with(|c| list_events(c, &execute.id, 0, None)).unwrap();
    let kinds: Vec<&str> = events.iter().map(|e| e.kind.as_str()).collect();
    assert_eq!(kinds, ["tool_call", "tool_result"]);
    assert_eq!(events[0].payload["name"], "vectorcraft:engine.execute");
    assert_eq!(events[0].payload["input"]["params"], json!({"x": 1, "y": 2}));
    assert_eq!(events[1].payload["ok"], true);
    let screenshot = tasks.iter().find(|t| t.prompt.starts_with("vectorcraft:ui.screenshot")).unwrap();
    let kinds: Vec<String> = db.with(|c| list_events(c, &screenshot.id, 0, None)).unwrap().into_iter().map(|e| e.kind).collect();
    assert_eq!(kinds, ["tool_call", "tool_result", "screenshot"]);

    // The rectangle is unsaved, so a regular quit would wait for the user.
    s.ok(&["apps", "stop", "vectorcraft", "--force"]);
}

#[test]
fn errors_are_reported_and_recorded() {
    let (s, apps, _) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();

    assert_eq!(
        stderr(&s.craftcrew(&["app", "vectorcraft", "inspect"])),
        "error: VectorCraft is not running; start it with `craftcrew apps start vectorcraft`\n"
    );
    assert_eq!(stderr(&s.craftcrew(&["app", "filmcraft", "screenshot"])), "error: FilmCraft is not installed\n");
    // The name reserved for the picture is not left behind.
    assert_eq!(std::fs::read_dir(s.workspace().join("screenshots")).map_or(0, Iterator::count), 0);
    assert!(stderr(&s.craftcrew(&["app", "gimp", "inspect"])).contains("vectorcraft"));

    s.ok(&["apps", "start", "vectorcraft"]);
    assert!(
        stderr(&s.craftcrew(&["app", "vectorcraft", "call", "engine.execute", "{not json"])).starts_with("error: the parameters are not valid JSON")
    );
    assert!(
        stderr(&s.craftcrew(&["app", "vectorcraft", "call", "engine.execute", "[1]"])).starts_with("error: the parameters must be a JSON object")
    );
    assert_eq!(
        stderr(&s.craftcrew(&["app", "vectorcraft", "call", "engine.execute", r#"{"command": "nope"}"#])),
        "error: VectorCraft: engine.execute: unknown command `nope`\n"
    );

    let db = Db::open(s.home().join("craftcrew.db")).unwrap();
    let tasks = db.with(|c| list_tasks(c, &TaskFilter::default())).unwrap();
    let failed: Vec<_> = tasks.iter().filter(|t| t.state == TaskState::Failed).collect();
    assert_eq!(failed.len(), 1, "{tasks:?}");
    assert_eq!(failed[0].error.as_deref(), Some("VectorCraft: engine.execute: unknown command `nope`"));
    let events = db.with(|c| list_events(c, &failed[0].id, 0, None)).unwrap();
    assert_eq!(events.last().unwrap().payload["ok"], false);
    s.ok(&["apps", "stop", "vectorcraft"]);
}

#[test]
fn photocraft_token_and_jobs() {
    let (s, apps, _) = sandbox_logging_requests();
    make_fake_app_bundle(&apps, CraftApp::PhotoCraft, "0.7.0").unwrap();
    s.ok(&["apps", "start", "photocraft"]);

    let params = r#"{"command": "file.new", "params": {"width": 64, "height": 48}}"#;
    let result: Value = serde_json::from_str(&s.ok(&["app", "photocraft", "call", "engine.execute", params])).unwrap();
    assert_eq!(result["command"], "file.new", "the job's result");
    let shot = shot_path(&s.ok(&["app", "photocraft", "screenshot"]));
    assert!(is_png(&shot));

    let methods: Vec<String> = requests(&s).iter().filter_map(|r| r["method"].as_str().map(str::to_owned)).collect();
    assert_eq!(methods.first().map(String::as_str), Some("auth"));
    assert!(methods.contains(&"jobs.list".to_owned()), "{methods:?}");
    let execute = requests(&s).into_iter().find(|r| r["method"] == "engine.execute").unwrap();
    assert_eq!(execute["params"]["wait"], false);
    s.ok(&["apps", "stop", "photocraft"]);
}

#[test]
fn an_app_restarted_on_another_port_is_reached_again() {
    let (s, apps, _) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::LightCraft, "0.5.0").unwrap();
    s.ok(&["apps", "start", "lightcraft"]);
    assert_eq!(serde_json::from_str::<Value>(&s.ok(&["app", "lightcraft", "inspect"])).unwrap()["app"], "lightcraft");

    s.ok(&["apps", "stop", "lightcraft"]);
    let port = craftcrew_testkit::unused_port();
    s.ok(&["config", "set", "apps.lightcraft.control_port", &port.to_string()]);
    s.ok(&["apps", "start", "lightcraft"]);
    // The daemon's connection to the old instance is gone; the call goes to the new port.
    let commands: Value = serde_json::from_str(&s.ok(&["app", "lightcraft", "call", "engine.commands"])).unwrap();
    assert!(commands.as_array().is_some_and(|c| c.iter().any(|c| c["id"] == "photo.rate")), "{commands}");
    s.ok(&["apps", "stop", "lightcraft"]);
}

#[test]
fn a_closed_stdout_is_not_a_panic() {
    // `craftcrew app … inspect | head -1`: the reader goes away before `craftcrew` writes.
    let (s, apps, _) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    s.ok(&["apps", "start", "vectorcraft"]);
    let mut child = s.command(&["app", "vectorcraft", "inspect"]).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    drop(child.stdout.take());
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "{out:?}");
    assert!(out.stderr.is_empty(), "{}", String::from_utf8_lossy(&out.stderr));
    s.ok(&["apps", "stop", "vectorcraft"]);
}

#[test]
fn the_window_is_raised_only_when_asked() {
    let (s, apps, _) = sandbox_logging_requests();
    make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    make_fake_app_bundle(&apps, CraftApp::LightCraft, "0.5.0").unwrap();
    s.ok(&["apps", "start", "vectorcraft"]);
    s.ok(&["apps", "start", "lightcraft"]);
    for app in ["vectorcraft", "lightcraft"] {
        s.ok(&["app", app, "screenshot"]);
        s.ok(&["app", app, "screenshot", "--focus"]);
    }
    let methods: Vec<(String, Value)> = requests(&s)
        .into_iter()
        // Starting reads `ui.inspect` and the command list; VectorCraft's connections begin with `auth`.
        .filter(|r| !matches!(r["method"].as_str(), Some("ui.inspect" | "engine.commands" | "auth")))
        .map(|r| (r["method"].as_str().unwrap().to_owned(), r["params"]["focus"].clone()))
        .collect();
    // VectorCraft's screenshot takes `focus`; LightCraft's has none, so `ui.focus` comes first.
    let expected: Vec<(String, Value)> = [
        ("ui.screenshot", json!(false)),
        ("ui.screenshot", json!(true)),
        ("ui.screenshot", Value::Null),
        ("ui.focus", Value::Null),
        ("ui.screenshot", Value::Null),
    ]
    .into_iter()
    .map(|(m, f)| (m.to_owned(), f))
    .collect();
    assert_eq!(methods, expected);
    s.ok(&["apps", "stop", "vectorcraft"]);
    s.ok(&["apps", "stop", "lightcraft"]);
}
