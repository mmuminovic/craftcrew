//! CraftCrew's own update end to end, with a release on disk (`file://`, never GitHub) and the
//! installed CraftCrew.app in a temporary folder (`CRAFTCREW_APP`): the check says a newer one is
//! out; the update puts the release's app in place; a wrong SHA256, no `SHA256SUMS.txt`, a zip of
//! another version, an app signed by somebody else and a swap that fails all leave the old one; a
//! release without a built app offers the command that updates from its source.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use common::Sandbox;
use craftcrew_ipc::Client;
use craftcrew_proto::ipc::{SelfUpdate, SelfUpdateState};
use serde_json::json;

/// A CraftCrew.app at `dir` of `version`, with `marker` inside to tell it apart.
fn app(dir: &Path, version: &str, marker: &str) -> PathBuf {
    let app = dir.join("CraftCrew.app");
    std::fs::create_dir_all(app.join("Contents/MacOS")).unwrap();
    let plist = format!("<plist><dict>\n<key>CFBundleShortVersionString</key>\n<string>{version}</string>\n</dict></plist>\n");
    std::fs::write(app.join("Contents/Info.plist"), plist).unwrap();
    std::fs::write(app.join("Contents/MacOS/marker"), marker).unwrap();
    app
}

/// What a test release holds.
#[derive(Clone, Copy)]
struct Release<'a> {
    /// The built app is among the assets.
    built: bool,
    /// `SHA256SUMS.txt` is among the assets; with the right sum or a wrong one.
    sums: Option<bool>,
    /// The version the app in the zip says (the release is always `v9.9.0`).
    app_version: &'a str,
    /// The team that "signed" the app in the zip (`craftcrew_testkit::fake_codesign`), and whether
    /// that signature still verifies.
    team: Option<(&'a str, bool)>,
}

/// As a release is: the built app of the release's version, with its sums, not signed (the
/// installed app of these tests is not signed either unless a test signs it).
const GOOD: Release<'static> = Release { built: true, sums: Some(true), app_version: "9.9.0", team: None };

/// A release `v9.9.0` in `dir` (`latest.json`): its `file://` URL. Written again, it replaces the
/// one before it.
fn release(dir: &Path, r: Release<'_>) -> String {
    let build = dir.join("build");
    let _ = std::fs::remove_dir_all(&build);
    let new_app = app(&build, r.app_version, "new");
    if let Some((team, verifies)) = r.team {
        craftcrew_testkit::sign_fake_app(&new_app, team, !verifies).unwrap();
    }
    let zip = dir.join("CraftCrew-macos-universal.zip");
    let _ = std::fs::remove_file(&zip);
    let ok = Command::new("/usr/bin/ditto").args(["-c", "-k", "--keepParent"]).arg(&new_app).arg(&zip).status().unwrap();
    assert!(ok.success());
    craftcrew_testkit::write_sums(dir, &["CraftCrew-macos-universal.zip"]).unwrap();
    if r.sums == Some(false) {
        std::fs::write(dir.join("SHA256SUMS.txt"), format!("{}  CraftCrew-macos-universal.zip\n", "0".repeat(64))).unwrap();
    }
    let asset = |name: &str| json!({"name": name, "browser_download_url": format!("file://{}", dir.join(name).display()), "size": 1});
    let mut assets = Vec::new();
    if r.built {
        assets.push(asset("CraftCrew-macos-universal.zip"));
    }
    if r.sums.is_some() {
        assets.push(asset("SHA256SUMS.txt"));
    }
    let latest = json!({"tag_name": "v9.9.0", "html_url": "https://github.com/mmuminovic/craftcrew/releases/tag/v9.9.0",
        "body": "Agents per app, and an Update button.", "assets": assets});
    std::fs::write(dir.join("latest.json"), latest.to_string()).unwrap();
    format!("file://{}", dir.join("latest.json").display())
}

/// The release in `dir` has exactly the assets `names` from now on.
fn release_assets(dir: &Path, names: &[&str]) {
    let file = dir.join("latest.json");
    let mut latest: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    let asset = |name: &&str| json!({"name": name, "browser_download_url": format!("file://{}", dir.join(name).display()), "size": 1});
    latest["assets"] = names.iter().map(asset).collect();
    std::fs::write(&file, latest.to_string()).unwrap();
}

/// What is in the folder of the installed app.
fn beside(installed: &Path) -> Vec<String> {
    let mut names: Vec<String> =
        std::fs::read_dir(installed.parent().unwrap()).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    names
}

/// `updates.self_apply` failed, the installed app is the old one and nothing is left beside it;
/// why it failed.
fn refused(c: &Client, installed: &Path) -> String {
    let failed: SelfUpdate = c.call("updates.self_apply", &json!(null)).unwrap();
    assert_eq!(failed.state, SelfUpdateState::Failed, "{failed:?}");
    assert_eq!(marker(installed), "old");
    assert_eq!(beside(installed), ["CraftCrew.app"], "nothing left over");
    failed.error.unwrap()
}

/// The daemon of `s`, with the installed CraftCrew.app at `installed`.
fn daemon(s: &Sandbox, url: &str, installed: &Path) -> Client {
    s.ok(&["config", "set", "updates.self_release_url", url]);
    s.craftcrew(&["daemon", "--stop"]);
    let out = s.command(&["daemon"]).env("CRAFTCREW_APP", installed).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    Client::connect(&s.socket()).unwrap().with_timeout(Duration::from_secs(60))
}

fn marker(app: &Path) -> String {
    std::fs::read_to_string(app.join("Contents/MacOS/marker")).unwrap()
}

#[test]
#[cfg_attr(not(target_os = "macos"), ignore = "macOS only: the release's zip is made and unpacked with ditto")]
fn a_newer_release_is_offered_and_put_in_place() {
    let s = Sandbox::new();
    let url = release(&s.tmp.path().join("release"), GOOD);
    let installed = app(&s.tmp.path().join("Applications"), "0.1.0", "old");
    let c = daemon(&s, &url, &installed);

    // Offered, not installed.
    let status: SelfUpdate = c.call("updates.self", &json!(null)).unwrap();
    assert_eq!((status.latest.as_deref(), status.newer, status.state), (Some("9.9.0"), true, SelfUpdateState::Idle), "{status:?}");
    assert_eq!(status.asset.as_deref(), Some("CraftCrew-macos-universal.zip"));
    assert_eq!(status.notes.as_deref(), Some("Agents per app, and an Update button."));
    assert_eq!(status.command, None);
    assert_eq!(marker(&installed), "old", "nothing happens by itself");

    // Asked for: the release's app in place of the old one, nothing left over.
    let done: SelfUpdate = c.call("updates.self_apply", &json!(null)).unwrap();
    assert_eq!(done.state, SelfUpdateState::Ready, "{:?}", done.error);
    assert_eq!(done.app.as_deref(), Some(installed.display().to_string().as_str()));
    assert_eq!(marker(&installed), "new");
    assert!(std::fs::read_to_string(installed.join("Contents/Info.plist")).unwrap().contains("<string>9.9.0</string>"));
    assert_eq!(beside(&installed), ["CraftCrew.app"]);
}

#[test]
#[cfg_attr(not(target_os = "macos"), ignore = "macOS only: the release's zip is made and unpacked with ditto")]
fn a_wrong_sha256_leaves_the_old_app() {
    let s = Sandbox::new();
    let url = release(&s.tmp.path().join("release"), Release { sums: Some(false), ..GOOD });
    let installed = app(&s.tmp.path().join("Applications"), "0.1.0", "old");
    let c = daemon(&s, &url, &installed);
    let why = refused(&c, &installed);
    assert!(why.contains("is not what the release says"), "{why}");
}

/// A release without `SHA256SUMS.txt` cannot be verified: it is refused, and its app is not even
/// downloaded.
#[test]
#[cfg_attr(not(target_os = "macos"), ignore = "macOS only: the release's zip is made and unpacked with ditto")]
fn a_release_without_sums_is_refused() {
    let s = Sandbox::new();
    let url = release(&s.tmp.path().join("release"), Release { sums: None, ..GOOD });
    let installed = app(&s.tmp.path().join("Applications"), "0.1.0", "old");
    let c = daemon(&s, &url, &installed);
    // Still offered: the release is newer and has a built app.
    let status: SelfUpdate = c.call("updates.self", &json!(null)).unwrap();
    assert_eq!((status.newer, status.asset.as_deref()), (true, Some("CraftCrew-macos-universal.zip")));

    let why = refused(&c, &installed);
    assert!(why.starts_with("this release has no SHA256SUMS.txt, so CraftCrew-macos-universal.zip cannot be verified"), "{why}");
    assert!(why.contains("nothing was changed") && why.contains("https://github.com/mmuminovic/craftcrew/releases/tag/v9.9.0"), "{why}");
    assert!(!s.curl_log().contains("CraftCrew-macos-universal.zip"), "not downloaded: {}", s.curl_log());

    // A list that does not name the package is no better.
    std::fs::write(s.tmp.path().join("release/SHA256SUMS.txt"), format!("{}  CraftCrew-macos-universal.dmg\n", "0".repeat(64))).unwrap();
    release_assets(&s.tmp.path().join("release"), &["CraftCrew-macos-universal.zip", "SHA256SUMS.txt"]);
    let _: SelfUpdate = c.call("updates.self", &json!({"refresh": true})).unwrap();
    let why = refused(&c, &installed);
    assert!(why.starts_with("SHA256SUMS.txt does not name CraftCrew-macos-universal.zip"), "{why}");
    assert!(!s.curl_log().contains("CraftCrew-macos-universal.zip"), "not downloaded: {}", s.curl_log());
}

/// The zip of a release must hold that release's app.
#[test]
#[cfg_attr(not(target_os = "macos"), ignore = "macOS only: the release's zip is made and unpacked with ditto")]
fn a_zip_of_another_version_is_refused() {
    let s = Sandbox::new();
    let url = release(&s.tmp.path().join("release"), Release { app_version: "9.8.0", ..GOOD });
    let installed = app(&s.tmp.path().join("Applications"), "0.1.0", "old");
    let c = daemon(&s, &url, &installed);
    let why = refused(&c, &installed);
    assert_eq!(why, "CraftCrew-macos-universal.zip holds CraftCrew 9.8.0, not 9.9.0; nothing was changed");
}

/// The installed app cannot be moved aside (something of an earlier update is in the way and
/// cannot be removed): the update fails and the old app stays as it was.
#[test]
#[cfg_attr(not(target_os = "macos"), ignore = "macOS only: the release's zip is made and unpacked with ditto")]
fn a_swap_that_fails_leaves_the_old_app() {
    use std::os::unix::fs::PermissionsExt as _;
    let s = Sandbox::new();
    let url = release(&s.tmp.path().join("release"), GOOD);
    let installed = app(&s.tmp.path().join("Applications"), "0.1.0", "old");
    let stuck = installed.parent().unwrap().join(".CraftCrew-old.app/Contents");
    std::fs::create_dir_all(&stuck).unwrap();
    std::fs::write(stuck.join("file"), "x").unwrap();
    std::fs::set_permissions(&stuck, std::fs::Permissions::from_mode(0o555)).unwrap();
    let c = daemon(&s, &url, &installed);

    let failed: SelfUpdate = c.call("updates.self_apply", &json!(null)).unwrap();
    // The folder can be removed again, whatever the checks below say (the sandbox deletes itself).
    std::fs::set_permissions(&stuck, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(failed.state, SelfUpdateState::Failed, "{failed:?}");
    let why = failed.error.unwrap();
    assert!(why.contains("CraftCrew.app could not be replaced") && why.ends_with("nothing was changed"), "{why}");
    assert_eq!(marker(&installed), "old");
    assert!(std::fs::read_to_string(installed.join("Contents/Info.plist")).unwrap().contains("<string>0.1.0</string>"));
    assert_eq!(beside(&installed), [".CraftCrew-old.app", "CraftCrew.app"], "the unpacked new app is gone");

    // With the way clear, the same update goes through.
    let done: SelfUpdate = c.call("updates.self_apply", &json!(null)).unwrap();
    assert_eq!(done.state, SelfUpdateState::Ready, "{:?}", done.error);
    assert_eq!((marker(&installed), beside(&installed)), ("new".to_owned(), vec!["CraftCrew.app".to_owned()]));
}

/// An installed app signed by a team takes only an app signed by the same team, with a signature
/// that verifies.
#[test]
#[cfg_attr(not(target_os = "macos"), ignore = "macOS only: the release's zip is made and unpacked with ditto")]
fn only_an_app_signed_by_the_same_team_is_put_in_place() {
    let s = Sandbox::new();
    let dir = s.tmp.path().join("release");
    let url = release(&dir, GOOD);
    let installed = app(&s.tmp.path().join("Applications"), "0.1.0", "old");
    craftcrew_testkit::sign_fake_app(&installed, "TEAMOURS01", false).unwrap();
    let c = daemon(&s, &url, &installed);

    // Not signed at all.
    let why = refused(&c, &installed);
    assert!(why.starts_with("the app in CraftCrew-macos-universal.zip is not signed as a release is (codesign: "), "{why}");
    assert!(why.contains("code object is not signed at all") && why.ends_with("nothing was changed"), "{why}");
    // Signed by somebody else.
    release(&dir, Release { team: Some(("TEAMOTHER2", true)), ..GOOD });
    let why = refused(&c, &installed);
    assert_eq!(
        why,
        "the app in CraftCrew-macos-universal.zip is signed by team TEAMOTHER2, not by TEAMOURS01 as this CraftCrew is; nothing was changed"
    );
    // Signed by the same team, but changed since.
    release(&dir, Release { team: Some(("TEAMOURS01", false)), ..GOOD });
    let why = refused(&c, &installed);
    assert!(why.contains("invalid signature"), "{why}");
    // As a release is.
    release(&dir, Release { team: Some(("TEAMOURS01", true)), ..GOOD });
    let done: SelfUpdate = c.call("updates.self_apply", &json!(null)).unwrap();
    assert_eq!(done.state, SelfUpdateState::Ready, "{:?}", done.error);
    assert_eq!(marker(&installed), "new");
    let asked = std::fs::read_to_string(s.tmp.path().join("codesign.log")).unwrap();
    assert!(asked.contains("--verify --deep --strict ") && asked.contains("-dv --verbose=2 "), "{asked}");
}

#[test]
#[cfg_attr(not(target_os = "macos"), ignore = "macOS only: the release's zip is made and unpacked with ditto")]
fn a_release_without_a_built_app_is_updated_from_its_source() {
    let s = Sandbox::new();
    let url = release(&s.tmp.path().join("release"), Release { built: false, ..GOOD });
    let installed = app(&s.tmp.path().join("Applications"), "0.1.0", "old");
    let c = daemon(&s, &url, &installed);
    let status: SelfUpdate = c.call("updates.self", &json!(null)).unwrap();
    assert_eq!((status.newer, status.asset.as_deref()), (true, None));
    assert_eq!(
        status.command.as_deref(),
        Some("curl -fsSL https://raw.githubusercontent.com/mmuminovic/craftcrew/v9.9.0/install.sh | sh -s -- --ref v9.9.0")
    );
    let failed: SelfUpdate = c.call("updates.self_apply", &json!(null)).unwrap();
    assert_eq!(failed.state, SelfUpdateState::Failed);
    assert!(failed.error.as_deref().unwrap().contains("update from its source"), "{failed:?}");
    assert_eq!(marker(&installed), "old");
}
