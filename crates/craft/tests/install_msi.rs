// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! Installs as on Windows with the official installer, also on a Mac: a fake `msiexec` that "installs"
//! a fake MSI into a temporary Program Files and a fake `reg` that answers `App Paths` and Settings ›
//! Apps from what it installed. Never the network, never a real app or the real registry.
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use craftcrew_craft::install::{InstallError, Setup, Tools, execute, kept_msi, kept_versions, prepare};
use craftcrew_craft::manage::ManageConfig;
use craftcrew_craft::releases::parse_for;
use craftcrew_craft::{AppSettings, ScanConfig, status_of};
use craftcrew_proto::ipc::{Arch, Os, Platform, Release};
use craftcrew_proto::{CraftApp, InstallAction};
use craftcrew_testkit::{fake_launchctl, fake_osascript, write_sums};
use serde_json::json;

const WINDOWS: Platform = Platform { os: Os::Windows, arch: Arch::X86_64 };
const APP: CraftApp = CraftApp::PhotoCraft;

struct Lab {
    tmp: tempfile::TempDir,
    setup: Setup,
}

fn script(path: &Path, body: &str) {
    std::fs::write(path, format!("#!/bin/sh\n{body}")).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

impl Lab {
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let t = tmp.path();
        let state = t.join("installed");
        let folder = t.join("Program Files/PhotoCraft");
        // `reg query <key> /ve`: App Paths; `reg query <Uninstall> /s /f PhotoCraft /d /e`: the product.
        script(
            &t.join("reg"),
            &format!(
                "[ -f '{state}' ] || exit 1\ncase \"$2\" in\n  *'App Paths\\photocraft.exe') printf '\\r\\nHKEY_LOCAL_MACHINE\\\\X\\r\\n    (Default)    REG_SZ    {exe}\\r\\n' ;;\n  *Uninstall) printf 'HKEY_LOCAL_MACHINE\\\\SOFTWARE\\\\Microsoft\\\\Windows\\\\CurrentVersion\\\\Uninstall\\\\{{AB12}}\\r\\n    DisplayName    REG_SZ    PhotoCraft\\r\\n' ;;\n  *) exit 1 ;;\nesac\n",
                state = state.display(),
                exe = folder.join("photocraft.exe").display()
            ),
        );
        // `msiexec /i <msi> …` installs the version the fake MSI names; `/x <code> …` removes it;
        // `exit-code` makes it fail.
        script(
            &t.join("msiexec"),
            &format!(
                "echo \"$*\" >> '{log}'\nif [ -f '{code}' ]; then exit $(cat '{code}'); fi\ncase \"$1\" in\n  /i) v=$(cat \"$2\"); mkdir -p '{folder}'; printf '#!/bin/sh\\nsleep 30\\n' > '{folder}/photocraft.exe'; printf '#!/bin/sh\\necho photocraft-cli %s\\n' \"$v\" > '{folder}/photocraft-cli.exe'; chmod +x '{folder}/photocraft.exe' '{folder}/photocraft-cli.exe'; touch '{state}' ;;\n  /x) rm -rf '{folder}' '{state}' ;;\nesac\n",
                log = t.join("msiexec.log").display(),
                code = t.join("exit-code").display(),
                folder = folder.display(),
                state = state.display()
            ),
        );
        let scan = ScanConfig {
            app_dirs: Vec::new(),
            apps: CraftApp::ALL
                .iter()
                .zip(craftcrew_testkit::unused_ports(CraftApp::ALL.len()))
                .map(|(a, port)| (*a, AppSettings { control_port: Some(port), ..AppSettings::default() }))
                .collect(),
            bin_dir: t.join("craftcrew/bin"),
            apps_dir: t.join("craftcrew/apps"),
            platform: Some(WINDOWS),
            tokens_dir: t.join("craftcrew/tokens"),
            probe_timeout: Some(Duration::from_secs(1)),
            reg: Some(t.join("reg")),
        };
        let manage = ManageConfig {
            scan,
            logs_dir: t.join("craftcrew/logs/apps"),
            default_read_root: t.join("home"),
            default_write_root: t.join("CraftCrew"),
            osascript: fake_osascript(t).unwrap(),
            launchctl: fake_launchctl(t).unwrap(),
            wmctrl: "wmctrl".into(),
            taskkill: "taskkill".into(),
            channel_timeout: Duration::from_secs(10),
            stop_timeout: Duration::from_secs(5),
        };
        let setup = Setup {
            manage,
            tools: Tools { msiexec: t.join("msiexec"), ..Tools::system() },
            downloads: t.join("craftcrew/cache/downloads"),
            old_versions: t.join("craftcrew/old-versions"),
            install_dir: PathBuf::new(),
            keep_old_versions: 1,
            src_dir: t.join("craftcrew/src"),
            build_logs: t.join("craftcrew/logs/build"),
            report: Default::default(),
        };
        Self { tmp, setup }
    }

    /// A release with the MSI (whose content is its version) and the portable zip, as GitHub lists them.
    fn release(&self, version: &str) -> Release {
        let dir = self.tmp.path().join(format!("releases/{version}"));
        std::fs::create_dir_all(&dir).unwrap();
        let msi = format!("photocraft-{version}-windows-x64.msi");
        let zip = format!("photocraft-{version}-windows-x64-portable.zip");
        std::fs::write(dir.join(&msi), version).unwrap();
        std::fs::write(dir.join(&zip), "not used").unwrap();
        write_sums(&dir, &[&msi, &zip]).unwrap();
        let asset = |name: &str| json!({"name": name, "size": 1, "browser_download_url": format!("file://{}", dir.join(name).display())});
        let json = json!({"tag_name": format!("v{version}"), "assets": [asset(&msi), asset(&zip), asset("SHA256SUMS.txt")]});
        parse_for(APP, &json, WINDOWS).unwrap()
    }

    fn run(&self, action: InstallAction, release: Option<&Release>) -> Result<craftcrew_proto::ipc::InstallDone, InstallError> {
        let plan = prepare(&self.setup, APP, action, release)?;
        execute(&self.setup, &plan)
    }

    fn msiexec_calls(&self) -> Vec<String> {
        let text = std::fs::read_to_string(self.tmp.path().join("msiexec.log")).unwrap_or_default();
        text.lines().map(|l| l.split(" /passive").next().unwrap_or_default().to_owned()).collect()
    }
}

#[test]
fn install_update_and_roll_back_with_the_official_installer() {
    let lab = Lab::new();
    let scan = &lab.setup.manage.scan;
    let folder = lab.tmp.path().join("Program Files/PhotoCraft");
    let old = &lab.setup.old_versions;
    let v013 = lab.release("0.13.0");
    assert_eq!(v013.msi.as_ref().map(|a| a.name.as_str()), Some("photocraft-0.13.0-windows-x64.msi"));
    assert_eq!(v013.package(), v013.msi.as_ref(), "the installer before the portable zip");

    // The plan: the MSI downloaded and checked; nothing installed yet.
    let plan = prepare(&lab.setup, APP, InstallAction::Install, Some(&v013)).unwrap();
    assert_eq!(plan.files.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), ["photocraft-0.13.0-windows-x64.msi"]);
    assert!(plan.steps[0].contains("official installer") && plan.steps[0].contains("Settings › Apps"), "{:?}", plan.steps);
    assert!(lab.msiexec_calls().is_empty());

    let done = execute(&lab.setup, &plan).unwrap();
    let msi = |v: &str| lab.setup.downloads.join(format!("photocraft-{v}/photocraft-{v}-windows-x64.msi")).display().to_string();
    assert_eq!(lab.msiexec_calls(), [format!("/i {}", msi("0.13.0"))]);
    assert_eq!(done.app_path, Some(folder.display().to_string()));
    assert_eq!(done.cli_version.as_deref(), Some("photocraft-cli 0.13.0"));
    let status = status_of(scan, APP);
    assert_eq!((status.installed, status.version.as_deref(), status.path), (true, Some("0.13.0"), Some(folder.display().to_string())));
    assert!(kept_msi(old, APP, "0.13.0").is_file(), "kept for a rollback");
    assert!(!scan.apps_dir.join("photocraft").exists(), "no portable copy");

    // Update: the new MSI over the old one; the oldest beyond `keep_old_versions` (1) besides the
    // current one stays.
    let done = lab.run(InstallAction::Update, Some(&lab.release("0.14.0"))).unwrap();
    assert_eq!((done.from_version.as_deref(), status_of(scan, APP).version.as_deref()), (Some("0.13.0"), Some("0.14.0")));
    let kept: Vec<String> = kept_versions(scan, old, APP).into_iter().map(|(v, _)| v).collect();
    assert_eq!(kept, ["0.14.0", "0.13.0"]);

    // Rollback: the installed one removed through its product code, the kept 0.13.0 installed.
    let plan = prepare(&lab.setup, APP, InstallAction::Rollback, None).unwrap();
    assert_eq!((plan.from_version.as_deref(), plan.to_version.as_str()), (Some("0.14.0"), "0.13.0"));
    execute(&lab.setup, &plan).unwrap();
    let calls = lab.msiexec_calls();
    assert_eq!(calls[calls.len() - 2..], ["/x {AB12}".to_owned(), format!("/i {}", kept_msi(old, APP, "0.13.0").display())]);
    assert_eq!(status_of(scan, APP).version.as_deref(), Some("0.13.0"));

    // A failed installer: its error and its log (a Unix exit code can't be 1602, the UAC refusal;
    // `windows::msiexec_result` has those), and nothing changed.
    std::fs::write(lab.tmp.path().join("exit-code"), "1").unwrap();
    let err = lab.run(InstallAction::Update, Some(&lab.release("0.15.0"))).unwrap_err().to_string();
    assert!(err.contains("error 1;") && err.contains("msiexec-install.log"), "{err}");
    assert_eq!(status_of(scan, APP).version.as_deref(), Some("0.13.0"));
}
