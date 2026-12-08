//! `config.toml` says when it is wrong: a setting typed wrong is named (with the one that was
//! meant) in `doctor`, in the daemon's log once and after `config set`; a file that cannot be
//! used is in `doctor` while the tasks wait, and they start when it is fixed.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::fs;
use std::time::{Duration, Instant};

use common::{Sandbox, claude_run, sandbox_answering};
use craftcrew_proto::ipc::DoctorReport;
use serde_json::Value;

fn stderr(out: &std::process::Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn log(s: &Sandbox) -> String {
    fs::read_to_string(s.home().join("logs/daemon.log")).unwrap_or_default()
}

/// Wait until `ready` (at most `secs`).
fn until(secs: u64, what: &str, mut ready: impl FnMut() -> bool) {
    let start = Instant::now();
    while !ready() {
        assert!(start.elapsed() < Duration::from_secs(secs), "{what}");
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn state_of(s: &Sandbox, id: &str) -> String {
    let task: Value = serde_json::from_str(&s.ok(&["show", id, "--json"])).unwrap();
    task["state"].as_str().unwrap().to_owned()
}

const SAID: &str = "unknown setting \"default_permision\" (did you mean \"default_permission\"?): it changes nothing";

#[test]
fn a_setting_typed_wrong_is_named_with_the_one_that_was_meant() {
    let s = Sandbox::new();
    s.ok(&["daemon"]);
    let file = s.home().join("config.toml");
    let good = s.config();
    assert!(!log(&s).contains("unknown setting"), "{}", log(&s));
    fs::write(&file, format!("default_permision = \"read\"\n{good}")).unwrap();

    // The setting that was meant keeps its default: the mistake changes nothing, which is why it is said.
    assert_eq!(s.ok(&["config", "get", "default_permission"]).trim(), "standard");

    // `doctor`: as text and in the report.
    let out = s.ok(&["doctor"]);
    assert!(out.starts_with(&format!("Settings (config.toml)\n  ⚠ {SAID}\n\nAgents")), "{out}");
    let report: DoctorReport = serde_json::from_str(&s.ok(&["doctor", "--json"])).unwrap();
    assert_eq!(report.settings.error, None);
    let unknown: Vec<(&str, Option<&str>)> = report.settings.unknown.iter().map(|u| (u.key.as_str(), u.nearest.as_deref())).collect();
    assert_eq!(unknown, [("default_permision", Some("default_permission"))]);

    // The daemon's log: once, however often the scheduler looks at the file.
    until(5, "the log names the setting", || log(&s).contains(SAID));
    std::thread::sleep(Duration::from_millis(1300));
    assert_eq!(log(&s).matches(SAID).count(), 1, "{}", log(&s));

    // After `config set` of another setting; the mistake itself is refused with the same hint.
    let out = s.craftcrew(&["config", "set", "max_turns", "30"]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "max_turns = 30\n");
    assert_eq!(stderr(&out), format!("⚠ config.toml: {SAID}\n"));
    let out = s.craftcrew(&["config", "set", "default_permision", "read"]);
    assert!(!out.status.success());
    assert!(
        stderr(&out).starts_with("error: unknown setting \"default_permision\" (did you mean \"default_permission\"?); there are: "),
        "{}",
        stderr(&out)
    );

    // The file changed (`config set` wrote it) with the same mistake in it: nothing new to say.
    std::thread::sleep(Duration::from_millis(1300));
    assert_eq!(log(&s).matches(SAID).count(), 1, "{}", log(&s));

    // Fixed: said once too, and `doctor` has nothing about the settings.
    fs::write(&file, &good).unwrap();
    until(5, "the log says the file is right again", || log(&s).contains("is used as it is written again"));
    let out = s.ok(&["doctor"]);
    assert!(out.starts_with("Agents"), "{out}");
    let out = s.craftcrew(&["config", "set", "max_turns", "31"]);
    assert_eq!(stderr(&out), "");
}

#[test]
fn a_file_that_cannot_be_used_is_in_doctor_while_the_tasks_wait() {
    let s = sandbox_answering(&[claude_run("a-1", "The first is done.", true), claude_run("b-1", "The second is done.", true)]);
    // One task at a time, each a couple of seconds long (the fake agent waits before every line).
    s.ok(&["config", "set", "concurrency.claude", "1"]);
    s.ok(&["daemon", "--stop"]);
    let fixtures = s.tmp.path().join("answers");
    let out = s.command(&["daemon"]).env("FAKE_FIXTURE_DIR_CLAUDE", &fixtures).env("FAKE_DELAY_MS_CLAUDE", "700").output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let id_of = |out: String| out.split_whitespace().find(|w| w.len() == 6 && w.chars().all(|c| c.is_ascii_alphanumeric())).unwrap().to_owned();
    let first = id_of(s.ok(&["run", "Draw the first", "--apps", "vectorcraft", "--agent", "claude", "--detach"]));
    let second = id_of(s.ok(&["run", "Draw the second", "--apps", "vectorcraft", "--agent", "claude", "--detach"]));
    until(5, "the first task runs", || state_of(&s, &first) == "running");
    assert_eq!(state_of(&s, &second), "queued");

    // The file breaks while the second task waits for its turn.
    let file = s.home().join("config.toml");
    let good = s.config();
    fs::write(&file, format!("max_turns = = 5\n{good}")).unwrap();

    // `doctor` still answers, says why nothing starts and how many wait, and fails.
    let out = s.craftcrew(&["doctor"]);
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(text.starts_with("Settings (config.toml)\n  ⚠ the settings cannot be used: "), "{text}");
    let line = text.lines().nth(1).unwrap();
    assert!(line.contains("config.toml is not valid: ") && line.ends_with("; 1 task waits until it is fixed"), "{line}");
    assert!(text.contains("\nAgents (subscription only, no API keys)\n"), "the rest of the report is there: {text}");
    assert!(stderr(&out).contains("error: the settings cannot be used"), "{}", stderr(&out));
    let report: DoctorReport = serde_json::from_str(&String::from_utf8_lossy(&s.craftcrew(&["doctor", "--json"]).stdout)).unwrap();
    assert!(report.settings.error.as_deref().is_some_and(|e| e.contains("is not valid")), "{:?}", report.settings);
    assert_eq!(report.settings.waiting_tasks, 1);

    // The log says it once, as an error.
    until(5, "the log says the settings cannot be used", || log(&s).contains("settings: the settings cannot be used: "));

    // The first task ends; the second does not start while the file is broken.
    until(15, "the first task ends", || state_of(&s, &first) == "done");
    std::thread::sleep(Duration::from_millis(1500));
    assert_eq!(state_of(&s, &second), "queued");
    assert_eq!(log(&s).matches("settings: the settings cannot be used: ").count(), 1, "{}", log(&s));

    // Fixed: it starts by itself and ends.
    fs::write(&file, &good).unwrap();
    until(15, "the second task ends after the file is fixed", || state_of(&s, &second) == "done");
    assert!(log(&s).contains("is used as it is written again"), "{}", log(&s));
    assert!(s.ok(&["doctor"]).starts_with("Agents"));
}
