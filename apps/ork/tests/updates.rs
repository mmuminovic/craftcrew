// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Pravila).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use common::{Sandbox, sandbox_with_apps};
use orkestar_core::db::Db;
use orkestar_proto::CraftApp;
use orkestar_testkit::{make_fake_app_bundle, release_at, release_fixture, write_releases};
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
fn all_six_installed_and_latest() {
    let (s, releases) = sandbox_like_this_mac();
    let expected = "\
aplikacija   instalirano  najnovija  izdata      DMG  CLI zip  SHA256SUMS  stanje
VectorCraft  0.9.0        0.9.0      2026-10-11  da   da       da          najnovija
PhotoCraft   0.7.0        0.7.0      2026-10-11  da   da       da          najnovija
LightCraft   —            0.6.0      2026-10-11  da   da       da          dostupna, nije instalirana
DesignCraft  —            0.6.0      2026-10-11  da   da       da          dostupna, nije instalirana
EffectCraft  —            0.8.0      2026-10-11  da   da       da          dostupna, nije instalirana
FilmCraft    —            0.6.0      2026-10-11  da   da       da          dostupna, nije instalirana

Upravo provereno.
";
    assert_eq!(s.ok(&["updates"]), expected);
    let log = s.curl_log();
    assert_eq!(requests(&s), 6, "{log}");
    let vc = format!("-fsSL --max-time 20 -H User-Agent: orkestar file://{}/vectorcraft.json", releases.display());
    assert!(log.lines().any(|l| l == vc), "{log}");

    // Cached: GitHub is not asked again within `check_every_hours`.
    let again = s.ok(&["updates"]);
    assert_eq!(requests(&s), 6);
    let (table, footer) = again.rsplit_once("\n\n").unwrap();
    assert_eq!(format!("{table}\n\n"), expected.rsplit_once("Upravo").unwrap().0);
    assert!(footer.starts_with("Iz keša, provereno 20") && footer.ends_with(" UTC; `ork updates --refresh` proverava odmah.\n"), "{footer}");
    s.ok(&["updates", "--refresh"]);
    assert_eq!(requests(&s), 12);

    let json: Vec<Value> = serde_json::from_str(&s.ok(&["updates", "--json"])).unwrap();
    assert_eq!(json.len(), 6);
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
fn a_stale_cache_is_checked_again() {
    let (s, _) = sandbox_like_this_mac();
    s.ok(&["updates"]);
    s.ok(&["config", "set", "updates.check_every_hours", "1"]);
    s.ok(&["updates"]);
    assert_eq!(requests(&s), 6, "checked less than an hour ago");
    // Two hours later.
    let db = Db::open(s.home().join("orkestar.db")).unwrap();
    db.with(|c| Ok(c.execute("UPDATE releases SET checked_at = checked_at - 7200000, attempted_at = attempted_at - 7200000", [])?)).unwrap();
    assert!(s.ok(&["updates"]).ends_with("Upravo provereno.\n"));
    assert_eq!(requests(&s), 12);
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
    let out = s.ok(&["updates", "--refresh"]);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines[1], "VectorCraft  0.9.0        0.10.0     2026-10-11  da   da       da          dostupno ažuriranje");
    assert_eq!(
        lines[6], "FilmCraft    —            0.6.0      2026-10-11  da   da       da          dostupna, nije instalirana",
        "the last release known"
    );
    let error = lines[8];
    let film = format!(
        "FilmCraft: provera nije uspela: ne mogu da pročitam file://{}/filmcraft.json; prikazano je poslednje poznato izdanje (provereno 20",
        releases.display()
    );
    assert!(error.starts_with(&film) && error.ends_with(" UTC)"), "{out}");
    assert_eq!(lines.len(), 9, "no `Upravo provereno` after a failure: {out}");
    assert_eq!(requests(&s), 12);

    // After a failure GitHub is not asked again for a while; the rest is cached anyway.
    let out = s.ok(&["updates"]);
    assert_eq!(requests(&s), 12);
    assert!(out.contains("FilmCraft: provera nije uspela"), "{out}");
    let json: Vec<Value> = serde_json::from_str(&s.ok(&["updates", "--json"])).unwrap();
    assert_eq!(json[0]["state"], "update_available");
    assert_eq!(json[0]["latest"]["dmg"]["name"], "vectorcraft-0.10.0-macos-universal.dmg");
    assert!(json[5]["error"].as_str().unwrap().starts_with("ne mogu da pročitam"));
}

#[test]
fn nothing_known_yet_and_no_network() {
    let (s, apps, _) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    let missing = s.tmp.path().join("nema");
    s.ok(&["config", "set", "updates.release_url", &format!("file://{}/{{app}}.json", missing.display())]);
    let out = s.ok(&["updates"]);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines[1], "VectorCraft  0.9.0        ?          ?       ?    ?        ?           nepoznato");
    assert_eq!(lines[6], "FilmCraft    —            ?          ?       ?    ?        ?           nepoznato");
    assert_eq!(lines[8], format!("VectorCraft: provera nije uspela: ne mogu da pročitam file://{}/vectorcraft.json", missing.display()));
    assert_eq!(lines.len(), 14);
}
