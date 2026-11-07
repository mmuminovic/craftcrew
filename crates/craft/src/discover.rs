//! Installed apps. Only reads files.
//! - macOS: bundles `<dir>/<App>.app` in the configured folders (or a configured path), read from
//!   `Contents/Info.plist`.
//! - Windows: the official install (the app's MSI, `Program Files\<App>\`, found through
//!   `App Paths`; `crate::windows`), else a portable one as on Linux.
//! - Linux and Windows: portable installs CraftCrew unpacked into
//!   `~/.craftcrew/apps/<app>/<version>/`, with `craftcrew-install.json` beside the app and
//!   `~/.craftcrew/apps/<app>/current` (a text file, not a link) naming the version in use
//!   (`docs/APPS.md` › Portable installs). macOS uses them too when it has no bundle.

use std::path::{Path, PathBuf};

use craftcrew_proto::CraftApp;
use craftcrew_proto::ipc::{Os, Platform};
use serde_json::Value;

use crate::catalog::entry;

/// In `<apps_dir>/<app>/`: the version in use, one line.
pub const CURRENT_FILE: &str = "current";
/// In `<apps_dir>/<app>/<version>/`: what CraftCrew installed there.
pub const MANIFEST_FILE: &str = "craftcrew-install.json";

/// How an app is installed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallKind {
    /// A macOS `.app` bundle.
    AppBundle,
    /// A portable package unpacked by CraftCrew (or a configured executable).
    Portable,
    /// Windows: installed by the app's official installer (MSI), in `Program Files\<App>\`.
    WindowsInstaller,
}

/// An installed app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installed {
    pub app: CraftApp,
    pub kind: InstallKind,
    /// Where it is installed: the `.app` bundle, the root of a portable install
    /// (`~/.craftcrew/apps/<app>/<version>`, the folder holding `bin/` on Linux), or the folder the
    /// Windows installer put the app in.
    pub bundle: PathBuf,
    /// `Contents/MacOS/<CFBundleExecutable>`; portable: `bin/<app>`, on Windows `<app>.exe`.
    pub executable: PathBuf,
    /// `CFBundleShortVersionString`; portable: `version` of `craftcrew-install.json`; Windows
    /// installer: what `<app>-cli.exe --version` says.
    pub version: Option<String>,
    /// `CFBundleIdentifier`; `None` for a portable install.
    pub bundle_id: Option<String>,
    /// `source` of `craftcrew-install.json`: built from source (`git`) or an official package.
    pub source: craftcrew_proto::AppSource,
    /// Built from source: `commit` of `craftcrew-install.json`.
    pub commit: Option<String>,
    /// What is wrong with the installation, for people.
    pub problem: Option<String>,
}

/// Where `app` was looked for and what was found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Found {
    Installed(Installed),
    Missing {
        /// Set when the configured path holds no bundle.
        problem: Option<String>,
    },
}

/// Where to look for apps on a platform.
#[derive(Debug, Clone, Copy)]
pub struct Places<'a> {
    pub platform: Platform,
    /// macOS: the folders with `<App>.app` (`app_dirs`).
    pub app_dirs: &'a [PathBuf],
    /// `~/.craftcrew/apps`.
    pub apps_dir: &'a Path,
    /// Windows' `reg.exe` (the official installs).
    pub reg: &'a Path,
}

/// Look for `app` on `places.platform`, at `path` when one is configured (`apps.<app>.path`):
/// - macOS: the bundle (as [`find`]); without one, a portable install in `apps_dir`;
/// - Linux, Windows: `path` may be the executable or the folder holding `bin/` (or `<app>.exe`);
///   else, on Windows, the official install ([`crate::windows::official_exe`]); else the portable
///   install in `apps_dir` ([`find_portable`]).
pub fn locate(app: CraftApp, places: Places<'_>, path: Option<&Path>) -> Found {
    let os = places.platform.os;
    if os == Os::MacOs {
        return match find(app, places.app_dirs, path) {
            Found::Missing { problem: None } if path.is_none() => find_portable(app, places.apps_dir, os),
            found => found,
        };
    }
    let Some(path) = path else {
        if os == Os::Windows
            && let Some(exe) = crate::windows::official_exe(places.reg, app)
        {
            return Found::Installed(read_official(app, &exe));
        }
        return find_portable(app, places.apps_dir, os);
    };
    let root = if path.is_file() {
        // `<root>/bin/<app>` or `<root>/<app>.exe`.
        let parent = path.parent().unwrap_or(path);
        if parent.file_name().is_some_and(|n| n == "bin") { parent.parent().unwrap_or(parent) } else { parent }
    } else if path.is_dir() {
        path
    } else {
        return Found::Missing { problem: Some(format!("apps.{app}.path points to {}, but there is nothing there", path.display())) };
    };
    // Configured by the user: a manifest is optional (without one the version is unknown).
    let executable = if path.is_file() { path.to_owned() } else { portable_executable(app, root, os) };
    Found::Installed(read_portable_with(app, root, executable, false))
}

/// The executable of a portable install at `root`: `bin/<app>`, on Windows `<app>.exe`.
pub fn portable_executable(app: CraftApp, root: &Path, os: Os) -> PathBuf {
    match os {
        Os::Windows => root.join(format!("{app}.exe")),
        Os::MacOs | Os::Linux => root.join("bin").join(app.as_str()),
    }
}

/// The install the official Windows installer made, its `<app>.exe` at `exe`: the version from
/// `<app>-cli.exe` beside it.
pub fn read_official(app: CraftApp, exe: &Path) -> Installed {
    let folder = exe.parent().unwrap_or(exe).to_path_buf();
    let cli = portable_cli(app, &folder, Os::Windows);
    let version = crate::windows::cli_version(&cli);
    let problem = version.is_none().then(|| format!("the version is unknown: {} does not say it (`--version`)", cli.display()));
    Installed {
        app,
        kind: InstallKind::WindowsInstaller,
        bundle: folder,
        executable: exe.to_owned(),
        version,
        bundle_id: None,
        source: craftcrew_proto::AppSource::Release,
        commit: None,
        problem,
    }
}

/// The `<app>-cli` of a portable install at `root`, which comes in the same package.
pub fn portable_cli(app: CraftApp, root: &Path, os: Os) -> PathBuf {
    let cli = entry(app).cli;
    match os {
        Os::Windows => root.join(format!("{cli}.exe")),
        Os::MacOs | Os::Linux => root.join("bin").join(cli),
    }
}

/// The portable install of `app` in `apps_dir`: the version `<apps_dir>/<app>/current` names,
/// else the newest version folder.
pub fn find_portable(app: CraftApp, apps_dir: &Path, os: Os) -> Found {
    let dir = apps_dir.join(app.as_str());
    let named = std::fs::read_to_string(dir.join(CURRENT_FILE)).ok().map(|v| v.trim().to_owned()).filter(|v| !v.is_empty());
    let version = match named {
        Some(v) if dir.join(&v).is_dir() => v,
        _ => {
            let newest = std::fs::read_dir(&dir).ok().and_then(|entries| {
                entries
                    .filter_map(Result::ok)
                    .filter(|e| e.path().is_dir())
                    .filter_map(|e| e.file_name().to_str().map(str::to_owned))
                    .filter(|v| looks_like_version(v))
                    .max_by(|a, b| version_key(a).cmp(&version_key(b)))
            });
            match newest {
                Some(v) => v,
                None => return Found::Missing { problem: None },
            }
        }
    };
    Found::Installed(read_portable(app, &dir.join(version), os))
}

/// Read a portable install at `root`: its `craftcrew-install.json` and its executable.
pub fn read_portable(app: CraftApp, root: &Path, os: Os) -> Installed {
    read_portable_with(app, root, portable_executable(app, root, os), true)
}

fn read_portable_with(app: CraftApp, root: &Path, executable: PathBuf, manifest_required: bool) -> Installed {
    let mut problems = Vec::new();
    let manifest_path = root.join(MANIFEST_FILE);
    let manifest = match std::fs::read_to_string(&manifest_path) {
        Ok(text) => match serde_json::from_str::<Value>(&text) {
            Ok(v) if v.is_object() => Some(v),
            Ok(_) => {
                problems.push(format!("{} is not a JSON object", manifest_path.display()));
                None
            }
            Err(e) => {
                problems.push(format!("cannot read {}: {e}", manifest_path.display()));
                None
            }
        },
        Err(_) => {
            if manifest_required {
                problems.push(format!("no {MANIFEST_FILE} in {}", root.display()));
            }
            None
        }
    };
    let get = |key: &str| manifest.as_ref().and_then(|m| m.get(key)).and_then(Value::as_str).map(str::to_owned);
    let version = get("version");
    if manifest.is_some() {
        match get("app") {
            Some(a) if a == app.as_str() => {}
            Some(a) => problems.push(format!("{} is for {a}, not {app}", manifest_path.display())),
            None => problems.push(format!("{} has no app", manifest_path.display())),
        }
        if version.is_none() {
            problems.push(format!("{} has no version", manifest_path.display()));
        }
    }
    match std::fs::metadata(&executable) {
        Ok(m) if m.is_file() && is_executable(&m, &executable) => {}
        Ok(_) => problems.push(format!("{} is not an executable file", executable.display())),
        Err(_) => problems.push(format!("no executable file {}", executable.display())),
    }
    let source = if get("source").as_deref() == Some("git") { craftcrew_proto::AppSource::Git } else { craftcrew_proto::AppSource::Release };
    Installed {
        app,
        kind: InstallKind::Portable,
        bundle: root.to_owned(),
        executable,
        version,
        bundle_id: None,
        source,
        commit: get("commit"),
        problem: (!problems.is_empty()).then(|| problems.join("; ")),
    }
}

#[cfg(unix)]
fn is_executable(m: &std::fs::Metadata, _: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    m.permissions().mode() & 0o111 != 0
}

/// Windows has no execute bit: an `.exe` is a program.
#[cfg(not(unix))]
fn is_executable(_: &std::fs::Metadata, path: &Path) -> bool {
    path.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe"))
}

/// Look for `app`: at `path` when one is configured, else as `<dir>/<App>.app` in `dirs`, the
/// first folder first.
pub fn find(app: CraftApp, dirs: &[PathBuf], path: Option<&Path>) -> Found {
    if let Some(path) = path {
        return if path.is_dir() {
            Found::Installed(read_bundle(app, path))
        } else {
            Found::Missing { problem: Some(format!("apps.{app}.path points to {}, but there is no bundle there", path.display())) }
        };
    }
    let bundle = entry(app).bundle;
    match dirs.iter().map(|d| d.join(bundle)).find(|b| b.is_dir()) {
        Some(b) => Found::Installed(read_bundle(app, &b)),
        None => Found::Missing { problem: None },
    }
}

/// Read a bundle's `Info.plist` and check that it is the app it should be.
pub fn read_bundle(app: CraftApp, bundle: &Path) -> Installed {
    let expected = entry(app);
    let mut problems = Vec::new();
    let plist_path = bundle.join("Contents").join("Info.plist");
    let info = match plist::Value::from_file(&plist_path) {
        Ok(plist::Value::Dictionary(d)) => Some(d),
        Ok(_) => {
            problems.push(format!("{} is not a dictionary", plist_path.display()));
            None
        }
        Err(e) => {
            problems.push(format!("cannot read {}: {e}", plist_path.display()));
            None
        }
    };
    let get = |key: &str| info.as_ref().and_then(|d| d.get(key)).and_then(plist::Value::as_string).map(str::to_owned);
    let version = get("CFBundleShortVersionString");
    let bundle_id = get("CFBundleIdentifier");
    let executable_name = get("CFBundleExecutable").unwrap_or_else(|| expected.executable.to_owned());
    if info.is_some() && version.is_none() {
        problems.push("Info.plist has no CFBundleShortVersionString".to_owned());
    }
    if let Some(id) = &bundle_id
        && id != expected.bundle_id
        && !crate::catalog::former_bundle_ids(expected.app).contains(&id.as_str())
    {
        problems.push(format!("the bundle id is {id}, but {} is expected", expected.bundle_id));
    }
    let executable = bundle.join("Contents").join("MacOS").join(&executable_name);
    match std::fs::metadata(&executable) {
        Ok(m) if m.is_file() && is_executable(&m, &executable) => {}
        Ok(_) => problems.push(format!("{} is not an executable file", executable.display())),
        Err(_) => problems.push(format!("no executable file {}", executable.display())),
    }
    Installed {
        app,
        kind: InstallKind::AppBundle,
        bundle: bundle.to_owned(),
        executable,
        version,
        bundle_id,
        source: craftcrew_proto::AppSource::Release,
        commit: None,
        problem: (!problems.is_empty()).then(|| problems.join("; ")),
    }
}

/// The `<app>-cli` CraftCrew installed: `<bin_dir>/<app>/<version>/<app>-cli`, the one
/// `<bin_dir>/<app>/current` points to, else the newest.
pub fn installed_cli(app: CraftApp, bin_dir: &Path) -> Option<(String, PathBuf)> {
    let cli = entry(app).cli;
    let dir = bin_dir.join(app.as_str());
    if let Ok(target) = std::fs::read_link(dir.join("current"))
        && let Some(version) = target.file_name().and_then(|v| v.to_str())
        && dir.join(version).join(cli).is_file()
    {
        return Some((version.to_owned(), dir.join(version).join(cli)));
    }
    std::fs::read_dir(&dir)
        .ok()?
        .filter_map(Result::ok)
        .filter_map(|e| {
            let version = e.file_name().to_str()?.to_owned();
            let path = e.path().join(cli);
            (looks_like_version(&version) && path.is_file()).then_some((version, path))
        })
        .max_by(|a, b| version_key(&a.0).cmp(&version_key(&b.0)))
}

/// The version of a configured `<app>-cli`, when its folder is named after one
/// (`…/<version>/<app>-cli`).
pub fn cli_version_from_path(path: &Path) -> Option<String> {
    let dir = path.parent()?.file_name()?.to_str()?;
    looks_like_version(dir).then(|| dir.to_owned())
}

fn looks_like_version(s: &str) -> bool {
    s.chars().next().is_some_and(|c| c.is_ascii_digit()) && s.contains('.')
}

/// Sort key for versions such as `0.10.0` or `1.2.0-rc.1`: numbers compare as numbers.
fn version_key(v: &str) -> Vec<(u64, String)> {
    v.split(['.', '-'])
        .map(|part| match part.parse::<u64>() {
            Ok(n) => (n, String::new()),
            Err(_) => (0, part.to_owned()),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_sort_numerically() {
        let mut v = vec!["0.10.0", "0.9.0", "0.9.10", "0.9.2"];
        v.sort_by_key(|s| version_key(s));
        assert_eq!(v, ["0.9.0", "0.9.2", "0.9.10", "0.10.0"]);
    }

    #[test]
    fn cli_versions() {
        assert_eq!(cli_version_from_path(Path::new("/x/bin/photocraft/0.7.0/photocraft-cli")).as_deref(), Some("0.7.0"));
        assert_eq!(cli_version_from_path(Path::new("/usr/local/bin/photocraft-cli")), None);

        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(installed_cli(CraftApp::VectorCraft, tmp.path()), None);
        for v in ["0.9.0", "0.10.0", "0.8.5"] {
            let dir = tmp.path().join("vectorcraft").join(v);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("vectorcraft-cli"), "").unwrap();
        }
        // A version folder without the binary does not count.
        std::fs::create_dir_all(tmp.path().join("vectorcraft/0.11.0")).unwrap();
        let (version, path) = installed_cli(CraftApp::VectorCraft, tmp.path()).unwrap();
        assert_eq!(version, "0.10.0");
        assert!(path.ends_with("vectorcraft/0.10.0/vectorcraft-cli"));
        // `current` wins (`craftcrew install-cli`, `craftcrew rollback`).
        std::os::unix::fs::symlink("0.9.0", tmp.path().join("vectorcraft/current")).unwrap();
        let (version, path) = installed_cli(CraftApp::VectorCraft, tmp.path()).unwrap();
        assert_eq!(version, "0.9.0");
        assert!(path.ends_with("vectorcraft/0.9.0/vectorcraft-cli"));
    }

    #[test]
    fn broken_bundles_are_reported() {
        let tmp = tempfile::tempdir().unwrap();
        let bundle = tmp.path().join("LightCraft.app");
        std::fs::create_dir_all(bundle.join("Contents/MacOS")).unwrap();
        let i = read_bundle(CraftApp::LightCraft, &bundle);
        assert_eq!(i.version, None);
        let problem = i.problem.unwrap();
        assert!(problem.contains("cannot read") && problem.contains("no executable file"), "{problem}");

        std::fs::write(
            bundle.join("Contents/Info.plist"),
            r#"<?xml version="1.0" encoding="UTF-8"?><plist version="1.0"><dict>
            <key>CFBundleIdentifier</key><string>com.example.other</string>
            <key>CFBundleExecutable</key><string>LightCraft</string>
            <key>CFBundleShortVersionString</key><string>1.0</string></dict></plist>"#,
        )
        .unwrap();
        std::fs::write(bundle.join("Contents/MacOS/LightCraft"), "").unwrap();
        let i = read_bundle(CraftApp::LightCraft, &bundle);
        assert_eq!(i.version.as_deref(), Some("1.0"));
        let problem = i.problem.unwrap();
        assert!(problem.contains("the bundle id is com.example.other, but ai.storyteller.lightcraft is expected"), "{problem}");
        assert!(problem.contains("is not an executable file"), "{problem}");
    }

    const LINUX: Platform = Platform { os: Os::Linux, arch: craftcrew_proto::ipc::Arch::X86_64 };

    /// `<apps>/<app>/<version>/` with `bin/<app>` (executable) and, unless `manifest` is `None`,
    /// `craftcrew-install.json` with that text.
    fn portable(apps: &Path, app: CraftApp, version: &str, manifest: Option<&str>) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let root = apps.join(app.as_str()).join(version);
        std::fs::create_dir_all(root.join("bin")).unwrap();
        let exe = root.join("bin").join(app.as_str());
        std::fs::write(&exe, "").unwrap();
        std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).unwrap();
        if let Some(text) = manifest {
            std::fs::write(root.join(MANIFEST_FILE), text).unwrap();
        }
        root
    }

    fn manifest(app: &str, version: &str) -> String {
        format!(r#"{{"app": "{app}", "version": "{version}", "source": "release", "asset": "x.tar.gz", "sha256": "00", "installed_at": 1}}"#)
    }

    #[test]
    fn portable_installs_by_current_and_by_newest() {
        let tmp = tempfile::tempdir().unwrap();
        let apps = tmp.path().join("apps");
        let app = CraftApp::VectorCraft;
        assert_eq!(find_portable(app, &apps, Os::Linux), Found::Missing { problem: None });
        for v in ["0.9.0", "0.10.0", "0.8.5"] {
            portable(&apps, app, v, Some(&manifest("vectorcraft", v)));
        }
        // Not a version: ignored.
        std::fs::create_dir_all(apps.join("vectorcraft/.staging-1.0.0")).unwrap();
        let Found::Installed(i) = find_portable(app, &apps, Os::Linux) else { panic!() };
        assert_eq!((i.kind, i.version.as_deref(), i.bundle_id.as_deref(), i.problem.as_deref()), (InstallKind::Portable, Some("0.10.0"), None, None));
        assert_eq!(i.bundle, apps.join("vectorcraft/0.10.0"));
        assert_eq!(i.executable, apps.join("vectorcraft/0.10.0/bin/vectorcraft"));

        // `current` wins.
        std::fs::write(apps.join("vectorcraft").join(CURRENT_FILE), "0.9.0\n").unwrap();
        let Found::Installed(i) = find_portable(app, &apps, Os::Linux) else { panic!() };
        assert_eq!((i.version.as_deref(), i.executable.clone()), (Some("0.9.0"), apps.join("vectorcraft/0.9.0/bin/vectorcraft")));
        // A `current` naming a missing folder falls back to the newest.
        std::fs::write(apps.join("vectorcraft").join(CURRENT_FILE), "2.0.0").unwrap();
        let Found::Installed(i) = find_portable(app, &apps, Os::Linux) else { panic!() };
        assert_eq!(i.version.as_deref(), Some("0.10.0"));

        // The same through `locate`, and on macOS when there is no bundle.
        let places = |platform| Places { platform, app_dirs: &[], apps_dir: &apps, reg: Path::new("no-reg") };
        let Found::Installed(i) = locate(app, places(LINUX), None) else { panic!() };
        assert_eq!(i.version.as_deref(), Some("0.10.0"));
        let mac = Platform { os: Os::MacOs, arch: craftcrew_proto::ipc::Arch::Aarch64 };
        let Found::Installed(i) = locate(app, places(mac), None) else { panic!() };
        assert_eq!(i.kind, InstallKind::Portable);

        // Windows: `<app>.exe` and `<app>-cli.exe` at the root.
        assert_eq!(portable_executable(app, Path::new("/r"), Os::Windows), Path::new("/r/vectorcraft.exe"));
        assert_eq!(portable_cli(app, Path::new("/r"), Os::Windows), Path::new("/r/vectorcraft-cli.exe"));
        assert_eq!(portable_cli(app, Path::new("/r"), Os::Linux), Path::new("/r/bin/vectorcraft-cli"));
    }

    #[test]
    fn broken_portable_installs_are_reported() {
        let tmp = tempfile::tempdir().unwrap();
        let apps = tmp.path().join("apps");
        let app = CraftApp::PhotoCraft;
        let cases = [
            (None, "no craftcrew-install.json in"),
            (Some("{not json"), "cannot read"),
            (Some("[1]"), "is not a JSON object"),
            (Some(r#"{"app": "photocraft"}"#), "has no version"),
        ];
        for (text, expected) in cases {
            let root = portable(&apps, app, "0.7.0", text);
            let Found::Installed(i) = find_portable(app, &apps, Os::Linux) else { panic!() };
            assert_eq!(i.version, None);
            let problem = i.problem.unwrap();
            assert!(problem.contains(expected), "{text:?}: {problem}");
            std::fs::remove_dir_all(root).unwrap();
        }
        let root = portable(&apps, app, "0.7.0", Some(&manifest("lightcraft", "0.7.0")));
        std::fs::remove_file(root.join("bin/photocraft")).unwrap();
        let Found::Installed(i) = find_portable(app, &apps, Os::Linux) else { panic!() };
        assert_eq!(i.version.as_deref(), Some("0.7.0"));
        let problem = i.problem.unwrap();
        assert!(problem.contains("is for lightcraft, not photocraft") && problem.contains("no executable file"), "{problem}");
    }

    #[test]
    fn a_configured_portable_path() {
        let tmp = tempfile::tempdir().unwrap();
        let apps = tmp.path().join("apps");
        let places = Places { platform: LINUX, app_dirs: &[], apps_dir: &apps, reg: Path::new("no-reg") };
        let app = CraftApp::FilmCraft;
        let root = portable(tmp.path(), app, "0.6.0", Some(&manifest("filmcraft", "0.6.0")));
        let exe = root.join("bin/filmcraft");
        // The executable, or the folder holding `bin/`.
        for path in [exe.clone(), root.clone()] {
            let Found::Installed(i) = locate(app, places, Some(&path)) else { panic!() };
            assert_eq!((i.bundle.clone(), i.executable.clone(), i.version.as_deref(), i.problem), (root.clone(), exe.clone(), Some("0.6.0"), None));
        }
        // An executable elsewhere, without a manifest: found, version unknown.
        let own = tmp.path().join("own/filmcraft-dev");
        std::fs::create_dir_all(own.parent().unwrap()).unwrap();
        std::fs::copy(&exe, &own).unwrap();
        let Found::Installed(i) = locate(app, places, Some(&own)) else { panic!() };
        assert_eq!((i.executable, i.version, i.problem), (own.clone(), None, None));
        assert_eq!(
            locate(app, places, Some(Path::new("/missing/filmcraft"))),
            Found::Missing { problem: Some("apps.filmcraft.path points to /missing/filmcraft, but there is nothing there".into()) }
        );
    }

    #[test]
    fn a_configured_path_that_is_not_there() {
        let found = find(CraftApp::FilmCraft, &[], Some(Path::new("/missing/FilmCraft.app")));
        assert_eq!(
            found,
            Found::Missing { problem: Some("apps.filmcraft.path points to /missing/FilmCraft.app, but there is no bundle there".into()) }
        );
        assert_eq!(find(CraftApp::FilmCraft, &[PathBuf::from("/missing")], None), Found::Missing { problem: None });
    }
}
