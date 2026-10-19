//! The daemon's life follows the window's: it is stopped when the app opens (a daemon left from an
//! older build would not know the newer methods) and when it closes, and started when the window finds
//! none. All through the `craftcrew` next to this binary (the app bundle, `target/<profile>/`), else
//! the one on `PATH`. `craftcrew daemon` returns once the daemon answers; the daemon runs on in its own
//! process group. `craftcrew daemon --stop` returns once it has let go of its lock.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// `craftcrew`, `craftcrew.exe` on Windows.
const CLI_BIN: &str = if cfg!(windows) { "craftcrew.exe" } else { "craftcrew" };

/// `craftcrew` beside `exe`, else the first on `path` (`PATH`'s value).
pub fn find_craftcrew(exe: Option<&Path>, path: Option<&std::ffi::OsStr>) -> Option<PathBuf> {
    let beside = exe.and_then(Path::parent).map(|dir| dir.join(CLI_BIN));
    beside.filter(|p| p.is_file()).or_else(|| path.and_then(|p| std::env::split_paths(p).map(|dir| dir.join(CLI_BIN)).find(|p| p.is_file())))
}

pub fn start() -> Result<(), String> {
    daemon(&[])
}

/// Stop the daemon, when one is running (nothing to do otherwise).
pub fn stop() -> Result<(), String> {
    daemon(&["--stop"])
}

/// `craftcrew daemon <args>`.
fn daemon(args: &[&str]) -> Result<(), String> {
    let exe = std::env::current_exe().ok();
    let path = std::env::var_os("PATH");
    let Some(craftcrew) = find_craftcrew(exe.as_deref(), path.as_deref()) else {
        return Err("cannot find `craftcrew` (neither next to the app nor on PATH); build it with `cargo build -p craftcrew`".into());
    };
    let command = ["daemon"].iter().chain(args).copied().collect::<Vec<_>>().join(" ");
    log::info!("{} {command}", craftcrew.display());
    let mut cmd = Command::new(&craftcrew);
    // The window has no console on Windows: without this, `craftcrew` would open one.
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let out = cmd
        .arg("daemon")
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| format!("{}: {e}", craftcrew.display()))?;
    if out.status.success() {
        Ok(())
    } else {
        let why = String::from_utf8_lossy(&out.stderr).trim().to_owned();
        Err(if why.is_empty() { format!("`craftcrew {command}` failed ({})", out.status) } else { why })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn craftcrew_beside_the_app_first_then_path() {
        let dir = tempfile::tempdir().unwrap();
        let (app, other) = (dir.path().join("app"), dir.path().join("bin"));
        std::fs::create_dir_all(&app).unwrap();
        std::fs::create_dir_all(&other).unwrap();
        std::fs::write(other.join(CLI_BIN), "").unwrap();
        let exe = app.join("craftcrew-app");
        let path = std::env::join_paths([dir.path().join("missing"), other.clone()]).unwrap();
        assert_eq!(find_craftcrew(Some(&exe), Some(&path)), Some(other.join(CLI_BIN)));
        std::fs::write(app.join(CLI_BIN), "").unwrap();
        assert_eq!(find_craftcrew(Some(&exe), Some(&path)), Some(app.join(CLI_BIN)));
        assert_eq!(find_craftcrew(None, None), None);
    }
}
