// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! `craftcrew build`: an app built from a local git repository with a stand-in `cargo` (no
//! network, nothing compiled).
mod common;

use common::sandbox_with_apps;
use craftcrew_testkit::{fake_cargo, make_fake_git_repo};
use serde_json::Value;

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
