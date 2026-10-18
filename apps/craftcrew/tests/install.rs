// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! `craftcrew install|update|install-cli|rollback` into a temporary `install_dir`, from fake releases
//! (real DMGs and zips) behind `file://` URLs: never `/Applications`, never the network.
mod common;

use std::path::{Path, PathBuf};

use common::{Sandbox, sandbox_with_apps};
use craftcrew_core::db::Db;
use craftcrew_core::repo::{list_audit, list_capabilities, list_updates};
use craftcrew_proto::CraftApp;
use craftcrew_testkit::{make_fake_app_bundle, make_fake_portable_release, make_fake_release, release_fixture};
use serde_json::Value;

struct Shop {
    s: Sandbox,
    apps: PathBuf,
    releases: PathBuf,
}

impl Shop {
    /// `install_dir` is the sandbox's `Applications`; releases are read from `releases/`.
    fn new() -> Self {
        let (s, apps, _) = sandbox_with_apps();
        let releases = s.tmp.path().join("releases");
        std::fs::create_dir_all(&releases).unwrap();
        s.ok(&["config", "set", "install_dir", apps.to_str().unwrap()]);
        s.ok(&["config", "set", "updates.release_url", &format!("file://{}/{{app}}.json", releases.display())]);
        s.ok(&["config", "set", "updates.release_tag_url", &format!("file://{}/{{app}}-{{version}}.json", releases.display())]);
        Self { s, apps, releases }
    }

    /// Publish a fake release of `app` at `version`; `latest` makes it the newest.
    fn publish(&self, app: CraftApp, version: &str, latest: bool) -> PathBuf {
        let files = self.s.tmp.path().join(format!("github/{app}-{version}"));
        let json = make_fake_release(&files, app, version).unwrap();
        std::fs::write(self.releases.join(format!("{app}-{version}.json")), json.to_string()).unwrap();
        if latest {
            std::fs::write(self.releases.join(format!("{app}.json")), json.to_string()).unwrap();
        }
        files
    }

    fn bundle(&self, app: CraftApp) -> PathBuf {
        self.apps.join(format!("{}.app", app.display_name()))
    }

    fn version(&self, app: CraftApp) -> Option<String> {
        craftcrew_craft::discover::read_bundle(app, &self.bundle(app)).version
    }

    fn old(&self) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(self.s.home().join("old-versions"))
            .map(|d| d.filter_map(Result::ok).map(|e| e.file_name().to_string_lossy().into_owned()).collect())
            .unwrap_or_default();
        names.sort();
        names
    }

    fn db(&self) -> Db {
        Db::open(self.s.home().join("craftcrew.db")).unwrap()
    }
}

/// Linux: `craftcrew install|update|rollback` unpack the portable package into `~/.craftcrew/apps`.
#[test]
fn a_portable_package_as_on_linux() {
    let shop = Shop::new();
    let s = &shop.s;
    let app = CraftApp::LightCraft;
    let publish = |version: &str| {
        let json = make_fake_portable_release(&s.tmp.path().join(format!("github/{app}-{version}")), app, version).unwrap();
        std::fs::write(shop.releases.join(format!("{app}.json")), json.to_string()).unwrap();
    };
    // The daemon started next reads releases and installs as on Linux.
    s.ok(&["daemon", "--stop"]);
    let linux = |args: &[&str]| s.command(args).env("CRAFTCREW_PLATFORM", "linux-x86_64").output().unwrap();
    let ok = |args: &[&str]| {
        let out = linux(args);
        assert!(out.status.success(), "craftcrew {args:?}: {out:?}");
        String::from_utf8(out.stdout).unwrap()
    };
    let dir = s.home().join("apps/lightcraft");
    let current = || std::fs::read_to_string(dir.join("current")).unwrap().trim().to_owned();

    publish("0.6.0");
    let out = ok(&["install", "lightcraft", "--yes"]);
    assert!(out.contains("    lightcraft-0.6.0-linux-x86_64.tar.gz ("), "{out}");
    assert!(out.contains(&format!("    1. I will unpack lightcraft-0.6.0-linux-x86_64.tar.gz into {}.\n", dir.join("0.6.0").display())), "{out}");
    assert!(out.contains(&format!("LightCraft 0.6.0 is installed: {}\n", dir.join("0.6.0").display())), "{out}");
    let manifest: Value = serde_json::from_str(&std::fs::read_to_string(dir.join("0.6.0/craftcrew-install.json")).unwrap()).unwrap();
    assert_eq!((manifest["app"].as_str(), manifest["version"].as_str()), (Some("lightcraft"), Some("0.6.0")));
    assert_eq!(current(), "0.6.0");
    let status = ok(&["apps", "status", "lightcraft"]);
    assert!(status.contains("version:  0.6.0") && status.contains("lightcraft-cli: 0.6.0"), "{status}");

    publish("0.7.0");
    let out = ok(&["update", "lightcraft", "--yes"]);
    assert!(out.contains("LightCraft: update 0.6.0 → 0.7.0\n"), "{out}");
    assert_eq!(current(), "0.7.0");
    assert!(dir.join("0.6.0/bin/lightcraft").exists(), "kept for a rollback");
    ok(&["rollback", "lightcraft", "--yes"]);
    assert_eq!(current(), "0.6.0");

    let (_, stderr) = failure(&linux(&["install-cli", "lightcraft", "--yes"]));
    assert!(stderr.contains("on this platform lightcraft-cli comes in LightCraft's package"), "{stderr}");
    // Nothing went to the macOS places.
    assert!(!shop.bundle(app).exists() && shop.old().is_empty());
    let db = shop.db();
    let rows = db.with(|c| list_updates(c, Some(app), None)).unwrap();
    assert_eq!(rows.iter().filter(|r| r.result == "ok").count(), 3, "{rows:?}");
}

fn failure(out: &std::process::Output) -> (String, String) {
    assert!(!out.status.success(), "{out:?}");
    (String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr).into_owned())
}

#[test]
fn install_update_and_roll_back() {
    let shop = Shop::new();
    let s = &shop.s;
    let app = CraftApp::VectorCraft;
    shop.publish(app, "0.9.0", true);

    // Without a terminal and without --yes: the files are checked and the steps shown, nothing else.
    let (stdout, stderr) = failure(&s.craftcrew(&["install", "vectorcraft"]));
    assert!(stdout.starts_with("VectorCraft: downloading and checking the release…\nVectorCraft: install 0.9.0\n  Downloaded and checked against SHA256SUMS.txt:\n    vectorcraft-0.9.0-macos-universal.dmg ("), "{stdout}");
    assert!(
        stdout.contains(&format!(
            "  Steps:\n    1. I will copy VectorCraft 0.9.0 from the DMG to {}.\n    2. I will unpack vectorcraft-cli 0.9.0 to ",
            shop.bundle(app).display()
        )),
        "{stdout}"
    );
    assert!(stderr.contains("confirmation needed: run it in a terminal or add --yes"), "{stderr}");
    assert!(!shop.bundle(app).exists());
    assert!(s.home().join("cache/downloads/vectorcraft-0.9.0/vectorcraft-0.9.0-macos-universal.dmg").is_file(), "downloaded and checked");

    // A subscribed client (the desktop app) hears each step.
    let client = craftcrew_ipc::Client::connect(&s.socket()).unwrap();
    let pushes = client.subscribe().unwrap();
    let out = s.ok(&["install", "vectorcraft", "--yes"]);
    let steps: Vec<String> = pushes
        .try_iter()
        .filter_map(|p| match p {
            craftcrew_proto::ipc::Push::Progress(p) if p.app == app && p.action == craftcrew_proto::InstallAction::Install => Some(p.step),
            _ => None,
        })
        .collect();
    for step in [
        "Checking the SHA256 of the already downloaded vectorcraft-0.9.0-macos-universal.dmg",
        "Copying VectorCraft 0.9.0 from the DMG",
        "Setting up vectorcraft-cli 0.9.0",
    ] {
        assert!(steps.iter().any(|s| s == step), "{step}: {steps:?}");
    }
    let bin = s.home().join("bin/vectorcraft");
    assert!(
        out.contains(&format!(
            "VectorCraft 0.9.0 is installed: {}\n  vectorcraft-cli: {}/0.9.0/vectorcraft-cli (\"vectorcraft-cli 0.9.0\")\n",
            shop.bundle(app).display(),
            bin.display()
        )),
        "{out}"
    );
    assert!(out.contains("  warning: Gatekeeper (spctl) does not accept VectorCraft"), "an unsigned fake: {out}");
    let status = s.ok(&["apps", "status", "vectorcraft"]);
    assert!(status.contains("version:  0.9.0") && status.contains("vectorcraft-cli: 0.9.0"), "{status}");

    // 0.10.0 is out while VectorCraft runs: it is closed the regular way, updated, started again.
    shop.publish(app, "0.10.0", true);
    s.ok(&["apps", "start", "vectorcraft"]);
    let out = s.ok(&["update", "vectorcraft", "--yes"]);
    assert!(out.contains("VectorCraft: update 0.9.0 → 0.10.0\n"), "{out}");
    assert!(out.contains("    1. I will quit VectorCraft the regular way (pid "), "{out}");
    let kept = s.home().join("old-versions/VectorCraft-0.9.0.app");
    assert!(
        out.contains(&format!(
            "VectorCraft is updated: 0.9.0 → 0.10.0\n  The previous version is kept in {}; `craftcrew rollback vectorcraft` brings it back.\n",
            kept.display()
        )),
        "{out}"
    );
    assert!(out.contains("  VectorCraft was restarted with the control channel.\n"), "{out}");
    assert_eq!(shop.version(app).as_deref(), Some("0.10.0"));
    assert!(s.ok(&["apps", "status", "vectorcraft"]).starts_with("VectorCraft: running with the channel"));
    let downloads: Vec<String> =
        std::fs::read_dir(s.home().join("cache/downloads")).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    assert_eq!(downloads, ["vectorcraft-0.10.0"], "the older release's files are deleted");
    let versions: Vec<String> = shop.db().with(|c| list_capabilities(c, app)).unwrap().into_iter().map(|c| c.version).collect();
    assert!(versions.contains(&"0.10.0".to_owned()), "the new version's commands were read: {versions:?}");
    let e = failure(&s.craftcrew(&["update", "vectorcraft", "--yes"])).1;
    assert!(e.contains("VectorCraft 0.10.0 is the latest official version"), "{e}");
    // What a rollback goes back to.
    let list: Vec<craftcrew_proto::ipc::AppUpdate> = client.call("updates.list", &serde_json::json!({})).unwrap();
    assert_eq!(list.iter().find(|u| u.app == app).and_then(|u| u.previous.as_deref()), Some("0.9.0"));

    // And back.
    let out = s.ok(&["rollback", "vectorcraft", "--yes"]);
    assert!(out.starts_with("VectorCraft: rollback 0.10.0 → 0.9.0\n  Steps:\n    1. I will quit VectorCraft the regular way"), "{out}");
    assert!(out.contains("VectorCraft is rolled back: 0.10.0 → 0.9.0\n"), "{out}");
    assert_eq!(shop.version(app).as_deref(), Some("0.9.0"));
    assert_eq!(shop.old(), ["VectorCraft-0.10.0.app"]);
    assert_eq!(std::fs::read_link(bin.join("current")).unwrap(), Path::new("0.9.0"));
    s.ok(&["apps", "stop", "vectorcraft"]);

    // Recorded: `updates` and the audit.
    let db = shop.db();
    let updates = db.with(|c| list_updates(c, Some(app), None)).unwrap();
    let rows: Vec<(Option<&str>, &str, &str)> =
        updates.iter().map(|u| (u.from_version.as_deref(), u.to_version.as_str(), u.result.as_str())).collect();
    assert_eq!(rows, [(Some("0.10.0"), "0.9.0", "ok"), (Some("0.9.0"), "0.10.0", "ok"), (None, "0.9.0", "ok")]);
    let audit: Vec<String> = db.with(|c| list_audit(c, None, None)).unwrap().into_iter().map(|a| a.action).collect();
    assert_eq!(audit, ["rollback", "update", "install"]);
}

#[test]
fn install_cli_takes_the_installed_versions_release() {
    let shop = Shop::new();
    let s = &shop.s;
    make_fake_app_bundle(&shop.apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    shop.publish(CraftApp::VectorCraft, "0.9.0", false);
    shop.publish(CraftApp::VectorCraft, "0.10.0", true);
    let out = s.ok(&["install-cli", "vectorcraft", "--yes"]);
    assert!(
        out.contains(
            "VectorCraft: vectorcraft-cli 0.9.0\n  Downloaded and checked against SHA256SUMS.txt:\n    vectorcraft-cli-0.9.0-macos-universal.zip ("
        ),
        "{out}"
    );
    assert!(out.contains("vectorcraft-cli 0.9.0 is installed\n"), "{out}");
    assert!(out.contains("(\"vectorcraft-cli 0.9.0\")"), "{out}");
    assert!(s.curl_log().contains("/vectorcraft-0.9.0.json"), "releases/tags/v0.9.0: {}", s.curl_log());
    assert_eq!(shop.version(CraftApp::VectorCraft).as_deref(), Some("0.9.0"), "the app is not touched");
    assert!(shop.old().is_empty());
    let e = failure(&s.craftcrew(&["install-cli", "lightcraft", "--yes"])).1;
    assert_eq!(e, "error: LightCraft is not installed; `craftcrew install lightcraft` installs it together with lightcraft-cli\n");
}

#[test]
fn a_wrong_checksum_changes_nothing() {
    let shop = Shop::new();
    let s = &shop.s;
    make_fake_app_bundle(&shop.apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    let files = shop.publish(CraftApp::VectorCraft, "0.10.0", true);
    std::fs::write(files.join("vectorcraft-0.10.0-macos-universal.dmg"), "not that DMG").unwrap();
    let (_, stderr) = failure(&s.craftcrew(&["update", "vectorcraft", "--yes"]));
    assert!(stderr.starts_with("error: the SHA256 of vectorcraft-0.10.0-macos-universal.dmg does not match SHA256SUMS.txt (expected "), "{stderr}");
    assert!(stderr.ends_with("; the file was deleted and nothing was changed\n"), "{stderr}");
    assert_eq!(shop.version(CraftApp::VectorCraft).as_deref(), Some("0.9.0"));
    assert!(shop.old().is_empty());
    assert!(!s.home().join("cache/downloads/vectorcraft-0.10.0/vectorcraft-0.10.0-macos-universal.dmg").exists());
    assert!(shop.db().with(|c| list_updates(c, None, None)).unwrap().is_empty(), "nothing started");
}

#[test]
fn update_all() {
    let shop = Shop::new();
    let s = &shop.s;
    make_fake_app_bundle(&shop.apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    make_fake_app_bundle(&shop.apps, CraftApp::PhotoCraft, "0.7.0").unwrap();
    shop.publish(CraftApp::VectorCraft, "0.10.0", true);
    // PhotoCraft's latest is the installed 0.7.0; the others are not installed.
    std::fs::write(shop.releases.join("photocraft.json"), release_fixture(CraftApp::PhotoCraft).to_string()).unwrap();
    let out = s.ok(&["update", "--all", "--yes"]);
    assert!(out.starts_with("VectorCraft: downloading and checking the release…\nVectorCraft: update 0.9.0 → 0.10.0\n"), "{out}");
    assert!(!out.contains("PhotoCraft"), "{out}");
    assert_eq!(shop.version(CraftApp::VectorCraft).as_deref(), Some("0.10.0"));
    assert_eq!(s.ok(&["update", "--all"]), "All installed apps are on the latest official version.\n");
    let e = failure(&s.craftcrew(&["update"])).1;
    assert!(e.contains("--all"), "{e}");
    let json: Vec<Value> = serde_json::from_str(&s.ok(&["updates", "--json"])).unwrap();
    assert_eq!(json[0]["state"], "up_to_date");
}
