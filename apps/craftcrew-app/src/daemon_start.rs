//! Starting `craftcrew daemon` when the window finds none: the `craftcrew` next to this binary (the app
//! bundle, `target/<profile>/`), else the one on `PATH`. `craftcrew daemon` returns once the daemon
//! answers; the daemon runs on in its own process group.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const CLI_BIN: &str = "craftcrew";

/// `craftcrew` beside `exe`, else the first on `path` (`PATH`'s value).
pub fn find_craftcrew(exe: Option<&Path>, path: Option<&std::ffi::OsStr>) -> Option<PathBuf> {
    let beside = exe.and_then(Path::parent).map(|dir| dir.join(CLI_BIN));
    beside.filter(|p| p.is_file()).or_else(|| path.and_then(|p| std::env::split_paths(p).map(|dir| dir.join(CLI_BIN)).find(|p| p.is_file())))
}

pub fn start() -> Result<(), String> {
    let exe = std::env::current_exe().ok();
    let path = std::env::var_os("PATH");
    let Some(craftcrew) = find_craftcrew(exe.as_deref(), path.as_deref()) else {
        return Err("cannot find `craftcrew` (neither next to the app nor on PATH); build it with `cargo build -p craftcrew`".into());
    };
    log::info!("starting the daemon: {} daemon", craftcrew.display());
    let out = Command::new(&craftcrew)
        .arg("daemon")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| format!("{}: {e}", craftcrew.display()))?;
    if out.status.success() {
        Ok(())
    } else {
        let why = String::from_utf8_lossy(&out.stderr).trim().to_owned();
        Err(if why.is_empty() { format!("`craftcrew daemon` failed ({})", out.status) } else { why })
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
