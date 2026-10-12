// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Pravila).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::io::{BufRead, BufReader};
use std::os::unix::fs::PermissionsExt;
use std::process::{Command, Stdio};

use common::sandbox_with_apps;
use orkestar_proto::CraftApp;
use orkestar_proto::ipc::{AppState, Push};
use orkestar_testkit::make_fake_app_bundle;
use serde_json::Value;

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

#[test]
fn start_status_and_stop_through_the_daemon() {
    let (s, apps, ports) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    assert_eq!(s.ok(&["apps", "status", "vectorcraft"]).lines().next().unwrap(), "VectorCraft: ne radi");
    // A subscribed client (the desktop app) hears each change.
    let client = orkestar_ipc::Client::connect(&s.socket()).unwrap();
    let pushes = client.subscribe().unwrap();
    let next_app = || loop {
        match pushes.recv_timeout(std::time::Duration::from_secs(10)).unwrap() {
            Push::App(status) => return status,
            _ => continue,
        }
    };

    let out = s.ok(&["apps", "start", "vectorcraft"]);
    let pushed = next_app();
    assert_eq!((pushed.app, pushed.state), (CraftApp::VectorCraft, AppState::RunningWithChannel));
    let pid: u32 = out.trim_end().rsplit("(pid ").next().unwrap().trim_end_matches(')').parse().unwrap();
    assert_eq!(out, format!("VectorCraft pokrenut sa kanalom na portu {} (pid {pid})\n", ports[0]));
    let status = s.ok(&["apps", "status", "vectorcraft"]);
    assert!(status.starts_with("VectorCraft: radi sa kanalom\n"), "{status}");
    assert!(status.contains(&format!("  kanal:    {} (odgovara)\n", ports[0])), "{status}");
    let json: Value = serde_json::from_str(&s.ok(&["apps", "status", "vectorcraft", "--json"])).unwrap();
    assert_eq!((json["state"].as_str(), json["pid"].as_u64()), (Some("running_with_channel"), Some(u64::from(pid))));
    assert!(s.home().join("logs/apps/vectorcraft.log").is_file());

    assert_eq!(
        s.ok(&["apps", "start", "vectorcraft"]),
        format!("VectorCraft već radi sa kanalom na portu {} (pid {pid}); Orkestar ga koristi\n", ports[0])
    );
    assert_eq!(s.ok(&["apps", "stop", "vectorcraft"]), "VectorCraft zatvoren (preko kontrolnog kanala)\n");
    assert_eq!(next_app().state, AppState::RunningWithChannel, "the second start");
    assert_eq!(next_app().state, AppState::NotRunning);
    assert_eq!(s.ok(&["apps", "stop", "vectorcraft"]), "VectorCraft ne radi\n");
    let out = s.ork(&["apps", "start", "lightcraft"]);
    assert_eq!(String::from_utf8_lossy(&out.stderr), "greška: LightCraft nije instaliran\n");
    let out = s.ork(&["apps", "start", "gimp"]);
    assert!(String::from_utf8_lossy(&out.stderr).contains("dozvoljene vrednosti: vectorcraft"));
}

#[test]
fn photocraft_token_and_unique_ports() {
    let (s, apps, ports) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::PhotoCraft, "0.7.0").unwrap();
    make_fake_app_bundle(&apps, CraftApp::DesignCraft, "0.6.0").unwrap();
    s.ok(&["apps", "start", "photocraft"]);
    let token = s.home().join("tokens/photocraft.token");
    assert_eq!(std::fs::metadata(&token).unwrap().permissions().mode() & 0o777, 0o600);
    assert!(s.ok(&["apps", "status", "photocraft"]).contains("(odgovara)"));

    // DesignCraft configured on PhotoCraft's port: it gets another one, written to config.
    s.ok(&["config", "set", "apps.designcraft.control_port", &ports[1].to_string()]);
    let out = s.ok(&["apps", "start", "designcraft"]);
    assert!(out.starts_with("DesignCraft dobija port "), "{out}");
    let dc_port: u16 = s.ok(&["config", "get", "apps.designcraft.control_port"]).trim().parse().unwrap();
    assert_ne!(dc_port, ports[1]);
    assert!(out.contains(&format!("pokrenut sa kanalom na portu {dc_port}")), "{out}");
    s.ok(&["apps", "stop", "photocraft"]);
    assert!(s.osascript_log().contains("PhotoCraft.app\" to quit"), "PhotoCraft quits through macOS: {}", s.osascript_log());
}

#[test]
fn restart_needs_a_confirmation() {
    let (s, apps, _) = sandbox_with_apps();
    let vc = make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    // Opened from the Dock: no channel. (A Dock app is not our child; this one is reaped in the
    // background so it does not linger as a zombie once quit.)
    let mut child = Command::new(vc.join("Contents/MacOS/VectorCraft")).stderr(Stdio::null()).spawn().unwrap();
    let dock = std::thread::spawn(move || child.wait().unwrap());
    std::thread::sleep(std::time::Duration::from_millis(200));
    let status = s.ok(&["apps", "status", "vectorcraft"]);
    assert!(status.starts_with("VectorCraft: radi bez kontrolnog kanala (`ork apps restart vectorcraft` ga pokreće sa kanalom)"), "{status}");
    let out = s.ork(&["apps", "start", "vectorcraft"]);
    assert!(String::from_utf8_lossy(&out.stderr).contains("radi bez kontrolnog kanala"), "{out:?}");

    // Not a terminal and no --yes: nothing happens.
    let out = s.ork(&["apps", "restart", "vectorcraft"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("potrebna je potvrda: pokrenite u terminalu ili dodajte --yes"), "{out:?}");
    assert!(!dock.is_finished(), "still running");
    assert!(s.osascript_log().is_empty());

    let out = s.ork(&["apps", "restart", "vectorcraft", "--yes"]);
    let daemon_log = std::fs::read_to_string(s.home().join("logs/daemon.log")).unwrap_or_default();
    let osascript = s.osascript_log();
    assert!(out.status.success(), "{out:?}\nosascript:\n{osascript}\ndaemon:\n{daemon_log}");
    assert!(String::from_utf8_lossy(&out.stdout).starts_with("VectorCraft ponovo pokrenut sa kanalom"), "{out:?}");
    assert!(dock.join().unwrap().code().is_none(), "the old one was quit (here: by the stand-in osascript)");
    assert!(s.osascript_log().contains("VectorCraft.app\" to quit"));
}

#[test]
fn always_on_through_launchctl_and_again_at_daemon_start() {
    let (s, apps, ports) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    let out = s.ok(&["apps", "always-on", "vectorcraft"]);
    assert!(out.contains(&format!("(port {})", ports[0])), "{out}");
    assert!(out.contains(&format!("launchctl setenv VECTORCRAFT_CONTROL_PORT {}", ports[0])), "{out}");
    let first = s.launchctl_log();
    assert!(first.starts_with(&format!("setenv VECTORCRAFT_CONTROL_PORT {}\nsetenv VECTORCRAFT_AUTOMATION_READ_ROOT ", ports[0])), "{first}");
    assert_eq!(s.ok(&["config", "get", "apps.vectorcraft.always_on"]), "true\n");

    // A new daemon (after a restart of the Mac) sets the variables again.
    s.ok(&["daemon", "--stop"]);
    s.ok(&["apps", "status", "vectorcraft"]);
    assert_eq!(s.launchctl_log().matches("setenv VECTORCRAFT_CONTROL_PORT").count(), 2);

    s.ok(&["apps", "always-on", "vectorcraft", "--off"]);
    assert!(
        s.launchctl_log()
            .ends_with("unsetenv VECTORCRAFT_CONTROL_PORT\nunsetenv VECTORCRAFT_AUTOMATION_READ_ROOT\nunsetenv VECTORCRAFT_AUTOMATION_WRITE_ROOT\n")
    );
    assert!(s.config().contains("always_on = false"), "{}", s.config());
}
