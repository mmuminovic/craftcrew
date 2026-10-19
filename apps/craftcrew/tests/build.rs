// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! `craftcrew build`: an app built from a local git repository with a stand-in `cargo` (no
//! network, nothing compiled).
mod common;

use common::sandbox_with_apps;
use craftcrew_core::db::Db;
use craftcrew_core::repo::{list_audit, list_updates};
use craftcrew_proto::CraftApp;
use craftcrew_testkit::{fake_cargo, make_fake_git_repo};
use serde_json::{Value, json};

#[test]
fn craftcrew_build_from_a_tag() {
    let (s, _, _) = sandbox_with_apps();
    let repo = make_fake_git_repo(&s.tmp.path().join("origin"), &["v1.0.0"]).unwrap();
    let cargo = fake_cargo(s.tmp.path(), false).unwrap();
    s.ok(&["config", "set", "apps.vectorcraft.repo", repo.to_str().unwrap()]);
    let wrong = s.craftcrew(&["config", "set", "apps.vectorcraft.source", "svn"]);
    assert!(!wrong.status.success());
    assert!(String::from_utf8_lossy(&wrong.stderr).contains("allowed values: release, git"), "{wrong:?}");
    // The daemon started next builds with the stand-in cargo.
    s.ok(&["daemon", "--stop"]);
    let out = s.command(&["build", "vectorcraft", "--ref", "v1.0.0", "--yes"]).env("CRAFTCREW_CARGO", &cargo).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let text = String::from_utf8(out.stdout).unwrap();
    let dir = s.home().join("apps/vectorcraft");
    assert!(text.contains("VectorCraft: build 1.0.0 from source\n"), "{text}");
    assert!(text.contains("    2. I will check out v1.0.0.\n"), "{text}");
    assert!(text.contains(&format!("VectorCraft 1.0.0 is built from source: {}\n", dir.join("1.0.0-src").display())), "{text}");
    let manifest: Value = serde_json::from_str(&std::fs::read_to_string(dir.join("1.0.0-src/craftcrew-install.json")).unwrap()).unwrap();
    assert_eq!((manifest["source"].as_str(), manifest["commit"].as_str().map(str::len)), (Some("git"), Some(40)));
    assert_eq!(std::fs::read_to_string(dir.join("current")).unwrap().trim(), "1.0.0-src");
    assert!(s.home().join("logs/build/vectorcraft-1.0.0.log").is_file());
    let status = s.ok(&["apps", "status", "vectorcraft"]);
    assert!(status.contains("version:  1.0.0"), "{status}");
}

/// `source = "git"`: `update` builds the new release's tag (quitting and restarting the running
/// app), `rollback` goes back to the previous folder; both are recorded as builds.
#[test]
fn update_and_roll_back_from_source() {
    let (s, _, _) = sandbox_with_apps();
    let repo = make_fake_git_repo(&s.tmp.path().join("origin"), &["v1.0.0", "v1.1.0"]).unwrap();
    let cargo = fake_cargo(s.tmp.path(), false).unwrap();
    let releases = s.tmp.path().join("releases");
    std::fs::create_dir_all(&releases).unwrap();
    let latest = json!({"tag_name": "v1.1.0", "name": "VectorCraft v1.1.0", "published_at": "2026-10-19T00:00:00Z", "assets": []});
    std::fs::write(releases.join("vectorcraft.json"), latest.to_string()).unwrap();
    s.ok(&["config", "set", "updates.release_url", &format!("file://{}/{{app}}.json", releases.display())]);
    s.ok(&["config", "set", "apps.vectorcraft.repo", repo.to_str().unwrap()]);
    s.ok(&["config", "set", "apps.vectorcraft.source", "git"]);
    s.ok(&["daemon", "--stop"]);
    let run = |args: &[&str]| {
        let out = s.command(args).env("CRAFTCREW_CARGO", &cargo).output().unwrap();
        assert!(out.status.success(), "craftcrew {args:?}: {out:?}");
        String::from_utf8(out.stdout).unwrap()
    };
    let dir = s.home().join("apps/vectorcraft");
    let current = || std::fs::read_to_string(dir.join("current")).unwrap().trim().to_owned();

    run(&["build", "vectorcraft", "--ref", "v1.0.0", "--yes"]);
    run(&["apps", "start", "vectorcraft"]);
    let apps: Vec<Value> = serde_json::from_str(&run(&["apps", "--json"])).unwrap();
    assert_eq!((apps[0]["source"].as_str(), apps[0]["commit"].as_str().map(str::len)), (Some("git"), Some(7)));
    let updates: Vec<Value> = serde_json::from_str(&run(&["updates", "--refresh", "--json"])).unwrap();
    assert_eq!((updates[0]["state"].as_str(), updates[0]["source"].as_str()), (Some("update_available"), Some("git")));
    assert_eq!(updates[0]["build_log"], json!(s.home().join("logs/build/vectorcraft-1.1.0.log").display().to_string()));

    // The update builds v1.1.0: VectorCraft is quit before, started again after.
    let out = run(&["update", "vectorcraft", "--yes"]);
    assert!(out.contains("VectorCraft: update 1.0.0 → 1.1.0\n"), "{out}");
    assert!(out.contains("    1. I will quit VectorCraft the regular way (pid "), "{out}");
    assert!(out.contains("I will check out v1.1.0."), "{out}");
    assert!(out.contains("VectorCraft was restarted with the control channel."), "{out}");
    assert_eq!(current(), "1.1.0-src");
    let status = run(&["apps", "status", "vectorcraft"]);
    assert!(status.contains("version:  1.1.0") && status.contains("running"), "{status}");

    // Rollback: back to the previous folder.
    let updates: Vec<Value> = serde_json::from_str(&run(&["updates", "--json"])).unwrap();
    assert_eq!(updates[0]["previous"], "1.0.0-src");
    let out = run(&["rollback", "vectorcraft", "--yes"]);
    assert!(out.contains("VectorCraft: rollback 1.1.0-src → 1.0.0-src"), "{out}");
    assert_eq!(current(), "1.0.0-src");

    // Recorded: both builds as `build`, the rollback as itself.
    let db = Db::open(s.home().join("craftcrew.db")).unwrap();
    let builds = db.with(|c| list_audit(c, Some("build"), None)).unwrap();
    assert_eq!(builds.len(), 2, "{builds:?}");
    assert_eq!(builds[0].details["to"], "1.1.0");
    let rows = db.with(|c| list_updates(c, Some(CraftApp::VectorCraft), None)).unwrap();
    assert_eq!(rows.iter().map(|r| r.result.as_str()).collect::<Vec<_>>(), ["ok", "ok", "ok"]);
    assert_eq!(rows[1].details["action"], "build");
    assert_eq!(rows[1].details["build"]["git_ref"], "v1.1.0");
}
