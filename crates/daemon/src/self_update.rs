//! CraftCrew's own update: `updates.self` compares the running version with the newest release
//! (`updates.self_release_url`, GitHub `releases/latest`), read at most every
//! `updates.check_every_hours` like the apps' releases; `updates.self_apply` updates when the user
//! asks (an Update button) — never by itself.
//!
//! An update takes the release's built CraftCrew for this computer, as `cargo xtask bundle --dist`
//! names them: download, the SHA256 from the release's `SHA256SUMS.txt`, unpack, check its version
//! (and on macOS who signed it), then put it in place of the one the daemon runs from — the old one
//! is moved aside first and put back if anything fails. The window then opens the new app, which
//! stops this daemon and starts its own.
//!
//! Nothing that cannot be verified is installed: a release without `SHA256SUMS.txt`, or one whose
//! list does not name the package, is refused before anything is downloaded.
//!
//! - macOS: `CraftCrew-macos-universal.zip` (else `CraftCrew-macos-<arm64|x86_64>.zip`), unzipped
//!   with `ditto`, in place of the CraftCrew.app (`CRAFTCREW_APP` instead, for tests). When the
//!   installed app is signed with a Developer ID, the new one must pass `codesign --verify --deep
//!   --strict` and carry the same Team ID (`CRAFTCREW_CODESIGN` instead of `/usr/bin/codesign`, for
//!   tests). An installed app without a Team ID is a build of one's own: there is nobody to compare
//!   with, so only the SHA256 and the version are checked, and the log says so.
//! - Windows: `CraftCrew-windows-x64.zip`, unpacked with `tar.exe`, its `craftcrew-app.exe`,
//!   `craftcrew.exe` and `README.txt` in place of those in the folder the daemon runs from. A
//!   running program cannot be overwritten there but can be renamed: the old ones become `<name>.old`,
//!   which the next app removes; the installer's entry in Settings › Apps gets the new version.
//! - A release without a built CraftCrew for this Mac is updated from its source: `command` is the
//!   `install.sh --ref <tag>` line. Windows has no such line: the release page has the installer.
//! - Linux is updated by hand (`CraftCrew-linux-x64.tar.gz` from the release page, then its own
//!   `install.sh`): `install.sh` at the root of the repository builds the Mac app only, so no
//!   command is offered there, and `updates.self_apply` says what to do.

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
    /// The built CraftCrew for this computer.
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

/// The built CraftCrew a release has for this computer, the first of these names it has: macOS
/// `universal` before this Mac's own architecture; none for Linux (it is updated by hand, see
/// [`without_a_built_app`]).
fn wanted(arch: &str) -> Vec<String> {
    if cfg!(windows) {
        vec![WINDOWS_ZIP.into()]
    } else if cfg!(target_os = "macos") {
        vec!["CraftCrew-macos-universal.zip".into(), format!("CraftCrew-macos-{arch}.zip")]
    } else {
        Vec::new()
    }
}

/// Windows' built CraftCrew (`cargo xtask bundle --windows --dist`): `CraftCrew/` with the programs.
const WINDOWS_ZIP: &str = "CraftCrew-windows-x64.zip";
/// Linux' built CraftCrew (`cargo xtask bundle --linux --dist`): `CraftCrew/` with the programs and
/// its own `install.sh`.
const LINUX_TAR: &str = "CraftCrew-linux-x64.tar.gz";

/// The systems an update differs on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum System {
    Mac,
    Windows,
    Linux,
}

impl System {
    fn here() -> Self {
        if cfg!(windows) {
            Self::Windows
        } else if cfg!(target_os = "macos") {
            Self::Mac
        } else {
            Self::Linux
        }
    }
}

/// A release without a built CraftCrew this computer can take: the command that updates from its
/// source (macOS only: the repository's `install.sh` builds the Mac app and exits elsewhere), and
/// what `updates.self_apply` answers.
pub(crate) fn without_a_built_app(system: System, tag: &str, page: Option<&str>) -> (Option<String>, String) {
    let page = page.map_or_else(|| "the release page".to_owned(), |p| format!("the release page ({p})"));
    match system {
        System::Mac => {
            let command = source_command(tag);
            let why = format!("this release has no built app for this computer; update from its source: {command}");
            (Some(command), why)
        }
        System::Windows => (None, format!("this release has no {WINDOWS_ZIP}; download CraftCrew from {page}")),
        System::Linux => {
            (None, format!("on Linux CraftCrew is updated by hand: download {LINUX_TAR} from {page}, unpack it and run ./CraftCrew/install.sh"))
        }
    }
}
/// What the Windows update puts in place, in the zip's `CraftCrew/` and next to the running program.
const WINDOWS_FILES: [&str; 3] = ["craftcrew-app.exe", "craftcrew.exe", "README.txt"];
/// The installer's entry in Settings › Apps (`packaging/windows/installer.nsi`).
const UNINSTALL_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\CraftCrew";

/// A GitHub release as [`Latest`], with the first asset named in `wanted` (see [`wanted`]).
pub(crate) fn parse(json: &Value, wanted: &[String]) -> Result<Latest, String> {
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
        asset: wanted.iter().find_map(|name| named(name)),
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
        let answer = fetch(&crate::updates::curl(), &url).map_err(|e| e.to_string()).and_then(|json| parse(&json, &wanted(arch())));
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
        command: latest.as_ref().filter(|l| l.asset.is_none()).and_then(|l| without_a_built_app(System::here(), &l.tag, l.page.as_deref()).0),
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

/// `updates.self_apply`: put the newest release's CraftCrew in place of the running one (the user
/// asked, with the Update button). Answers when it is in place (`Ready`, `app`) or failed
/// (`Failed`, `error`); `updates.self` tells how far it is meanwhile.
pub fn apply(d: &Daemon) -> Result<SelfUpdate, String> {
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
        return Err(without_a_built_app(System::here(), &latest.tag, latest.page.as_deref()).1);
    };
    // Before anything is downloaded: what cannot be verified is not installed.
    let Some(sums) = latest.sums.clone() else {
        return Err(unverifiable(&asset.name, latest.page.as_deref()));
    };
    let tools = Tools { curl: crate::updates::curl(), ..Tools::system() };
    let work = d.paths.dir(Dir::Cache).join("self-update");
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).map_err(|e| format!("{}: {e}", work.display()))?;
    let zip = download_checked(d, &sums, &asset, &tools, &work)?;
    let placed = if cfg!(windows) { update_windows(d, &latest, &asset, &tools, &zip) } else { update_mac(d, &latest, &asset, &tools, &zip) };
    let _ = std::fs::remove_dir_all(&work);
    placed
}

/// Why a release without `SHA256SUMS.txt` is not installed.
pub(crate) fn unverifiable(asset: &str, page: Option<&str>) -> String {
    let page = page.map_or_else(|| "its release page".to_owned(), |p| format!("its release page ({p})"));
    format!(
        "this release has no SHA256SUMS.txt, so {asset} cannot be verified and was not downloaded; nothing was changed. If you trust the release, install it by hand from {page}"
    )
}

/// The release's `asset`, checked against its `SHA256SUMS.txt` (`sums`) and downloaded into `work`.
/// The list is read first: a package it does not name is not downloaded.
fn download_checked(d: &Daemon, sums: &ReleaseAsset, asset: &ReleaseAsset, tools: &Tools, work: &Path) -> Result<PathBuf, String> {
    let file = work.join("SHA256SUMS.txt");
    download(&tools.curl, &sums.url, &file)?;
    let text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    let expected = parse_sums(&text)
        .remove(&asset.name)
        .ok_or_else(|| format!("SHA256SUMS.txt does not name {}, so it cannot be verified; nothing was changed", asset.name))?;
    progress(d, &format!("Downloading {}", asset.name));
    let zip = work.join(&asset.name);
    download(&tools.curl, &asset.url, &zip)?;
    progress(d, "Checking its SHA256");
    let actual = sha256(&zip).map_err(|e| e.to_string())?;
    if actual != expected {
        return Err(format!("{} is not what the release says (SHA256 {actual}, expected {expected}); nothing was changed", asset.name));
    }
    Ok(zip)
}

/// macOS' `codesign`, or `CRAFTCREW_CODESIGN` (tests).
fn codesign() -> PathBuf {
    std::env::var_os("CRAFTCREW_CODESIGN").filter(|v| !v.is_empty()).map_or_else(|| PathBuf::from("/usr/bin/codesign"), Into::into)
}

/// The Team ID in what `codesign -dv --verbose=2` prints (`TeamIdentifier=39KMKDXSBT`). `None`
/// when there is no such line or it says `not set` (signed ad hoc, without a Developer ID).
pub(crate) fn team_id_in(output: &str) -> Option<String> {
    let team = output.lines().find_map(|l| l.trim().strip_prefix("TeamIdentifier="))?.trim();
    (!team.is_empty() && team != "not set").then(|| team.to_owned())
}

/// Who signed the app at `app`: its Team ID. `None`: it is not signed, signed ad hoc, or
/// `codesign` could not be run.
fn team_id(codesign: &Path, app: &Path) -> Option<String> {
    let out = craftcrew_proto::process::command(codesign).args(["-dv", "--verbose=2"]).arg(app).stdin(std::process::Stdio::null()).output().ok()?;
    // codesign describes on stderr.
    out.status.success().then(|| team_id_in(&format!("{}\n{}", String::from_utf8_lossy(&out.stderr), String::from_utf8_lossy(&out.stdout)))).flatten()
}

/// The app at `new_app` (from the package `asset`) may take the place of `installed`: its
/// signature verifies and it is signed by the same team. An installed app without a Team ID (a
/// build of one's own, never a release) has nobody to compare with: nothing is checked, the log
/// says so.
fn check_signature(codesign: &Path, installed: &Path, new_app: &Path, asset: &str) -> Result<(), String> {
    let Some(ours) = team_id(codesign, installed) else {
        log::warn!(
            "update: {} is not signed with a Developer ID (a build of your own), so who signed the new app is not checked",
            installed.display()
        );
        return Ok(());
    };
    let verified = craftcrew_proto::process::command(codesign)
        .args(["--verify", "--deep", "--strict"])
        .arg(new_app)
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|e| format!("cannot run {} to check the new app's signature ({e}); nothing was changed", codesign.display()))?;
    if !verified.status.success() {
        let said = String::from_utf8_lossy(&verified.stderr);
        let said = said.lines().last().unwrap_or_default().trim();
        return Err(format!("the app in {asset} is not signed as a release is (codesign: {said}); nothing was changed"));
    }
    match team_id(codesign, new_app) {
        Some(theirs) if theirs == ours => Ok(()),
        Some(theirs) => Err(format!("the app in {asset} is signed by team {theirs}, not by {ours} as this CraftCrew is; nothing was changed")),
        None => Err(format!("the app in {asset} is not signed with a Developer ID, as this CraftCrew is (team {ours}); nothing was changed")),
    }
}

/// `new_app` in place of `target`: `target` goes to `aside` first and comes back if `new_app`
/// cannot be moved in; `aside` is gone at the end.
pub(crate) fn replace_app(target: &Path, new_app: &Path, aside: &Path) -> Result<(), String> {
    let _ = std::fs::remove_dir_all(aside);
    std::fs::rename(target, aside).map_err(|e| format!("{} could not be replaced ({e}); nothing was changed", target.display()))?;
    if let Err(e) = std::fs::rename(new_app, target) {
        return match std::fs::rename(aside, target) {
            Ok(()) => Err(format!("the new app could not be put at {} ({e}); the old one is back", target.display())),
            Err(back) => Err(format!(
                "the new app could not be put at {} ({e}), and the old one could not be put back ({back}): it is at {}",
                target.display(),
                aside.display()
            )),
        };
    }
    let _ = std::fs::remove_dir_all(aside);
    Ok(())
}

/// The new CraftCrew.app from `zip` in place of the installed one.
fn update_mac(d: &Daemon, latest: &Latest, asset: &ReleaseAsset, tools: &Tools, zip: &Path) -> Result<PathBuf, String> {
    let target = installed_app()?;
    let parent = target.parent().ok_or("the app has no folder")?.to_path_buf();
    // Unzipped next to the installed app (one volume: it moves in place at once).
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
    progress(d, "Checking who signed it");
    if let Err(e) = check_signature(&codesign(), &target, &new_app, &asset.name) {
        let _ = std::fs::remove_dir_all(&staged);
        return Err(e);
    }
    // In place: the old one aside, the new one in, the old one gone; back if the move fails.
    progress(d, &format!("Installing CraftCrew {version}"));
    let placed = replace_app(&target, &new_app, &parent.join(".CraftCrew-old.app"));
    let _ = std::fs::remove_dir_all(&staged);
    placed.map(|()| target)
}

/// The new programs from `zip` in place of those in the folder this daemon runs from (`CRAFTCREW_APP`
/// instead, for tests); answers the new `craftcrew-app.exe`.
fn update_windows(d: &Daemon, latest: &Latest, asset: &ReleaseAsset, tools: &Tools, zip: &Path) -> Result<PathBuf, String> {
    let folder = match std::env::var_os("CRAFTCREW_APP").filter(|v| !v.is_empty()) {
        Some(folder) => PathBuf::from(folder),
        None => {
            let exe = std::env::current_exe().map_err(|e| format!("where CraftCrew runs from is not known: {e}"))?;
            exe.parent().ok_or("CraftCrew's program has no folder")?.to_path_buf()
        }
    };
    let app = folder.join("craftcrew-app.exe");
    if !app.is_file() {
        return Err(format!("{} is not there, so this CraftCrew cannot be replaced; install the new one from the release page", app.display()));
    }
    // Unpacked next to the programs (one volume: they move in place at once).
    progress(d, "Unpacking");
    let staged = folder.join(".CraftCrew-update");
    let _ = std::fs::remove_dir_all(&staged);
    std::fs::create_dir_all(&staged).map_err(|e| format!("{}: {e}", staged.display()))?;
    let unpacked = run(&tools.tar, &["-x", "-f", &zip.display().to_string(), "-C", &staged.display().to_string()]);
    let new = staged.join("CraftCrew");
    let version = unpacked
        .and_then(|()| cli_version(&new.join("craftcrew.exe")).ok_or_else(|| format!("{} holds no craftcrew.exe that says its version", asset.name)));
    let version = match version {
        Ok(v) if v == latest.version => v,
        Ok(v) => {
            let _ = std::fs::remove_dir_all(&staged);
            return Err(format!("{} holds CraftCrew {v}, not {}; nothing was changed", asset.name, latest.version));
        }
        Err(e) => {
            let _ = std::fs::remove_dir_all(&staged);
            return Err(e);
        }
    };
    progress(d, &format!("Installing CraftCrew {version}"));
    let swapped = swap(&folder, &new, &WINDOWS_FILES);
    let _ = std::fs::remove_dir_all(&staged);
    swapped?;
    installed_version(&folder, &version);
    Ok(app)
}

/// Each of `names` in `new` in place of the one in `folder`, which becomes `<name>.old` (a running
/// program can be renamed, not overwritten); all of them back as they were if one fails.
pub(crate) fn swap(folder: &Path, new: &Path, names: &[&str]) -> Result<(), String> {
    let mut done: Vec<(PathBuf, Option<PathBuf>)> = Vec::new();
    let undo = |done: &[(PathBuf, Option<PathBuf>)]| {
        for (target, aside) in done.iter().rev() {
            let _ = std::fs::remove_file(target);
            if let Some(aside) = aside {
                let _ = std::fs::rename(aside, target);
            }
        }
    };
    for name in names {
        let from = new.join(name);
        if !from.is_file() {
            continue;
        }
        let target = folder.join(name);
        let aside = if target.exists() {
            let mut aside = folder.join(format!("{name}.old"));
            // A `.old` still running (an update before this one, not restarted since) stays.
            if aside.exists() && std::fs::remove_file(&aside).is_err() {
                aside = folder.join(format!("{name}.{}.old", now_ms()));
            }
            if let Err(e) = std::fs::rename(&target, &aside) {
                undo(&done);
                return Err(format!("{} could not be replaced ({e}); nothing was changed", target.display()));
            }
            Some(aside)
        } else {
            None
        };
        done.push((target.clone(), aside));
        if let Err(e) = std::fs::rename(&from, &target) {
            undo(&done);
            return Err(format!("the new {name} could not be put at {} ({e}); the old CraftCrew is back", target.display()));
        }
    }
    Ok(())
}

/// The version `craftcrew --version` says (`craftcrew 0.4.1`).
fn cli_version(exe: &Path) -> Option<String> {
    let out = craftcrew_proto::process::command(exe).arg("--version").stdin(std::process::Stdio::null()).output().ok()?;
    out.status.success().then(|| version_of(&String::from_utf8_lossy(&out.stdout))).flatten()
}

/// `0.4.1` of `craftcrew 0.4.1`.
pub(crate) fn version_of(output: &str) -> Option<String> {
    let word = output.split_whitespace().nth(1)?;
    Version::parse(word).map(|_| word.to_owned())
}

/// The installer's entry in Settings › Apps says `version`, when it is the entry of `folder`.
fn installed_version(folder: &Path, version: &str) {
    let reg = std::env::var_os("SystemRoot").map_or_else(|| PathBuf::from("reg.exe"), |root| PathBuf::from(root).join("System32").join("reg.exe"));
    let Ok(out) = craftcrew_proto::process::command(&reg).args(["query", UNINSTALL_KEY, "/v", "InstallLocation"]).output() else { return };
    let text = String::from_utf8_lossy(&out.stdout);
    let location = text.lines().find_map(|l| l.split_once("REG_SZ")).map(|(_, v)| v.trim().to_owned());
    if !location.is_some_and(|l| l.eq_ignore_ascii_case(&folder.display().to_string())) {
        return;
    }
    let set =
        craftcrew_proto::process::command(&reg).args(["add", UNINSTALL_KEY, "/v", "DisplayVersion", "/t", "REG_SZ", "/d", version, "/f"]).output();
    if !set.is_ok_and(|o| o.status.success()) {
        log::warn!("update: Settings › Apps still shows the old version of CraftCrew");
    }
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
    fn the_built_app_for_this_computer() {
        let mac = |arch: &str| vec!["CraftCrew-macos-universal.zip".to_owned(), format!("CraftCrew-macos-{arch}.zip")];
        let both = parse(&release(&["CraftCrew-macos-arm64.zip", "CraftCrew-macos-universal.zip", "SHA256SUMS.txt"]), &mac("arm64")).unwrap();
        assert_eq!((both.version.as_str(), both.asset.as_ref().map(|a| a.name.as_str())), ("0.2.0", Some("CraftCrew-macos-universal.zip")));
        assert!(both.sums.is_some());
        let own = parse(&release(&["CraftCrew-macos-x86_64.zip", "CraftCrew-macos-arm64.zip"]), &mac("x86_64")).unwrap();
        assert_eq!(own.asset.map(|a| a.name), Some("CraftCrew-macos-x86_64.zip".into()));
        let none = parse(&release(&["CraftCrew-macos-arm64.dmg"]), &mac("arm64")).unwrap();
        assert_eq!((none.asset, none.notes.as_deref()), (None, Some("Agents per app.")));
        let all = ["CraftCrew-macos-universal.zip", WINDOWS_ZIP, "CraftCrew-windows-x64-setup.exe", "CraftCrew-linux-x64.tar.gz"];
        let windows = parse(&release(&all), &[WINDOWS_ZIP.to_owned()]).unwrap();
        assert_eq!(windows.asset.map(|a| a.name), Some(WINDOWS_ZIP.into()));
        assert_eq!(parse(&release(&all), &[]).unwrap().asset, None, "Linux: by hand");
        assert!(parse(&json!({"message": "Not Found"}), &mac("arm64")).unwrap_err().contains("tag_name"));
    }

    #[test]
    fn the_windows_programs_swapped_and_back() {
        let dir = tempfile::tempdir().unwrap();
        let (folder, new) = (dir.path().join("CraftCrew"), dir.path().join("new"));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::create_dir_all(&new).unwrap();
        for name in WINDOWS_FILES {
            std::fs::write(folder.join(name), "old").unwrap();
            std::fs::write(new.join(name), "new").unwrap();
        }
        // An earlier update's `.old` goes.
        std::fs::write(folder.join("craftcrew.exe.old"), "older").unwrap();
        swap(&folder, &new, &WINDOWS_FILES).unwrap();
        for name in WINDOWS_FILES {
            assert_eq!(std::fs::read_to_string(folder.join(name)).unwrap(), "new");
            assert_eq!(std::fs::read_to_string(folder.join(format!("{name}.old"))).unwrap(), "old");
        }

        // One that cannot be put in place (here: its folder is missing): all of them back.
        let again = dir.path().join("again");
        std::fs::create_dir_all(again.join("docs")).unwrap();
        std::fs::write(again.join("craftcrew-app.exe"), "newer").unwrap();
        std::fs::write(again.join("docs/README.txt"), "newer").unwrap();
        let err = swap(&folder, &again, &["craftcrew-app.exe", "docs/README.txt"]).unwrap_err();
        assert!(err.contains("README.txt") && err.contains("back"), "{err}");
        assert_eq!(std::fs::read_to_string(folder.join("craftcrew-app.exe")).unwrap(), "new");
        assert!(!folder.join("docs").exists());
    }

    #[test]
    fn versions_and_the_source_command() {
        assert!(newer("0.1.0", "0.2.0") && newer("0.1.0", "0.1.1") && !newer("0.2.0", "0.2.0") && !newer("0.3.0", "0.2.0"));
        assert!(!newer("0.1.0", "nightly"));
        assert_eq!(version_of("craftcrew 0.4.1\n").as_deref(), Some("0.4.1"));
        assert_eq!(version_of("craftcrew"), None);
        assert_eq!(
            source_command("v0.2.0"),
            "curl -fsSL https://raw.githubusercontent.com/mmuminovic/craftcrew/v0.2.0/install.sh | sh -s -- --ref v0.2.0"
        );
    }

    /// What a release without a built app for this computer offers: a command only where one works.
    #[test]
    fn without_a_built_app_each_system_says_what_to_do() {
        let page = Some("https://github.com/mmuminovic/craftcrew/releases/tag/v0.2.0");
        let (command, why) = without_a_built_app(System::Mac, "v0.2.0", page);
        assert_eq!(command.as_deref(), Some(source_command("v0.2.0").as_str()));
        assert!(why.contains("update from its source: curl -fsSL "), "{why}");

        // Linux: the repository's install.sh exits there ("the Mac app"), so it is never offered.
        let (command, why) = without_a_built_app(System::Linux, "v0.2.0", page);
        assert_eq!(command, None);
        assert_eq!(
            why,
            "on Linux CraftCrew is updated by hand: download CraftCrew-linux-x64.tar.gz from the release page \
             (https://github.com/mmuminovic/craftcrew/releases/tag/v0.2.0), unpack it and run ./CraftCrew/install.sh"
        );
        assert!(!why.contains("curl") && !why.contains("raw.githubusercontent.com"), "{why}");

        let (command, why) = without_a_built_app(System::Windows, "v0.2.0", None);
        assert_eq!((command, why.as_str()), (None, "this release has no CraftCrew-windows-x64.zip; download CraftCrew from the release page"));
        assert!(matches!(System::here(), System::Mac | System::Windows | System::Linux));
    }

    #[test]
    fn a_release_without_sums_says_why_it_is_refused() {
        let why = unverifiable("CraftCrew-macos-universal.zip", Some("https://example.com/v0.2.0"));
        assert!(why.starts_with("this release has no SHA256SUMS.txt, so CraftCrew-macos-universal.zip cannot be verified"), "{why}");
        assert!(why.contains("nothing was changed") && why.ends_with("its release page (https://example.com/v0.2.0)"), "{why}");
        assert!(unverifiable("x.zip", None).ends_with("its release page"));
    }

    #[test]
    fn the_team_that_signed_an_app() {
        // As `codesign -dv --verbose=2` prints for a release.
        let signed = "Executable=/Applications/CraftCrew.app/Contents/MacOS/craftcrew-app\nIdentifier=com.craftcrew.app\n\
                      Authority=Developer ID Application: Someone (39KMKDXSBT)\nTeamIdentifier=39KMKDXSBT\nSealed Resources version=2";
        assert_eq!(team_id_in(signed).as_deref(), Some("39KMKDXSBT"));
        // Signed ad hoc (`codesign -s -`), and not signed at all.
        assert_eq!(team_id_in("Signature=adhoc\nTeamIdentifier=not set\n"), None);
        assert_eq!(team_id_in("/x/CraftCrew.app: code object is not signed at all\n"), None);
        assert_eq!(team_id_in("TeamIdentifier=\n"), None);
    }

    #[test]
    fn a_new_app_that_cannot_be_moved_in_brings_the_old_one_back() {
        let dir = tempfile::tempdir().unwrap();
        let app = |name: &str, marker: &str| {
            let app = dir.path().join(name);
            std::fs::create_dir_all(app.join("Contents")).unwrap();
            std::fs::write(app.join("Contents/marker"), marker).unwrap();
            app
        };
        let marker = |app: &Path| std::fs::read_to_string(app.join("Contents/marker")).unwrap();
        let (target, aside) = (app("CraftCrew.app", "old"), dir.path().join(".CraftCrew-old.app"));

        // The new app is not there (the move in fails): the old one is back, nothing is left aside.
        let err = replace_app(&target, &dir.path().join("staged/CraftCrew.app"), &aside).unwrap_err();
        assert!(err.contains("the new app could not be put at") && err.ends_with("the old one is back"), "{err}");
        assert_eq!(marker(&target), "old");
        assert!(!aside.exists());

        // The installed app is not there (the move aside fails): nothing was changed.
        let new = app("new/CraftCrew.app", "new");
        let err = replace_app(&dir.path().join("Applications/CraftCrew.app"), &new, &aside).unwrap_err();
        assert!(err.contains("could not be replaced") && err.ends_with("nothing was changed"), "{err}");
        assert_eq!(marker(&new), "new");

        // And when it works: the new one in place, an older leftover aside gone with the old one.
        std::fs::create_dir_all(aside.join("Contents")).unwrap();
        replace_app(&target, &new, &aside).unwrap();
        assert_eq!(marker(&target), "new");
        assert!(!aside.exists() && !new.exists());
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
