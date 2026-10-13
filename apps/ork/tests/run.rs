//! `ork run` end to end: the daemon runs `fake-agent` in fake apps; the fake agent calls the real
//! Orkestar hub when `FAKE_MCP_CALLS` says so.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Pravila).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::io::{BufRead, BufReader, Write as _};
use std::process::{Command, Output, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use common::{Sandbox, sandbox_with_apps};
use orkestar_core::db::Db;
use orkestar_core::repo::{Task, TaskFilter, list_tasks};
use orkestar_proto::{CraftApp, PermissionMode, TaskState};
use orkestar_testkit::make_fake_app_bundle;
use serde_json::{Value, json};

/// VectorCraft and PhotoCraft installed; the daemon started anew with `env(sandbox)`.
fn lab(env: impl Fn(&Sandbox) -> Vec<(&'static str, String)>) -> Sandbox {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    make_fake_app_bundle(&dir, CraftApp::PhotoCraft, "0.7.0").unwrap();
    s.ork(&["daemon", "--stop"]);
    let vars = env(&s);
    let out = s.command(&["daemon"]).envs(vars.iter().map(|(k, v)| (*k, v.as_str()))).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    s
}

fn text(out: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr))
}

fn tasks(s: &Sandbox) -> Vec<Task> {
    let mut all = Db::open(s.home().join("orkestar.db")).unwrap().with(|c| list_tasks(c, &TaskFilter::default())).unwrap();
    all.reverse();
    all
}

fn args_out(s: &Sandbox) -> (&'static str, String) {
    ("FAKE_ARGS_OUT", s.tmp.path().join("args.jsonl").display().to_string())
}

fn runs(s: &Sandbox) -> Vec<Value> {
    std::fs::read_to_string(s.tmp.path().join("args.jsonl")).unwrap_or_default().lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}

fn calls(list: Value) -> (&'static str, String) {
    ("FAKE_MCP_CALLS", list.to_string())
}

fn executed(s: &Sandbox) -> Vec<String> {
    s.app_requests()
        .iter()
        .filter(|r| r["request"]["method"] == "engine.execute")
        .filter_map(|r| r["request"]["params"]["command"].as_str().map(str::to_owned))
        .collect()
}

#[test]
fn per_app_runs_side_by_side_and_single_takes_both_apps() {
    let s = lab(|_| vec![("FAKE_DELAY_MS", "300".into())]);
    let out = s.ork(&["run", "Nacrtaj logo", "--apps", "vectorcraft,photocraft", "--mode", "per_app", "--agent", "claude"]);
    let shown = text(&out);
    assert!(out.status.success(), "{shown}");
    assert!(shown.contains("[vectorcraft·claude] OK") && shown.contains("[photocraft·claude] OK"), "{shown}");
    let per_app = tasks(&s);
    assert_eq!(per_app.len(), 2);
    assert!(per_app.iter().all(|t| t.state == TaskState::Done && t.apps.len() == 1));
    assert!(per_app[0].batch_id.is_some() && per_app[0].batch_id == per_app[1].batch_id);
    let (a, b) = (&per_app[0], &per_app[1]);
    assert!(a.started_at.unwrap() < b.finished_at.unwrap() && b.started_at.unwrap() < a.finished_at.unwrap(), "at the same time");

    let out = s.ork(&["run", "Nacrtaj logo", "--apps", "vectorcraft,photocraft", "--mode", "single", "--agent", "codex"]);
    assert!(out.status.success(), "{}", text(&out));
    let all = tasks(&s);
    assert_eq!(all.len(), 3);
    assert_eq!(all[2].apps, [CraftApp::VectorCraft, CraftApp::PhotoCraft]);
    assert!(text(&out).contains("[vectorcraft+photocraft·codex]"), "{}", text(&out));
}

#[test]
fn dangerously_skip_permissions() {
    let s = lab(|s| vec![args_out(s), calls(json!([{"tool": "app_execute", "arguments": {"app": "vectorcraft", "command": "file.close"}}]))]);
    let out = s.ork(&["run", "Zatvori dokument", "--apps", "vectorcraft", "--dangerously-skip-permissions"]);
    let shown = text(&out);
    assert!(out.status.success(), "{shown}");
    assert!(shown.contains("⚠ Dangerously skip permissions: agent radi u aplikacijama bez ikakvog pitanja (1 zadatak)"), "{shown}");
    assert!(runs(&s)[0]["argv"].as_array().unwrap().contains(&json!("--dangerously-skip-permissions")));
    assert_eq!(tasks(&s)[0].permission, PermissionMode::Dangerous);
    // The hub let the risky command through without asking.
    assert!(executed(&s).contains(&"file.close".to_owned()), "{:?}", executed(&s));
    assert!(s.ok(&["approvals", "--all"]).contains("Nema zahteva"));
    assert!(shown.contains("[vectorcraft·claude] → vectorcraft engine.execute file.close"), "{shown}");
    // In the audit log, with the task.
    let audit: Vec<Value> = serde_json::from_str(&s.ok(&["audit", "--dangerous", "--json"])).unwrap();
    assert_eq!(audit.len(), 1, "{audit:?}");
    assert_eq!(audit[0]["task_id"], json!(tasks(&s)[0].id));
}

#[test]
fn codex_reaches_the_hub_of_this_orkestar_home() {
    // Codex hands an MCP server only a few of its variables (fake-agent does the same); the hub
    // must still find this sandbox's daemon, not the one of the default home.
    let s = lab(|_| vec![calls(json!([{"tool": "app_execute", "arguments": {"app": "vectorcraft", "command": "file.close"}}]))]);
    let out = s.ork(&["run", "Zatvori dokument", "--apps", "vectorcraft", "--agent", "codex", "--dangerously-skip-permissions"]);
    let shown = text(&out);
    assert!(out.status.success(), "{shown}");
    assert!(executed(&s).contains(&"file.close".to_owned()), "{shown}");
    assert!(shown.contains("[vectorcraft·codex] Pozvao sam 1 MCP alat(a), neuspešnih: 0."), "{shown}");
    let audit: Vec<Value> = serde_json::from_str(&s.ok(&["audit", "--dangerous", "--json"])).unwrap();
    assert_eq!(audit.iter().map(|r| r["task_id"].clone()).collect::<Vec<_>>(), [json!(tasks(&s)[0].id)]);
}

#[test]
fn live_output_approvals_and_the_table() {
    let s = lab(|s| {
        vec![
            args_out(s),
            calls(json!([
                {"tool": "app_execute", "arguments": {"app": "vectorcraft", "command": "shape.rectangle", "params": {}}},
                {"tool": "app_screenshot", "arguments": {"app": "vectorcraft"}},
                {"tool": "app_execute", "arguments": {"app": "vectorcraft", "command": "file.close"}},
            ])),
        ]
    });
    s.ok(&["config", "set", "approval_timeout_s", "1"]);
    let out = s.ork(&["run", "Nacrtaj pravougaonik", "--apps", "vectorcraft", "--agent", "claude", "--model", "sonnet"]);
    let shown = text(&out);
    assert!(out.status.success(), "{shown}");
    for line in [
        "[vectorcraft·claude] → vectorcraft engine.execute shape.rectangle",
        "[vectorcraft·claude] → vectorcraft ui.screenshot",
        "[vectorcraft·claude] snimak: ",
        "[vectorcraft·claude] VectorCraft želi: file.close. Čeka odobrenje #",
        "[vectorcraft·claude] ✗ app_execute: This needs the user's approval",
        "[vectorcraft·claude] Pozvao sam 3 MCP alat(a), neuspešnih: 1.",
    ] {
        assert!(shown.contains(line), "{line}\n---\n{shown}");
    }
    // Not twice: the agent's own report of a hub call is left out.
    assert_eq!(shown.matches("engine.execute shape.rectangle").count(), 1, "{shown}");
    let header = shown.lines().find(|l| l.starts_with("aplikacija")).unwrap();
    assert_eq!(header.split_whitespace().collect::<Vec<_>>(), ["aplikacija", "agent", "režim", "stanje", "snimci", "fajlovi", "trajanje"]);
    let row = shown.lines().find(|l| l.starts_with("VectorCraft ")).unwrap();
    let cells: Vec<&str> = row.split("  ").map(str::trim).filter(|c| !c.is_empty()).collect();
    assert_eq!(cells.get(..5), Some(&["VectorCraft", "claude", "Standardno", "gotovo", "1"][..]), "{row}");
    assert!(cells.last().unwrap().ends_with(" s"), "{row}");
    assert_eq!(runs(&s)[0]["argv"].as_array().unwrap().iter().skip_while(|a| *a != "--model").nth(1), Some(&json!("sonnet")));
}

#[test]
fn errors_before_anything_runs() {
    let s = lab(|_| vec![]);
    let out = s.ork(&["run", "x", "--apps", "vectorcraft", "--agent", "both"]);
    assert!(!out.status.success());
    assert!(text(&out).contains("„Oba“ i headless sesije traže vectorcraft-cli"), "{}", text(&out));
    let out = s.ork(&["run", "x", "--apps", "lightcraft"]);
    assert!(text(&out).contains("LightCraft nije instaliran; instaliraj ga sa `ork install lightcraft`"), "{}", text(&out));
    let out = s.ork(&["run", "x"]);
    assert!(text(&out).contains("--apps vectorcraft,photocraft) ili --all"), "{}", text(&out));
    assert!(tasks(&s).is_empty());
}

#[test]
fn all_detach_and_the_prompt_from_stdin_or_a_file() {
    let s = lab(|s| vec![args_out(s)]);
    let mut child = s.command(&["run", "--all", "--detach"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(b"Prompt sa stdin-a").unwrap();
    let out = child.wait_with_output().unwrap();
    let shown = text(&out);
    assert!(out.status.success() && shown.starts_with("serija r"), "{shown}");
    let all = tasks(&s);
    assert_eq!(
        all.iter().map(|t| t.apps.clone()).collect::<Vec<_>>(),
        [vec![CraftApp::VectorCraft], vec![CraftApp::PhotoCraft]],
        "every installed app"
    );
    assert!(all.iter().all(|t| t.prompt == "Prompt sa stdin-a"));
    let file = s.tmp.path().join("prompt.md");
    std::fs::write(&file, "Prompt iz fajla").unwrap();
    let out = s.ork(&["run", "-f", file.to_str().unwrap(), "--apps", "photocraft", "--mode", "single", "--agent", "codex"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(runs(&s).iter().any(|r| r["stdin"].as_str().unwrap().ends_with("Prompt iz fajla")));
}

#[test]
fn ctrl_c_cancels_the_batch() {
    let s = lab(|_| vec![("FAKE_DELAY_MS", "4000".into())]);
    let mut child = s
        .command(&["run", "Dugo", "--apps", "vectorcraft,photocraft", "--mode", "per_app"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let stdout = child.stdout.take().unwrap();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            let _ = tx.send(line);
        }
    });
    let started = Instant::now();
    let mut seen = Vec::new();
    while !seen.iter().any(|l: &String| l.ends_with(" radi")) {
        seen.push(rx.recv_timeout(Duration::from_secs(20)).unwrap());
        assert!(started.elapsed() < Duration::from_secs(20));
    }
    Command::new("kill").args(["-INT", &child.id().to_string()]).status().unwrap();
    let status = child.wait().unwrap();
    seen.extend(rx.try_iter());
    let all = seen.join("\n");
    assert!(all.contains("Ctrl+C: otkazujem seriju"), "{all}");
    assert!(!status.success(), "the batch did not succeed");
    assert!(tasks(&s).iter().all(|t| t.state == TaskState::Cancelled), "{:?}", tasks(&s).iter().map(|t| t.state).collect::<Vec<_>>());
    assert!(all.contains("otkazan"), "{all}");
}
