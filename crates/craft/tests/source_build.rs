// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! Building an app from source with a local git repository (`git init`, a tag) and a stand-in
//! `cargo` that compiles nothing: never the network, never a real build.

use std::path::{Path, PathBuf};
use std::time::Duration;

use craftcrew_craft::install::{InstallError, Setup, Tools, execute, prepare};
use craftcrew_craft::manage::{ManageConfig, start};
use craftcrew_craft::probe::{Auth, call};
use craftcrew_craft::{AppSettings, ScanConfig, process, status_of};
use craftcrew_proto::ipc::Release;
use craftcrew_proto::{AppSource, CraftApp, InstallAction};
use craftcrew_testkit::{MAC_PLATFORM, fake_cargo, fake_launchctl, fake_osascript, make_fake_git_repo};
use serde_json::{Value, json};

struct Lab {
    tmp: tempfile::TempDir,
    setup: Setup,
    repo: PathBuf,
}

impl Lab {
    fn new(app: CraftApp) -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let repo = make_fake_git_repo(&tmp.path().join("origin"), &["v1.0.0", "v1.1.0"]).unwrap();
        let mut apps: std::collections::BTreeMap<CraftApp, AppSettings> = CraftApp::ALL
            .iter()
            .zip(craftcrew_testkit::unused_ports(CraftApp::ALL.len()))
            .map(|(a, port)| (*a, AppSettings { control_port: Some(port), ..AppSettings::default() }))
            .collect();
        let settings = apps.get_mut(&app).unwrap();
        settings.source = AppSource::Git;
        settings.repo = Some(repo.display().to_string());
        let scan = ScanConfig {
            app_dirs: vec![tmp.path().join("Applications")],
            apps,
            bin_dir: tmp.path().join("craftcrew/bin"),
            apps_dir: tmp.path().join("craftcrew/apps"),
            platform: Some(MAC_PLATFORM),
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
        let tools = Tools { cargo: fake_cargo(tmp.path(), false).unwrap(), ..Tools::system() };
        let setup = Setup {
            manage,
            tools,
            downloads: tmp.path().join("craftcrew/cache/downloads"),
            old_versions: tmp.path().join("craftcrew/old-versions"),
            install_dir: tmp.path().join("Applications"),
            keep_old_versions: 2,
            src_dir: tmp.path().join("craftcrew/src"),
            build_logs: tmp.path().join("craftcrew/logs/build"),
            report: Default::default(),
        };
        Self { tmp, setup, repo }
    }

    /// The ref to build, as the daemon passes it (a release named after the tag).
    fn tag(git_ref: &str) -> Release {
        serde_json::from_value(json!({"tag": git_ref, "version": git_ref.trim_start_matches('v'), "name": null,
            "published_at": null, "url": null, "dmg": null, "cli_zip": null, "sums": null}))
        .unwrap()
    }

    fn dir(&self, app: CraftApp) -> PathBuf {
        self.setup.manage.scan.apps_dir.join(app.as_str())
    }

    fn current(&self, app: CraftApp) -> String {
        std::fs::read_to_string(self.dir(app).join("current")).unwrap_or_default().trim().to_owned()
    }

    fn build(&self, app: CraftApp, git_ref: &str) -> Result<craftcrew_proto::ipc::InstallDone, InstallError> {
        let plan = prepare(&self.setup, app, InstallAction::Build, Some(&Self::tag(git_ref)))?;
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

fn git(dir: &Path, args: &[&str]) -> String {
    let out = std::process::Command::new("git").arg("-C").arg(dir).args(args).output().unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

#[test]
fn a_build_from_a_tag() {
    let lab = Lab::new(CraftApp::VectorCraft);
    let app = CraftApp::VectorCraft;
    let plan = prepare(&lab.setup, app, InstallAction::Build, Some(&Lab::tag("v1.0.0"))).unwrap();
    let src = lab.setup.src_dir.join("vectorcraft");
    assert_eq!(plan.to_version, "1.0.0");
    assert_eq!(plan.build.as_ref().map(|b| (b.repo.clone(), b.git_ref.clone())), Some((lab.repo.display().to_string(), "v1.0.0".to_owned())));
    assert!(plan.files.is_empty());
    assert_eq!(plan.steps[0], format!("I will clone {} into {}.", lab.repo.display(), src.display()));
    assert_eq!(plan.steps[1], "I will check out v1.0.0.");
    assert!(
        plan.steps[2]
            .starts_with("I will build vectorcraft and vectorcraft-cli with `cargo build --release --locked -p vectorcraft -p vectorcraft-cli`")
    );
    assert!(!src.exists(), "nothing before `execute`");

    let done = execute(&lab.setup, &plan).unwrap();
    let root = lab.dir(app).join("1.0.0-src");
    assert_eq!(done.app_path, Some(root.display().to_string()));
    assert!(root.join("bin/vectorcraft").is_file() && root.join("bin/vectorcraft-cli").is_file());
    let manifest: Value = serde_json::from_str(&std::fs::read_to_string(root.join("craftcrew-install.json")).unwrap()).unwrap();
    assert_eq!((&manifest["source"], &manifest["version"], &manifest["git_ref"]), (&json!("git"), &json!("1.0.0"), &json!("v1.0.0")));
    assert_eq!(manifest["commit"], json!(git(&lab.repo, &["rev-parse", "v1.0.0"])), "the tag's commit");
    assert_eq!(lab.current(app), "1.0.0-src");
    assert_eq!(git(&src, &["rev-parse", "HEAD"]), git(&lab.repo, &["rev-parse", "v1.0.0"]), "the clone is at the tag, detached");
    assert_eq!(git(&src, &["rev-parse", "--abbrev-ref", "HEAD"]), "HEAD");
    let log = std::fs::read_to_string(lab.setup.build_logs.join("vectorcraft-1.0.0.log")).unwrap();
    assert!(log.contains("Compiling vectorcraft (fake)") && log.contains("Finished release (fake)"), "{log}");

    // Found as the installed app (portable layout, also on a Mac), and it runs at that version.
    let status = status_of(&lab.setup.manage.scan, app);
    assert_eq!((status.installed, status.version.as_deref()), (true, Some("1.0.0")));
    let started = start(&lab.setup.manage, app).unwrap();
    let inspect = call(started.port, Auth::None, "ui.inspect", json!({}), Duration::from_secs(2)).unwrap();
    assert_eq!(inspect["version"], "1.0.0");

    // A second build fetches into the clone; the new version becomes current while running.
    let done = lab.build(app, "v1.1.0").unwrap();
    assert!(done.restarted);
    assert_eq!(lab.current(app), "1.1.0-src");
    assert_eq!(done.old_path, Some(root.display().to_string()));
    assert!(root.is_dir(), "the previous build is kept");
}

#[test]
fn a_failed_build_changes_nothing() {
    let mut lab = Lab::new(CraftApp::LightCraft);
    let app = CraftApp::LightCraft;
    lab.build(app, "v1.0.0").unwrap();

    lab.setup.tools.cargo = fake_cargo(lab.tmp.path(), true).unwrap();
    let e = lab.build(app, "v1.1.0").unwrap_err();
    let text = e.to_string();
    let log = lab.setup.build_logs.join("lightcraft-1.1.0.log");
    assert!(text.starts_with("cargo build --release --locked -p lightcraft -p lightcraft-cli failed; the end of its log"), "{text}");
    assert!(text.contains(&log.display().to_string()) && text.contains("error: line 30") && text.contains("error: line 11"), "{text}");
    assert!(!text.contains("error: line 10\n"), "only the last 20 lines: {text}");
    assert_eq!(lab.current(app), "1.0.0-src", "the previous version stays current");
    assert!(!lab.dir(app).join("1.1.0-src").exists() && !lab.dir(app).join(".staging-1.1.0-src").exists());

    // A tag that is not there: the newest ones are named.
    lab.setup.tools.cargo = fake_cargo(lab.tmp.path(), false).unwrap();
    let e = lab.build(app, "v9.9.9").unwrap_err().to_string();
    assert!(e.contains("has no v9.9.9; the newest tags: v1.1.0, v1.0.0"), "{e}");
    assert_eq!(lab.current(app), "1.0.0-src");

    // No cargo at all.
    lab.setup.tools.cargo = lab.tmp.path().join("no-cargo");
    let e = prepare(&lab.setup, app, InstallAction::Build, Some(&Lab::tag("v1.1.0"))).unwrap_err();
    assert_eq!(e.to_string(), "cargo: cargo was not found: install Rust from https://rustup.rs, then try again");
}
