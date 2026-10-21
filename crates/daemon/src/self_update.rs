//! CraftCrew's own update: `updates.self` compares the running version with the newest release
//! (`updates.self_release_url`, GitHub `releases/latest`), read at most every
//! `updates.check_every_hours` like the apps' releases; `updates.self_apply` updates when the user
//! asks (an Update button) — never by itself.
//!
//! An update takes the release's built app for this Mac (`CraftCrew-macos-universal.zip`, else
//! `CraftCrew-macos-<arm64|x86_64>.zip`, as `cargo xtask bundle --dist` names them): download,
//! the SHA256 from `SHA256SUMS.txt` when the release has it, unzip (`ditto`), check its version,
//! then put it in place of the CraftCrew.app the daemon runs from (`CRAFTCREW_APP` instead, for
//! tests) — the old one is moved aside first and put back if anything fails. The window then opens
//! the new app, which stops this daemon and starts its own. A release without a built app is
//! updated from its source: `command` is the `install.sh --ref <tag>` line.

use std::path::{Path, PathBuf};
use std::sync::PoisonError;

use craftcrew_core::config::load_config;
use craftcrew_core::db::now_ms;
use craftcrew_core::paths::Dir;
use craftcrew_craft::install::{Tools, parse_sums, sha256};
use craftcrew_craft::releases::{Version, fetch};
use craftcrew_proto::ipc::{ReleaseAsset, SelfUpdate, SelfUpdateState};
use serde_json::Value;

use crate::Daemon;

/// After a failed check, how long before asking again (unless `refresh`).
const RETRY_AFTER_ERROR_MS: i64 = 15 * 60 * 1000;
/// The installer, for a release without a built app.
const INSTALL_SH: &str = "https://raw.githubusercontent.com/mmuminovic/craftcrew/{tag}/install.sh";

/// What the daemon knows of its own update.
#[derive(Debug, Default)]
pub(crate) struct State {
    check: Option<Check>,
    job: Job,
}

#[derive(Debug, Clone)]
struct Check {
    source: String,
    attempted_at: i64,
    checked_at: Option<i64>,
    latest: Option<Latest>,
    error: Option<String>,
}

/// The newest release, with what an update takes from it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Latest {
    pub tag: String,
    pub version: String,
    pub notes: Option<String>,
    pub page: Option<String>,
    /// The built app for this Mac.
    pub asset: Option<ReleaseAsset>,
    pub sums: Option<ReleaseAsset>,
}

#[derive(Debug, Clone, Default)]
struct Job {
    state: SelfUpdateState,
    progress: Option<String>,
    error: Option<String>,
    app: Option<String>,
}

/// The architecture in a built app's name: `arm64` or `x86_64`.
fn arch() -> &'static str {
    if std::env::consts::ARCH == "aarch64" { "arm64" } else { "x86_64" }
}

/// A GitHub release as [`Latest`]: `universal` before this Mac's own architecture.
pub(crate) fn parse(json: &Value, arch: &str) -> Result<Latest, String> {
    let text = |key: &str| json.get(key).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned);
    let tag = text("tag_name").ok_or("the answer has no `tag_name`; it is not a release")?;
    let version = tag.strip_prefix(['v', 'V']).unwrap_or(&tag).to_owned();
    let assets: Vec<ReleaseAsset> = json
        .get("assets")
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .filter_map(|a| {
                    Some(ReleaseAsset {
                        name: a.get("name")?.as_str()?.to_owned(),
                        url: a.get("browser_download_url")?.as_str()?.to_owned(),
                        size: a.get("size").and_then(Value::as_u64),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    let named = |name: &str| assets.iter().find(|a| a.name.eq_ignore_ascii_case(name)).cloned();
    Ok(Latest {
        asset: named("CraftCrew-macos-universal.zip").or_else(|| named(&format!("CraftCrew-macos-{arch}.zip"))),
        sums: named("SHA256SUMS.txt"),
        notes: text("body"),
        page: text("html_url"),
        tag,
        version,
    })
}

/// `latest` is newer than `current`.
pub(crate) fn newer(current: &str, latest: &str) -> bool {
    matches!((Version::parse(current), Version::parse(latest)), (Some(a), Some(b)) if a < b)
}

/// `updates.self`: the running version against the newest release, asked again when the last
/// answer is older than `updates.check_every_hours` (or with `refresh`).
pub fn status(d: &Daemon, refresh: bool) -> Result<SelfUpdate, String> {
    let config = load_config(&d.paths).map_err(|e| e.to_string())?;
    let url = config.updates.self_release_url.clone();
    let every_ms = i64::from(config.updates.check_every_hours) * 3_600_000;
    let now = now_ms();
    let due = {
        let state = d.self_update.lock().unwrap_or_else(PoisonError::into_inner);
        match &state.check {
            None => true,
            Some(c) => {
                let fresh = c.source == url && c.checked_at.is_some_and(|t| now - t < every_ms);
                let waiting = c.error.is_some() && now - c.attempted_at < RETRY_AFTER_ERROR_MS;
                refresh || !(fresh || waiting)
            }
        }
    };
    if due && !url.trim().is_empty() {
        let answer = fetch(&crate::updates::curl(), &url).map_err(|e| e.to_string()).and_then(|json| parse(&json, arch()));
        let mut state = d.self_update.lock().unwrap_or_else(PoisonError::into_inner);
        let previous = state.check.take();
        state.check = Some(match answer {
            Ok(latest) => {
                if newer(crate::VERSION, &latest.version) {
                    log::info!("CraftCrew {} is out (this is {})", latest.version, crate::VERSION);
                }
                Check { source: url, attempted_at: now, checked_at: Some(now), latest: Some(latest), error: None }
            }
            Err(e) => {
                log::warn!("CraftCrew's release check failed: {e}");
                // What was known stays, with the error.
                let latest = previous.filter(|p| p.source == url).and_then(|p| p.latest);
                Check { source: url, attempted_at: now, checked_at: None, latest, error: Some(e) }
            }
        });
    }
    Ok(snapshot(d))
}

/// What is known now, asking nothing.
fn snapshot(d: &Daemon) -> SelfUpdate {
    let state = d.self_update.lock().unwrap_or_else(PoisonError::into_inner);
    let latest = state.check.as_ref().and_then(|c| c.latest.clone());
    let job = state.job.clone();
    SelfUpdate {
        current: crate::VERSION.to_owned(),
        newer: latest.as_ref().is_some_and(|l| newer(crate::VERSION, &l.version)),
        notes: latest.as_ref().and_then(|l| l.notes.clone()),
        page: latest.as_ref().and_then(|l| l.page.clone()),
        asset: latest.as_ref().and_then(|l| l.asset.as_ref().map(|a| a.name.clone())),
        command: latest.as_ref().filter(|l| l.asset.is_none()).map(|l| source_command(&l.tag)),
        latest: latest.map(|l| l.version),
        checked_at: state.check.as_ref().and_then(|c| c.checked_at),
        check_error: state.check.as_ref().and_then(|c| c.error.clone()),
        state: job.state,
        progress: job.progress,
        error: job.error,
        app: job.app,
    }
}

/// How a release without a built app is installed: from its source.
fn source_command(tag: &str) -> String {
    format!("curl -fsSL {} | sh -s -- --ref {tag}", INSTALL_SH.replace("{tag}", tag))
}

fn set_job(d: &Daemon, job: Job) {
    d.self_update.lock().unwrap_or_else(PoisonError::into_inner).job = job;
}

fn progress(d: &Daemon, text: &str) {
    log::info!("update: {text}");
    d.self_update.lock().unwrap_or_else(PoisonError::into_inner).job.progress = Some(text.to_owned());
}

/// `updates.self_apply`: put the newest release's CraftCrew.app in place of the running one (the
/// user asked, with the Update button). Answers when it is in place (`Ready`, `app`) or failed
/// (`Failed`, `error`); `updates.self` tells how far it is meanwhile.
pub fn apply(d: &Daemon) -> Result<SelfUpdate, String> {
    if cfg!(windows) {
        return Err("updating CraftCrew itself replaces CraftCrew.app, which is for macOS: not supported on Windows".into());
    }
    {
        let mut state = d.self_update.lock().unwrap_or_else(PoisonError::into_inner);
        if state.job.state == SelfUpdateState::Updating {
            return Err("CraftCrew is already being updated".into());
        }
        state.job = Job { state: SelfUpdateState::Updating, progress: Some("Starting".into()), ..Job::default() };
    }
    match update(d) {
        Ok(app) => {
            log::info!("update: the new CraftCrew is in place: {}", app.display());
            set_job(d, Job { state: SelfUpdateState::Ready, progress: None, error: None, app: Some(app.display().to_string()) });
        }
        Err(e) => {
            log::warn!("update failed: {e}");
            set_job(d, Job { state: SelfUpdateState::Failed, progress: None, error: Some(e), app: None });
        }
    }
    Ok(snapshot(d))
}

fn update(d: &Daemon) -> Result<PathBuf, String> {
    let known = || d.self_update.lock().unwrap_or_else(PoisonError::into_inner).check.as_ref().and_then(|c| c.latest.clone());
    let latest = match known() {
        Some(l) => l,
        None => {
            status(d, true)?;
            known().ok_or("the newest release is not known (the check failed); try again later")?
        }
    };
    if !newer(crate::VERSION, &latest.version) {
        return Err(format!("CraftCrew {} is the newest version", crate::VERSION));
    }
    let Some(asset) = latest.asset.clone() else {
        return Err(format!("this release has no built app for this Mac; update from its source: {}", source_command(&latest.tag)));
    };
    let target = installed_app()?;
    let parent = target.parent().ok_or("the app has no folder")?.to_path_buf();
    let tools = Tools { curl: crate::updates::curl(), ..Tools::system() };
    let work = d.paths.dir(Dir::Cache).join("self-update");
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).map_err(|e| format!("{}: {e}", work.display()))?;

    // 1. The built app, checked.
    progress(d, &format!("Downloading {}", asset.name));
    let zip = work.join(&asset.name);
    download(&tools.curl, &asset.url, &zip)?;
    if let Some(sums) = &latest.sums {
        progress(d, "Checking its SHA256");
        let file = work.join("SHA256SUMS.txt");
        download(&tools.curl, &sums.url, &file)?;
        let text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        let expected = parse_sums(&text).remove(&asset.name).ok_or_else(|| format!("SHA256SUMS.txt does not name {}", asset.name))?;
        let actual = sha256(&zip).map_err(|e| e.to_string())?;
        if actual != expected {
            return Err(format!("{} is not what the release says (SHA256 {actual}, expected {expected}); nothing was changed", asset.name));
        }
    }
    // 2. Unzipped next to the installed app (one volume: it moves in place at once).
    progress(d, "Unpacking");
    let staged = parent.join(".CraftCrew-update");
    let _ = std::fs::remove_dir_all(&staged);
    run(&tools.ditto, &["-x", "-k", &zip.display().to_string(), &staged.display().to_string()])?;
    let new_app = staged.join("CraftCrew.app");
    let version = bundle_version(&new_app).ok_or_else(|| format!("{} holds no CraftCrew.app with a version", asset.name))?;
    if version != latest.version {
        let _ = std::fs::remove_dir_all(&staged);
        return Err(format!("{} holds CraftCrew {version}, not {}; nothing was changed", asset.name, latest.version));
    }
    // 3. In place: the old one aside, the new one in, the old one gone; back if the move fails.
    progress(d, &format!("Installing CraftCrew {version}"));
    let aside = parent.join(".CraftCrew-old.app");
    let _ = std::fs::remove_dir_all(&aside);
    std::fs::rename(&target, &aside).map_err(|e| format!("{} could not be replaced ({e}); nothing was changed", target.display()))?;
    if let Err(e) = std::fs::rename(&new_app, &target) {
        let _ = std::fs::rename(&aside, &target);
        let _ = std::fs::remove_dir_all(&staged);
        return Err(format!("the new app could not be put at {} ({e}); the old one is back", target.display()));
    }
    let _ = std::fs::remove_dir_all(&aside);
    let _ = std::fs::remove_dir_all(&staged);
    let _ = std::fs::remove_dir_all(&work);
    Ok(target)
}

/// The CraftCrew.app this daemon runs from (`…/CraftCrew.app/Contents/MacOS/craftcrew`), or
/// `CRAFTCREW_APP`.
fn installed_app() -> Result<PathBuf, String> {
    if let Some(app) = std::env::var_os("CRAFTCREW_APP").filter(|v| !v.is_empty()) {
        return Ok(PathBuf::from(app));
    }
    let exe = std::env::current_exe().map_err(|e| format!("where CraftCrew runs from is not known: {e}"))?;
    exe.ancestors().find(|p| p.extension().is_some_and(|e| e == "app")).map(Path::to_path_buf).ok_or_else(|| {
        format!(
            "this CraftCrew does not run from CraftCrew.app ({}), so it cannot replace itself; install the new one with install.sh",
            exe.display()
        )
    })
}

/// `CFBundleShortVersionString` of the app at `app`.
pub(crate) fn bundle_version(app: &Path) -> Option<String> {
    let plist = std::fs::read_to_string(app.join("Contents/Info.plist")).ok()?;
    let after = plist.split("<key>CFBundleShortVersionString</key>").nth(1)?;
    let value = after.split("<string>").nth(1)?.split("</string>").next()?.trim();
    (!value.is_empty()).then(|| value.to_owned())
}

/// `curl -fsSL -o <to> <url>`.
fn download(curl: &Path, url: &str, to: &Path) -> Result<(), String> {
    let out = craftcrew_proto::process::command(curl)
        .args(["-fsSL", "--retry", "2", "--connect-timeout", "20", "-H", "User-Agent: craftcrew", "-o"])
        .arg(to)
        .arg(url)
        .output()
        .map_err(|e| format!("cannot run {}: {e}", curl.display()))?;
    if out.status.success() { Ok(()) } else { Err(format!("download of {url} failed: {}", String::from_utf8_lossy(&out.stderr).trim())) }
}

fn run(tool: &Path, args: &[&str]) -> Result<(), String> {
    let out = craftcrew_proto::process::command(tool).args(args).output().map_err(|e| format!("cannot run {}: {e}", tool.display()))?;
    if out.status.success() { Ok(()) } else { Err(format!("{} failed: {}", tool.display(), String::from_utf8_lossy(&out.stderr).trim())) }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn release(assets: &[&str]) -> Value {
        json!({"tag_name": "v0.2.0", "html_url": "https://github.com/mmuminovic/craftcrew/releases/tag/v0.2.0", "body": "Agents per app.",
            "assets": assets.iter().map(|n| json!({"name": n, "browser_download_url": format!("https://x/{n}"), "size": 10})).collect::<Vec<_>>()})
    }

    #[test]
    fn the_built_app_for_this_mac() {
        let both = parse(&release(&["CraftCrew-macos-arm64.zip", "CraftCrew-macos-universal.zip", "SHA256SUMS.txt"]), "arm64").unwrap();
        assert_eq!((both.version.as_str(), both.asset.as_ref().map(|a| a.name.as_str())), ("0.2.0", Some("CraftCrew-macos-universal.zip")));
        assert!(both.sums.is_some());
        let own = parse(&release(&["CraftCrew-macos-x86_64.zip", "CraftCrew-macos-arm64.zip"]), "x86_64").unwrap();
        assert_eq!(own.asset.map(|a| a.name), Some("CraftCrew-macos-x86_64.zip".into()));
        let none = parse(&release(&["CraftCrew-macos-arm64.dmg"]), "arm64").unwrap();
        assert_eq!((none.asset, none.notes.as_deref()), (None, Some("Agents per app.")));
        assert!(parse(&json!({"message": "Not Found"}), "arm64").unwrap_err().contains("tag_name"));
    }

    #[test]
    fn versions_and_the_source_command() {
        assert!(newer("0.1.0", "0.2.0") && newer("0.1.0", "0.1.1") && !newer("0.2.0", "0.2.0") && !newer("0.3.0", "0.2.0"));
        assert!(!newer("0.1.0", "nightly"));
        assert_eq!(
            source_command("v0.2.0"),
            "curl -fsSL https://raw.githubusercontent.com/mmuminovic/craftcrew/v0.2.0/install.sh | sh -s -- --ref v0.2.0"
        );
    }

    #[test]
    fn the_version_of_a_bundle() {
        let dir = tempfile::tempdir().unwrap();
        let app = dir.path().join("CraftCrew.app");
        std::fs::create_dir_all(app.join("Contents")).unwrap();
        std::fs::write(app.join("Contents/Info.plist"), "<dict>\n<key>CFBundleShortVersionString</key>\n    <string>0.2.0</string>\n</dict>")
            .unwrap();
        assert_eq!(bundle_version(&app).as_deref(), Some("0.2.0"));
        assert_eq!(bundle_version(dir.path()), None);
    }
}
