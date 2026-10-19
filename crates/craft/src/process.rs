//! Which apps are running: the process list (`ps`) matched against a bundle's executable.

use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Process {
    pub pid: u32,
    /// The full command line.
    pub command: String,
}

/// Every process of every user: `ps -axww -o pid=,command=` (`ww`: never cut the line).
pub fn list() -> Result<Vec<Process>, String> {
    let out = Command::new("ps").args(["-axww", "-o", "pid=,command="]).output().map_err(|e| format!("cannot run ps: {e}"))?;
    if !out.status.success() {
        return Err(format!("ps failed: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    Ok(parse_ps(&String::from_utf8_lossy(&out.stdout)))
}

pub fn parse_ps(output: &str) -> Vec<Process> {
    output
        .lines()
        .filter_map(|line| {
            let line = line.trim_start();
            let (pid, command) = line.split_once(char::is_whitespace)?;
            Some(Process { pid: pid.parse().ok()?, command: command.trim().to_owned() })
        })
        .collect()
}

/// The ways `executable` can appear in `ps`: as it was found, and with the bundle's folders
/// resolved (`/var/…` is `/private/var/…` on macOS).
pub fn executable_forms(bundle: &Path, executable: &Path) -> Vec<String> {
    let mut forms = vec![executable.to_string_lossy().into_owned()];
    if let (Ok(real_bundle), Ok(inside)) = (std::fs::canonicalize(bundle), executable.strip_prefix(bundle)) {
        let real = real_bundle.join(inside).to_string_lossy().into_owned();
        if !forms.contains(&real) {
            forms.push(real);
        }
    }
    forms
}

/// The first process started from one of `forms` (the command line is the executable, maybe
/// followed by arguments).
pub fn find_running<'a>(processes: &'a [Process], forms: &[String]) -> Option<&'a Process> {
    processes.iter().find(|p| forms.iter().any(|f| p.command == *f || p.command.strip_prefix(f.as_str()).is_some_and(|rest| rest.starts_with(' '))))
}

/// The port of `--control <port>` on a command line (`0`, "any free port", says nothing).
pub fn control_port_from_command(command: &str) -> Option<u16> {
    let mut words = command.split_whitespace();
    while let Some(w) = words.next() {
        if w == "--control" {
            return words.next()?.parse().ok().filter(|p| *p != 0);
        }
    }
    None
}

/// Whether a process with `pid` exists (`kill(pid, 0)`).
#[cfg(unix)]
pub fn is_alive(pid: u32) -> bool {
    i32::try_from(pid).ok().and_then(rustix::process::Pid::from_raw).is_some_and(|p| rustix::process::test_kill_process(p).is_ok())
}

/// Not yet on Windows (unit "Procesi i čisto gašenje na Windowsu"): no process is known to run.
#[cfg(windows)]
pub fn is_alive(_pid: u32) -> bool {
    false
}

/// Send SIGTERM to `pid` (`--force`).
#[cfg(unix)]
pub fn terminate(pid: u32) -> Result<(), String> {
    let target = i32::try_from(pid).ok().and_then(rustix::process::Pid::from_raw).ok_or_else(|| "invalid pid".to_owned())?;
    rustix::process::kill_process(target, rustix::process::Signal::TERM).map_err(|e| e.to_string())
}

#[cfg(windows)]
pub fn terminate(_pid: u32) -> Result<(), String> {
    Err("ending a process is not supported on Windows yet".to_owned())
}

/// Start `command` in a process group of its own, so a signal to CraftCrew's group does not reach
/// it (Unix `setpgid`; Windows `CREATE_NEW_PROCESS_GROUP`).
pub fn own_process_group(command: &mut std::process::Command) -> &mut std::process::Command {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt as _;
        command.process_group(0)
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        command.creation_flags(CREATE_NEW_PROCESS_GROUP)
    }
}

/// Create `dir` (and its parents) readable only by the user (0700). On Windows the folders under
/// `%USERPROFILE%` are already the user's own; no ACL is set.
pub fn create_private_dir(dir: &Path) -> std::io::Result<()> {
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt as _;
        builder.mode(0o700);
    }
    builder.create(dir)
}

/// Create a new file at `path` readable only by the user (0600; see [`create_private_dir`] for
/// Windows); an existing one is an error.
pub fn create_private_file(path: &Path) -> std::io::Result<std::fs::File> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        options.mode(0o600);
    }
    options.open(path)
}

/// 32 random bytes: `/dev/urandom` on Unix; on Windows the keys `std` draws from the system's
/// random generator (`RandomState`), hashed.
pub fn random_bytes() -> std::io::Result<[u8; 32]> {
    let mut bytes = [0u8; 32];
    #[cfg(unix)]
    {
        use std::io::Read as _;
        std::fs::File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    }
    #[cfg(windows)]
    {
        use std::hash::{BuildHasher as _, Hasher as _};
        for (i, chunk) in bytes.chunks_mut(8).enumerate() {
            let mut hasher = std::collections::hash_map::RandomState::new().build_hasher();
            hasher.write_usize(i);
            chunk.copy_from_slice(&hasher.finish().to_le_bytes());
        }
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ps_output() {
        let out = "    1 /sbin/launchd\n  812 /Applications/VectorCraft.app/Contents/MacOS/VectorCraft --control 7979\n\n  xyz broken\n";
        assert_eq!(
            parse_ps(out),
            [
                Process { pid: 1, command: "/sbin/launchd".into() },
                Process { pid: 812, command: "/Applications/VectorCraft.app/Contents/MacOS/VectorCraft --control 7979".into() },
            ]
        );
    }

    #[test]
    fn matches_the_executable_not_lookalikes() {
        let ps = parse_ps(
            "  10 /Applications/VectorCraft.app/Contents/MacOS/VectorCraftHelper\n  \
             11 /usr/bin/grep /Applications/VectorCraft.app/Contents/MacOS/VectorCraft\n  \
             12 /Applications/VectorCraft.app/Contents/MacOS/VectorCraft\n  \
             13 /Applications/My Apps/PhotoCraft.app/Contents/MacOS/PhotoCraft -psn_0_1\n",
        );
        let vc = ["/Applications/VectorCraft.app/Contents/MacOS/VectorCraft".to_owned()];
        assert_eq!(find_running(&ps, &vc).map(|p| p.pid), Some(12));
        let pc = ["/Applications/My Apps/PhotoCraft.app/Contents/MacOS/PhotoCraft".to_owned()];
        assert_eq!(find_running(&ps, &pc).map(|p| p.pid), Some(13));
        assert_eq!(find_running(&ps, &["/Applications/FilmCraft.app/Contents/MacOS/FilmCraft".to_owned()]), None);
    }

    #[test]
    fn the_real_process_list_has_this_test() {
        let me = std::process::id();
        assert!(list().unwrap().iter().any(|p| p.pid == me));
        assert!(is_alive(me));
        assert!(!is_alive(u32::MAX));
    }

    #[test]
    fn control_port_on_the_command_line() {
        assert_eq!(control_port_from_command("/A.app/Contents/MacOS/A --control 7979 x.svg"), Some(7979));
        assert_eq!(control_port_from_command("/A.app/Contents/MacOS/A --control=7979"), None, "VectorCraft treats this as a file");
        assert_eq!(control_port_from_command("/A.app/Contents/MacOS/A"), None);
        assert_eq!(control_port_from_command("/A.app/Contents/MacOS/A --control 0"), None);
    }
}
