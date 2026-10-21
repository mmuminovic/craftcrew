//! The daemon's life follows the window's: it is stopped when the app opens (a daemon left from an
//! older build would not know the newer methods) and when it closes, and started when the window finds
//! none. All through this very program, which carries the CLI (`craftcrew-app daemon`, `main.rs`):
//! one program, so the daemon is always of the window's build. `craftcrew-app daemon` returns once
//! the daemon answers; the daemon runs on in its own process group. `craftcrew-app daemon --stop`
//! returns once it has let go of its lock.

use std::process::{Command, Stdio};

use craftcrew_core::paths::{Dir, Paths};

pub fn start() -> Result<(), String> {
    daemon(&[])
}

/// Stop the daemon, when one is running (nothing to do otherwise).
pub fn stop() -> Result<(), String> {
    daemon(&["--stop"])
}

/// `craftcrew-app daemon <args>`, waiting for it to end. Its errors go to
/// `~/.craftcrew/logs/daemon-start.log`, not a pipe: the daemon it starts inherits the handles of
/// its stderr on Windows and holds them as long as it runs, so a pipe would never close and the
/// wait for it never end.
fn daemon(args: &[&str]) -> Result<(), String> {
    let craftcrew = std::env::current_exe().map_err(|e| format!("cannot tell where CraftCrew runs from: {e}"))?;
    let command = ["daemon"].iter().chain(args).copied().collect::<Vec<_>>().join(" ");
    log::info!("{} {command}", craftcrew.display());
    let paths = Paths::from_env().map_err(|e| e.to_string())?;
    let file = paths.ensure(Dir::Logs).map_err(|e| e.to_string())?.join("daemon-start.log");
    let stderr = std::fs::File::create(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    // A window program on Windows: no console opens for it.
    let status = Command::new(&craftcrew)
        .arg("daemon")
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(stderr)
        .status()
        .map_err(|e| format!("{}: {e}", craftcrew.display()))?;
    if status.success() {
        return Ok(());
    }
    let why = std::fs::read_to_string(&file).unwrap_or_default().trim().to_owned();
    Err(if why.is_empty() { format!("`craftcrew-app {command}` failed ({status})") } else { why })
}
