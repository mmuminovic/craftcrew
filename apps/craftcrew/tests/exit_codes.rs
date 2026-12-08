//! What a script can rely on: `craftcrew` never dies of a closed stdout, each way of ending has
//! its exit code (`craftcrew --help` lists them), and with `--json` an error is a JSON object on
//! stdout.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::process::{Command, Output, Stdio};

use common::{BIN, Sandbox, claude_run, plan_answer, plan_phase, sandbox_answering};
use serde_json::{Value, json};

/// An answer that asks before it starts (`craftcrew_proto::questions`).
const QUIZ: &str = "One question first.\n\n```craftcrew-questions\n{\"questions\": [{\"id\": \"look\", \"question\": \"Which look?\", \"options\": [\"Calm\", \"Bold\"]}]}\n```";

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// `craftcrew <args>` with nobody reading its stdout (the pipe is closed before it writes).
fn with_stdout_closed(s: &Sandbox, args: &[&str]) -> Output {
    let mut child = s.command(args).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    drop(child.stdout.take());
    child.wait_with_output().unwrap()
}

#[test]
fn a_closed_stdout_is_not_a_crash() {
    let s = Sandbox::new();
    s.ok(&["daemon"]);
    // The acceptance's own command, in a shell that reports the left side of the pipe.
    let out = Command::new("/bin/bash").args(["-c", "set -o pipefail; \"$0\" tasks --json | true"]).arg(BIN).envs(s.env()).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(!stderr(&out).contains("panicked"), "{}", stderr(&out));

    // Every kind of output that used `println!`: none panics (exit code 101) when no one reads.
    for args in [
        &["tasks", "--json"][..],
        &["tasks"],
        &["templates", "list", "--json"],
        &["templates", "list"],
        &["skills", "list"],
        &["session", "list"],
        &["session", "list", "--json"],
        &["tts", "status"],
        &["apps"],
        &["config", "get", "default_permission"],
        &["--help"],
    ] {
        let out = with_stdout_closed(&s, args);
        assert_eq!(out.status.code(), Some(0), "craftcrew {args:?}: {out:?}");
        assert!(!stderr(&out).contains("panicked"), "craftcrew {args:?}: {}", stderr(&out));
    }
    // An error is still an error, with its own code, not a panic.
    let out = with_stdout_closed(&s, &["show", "zzzzzz", "--json"]);
    assert_eq!(out.status.code(), Some(4), "{out:?}");
}

#[test]
fn every_way_of_ending_has_its_exit_code() {
    let phases = json!([plan_phase("logo", &["vectorcraft"])]);
    let s = sandbox_answering(&[
        claude_run("ok-1", "Done.", true),
        claude_run("bad-1", "The app would not open the file.", false),
        claude_run("plan-1", &plan_answer(phases), true),
        claude_run("quiz-1", QUIZ, true),
    ]);
    let code = |args: &[&str]| {
        let out = s.craftcrew(args);
        (out.status.code().unwrap(), stdout(&out), stderr(&out))
    };

    // 0: done.
    assert_eq!(code(&["config", "get", "default_permission"]).0, 0);
    let (exit, out, err) = code(&["run", "Draw", "--apps", "vectorcraft", "--agent", "claude"]);
    assert_eq!(exit, 0, "{out}{err}");

    // 2: wrong usage, from the parser and from the command's own check of its arguments.
    assert_eq!(code(&["no-such-command"]).0, 2);
    assert_eq!(code(&["tasks", "--state", "bogus"]).0, 2);
    assert_eq!(code(&["daemon", "--if-idle"]).0, 2);
    let (exit, _, err) = code(&["apps", "status", "photoshop"]);
    assert_eq!(exit, 2, "{err}");

    // 4: not found.
    let (exit, _, err) = code(&["show", "zzzzzz"]);
    assert_eq!((exit, err.as_str()), (4, "error: no task \"zzzzzz\"\n"));
    assert_eq!(code(&["resume", "zzzzzz"]).0, 4);
    assert_eq!(code(&["session", "phases", "nosuchsession"]).0, 4);
    let (exit, _, err) = code(&["templates", "show", "no-such-template"]);
    assert_eq!(exit, 4, "{err}");
    let (exit, _, err) = code(&["recipe", "show", "no-such-recipe"]);
    assert_eq!(exit, 4, "{err}");
    let (exit, _, err) = code(&["recipe", "resume", "nosuchrun"]);
    assert_eq!(exit, 4, "{err}");

    // 1: any other failure.
    let (exit, _, err) = code(&["config", "set", "default_permission", "sometimes"]);
    assert_eq!(exit, 1, "{err}");

    // 5: the task the command followed failed.
    let (exit, out, err) = code(&["run", "Open it", "--apps", "vectorcraft", "--agent", "claude"]);
    assert_eq!(exit, 5, "{out}{err}");
    assert!(err.contains("error: 1 of 1 tasks failed"), "{err}");

    // 6: the work stopped for the user; where it stands is on stdout, and there is no error.
    let (exit, out, err) = code(&["session", "send", "--plan-first", "--app", "vectorcraft", "--agent", "claude", "A fox logo"]);
    assert_eq!(exit, 6, "{out}{err}");
    assert!(out.contains("the plan waits for your decision"), "{out}");
    assert!(!err.contains("error:"), "{err}");

    // 6 too: the agent asked instead of working.
    let (exit, out, err) = code(&["session", "send", "--app", "vectorcraft", "--agent", "claude", "A poster"]);
    assert_eq!(exit, 6, "{out}{err}");
    assert!(out.contains("The agent asks before it starts:") && out.contains("Which look?"), "{out}");
    assert!(!err.contains("error:"), "{err}");

    // 3: the daemon is not available.
    s.ok(&["daemon", "--stop"]);
    let (exit, _, err) = code(&["daemon", "--status"]);
    assert_eq!((exit, err.as_str()), (3, "error: daemon is not running\n"));
    let far = s.tmp.path().join("x".repeat(120));
    let out = s.command(&["tasks"]).env("CRAFTCREW_HOME", &far).output().unwrap();
    assert_eq!(out.status.code(), Some(3), "{out:?}");
    assert!(stderr(&out).contains("the socket path is too long"), "{}", stderr(&out));
}

#[test]
fn with_json_an_error_is_a_json_object_on_stdout() {
    let s = Sandbox::new();
    let parsed = |args: &[&str]| {
        let out = s.craftcrew(args);
        let text = stdout(&out);
        let value: Value =
            serde_json::from_str(&text).unwrap_or_else(|e| panic!("craftcrew {args:?} printed no JSON ({e}): {text:?} / {}", stderr(&out)));
        (out.status.code().unwrap(), value, stderr(&out))
    };
    // The daemon's answer.
    let (exit, error, err) = parsed(&["show", "zzzzzz", "--json"]);
    assert_eq!(exit, 4);
    assert_eq!(error, json!({"error": "no task \"zzzzzz\"", "kind": "not_found", "exit_code": 4}));
    assert_eq!(err, "", "nothing on stderr: the error is where the script reads");
    let (exit, error, _) = parsed(&["templates", "show", "no-such-template", "--json"]);
    assert_eq!((exit, error["kind"].as_str()), (4, Some("not_found")));
    // The command line itself.
    let (exit, error, err) = parsed(&["tasks", "--state", "bogus", "--json"]);
    assert_eq!((exit, error["kind"].as_str(), error["exit_code"].as_u64()), (2, Some("usage"), Some(2)));
    assert!(error["error"].as_str().unwrap().contains("bogus"), "{error}");
    assert_eq!(err, "");
    // The daemon not being there.
    s.ok(&["daemon", "--stop"]);
    let far = s.tmp.path().join("x".repeat(120));
    let out = s.command(&["tasks", "--json"]).env("CRAFTCREW_HOME", &far).output().unwrap();
    let error: Value = serde_json::from_str(&stdout(&out)).unwrap();
    assert_eq!((out.status.code(), error["kind"].as_str(), error["exit_code"].as_u64()), (Some(3), Some("daemon_unavailable"), Some(3)));

    // Without --json nothing changes: text on stderr, nothing on stdout.
    let out = s.craftcrew(&["show", "zzzzzz"]);
    assert_eq!((out.status.code(), stdout(&out).as_str(), stderr(&out).as_str()), (Some(4), "", "error: no task \"zzzzzz\"\n"));
}

#[test]
fn help_names_the_agents_and_the_exit_codes() {
    let s = Sandbox::new();
    let help = s.ok(&["--help"]);
    assert!(help.contains("Claude Code, Codex and Gemini"), "{help}");
    for code in ["0 done", "1 failed", "2 wrong usage", "3 the daemon is not available", "4 not found", "5 the task", "6 the work stopped for you"] {
        assert!(help.contains(code), "{code} in:\n{help}");
    }
    assert!(help.contains("With --json an error is one JSON object on stdout"), "{help}");
    assert!(!s.home().exists(), "--help starts nothing");
}
