// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use craftcrew_craft::{AppSettings, ScanConfig, process, scan};
use craftcrew_proto::CraftApp;
use craftcrew_proto::ipc::{AppState, AppStatus, ChannelState};
use craftcrew_testkit::make_fake_app_bundle;

/// A fake app the test itself started (discovery never starts anything); killed on drop.
struct Started {
    child: Child,
    port: u16,
}

impl Started {
    fn run(bundle: &Path, app: CraftApp, args: &[&str]) -> Self {
        let exe = bundle.join("Contents/MacOS").join(app.display_name());
        let mut child = Command::new(exe).args(["--control", "0"]).args(args).stderr(Stdio::piped()).spawn().unwrap();
        let mut reader = BufReader::new(child.stderr.take().unwrap());
        let port = loop {
            let mut line = String::new();
            assert!(reader.read_line(&mut line).unwrap() > 0, "fake app exited");
            if let Some(p) = line.trim().strip_prefix(&format!("{app}: control server listening on 127.0.0.1:")) {
                break p.parse().unwrap();
            }
        };
        std::thread::spawn(move || for _ in reader.lines() {});
        Self { child, port }
    }
}

impl Drop for Started {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Every app on a free port: a test never probes the default ports, where a real app may listen.
fn config(dirs: &[PathBuf], tmp: &Path) -> ScanConfig {
    ScanConfig {
        app_dirs: dirs.to_vec(),
        apps: CraftApp::ALL
            .iter()
            .zip(craftcrew_testkit::unused_ports(CraftApp::ALL.len()))
            .map(|(app, port)| (*app, AppSettings { control_port: Some(port), ..AppSettings::default() }))
            .collect(),
        bin_dir: tmp.join("bin"),
        apps_dir: tmp.join("apps"),
        platform: Some(craftcrew_testkit::MAC_PLATFORM),
        tokens_dir: tmp.join("tokens"),
        probe_timeout: Some(Duration::from_secs(2)),
        reg: None,
    }
}

fn status(all: &[AppStatus], app: CraftApp) -> &AppStatus {
    all.iter().find(|s| s.app == app).unwrap()
}

#[test]
fn installed_running_and_answering() {
    let tmp = tempfile::tempdir().unwrap();
    let apps = tmp.path().join("Applications");
    std::fs::create_dir_all(&apps).unwrap();
    let vc = make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    let pc = make_fake_app_bundle(&apps, CraftApp::PhotoCraft, "0.7.0").unwrap();

    // Not running yet.
    let mut cfg = config(std::slice::from_ref(&apps), tmp.path());
    let all = scan(&cfg);
    assert_eq!(all.iter().map(|s| s.app).collect::<Vec<_>>(), CraftApp::ALL);
    let v = status(&all, CraftApp::VectorCraft);
    assert_eq!((v.installed, v.version.as_deref(), v.path.as_deref()), (true, Some("0.9.0"), vc.to_str()));
    assert_eq!((v.running, v.pid, v.channel), (false, None, ChannelState::NoAnswer));
    assert_eq!(v.control_port, cfg.apps[&CraftApp::VectorCraft].control_port);
    assert_eq!(v.problem, None);
    let p = status(&all, CraftApp::PhotoCraft);
    assert_eq!((p.installed, p.version.as_deref()), (true, Some("0.7.0")));
    for app in [CraftApp::LightCraft, CraftApp::DesignCraft, CraftApp::EffectCraft, CraftApp::FilmCraft] {
        let s = status(&all, app);
        assert!(!s.installed && s.path.is_none() && s.version.is_none() && s.control_port.is_none(), "{s:?}");
    }

    // The test starts both; the scan finds them and their channels on the configured ports.
    let token_file = tmp.path().join("pc-token");
    std::fs::write(&token_file, format!("{}\n", "ab".repeat(32))).unwrap();
    let running_vc = Started::run(&vc, CraftApp::VectorCraft, &[]);
    let running_pc = Started::run(&pc, CraftApp::PhotoCraft, &["--control-token-file", token_file.to_str().unwrap()]);
    cfg.apps.get_mut(&CraftApp::VectorCraft).unwrap().control_port = Some(running_vc.port);
    cfg.apps.get_mut(&CraftApp::PhotoCraft).unwrap().control_port = Some(running_pc.port);
    let all = scan(&cfg);
    let v = status(&all, CraftApp::VectorCraft);
    assert_eq!((v.running, v.pid, v.control_port, v.channel), (true, Some(running_vc.child.id()), Some(running_vc.port), ChannelState::Responds));
    let p = status(&all, CraftApp::PhotoCraft);
    assert_eq!((p.running, p.channel), (true, ChannelState::TokenMissing), "no token in tokens/photocraft.token yet");

    // The token from the default place, then from a configured file.
    std::fs::create_dir_all(tmp.path().join("tokens")).unwrap();
    std::fs::write(tmp.path().join("tokens/photocraft.token"), "0".repeat(64)).unwrap();
    assert_eq!(status(&scan(&cfg), CraftApp::PhotoCraft).channel, ChannelState::TokenRejected);
    cfg.apps.get_mut(&CraftApp::PhotoCraft).unwrap().token_file = Some(token_file);
    assert_eq!(status(&scan(&cfg), CraftApp::PhotoCraft).channel, ChannelState::Responds);
}

/// Two apps document the same port (FigCraft and VectorCraft both say 7979). When one listens
/// there and the other runs without a channel of its own, the other is not "with a channel":
/// its commands would go to the wrong app.
#[test]
fn another_app_on_the_port_is_not_this_apps_channel() {
    let tmp = tempfile::tempdir().unwrap();
    let apps = tmp.path().join("Applications");
    std::fs::create_dir_all(&apps).unwrap();
    let vc = make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.16.0").unwrap();
    let fc = make_fake_app_bundle(&apps, CraftApp::FigCraft, "0.19.0").unwrap();
    let running_fc = Started::run(&fc, CraftApp::FigCraft, &[]);
    // VectorCraft runs too, and its own channel is somewhere else (as when its bind failed).
    let running_vc = Started::run(&vc, CraftApp::VectorCraft, &[]);
    let mut cfg = config(std::slice::from_ref(&apps), tmp.path());
    for app in [CraftApp::VectorCraft, CraftApp::FigCraft] {
        cfg.apps.get_mut(&app).unwrap().control_port = Some(running_fc.port);
    }
    if process::listeners(running_fc.port).is_none() {
        eprintln!("no tool here says who listens on a port: nothing to check");
        return;
    }
    let all = scan(&cfg);
    let f = status(&all, CraftApp::FigCraft);
    assert_eq!((f.state, f.channel, f.problem.as_deref()), (AppState::RunningWithChannel, ChannelState::Responds, None));
    let v = status(&all, CraftApp::VectorCraft);
    assert_eq!((v.state, v.channel, v.pid), (AppState::RunningWithoutChannel, ChannelState::NoAnswer, Some(running_vc.child.id())), "{v:?}");
    let problem = v.problem.as_deref().unwrap();
    let who = format!("port {} is answered by another program (pid {}, `FigCraft`), not by VectorCraft", running_fc.port, running_fc.child.id());
    assert!(problem.starts_with(&who), "{problem}");
    // On its own port it is itself again.
    cfg.apps.get_mut(&CraftApp::VectorCraft).unwrap().control_port = Some(running_vc.port);
    let v = craftcrew_craft::status_of(&cfg, CraftApp::VectorCraft);
    assert_eq!((v.state, v.problem), (AppState::RunningWithChannel, None));
}

#[test]
fn discovery_starts_and_stops_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let apps = tmp.path().join("Applications");
    std::fs::create_dir_all(&apps).unwrap();
    let bundles: Vec<PathBuf> = CraftApp::ALL.iter().map(|app| make_fake_app_bundle(&apps, *app, "1.0.0").unwrap()).collect();
    let fc = Started::run(&bundles[5], CraftApp::FilmCraft, &[]);
    let mut cfg = config(std::slice::from_ref(&apps), tmp.path());
    cfg.apps.get_mut(&CraftApp::FilmCraft).unwrap().control_port = Some(fc.port);
    for _ in 0..3 {
        let all = scan(&cfg);
        assert_eq!(all.iter().filter(|s| s.installed).count(), CraftApp::ALL.len());
        assert_eq!(all.iter().filter(|s| s.running).map(|s| s.app).collect::<Vec<_>>(), [CraftApp::FilmCraft]);
    }
    // No process was started from any bundle, and the one the test started still runs.
    let ps = process::list().unwrap();
    let from_bundles: Vec<u32> = ps.iter().filter(|p| p.command.contains(apps.to_str().unwrap())).map(|p| p.pid).collect();
    assert_eq!(from_bundles, [fc.child.id()]);
}

#[test]
fn search_order_configured_paths_and_cli() {
    let tmp = tempfile::tempdir().unwrap();
    let first = tmp.path().join("first");
    let second = tmp.path().join("second");
    let elsewhere = tmp.path().join("Volumes/Tools");
    for d in [&first, &second, &elsewhere] {
        std::fs::create_dir_all(d).unwrap();
    }
    make_fake_app_bundle(&second, CraftApp::DesignCraft, "0.5.0").unwrap();
    make_fake_app_bundle(&first, CraftApp::DesignCraft, "0.6.0").unwrap();
    let lc = make_fake_app_bundle(&elsewhere, CraftApp::LightCraft, "0.6.0").unwrap();

    let mut cfg = config(&[first, second], tmp.path());
    let dc = status(&scan(&cfg), CraftApp::DesignCraft).clone();
    assert_eq!(dc.version.as_deref(), Some("0.6.0"), "the first folder wins");
    assert!(!status(&scan(&cfg), CraftApp::LightCraft).installed);

    cfg.apps.get_mut(&CraftApp::LightCraft).unwrap().path = Some(lc.clone());
    let cli_dir = tmp.path().join("bin/lightcraft/0.6.1");
    std::fs::create_dir_all(&cli_dir).unwrap();
    std::fs::write(cli_dir.join("lightcraft-cli"), "").unwrap();
    let l = status(&scan(&cfg), CraftApp::LightCraft).clone();
    assert_eq!((l.installed, l.path.as_deref(), l.cli_version.as_deref()), (true, lc.to_str(), Some("0.6.1")));

    cfg.apps.get_mut(&CraftApp::FilmCraft).unwrap().path = Some(tmp.path().join("missing/FilmCraft.app"));
    let f = status(&scan(&cfg), CraftApp::FilmCraft).clone();
    assert!(!f.installed);
    assert!(f.problem.unwrap().contains("but there is no bundle there"));
}
