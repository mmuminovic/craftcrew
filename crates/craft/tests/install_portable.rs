// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! Installs as on Linux, also on a Mac: fake portable releases (real tar.gz files, `file://` URLs)
//! unpacked into a temporary `~/.craftcrew/apps`. Never the network, never a real app.

use std::path::{Path, PathBuf};
use std::time::Duration;

use craftcrew_craft::install::{InstallError, Setup, Tools, execute, prepare};
use craftcrew_craft::manage::{ManageConfig, start};
use craftcrew_craft::probe::{Auth, call};
use craftcrew_craft::releases::parse_for;
use craftcrew_craft::{AppSettings, ScanConfig, process, status_of};
use craftcrew_proto::ipc::{AppState, Release};
use craftcrew_proto::{CraftApp, InstallAction};
use craftcrew_testkit::{LINUX_PLATFORM, fake_launchctl, fake_osascript, make_fake_portable_release, write_sums};
use serde_json::{Value, json};

struct Lab {
    tmp: tempfile::TempDir,
    setup: Setup,
}

impl Lab {
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let scan = ScanConfig {
            app_dirs: Vec::new(),
            apps: CraftApp::ALL
                .iter()
                .zip(craftcrew_testkit::unused_ports(CraftApp::ALL.len()))
                .map(|(a, port)| (*a, AppSettings { control_port: Some(port), ..AppSettings::default() }))
                .collect(),
            bin_dir: tmp.path().join("craftcrew/bin"),
            apps_dir: tmp.path().join("craftcrew/apps"),
            platform: Some(LINUX_PLATFORM),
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
            stop_timeout: Duration::from_secs(5),
        };
        let setup = Setup {
            manage,
            tools: Tools::system(),
            downloads: tmp.path().join("craftcrew/cache/downloads"),
            old_versions: tmp.path().join("craftcrew/old-versions"),
            install_dir: PathBuf::new(),
            keep_old_versions: 2,
            src_dir: tmp.path().join("craftcrew/src"),
            build_logs: tmp.path().join("craftcrew/logs/build"),
            report: Default::default(),
        };
        Self { tmp, setup }
    }

    /// The folder a fake release of `app` at `version` is published in.
    fn files(&self, app: CraftApp, version: &str) -> PathBuf {
        self.tmp.path().join(format!("releases/{app}-{version}"))
    }

    /// A fake portable release, as CraftCrew reads it from GitHub on Linux.
    fn release(&self, app: CraftApp, version: &str) -> Release {
        let json = make_fake_portable_release(&self.files(app, version), app, version).unwrap();
        parse_for(app, &json, LINUX_PLATFORM).unwrap()
    }

    fn dir(&self, app: CraftApp) -> PathBuf {
        self.setup.manage.scan.apps_dir.join(app.as_str())
    }

    fn current(&self, app: CraftApp) -> String {
        std::fs::read_to_string(self.dir(app).join("current")).unwrap_or_default().trim().to_owned()
    }

    /// The folders in `<apps>/<app>/`, sorted (`current` is a file and not listed).
    fn folders(&self, app: CraftApp) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(self.dir(app))
            .map(|d| d.filter_map(Result::ok).filter(|e| e.path().is_dir()).map(|e| e.file_name().to_string_lossy().into_owned()).collect())
            .unwrap_or_default();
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
fn install_update_and_roll_back_a_portable_package() {
    let lab = Lab::new();
    let app = CraftApp::VectorCraft;
    let v090 = lab.release(app, "0.9.0");
    let dir = lab.dir(app);

    // The plan: the package downloaded and checked, the steps in words; nothing unpacked yet.
    let plan = prepare(&lab.setup, app, InstallAction::Install, Some(&v090)).unwrap();
    assert_eq!(plan.files.len(), 1);
    assert_eq!(plan.files[0].name, "vectorcraft-0.9.0-linux-x86_64.tar.gz");
    assert!(Path::new(&plan.files[0].path).starts_with(lab.setup.downloads.join("vectorcraft-0.9.0")));
    assert_eq!(
        plan.steps,
        [
            format!("I will unpack vectorcraft-0.9.0-linux-x86_64.tar.gz into {}.", dir.join("0.9.0").display()),
            format!("VectorCraft 0.9.0 becomes the current version ({}).", dir.join("current").display()),
        ]
    );
    assert!(!dir.exists(), "nothing installed before `execute`");

    let done = execute(&lab.setup, &plan).unwrap();
    let root = dir.join("0.9.0");
    assert_eq!(done.app_path, Some(root.display().to_string()));
    assert!(root.join("bin/vectorcraft").exists() && root.join("share/doc/vectorcraft/README").is_file(), "the leading folder is stripped");
    let manifest: Value = serde_json::from_str(&std::fs::read_to_string(root.join("craftcrew-install.json")).unwrap()).unwrap();
    assert_eq!(
        (&manifest["app"], &manifest["version"], &manifest["source"], &manifest["asset"], &manifest["sha256"]),
        (&json!("vectorcraft"), &json!("0.9.0"), &json!("release"), &json!("vectorcraft-0.9.0-linux-x86_64.tar.gz"), &json!(plan.files[0].sha256))
    );
    assert!(manifest["installed_at"].as_u64().unwrap() > 0);
    assert_eq!(lab.current(app), "0.9.0");
    assert_eq!(lab.folders(app), ["0.9.0"], "no staging folder left");
    assert_eq!(done.cli_version.as_deref(), Some("vectorcraft-cli 0.9.0"), "the CLI came in the package");
    let status = status_of(&lab.setup.manage.scan, app);
    assert_eq!((status.installed, status.version.as_deref(), status.cli_version.as_deref()), (true, Some("0.9.0"), Some("0.9.0")));
    let e = prepare(&lab.setup, app, InstallAction::InstallCli, None).unwrap_err();
    assert_eq!(e.to_string(), "on this platform vectorcraft-cli comes in VectorCraft's package; it is installed and updated with the app");

    // 0.10.0 while VectorCraft runs: quit the regular way, unpacked beside 0.9.0, started again.
    let started = start(&lab.setup.manage, app).unwrap();
    let v0100 = lab.release(app, "0.10.0");
    let plan = prepare(&lab.setup, app, InstallAction::Update, Some(&v0100)).unwrap();
    assert!(plan.steps[0].starts_with("I will quit VectorCraft the regular way (pid "), "{:?}", plan.steps);
    assert_eq!(
        plan.steps[2],
        format!(
            "VectorCraft 0.10.0 becomes the current version ({}); 0.9.0 stays in {} for a rollback.",
            dir.join("current").display(),
            root.display()
        )
    );
    assert_eq!(plan.steps.last().unwrap(), "I will start VectorCraft again with the control channel.");
    let done = execute(&lab.setup, &plan).unwrap();
    assert!(done.restarted);
    assert_eq!(done.old_path, Some(root.display().to_string()));
    assert_eq!(lab.current(app), "0.10.0");
    assert_eq!(lab.folders(app), ["0.10.0", "0.9.0"]);
    let status = status_of(&lab.setup.manage.scan, app);
    assert_eq!((status.state, status.version.as_deref()), (AppState::RunningWithChannel, Some("0.10.0")));
    assert_ne!(status.pid, started.status.pid, "a new process");
    let inspect = call(status.control_port.unwrap(), Auth::None, "ui.inspect", json!({}), Duration::from_secs(2)).unwrap();
    assert_eq!(inspect["version"], "0.10.0", "the new version runs");

    // Rollback: only `current` changes.
    let plan = prepare(&lab.setup, app, InstallAction::Rollback, None).unwrap();
    assert_eq!((plan.from_version.as_deref(), plan.to_version.as_str()), (Some("0.10.0"), "0.9.0"));
    assert!(plan.files.is_empty());
    let done = execute(&lab.setup, &plan).unwrap();
    assert_eq!(lab.current(app), "0.9.0");
    assert_eq!(lab.folders(app), ["0.10.0", "0.9.0"]);
    assert_eq!(done.app_path, Some(root.display().to_string()));
    let status = status_of(&lab.setup.manage.scan, app);
    assert_eq!((status.state, status.version.as_deref()), (AppState::RunningWithChannel, Some("0.9.0")));
}

#[test]
fn keep_old_versions_never_touches_current() {
    let mut lab = Lab::new();
    lab.setup.keep_old_versions = 1;
    let app = CraftApp::LightCraft;
    lab.run(app, InstallAction::Install, Some(&lab.release(app, "0.6.0"))).unwrap();
    lab.run(app, InstallAction::Update, Some(&lab.release(app, "0.7.0"))).unwrap();
    assert_eq!(lab.folders(app), ["0.6.0", "0.7.0"]);

    let v080 = lab.release(app, "0.8.0");
    let plan = prepare(&lab.setup, app, InstallAction::Update, Some(&v080)).unwrap();
    assert!(plan.steps.iter().any(|s| s == "I will delete older kept versions (`keep_old_versions` = 1): LightCraft 0.6.0."), "{:?}", plan.steps);
    execute(&lab.setup, &plan).unwrap();
    assert_eq!((lab.folders(app), lab.current(app)), (vec!["0.7.0".to_owned(), "0.8.0".to_owned()], "0.8.0".to_owned()));

    // Rolled back to 0.7.0, then updated to 0.9.0: 0.7.0 stays (newest besides current), 0.8.0 goes.
    lab.run(app, InstallAction::Rollback, None).unwrap();
    assert_eq!(lab.current(app), "0.7.0");
    lab.setup.keep_old_versions = 0;
    let v090 = lab.release(app, "0.9.0");
    let plan = prepare(&lab.setup, app, InstallAction::Update, Some(&v090)).unwrap();
    execute(&lab.setup, &plan).unwrap();
    assert_eq!((lab.folders(app), lab.current(app)), (vec!["0.9.0".to_owned()], "0.9.0".to_owned()), "keep 0: only the current one");
    let e = prepare(&lab.setup, app, InstallAction::Rollback, None).unwrap_err();
    assert!(matches!(e, InstallError::NoOldVersion { .. }), "{e}");
}

#[test]
fn a_bad_package_changes_nothing() {
    let lab = Lab::new();
    let app = CraftApp::PhotoCraft;
    lab.run(app, InstallAction::Install, Some(&lab.release(app, "0.7.0"))).unwrap();
    let before = (lab.folders(app), lab.current(app));
    let name = "photocraft-0.8.0-linux-x86_64.tar.gz";

    // A package whose SHA256 does not match: deleted, nothing changed.
    let release = lab.release(app, "0.8.0");
    let files = lab.files(app, "0.8.0");
    std::fs::write(files.join("SHA256SUMS.txt"), format!("{}  {name}\n", "0".repeat(64))).unwrap();
    let e = prepare(&lab.setup, app, InstallAction::Update, Some(&release)).unwrap_err();
    assert!(e.to_string().starts_with(&format!("the SHA256 of {name} does not match SHA256SUMS.txt")), "{e}");
    assert!(!lab.setup.downloads.join("photocraft-0.8.0").join(name).exists(), "the bad file is deleted");
    assert_eq!((lab.folders(app), lab.current(app)), before);

    // A package SHA256SUMS.txt does not name.
    std::fs::write(files.join("SHA256SUMS.txt"), "").unwrap();
    let e = prepare(&lab.setup, app, InstallAction::Update, Some(&release)).unwrap_err();
    assert_eq!(e.to_string(), format!("{name} is not in the release's SHA256SUMS.txt; nothing is installed without a check"));
    assert_eq!((lab.folders(app), lab.current(app)), before);

    // A package with an entry climbing out of its folder: refused before unpacking.
    let evil = lab.tmp.path().join("evil");
    std::fs::create_dir_all(evil.join("photocraft-0.8.0-linux-x86_64/bin")).unwrap();
    std::fs::write(evil.join("outside.txt"), "x").unwrap();
    std::fs::write(evil.join("photocraft-0.8.0-linux-x86_64/bin/photocraft"), "x").unwrap();
    let out = std::process::Command::new("/usr/bin/tar")
        .args(["-czPf"])
        .arg(files.join(name))
        .arg("-C")
        .arg(evil.join("photocraft-0.8.0-linux-x86_64"))
        .args(["bin", "../outside.txt"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    write_sums(&files, &[name]).unwrap();
    let e = lab.run(app, InstallAction::Update, Some(&release)).unwrap_err();
    assert_eq!(e.to_string(), format!("{name} has an entry outside its folder (../outside.txt); nothing was installed"));
    assert_eq!((lab.folders(app), lab.current(app)), before);
    assert!(!lab.dir(app).parent().unwrap().join("outside.txt").exists());

    // A package without the app in it.
    std::fs::remove_file(evil.join("photocraft-0.8.0-linux-x86_64/bin/photocraft")).unwrap();
    std::fs::write(evil.join("photocraft-0.8.0-linux-x86_64/bin/other"), "x").unwrap();
    let out = std::process::Command::new("/usr/bin/tar")
        .arg("-czf")
        .arg(files.join(name))
        .arg("-C")
        .arg(&evil)
        .arg("photocraft-0.8.0-linux-x86_64")
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    write_sums(&files, &[name]).unwrap();
    let e = lab.run(app, InstallAction::Update, Some(&release)).unwrap_err();
    assert_eq!(e.to_string(), format!("release PhotoCraft 0.8.0 has no bin/photocraft in {name}"));
    assert_eq!((lab.folders(app), lab.current(app)), before);
}

#[test]
fn a_release_without_this_platforms_package() {
    let lab = Lab::new();
    let app = CraftApp::FilmCraft;
    let mut release = lab.release(app, "0.6.0");
    release.portable = None;
    let e = prepare(&lab.setup, app, InstallAction::Install, Some(&release)).unwrap_err();
    assert_eq!(e.to_string(), "release FilmCraft 0.6.0 has no package for linux-x86_64");
    assert!(lab.folders(app).is_empty());
}

#[test]
fn without_a_way_to_close_its_window_nothing_is_killed() {
    // PhotoCraft quits through the system (its channel's `app.quit` would not ask). On Linux without
    // an X display there is no regular way: CraftCrew says what to do and leaves it running.
    if std::env::var_os("DISPLAY").is_some() {
        return; // an X display: `wmctrl` would be used (unit tests in `manage.rs`)
    }
    let lab = Lab::new();
    let app = CraftApp::PhotoCraft;
    lab.run(app, InstallAction::Install, Some(&lab.release(app, "0.7.0"))).unwrap();
    let started = start(&lab.setup.manage, app).unwrap();
    let pid = started.status.pid.unwrap();
    let e = craftcrew_craft::manage::stop(&lab.setup.manage, app, false).unwrap_err().to_string();
    assert!(e.contains("close PhotoCraft's window yourself") && e.contains("`--force` ends it without asking"), "{e}");
    assert!(process::is_alive(pid), "never killed without --force");
    assert_eq!(status_of(&lab.setup.manage.scan, app).state, AppState::RunningWithChannel);
    // `--force` does end it.
    craftcrew_craft::manage::stop(&lab.setup.manage, app, true).unwrap();
    assert!(!process::is_alive(pid));
}
