// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! `craftcrew install|update|install-cli|rollback` into a temporary `install_dir`, from fake releases
//! (real DMGs and zips) behind `file://` URLs: never `/Applications`, never the network.
mod common;

use std::path::{Path, PathBuf};

use common::{Sandbox, sandbox_with_apps};
use craftcrew_core::db::Db;
use craftcrew_core::repo::{CommandsSource, get_capabilities, list_audit, list_capabilities, list_updates};
use craftcrew_proto::CraftApp;
use craftcrew_testkit::{make_fake_app_bundle, make_fake_portable_release, make_fake_release, make_fake_release_with_broken_cli, release_fixture};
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
#[cfg_attr(not(target_os = "macos"), ignore = "macOS only: disk images are made and opened with hdiutil")]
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

    // Known before it ever ran: commands and official tools from the headless vectorcraft-cli,
    // in a scratch folder that is its HOME and profile and is gone afterwards.
    let caps = shop.db().with(|c| get_capabilities(c, app, "0.9.0")).unwrap().unwrap();
    assert_eq!(caps.source, CommandsSource::Cli);
    let ids: Vec<&str> = caps.commands.as_array().unwrap().iter().filter_map(|c| c["id"].as_str()).collect();
    assert_eq!(ids, ["file.new", "file.close", "document.activate", "document.exportPresets.save"], "the CLI's list");
    let tools = caps.tools.as_ref().unwrap().as_array().unwrap();
    assert!(tools.iter().any(|t| t["name"] == "command_list" && t["craftcrew"]["kind"] == "read"), "{tools:?}");
    let calls = std::fs::read_to_string(bin.join("0.9.0/calls.log")).unwrap();
    let probe = s.home().join("cache/headless-probe/vectorcraft-0.9.0");
    assert_eq!(
        calls,
        format!(
            "mcp --headless --automation-read-root {files} --automation-write-root {files}\t{home}\t{profile}\n",
            files = probe.join("files").display(),
            home = probe.join("home").display(),
            profile = probe.join("profile/vectorcraft").display()
        ),
        "VectorCraft headless, never the app on 7979"
    );
    assert!(!probe.exists(), "the scratch folder is deleted");
    assert!(!out.contains("channel answers"), "not running, not checked: {out}");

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
    assert!(out.contains("  VectorCraft was restarted with the control channel.\n  Its control channel answers (ui.inspect).\n"), "{out}");
    assert!(!out.contains("warning: the command list"), "{out}");
    assert_eq!(shop.version(app).as_deref(), Some("0.10.0"));
    // Read headless first, then replaced by the running app's whole list; the tools stay.
    let caps = shop.db().with(|c| get_capabilities(c, app, "0.10.0")).unwrap().unwrap();
    assert_eq!(caps.source, CommandsSource::App);
    assert!(caps.commands.as_array().unwrap().iter().any(|c| c["id"] == "shape.rectangle"), "the app's list: {}", caps.commands);
    assert!(caps.tools.as_ref().unwrap().as_array().unwrap().iter().any(|t| t["name"] == "command_list"), "the CLI's tools are kept");
    assert_eq!(std::fs::read_to_string(bin.join("0.10.0/calls.log")).unwrap().lines().count(), 1, "read headless once");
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
    let caps = shop.db().with(|c| get_capabilities(c, app, "0.9.0")).unwrap().unwrap();
    assert_eq!(caps.source, CommandsSource::App, "running again: the headless list of 0.9.0 is replaced");
    assert!(caps.tools.is_some());
    assert_eq!(std::fs::read_to_string(bin.join("0.9.0/calls.log")).unwrap().lines().count(), 1, "a stored list is not read again");
    s.ok(&["apps", "stop", "vectorcraft"]);

    // Recorded: `updates` and the audit.
    let db = shop.db();
    let updates = db.with(|c| list_updates(c, Some(app), None)).unwrap();
    let rows: Vec<(Option<&str>, &str, &str)> =
        updates.iter().map(|u| (u.from_version.as_deref(), u.to_version.as_str(), u.result.as_str())).collect();
    assert_eq!(rows, [(Some("0.10.0"), "0.9.0", "ok"), (Some("0.9.0"), "0.10.0", "ok"), (None, "0.9.0", "ok")]);
    let audit: Vec<_> = db.with(|c| list_audit(c, None, None)).unwrap().into_iter().filter(|a| a.action != "commands_diff").collect();
    let actions: Vec<&str> = audit.iter().map(|a| a.action.as_str()).collect();
    assert_eq!(actions, ["rollback", "update", "install"]);
    let checks: Vec<&Value> = audit.iter().map(|a| &a.details["details"]["done"]["channel_check"]).collect();
    assert_eq!(checks, [&Value::from("ok"), &Value::from("ok"), &Value::Null], "the channel check is recorded");
    // What 0.10.0 brought, compared with 0.9.0: the headless list right after installing, again
    // with the app's own. (0.9.0's own list was stored before: the rollback compares nothing.)
    let mut diffs = db.with(|c| list_audit(c, Some("commands_diff"), None)).unwrap();
    diffs.reverse();
    let diffs: Vec<(&str, &str, &str, bool)> = diffs
        .iter()
        .map(|a| {
            let d = &a.details;
            (d["version"].as_str().unwrap(), d["previous"].as_str().unwrap(), d["source"].as_str().unwrap(), d["informative"].as_bool().unwrap())
        })
        .collect();
    assert_eq!(diffs, [("0.10.0", "0.9.0", "cli", false), ("0.10.0", "0.9.0", "app", false)]);
}

/// A CLI that cannot be read headless is a warning; the install itself is done.
#[test]
fn a_cli_that_cannot_be_read_headless_is_only_a_warning() {
    let shop = Shop::new();
    let s = &shop.s;
    let app = CraftApp::VectorCraft;
    let files = s.tmp.path().join("github/vectorcraft-0.9.0");
    let json = make_fake_release_with_broken_cli(&files, app, "0.9.0").unwrap();
    std::fs::write(shop.releases.join("vectorcraft.json"), json.to_string()).unwrap();
    let out = s.ok(&["install", "vectorcraft", "--yes"]);
    assert!(out.contains("VectorCraft 0.9.0 is installed: "), "{out}");
    assert!(out.contains("  warning: the command list of VectorCraft 0.9.0 was not read: vectorcraft-cli mcp: "), "{out}");
    assert!(out.contains("; it is read when the app first runs with its channel\n"), "{out}");
    assert_eq!(shop.version(app).as_deref(), Some("0.9.0"));
    assert!(shop.db().with(|c| get_capabilities(c, app, "0.9.0")).unwrap().is_none());
    assert!(!s.home().join("cache/headless-probe/vectorcraft-0.9.0").exists());
    let updates = shop.db().with(|c| list_updates(c, Some(app), None)).unwrap();
    assert_eq!(updates.iter().map(|u| u.result.as_str()).collect::<Vec<_>>(), ["ok"]);

    // The first start reads the app's own list.
    s.ok(&["apps", "start", "vectorcraft"]);
    assert_eq!(shop.db().with(|c| get_capabilities(c, app, "0.9.0")).unwrap().unwrap().source, CommandsSource::App);
    s.ok(&["apps", "stop", "vectorcraft"]);
}

/// An app updated outside CraftCrew leaves its CLI behind: the status says the CLI is not the
/// app's, the hub has no official tools for it, and installing the matching CLI brings them back.
#[test]
#[cfg_attr(not(target_os = "macos"), ignore = "macOS only: disk images are made and opened with hdiutil")]
fn the_matching_cli_brings_the_official_tools_back() {
    use craftcrew_mcp::StdioClient;
    let shop = Shop::new();
    let s = &shop.s;
    let app = CraftApp::VectorCraft;
    make_fake_app_bundle(&shop.apps, app, "0.9.0").unwrap();
    // The CLI CraftCrew installed for the release before.
    let old = s.home().join("bin/vectorcraft/0.8.0");
    std::fs::create_dir_all(&old).unwrap();
    std::os::unix::fs::symlink(craftcrew_testkit::fake_craft_bin().unwrap(), old.join("vectorcraft-cli")).unwrap();
    shop.publish(app, "0.9.0", true);
    let status = || -> Value {
        let all: Vec<Value> = serde_json::from_str(&s.ok(&["apps", "--json"])).unwrap();
        all.into_iter().find(|a| a["app"] == "vectorcraft").unwrap()
    };
    let before = status();
    assert_eq!(
        (before["version"].as_str(), before["cli_version"].as_str(), before["cli_matches"].as_bool()),
        (Some("0.9.0"), Some("0.8.0"), Some(false))
    );

    // A task with the app, its hub: no official tools, and why.
    s.ok(&["apps", "start", "vectorcraft"]);
    let task = shop
        .db()
        .with(|c| {
            let t = craftcrew_core::repo::insert_task(
                c,
                &craftcrew_core::repo::NewTask {
                    batch_id: None,
                    kind: craftcrew_proto::TaskKind::Agent,
                    mode: None,
                    apps: vec![app],
                    agent: Some(craftcrew_proto::AgentKind::Codex),
                    permission: craftcrew_proto::PermissionMode::Standard,
                    permission_source: Some("explicit".into()),
                    prompt: "x".into(),
                    workdir: None,
                    parent_task_id: None,
                },
            )?;
            craftcrew_core::repo::set_task_state(c, &t.id, craftcrew_proto::TaskState::Running)?;
            Ok(t.id)
        })
        .unwrap();
    let hub =
        || StdioClient::start(std::path::Path::new(common::BIN), ["mcp", "--task", &task], &s.env(), std::time::Duration::from_secs(60)).unwrap();
    let official = |c: &mut StdioClient| -> (Vec<String>, String) {
        let names: Vec<String> = c.list_tools().unwrap().iter().filter_map(|t| t["name"].as_str().map(str::to_owned)).collect();
        let r = c.call_tool("apps_list", serde_json::json!({})).unwrap();
        let listed: Value = serde_json::from_str(r.content[0]["text"].as_str().unwrap()).unwrap();
        (names.into_iter().filter(|n| n.starts_with("vectorcraft__")).collect(), listed["apps"][0]["official_mcp"].as_str().unwrap().to_owned())
    };
    let mut c = hub();
    let (tools, note) = official(&mut c);
    assert!(tools.is_empty(), "{tools:?}");
    assert!(note.contains("not used: vectorcraft-cli 0.8.0 is not from the release of VectorCraft 0.9.0"), "{note}");
    // Asked again and again: the log says it once.
    for _ in 0..3 {
        official(&mut c);
    }
    c.close();
    let log = std::fs::read_to_string(s.home().join("logs/daemon.log")).unwrap_or_default();
    assert_eq!(log.matches("vectorcraft-cli 0.8.0 is not from the app's release 0.9.0").count(), 1, "{log}");

    // The matching CLI, from the release of the installed version.
    let out = s.ok(&["install-cli", "vectorcraft", "--yes"]);
    assert!(out.contains("vectorcraft-cli 0.9.0 is installed\n"), "{out}");
    let after = status();
    assert_eq!((after["cli_version"].as_str(), after["cli_matches"].as_bool()), (Some("0.9.0"), Some(true)), "{after}");
    assert_eq!(shop.version(app).as_deref(), Some("0.9.0"), "the app is not touched");
    let mut c = hub();
    let (tools, note) = official(&mut c);
    assert!(tools.iter().any(|n| n == "vectorcraft__ui_inspect"), "{tools:?}");
    assert!(note.contains("tools as vectorcraft__<tool>"), "{note}");
    c.close();
}

#[test]
#[cfg_attr(not(target_os = "macos"), ignore = "macOS only: disk images are made and opened with hdiutil")]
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
#[cfg_attr(not(target_os = "macos"), ignore = "macOS only: disk images are made and opened with hdiutil")]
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
#[cfg_attr(not(target_os = "macos"), ignore = "macOS only: disk images are made and opened with hdiutil")]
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
