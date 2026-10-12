//! Starting `ork daemon` when the window finds none: the `ork` next to this binary (the app
//! bundle, `target/<profile>/`), else the one on `PATH`. `ork daemon` returns once the daemon
//! answers; the daemon runs on in its own process group.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const ORK: &str = "ork";

/// `ork` beside `exe`, else the first on `path` (`PATH`'s value).
pub fn find_ork(exe: Option<&Path>, path: Option<&std::ffi::OsStr>) -> Option<PathBuf> {
    let beside = exe.and_then(Path::parent).map(|dir| dir.join(ORK));
    beside.filter(|p| p.is_file()).or_else(|| path.and_then(|p| std::env::split_paths(p).map(|dir| dir.join(ORK)).find(|p| p.is_file())))
}

pub fn start() -> Result<(), String> {
    let exe = std::env::current_exe().ok();
    let path = std::env::var_os("PATH");
    let Some(ork) = find_ork(exe.as_deref(), path.as_deref()) else {
        return Err("ne nalazim `ork` (ni pored aplikacije ni na PATH-u); napravi ga sa `cargo build -p ork`".into());
    };
    log::info!("pokrećem daemon: {} daemon", ork.display());
    let out = Command::new(&ork)
        .arg("daemon")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| format!("{}: {e}", ork.display()))?;
    if out.status.success() {
        Ok(())
    } else {
        let why = String::from_utf8_lossy(&out.stderr).trim().to_owned();
        Err(if why.is_empty() { format!("`ork daemon` nije uspeo ({})", out.status) } else { why })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ork_beside_the_app_first_then_path() {
        let dir = tempfile::tempdir().unwrap();
        let (app, other) = (dir.path().join("app"), dir.path().join("bin"));
        std::fs::create_dir_all(&app).unwrap();
        std::fs::create_dir_all(&other).unwrap();
        std::fs::write(other.join(ORK), "").unwrap();
        let exe = app.join("orkestar");
        let path = std::env::join_paths([dir.path().join("nema"), other.clone()]).unwrap();
        assert_eq!(find_ork(Some(&exe), Some(&path)), Some(other.join(ORK)));
        std::fs::write(app.join(ORK), "").unwrap();
        assert_eq!(find_ork(Some(&exe), Some(&path)), Some(app.join(ORK)));
        assert_eq!(find_ork(None, None), None);
    }
}
