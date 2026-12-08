//! Release fixtures: real `/releases/latest` answers from `api.github.com` (2026-10-11), trimmed
//! to the fields CraftCrew reads (`fixtures/releases/<app>.json`), served as `file://` URLs so
//! tests never reach the network. The `linux-aarch64.tar.gz` and `windows-x64-portable.zip`
//! entries were added by hand, with the real names and URLs but a size of 1. And whole fake
//! releases to install: for macOS ([`make_fake_release`]) and for Linux
//! ([`make_fake_portable_release`]).

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use craftcrew_proto::CraftApp;
use serde_json::{Value, json};

use crate::TestkitError;
use crate::spawn::fake_craft_bin;

const FIXTURES: &[(CraftApp, &str)] = &[
    (CraftApp::VectorCraft, include_str!("../fixtures/releases/vectorcraft.json")),
    (CraftApp::PhotoCraft, include_str!("../fixtures/releases/photocraft.json")),
    (CraftApp::LightCraft, include_str!("../fixtures/releases/lightcraft.json")),
    (CraftApp::DesignCraft, include_str!("../fixtures/releases/designcraft.json")),
    (CraftApp::EffectCraft, include_str!("../fixtures/releases/effectcraft.json")),
    (CraftApp::FilmCraft, include_str!("../fixtures/releases/filmcraft.json")),
    (CraftApp::FigCraft, include_str!("../fixtures/releases/figcraft.json")),
    (CraftApp::SoundCraft, include_str!("../fixtures/releases/soundcraft.json")),
    (CraftApp::DeckCraft, include_str!("../fixtures/releases/deckcraft.json")),
    (CraftApp::GridCraft, include_str!("../fixtures/releases/gridcraft.json")),
    (CraftApp::WordCraft, include_str!("../fixtures/releases/wordcraft.json")),
    (CraftApp::PdfCraft, include_str!("../fixtures/releases/pdfcraft.json")),
    (CraftApp::CADCraft, include_str!("../fixtures/releases/cadcraft.json")),
    (CraftApp::SolidCraft, include_str!("../fixtures/releases/solidcraft.json")),
    (CraftApp::TextureCraft, include_str!("../fixtures/releases/texturecraft.json")),
    (CraftApp::MaterialCraft, include_str!("../fixtures/releases/materialcraft.json")),
    (CraftApp::AniCraft, include_str!("../fixtures/releases/anicraft.json")),
];

/// The release fixture of `app`.
pub fn release_fixture(app: CraftApp) -> Value {
    FIXTURES.iter().find(|(a, _)| *a == app).and_then(|(_, text)| serde_json::from_str(text).ok()).unwrap_or(Value::Null)
}

/// Write `release(app)` to `dir/<app>.json` for every app (none for `Value::Null`) and return
/// the `updates.release_url` that reads them: `file://<dir>/{app}.json`.
pub fn write_releases(dir: &Path, release: impl Fn(CraftApp) -> Value) -> Result<String, TestkitError> {
    std::fs::create_dir_all(dir).map_err(|source| TestkitError::Io { path: dir.to_owned(), source })?;
    for app in CraftApp::ALL {
        let file = dir.join(format!("{app}.json"));
        let json = release(*app);
        let result = if json.is_null() { std::fs::remove_file(&file).or(Ok(())) } else { std::fs::write(&file, json.to_string()) };
        result.map_err(|source| TestkitError::Io { path: file, source })?;
    }
    Ok(format!("file://{}/{{app}}.json", dir.display()))
}

/// The fixture of `app` moved to `version`: tag, name and file names follow.
pub fn release_at(app: CraftApp, version: &str) -> Value {
    let fixture = release_fixture(app);
    let old = fixture.get("tag_name").and_then(Value::as_str).unwrap_or_default().trim_start_matches('v').to_owned();
    serde_json::from_str(&fixture.to_string().replace(&old, version)).unwrap_or(Value::Null)
}

/// A fake official release of `app` at `version` in `dir`, laid out like the real ones:
/// - `<app>-<v>-macos-universal.dmg`, a real disk image with `<App>.app` (a fake bundle,
///   `make_fake_app_bundle`), so installing goes through `hdiutil` and `ditto`;
/// - `<app>-cli-<v>-macos-universal.zip` (`ditto -c -k --keepParent`) with
///   `<app>-cli-<v>-macos-universal/<app>-cli`, a script answering `--version` with
///   `<app>-cli <v>` and handing `mcp` and `commands` to `fake-craft` ([`cli_script`]), and a
///   README;
/// - `SHA256SUMS.txt` for both.
///
/// Returns the GitHub answer describing it, with `file://` download URLs.
pub fn make_fake_release(dir: &Path, app: CraftApp, version: &str) -> Result<Value, TestkitError> {
    fake_release(dir, app, version, true)
}

/// [`make_fake_release`] whose `<app>-cli` answers `--version` but fails `mcp` and `commands`.
pub fn make_fake_release_with_broken_cli(dir: &Path, app: CraftApp, version: &str) -> Result<Value, TestkitError> {
    fake_release(dir, app, version, false)
}

/// The variable an app's CLI takes its profile folder from (FigCraft has none: `HOME`).
fn profile_env(app: CraftApp) -> &'static str {
    match app {
        CraftApp::MaterialCraft | CraftApp::AniCraft => "HOME",
        CraftApp::TextureCraft => "HOME",
        CraftApp::SolidCraft => "SOLIDCRAFT_SETTINGS_DIR",
        CraftApp::CADCraft => "CADCRAFT_CONFIG_DIR",
        CraftApp::PdfCraft => "HOME",
        CraftApp::WordCraft => "WORDCRAFT_PROFILE_DIR",
        CraftApp::GridCraft => "HOME",
        CraftApp::VectorCraft => "VECTORCRAFT_CONFIG_DIR",
        CraftApp::PhotoCraft => "PHOTOCRAFT_CONFIG_DIR",
        CraftApp::LightCraft => "LIGHTCRAFT_CONFIG_DIR",
        CraftApp::DesignCraft => "DESIGNCRAFT_CONFIG_DIR",
        CraftApp::EffectCraft => "EFFECTCRAFT_CONFIG_DIR",
        CraftApp::FilmCraft => "FILMCRAFT_DATA_DIR",
        CraftApp::FigCraft | CraftApp::DeckCraft => "HOME",
        CraftApp::SoundCraft => "SOUNDCRAFT_CONFIG_DIR",
    }
}

/// A fake `<app>-cli`: `--version` says `<app>-cli <version>`; `mcp …` and `commands …` (when
/// `works`) are `fake-craft` playing that CLI, and each such run appends a line to `calls.log`
/// beside the script: the arguments, `HOME` and the app's profile variable, tab-separated.
fn cli_script(app: CraftApp, version: &str, works: bool) -> Result<String, TestkitError> {
    let run = if works {
        format!(
            "printf '%s\\t%s\\t%s\\n' \"$*\" \"$HOME\" \"${{{var}:-}}\" >> \"$(dirname \"$0\")/calls.log\"; exec '{fake}' \"$@\" --app {app}",
            var = profile_env(app),
            fake = fake_craft_bin()?.display(),
        )
    } else {
        format!("echo \"{app}-cli {version}: broken for tests\" >&2; exit 3")
    };
    Ok(format!(
        "#!/bin/sh\ncase \"$1\" in\n  -V|--version) echo \"{app}-cli {version}\" ;;\n  mcp|commands) {run} ;;\n  *) echo \"{app}-cli {version}: fake CLI for tests\" >&2; exit 2 ;;\nesac\n"
    ))
}

fn fake_release(dir: &Path, app: CraftApp, version: &str, cli_works: bool) -> Result<Value, TestkitError> {
    let io = |path: &Path| {
        let path = path.to_owned();
        move |source| TestkitError::Io { path, source }
    };
    std::fs::create_dir_all(dir).map_err(io(dir))?;
    let dmg_name = format!("{app}-{version}-macos-universal.dmg");
    let zip_name = format!("{app}-cli-{version}-macos-universal.zip");
    let dmg = dir.join(&dmg_name);
    std::fs::copy(cached_dmg(app, version)?, &dmg).map_err(io(&dmg))?;

    let work = tempfile::tempdir().map_err(io(dir))?;
    let cli_dir = work.path().join(format!("{app}-cli-{version}-macos-universal"));
    std::fs::create_dir_all(&cli_dir).map_err(io(&cli_dir))?;
    let cli = cli_dir.join(format!("{app}-cli"));
    std::fs::write(&cli, cli_script(app, version, cli_works)?).map_err(io(&cli))?;
    std::fs::set_permissions(&cli, std::fs::Permissions::from_mode(0o755)).map_err(io(&cli))?;
    std::fs::write(cli_dir.join("README.md"), "fake CLI\n").map_err(io(&cli_dir))?;
    let zip = dir.join(&zip_name);
    tool("ditto", Command::new("/usr/bin/ditto").args(["-c", "-k", "--keepParent"]).arg(&cli_dir).arg(&zip))?;

    let sums = tool("shasum", Command::new("/usr/bin/shasum").args(["-a", "256", &dmg_name, &zip_name]).current_dir(dir))?;
    let sums_path = dir.join("SHA256SUMS.txt");
    std::fs::write(&sums_path, sums).map_err(io(&sums_path))?;

    let asset = |name: &str| {
        let path = dir.join(name);
        json!({"name": name, "size": std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0), "browser_download_url": format!("file://{}", path.display())})
    };
    Ok(json!({
        "tag_name": format!("v{version}"),
        "name": format!("{} v{version}", app.display_name()),
        "draft": false,
        "prerelease": false,
        "published_at": "2026-10-12T00:00:00Z",
        "html_url": format!("https://github.com/storytold/{app}/releases/tag/v{version}"),
        "assets": [asset(&dmg_name), asset(&zip_name), asset("SHA256SUMS.txt")],
    }))
}

/// A fake official release of `app` at `version` for Linux on x86_64, laid out like the real one
/// (`<app>/packaging/linux/package.sh`): `<app>-<v>-linux-x86_64.tar.gz` holding one folder
/// `<app>-<v>-linux-x86_64/` with `bin/<app>` (a link to `fake-craft`, which plays `app` at the
/// version of the `craftcrew-install.json` CraftCrew writes beside `bin/`), `bin/<app>-cli` (a
/// script answering `--version` with `<app>-cli <v>`, as [`cli_script`]) and `share/doc/<app>/README`; and
/// `SHA256SUMS.txt`. Returns the GitHub answer describing it, with `file://` download URLs.
pub fn make_fake_portable_release(dir: &Path, app: CraftApp, version: &str) -> Result<Value, TestkitError> {
    let io = |path: &Path| {
        let path = path.to_owned();
        move |source| TestkitError::Io { path, source }
    };
    std::fs::create_dir_all(dir).map_err(io(dir))?;
    let base = format!("{app}-{version}-linux-x86_64");
    let work = tempfile::tempdir().map_err(io(dir))?;
    let top = work.path().join(&base);
    let bin = top.join("bin");
    let doc = top.join("share").join("doc").join(app.as_str());
    std::fs::create_dir_all(&bin).map_err(io(&bin))?;
    std::fs::create_dir_all(&doc).map_err(io(&doc))?;
    std::os::unix::fs::symlink(fake_craft_bin()?, bin.join(app.as_str())).map_err(io(&bin))?;
    let cli = bin.join(format!("{app}-cli"));
    std::fs::write(&cli, cli_script(app, version, true)?).map_err(io(&cli))?;
    std::fs::set_permissions(&cli, std::fs::Permissions::from_mode(0o755)).map_err(io(&cli))?;
    std::fs::write(doc.join("README"), "fake package\n").map_err(io(&doc))?;
    let name = format!("{base}.tar.gz");
    let archive = dir.join(&name);
    tool("tar", Command::new("/usr/bin/tar").arg("-czf").arg(&archive).arg("-C").arg(work.path()).arg(&base))?;
    write_sums(dir, &[&name])?;
    let asset = |name: &str| {
        let path = dir.join(name);
        json!({"name": name, "size": std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0), "browser_download_url": format!("file://{}", path.display())})
    };
    Ok(json!({
        "tag_name": format!("v{version}"),
        "name": format!("{} v{version}", app.display_name()),
        "draft": false,
        "prerelease": false,
        "published_at": "2026-10-12T00:00:00Z",
        "html_url": format!("https://github.com/storytold/{app}/releases/tag/v{version}"),
        "assets": [asset(&name), asset("SHA256SUMS.txt")],
    }))
}

/// `dir/SHA256SUMS.txt` for the files `names` in `dir`, as the releases write it (`<hash>  <name>`).
pub fn write_sums(dir: &Path, names: &[&str]) -> Result<(), TestkitError> {
    use sha2::{Digest as _, Sha256};
    let mut text = String::new();
    for name in names {
        let path = dir.join(name);
        let bytes = std::fs::read(&path).map_err(|source| TestkitError::Io { path: path.clone(), source })?;
        let hash: String = Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect();
        text.push_str(&format!("{hash}  {name}\n"));
    }
    let sums = dir.join("SHA256SUMS.txt");
    std::fs::write(&sums, text).map_err(|source| TestkitError::Io { path: sums, source })
}

/// Run a tool for a fixture; its stdout.
fn tool(name: &str, cmd: &mut Command) -> Result<String, TestkitError> {
    let out = cmd.output().map_err(|e| TestkitError::Build(format!("{name}: {e}")))?;
    if !out.status.success() {
        return Err(TestkitError::Build(format!("{name}: {}", String::from_utf8_lossy(&out.stderr).trim())));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// A DMG with the fake `<App>.app` at `version`. `hdiutil create` takes seconds, so the images
/// are kept for later test runs: in the build folder, beside the `fake-craft` binary
/// (`target/<profile>/testkit-cache/dmg/`, so each checkout has its own and `cargo clean` removes
/// them), under a name made from what is in the image ([`tree_digest`] of the bundle), so a
/// change to the fake bundle never meets an image of the old one.
fn cached_dmg(app: CraftApp, version: &str) -> Result<PathBuf, TestkitError> {
    let bin = fake_craft_bin()?;
    let cache = bin.parent().unwrap_or(Path::new(".")).join("testkit-cache").join("dmg");
    std::fs::create_dir_all(&cache).map_err(|source| TestkitError::Io { path: cache.clone(), source })?;
    let stage = tempfile::tempdir().map_err(|source| TestkitError::Io { path: cache.clone(), source })?;
    crate::make_fake_app_bundle(stage.path(), app, version)?;
    let dmg = cache.join(format!("{app}-{version}-{}.dmg", tree_digest(stage.path())?));
    if dmg.is_file() {
        return Ok(dmg);
    }
    // Built aside, then renamed: other test processes, and other tests in this one, may be
    // building the same one; two `hdiutil create`s into one path make one of them fail.
    static PARTS: AtomicU64 = AtomicU64::new(0);
    let part = cache.join(format!("{}.{}-{}.part.dmg", dmg.display(), std::process::id(), PARTS.fetch_add(1, Ordering::Relaxed)));
    // Not `-quiet`: that also hides why it failed.
    tool(
        "hdiutil create",
        Command::new("/usr/bin/hdiutil")
            .args(["create", "-format", "UDRO", "-ov", "-volname", app.display_name(), "-srcfolder"])
            .arg(stage.path())
            .arg(&part),
    )?;
    std::fs::rename(&part, &dmg).map_err(|source| TestkitError::Io { path: dmg.clone(), source })?;
    Ok(dmg)
}

/// What is in `dir`, as 16 hex digits: every entry's path in it, whether it is a folder, a link
/// (and where to) or a file (its bytes and whether it can be run), in the order of the names.
fn tree_digest(dir: &Path) -> Result<String, TestkitError> {
    use sha2::{Digest as _, Sha256};
    fn walk(root: &Path, dir: &Path, hash: &mut Sha256) -> Result<(), TestkitError> {
        let io = |path: &Path| {
            let path = path.to_owned();
            move |source| TestkitError::Io { path, source }
        };
        let mut entries: Vec<PathBuf> = std::fs::read_dir(dir).map_err(io(dir))?.filter_map(|e| e.ok().map(|e| e.path())).collect();
        entries.sort();
        for path in entries {
            let meta = std::fs::symlink_metadata(&path).map_err(io(&path))?;
            hash.update(path.strip_prefix(root).unwrap_or(&path).as_os_str().as_encoded_bytes());
            hash.update([0]);
            if meta.file_type().is_symlink() {
                hash.update(b"link\0");
                hash.update(std::fs::read_link(&path).map_err(io(&path))?.as_os_str().as_encoded_bytes());
            } else if meta.is_dir() {
                hash.update(b"dir\0");
                walk(root, &path, hash)?;
            } else {
                hash.update(if meta.permissions().mode() & 0o111 == 0 { &b"file\0"[..] } else { &b"program\0"[..] });
                let bytes = std::fs::read(&path).map_err(io(&path))?;
                hash.update(bytes.len().to_le_bytes());
                hash.update(&bytes);
            }
            hash.update([0]);
        }
        Ok(())
    }
    let mut hash = Sha256::new();
    walk(dir, dir, &mut hash)?;
    Ok(hash.finalize().iter().take(8).map(|b| format!("{b:02x}")).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixtures_are_real_releases() {
        for app in CraftApp::ALL {
            let r = release_fixture(*app);
            let names: Vec<&str> = r["assets"].as_array().unwrap().iter().filter_map(|a| a["name"].as_str()).collect();
            let v = r["tag_name"].as_str().unwrap().trim_start_matches('v');
            assert!(names.contains(&format!("{app}-{v}-macos-universal.dmg").as_str()), "{app}: {names:?}");
            assert!(names.contains(&format!("{app}-cli-{v}-macos-universal.zip").as_str()), "{app}: {names:?}");
            assert!(names.contains(&"SHA256SUMS.txt"), "{app}");
        }
        let moved = release_at(CraftApp::VectorCraft, "0.10.0");
        assert_eq!(moved["tag_name"], "v0.10.0");
        assert!(moved.to_string().contains("vectorcraft-cli-0.10.0-macos-universal.zip"));
    }

    #[test]
    #[cfg_attr(not(target_os = "macos"), ignore = "macOS only: disk images are made and opened with hdiutil")]
    fn a_fake_release_to_install() {
        let tmp = tempfile::tempdir().unwrap();
        let release = make_fake_release(tmp.path(), CraftApp::LightCraft, "0.6.1").unwrap();
        assert_eq!(release["tag_name"], "v0.6.1");
        let names: Vec<&str> = release["assets"].as_array().unwrap().iter().filter_map(|a| a["name"].as_str()).collect();
        assert_eq!(names, ["lightcraft-0.6.1-macos-universal.dmg", "lightcraft-cli-0.6.1-macos-universal.zip", "SHA256SUMS.txt"]);
        let sums = std::fs::read_to_string(tmp.path().join("SHA256SUMS.txt")).unwrap();
        assert!(sums.contains("  lightcraft-0.6.1-macos-universal.dmg\n") && sums.contains("  lightcraft-cli-0.6.1-macos-universal.zip\n"), "{sums}");
        let zip = Command::new("/usr/bin/unzip").arg("-l").arg(tmp.path().join(names[1])).output().unwrap();
        assert!(String::from_utf8_lossy(&zip.stdout).contains("lightcraft-cli-0.6.1-macos-universal/lightcraft-cli"));
    }

    #[test]
    fn the_digest_of_a_folder_follows_what_is_in_it() {
        let make = |text: &str, link: &str, mode: u32| {
            let tmp = tempfile::tempdir().unwrap();
            let inner = tmp.path().join("A.app/Contents");
            std::fs::create_dir_all(&inner).unwrap();
            std::fs::write(inner.join("Info.plist"), text).unwrap();
            std::fs::set_permissions(inner.join("Info.plist"), std::fs::Permissions::from_mode(mode)).unwrap();
            std::os::unix::fs::symlink(link, inner.join("program")).unwrap();
            (tree_digest(tmp.path()).unwrap(), tmp)
        };
        let (first, _a) = make("1.0", "/x/fake-craft", 0o644);
        assert_eq!(first.len(), 16);
        // The same things in another folder: the same name.
        assert_eq!(make("1.0", "/x/fake-craft", 0o644).0, first);
        // Other bytes, another link, another mode: another image.
        for (other, _dir) in [make("1.1", "/x/fake-craft", 0o644), make("1.0", "/y/fake-craft", 0o644), make("1.0", "/x/fake-craft", 0o755)] {
            assert_ne!(other, first);
        }
    }

    #[test]
    #[cfg_attr(not(target_os = "macos"), ignore = "macOS only: disk images are made with hdiutil")]
    fn images_are_kept_in_the_build_folder() {
        let first = cached_dmg(CraftApp::LightCraft, "0.6.1").unwrap();
        let folder = fake_craft_bin().unwrap().parent().unwrap().join("testkit-cache/dmg");
        assert_eq!(first.parent(), Some(folder.as_path()));
        assert!(!first.starts_with(std::env::temp_dir()), "{}", first.display());
        // Asked again: the same file, not made again.
        let made = std::fs::metadata(&first).unwrap().modified().unwrap();
        assert_eq!(cached_dmg(CraftApp::LightCraft, "0.6.1").unwrap(), first);
        assert_eq!(std::fs::metadata(&first).unwrap().modified().unwrap(), made);
        assert_ne!(cached_dmg(CraftApp::LightCraft, "0.6.2").unwrap(), first);
    }

    #[test]
    fn written_as_file_urls() {
        let tmp = tempfile::tempdir().unwrap();
        let url = write_releases(tmp.path(), |app| if app == CraftApp::FilmCraft { Value::Null } else { release_fixture(app) }).unwrap();
        assert_eq!(url, format!("file://{}/{{app}}.json", tmp.path().display()));
        assert!(tmp.path().join("vectorcraft.json").is_file());
        assert!(!tmp.path().join("filmcraft.json").exists());
    }
}
