// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Duration;

use craftcrew_craft::manage::{ManageConfig, ManageError, always_on, restart, start, stop};
use craftcrew_craft::probe::{Auth, CallError, call};
use craftcrew_craft::{AppSettings, ScanConfig, process, status_of};
use craftcrew_proto::CraftApp;
use craftcrew_proto::ipc::{AppState, ChannelState, QuitHow};
use craftcrew_testkit::{fake_launchctl, fake_osascript, make_fake_app_bundle};
use serde_json::json;

/// Fake bundles in a temp folder, fake `osascript`/`launchctl`, every app on a free port: no
/// test touches a real app or the session environment. Kills what is left on drop.
struct Lab {
    tmp: tempfile::TempDir,
    cfg: ManageConfig,
}

impl Lab {
    fn new(apps: &[CraftApp]) -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let apps_dir = tmp.path().join("Applications");
        std::fs::create_dir_all(&apps_dir).unwrap();
        for app in apps {
            make_fake_app_bundle(&apps_dir, *app, "1.0.0").unwrap();
        }
        let scan = ScanConfig {
            app_dirs: vec![apps_dir],
            apps: CraftApp::ALL
                .iter()
                .zip(craftcrew_testkit::unused_ports(CraftApp::ALL.len()))
                .map(|(a, port)| (*a, AppSettings { control_port: Some(port), ..AppSettings::default() }))
                .collect(),
            bin_dir: tmp.path().join("bin"),
            apps_dir: tmp.path().join("apps"),
            platform: Some(craftcrew_testkit::MAC_PLATFORM),
            tokens_dir: tmp.path().join("tokens"),
            probe_timeout: Some(Duration::from_secs(1)),
            reg: None,
        };
        let cfg = ManageConfig {
            scan,
            logs_dir: tmp.path().join("logs/apps"),
            default_read_root: tmp.path().join("home"),
            default_write_root: tmp.path().join("CraftCrew"),
            osascript: fake_osascript(tmp.path()).unwrap(),
            launchctl: fake_launchctl(tmp.path()).unwrap(),
            wmctrl: "wmctrl".into(),
            taskkill: "taskkill".into(),
            channel_timeout: Duration::from_secs(10),
            stop_timeout: Duration::from_secs(5),
        };
        Self { tmp, cfg }
    }

    fn bundle(&self, app: CraftApp) -> PathBuf {
        self.cfg.scan.app_dirs[0].join(format!("{}.app", app.display_name()))
    }

    fn port(&self, app: CraftApp) -> u16 {
        self.cfg.scan.port(app)
    }

    /// The command line of the running app.
    fn command_line(&self, app: CraftApp) -> String {
        let exe = self.bundle(app).join("Contents/MacOS").join(app.display_name());
        process::list().unwrap().into_iter().find(|p| p.command.starts_with(exe.to_str().unwrap())).unwrap().command
    }

    fn log(&self, name: &str) -> String {
        std::fs::read_to_string(self.tmp.path().join(name)).unwrap_or_default()
    }
}

impl Drop for Lab {
    fn drop(&mut self) {
        // A failed test shows what the apps said (a port they could not bind, …).
        if std::thread::panicking()
            && let Ok(logs) = std::fs::read_dir(&self.cfg.logs_dir)
        {
            for log in logs.flatten() {
                eprintln!("--- {}:\n{}", log.path().display(), std::fs::read_to_string(log.path()).unwrap_or_default());
            }
        }
        let dir = self.cfg.scan.app_dirs[0].to_string_lossy().into_owned();
        for p in process::list().unwrap_or_default() {
            if p.command.starts_with(&dir) {
                let _ = Command::new("kill").args(["-9", &p.pid.to_string()]).status();
            }
        }
    }
}

/// Change the document over the channel, so the app has unsaved work.
fn make_dirty(lab: &Lab, app: CraftApp, command: &str) {
    let token = lab.cfg.scan.token(app).flatten();
    call(lab.port(app), Auth::of(app, token.as_deref()), "engine.execute", json!({"command": command, "params": {}}), Duration::from_secs(2))
        .unwrap();
}

#[test]
fn start_runs_the_installed_app_with_its_channel_and_attaches_later() {
    let lab = Lab::new(&[CraftApp::VectorCraft]);
    let port = lab.port(CraftApp::VectorCraft);
    let started = start(&lab.cfg, CraftApp::VectorCraft).unwrap();
    assert!(!started.attached && !started.port_changed);
    assert_eq!(started.port, port);
    assert_eq!((started.status.state, started.status.channel), (AppState::RunningWithChannel, ChannelState::Responds));

    let exe = lab.bundle(CraftApp::VectorCraft).join("Contents/MacOS/VectorCraft");
    let home = lab.tmp.path().join("home");
    let craftcrew = lab.tmp.path().join("CraftCrew");
    assert_eq!(
        lab.command_line(CraftApp::VectorCraft),
        format!("{} --control {port} --automation-read-root {} --automation-write-root {}", exe.display(), home.display(), craftcrew.display())
    );
    assert!(craftcrew.is_dir(), "the write root is created");
    let log = std::fs::read_to_string(lab.cfg.logs_dir.join("vectorcraft.log")).unwrap();
    assert!(log.contains(&format!("craftcrew: {} --control {port}", exe.display())), "{log}");
    assert!(log.contains("vectorcraft: control server listening"), "{log}");

    let again = start(&lab.cfg, CraftApp::VectorCraft).unwrap();
    assert!(again.attached);
    assert_eq!(again.status.pid, started.status.pid);
}

#[test]
fn photocraft_gets_a_private_token_file() {
    let lab = Lab::new(&[CraftApp::PhotoCraft]);
    let started = start(&lab.cfg, CraftApp::PhotoCraft).unwrap();
    assert_eq!(started.status.channel, ChannelState::Responds);
    let token = lab.tmp.path().join("tokens/photocraft.token");
    let text = std::fs::read_to_string(&token).unwrap();
    assert_eq!(text.trim().len(), 64);
    assert_eq!(std::fs::metadata(&token).unwrap().permissions().mode() & 0o777, 0o600);
    assert!(lab.command_line(CraftApp::PhotoCraft).contains(&format!("--control-token-file {}", token.display())));
}

#[test]
fn filmcraft_gets_its_token_through_the_environment() {
    let lab = Lab::new(&[CraftApp::FilmCraft]);
    let started = start(&lab.cfg, CraftApp::FilmCraft).unwrap();
    assert_eq!(started.status.channel, ChannelState::Responds);
    let token = std::fs::read_to_string(lab.tmp.path().join("tokens/filmcraft.token")).unwrap().trim().to_owned();
    assert_eq!(token.len(), 64);
    let line = lab.command_line(CraftApp::FilmCraft);
    assert!(!line.contains(&token) && !line.contains("token"), "never on the command line: {line}");
    let port = lab.port(CraftApp::FilmCraft);
    let t = Duration::from_secs(2);
    assert_eq!(call(port, Auth::Every { token: None, field: "token" }, "ui.inspect", json!({}), t), Err(CallError::TokenMissing), "the app wants it");
    assert_eq!(call(port, Auth::Every { token: Some(&token), field: "token" }, "ui.inspect", json!({}), t).unwrap()["app"], "filmcraft");
}

#[test]
fn always_on_gives_filmcraft_its_token_without_showing_it() {
    let lab = Lab::new(&[CraftApp::FilmCraft]);
    let port = lab.port(CraftApp::FilmCraft);
    let on = always_on(&lab.cfg, CraftApp::FilmCraft, true).unwrap();
    let file = lab.tmp.path().join("tokens/filmcraft.token");
    let token = std::fs::read_to_string(&file).unwrap().trim().to_owned();
    assert_eq!(lab.log("launchctl.log"), format!("setenv FILMCRAFT_CONTROL_PORT {port}\nsetenv FILMCRAFT_CONTROL_TOKEN {token}\n"));
    assert_eq!(
        on.vars,
        [("FILMCRAFT_CONTROL_PORT".to_owned(), port.to_string()), ("FILMCRAFT_CONTROL_TOKEN".to_owned(), format!("the token in {}", file.display()))]
    );
    always_on(&lab.cfg, CraftApp::FilmCraft, false).unwrap();
    assert!(lab.log("launchctl.log").ends_with("unsetenv FILMCRAFT_CONTROL_PORT\nunsetenv FILMCRAFT_CONTROL_TOKEN\n"));
}

#[test]
fn ports_stay_unique_and_a_taken_port_moves() {
    let mut lab = Lab::new(&[CraftApp::VectorCraft, CraftApp::DesignCraft, CraftApp::FilmCraft]);
    // DesignCraft configured on VectorCraft's port, as their documentation suggests.
    let shared = lab.port(CraftApp::VectorCraft);
    lab.cfg.scan.apps.get_mut(&CraftApp::DesignCraft).unwrap().control_port = Some(shared);
    let vc = start(&lab.cfg, CraftApp::VectorCraft).unwrap();
    assert!(vc.port_changed && vc.port != shared);
    // The daemon writes the new port to config.
    lab.cfg.scan.apps.get_mut(&CraftApp::VectorCraft).unwrap().control_port = Some(vc.port);
    let dc = start(&lab.cfg, CraftApp::DesignCraft).unwrap();
    assert_ne!(dc.port, vc.port);
    assert_eq!(dc.status.channel, ChannelState::Responds);

    let taken = std::net::TcpListener::bind(("127.0.0.1", lab.port(CraftApp::FilmCraft))).unwrap();
    let fc = start(&lab.cfg, CraftApp::FilmCraft).unwrap();
    assert!(fc.port_changed && fc.port != lab.port(CraftApp::FilmCraft));
    drop(taken);
}

#[test]
fn an_app_without_channel_is_reported_and_restarted_only_when_confirmed() {
    let lab = Lab::new(&[CraftApp::VectorCraft]);
    // Opened "from the Dock": no `--control`.
    let mut dock = Command::new(lab.bundle(CraftApp::VectorCraft).join("Contents/MacOS/VectorCraft")).stderr(Stdio::null()).spawn().unwrap();
    let pid = dock.id();
    std::thread::spawn(move || dock.wait());
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(status_of(&lab.cfg.scan, CraftApp::VectorCraft).state, AppState::RunningWithoutChannel);

    let e = start(&lab.cfg, CraftApp::VectorCraft).unwrap_err();
    assert!(matches!(e, ManageError::RunningWithoutChannel { pid: p, .. } if p == pid), "{e:?}");
    assert!(e.to_string().contains("`craftcrew apps restart vectorcraft`"), "{e}");
    let e = restart(&lab.cfg, CraftApp::VectorCraft, false, false).unwrap_err();
    assert!(matches!(e, ManageError::NeedsConfirmation { .. }), "{e:?}");
    assert!(process::is_alive(pid), "nothing happens without confirmation");

    let started = restart(&lab.cfg, CraftApp::VectorCraft, true, false).unwrap();
    assert_eq!(started.status.state, AppState::RunningWithChannel);
    assert_ne!(started.status.pid, Some(pid));
    let script = lab.log("osascript.log");
    assert!(script.contains(&format!("tell application \"{}\" to quit", lab.bundle(CraftApp::VectorCraft).display())), "{script}");
}

#[test]
fn stop_uses_each_apps_regular_quit() {
    let lab = Lab::new(&[CraftApp::VectorCraft, CraftApp::PhotoCraft, CraftApp::DesignCraft, CraftApp::FilmCraft]);
    for app in [CraftApp::VectorCraft, CraftApp::PhotoCraft, CraftApp::DesignCraft, CraftApp::FilmCraft] {
        start(&lab.cfg, app).unwrap();
    }
    // DesignCraft's `app.quit` would drop a changed document: it goes through macOS then.
    make_dirty(&lab, CraftApp::DesignCraft, "frame.create");
    let expected = [
        (CraftApp::VectorCraft, QuitHow::Channel),
        (CraftApp::PhotoCraft, QuitHow::Os),
        (CraftApp::DesignCraft, QuitHow::Os),
        (CraftApp::FilmCraft, QuitHow::Channel),
    ];
    for (app, how) in expected {
        let stopped = stop(&lab.cfg, app, false).unwrap();
        assert_eq!((stopped.was_running, stopped.how), (true, Some(how)), "{app}");
        assert_eq!(status_of(&lab.cfg.scan, app).state, AppState::NotRunning, "{app}");
    }
    let script = lab.log("osascript.log");
    assert!(script.contains("PhotoCraft.app") && script.contains("DesignCraft.app") && !script.contains("VectorCraft.app"), "{script}");
    assert!(!stop(&lab.cfg, CraftApp::VectorCraft, false).unwrap().was_running);

    // A clean DesignCraft quits over the channel.
    start(&lab.cfg, CraftApp::DesignCraft).unwrap();
    assert_eq!(stop(&lab.cfg, CraftApp::DesignCraft, false).unwrap().how, Some(QuitHow::Channel));
}

#[test]
fn stop_waits_for_the_user_and_only_force_kills() {
    let mut lab = Lab::new(&[CraftApp::VectorCraft]);
    lab.cfg.stop_timeout = Duration::from_millis(800);
    let pid = start(&lab.cfg, CraftApp::VectorCraft).unwrap().status.pid.unwrap();
    make_dirty(&lab, CraftApp::VectorCraft, "shape.rectangle");
    // The app asks about the changed document and waits.
    let e = stop(&lab.cfg, CraftApp::VectorCraft, false).unwrap_err();
    assert!(matches!(e, ManageError::StillRunning { .. }), "{e:?}");
    assert!(e.to_string().contains("waiting for you to decide"), "{e}");
    assert!(process::is_alive(pid));
    let stopped = stop(&lab.cfg, CraftApp::VectorCraft, true).unwrap();
    assert_eq!(stopped.how, Some(QuitHow::Signal));
    assert!(!process::is_alive(pid));
}

#[test]
fn apps_that_are_not_installed() {
    let lab = Lab::new(&[]);
    assert!(matches!(start(&lab.cfg, CraftApp::LightCraft), Err(ManageError::NotInstalled(CraftApp::LightCraft))));
    assert!(matches!(stop(&lab.cfg, CraftApp::LightCraft, false), Err(ManageError::NotInstalled(_))));
    assert_eq!(start(&lab.cfg, CraftApp::EffectCraft).unwrap_err().to_string(), "EffectCraft is not installed");
}

#[test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "macOS only: launchctl; on Linux the stand-in is run while another test still writes it (Text file busy)"
)]
fn always_on_sets_and_removes_the_launchctl_variables() {
    let lab = Lab::new(&[CraftApp::PhotoCraft]);
    let port = lab.port(CraftApp::PhotoCraft);
    let on = always_on(&lab.cfg, CraftApp::PhotoCraft, true).unwrap();
    let token = lab.tmp.path().join("tokens/photocraft.token");
    assert_eq!(on.port, Some(port));
    assert!(token.is_file());
    let expected = format!(
        "setenv PHOTOCRAFT_CONTROL_PORT {port}\n\
         setenv PHOTOCRAFT_CONTROL_TOKEN_FILE {}\n\
         setenv PHOTOCRAFT_AUTOMATION_READ_ROOT {}\n\
         setenv PHOTOCRAFT_AUTOMATION_WRITE_ROOT {}\n",
        token.display(),
        lab.tmp.path().join("home").display(),
        lab.tmp.path().join("CraftCrew").display()
    );
    assert_eq!(lab.log("launchctl.log"), expected);

    always_on(&lab.cfg, CraftApp::PhotoCraft, false).unwrap();
    assert!(lab.log("launchctl.log").ends_with(
        "unsetenv PHOTOCRAFT_CONTROL_PORT\nunsetenv PHOTOCRAFT_CONTROL_TOKEN_FILE\nunsetenv PHOTOCRAFT_AUTOMATION_READ_ROOT\nunsetenv PHOTOCRAFT_AUTOMATION_WRITE_ROOT\n"
    ));
}
