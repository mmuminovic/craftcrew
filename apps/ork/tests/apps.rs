// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Pravila).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};

use common::Sandbox;
use orkestar_proto::CraftApp;
use orkestar_testkit::make_fake_app_bundle;
use serde_json::Value;

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
}

/// The sandbox finds apps only in its own `Applications` folder, and every app has a free
/// port: the test never looks at `/Applications` or probes a port a real app may use.
fn sandbox_with_apps() -> (Sandbox, std::path::PathBuf, Vec<u16>) {
    let s = Sandbox::new();
    let apps = s.tmp.path().join("Applications");
    std::fs::create_dir_all(&apps).unwrap();
    s.ok(&["config", "set", "app_dirs", apps.to_str().unwrap()]);
    let ports: Vec<u16> = CraftApp::ALL
        .iter()
        .map(|app| {
            let port = free_port();
            s.ok(&["config", "set", &format!("apps.{app}.control_port"), &port.to_string()]);
            port
        })
        .collect();
    (s, apps, ports)
}

#[test]
fn ork_apps_lists_all_six() {
    let (s, apps, ports) = sandbox_with_apps();
    let vc = make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    let pc = make_fake_app_bundle(&apps, CraftApp::PhotoCraft, "0.7.0").unwrap();
    let cli = s.home().join("bin/photocraft/0.7.0");
    std::fs::create_dir_all(&cli).unwrap();
    std::fs::write(cli.join("photocraft-cli"), "").unwrap();

    // The test (not `ork apps`) starts VectorCraft with its channel on the configured port.
    let mut running =
        Command::new(vc.join("Contents/MacOS/VectorCraft")).args(["--control", &ports[0].to_string()]).stderr(Stdio::piped()).spawn().unwrap();
    let mut line = String::new();
    BufReader::new(running.stderr.take().unwrap()).read_line(&mut line).unwrap();
    assert!(line.contains("listening"), "{line}");

    let out = s.ok(&["apps"]);
    running.kill().unwrap();
    running.wait().unwrap();
    let expected = format!(
        "VectorCraft  0.9.0  {vc}\n\
         {i}radi: da (pid {pid}) · kanal {p0}: odgovara · vectorcraft-cli: nije instaliran\n\
         PhotoCraft   0.7.0  {pc}\n\
         {i}radi: ne · kanal {p1}: ne odgovara · photocraft-cli: 0.7.0\n\
         LightCraft   nije instalirano\n\
         DesignCraft  nije instalirano\n\
         EffectCraft  nije instalirano\n\
         FilmCraft    nije instalirano\n",
        vc = vc.display(),
        pc = pc.display(),
        pid = running.id(),
        p0 = ports[0],
        p1 = ports[1],
        i = " ".repeat(13),
    );
    assert_eq!(out, expected);
}

#[test]
fn ork_apps_json() {
    let (s, apps, ports) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::EffectCraft, "0.8.0").unwrap();
    let all: Vec<Value> = serde_json::from_str(&s.ok(&["apps", "--json"])).unwrap();
    assert_eq!(all.len(), 6);
    let ec = all.iter().find(|a| a["app"] == "effectcraft").unwrap();
    assert_eq!(ec["installed"], true);
    assert_eq!(ec["version"], "0.8.0");
    assert_eq!(ec["control_port"], ports[4]);
    assert_eq!(ec["channel"], "no_answer");
    assert_eq!(all.iter().filter(|a| a["installed"] == true).count(), 1);
}

#[test]
fn an_app_outside_app_dirs_is_added_by_hand() {
    let (s, _apps, _) = sandbox_with_apps();
    let elsewhere = s.tmp.path().join("Volumes/Alati");
    std::fs::create_dir_all(&elsewhere).unwrap();
    let lc = make_fake_app_bundle(&elsewhere, CraftApp::LightCraft, "0.6.0").unwrap();
    assert!(s.ok(&["apps"]).contains("LightCraft   nije instalirano\n"));
    s.ok(&["config", "set", "apps.lightcraft.path", lc.to_str().unwrap()]);
    assert!(s.ok(&["apps"]).contains(&format!("LightCraft   0.6.0  {}\n", lc.display())));
}
