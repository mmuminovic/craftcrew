// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Pravila).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! `ork install|update|install-cli|rollback` into a temporary `install_dir`, from fake releases
//! (real DMGs and zips) behind `file://` URLs: never `/Applications`, never the network.
mod common;

use std::path::{Path, PathBuf};

use common::{Sandbox, sandbox_with_apps};
use orkestar_core::db::Db;
use orkestar_core::repo::{list_audit, list_capabilities, list_updates};
use orkestar_proto::CraftApp;
use orkestar_testkit::{make_fake_app_bundle, make_fake_release, release_fixture};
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
        orkestar_craft::discover::read_bundle(app, &self.bundle(app)).version
    }

    fn old(&self) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(self.s.home().join("stare-verzije"))
            .map(|d| d.filter_map(Result::ok).map(|e| e.file_name().to_string_lossy().into_owned()).collect())
            .unwrap_or_default();
        names.sort();
        names
    }

    fn db(&self) -> Db {
        Db::open(self.s.home().join("orkestar.db")).unwrap()
    }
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
    let (stdout, stderr) = failure(&s.ork(&["install", "vectorcraft"]));
    assert!(stdout.starts_with("VectorCraft: preuzimam i proveravam izdanje…\nVectorCraft: instalacija 0.9.0\n  Preuzeto i provereno prema SHA256SUMS.txt:\n    vectorcraft-0.9.0-macos-universal.dmg ("), "{stdout}");
    assert!(
        stdout.contains(&format!(
            "  Koraci:\n    1. Kopiraću VectorCraft 0.9.0 iz DMG-a u {}.\n    2. Raspakovaću vectorcraft-cli 0.9.0 u ",
            shop.bundle(app).display()
        )),
        "{stdout}"
    );
    assert!(stderr.contains("potrebna je potvrda: pokrenite u terminalu ili dodajte --yes"), "{stderr}");
    assert!(!shop.bundle(app).exists());
    assert!(s.home().join("cache/downloads/vectorcraft-0.9.0/vectorcraft-0.9.0-macos-universal.dmg").is_file(), "downloaded and checked");

    // A subscribed client (the desktop app) hears each step.
    let client = orkestar_ipc::Client::connect(&s.socket()).unwrap();
    let pushes = client.subscribe().unwrap();
    let out = s.ok(&["install", "vectorcraft", "--yes"]);
    let steps: Vec<String> = pushes
        .try_iter()
        .filter_map(|p| match p {
            orkestar_proto::ipc::Push::Progress(p) if p.app == app && p.action == orkestar_proto::InstallAction::Install => Some(p.step),
            _ => None,
        })
        .collect();
    for step in [
        "Proveravam SHA256 već preuzetog vectorcraft-0.9.0-macos-universal.dmg",
        "Kopiram VectorCraft 0.9.0 iz DMG-a",
        "Postavljam vectorcraft-cli 0.9.0",
    ] {
        assert!(steps.iter().any(|s| s == step), "{step}: {steps:?}");
    }
    let bin = s.home().join("bin/vectorcraft");
    assert!(
        out.contains(&format!(
            "VectorCraft 0.9.0 je instaliran: {}\n  vectorcraft-cli: {}/0.9.0/vectorcraft-cli („vectorcraft-cli 0.9.0“)\n",
            shop.bundle(app).display(),
            bin.display()
        )),
        "{out}"
    );
    assert!(out.contains("  upozorenje: Gatekeeper (spctl) ne prihvata VectorCraft"), "an unsigned fake: {out}");
    let status = s.ok(&["apps", "status", "vectorcraft"]);
    assert!(status.contains("verzija:  0.9.0") && status.contains("vectorcraft-cli: 0.9.0"), "{status}");

    // 0.10.0 is out while VectorCraft runs: it is closed the regular way, updated, started again.
    shop.publish(app, "0.10.0", true);
    s.ok(&["apps", "start", "vectorcraft"]);
    let out = s.ok(&["update", "vectorcraft", "--yes"]);
    assert!(out.contains("VectorCraft: ažuriranje 0.9.0 → 0.10.0\n"), "{out}");
    assert!(out.contains("    1. Zatvoriću VectorCraft regularno (pid "), "{out}");
    let kept = s.home().join("stare-verzije/VectorCraft-0.9.0.app");
    assert!(
        out.contains(&format!(
            "VectorCraft je ažuriran: 0.9.0 → 0.10.0\n  Prethodna verzija je sačuvana u {}; `ork rollback vectorcraft` je vraća.\n",
            kept.display()
        )),
        "{out}"
    );
    assert!(out.contains("  VectorCraft je ponovo pokrenut sa kontrolnim kanalom.\n"), "{out}");
    assert_eq!(shop.version(app).as_deref(), Some("0.10.0"));
    assert!(s.ok(&["apps", "status", "vectorcraft"]).starts_with("VectorCraft: radi sa kanalom"));
    let downloads: Vec<String> =
        std::fs::read_dir(s.home().join("cache/downloads")).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    assert_eq!(downloads, ["vectorcraft-0.10.0"], "the older release's files are deleted");
    let versions: Vec<String> = shop.db().with(|c| list_capabilities(c, app)).unwrap().into_iter().map(|c| c.version).collect();
    assert!(versions.contains(&"0.10.0".to_owned()), "the new version's commands were read: {versions:?}");
    let e = failure(&s.ork(&["update", "vectorcraft", "--yes"])).1;
    assert!(e.contains("VectorCraft 0.10.0 je najnovija zvanična verzija"), "{e}");
    // What a rollback goes back to.
    let list: Vec<orkestar_proto::ipc::AppUpdate> = client.call("updates.list", &serde_json::json!({})).unwrap();
    assert_eq!(list.iter().find(|u| u.app == app).and_then(|u| u.previous.as_deref()), Some("0.9.0"));

    // And back.
    let out = s.ok(&["rollback", "vectorcraft", "--yes"]);
    assert!(out.starts_with("VectorCraft: vraćanje 0.10.0 → 0.9.0\n  Koraci:\n    1. Zatvoriću VectorCraft regularno"), "{out}");
    assert!(out.contains("VectorCraft je vraćen: 0.10.0 → 0.9.0\n"), "{out}");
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
            "VectorCraft: vectorcraft-cli 0.9.0\n  Preuzeto i provereno prema SHA256SUMS.txt:\n    vectorcraft-cli-0.9.0-macos-universal.zip ("
        ),
        "{out}"
    );
    assert!(out.contains("vectorcraft-cli 0.9.0 je instaliran\n"), "{out}");
    assert!(out.contains("(„vectorcraft-cli 0.9.0“)"), "{out}");
    assert!(s.curl_log().contains("/vectorcraft-0.9.0.json"), "releases/tags/v0.9.0: {}", s.curl_log());
    assert_eq!(shop.version(CraftApp::VectorCraft).as_deref(), Some("0.9.0"), "the app is not touched");
    assert!(shop.old().is_empty());
    let e = failure(&s.ork(&["install-cli", "lightcraft", "--yes"])).1;
    assert_eq!(e, "greška: LightCraft nije instaliran; `ork install lightcraft` ga instalira zajedno sa lightcraft-cli\n");
}

#[test]
fn a_wrong_checksum_changes_nothing() {
    let shop = Shop::new();
    let s = &shop.s;
    make_fake_app_bundle(&shop.apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    let files = shop.publish(CraftApp::VectorCraft, "0.10.0", true);
    std::fs::write(files.join("vectorcraft-0.10.0-macos-universal.dmg"), "nije taj DMG").unwrap();
    let (_, stderr) = failure(&s.ork(&["update", "vectorcraft", "--yes"]));
    assert!(stderr.starts_with("greška: SHA256 za vectorcraft-0.10.0-macos-universal.dmg se ne slaže sa SHA256SUMS.txt (očekivano "), "{stderr}");
    assert!(stderr.ends_with("fajl je obrisan i ništa nije promenjeno\n"), "{stderr}");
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
    assert!(out.starts_with("VectorCraft: preuzimam i proveravam izdanje…\nVectorCraft: ažuriranje 0.9.0 → 0.10.0\n"), "{out}");
    assert!(!out.contains("PhotoCraft"), "{out}");
    assert_eq!(shop.version(CraftApp::VectorCraft).as_deref(), Some("0.10.0"));
    assert_eq!(s.ok(&["update", "--all"]), "Sve instalirane aplikacije su na najnovijoj zvaničnoj verziji.\n");
    let e = failure(&s.ork(&["update"])).1;
    assert!(e.contains("--all"), "{e}");
    let json: Vec<Value> = serde_json::from_str(&s.ok(&["updates", "--json"])).unwrap();
    assert_eq!(json[0]["state"], "up_to_date");
}
