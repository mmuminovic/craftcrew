//! An app agents use only headless (PdfCraft, `CraftApp::works_headless`): every task works in a
//! session of its official CLI (`fake-craft` installed as `pdfcraft-cli`) in the task folder; its
//! window is never started or asked for anything.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::time::Duration;

use common::sandbox_with_apps;
use craftcrew_core::db::Db;
use craftcrew_core::repo::{TaskFilter, list_tasks};
use craftcrew_ipc::Client;
use craftcrew_proto::{CraftApp, TaskState};
use craftcrew_testkit::{fake_craft_bin, make_fake_app_bundle};
use serde_json::Value;

/// What the fake agent does through the hub.
const CALLS: &str = r#"[
  {"tool": "apps_list", "arguments": {}},
  {"tool": "app_execute", "arguments": {"app": "pdfcraft", "command": "page.insert", "params": {"path": "$TASK_DIR/cover.pdf", "at": 0}}},
  {"tool": "app_inspect", "arguments": {"app": "pdfcraft"}}
]"#;

#[test]
fn pdfcraft_works_only_headless() {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::PdfCraft, "0.19.0").unwrap();
    let bin = s.home().join("bin/pdfcraft/0.19.0");
    std::fs::create_dir_all(&bin).unwrap();
    std::os::unix::fs::symlink(fake_craft_bin().unwrap(), bin.join("pdfcraft-cli")).unwrap();

    // Its window is never started with a channel.
    let out = s.craftcrew(&["apps", "start", "pdfcraft"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("PdfCraft works without its window"), "{out:?}");

    s.craftcrew(&["daemon", "--stop"]);
    let out = s.command(&["daemon"]).env("FAKE_MCP_CALLS", CALLS).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let _c = Client::connect(&s.socket()).unwrap().with_timeout(Duration::from_secs(60));
    s.ok(&["run", "Put the cover first.", "--apps", "pdfcraft"]);

    let db = Db::open(s.home().join("craftcrew.db")).unwrap();
    let tasks = db.with(|c| list_tasks(c, &TaskFilter::default())).unwrap();
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0].state, TaskState::Done, "{tasks:?}");
    assert!(!tasks[0].headless, "the task itself is an ordinary one; only the app is used headless");

    let (headless, window): (Vec<Value>, Vec<Value>) = s.app_requests().into_iter().partition(|e| e.get("headless").is_some());
    assert!(window.is_empty(), "the window was asked: {window:?}");
    assert!(headless.iter().any(|e| e["tool"] == "command_run" && e["arguments"]["id"] == "page.insert"), "{headless:?}");
    // The app was not started: nothing of it runs.
    let apps: Value = serde_json::from_str(&s.ok(&["apps", "--json"])).unwrap();
    let pdf = apps.as_array().unwrap().iter().find(|a| a["app"] == "pdfcraft").unwrap();
    assert_eq!(pdf["running"], false, "{pdf}");
}
