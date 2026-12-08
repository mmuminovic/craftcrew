// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! Installs into a temporary `install_dir` from fake releases (real DMGs and zips, `file://`
//! URLs): never `/Applications`, never the network.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use craftcrew_craft::discover::read_bundle;
use craftcrew_craft::install::{InstallError, Setup, Tools, execute, prepare};
use craftcrew_craft::manage::{ManageConfig, start};
use craftcrew_craft::probe::{Auth, call};
use craftcrew_craft::releases::parse;
use craftcrew_craft::{AppSettings, ScanConfig, process, status_of};
use craftcrew_proto::ipc::{AppState, Release};
use craftcrew_proto::{CraftApp, InstallAction};
use craftcrew_testkit::{fake_launchctl, fake_osascript, make_fake_app_bundle, make_fake_release};
use serde_json::json;

struct Lab {
    tmp: tempfile::TempDir,
    setup: Setup,
}

impl Lab {
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let apps = tmp.path().join("Applications");
        std::fs::create_dir_all(&apps).unwrap();
        let scan = ScanConfig {
            app_dirs: vec![apps.clone()],
            apps: CraftApp::ALL
                .iter()
                .zip(craftcrew_testkit::unused_ports(CraftApp::ALL.len()))
                .map(|(a, port)| (*a, AppSettings { control_port: Some(port), ..AppSettings::default() }))
                .collect(),
            bin_dir: tmp.path().join("craftcrew/bin"),
            apps_dir: tmp.path().join("craftcrew/apps"),
            platform: Some(craftcrew_testkit::MAC_PLATFORM),
            tokens_dir: tmp.path().join("craftcrew/tokens"),
            probe_timeout: Some(Duration::from_secs(1)),
            reg: None,
        };
        let manage = ManageConfig {
            scan,
            logs_dir: tmp.path().join("craftcrew/logs/apps"),
            default_read_root: tmp.path().join("home"),
            default_write_root: tmp.path().join("CraftCrew"),
            osascript: fake_osascript(tmp.path()).unwrap(),
            launchctl: fake_launchctl(tmp.path()).unwrap(),
            wmctrl: "wmctrl".into(),
            taskkill: "taskkill".into(),
            channel_timeout: Duration::from_secs(10),
            stop_timeout: Duration::from_secs(2),
        };
        let setup = Setup {
            manage,
            tools: Tools::system(),
            downloads: tmp.path().join("craftcrew/cache/downloads"),
            old_versions: tmp.path().join("craftcrew/old-versions"),
            install_dir: apps,
            keep_old_versions: 2,
            src_dir: tmp.path().join("craftcrew/src"),
            build_logs: tmp.path().join("craftcrew/logs/build"),
            report: Default::default(),
        };
        Self { tmp, setup }
    }

    /// A fake official release, as CraftCrew reads it from GitHub.
    fn release(&self, app: CraftApp, version: &str) -> Release {
        let json = make_fake_release(&self.tmp.path().join(format!("releases/{app}-{version}")), app, version).unwrap();
        parse(app, &json).unwrap()
    }

    fn bundle(&self, app: CraftApp) -> PathBuf {
        self.setup.install_dir.join(format!("{}.app", app.display_name()))
    }

    fn version_at(&self, path: &Path, app: CraftApp) -> Option<String> {
        read_bundle(app, path).version
    }

    fn old(&self) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(&self.setup.old_versions)
            .map(|d| d.filter_map(Result::ok).map(|e| e.file_name().to_string_lossy().into_owned()).collect())
            .unwrap_or_default();
        names.sort();
        names
    }

    fn install_dir_entries(&self) -> Vec<String> {
        let mut names: Vec<String> =
            std::fs::read_dir(&self.setup.install_dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        names.sort();
        names
    }

    fn run(&self, app: CraftApp, action: InstallAction, release: Option<&Release>) -> Result<craftcrew_proto::ipc::InstallDone, InstallError> {
        let plan = prepare(&self.setup, app, action, release)?;
        execute(&self.setup, &plan)
    }
}

impl Drop for Lab {
    fn drop(&mut self) {
        let dir = self.tmp.path().to_string_lossy().into_owned();
        for p in process::list().unwrap_or_default() {
            if p.command.starts_with(&dir) {
                let _ = std::process::Command::new("kill").args(["-9", &p.pid.to_string()]).status();
            }
        }
    }
}

#[test]
#[cfg_attr(not(target_os = "macos"), ignore = "macOS only: disk images are made and opened with hdiutil")]
fn install_update_and_roll_back() {
    let mut lab = Lab::new();
    lab.setup.keep_old_versions = 1;
    let app = CraftApp::VectorCraft;
    let v090 = lab.release(app, "0.9.0");

    // First install: the plan lists the steps; the files are already checked.
    let plan = prepare(&lab.setup, app, InstallAction::Install, Some(&v090)).unwrap();
    assert_eq!((plan.from_version.as_deref(), plan.to_version.as_str()), (None, "0.9.0"));
    assert_eq!(plan.files.len(), 2);
    assert!(plan.files.iter().all(|f| f.sha256.len() == 64 && Path::new(&f.path).starts_with(lab.setup.downloads.join("vectorcraft-0.9.0"))));
    assert_eq!(plan.steps[0], format!("I will copy VectorCraft 0.9.0 from the DMG to {}.", lab.bundle(app).display()));
    assert!(plan.steps[1].starts_with("I will unpack vectorcraft-cli 0.9.0 to "), "{:?}", plan.steps);
    assert!(!lab.bundle(app).exists(), "nothing installed before `execute`");
    let done = execute(&lab.setup, &plan).unwrap();
    assert_eq!(lab.version_at(&lab.bundle(app), app).as_deref(), Some("0.9.0"));
    assert_eq!(done.cli_version.as_deref(), Some("vectorcraft-cli 0.9.0"));
    let bin = lab.setup.manage.scan.bin_dir.join("vectorcraft");
    assert!(bin.join("0.9.0/vectorcraft-cli").is_file() && bin.join("0.9.0/README.md").is_file());
    assert_eq!(std::fs::read_link(bin.join("current")).unwrap(), Path::new("0.9.0"));
    assert!(done.warnings.iter().any(|w| w.starts_with("Gatekeeper (spctl) does not accept VectorCraft")), "an unsigned fake: {:?}", done.warnings);
    assert_eq!(lab.install_dir_entries(), ["VectorCraft.app"], "no staging folder left");
    let e = prepare(&lab.setup, app, InstallAction::Install, Some(&v090)).unwrap_err();
    assert_eq!(e.to_string(), "VectorCraft is already installed (0.9.0); `craftcrew update vectorcraft` installs a new version");
    let e = prepare(&lab.setup, app, InstallAction::Update, Some(&v090)).unwrap_err();
    assert_eq!(e.to_string(), "VectorCraft 0.9.0 is the latest official version");

    // Update: the old one is kept for rolling back.
    let v0100 = lab.release(app, "0.10.0");
    let done = lab.run(app, InstallAction::Update, Some(&v0100)).unwrap();
    assert_eq!(lab.version_at(&lab.bundle(app), app).as_deref(), Some("0.10.0"));
    assert_eq!(done.old_path, Some(lab.setup.old_versions.join("VectorCraft-0.9.0.app").display().to_string()));
    assert_eq!(lab.old(), ["VectorCraft-0.9.0.app"]);
    assert_eq!(std::fs::read_link(bin.join("current")).unwrap(), Path::new("0.10.0"));

    // Another one: `keep_old_versions = 1` keeps only the newest old version.
    let v0110 = lab.release(app, "0.11.0");
    let plan = prepare(&lab.setup, app, InstallAction::Update, Some(&v0110)).unwrap();
    assert!(plan.steps.iter().any(|s| s == "I will delete older saved versions (`keep_old_versions` = 1): VectorCraft 0.9.0."), "{:?}", plan.steps);
    execute(&lab.setup, &plan).unwrap();
    assert_eq!(lab.old(), ["VectorCraft-0.10.0.app"]);

    // Rollback: 0.10.0 back in place, its CLI current again; 0.11.0 kept instead.
    let plan = prepare(&lab.setup, app, InstallAction::Rollback, None).unwrap();
    assert_eq!((plan.from_version.as_deref(), plan.to_version.as_str()), (Some("0.11.0"), "0.10.0"));
    let done = execute(&lab.setup, &plan).unwrap();
    assert_eq!(lab.version_at(&lab.bundle(app), app).as_deref(), Some("0.10.0"));
    assert_eq!(lab.old(), ["VectorCraft-0.11.0.app"]);
    assert_eq!(done.cli_version.as_deref(), Some("vectorcraft-cli 0.10.0"));
    assert_eq!(std::fs::read_link(bin.join("current")).unwrap(), Path::new("0.10.0"));
    assert_eq!(lab.install_dir_entries(), ["VectorCraft.app"]);
}

#[test]
#[cfg_attr(not(target_os = "macos"), ignore = "macOS only: disk images are made and opened with hdiutil")]
fn a_wrong_checksum_changes_nothing() {
    let lab = Lab::new();
    let app = CraftApp::LightCraft;
    make_fake_app_bundle(&lab.setup.install_dir, app, "0.6.0").unwrap();
    let mut release = lab.release(app, "0.6.1");
    // The DMG is not the one `SHA256SUMS.txt` describes.
    let dmg = PathBuf::from(release.dmg.as_ref().unwrap().url.trim_start_matches("file://"));
    std::fs::write(&dmg, "something else").unwrap();
    let e = prepare(&lab.setup, app, InstallAction::Update, Some(&release)).unwrap_err();
    assert!(matches!(e, InstallError::Checksum { .. }), "{e}");
    assert!(e.to_string().ends_with("the file was deleted and nothing was changed"), "{e}");
    assert!(!lab.setup.downloads.join("lightcraft-0.6.1/lightcraft-0.6.1-macos-universal.dmg").exists());
    assert_eq!(lab.version_at(&lab.bundle(app), app).as_deref(), Some("0.6.0"));
    assert_eq!(lab.install_dir_entries(), ["LightCraft.app"]);
    assert!(lab.old().is_empty());

    // A file the sums do not name is not installed either.
    release.sums = None;
    let e = prepare(&lab.setup, app, InstallAction::Update, Some(&release)).unwrap_err();
    assert_eq!(e.to_string(), "release LightCraft 0.6.1 has no SHA256SUMS.txt");
}

#[test]
#[cfg_attr(not(target_os = "macos"), ignore = "macOS only: disk images are made and opened with hdiutil")]
fn a_running_app_is_asked_to_quit_and_never_killed() {
    let lab = Lab::new();
    let app = CraftApp::VectorCraft;
    make_fake_app_bundle(&lab.setup.install_dir, app, "0.9.0").unwrap();
    let v0100 = lab.release(app, "0.10.0");
    let started = start(&lab.setup.manage, app).unwrap();
    let pid = started.status.pid.unwrap();
    // Unsaved work: VectorCraft's `app.quit` asks the user and stays open.
    call(lab.setup.manage.scan.port(app), Auth::None, "engine.execute", json!({"command": "shape.rectangle", "params": {}}), Duration::from_secs(2))
        .unwrap();

    let plan = prepare(&lab.setup, app, InstallAction::Update, Some(&v0100)).unwrap();
    assert_eq!(
        plan.steps[0],
        format!(
            "I will quit VectorCraft the regular way (pid {pid}); you can save your changes. If it stays open, everything stops without changes."
        )
    );
    assert_eq!(plan.steps.last().unwrap(), "I will start VectorCraft again with the control channel.");
    let e = execute(&lab.setup, &plan).unwrap_err();
    assert!(matches!(e, InstallError::StillRunning { .. }), "{e}");
    assert!(e.to_string().contains("nothing was changed"), "{e}");
    assert!(process::is_alive(pid), "never killed");
    assert_eq!(lab.version_at(&lab.bundle(app), app).as_deref(), Some("0.9.0"));
    assert_eq!(lab.install_dir_entries(), ["VectorCraft.app"]);
    let _ = std::process::Command::new("kill").args(["-9", &pid.to_string()]).status();
    while process::is_alive(pid) {
        std::thread::sleep(Duration::from_millis(50));
    }

    // Without unsaved work it quits on request, is updated and comes back with its channel.
    let pid = start(&lab.setup.manage, app).unwrap().status.pid.unwrap();
    let plan = prepare(&lab.setup, app, InstallAction::Update, Some(&v0100)).unwrap();
    let done = execute(&lab.setup, &plan).unwrap();
    assert!(done.restarted);
    assert!(!process::is_alive(pid));
    let status = status_of(&lab.setup.manage.scan, app);
    assert_eq!((status.state, status.version.as_deref()), (AppState::RunningWithChannel, Some("0.10.0")));
}

#[test]
#[cfg_attr(not(target_os = "macos"), ignore = "macOS only: disk images are made and opened with hdiutil")]
fn install_cli_takes_the_installed_versions_release() {
    let lab = Lab::new();
    let app = CraftApp::PhotoCraft;
    make_fake_app_bundle(&lab.setup.install_dir, app, "0.7.0").unwrap();
    let v071 = lab.release(app, "0.7.1");
    let e = prepare(&lab.setup, app, InstallAction::InstallCli, Some(&v071)).unwrap_err();
    assert_eq!(e.to_string(), "PhotoCraft 0.7.0 and release 0.7.1 are not the same version");

    let v070 = lab.release(app, "0.7.0");
    let plan = prepare(&lab.setup, app, InstallAction::InstallCli, Some(&v070)).unwrap();
    assert_eq!(plan.files.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), ["photocraft-cli-0.7.0-macos-universal.zip"]);
    let done = execute(&lab.setup, &plan).unwrap();
    assert_eq!(done.cli_version.as_deref(), Some("photocraft-cli 0.7.0"));
    assert_eq!(status_of(&lab.setup.manage.scan, app).cli_version.as_deref(), Some("0.7.0"));
    assert!(done.app_path.is_none() && done.old_path.is_none(), "the app is not touched");
    assert!(lab.old().is_empty());
}

#[test]
#[cfg_attr(not(target_os = "macos"), ignore = "macOS only: disk images are made and opened with hdiutil")]
fn no_rights_for_the_install_dir_is_said_plainly() {
    let lab = Lab::new();
    let app = CraftApp::DesignCraft;
    let release = lab.release(app, "0.6.0");
    let plan = prepare(&lab.setup, app, InstallAction::Install, Some(&release)).unwrap();
    let dir = &lab.setup.install_dir;
    std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o555)).unwrap();
    let e = execute(&lab.setup, &plan).unwrap_err();
    std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(
        e.to_string(),
        format!(
            "CraftCrew may not write to {}. Without sudo: set `install_dir` to a folder you may write to (e.g. ~/Applications) or install by hand from the DMG",
            dir.display()
        )
    );
    assert!(lab.install_dir_entries().is_empty());
}

#[test]
fn nothing_to_roll_back_to() {
    let lab = Lab::new();
    make_fake_app_bundle(&lab.setup.install_dir, CraftApp::FilmCraft, "0.6.0").unwrap();
    let e = prepare(&lab.setup, CraftApp::FilmCraft, InstallAction::Rollback, None).unwrap_err();
    assert_eq!(e.to_string(), format!("no previous version of FilmCraft in {}", lab.setup.old_versions.display()));
    let e = prepare(&lab.setup, CraftApp::EffectCraft, InstallAction::Rollback, None).unwrap_err();
    assert_eq!(e.to_string(), "EffectCraft is not installed; `craftcrew install effectcraft` installs it");
}

#[test]
#[cfg_attr(not(target_os = "macos"), ignore = "macOS only: disk images are made and opened with hdiutil")]
fn each_step_is_told() {
    let mut lab = Lab::new();
    let heard = std::sync::Arc::new(std::sync::Mutex::new(Vec::<craftcrew_craft::install::Progress>::new()));
    let sink = std::sync::Arc::clone(&heard);
    lab.setup.report = craftcrew_craft::install::Reporter::new(move |p| sink.lock().unwrap().push(p));
    let app = CraftApp::VectorCraft;
    let v090 = lab.release(app, "0.9.0");
    let plan = prepare(&lab.setup, app, InstallAction::Install, Some(&v090)).unwrap();
    let steps: Vec<String> = heard.lock().unwrap().iter().map(|p| p.step.clone()).collect();
    let dmg = plan.files.iter().find(|f| f.name.ends_with(".dmg")).unwrap();
    assert!(steps.contains(&format!("Downloading {}", dmg.name)), "{steps:?}");
    assert!(steps.contains(&format!("Checking the SHA256 of {}", dmg.name)), "{steps:?}");
    // A download says how much of it is there, ending at its size.
    let last = heard.lock().unwrap().iter().rev().find(|p| p.step == format!("Downloading {}", dmg.name)).cloned().unwrap();
    assert_eq!(last.done, Some(dmg.size));
    heard.lock().unwrap().clear();
    execute(&lab.setup, &plan).unwrap();
    let steps: Vec<String> = heard.lock().unwrap().iter().map(|p| p.step.clone()).collect();
    assert_eq!(steps[0], "Copying VectorCraft 0.9.0 from the DMG", "{steps:?}");
    assert!(steps.iter().any(|s| s.starts_with("Placing VectorCraft in ")), "{steps:?}");
    assert!(steps.contains(&"Setting up vectorcraft-cli 0.9.0".to_owned()), "{steps:?}");
}
