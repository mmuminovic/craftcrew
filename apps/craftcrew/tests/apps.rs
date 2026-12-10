// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::io::{BufRead, BufReader};
use std::os::unix::fs::PermissionsExt;
use std::process::{Command, Stdio};

use common::sandbox_with_apps;
use craftcrew_proto::CraftApp;
use craftcrew_proto::ipc::{AppState, Push};
use craftcrew_testkit::{make_fake_app_bundle, make_fake_portable_install};
use serde_json::{Value, json};

#[test]
fn craftcrew_apps_lists_every_app() {
    let (s, apps, ports) = sandbox_with_apps();
    let vc = make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    let pc = make_fake_app_bundle(&apps, CraftApp::PhotoCraft, "0.7.0").unwrap();
    let cli = s.home().join("bin/photocraft/0.7.0");
    std::fs::create_dir_all(&cli).unwrap();
    std::fs::write(cli.join("photocraft-cli"), "").unwrap();

    // The test (not `craftcrew apps`) starts VectorCraft with its channel on the configured port.
    let mut running =
        Command::new(vc.join("Contents/MacOS/VectorCraft")).args(["--control", &ports[0].to_string()]).stderr(Stdio::piped()).spawn().unwrap();
    let mut line = String::new();
    BufReader::new(running.stderr.take().unwrap()).read_line(&mut line).unwrap();
    assert!(line.contains("listening"), "{line}");

    let out = common::narrow(&s.ok(&["apps"]));
    running.kill().unwrap();
    running.wait().unwrap();
    let expected = format!(
        "VectorCraft  0.9.0  {vc}\n\
         {i}running: yes (pid {pid}) · channel {p0}: answers · vectorcraft-cli: not installed\n\
         PhotoCraft   0.7.0  {pc}\n\
         {i}running: no · channel {p1}: no answer · photocraft-cli: 0.7.0\n\
         LightCraft   not installed\n\
         DesignCraft  not installed\n\
         EffectCraft  not installed\n\
         FilmCraft    not installed\n\
         FigCraft     not installed\n\
         SoundCraft   not installed\n\
         DeckCraft    not installed\n\
         GridCraft    not installed\n\
         WordCraft    not installed\n\
         PdfCraft     not installed\n\
         CADCraft     not installed\n\
         SolidCraft   not installed\n\
         TextureCraft not installed\n\
         MaterialCraft not installed\n\
         AniCraft     not installed\n",
        vc = vc.display(),
        pc = pc.display(),
        pid = running.id(),
        p0 = ports[0],
        p1 = ports[1],
        i = " ".repeat(13),
    );
    assert_eq!(out, expected);
}

/// Linux: an app unpacked into `~/.craftcrew/apps` is found, started with its channel and quit.
#[test]
fn a_portable_install_is_found_started_and_quit() {
    let (s, _, ports) = sandbox_with_apps();
    let root = make_fake_portable_install(&s.home(), CraftApp::LightCraft, "0.6.0").unwrap();
    // The daemon started next looks for apps as on Linux.
    s.ok(&["daemon", "--stop"]);
    let linux = |args: &[&str]| {
        let out = s.command(args).env("CRAFTCREW_PLATFORM", "linux-x86_64").output().unwrap();
        assert!(out.status.success(), "craftcrew {args:?}: {out:?}");
        String::from_utf8(out.stdout).unwrap()
    };
    let all: Vec<Value> = serde_json::from_str(&linux(&["apps", "--json"])).unwrap();
    let lc = &all[2];
    assert_eq!(lc["app"], "lightcraft");
    assert_eq!((lc["installed"].as_bool(), lc["version"].as_str(), lc["path"].as_str()), (Some(true), Some("0.6.0"), root.to_str()));
    assert_eq!(lc["cli_version"], "0.6.0", "the CLI comes in the package");
    assert_eq!(lc["problem"], Value::Null);

    linux(&["apps", "start", "lightcraft"]);
    let all: Vec<Value> = serde_json::from_str(&linux(&["apps", "--json"])).unwrap();
    assert_eq!((all[2]["state"].as_str(), all[2]["control_port"].as_u64()), (Some("running_with_channel"), Some(u64::from(ports[2]))));
    let inspect: Value = serde_json::from_str(&linux(&["app", "lightcraft", "call", "ui.inspect"])).unwrap();
    assert_eq!(inspect["version"], "0.6.0", "fake-craft plays LightCraft at the manifest's version: {inspect}");

    linux(&["apps", "stop", "lightcraft"]);
    let all: Vec<Value> = serde_json::from_str(&linux(&["apps", "--json"])).unwrap();
    assert_eq!(all[2]["state"], "not_running");
}

/// `craftcrew apps stop --started` quits what CraftCrew started, never what the user opened.
#[test]
fn only_the_apps_craftcrew_started_are_quit() {
    let (s, apps, ports) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    let lc = make_fake_app_bundle(&apps, CraftApp::LightCraft, "0.6.0").unwrap();
    // The user opened LightCraft with its channel; CraftCrew only attaches to it.
    let mut mine =
        Command::new(lc.join("Contents/MacOS/LightCraft")).args(["--control", &ports[2].to_string()]).stderr(Stdio::piped()).spawn().unwrap();
    let mut line = String::new();
    BufReader::new(mine.stderr.take().unwrap()).read_line(&mut line).unwrap();
    assert!(line.contains("listening"), "{line}");

    s.ok(&["apps", "start", "vectorcraft"]);
    s.ok(&["apps", "start", "lightcraft"]);
    let flags = |s: &common::Sandbox| -> Vec<(String, bool)> {
        let all: Vec<Value> = serde_json::from_str(&s.ok(&["apps", "--json"])).unwrap();
        all.iter().filter(|a| a["running"] == true).map(|a| (a["app"].as_str().unwrap().to_owned(), a["started_by_craftcrew"] == true)).collect()
    };
    assert_eq!(flags(&s), [("vectorcraft".to_owned(), true), ("lightcraft".to_owned(), false)]);
    let vc_pid: u32 = {
        let all: Vec<Value> = serde_json::from_str(&s.ok(&["apps", "--json"])).unwrap();
        u32::try_from(all[0]["pid"].as_u64().unwrap()).unwrap()
    };
    assert!(s.ok(&["apps"]).contains(&format!("running: yes (pid {vc_pid}, started by CraftCrew)")));

    // Remembered across a restart of the daemon (which, told so, leaves them open).
    s.ok(&["config", "set", "apps_lifecycle.quit_on_daemon_stop", "false"]);
    s.ok(&["daemon", "--stop"]);
    assert_eq!(flags(&s), [("vectorcraft".to_owned(), true), ("lightcraft".to_owned(), false)]);

    // A row whose pid now runs something else (pids are reused) is not CraftCrew's app: dropped.
    let mut other = Command::new("/bin/sleep").arg("30").spawn().unwrap();
    let db = craftcrew_core::db::Db::open(s.home().join("craftcrew.db")).unwrap();
    let row = craftcrew_core::repo::StartedApp { app: CraftApp::PhotoCraft, pid: other.id(), port: Some(ports[1]), started_at: 1 };
    db.with(|c| craftcrew_core::repo::put_started_app(c, &row)).unwrap();
    let all: Vec<Value> = serde_json::from_str(&s.ok(&["apps", "--json"])).unwrap();
    assert_eq!(all[1]["started_by_craftcrew"], false);
    let rows = db.with(craftcrew_core::repo::list_started_apps).unwrap();
    assert_eq!(rows.iter().map(|r| r.app).collect::<Vec<_>>(), [CraftApp::VectorCraft], "the PhotoCraft row is gone");

    // Quit them: only VectorCraft goes; LightCraft (the user's) and `sleep` stay.
    let out = s.ok(&["apps", "stop", "--started"]);
    assert_eq!(out, format!("VectorCraft quit (pid {vc_pid})\n"));
    let all: Vec<Value> = serde_json::from_str(&s.ok(&["apps", "--json"])).unwrap();
    assert_eq!((all[0]["state"].as_str(), all[2]["state"].as_str()), (Some("not_running"), Some("running_with_channel")));
    assert!(mine.try_wait().unwrap().is_none() && other.try_wait().unwrap().is_none());
    let audit = db.with(|c| craftcrew_core::repo::list_audit(c, Some("app_stop"), None)).unwrap();
    assert_eq!(audit.len(), 1);
    assert_eq!(
        (&audit[0].details["app"], &audit[0].details["reason"], &audit[0].details["outcome"]),
        (&json!("vectorcraft"), &json!("started_by_craftcrew"), &json!("stopped"))
    );
    assert_eq!(s.ok(&["apps", "stop", "--started"]), "No app started by CraftCrew is running.\n");
    assert!(db.with(craftcrew_core::repo::list_started_apps).unwrap().is_empty());

    // `apps stop <app>` forgets it too.
    s.ok(&["apps", "start", "vectorcraft"]);
    s.ok(&["apps", "stop", "vectorcraft"]);
    assert!(db.with(craftcrew_core::repo::list_started_apps).unwrap().is_empty());
    for child in [&mut mine, &mut other] {
        child.kill().unwrap();
        child.wait().unwrap();
    }
}

#[test]
fn craftcrew_apps_json() {
    let (s, apps, ports) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::EffectCraft, "0.8.0").unwrap();
    let all: Vec<Value> = serde_json::from_str(&s.ok(&["apps", "--json"])).unwrap();
    assert_eq!(all.len(), CraftApp::ALL.len());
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
    let elsewhere = s.tmp.path().join("Volumes/Tools");
    std::fs::create_dir_all(&elsewhere).unwrap();
    let lc = make_fake_app_bundle(&elsewhere, CraftApp::LightCraft, "0.6.0").unwrap();
    assert!(s.ok(&["apps"]).contains("LightCraft   not installed\n"));
    s.ok(&["config", "set", "apps.lightcraft.path", lc.to_str().unwrap()]);
    assert!(s.ok(&["apps"]).contains(&format!("LightCraft   0.6.0  {}\n", lc.display())));
}

#[test]
fn start_status_and_stop_through_the_daemon() {
    let (s, apps, ports) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    assert_eq!(s.ok(&["apps", "status", "vectorcraft"]).lines().next().unwrap(), "VectorCraft: not running");
    // A subscribed client (the desktop app) hears each change.
    let client = craftcrew_ipc::Client::connect(&s.socket()).unwrap();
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
    assert_eq!(out, format!("VectorCraft started with the channel on port {} (pid {pid})\n", ports[0]));
    let status = s.ok(&["apps", "status", "vectorcraft"]);
    assert!(status.starts_with("VectorCraft: running with the channel\n"), "{status}");
    assert!(status.contains(&format!("  channel:  {} (answers)\n", ports[0])), "{status}");
    let json: Value = serde_json::from_str(&s.ok(&["apps", "status", "vectorcraft", "--json"])).unwrap();
    assert_eq!((json["state"].as_str(), json["pid"].as_u64()), (Some("running_with_channel"), Some(u64::from(pid))));
    assert!(s.home().join("logs/apps/vectorcraft.log").is_file());

    assert_eq!(
        s.ok(&["apps", "start", "vectorcraft"]),
        format!("VectorCraft is already running with the channel on port {} (pid {pid}); CraftCrew uses it\n", ports[0])
    );
    assert_eq!(s.ok(&["apps", "stop", "vectorcraft"]), "VectorCraft quit (through the control channel)\n");
    assert_eq!(next_app().state, AppState::RunningWithChannel, "the second start");
    assert_eq!(next_app().state, AppState::NotRunning);
    assert_eq!(s.ok(&["apps", "stop", "vectorcraft"]), "VectorCraft is not running\n");
    let out = s.craftcrew(&["apps", "start", "lightcraft"]);
    assert_eq!(String::from_utf8_lossy(&out.stderr), "error: LightCraft is not installed\n");
    let out = s.craftcrew(&["apps", "start", "gimp"]);
    assert!(String::from_utf8_lossy(&out.stderr).contains("unknown value \"gimp\" for app; allowed values: vectorcraft"));
}

#[test]
fn photocraft_token_and_unique_ports() {
    let (s, apps, ports) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::PhotoCraft, "0.7.0").unwrap();
    make_fake_app_bundle(&apps, CraftApp::DesignCraft, "0.6.0").unwrap();
    s.ok(&["apps", "start", "photocraft"]);
    let token = s.home().join("tokens/photocraft.token");
    assert_eq!(std::fs::metadata(&token).unwrap().permissions().mode() & 0o777, 0o600);
    assert!(s.ok(&["apps", "status", "photocraft"]).contains("(answers)"));

    // DesignCraft configured on PhotoCraft's port: it gets another one, written to config.
    s.ok(&["config", "set", "apps.designcraft.control_port", &ports[1].to_string()]);
    let out = s.ok(&["apps", "start", "designcraft"]);
    assert!(out.starts_with("DesignCraft gets port "), "{out}");
    let dc_port: u16 = s.ok(&["config", "get", "apps.designcraft.control_port"]).trim().parse().unwrap();
    assert_ne!(dc_port, ports[1]);
    assert!(out.contains(&format!("started with the channel on port {dc_port}")), "{out}");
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
    assert!(
        status.starts_with("VectorCraft: running without the control channel (`craftcrew apps restart vectorcraft` starts it with the channel)"),
        "{status}"
    );
    let out = s.craftcrew(&["apps", "start", "vectorcraft"]);
    assert!(String::from_utf8_lossy(&out.stderr).contains("is running without a control channel (pid "), "{out:?}");

    // Not a terminal and no --yes: nothing happens.
    let out = s.craftcrew(&["apps", "restart", "vectorcraft"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("confirmation needed: run it in a terminal or add --yes"), "{out:?}");
    assert!(!dock.is_finished(), "still running");
    assert!(s.osascript_log().is_empty());

    let out = s.craftcrew(&["apps", "restart", "vectorcraft", "--yes"]);
    let daemon_log = std::fs::read_to_string(s.home().join("logs/daemon.log")).unwrap_or_default();
    let osascript = s.osascript_log();
    assert!(out.status.success(), "{out:?}\nosascript:\n{osascript}\ndaemon:\n{daemon_log}");
    assert!(String::from_utf8_lossy(&out.stdout).starts_with("VectorCraft restarted with the channel"), "{out:?}");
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
            .ends_with("unsetenv VECTORCRAFT_CONTROL_PORT\nunsetenv VECTORCRAFT_CONTROL_TOKEN\nunsetenv VECTORCRAFT_AUTOMATION_READ_ROOT\nunsetenv VECTORCRAFT_AUTOMATION_WRITE_ROOT\n")
    );
    assert!(s.config().contains("always_on = false"), "{}", s.config());
}
