//! CraftCrew's own update end to end, with a release on disk (`file://`, never GitHub) and the
//! installed CraftCrew.app in a temporary folder (`CRAFTCREW_APP`): the check says a newer one is
//! out; the update puts the release's app in place; a wrong SHA256 leaves the old one; a release
//! without a built app offers the command that updates from its source.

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

/// A release `v9.9.0` in `dir` (`latest.json`): with the built app and its SHA256SUMS.txt (a
/// wrong sum with `bad_sum`), or without a built app. Its `file://` URL.
fn release(dir: &Path, built: bool, bad_sum: bool) -> String {
    let build = dir.join("build");
    let new_app = app(&build, "9.9.0", "new");
    let zip = dir.join("CraftCrew-macos-universal.zip");
    let ok = Command::new("/usr/bin/ditto").args(["-c", "-k", "--keepParent"]).arg(&new_app).arg(&zip).status().unwrap();
    assert!(ok.success());
    let sum = String::from_utf8(Command::new("/usr/bin/shasum").args(["-a", "256"]).arg(&zip).output().unwrap().stdout).unwrap();
    let sum = if bad_sum { "0".repeat(64) } else { sum.split_whitespace().next().unwrap().to_owned() };
    std::fs::write(dir.join("SHA256SUMS.txt"), format!("{sum}  CraftCrew-macos-universal.zip\n")).unwrap();
    let asset = |name: &str| json!({"name": name, "browser_download_url": format!("file://{}", dir.join(name).display()), "size": 1});
    let assets = if built { vec![asset("CraftCrew-macos-universal.zip"), asset("SHA256SUMS.txt")] } else { Vec::new() };
    let latest = json!({"tag_name": "v9.9.0", "html_url": "https://github.com/mmuminovic/craftcrew/releases/tag/v9.9.0",
        "body": "Agents per app, and an Update button.", "assets": assets});
    std::fs::write(dir.join("latest.json"), latest.to_string()).unwrap();
    format!("file://{}", dir.join("latest.json").display())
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
fn a_newer_release_is_offered_and_put_in_place() {
    let s = Sandbox::new();
    let url = release(&s.tmp.path().join("release"), true, false);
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
    let left: Vec<String> =
        std::fs::read_dir(installed.parent().unwrap()).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    assert_eq!(left, ["CraftCrew.app"]);
}

#[test]
fn a_wrong_sha256_leaves_the_old_app() {
    let s = Sandbox::new();
    let url = release(&s.tmp.path().join("release"), true, true);
    let installed = app(&s.tmp.path().join("Applications"), "0.1.0", "old");
    let c = daemon(&s, &url, &installed);
    let failed: SelfUpdate = c.call("updates.self_apply", &json!(null)).unwrap();
    assert_eq!(failed.state, SelfUpdateState::Failed);
    assert!(failed.error.as_deref().unwrap().contains("is not what the release says"), "{failed:?}");
    assert_eq!(marker(&installed), "old");
}

#[test]
fn a_release_without_a_built_app_is_updated_from_its_source() {
    let s = Sandbox::new();
    let url = release(&s.tmp.path().join("release"), false, false);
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
