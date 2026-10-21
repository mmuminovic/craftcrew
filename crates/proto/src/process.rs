//! Starting programs: a `Command` set up the same way everywhere. Nothing is started here.

use std::path::PathBuf;
use std::process::Command;

/// Windows' `CREATE_NO_WINDOW`: a console program runs with a console of its own that is never shown.
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Windows' `CREATE_NEW_PROCESS_GROUP`.
pub const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;

/// `Command::new(program)` that, on Windows, opens no console window ([`CREATE_NO_WINDOW`]).
///
/// The daemon runs inside `craftcrew-app.exe`, a window program without a console, so every console
/// program it starts (git, curl, PowerShell, taskkill, claude, codex) would open a window of its
/// own. Setting other creation flags later replaces this one: include [`CREATE_NO_WINDOW`] in them.
pub fn command(program: impl AsRef<std::ffi::OsStr>) -> Command {
    #[allow(unused_mut)]
    let mut command = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
}

/// The system's `curl`: `/usr/bin/curl`, on Windows (10 1803 and newer) `%SystemRoot%\\System32\\curl.exe`.
pub fn curl() -> PathBuf {
    if cfg!(windows) {
        std::env::var_os("SystemRoot").map_or_else(|| PathBuf::from("curl.exe"), |root| PathBuf::from(root).join("System32").join("curl.exe"))
    } else {
        "/usr/bin/curl".into()
    }
}
