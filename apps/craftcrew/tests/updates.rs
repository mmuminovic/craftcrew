// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use common::{Sandbox, sandbox_with_apps};
use craftcrew_core::db::Db;
use craftcrew_proto::CraftApp;
use craftcrew_testkit::{make_fake_app_bundle, release_at, release_fixture, write_releases};
use serde_json::Value;

/// VectorCraft 0.9.0 and PhotoCraft 0.7.0 installed, as on the machine this was written on; the
/// releases come from the fixtures (`file://`), never from GitHub.
fn sandbox_like_this_mac() -> (Sandbox, std::path::PathBuf) {
    let (s, apps, _) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    make_fake_app_bundle(&apps, CraftApp::PhotoCraft, "0.7.0").unwrap();
    let releases = s.tmp.path().join("releases");
    let url = write_releases(&releases, release_fixture).unwrap();
    s.ok(&["config", "set", "updates.release_url", &url]);
    (s, releases)
}

fn requests(s: &Sandbox) -> usize {
    s.curl_log().lines().count()
}

#[test]
fn all_eight_installed_and_latest() {
    let (s, releases) = sandbox_like_this_mac();
    let expected = "\
app          installed  latest  released    DMG  CLI zip  SHA256SUMS  state
VectorCraft  0.9.0      0.9.0   2026-10-11  yes  yes      yes         latest
PhotoCraft   0.7.0      0.7.0   2026-10-11  yes  yes      yes         latest
LightCraft   —          0.6.0   2026-10-11  yes  yes      yes         available, not installed
DesignCraft  —          0.6.0   2026-10-11  yes  yes      yes         available, not installed
EffectCraft  —          0.8.0   2026-10-11  yes  yes      yes         available, not installed
FilmCraft    —          0.6.0   2026-10-11  yes  yes      yes         available, not installed
FigCraft     —          0.6.0   2026-10-14  yes  yes      yes         available, not installed
SoundCraft   —          0.7.0   2026-10-14  yes  yes      yes         available, not installed
DeckCraft    —          0.16.0  2026-11-06  yes  yes      yes         available, not installed
GridCraft    —          0.17.0  2026-11-06  yes  yes      yes         available, not installed
WordCraft    —          0.16.0  2026-11-06  yes  yes      yes         available, not installed
PdfCraft     —          0.19.0  2026-11-06  yes  yes      yes         available, not installed
CADCraft     —          0.18.0  2026-11-06  yes  yes      yes         available, not installed
SolidCraft   —          0.30.1  2026-11-02  yes  yes      yes         available, not installed
TextureCraft —          0.4.0   2026-11-06  yes  yes      yes         available, not installed
MaterialCraft —          0.2.0   2026-11-06  yes  yes      yes         available, not installed
AniCraft     —          0.3.0   2026-11-28  yes  yes      yes         available, not installed

Just checked.
";
    assert_eq!(common::narrow(&s.ok(&["updates"])), expected);
    let log = s.curl_log();
    assert_eq!(requests(&s), CraftApp::ALL.len(), "{log}");
    let vc = format!("-fsSL --max-time 20 -H User-Agent: craftcrew file://{}/vectorcraft.json", releases.display());
    assert!(log.lines().any(|l| l == vc), "{log}");

    // Cached: GitHub is not asked again within `check_every_hours`.
    let again = common::narrow(&s.ok(&["updates"]));
    assert_eq!(requests(&s), CraftApp::ALL.len());
    let (table, footer) = again.rsplit_once("\n\n").unwrap();
    assert_eq!(format!("{table}\n\n"), expected.rsplit_once("Just checked").unwrap().0);
    assert!(footer.starts_with("From the cache, checked 20") && footer.ends_with(" UTC; `craftcrew updates --refresh` checks now.\n"), "{footer}");
    s.ok(&["updates", "--refresh"]);
    assert_eq!(requests(&s), 2 * CraftApp::ALL.len());

    let json: Vec<Value> = serde_json::from_str(&s.ok(&["updates", "--json"])).unwrap();
    assert_eq!(json.len(), CraftApp::ALL.len());
    let lc = &json[2];
    assert_eq!((lc["app"].as_str(), lc["installed"].as_str(), lc["state"].as_str()), (Some("lightcraft"), None, Some("available")));
    assert_eq!(lc["latest"]["tag"], "v0.6.0");
    assert_eq!(lc["latest"]["published_at"], "2026-10-11T00:54:31Z");
    assert_eq!(lc["latest"]["dmg"]["url"], "https://github.com/storytold/lightcraft/releases/download/v0.6.0/lightcraft-0.6.0-macos-universal.dmg");
    assert_eq!(lc["latest"]["cli_zip"]["name"], "lightcraft-cli-0.6.0-macos-universal.zip");
    assert_eq!(lc["latest"]["sums"]["name"], "SHA256SUMS.txt");
    assert_eq!(lc["cached"], true);
}

#[test]
fn the_portable_package_elsewhere() {
    let (s, _) = sandbox_like_this_mac();
    s.ok(&["daemon", "--stop"]);
    // The daemon started by this command reads the releases for Linux on RISC-V, whose packages
    // the fixtures do not have. As on Linux, it does not look at the `.app` bundles: nothing is
    // installed in `~/.craftcrew/apps`.
    let out = s.command(&["updates"]).env("CRAFTCREW_PLATFORM", "linux-riscv64").output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let text = common::narrow(&String::from_utf8(out.stdout).unwrap());
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[0], "app          installed  latest  released    package  CLI  SHA256SUMS  state", "{text}");
    assert_eq!(lines[1], "VectorCraft  —          0.9.0   2026-10-11  no       no   yes         available, not installed", "{text}");
    assert!(lines.contains(&"VectorCraft: no package for linux-riscv64 in VectorCraft v0.9.0"), "{text}");
    assert!(lines.contains(&"SoundCraft: no package for linux-riscv64 in SoundCraft v0.7.0"), "{text}");
    let json: Vec<Value> = serde_json::from_str(&s.ok(&["updates", "--json"])).unwrap();
    assert_eq!(json[0]["latest"]["platform"], serde_json::json!({"os": "linux", "arch": "riscv64"}));
    assert_eq!(json[0]["latest"]["dmg"], Value::Null, "macOS files are not for Linux");

    // On x86_64 the tar.gz, which holds the CLI too.
    s.ok(&["daemon", "--stop"]);
    let out = s.command(&["updates", "--refresh", "--json"]).env("CRAFTCREW_PLATFORM", "linux-x86_64").output().unwrap();
    let json: Vec<Value> = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json[1]["latest"]["portable"]["name"], "photocraft-0.7.0-linux-x86_64.tar.gz");
    let text = common::narrow(&s.ok(&["updates"]));
    assert!(text.starts_with("app          installed  latest  released    package  CLI         SHA256SUMS  state\n"), "{text}");
    assert!(text.contains("PhotoCraft   —          0.7.0   2026-10-11  yes      in package  yes         available, not installed\n"), "{text}");
    assert!(!text.contains("no package"), "{text}");
}

#[test]
fn a_stale_cache_is_checked_again() {
    let (s, _) = sandbox_like_this_mac();
    s.ok(&["updates"]);
    s.ok(&["config", "set", "updates.check_every_hours", "1"]);
    s.ok(&["updates"]);
    assert_eq!(requests(&s), CraftApp::ALL.len(), "checked less than an hour ago");
    // Two hours later.
    let db = Db::open(s.home().join("craftcrew.db")).unwrap();
    db.with(|c| Ok(c.execute("UPDATE releases SET checked_at = checked_at - 7200000, attempted_at = attempted_at - 7200000", [])?)).unwrap();
    assert!(s.ok(&["updates"]).ends_with("Just checked.\n"));
    assert_eq!(requests(&s), 2 * CraftApp::ALL.len());
}

#[test]
fn a_new_release_and_a_failed_check() {
    let (s, releases) = sandbox_like_this_mac();
    s.ok(&["updates"]);
    // VectorCraft 0.10.0 is out, and FilmCraft's release cannot be read any more.
    write_releases(&releases, |app| match app {
        CraftApp::VectorCraft => release_at(app, "0.10.0"),
        CraftApp::FilmCraft => Value::Null,
        _ => release_fixture(app),
    })
    .unwrap();
    let out = common::narrow(&s.ok(&["updates", "--refresh"]));
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines[1], "VectorCraft  0.9.0      0.10.0  2026-10-11  yes  yes      yes         update available");
    assert_eq!(lines[6], "FilmCraft    —          0.6.0   2026-10-11  yes  yes      yes         available, not installed", "the last release known");
    let error = lines[CraftApp::ALL.len() + 2];
    let film =
        format!("FilmCraft: the check failed: cannot read file://{}/filmcraft.json; showing the last known release (checked 20", releases.display());
    assert!(error.starts_with(&film) && error.ends_with(" UTC)"), "{out}");
    assert_eq!(lines.len(), CraftApp::ALL.len() + 3, "no `Just checked` after a failure: {out}");
    assert_eq!(requests(&s), 2 * CraftApp::ALL.len());

    // After a failure GitHub is not asked again for a while; the rest is cached anyway.
    let out = s.ok(&["updates"]);
    assert_eq!(requests(&s), 2 * CraftApp::ALL.len());
    assert!(out.contains("FilmCraft: the check failed"), "{out}");
    let json: Vec<Value> = serde_json::from_str(&s.ok(&["updates", "--json"])).unwrap();
    assert_eq!(json[0]["state"], "update_available");
    assert_eq!(json[0]["latest"]["dmg"]["name"], "vectorcraft-0.10.0-macos-universal.dmg");
    assert!(json[5]["error"].as_str().unwrap().starts_with("cannot read"));
}

#[test]
fn nothing_known_yet_and_no_network() {
    let (s, apps, _) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    let missing = s.tmp.path().join("missing");
    s.ok(&["config", "set", "updates.release_url", &format!("file://{}/{{app}}.json", missing.display())]);
    let out = common::narrow(&s.ok(&["updates"]));
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines[1], "VectorCraft  0.9.0      ?       ?         ?    ?        ?           unknown");
    assert_eq!(lines[6], "FilmCraft    —          ?       ?         ?    ?        ?           unknown");
    assert_eq!(lines[CraftApp::ALL.len() + 2], format!("VectorCraft: the check failed: cannot read file://{}/vectorcraft.json", missing.display()));
    assert_eq!(lines.len(), 2 * CraftApp::ALL.len() + 2);
}
