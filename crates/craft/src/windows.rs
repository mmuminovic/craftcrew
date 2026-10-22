//! The official Windows installs: each app's MSI (`<app>-<v>-windows-<arch>.msi`, WiX, per machine)
//! puts `<app>.exe` and `<app>-cli.exe` in `Program Files\<App>\` with a Start menu shortcut, an entry
//! in Settings › Apps and `App Paths\<app>.exe` (`<app>/packaging/windows/<app>.wxs`). CraftCrew
//! finds them, installs and updates with that MSI through `msiexec` (Windows asks for permission,
//! UAC), and rolls back by removing the installed one and installing a kept MSI, so an app CraftCrew
//! installed is the same as one installed from getartcraft.com (`docs/APPS.md` › Windows installs).
//!
//! The registry is read with `reg.exe` (`CRAFTCREW_REG` in tests), never written.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant, SystemTime};

use craftcrew_proto::CraftApp;

use crate::releases::Version;

/// `HKLM\…\App Paths\<app>.exe`: its default value is the installed `<app>.exe`.
const APP_PATHS: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths";
/// Settings › Apps: one key per installed product, `{ProductCode}` for an MSI.
const UNINSTALL: &str = r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall";
/// How long an answer of the registry is reused: a scan of all apps asks once.
const REG_CACHE: Duration = Duration::from_secs(5);

/// `reg.exe`: `CRAFTCREW_REG`, else `%SystemRoot%\System32\reg.exe`.
pub fn reg_tool() -> PathBuf {
    std::env::var_os("CRAFTCREW_REG").filter(|v| !v.is_empty()).map_or_else(
        || std::env::var_os("SystemRoot").map_or_else(|| PathBuf::from("reg.exe"), |root| PathBuf::from(root).join("System32").join("reg.exe")),
        PathBuf::from,
    )
}

/// `msiexec.exe`: `%SystemRoot%\System32\msiexec.exe`.
pub fn msiexec_tool() -> PathBuf {
    std::env::var_os("SystemRoot").map_or_else(|| PathBuf::from("msiexec.exe"), |root| PathBuf::from(root).join("System32").join("msiexec.exe"))
}

/// `reg query <args>`'s output, or `None` when it fails (no such key, no `reg.exe`).
fn reg_query(reg: &Path, args: &[&str]) -> Option<String> {
    let out = craftcrew_proto::process::command(reg).arg("query").args(args).stdin(std::process::Stdio::null()).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// The value in `reg query … /ve` (or `/v <name>`) output: the text after `REG_SZ` or
/// `REG_EXPAND_SZ` (the value's name before it is localized: `(Default)`, `(Standard)`, …).
pub fn reg_value(output: &str) -> Option<String> {
    output.lines().find_map(|line| {
        let (_, value) = line.split_once("REG_EXPAND_SZ").or_else(|| line.split_once("REG_SZ"))?;
        let value = value.trim();
        (!value.is_empty()).then(|| value.to_owned())
    })
}

/// [`official_exe`]'s answers and when they were read.
type Found = BTreeMap<(PathBuf, CraftApp), (Instant, Option<PathBuf>)>;
static FOUND: OnceLock<Mutex<Found>> = OnceLock::new();

/// The `<app>.exe` the official installer put in place (`App Paths`, the machine's, else the
/// user's), when it is there.
pub fn official_exe(reg: &Path, app: CraftApp) -> Option<PathBuf> {
    let key = (reg.to_owned(), app);
    let cache = FOUND.get_or_init(Mutex::default);
    if let Some((at, found)) = cache.lock().unwrap_or_else(PoisonError::into_inner).get(&key)
        && at.elapsed() < REG_CACHE
    {
        return found.clone();
    }
    let found = ["HKLM", "HKCU"].iter().find_map(|root| {
        let key = format!(r"{root}\{APP_PATHS}\{app}.exe");
        let exe = PathBuf::from(reg_value(&reg_query(reg, &[&key, "/ve"])?)?.trim_matches('"'));
        exe.is_file().then_some(exe)
    });
    cache.lock().unwrap_or_else(PoisonError::into_inner).insert(key, (Instant::now(), found.clone()));
    found
}

/// Read the registry again next time: `msiexec` has just installed or removed an app.
pub fn forget() {
    FOUND.get_or_init(Mutex::default).lock().unwrap_or_else(PoisonError::into_inner).clear();
}

/// The `{ProductCode}` of the installed `name` (`PhotoCraft`) in Settings › Apps: what `msiexec /x`
/// removes.
pub fn product_code(reg: &Path, name: &str) -> Option<String> {
    parse_product_code(&reg_query(reg, &[UNINSTALL, "/s", "/f", name, "/d", "/e"])?)
}

/// The key named `{…}` in `reg query <Uninstall> /s /f <name> /d /e` output (the one product
/// whose `DisplayName` is exactly the name).
pub fn parse_product_code(output: &str) -> Option<String> {
    output.lines().map(str::trim).filter(|l| l.starts_with("HKEY_")).find_map(|key| {
        let last = key.rsplit('\\').next()?;
        (last.starts_with('{') && last.ends_with('}')).then(|| last.to_owned())
    })
}

/// The version `<app>-cli.exe --version` says (`photocraft-cli 0.12.0 (…)` → `0.12.0`), asked again
/// only when the file changes (an update).
pub fn cli_version(cli: &Path) -> Option<String> {
    /// The file's size and time, and what it said then.
    type Said = BTreeMap<PathBuf, ((u64, Option<SystemTime>), Option<String>)>;
    static CACHE: OnceLock<Mutex<Said>> = OnceLock::new();
    let meta = std::fs::metadata(cli).ok()?;
    let stamp = (meta.len(), meta.modified().ok());
    let cache = CACHE.get_or_init(Mutex::default);
    if let Some((at, version)) = cache.lock().unwrap_or_else(PoisonError::into_inner).get(cli)
        && *at == stamp
    {
        return version.clone();
    }
    let version = crate::install::cli_reports(cli).and_then(|line| version_in(&line));
    cache.lock().unwrap_or_else(PoisonError::into_inner).insert(cli.to_owned(), (stamp, version.clone()));
    version
}

/// The first word of `line` that is a version, a leading `v` dropped.
pub fn version_in(line: &str) -> Option<String> {
    line.split_whitespace().map(|w| w.trim_start_matches(['v', 'V'])).find(|w| w.contains('.') && Version::parse(w).is_some()).map(str::to_owned)
}

/// What `msiexec` ending with `code` means: `Ok(Some(note))` when it worked but something is worth
/// knowing, `Err(message)` when it did not (codes from Windows Installer's documentation).
pub fn msiexec_result(code: Option<i32>, log: &Path) -> Result<Option<String>, String> {
    match code {
        Some(0) => Ok(None),
        Some(3010) => Ok(Some("Windows asks for a restart to finish the installation".to_owned())),
        Some(1641) => Ok(Some("Windows restarts to finish the installation".to_owned())),
        Some(1602) => Err("the installation was cancelled (or Windows' permission prompt was declined); nothing was changed".to_owned()),
        Some(1618) => Err("another installation is running; try again when it has finished".to_owned()),
        Some(1625 | 1925) => Err("Windows did not allow the installation for this user (it needs an administrator's permission)".to_owned()),
        Some(1638) => Err("another version of the app is already installed; remove it in Settings › Apps first".to_owned()),
        Some(code) => Err(format!("the Windows installer ended with error {code}; its log: {}", log.display())),
        None => Err(format!("the Windows installer was interrupted; its log: {}", log.display())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_registry_s_answers() {
        let app_paths = "\r\nHKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\App Paths\\photocraft.exe\r\n    (Default)    REG_SZ    C:\\Program Files\\PhotoCraft\\photocraft.exe\r\n\r\n";
        assert_eq!(reg_value(app_paths).as_deref(), Some(r"C:\Program Files\PhotoCraft\photocraft.exe"));
        assert_eq!(reg_value("    (Standard)    REG_EXPAND_SZ    %ProgramFiles%\\X\\x.exe").as_deref(), Some(r"%ProgramFiles%\X\x.exe"));
        assert_eq!(reg_value("HKEY_LOCAL_MACHINE\\X\r\n    (Default)    REG_SZ    \r\n"), None);

        let uninstall = "\r\nHKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\{0D1C8E4B-5D41-4C66-9D51-2C0D3B5A6E21}\r\n    DisplayName    REG_SZ    PhotoCraft\r\n\r\nEnd of search: 1 match(es) found.\r\n";
        assert_eq!(parse_product_code(uninstall).as_deref(), Some("{0D1C8E4B-5D41-4C66-9D51-2C0D3B5A6E21}"));
        assert_eq!(parse_product_code("HKEY_LOCAL_MACHINE\\…\\Uninstall\\PhotoCraft\r\n"), None, "not an MSI's key");
    }

    #[test]
    fn versions_and_exit_codes() {
        assert_eq!(version_in("photocraft-cli 0.12.0 (abc1234 2026-10-01)").as_deref(), Some("0.12.0"));
        assert_eq!(version_in("vectorcraft-cli v0.14.0-rc.1").as_deref(), Some("0.14.0-rc.1"));
        assert_eq!(version_in("usage: photocraft-cli"), None);
        let log = Path::new("C:/x/install.log");
        assert_eq!(msiexec_result(Some(0), log), Ok(None));
        assert!(msiexec_result(Some(3010), log).unwrap().unwrap().contains("restart"));
        assert!(msiexec_result(Some(1602), log).unwrap_err().contains("nothing was changed"));
        assert!(msiexec_result(Some(1603), log).unwrap_err().contains("C:/x/install.log"));
    }
}
