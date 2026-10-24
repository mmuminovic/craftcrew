//! Installing official releases (`craftcrew install|update|install-cli|rollback`), at least as safely as
//! by hand:
//!
//! - **Checked files.** Downloads go to `~/.craftcrew/cache/downloads/<app>-<version>/` and must
//!   match the release's `SHA256SUMS.txt`; a mismatch stops everything before any change.
//! - **Nothing without asking.** [`prepare`] downloads, checks and lists the steps. Only
//!   [`execute`], once the user agreed, changes anything. A running app is asked to quit the
//!   regular way (the user can save) and is never killed.
//! - **Always a way back.** The replaced `.app` moves to `~/.craftcrew/old-versions/<App>-<v>.app`
//!   (the newest `keep_old_versions` stay); a rollback puts it back. Each `<app>-cli` version
//!   keeps its folder in `~/.craftcrew/bin/<app>/`, `current` points to the one in use.
//! - **No root.** A folder CraftCrew may not write to is reported, never worked around with
//!   `sudo`. Gatekeeper's verdict (`spctl`) on a new `.app` is reported, never bypassed.
//! - **Windows:** the app's official installer (MSI) through `msiexec`, as when the user installs it
//!   from getartcraft.com: Program Files, the Start menu, Settings › Apps; Windows asks for an
//!   administrator's permission (UAC), which CraftCrew never works around. The MSI is kept in
//!   `~/.craftcrew/old-versions/<App>-<v>.msi`; a rollback removes the installed version and
//!   installs a kept one (`crate::windows`). A release without an MSI is installed as on Linux.
//! - **Linux (and Windows without an MSI):** no installer. The portable package is unpacked (`tar`) into
//!   `~/.craftcrew/apps/<app>/<version>/` with `craftcrew-install.json`; `<app>/current` names
//!   the version in use, so an update or a rollback only changes that file. The newest
//!   `keep_old_versions` other versions stay (`docs/APPS.md` › Portable installs).

use std::collections::BTreeMap;
use std::io::{ErrorKind, Read as _};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::time::{Duration, Instant};

use craftcrew_proto::ipc::{AppState, InstallDone, InstallPlan, Os, Release, ReleaseAsset, UpdateState, VerifiedFile};
use craftcrew_proto::{AppSource, CraftApp, InstallAction};
use serde_json::json;
use sha2::{Digest as _, Sha256};

use crate::catalog::entry;
use crate::discover::{CURRENT_FILE, Found, InstallKind, MANIFEST_FILE, portable_cli, portable_executable, read_bundle, read_portable};
use crate::manage::{self, ManageConfig, ManageError};
use crate::releases::{Version, curl_failure, update_state};
use crate::status_of;

/// The system tools an install runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tools {
    pub curl: PathBuf,
    pub hdiutil: PathBuf,
    pub ditto: PathBuf,
    pub spctl: PathBuf,
    /// Unpacks the portable packages: `/usr/bin/tar` (bsdtar on macOS, GNU tar on Linux), on
    /// Windows the bsdtar of `%SystemRoot%\\System32\\tar.exe`, which reads zips too.
    pub tar: PathBuf,
    /// Windows' installer: `%SystemRoot%\\System32\\msiexec.exe`.
    pub msiexec: PathBuf,
    /// Building from source (`crate::source`): `git` and `cargo` from `PATH`.
    pub git: PathBuf,
    pub cargo: PathBuf,
}

impl Tools {
    pub fn system() -> Self {
        Self {
            curl: craftcrew_proto::process::curl(),
            hdiutil: "/usr/bin/hdiutil".into(),
            ditto: "/usr/bin/ditto".into(),
            spctl: "/usr/sbin/spctl".into(),
            tar: if cfg!(windows) {
                std::env::var_os("SystemRoot").map_or_else(|| PathBuf::from("tar.exe"), |root| PathBuf::from(root).join("System32").join("tar.exe"))
            } else {
                "/usr/bin/tar".into()
            },
            msiexec: crate::windows::msiexec_tool(),
            git: "git".into(),
            cargo: "cargo".into(),
        }
    }
}

/// Where things go, and what stops and starts apps.
#[derive(Debug, Clone)]
pub struct Setup {
    /// Finding apps (`scan.bin_dir` is `~/.craftcrew/bin`), quitting and starting them.
    pub manage: ManageConfig,
    pub tools: Tools,
    /// `~/.craftcrew/cache/downloads`.
    pub downloads: PathBuf,
    /// `~/.craftcrew/old-versions`.
    pub old_versions: PathBuf,
    /// Where an app that is not installed yet goes (`install_dir`).
    pub install_dir: PathBuf,
    pub keep_old_versions: u32,
    /// `~/.craftcrew/src`: the clones apps are built from (`<app>/`).
    pub src_dir: PathBuf,
    /// `~/.craftcrew/logs/build`: `<app>-<version>.log` of each build.
    pub build_logs: PathBuf,
    /// Who hears how it goes (the desktop app, through the daemon); by default no one.
    pub report: Reporter,
}

/// What an install is doing now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Progress {
    /// For people: "Downloading …", "Checking the SHA256 …", "Copying … from the DMG".
    pub step: String,
    /// Bytes of a download so far, and its size when the release says.
    pub done: Option<u64>,
    pub total: Option<u64>,
}

/// Tells someone each step of [`prepare`] and [`execute`].
#[derive(Clone, Default)]
pub struct Reporter(Option<Arc<dyn Fn(Progress) + Send + Sync>>);

impl Reporter {
    pub fn new(f: impl Fn(Progress) + Send + Sync + 'static) -> Self {
        Self(Some(Arc::new(f)))
    }

    fn send(&self, step: &str, done: Option<u64>, total: Option<u64>) {
        if let Some(f) = &self.0 {
            f(Progress { step: step.to_owned(), done, total });
        }
    }

    pub(crate) fn step(&self, step: &str) {
        self.send(step, None, None);
    }
}

impl std::fmt::Debug for Reporter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(if self.0.is_some() { "Reporter(..)" } else { "Reporter(none)" })
    }
}

/// How often a download's progress is told.
const PROGRESS_EVERY: Duration = Duration::from_millis(250);

#[derive(Debug, thiserror::Error)]
pub enum InstallError {
    #[error("{} is already installed ({version}); `craftcrew update {app}` installs a new version", .app.display_name())]
    AlreadyInstalled { app: CraftApp, version: String },
    #[error("{name} is not installed; `craftcrew install {id}` installs it", name = .0.display_name(), id = .0)]
    NotInstalled(CraftApp),
    #[error("{} {version} is the latest official version", .app.display_name())]
    UpToDate { app: CraftApp, version: String },
    #[error(
        "the installed {} {installed} is newer than the official {latest}; for the previous saved version there is `craftcrew rollback {app}`",
        .app.display_name()
    )]
    NewerInstalled { app: CraftApp, installed: String, latest: String },
    #[error("{} {installed} and release {release} are not the same version", .app.display_name())]
    OtherRelease { app: CraftApp, installed: String, release: String },
    #[error("the installed version of {} is unknown (Info.plist)", .0.display_name())]
    UnknownVersion(CraftApp),
    #[error("release {} {version} has no {what}", .app.display_name())]
    MissingAsset { app: CraftApp, version: String, what: String },
    #[error("{name} is not in the release's SHA256SUMS.txt; nothing is installed without a check")]
    NotInSums { name: String },
    #[error("the SHA256 of {name} does not match SHA256SUMS.txt (expected {expected}, got {actual}); the file was deleted and nothing was changed")]
    Checksum { name: String, expected: String, actual: String },
    #[error("downloading {name}: {message}")]
    Download { name: String, message: String },
    #[error(
        "CraftCrew may not write to {}. Without sudo: set `install_dir` to a folder you may write to (e.g. ~/Applications) or install by hand from the DMG",
        .dir.display()
    )]
    NoPermission { dir: PathBuf },
    #[error("{} already has {}.app, but CraftCrew does not see it; add that folder to `app_dirs` or remove it", .dir.display(), .app.display_name())]
    TargetExists { app: CraftApp, dir: PathBuf },
    #[error("the DMG {} has no {bundle}", .dmg.display())]
    NotInDmg { dmg: PathBuf, bundle: String },
    #[error("{} is not {} {version}: {found}", .path.display(), .app.display_name())]
    WrongBundle { app: CraftApp, path: PathBuf, version: String, found: String },
    #[error("no previous version of {} in {}", .app.display_name(), .dir.display())]
    NoOldVersion { app: CraftApp, dir: PathBuf },
    #[error(
        "{} (pid {pid}) did not quit within {secs} s; it is probably waiting for you to decide about unsaved changes. Stopped, and nothing was changed: quit the app and try again",
        .app.display_name()
    )]
    StillRunning { app: CraftApp, pid: u32, secs: u64 },
    #[error(transparent)]
    Manage(ManageError),
    #[error("{name} has an entry outside its folder ({entry}); nothing was installed")]
    UnsafeArchive { name: String, entry: String },
    #[error("on this platform {cli} comes in {}'s package; it is installed and updated with the app", .app.display_name())]
    CliInPackage { app: CraftApp, cli: String },
    #[error("{what} failed; the end of its log ({}):\n{tail}{hint}", .log.display())]
    BuildFailed { what: String, tail: String, log: PathBuf, hint: String },
    #[error("{tool}: {message}")]
    Tool { tool: String, message: String },
    #[error("{}: {source}", .path.display())]
    Io { path: PathBuf, source: std::io::Error },
}

impl InstallError {
    /// An I/O error on `path`; one from missing rights names the folder.
    pub(crate) fn io(path: &Path, source: std::io::Error) -> Self {
        if source.kind() == ErrorKind::PermissionDenied || source.raw_os_error() == Some(1) {
            let dir = if path.is_dir() { path } else { path.parent().unwrap_or(path) };
            return Self::NoPermission { dir: dir.to_owned() };
        }
        Self::Io { path: path.to_owned(), source }
    }
}

// ---- running tools ----------------------------------------------------------------------------

/// Run `tool args`; its stdout on success, its stderr (or how it ended) otherwise.
fn run(tool: &Path, args: &[&std::ffi::OsStr]) -> Result<String, InstallError> {
    let name = tool.file_name().map_or_else(|| tool.display().to_string(), |n| n.to_string_lossy().into_owned());
    let out = craftcrew_proto::process::command(tool)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| InstallError::Tool { tool: name.clone(), message: format!("cannot run it: {e}") })?;
    if out.status.success() {
        return Ok(String::from_utf8_lossy(&out.stdout).into_owned());
    }
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_owned();
    let message = if stderr.is_empty() { format!("ended with {}", out.status) } else { stderr };
    Err(InstallError::Tool { tool: name, message })
}

fn os<S: AsRef<std::ffi::OsStr> + ?Sized>(s: &S) -> &std::ffi::OsStr {
    s.as_ref()
}

/// The SHA-256 of the file at `path`, lowercase hex (computed here, no `shasum`).
pub fn sha256(path: &Path) -> Result<String, InstallError> {
    let mut file = std::fs::File::open(path).map_err(|e| InstallError::io(path, e))?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 1 << 16];
    loop {
        let read = file.read(&mut buffer).map_err(|e| InstallError::io(path, e))?;
        let Some(chunk) = buffer.get(..read).filter(|c| !c.is_empty()) else { break };
        hasher.update(chunk);
    }
    Ok(hasher.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// `SHA256SUMS.txt`: file name → lowercase hex (`<hash>  <name>`, or `<hash> *<name>`).
pub fn parse_sums(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| {
            let (hash, name) = line.trim().split_once(char::is_whitespace)?;
            let name = name.trim_start().trim_start_matches('*');
            (hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit()) && !name.is_empty())
                .then(|| (name.to_owned(), hash.to_ascii_lowercase()))
        })
        .collect()
}

/// Download `asset` to `dir/<name>` (`curl -fL`, through a `.part` file), telling `report` how
/// much of it is there as it grows.
fn download(tools: &Tools, report: &Reporter, asset: &ReleaseAsset, dir: &Path) -> Result<PathBuf, InstallError> {
    let path = dir.join(&asset.name);
    let part = dir.join(format!("{}.part", asset.name));
    let failed = |message: String| InstallError::Download { name: asset.name.clone(), message };
    let step = format!("Downloading {}", asset.name);
    report.send(&step, Some(0), asset.size);
    let mut child = craftcrew_proto::process::command(&tools.curl)
        .args(["-fL", "--silent", "--show-error", "--retry", "2", "--connect-timeout", "20", "-H", "User-Agent: craftcrew", "-o"])
        .arg(&part)
        .arg(&asset.url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| failed(format!("cannot run curl: {e}")))?;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {
                let have = std::fs::metadata(&part).map(|m| m.len()).ok();
                report.send(&step, have, asset.size);
                std::thread::sleep(PROGRESS_EVERY);
            }
            Err(e) => return Err(failed(format!("curl: {e}"))),
        }
    };
    if !status.success() {
        let _ = std::fs::remove_file(&part);
        let mut stderr = String::new();
        if let Some(mut err) = child.stderr.take() {
            let _ = err.read_to_string(&mut stderr);
        }
        return Err(failed(curl_failure(status.code(), stderr.trim(), &asset.url)));
    }
    if let Ok(meta) = std::fs::metadata(&part) {
        report.send(&step, Some(meta.len()), asset.size.or(Some(meta.len())));
    }
    std::fs::rename(&part, &path).map_err(|e| InstallError::io(&path, e))?;
    Ok(path)
}

/// `asset` in `dir`, matching `sums`: kept if already downloaded and right, downloaded otherwise.
/// A file that does not match is deleted.
fn fetch_verified(setup: &Setup, asset: &ReleaseAsset, sums: &BTreeMap<String, String>, dir: &Path) -> Result<VerifiedFile, InstallError> {
    let tools = &setup.tools;
    let expected = sums.get(&asset.name).ok_or_else(|| InstallError::NotInSums { name: asset.name.clone() })?;
    let path = dir.join(&asset.name);
    let cached = path.is_file() && {
        setup.report.step(&format!("Checking the SHA256 of the already downloaded {}", asset.name));
        sha256(&path).is_ok_and(|h| &h == expected)
    };
    if !cached {
        download(tools, &setup.report, asset, dir)?;
        setup.report.step(&format!("Checking the SHA256 of {}", asset.name));
        let actual = sha256(&path)?;
        if &actual != expected {
            let _ = std::fs::remove_file(&path);
            return Err(InstallError::Checksum { name: asset.name.clone(), expected: expected.clone(), actual });
        }
    }
    let size = std::fs::metadata(&path).map_err(|e| InstallError::io(&path, e))?.len();
    Ok(VerifiedFile { name: asset.name.clone(), path: path.display().to_string(), sha256: expected.clone(), size })
}

// ---- the .app -----------------------------------------------------------------------------------

/// A DMG mounted read-only at a folder of ours; detached (and the folder removed) when dropped,
/// on errors too.
struct Mounted<'a> {
    tools: &'a Tools,
    point: PathBuf,
}

impl<'a> Mounted<'a> {
    fn attach(tools: &'a Tools, dmg: &Path, point: PathBuf) -> Result<Self, InstallError> {
        let _ = std::fs::remove_dir(&point);
        std::fs::create_dir_all(&point).map_err(|e| InstallError::io(&point, e))?;
        let attached = run(
            &tools.hdiutil,
            &[os("attach"), os("-nobrowse"), os("-readonly"), os("-noautoopen"), os("-quiet"), os("-mountpoint"), point.as_os_str(), dmg.as_os_str()],
        );
        if let Err(e) = attached {
            let _ = std::fs::remove_dir(&point);
            return Err(e);
        }
        Ok(Self { tools, point })
    }
}

impl Drop for Mounted<'_> {
    fn drop(&mut self) {
        let detach = |extra: &[&std::ffi::OsStr]| {
            let mut args = vec![os("detach"), os("-quiet")];
            args.extend_from_slice(extra);
            args.push(self.point.as_os_str());
            run(&self.tools.hdiutil, &args)
        };
        if let Err(e) = detach(&[]) {
            log::warn!("hdiutil detach {}: {e}; trying with -force", self.point.display());
            if let Err(e) = detach(&[os("-force")]) {
                log::warn!("hdiutil detach -force {}: {e}", self.point.display());
            }
        }
        let _ = std::fs::remove_dir(&self.point);
    }
}

/// The folder next to `target` where a new `.app` is put together before it replaces the old.
fn staging_dir(target: &Path, app: CraftApp, version: &str) -> PathBuf {
    target.parent().unwrap_or(target).join(format!(".craftcrew-{app}-{version}"))
}

/// Copy `<App>.app` out of `dmg` (`ditto`) into a staging folder next to `target` and check it
/// is `app` at `version`. Nothing is changed when it fails.
fn stage_app(setup: &Setup, app: CraftApp, dmg: &Path, target: &Path, version: &str) -> Result<PathBuf, InstallError> {
    let bundle = entry(app).bundle;
    let staging = staging_dir(target, app, version);
    if staging.exists() {
        std::fs::remove_dir_all(&staging).map_err(|e| InstallError::io(&staging, e))?;
    }
    std::fs::create_dir(&staging).map_err(|e| InstallError::io(&staging, e))?;
    let staged = staging.join(bundle);
    let copied = (|| {
        let mounted = Mounted::attach(&setup.tools, dmg, setup.downloads.join(format!(".mnt-{app}-{version}")))?;
        let source = mounted.point.join(bundle);
        if !source.is_dir() {
            return Err(InstallError::NotInDmg { dmg: dmg.to_owned(), bundle: bundle.to_owned() });
        }
        run(&setup.tools.ditto, &[source.as_os_str(), staged.as_os_str()]).map_err(|e| match e {
            InstallError::Tool { message, .. } if message.contains("Permission denied") => InstallError::NoPermission { dir: staging.clone() },
            other => other,
        })?;
        drop(mounted);
        let found = read_bundle(app, &staged);
        match (found.version.as_deref(), found.problem) {
            (Some(v), None) if v == version => Ok(()),
            (v, problem) => Err(InstallError::WrongBundle {
                app,
                path: staged.clone(),
                version: version.to_owned(),
                found: problem.unwrap_or_else(|| format!("version {}", v.unwrap_or("unknown"))),
            }),
        }
    })();
    if let Err(e) = copied {
        let _ = std::fs::remove_dir_all(&staging);
        return Err(e);
    }
    Ok(staged)
}

/// Gatekeeper's verdict on a new `.app` (`spctl -a -vv`): a warning when it does not accept it.
fn gatekeeper(tools: &Tools, app: CraftApp, path: &Path) -> Option<String> {
    let out = craftcrew_proto::process::command(&tools.spctl).args(["-a", "-vv"]).arg(path).stdin(Stdio::null()).output();
    let out = match out {
        Ok(out) if out.status.success() => return None,
        Ok(out) => String::from_utf8_lossy(&out.stderr).lines().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("; "),
        Err(e) => format!("spctl cannot be run: {e}"),
    };
    Some(format!(
        "Gatekeeper (spctl) does not accept {}: {out}. CraftCrew does not change Gatekeeper settings; check the release before opening it",
        app.display_name()
    ))
}

/// Move a folder: rename, or copy and delete across volumes.
fn move_dir(tools: &Tools, from: &Path, to: &Path) -> Result<(), InstallError> {
    match std::fs::rename(from, to) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == ErrorKind::CrossesDevices => {
            run(&tools.ditto, &[from.as_os_str(), to.as_os_str()])?;
            std::fs::remove_dir_all(from).map_err(|e| InstallError::io(from, e))
        }
        Err(e) => Err(InstallError::io(if e.kind() == ErrorKind::PermissionDenied { to } else { from }, e)),
    }
}

/// `<old_versions>/<App>-<version>.app`.
pub fn old_version_path(old_versions: &Path, app: CraftApp, version: &str) -> PathBuf {
    old_versions.join(format!("{}-{version}.app", app.display_name()))
}

/// The `.app`s of `app` kept in `old_versions`, newest version first.
pub fn old_versions(old_versions: &Path, app: CraftApp) -> Vec<(String, PathBuf)> {
    let prefix = format!("{}-", app.display_name());
    let mut found: Vec<(String, PathBuf)> = std::fs::read_dir(old_versions)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .filter_map(|e| {
                    let name = e.file_name().to_str()?.to_owned();
                    let version = name.strip_prefix(&prefix)?.strip_suffix(".app")?.to_owned();
                    e.path().is_dir().then(|| (version, e.path()))
                })
                .collect()
        })
        .unwrap_or_default();
    found.sort_by(|a, b| Version::parse(&b.0).cmp(&Version::parse(&a.0)).then_with(|| b.0.cmp(&a.0)));
    found
}

/// Put `new` at `target`; what was there moves to `old_versions` as `<App>-<old_version>.app`.
/// Returns where the old one went. If the new one cannot be put in place, the old one goes back.
fn swap_app(setup: &Setup, app: CraftApp, new: &Path, target: &Path, old_version: Option<&str>) -> Result<Option<PathBuf>, InstallError> {
    let old = match (target.exists(), old_version) {
        (true, Some(version)) => {
            std::fs::create_dir_all(&setup.old_versions).map_err(|e| InstallError::io(&setup.old_versions, e))?;
            let kept = old_version_path(&setup.old_versions, app, version);
            if kept.exists() {
                std::fs::remove_dir_all(&kept).map_err(|e| InstallError::io(&kept, e))?;
            }
            move_dir(&setup.tools, target, &kept)?;
            Some(kept)
        }
        (true, None) => return Err(InstallError::TargetExists { app, dir: target.parent().unwrap_or(target).to_owned() }),
        (false, _) => None,
    };
    if let Err(e) = move_dir(&setup.tools, new, target) {
        if let Some(kept) = &old
            && let Err(back) = move_dir(&setup.tools, kept, target)
        {
            log::error!("{} was not put back at {}: {back}", kept.display(), target.display());
        }
        return Err(e);
    }
    Ok(old)
}

/// The kept `.app`s of `app` beyond the newest `keep`.
fn beyond_keep(setup: &Setup, app: CraftApp, adding: Option<&str>) -> Vec<(String, PathBuf)> {
    let mut all = old_versions(&setup.old_versions, app);
    if let Some(v) = adding
        && !all.iter().any(|(have, _)| have == v)
    {
        all.push((v.to_owned(), old_version_path(&setup.old_versions, app, v)));
        all.sort_by(|a, b| Version::parse(&b.0).cmp(&Version::parse(&a.0)).then_with(|| b.0.cmp(&a.0)));
    }
    all.into_iter().skip(usize::try_from(setup.keep_old_versions).unwrap_or(usize::MAX)).collect()
}

// ---- the CLI ------------------------------------------------------------------------------------

/// Point `<app_bin>/current` at `version` (a relative link, swapped in atomically).
pub fn link_current(app_bin: &Path, version: &str) -> Result<(), InstallError> {
    let fresh = app_bin.join(".current-novo");
    let _ = std::fs::remove_file(&fresh);
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(version, &fresh).map_err(|e| InstallError::io(&fresh, e))?;
        let current = app_bin.join("current");
        std::fs::rename(&fresh, &current).map_err(|e| InstallError::io(&current, e))
    }
    #[cfg(windows)]
    {
        Err(InstallError::Tool { tool: "install-cli".into(), message: format!("the macOS CLI zip ({version}) is not supported on Windows") })
    }
}

/// Unpack the CLI zip (`ditto -x -k`) to `<bin>/<app>/<version>/` and make it `current`. The zip
/// holds `<app>-cli-<v>-macos-universal/<app>-cli` (and docs); its contents become the version
/// folder.
fn install_cli(setup: &Setup, app: CraftApp, zip: &Path, version: &str) -> Result<PathBuf, InstallError> {
    let cli = entry(app).cli;
    setup.report.step(&format!("Setting up {cli} {version}"));
    let app_bin = setup.manage.scan.bin_dir.join(app.as_str());
    std::fs::create_dir_all(&app_bin).map_err(|e| InstallError::io(&app_bin, e))?;
    let unpack = app_bin.join(format!(".unpacking-{version}"));
    if unpack.exists() {
        std::fs::remove_dir_all(&unpack).map_err(|e| InstallError::io(&unpack, e))?;
    }
    let result = (|| {
        run(&setup.tools.ditto, &[os("-x"), os("-k"), zip.as_os_str(), unpack.as_os_str()])?;
        let root = if unpack.join(cli).is_file() {
            unpack.clone()
        } else {
            std::fs::read_dir(&unpack)
                .map_err(|e| InstallError::io(&unpack, e))?
                .filter_map(Result::ok)
                .map(|e| e.path())
                .find(|p| p.join(cli).is_file())
                .ok_or_else(|| InstallError::MissingAsset { app, version: version.to_owned(), what: format!("{cli} in {}", zip.display()) })?
        };
        let dest = app_bin.join(version);
        if dest.exists() {
            std::fs::remove_dir_all(&dest).map_err(|e| InstallError::io(&dest, e))?;
        }
        std::fs::rename(&root, &dest).map_err(|e| InstallError::io(&dest, e))?;
        link_current(&app_bin, version)?;
        Ok(dest.join(cli))
    })();
    let _ = std::fs::remove_dir_all(&unpack);
    result
}

/// What `<cli> --version` says (first line), if it answers within 10 s.
pub fn cli_reports(path: &Path) -> Option<String> {
    let mut child =
        craftcrew_proto::process::command(path).arg("--version").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(20)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
    let out = child.wait_with_output().ok()?;
    String::from_utf8_lossy(&out.stdout).lines().next().map(str::trim).filter(|l| !l.is_empty()).map(str::to_owned)
}

// ---- portable packages (Linux, Windows) ---------------------------------------------------------

/// The versions unpacked in `<apps_dir>/<app>/`, newest first (not `.staging-…`).
pub fn portable_versions(apps_dir: &Path, app: CraftApp) -> Vec<(String, PathBuf)> {
    let mut found: Vec<(String, PathBuf)> = std::fs::read_dir(apps_dir.join(app.as_str()))
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .filter(|e| e.path().is_dir())
                .filter_map(|e| {
                    let name = e.file_name().to_str()?.to_owned();
                    name.starts_with(|c: char| c.is_ascii_digit()).then(|| (name, e.path()))
                })
                .collect()
        })
        .unwrap_or_default();
    found.sort_by(|a, b| Version::parse(&b.0).cmp(&Version::parse(&a.0)).then_with(|| b.0.cmp(&a.0)));
    found
}

/// The versions kept besides the installed one, newest first, wherever this platform keeps them:
/// `old_versions` on macOS, the portable install's folder elsewhere.
pub fn kept_versions(scan: &crate::ScanConfig, old_versions_dir: &Path, app: CraftApp) -> Vec<(String, PathBuf)> {
    match scan.platform().os {
        // An app built from source keeps its versions as folders, on a Mac too.
        Os::MacOs if scan.settings(app).source != AppSource::Git => old_versions(old_versions_dir, app),
        Os::Windows if official(scan, app) => kept_msis(old_versions_dir, app),
        Os::MacOs | Os::Linux | Os::Windows => portable_versions(&scan.apps_dir, app),
    }
}

/// The unpacked versions beyond the newest `keep` besides `current`; `current` is never among them.
pub(crate) fn portable_beyond_keep(setup: &Setup, app: CraftApp, current: &str) -> Vec<(String, PathBuf)> {
    portable_versions(&setup.manage.scan.apps_dir, app)
        .into_iter()
        .filter(|(v, _)| v != current)
        .skip(usize::try_from(setup.keep_old_versions).unwrap_or(usize::MAX))
        .collect()
}

/// Check the names `tar -tf` lists: none may be absolute or climb out with `..`. Returns whether
/// they all sit in one folder (`<app>-<v>-linux-<arch>/…`), which is then stripped.
fn check_entries(name: &str, listing: &str) -> Result<bool, InstallError> {
    let entries: Vec<String> = listing.lines().map(|l| l.trim_end_matches(['\r', '\n']).replace('\\', "/")).filter(|l| !l.is_empty()).collect();
    for entry in &entries {
        let drive = entry.as_bytes().get(1) == Some(&b':');
        if entry.starts_with('/') || drive || entry.split('/').any(|part| part == "..") {
            return Err(InstallError::UnsafeArchive { name: name.to_owned(), entry: entry.clone() });
        }
    }
    let first = |e: &str| e.trim_start_matches("./").split('/').next().unwrap_or_default().to_owned();
    let tops: std::collections::BTreeSet<String> = entries.iter().map(|e| first(e)).filter(|t| !t.is_empty()).collect();
    let nested = entries.iter().any(|e| e.trim_start_matches("./").trim_end_matches('/').contains('/'));
    Ok(tops.len() == 1 && nested)
}

/// `<apps_dir>/<app>/`.
pub(crate) fn portable_dir(setup: &Setup, app: CraftApp) -> PathBuf {
    setup.manage.scan.apps_dir.join(app.as_str())
}

/// Unpack `archive` into `<app>/.staging-<version>` and check it holds the app; nothing else is
/// touched, and the staging folder is removed when it fails.
fn unpack_portable(setup: &Setup, app: CraftApp, archive: &Path, version: &str, os_: Os) -> Result<PathBuf, InstallError> {
    let dir = portable_dir(setup, app);
    std::fs::create_dir_all(&dir).map_err(|e| InstallError::io(&dir, e))?;
    let staging = dir.join(format!(".staging-{version}"));
    if staging.exists() {
        std::fs::remove_dir_all(&staging).map_err(|e| InstallError::io(&staging, e))?;
    }
    std::fs::create_dir(&staging).map_err(|e| InstallError::io(&staging, e))?;
    let name = archive.file_name().map_or_else(|| archive.display().to_string(), |n| n.to_string_lossy().into_owned());
    let unpacked = (|| {
        let listing = run(&setup.tools.tar, &[os("-tf"), archive.as_os_str()])?;
        let strip = check_entries(&name, &listing)?;
        let mut args = vec![os("-xf"), archive.as_os_str(), os("-C"), staging.as_os_str()];
        if strip {
            args.extend([os("--strip-components"), os("1")]);
        }
        run(&setup.tools.tar, &args)?;
        let exe = portable_executable(app, &staging, os_);
        if !exe.is_file() {
            let inside = exe.strip_prefix(&staging).unwrap_or(&exe).display().to_string();
            return Err(InstallError::MissingAsset { app, version: version.to_owned(), what: format!("{inside} in {name}") });
        }
        Ok(())
    })();
    if let Err(e) = unpacked {
        let _ = std::fs::remove_dir_all(&staging);
        return Err(e);
    }
    Ok(staging)
}

/// Write `<app>/current` (a new file renamed over the old one).
pub fn set_current(dir: &Path, version: &str) -> Result<(), InstallError> {
    let fresh = dir.join(".current-new");
    std::fs::write(&fresh, format!("{version}\n")).map_err(|e| InstallError::io(&fresh, e))?;
    let current = dir.join(CURRENT_FILE);
    std::fs::rename(&fresh, &current).map_err(|e| InstallError::io(&current, e))
}

pub(crate) fn unix_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

/// The plan on Linux and Windows (see [`prepare`]).
fn prepare_portable(setup: &Setup, app: CraftApp, action: InstallAction, release: Option<&Release>) -> Result<InstallPlan, InstallError> {
    let name = app.display_name();
    let now = current(setup, app);
    let installed = now.version.clone();
    let dir = portable_dir(setup, app);
    let mut steps = Vec::new();
    let warnings = Vec::new();
    let closing = |steps: &mut Vec<String>| {
        if let Some(pid) = now.pid {
            steps.push(format!(
                "I will quit {name} the regular way (pid {pid}); you can save your changes. If it stays open, everything stops without changes."
            ));
        }
    };
    let reopening = |steps: &mut Vec<String>| {
        if now.pid.is_some() {
            steps.push(format!("I will start {name} again with the control channel."));
        }
    };
    match action {
        InstallAction::InstallCli => return Err(InstallError::CliInPackage { app, cli: entry(app).cli.to_owned() }),
        InstallAction::Rollback => {
            // Versions are kept by their folders, a package's (`0.9.0`) or a build's (`0.9.0-src`):
            // a rollback goes from one folder to another, whatever their source.
            let from = now
                .bundle
                .as_ref()
                .and_then(|b| b.file_name())
                .map(|n| n.to_string_lossy().into_owned())
                .or_else(|| installed.clone())
                .ok_or(InstallError::NotInstalled(app))?;
            let (to, kept) = portable_versions(&setup.manage.scan.apps_dir, app)
                .into_iter()
                .find(|(v, _)| *v != from)
                .ok_or_else(|| InstallError::NoOldVersion { app, dir: dir.clone() })?;
            closing(&mut steps);
            steps.push(format!(
                "I will make {name} {to} ({}) the current version again; {from} stays in {}.",
                kept.display(),
                dir.join(&from).display()
            ));
            reopening(&mut steps);
            return Ok(InstallPlan { app, action, from_version: Some(from), to_version: to, steps, files: Vec::new(), warnings, build: None });
        }
        // A build never comes here: `plan.build` goes to `crate::source`.
        InstallAction::Install | InstallAction::Update | InstallAction::Build => {}
    }
    let release = release.ok_or_else(|| InstallError::MissingAsset { app, version: "?".into(), what: "release description".into() })?;
    let to = release.version.clone();
    check_versions(app, action, installed.as_deref(), release)?;

    let downloads = setup.downloads.join(format!("{app}-{to}"));
    std::fs::create_dir_all(&downloads).map_err(|e| InstallError::io(&downloads, e))?;
    let sums_asset = need(app, release, &release.sums, "SHA256SUMS.txt")?;
    let sums_path = download(&setup.tools, &setup.report, sums_asset, &downloads)?;
    let sums = parse_sums(&std::fs::read_to_string(&sums_path).map_err(|e| InstallError::io(&sums_path, e))?);
    let platform = setup.manage.scan.platform();
    let package = fetch_verified(setup, need(app, release, &release.portable, &format!("package for {platform}"))?, &sums, &downloads)?;

    let target = dir.join(&to);
    let current_file = dir.join(CURRENT_FILE);
    if action == InstallAction::Update {
        closing(&mut steps);
    }
    steps.push(format!("I will unpack {} into {}.", package.name, target.display()));
    steps.push(match &installed {
        Some(from) => format!(
            "{name} {to} becomes the current version ({}); {from} stays in {} for a rollback.",
            current_file.display(),
            dir.join(from).display()
        ),
        None => format!("{name} {to} becomes the current version ({}).", current_file.display()),
    });
    let pruned = portable_beyond_keep(setup, app, &to);
    if !pruned.is_empty() {
        let names: Vec<String> = pruned.iter().map(|(v, _)| format!("{name} {v}")).collect();
        steps.push(format!("I will delete older kept versions (`keep_old_versions` = {}): {}.", setup.keep_old_versions, names.join(", ")));
    }
    if action == InstallAction::Update {
        reopening(&mut steps);
    }
    Ok(InstallPlan { app, action, from_version: installed, to_version: to, steps, files: vec![package], warnings, build: None })
}

/// What [`execute`] changes on Linux and Windows.
fn change_portable(setup: &Setup, plan: &InstallPlan, done: &mut InstallDone, os_: Os) -> Result<(), InstallError> {
    let app = plan.app;
    let to = plan.to_version.as_str();
    let dir = portable_dir(setup, app);
    let target = dir.join(to);
    match plan.action {
        InstallAction::InstallCli => return Err(InstallError::CliInPackage { app, cli: entry(app).cli.to_owned() }),
        // A build never comes here: `plan.build` goes to `crate::source`.
        InstallAction::Install | InstallAction::Update | InstallAction::Build => {
            let package = plan.files.first().ok_or_else(|| InstallError::MissingAsset { app, version: to.to_owned(), what: "package".into() })?;
            setup.report.step(&format!("Unpacking {}", package.name));
            let staged = unpack_portable(setup, app, Path::new(&package.path), to, os_)?;
            let manifest = json!({
                "app": app.as_str(),
                "version": to,
                "source": "release",
                "asset": package.name,
                "sha256": package.sha256,
                "installed_at": unix_ms(),
            });
            let placed = (|| {
                let file = staged.join(MANIFEST_FILE);
                std::fs::write(&file, format!("{manifest:#}\n")).map_err(|e| InstallError::io(&file, e))?;
                if target.exists() {
                    std::fs::remove_dir_all(&target).map_err(|e| InstallError::io(&target, e))?;
                }
                std::fs::rename(&staged, &target).map_err(|e| InstallError::io(&target, e))
            })();
            if let Err(e) = placed {
                let _ = std::fs::remove_dir_all(&staged);
                return Err(e);
            }
            setup.report.step(&format!("Making {} {to} the current version", app.display_name()));
            set_current(&dir, to)?;
            for (version, path) in portable_beyond_keep(setup, app, to) {
                match std::fs::remove_dir_all(&path) {
                    Ok(()) => log::info!("{} {version}: deleted the kept version {}", app.display_name(), path.display()),
                    Err(e) => done.warnings.push(format!("{} cannot be deleted: {e}", path.display())),
                }
            }
        }
        InstallAction::Rollback => {
            setup.report.step(&format!("Rolling back to {} {to}", app.display_name()));
            let found = read_portable(app, &target, os_);
            // `to` is a folder: `<version>`, or `<version>-src` for a build from source.
            let version = to.strip_suffix("-src").unwrap_or(to);
            if found.version.as_deref() != Some(version) || found.problem.is_some() {
                return Err(InstallError::WrongBundle {
                    app,
                    path: target,
                    version: to.to_owned(),
                    found: found.problem.unwrap_or_else(|| format!("version {}", found.version.unwrap_or_default())),
                });
            }
            set_current(&dir, to)?;
        }
    }
    done.app_path = Some(target.display().to_string());
    done.old_path = plan.from_version.as_ref().map(|from| dir.join(from).display().to_string());
    let cli = portable_cli(app, &target, os_);
    if cli.is_file() {
        done.cli_version = cli_reports(&cli);
        done.cli_path = Some(cli.display().to_string());
    }
    Ok(())
}

// ---- the Windows installer (MSI) ------------------------------------------------------------------

/// `app` is installed by its official Windows installer.
fn official(scan: &crate::ScanConfig, app: CraftApp) -> bool {
    matches!(scan.find(app), Found::Installed(i) if i.kind == InstallKind::WindowsInstaller)
}

/// `<old_versions>/<App>-<version>.msi`: an installer kept for a rollback.
pub fn kept_msi(old_versions: &Path, app: CraftApp, version: &str) -> PathBuf {
    old_versions.join(format!("{}-{version}.msi", app.display_name()))
}

/// The installers of `app` kept in `old_versions`, newest version first.
pub fn kept_msis(old_versions: &Path, app: CraftApp) -> Vec<(String, PathBuf)> {
    let prefix = format!("{}-", app.display_name());
    let mut found: Vec<(String, PathBuf)> = std::fs::read_dir(old_versions)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .filter_map(|e| {
                    let name = e.file_name().to_str()?.to_owned();
                    let version = name.strip_prefix(&prefix)?.strip_suffix(".msi")?.to_owned();
                    e.path().is_file().then(|| (version, e.path()))
                })
                .collect()
        })
        .unwrap_or_default();
    found.sort_by(|a, b| Version::parse(&b.0).cmp(&Version::parse(&a.0)).then_with(|| b.0.cmp(&a.0)));
    found
}

/// The kept installers beyond the newest `keep` besides `current`'s.
fn msis_beyond_keep(setup: &Setup, app: CraftApp, current: &str) -> Vec<(String, PathBuf)> {
    kept_msis(&setup.old_versions, app)
        .into_iter()
        .filter(|(v, _)| v != current)
        .skip(usize::try_from(setup.keep_old_versions).unwrap_or(usize::MAX))
        .collect()
}

/// What Windows asks while the installer runs.
const UAC: &str = "Windows asks for an administrator's permission, as when you install it yourself";

/// The plan on Windows with the official installer (see [`prepare`]).
fn prepare_msi(setup: &Setup, app: CraftApp, action: InstallAction, release: Option<&Release>) -> Result<InstallPlan, InstallError> {
    let name = app.display_name();
    let now = current(setup, app);
    let installed = now.version.clone();
    let mut steps = Vec::new();
    let mut warnings = Vec::new();
    let closing = |steps: &mut Vec<String>| {
        if let Some(pid) = now.pid {
            steps.push(format!(
                "I will quit {name} the regular way (pid {pid}); you can save your changes. If it stays open, everything stops without changes."
            ));
        }
    };
    let reopening = |steps: &mut Vec<String>| {
        if now.pid.is_some() {
            steps.push(format!("I will start {name} again with the control channel."));
        }
    };
    if action == InstallAction::Rollback {
        let from = installed.clone().ok_or(InstallError::NotInstalled(app))?;
        let (to, kept) = kept_msis(&setup.old_versions, app)
            .into_iter()
            .find(|(v, _)| *v != from)
            .ok_or_else(|| InstallError::NoOldVersion { app, dir: setup.old_versions.clone() })?;
        closing(&mut steps);
        steps.push(format!("I will remove {name} {from} with Windows' installer, as Settings › Apps does; its settings and your documents stay."));
        steps.push(format!("I will install {name} {to} from the kept installer {} ({UAC}).", kept.display()));
        reopening(&mut steps);
        let file = VerifiedFile {
            name: kept.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
            path: kept.display().to_string(),
            sha256: sha256(&kept)?,
            size: std::fs::metadata(&kept).map_err(|e| InstallError::io(&kept, e))?.len(),
        };
        return Ok(InstallPlan { app, action, from_version: Some(from), to_version: to, steps, files: vec![file], warnings, build: None });
    }
    let release = release.ok_or_else(|| InstallError::MissingAsset { app, version: "?".into(), what: "release description".into() })?;
    let to = release.version.clone();
    check_versions(app, action, installed.as_deref(), release)?;
    let downloads = setup.downloads.join(format!("{app}-{to}"));
    std::fs::create_dir_all(&downloads).map_err(|e| InstallError::io(&downloads, e))?;
    let sums_asset = need(app, release, &release.sums, "SHA256SUMS.txt")?;
    let sums_path = download(&setup.tools, &setup.report, sums_asset, &downloads)?;
    let sums = parse_sums(&std::fs::read_to_string(&sums_path).map_err(|e| InstallError::io(&sums_path, e))?);
    let msi = fetch_verified(setup, need(app, release, &release.msi, "Windows installer (.msi)")?, &sums, &downloads)?;

    if action == InstallAction::Update {
        closing(&mut steps);
    }
    steps.push(format!(
        "I will run {}, {name}'s official installer ({UAC}). {name} {to} goes to Program Files, with its Start menu shortcut and its entry in Settings › Apps.",
        msi.name
    ));
    if let Some(from) = &installed {
        steps.push(format!("It replaces {name} {from}; your settings and documents stay."));
    }
    steps.push(format!("I will keep the installer in {} for a rollback.", setup.old_versions.display()));
    let pruned = msis_beyond_keep(setup, app, &to);
    if !pruned.is_empty() {
        let names: Vec<String> = pruned.iter().map(|(v, _)| format!("{name} {v}")).collect();
        steps.push(format!("I will delete older kept installers (`keep_old_versions` = {}): {}.", setup.keep_old_versions, names.join(", ")));
    }
    if let Found::Installed(i) = setup.manage.scan.find(app)
        && i.kind == InstallKind::Portable
    {
        warnings.push(format!(
            "the copy CraftCrew unpacked earlier ({}) stays there, no longer used; delete it when you don't need it (it keeps its own settings inside it)",
            i.bundle.display()
        ));
    }
    if action == InstallAction::Update {
        reopening(&mut steps);
    }
    Ok(InstallPlan { app, action, from_version: installed, to_version: to, steps, files: vec![msi], warnings, build: None })
}

/// `msiexec <args>`, which writes its log to `log`; a note when it worked with something to know.
fn msiexec(tools: &Tools, args: &[&std::ffi::OsStr], log: &Path) -> Result<Option<String>, InstallError> {
    let status = craftcrew_proto::process::command(&tools.msiexec)
        .args(args)
        .args([os("/passive"), os("/norestart"), os("/l*v"), log.as_os_str()])
        .stdin(Stdio::null())
        .status()
        .map_err(|e| InstallError::Tool { tool: "msiexec".into(), message: format!("cannot run it: {e}") })?;
    crate::windows::forget();
    crate::windows::msiexec_result(status.code(), log).map_err(|message| InstallError::Tool { tool: "msiexec".into(), message })
}

/// What [`execute`] changes on Windows with the official installer.
fn change_msi(setup: &Setup, plan: &InstallPlan, now: &Current, done: &mut InstallDone) -> Result<(), InstallError> {
    let app = plan.app;
    let name = app.display_name();
    let to = plan.to_version.as_str();
    let msi = file(plan, ".msi").ok_or_else(|| InstallError::MissingAsset { app, version: to.to_owned(), what: "Windows installer".into() })?;
    let logs = setup.downloads.join(format!("{app}-{to}"));
    std::fs::create_dir_all(&logs).map_err(|e| InstallError::io(&logs, e))?;
    let install_log = logs.join("msiexec-install.log");
    if plan.action == InstallAction::Rollback {
        let from = plan.from_version.as_deref().unwrap_or("?");
        setup.report.step(&format!("Removing {name} {from} (Windows asks for permission)"));
        let code = crate::windows::product_code(&setup.manage.scan.reg(), name).ok_or_else(|| InstallError::Tool {
            tool: "msiexec".into(),
            message: format!("Settings › Apps has no {name}, so there is nothing to remove"),
        })?;
        let remove_log = logs.join("msiexec-remove.log");
        if let Some(note) = msiexec(&setup.tools, &[os("/x"), os(&code)], &remove_log)? {
            done.warnings.push(note);
        }
        setup.report.step(&format!("Installing {name} {to} (Windows asks for permission)"));
        if let Err(e) = msiexec(&setup.tools, &[os("/i"), msi.as_os_str()], &install_log) {
            // Not left without the app: the removed version back, when its installer is kept.
            let back = kept_msi(&setup.old_versions, app, from);
            let restored = back.is_file() && msiexec(&setup.tools, &[os("/i"), back.as_os_str()], &install_log).is_ok();
            let what = if restored { format!("{name} {from} is back") } else { format!("`craftcrew install {app}` installs {name} again") };
            return Err(InstallError::Tool { tool: "msiexec".into(), message: format!("{e}; {what}") });
        }
    } else {
        setup.report.step(&format!("Installing {name} {to} with its installer (Windows asks for permission)"));
        if let Some(note) = msiexec(&setup.tools, &[os("/i"), msi.as_os_str()], &install_log)? {
            done.warnings.push(note);
        }
        // Kept for a rollback; the oldest beyond `keep_old_versions` go.
        std::fs::create_dir_all(&setup.old_versions).map_err(|e| InstallError::io(&setup.old_versions, e))?;
        let kept = kept_msi(&setup.old_versions, app, to);
        if let Err(e) = std::fs::copy(msi, &kept) {
            done.warnings.push(format!("the installer was not kept for a rollback ({}: {e})", kept.display()));
        }
        for (version, path) in msis_beyond_keep(setup, app, to) {
            match std::fs::remove_file(&path) {
                Ok(()) => log::info!("{name} {version}: deleted the kept installer {}", path.display()),
                Err(e) => done.warnings.push(format!("{} cannot be deleted: {e}", path.display())),
            }
        }
    }
    let Found::Installed(installed) = setup.manage.scan.find(app) else {
        return Err(InstallError::Tool {
            tool: "msiexec".into(),
            message: format!("it finished, but {name} is not installed; its log: {}", install_log.display()),
        });
    };
    if installed.version.as_deref() != Some(to) {
        done.warnings.push(format!("{name} says it is {}, not {to}", installed.version.as_deref().unwrap_or("of an unknown version")));
    }
    done.app_path = Some(installed.bundle.display().to_string());
    done.old_path = now.bundle.as_ref().filter(|b| **b != installed.bundle).map(|b| b.display().to_string());
    let cli = portable_cli(app, &installed.bundle, Os::Windows);
    if cli.is_file() {
        done.cli_version = cli_reports(&cli);
        done.cli_path = Some(cli.display().to_string());
    }
    Ok(())
}

// ---- plan and execute ---------------------------------------------------------------------------

/// What `prepare` found about the app.
pub(crate) struct Current {
    pub(crate) version: Option<String>,
    pub(crate) bundle: Option<PathBuf>,
    pub(crate) pid: Option<u32>,
}

pub(crate) fn current(setup: &Setup, app: CraftApp) -> Current {
    let status = status_of(&setup.manage.scan, app);
    let running = matches!(status.state, AppState::RunningWithChannel | AppState::RunningWithoutChannel);
    Current {
        version: status.installed.then_some(status.version).flatten(),
        bundle: status.installed.then(|| status.path.map(PathBuf::from)).flatten(),
        pid: running.then_some(status.pid).flatten(),
    }
}

/// Whether `action` makes sense for the installed version and the release.
pub(crate) fn check_versions(app: CraftApp, action: InstallAction, installed: Option<&str>, release: &Release) -> Result<(), InstallError> {
    let to = release.version.clone();
    match action {
        InstallAction::Install => {
            if let Some(version) = installed {
                return Err(InstallError::AlreadyInstalled { app, version: version.to_owned() });
            }
        }
        InstallAction::Update => {
            let Some(from) = installed else { return Err(InstallError::NotInstalled(app)) };
            match update_state(Some(from), Some(release)) {
                UpdateState::UpdateAvailable => {}
                UpdateState::NewerInstalled => return Err(InstallError::NewerInstalled { app, installed: from.to_owned(), latest: to }),
                _ => return Err(InstallError::UpToDate { app, version: from.to_owned() }),
            }
        }
        InstallAction::InstallCli => {
            let from = installed.ok_or(InstallError::NotInstalled(app))?;
            if from != to {
                return Err(InstallError::OtherRelease { app, installed: from.to_owned(), release: to });
            }
        }
        InstallAction::Rollback | InstallAction::Build => {}
    }
    Ok(())
}

fn need<'a>(app: CraftApp, release: &'a Release, asset: &'a Option<ReleaseAsset>, what: &str) -> Result<&'a ReleaseAsset, InstallError> {
    asset.as_ref().ok_or_else(|| InstallError::MissingAsset { app, version: release.version.clone(), what: what.to_owned() })
}

/// Check what `action` needs, download and verify its files, and list the steps. Changes nothing
/// but the download cache.
pub fn prepare(setup: &Setup, app: CraftApp, action: InstallAction, release: Option<&Release>) -> Result<InstallPlan, InstallError> {
    let from_source = setup.manage.scan.settings(app).source == AppSource::Git;
    if action == InstallAction::Build || from_source && matches!(action, InstallAction::Install | InstallAction::Update) {
        return crate::source::prepare_build(setup, app, action, release);
    }
    // Windows: the official installer when the release has one, and always for an app it installed.
    if setup.manage.scan.platform().os == Os::Windows && !from_source && action != InstallAction::InstallCli {
        let installed_officially = official(&setup.manage.scan, app);
        let with_msi = installed_officially || action != InstallAction::Rollback && release.is_some_and(|r| r.msi.is_some());
        if with_msi {
            return prepare_msi(setup, app, action, release);
        }
    }
    if setup.manage.scan.platform().os != Os::MacOs || from_source {
        return prepare_portable(setup, app, action, release);
    }
    let name = app.display_name();
    let cli = entry(app).cli;
    let now = current(setup, app);
    let installed = now.version.clone();
    let mut steps = Vec::new();
    let mut warnings = Vec::new();
    let closing = |steps: &mut Vec<String>| {
        if let Some(pid) = now.pid {
            steps.push(format!(
                "I will quit {name} the regular way (pid {pid}); you can save your changes. If it stays open, everything stops without changes."
            ));
        }
    };
    let reopening = |steps: &mut Vec<String>| {
        if now.pid.is_some() {
            steps.push(format!("I will start {name} again with the control channel."));
        }
    };

    if action == InstallAction::Rollback {
        let (Some(from), Some(bundle)) = (installed.clone(), now.bundle.clone()) else {
            return Err(InstallError::NotInstalled(app));
        };
        let (to, kept) = old_versions(&setup.old_versions, app)
            .into_iter()
            .find(|(v, _)| *v != from)
            .ok_or_else(|| InstallError::NoOldVersion { app, dir: setup.old_versions.clone() })?;
        closing(&mut steps);
        steps.push(format!("I will move {} ({from}) to {}.", bundle.display(), old_version_path(&setup.old_versions, app, &from).display()));
        steps.push(format!("I will put {} ({to}) back in its place.", kept.display()));
        let app_bin = setup.manage.scan.bin_dir.join(app.as_str());
        if app_bin.join(&to).join(cli).is_file() {
            steps.push(format!("{cli} {to} ({}) becomes the current one.", app_bin.join(&to).display()));
        } else {
            warnings.push(format!("{cli} {to} was not kept; after the rollback `craftcrew install-cli {app}` installs it"));
        }
        reopening(&mut steps);
        return Ok(InstallPlan { app, action, from_version: Some(from), to_version: to, steps, files: Vec::new(), warnings, build: None });
    }

    let release = release.ok_or_else(|| InstallError::MissingAsset { app, version: "?".into(), what: "release description".into() })?;
    let to = release.version.clone();
    check_versions(app, action, installed.as_deref(), release)?;
    if action == InstallAction::Install && setup.install_dir.join(entry(app).bundle).exists() {
        return Err(InstallError::TargetExists { app, dir: setup.install_dir.clone() });
    }

    // Download and check before saying anything about installing.
    let dir = setup.downloads.join(format!("{app}-{to}"));
    std::fs::create_dir_all(&dir).map_err(|e| InstallError::io(&dir, e))?;
    let sums_asset = need(app, release, &release.sums, "SHA256SUMS.txt")?;
    let sums_path = download(&setup.tools, &setup.report, sums_asset, &dir)?;
    let sums = parse_sums(&std::fs::read_to_string(&sums_path).map_err(|e| InstallError::io(&sums_path, e))?);
    let mut files = Vec::new();
    if action != InstallAction::InstallCli {
        files.push(fetch_verified(setup, need(app, release, &release.dmg, "DMG for macOS")?, &sums, &dir)?);
    }
    match (&release.cli_zip, action) {
        (Some(zip), _) => files.push(fetch_verified(setup, zip, &sums, &dir)?),
        (None, InstallAction::InstallCli) => {
            return Err(InstallError::MissingAsset { app, version: to, what: format!("{cli} for macOS") });
        }
        (None, _) => warnings.push(format!("release {to} has no {cli} for macOS; only the app will be installed")),
    }

    let app_bin = setup.manage.scan.bin_dir.join(app.as_str());
    let cli_step = |steps: &mut Vec<String>| {
        if release.cli_zip.is_some() {
            steps.push(format!(
                "I will unpack {cli} {to} to {} and make it the current one ({}).",
                app_bin.join(&to).display(),
                app_bin.join("current").display()
            ));
        }
    };
    match action {
        InstallAction::Install => {
            let target = setup.install_dir.join(entry(app).bundle);
            steps.push(format!("I will copy {name} {to} from the DMG to {}.", target.display()));
            cli_step(&mut steps);
            if !setup.manage.scan.app_dirs.contains(&setup.install_dir) {
                warnings.push(format!("{} is not in `app_dirs`, so CraftCrew will not see the installed app", setup.install_dir.display()));
            }
        }
        InstallAction::Update => {
            let (Some(from), Some(bundle)) = (&installed, &now.bundle) else { return Err(InstallError::NotInstalled(app)) };
            closing(&mut steps);
            steps.push(format!("I will move {} ({from}) to {}.", bundle.display(), old_version_path(&setup.old_versions, app, from).display()));
            steps.push(format!("I will copy {name} {to} from the DMG into its place."));
            cli_step(&mut steps);
            let pruned = beyond_keep(setup, app, Some(from));
            if !pruned.is_empty() {
                let names: Vec<String> = pruned.iter().map(|(v, _)| format!("{name} {v}")).collect();
                steps.push(format!("I will delete older saved versions (`keep_old_versions` = {}): {}.", setup.keep_old_versions, names.join(", ")));
            }
            reopening(&mut steps);
        }
        _ => cli_step(&mut steps),
    }
    Ok(InstallPlan { app, action, from_version: installed, to_version: to, steps, files, warnings, build: None })
}

/// Do what `plan` says. `plan` must come from [`prepare`] just now: its files are verified.
pub fn execute(setup: &Setup, plan: &InstallPlan) -> Result<InstallDone, InstallError> {
    let app = plan.app;
    let now = current(setup, app);
    let changes_app = plan.action != InstallAction::InstallCli;
    let was_running = changes_app && now.pid.is_some();
    if was_running {
        setup.report.step(&format!("Quitting {} (you can save your changes)", app.display_name()));
        match manage::stop(&setup.manage, app, false) {
            Ok(_) => {}
            Err(ManageError::StillRunning { pid, secs, .. }) => return Err(InstallError::StillRunning { app, pid, secs }),
            Err(e) => return Err(InstallError::Manage(e)),
        }
    }
    let mut done = InstallDone {
        app,
        action: plan.action,
        from_version: plan.from_version.clone(),
        to_version: plan.to_version.clone(),
        app_path: None,
        old_path: None,
        cli_path: None,
        cli_version: None,
        restarted: false,
        warnings: plan.warnings.clone(),
        channel_check: None,
    };
    let result = change(setup, plan, &now, &mut done);
    if was_running {
        setup.report.step(&format!("Starting {} again with the channel", app.display_name()));
        match manage::start(&setup.manage, app) {
            Ok(_) => done.restarted = true,
            Err(e) => done.warnings.push(format!("{} was not started again: {e}", app.display_name())),
        }
    }
    result.map(|()| done)
}

fn file<'a>(plan: &'a InstallPlan, suffix: &str) -> Option<&'a Path> {
    plan.files.iter().find(|f| f.name.ends_with(suffix)).map(|f| Path::new(&f.path))
}

fn change(setup: &Setup, plan: &InstallPlan, now: &Current, done: &mut InstallDone) -> Result<(), InstallError> {
    if plan.build.is_some() {
        return crate::source::execute_build(setup, plan, done);
    }
    let os_ = setup.manage.scan.platform().os;
    if os_ == Os::Windows && file(plan, ".msi").is_some() {
        return change_msi(setup, plan, now, done);
    }
    if os_ != Os::MacOs || setup.manage.scan.settings(plan.app).source == AppSource::Git {
        return change_portable(setup, plan, done, os_);
    }
    let app = plan.app;
    let to = plan.to_version.as_str();
    let cli = entry(app).cli;
    match plan.action {
        // A build never comes here: `plan.build` goes to `crate::source`.
        InstallAction::Install | InstallAction::Update | InstallAction::Build => {
            let target = match (&now.bundle, plan.action) {
                (Some(bundle), InstallAction::Update) => bundle.clone(),
                _ => setup.install_dir.join(entry(app).bundle),
            };
            let dmg = file(plan, ".dmg").ok_or_else(|| InstallError::MissingAsset { app, version: to.to_owned(), what: "DMG".into() })?;
            setup.report.step(&format!("Copying {} {to} from the DMG", app.display_name()));
            let staged = stage_app(setup, app, dmg, &target, to)?;
            setup.report.step("Checking the signature (Gatekeeper)");
            done.warnings.extend(gatekeeper(&setup.tools, app, &staged));
            setup.report.step(&match &plan.from_version {
                Some(from) => format!("Replacing {} {from} with {to}; the old version goes to {}", app.display_name(), setup.old_versions.display()),
                None => format!("Placing {} in {}", app.display_name(), target.display()),
            });
            let swapped = swap_app(setup, app, &staged, &target, plan.from_version.as_deref());
            let _ = std::fs::remove_dir_all(staging_dir(&target, app, to));
            done.old_path = swapped?.map(|p| p.display().to_string());
            done.app_path = Some(target.display().to_string());
            for (version, path) in beyond_keep(setup, app, None) {
                match std::fs::remove_dir_all(&path) {
                    Ok(()) => log::info!("{} {version}: deleted the saved version {}", app.display_name(), path.display()),
                    Err(e) => done.warnings.push(format!("{} cannot be deleted: {e}", path.display())),
                }
            }
            if let Some(zip) = file(plan, ".zip") {
                match install_cli(setup, app, zip, to) {
                    Ok(path) => {
                        done.cli_version = cli_reports(&path);
                        done.cli_path = Some(path.display().to_string());
                    }
                    Err(e) => done.warnings.push(format!("{cli} {to} was not installed: {e}; `craftcrew install-cli {app}` tries again")),
                }
            }
        }
        InstallAction::InstallCli => {
            let zip = file(plan, ".zip").ok_or_else(|| InstallError::MissingAsset { app, version: to.to_owned(), what: "CLI zip".into() })?;
            let path = install_cli(setup, app, zip, to)?;
            done.cli_version = cli_reports(&path);
            done.cli_path = Some(path.display().to_string());
        }
        InstallAction::Rollback => {
            let target = now.bundle.clone().ok_or(InstallError::NotInstalled(app))?;
            setup.report.step(&format!("Rolling back to {} {to}", app.display_name()));
            let kept = old_version_path(&setup.old_versions, app, to);
            let found = read_bundle(app, &kept);
            if found.version.as_deref() != Some(to) {
                return Err(InstallError::WrongBundle {
                    app,
                    path: kept,
                    version: to.to_owned(),
                    found: format!("version {}", found.version.unwrap_or_default()),
                });
            }
            // The kept one leaves the folder before the current one moves in.
            let staging = staging_dir(&target, app, to);
            std::fs::create_dir_all(&staging).map_err(|e| InstallError::io(&staging, e))?;
            let staged = staging.join(entry(app).bundle);
            move_dir(&setup.tools, &kept, &staged)?;
            let swapped = swap_app(setup, app, &staged, &target, plan.from_version.as_deref());
            if swapped.is_err() && staged.exists() {
                let _ = move_dir(&setup.tools, &staged, &kept);
            }
            let _ = std::fs::remove_dir_all(&staging);
            done.old_path = swapped?.map(|p| p.display().to_string());
            done.app_path = Some(target.display().to_string());
            let app_bin = setup.manage.scan.bin_dir.join(app.as_str());
            let path = app_bin.join(to).join(cli);
            if path.is_file() {
                link_current(&app_bin, to)?;
                done.cli_version = cli_reports(&path);
                done.cli_path = Some(path.display().to_string());
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums() {
        let text = "\
ac37cdff79f4bf75107c75ec78d65fd23cd8bc9ed7d895dca220acdc15b386e9  vectorcraft-0.9.0-macos-universal.dmg
0E6FC38DD1EC432FB4A133EE1B1EFE935D739F0FCB376B1925EE89473D55A61B *vectorcraft-cli-0.9.0-macos-universal.zip
not a line
abc  short.txt
";
        let sums = parse_sums(text);
        assert_eq!(sums.len(), 2);
        assert_eq!(sums["vectorcraft-0.9.0-macos-universal.dmg"], "ac37cdff79f4bf75107c75ec78d65fd23cd8bc9ed7d895dca220acdc15b386e9");
        assert_eq!(sums["vectorcraft-cli-0.9.0-macos-universal.zip"], "0e6fc38dd1ec432fb4a133ee1b1efe935d739f0fcb376b1925ee89473d55a61b");
    }

    #[test]
    fn hashing_and_kept_versions() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("a.txt");
        std::fs::write(&file, "abc").unwrap();
        assert_eq!(sha256(&file).unwrap(), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");

        for v in ["0.9.0", "0.10.0", "0.8.1"] {
            std::fs::create_dir_all(old_version_path(tmp.path(), CraftApp::VectorCraft, v)).unwrap();
        }
        std::fs::create_dir_all(tmp.path().join("PhotoCraft-0.7.0.app")).unwrap();
        std::fs::write(tmp.path().join("VectorCraft-1.0.0.app"), "").unwrap();
        let kept: Vec<String> = old_versions(tmp.path(), CraftApp::VectorCraft).into_iter().map(|(v, _)| v).collect();
        assert_eq!(kept, ["0.10.0", "0.9.0", "0.8.1"]);
    }

    #[test]
    fn current_link() {
        let tmp = tempfile::tempdir().unwrap();
        link_current(tmp.path(), "0.9.0").unwrap();
        link_current(tmp.path(), "0.10.0").unwrap();
        assert_eq!(std::fs::read_link(tmp.path().join("current")).unwrap(), Path::new("0.10.0"));
    }
}
