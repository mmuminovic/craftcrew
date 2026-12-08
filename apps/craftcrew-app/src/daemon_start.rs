//! The window and the daemon. The daemon is shared: `craftcrew` in a terminal and `craftcrew mcp`
//! use the same one, and their tasks must not end because a window opened or closed.
//!
//! - **When the window opens** a running daemon stays if it is this program's build (`hello`
//!   carries the build id) and is replaced only if it is another: one left from an older build
//!   would not know the newer methods. Tasks it was running are interrupted and can be resumed
//!   (`craftcrew resume <id>`).
//! - **When the window closes** the daemon is stopped only if nothing works; with tasks or recipes
//!   going on it stays and finishes them.
//! - The window starts the daemon when it finds none.
//!
//! All through this very program, which carries the CLI (`craftcrew-app daemon`, `main.rs`): one
//! program, so a daemon the window starts is always of the window's build. `craftcrew-app daemon`
//! returns once the daemon answers; the daemon runs on in its own process group. `craftcrew-app
//! daemon --stop` returns once it has let go of its lock.

use std::process::{Command, Stdio};

use craftcrew_core::paths::{Dir, Paths};

pub fn start() -> Result<(), String> {
    daemon(&[])
}

/// When the window opens: stop a running daemon that is another build than this program (the
/// link then starts this one's); a daemon of this build, and the work it does, is left alone.
pub fn stop_other_build() -> Result<(), String> {
    daemon(&["--stop", "--other-build"])
}

/// When the window closes: stop the daemon unless tasks or recipes are working; then it stays
/// and finishes them.
pub fn stop_if_idle() -> Result<(), String> {
    daemon(&["--stop", "--if-idle"])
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
