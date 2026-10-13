//! Installed bundles: `<dir>/<App>.app` in the configured folders (or a configured path), read
//! from `Contents/Info.plist`. Only reads files.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use craftcrew_proto::CraftApp;

use crate::catalog::entry;

/// An installed app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installed {
    pub app: CraftApp,
    /// The `.app` bundle.
    pub bundle: PathBuf,
    /// `Contents/MacOS/<CFBundleExecutable>`.
    pub executable: PathBuf,
    /// `CFBundleShortVersionString`.
    pub version: Option<String>,
    /// `CFBundleIdentifier`.
    pub bundle_id: Option<String>,
    /// What is wrong with the bundle, for people.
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
    {
        problems.push(format!("the bundle id is {id}, but {} is expected", expected.bundle_id));
    }
    let executable = bundle.join("Contents").join("MacOS").join(&executable_name);
    match std::fs::metadata(&executable) {
        Ok(m) if m.is_file() && m.permissions().mode() & 0o111 != 0 => {}
        Ok(_) => problems.push(format!("{} is not an executable file", executable.display())),
        Err(_) => problems.push(format!("no executable file {}", executable.display())),
    }
    Installed { app, bundle: bundle.to_owned(), executable, version, bundle_id, problem: (!problems.is_empty()).then(|| problems.join("; ")) }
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
