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
    let out = Command::new("ps").args(["-axww", "-o", "pid=,command="]).output().map_err(|e| format!("ne mogu da pokrenem ps: {e}"))?;
    if !out.status.success() {
        return Err(format!("ps nije uspeo: {}", String::from_utf8_lossy(&out.stderr).trim()));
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
pub fn find_running(processes: &[Process], forms: &[String]) -> Option<u32> {
    processes
        .iter()
        .find(|p| forms.iter().any(|f| p.command == *f || p.command.strip_prefix(f.as_str()).is_some_and(|rest| rest.starts_with(' '))))
        .map(|p| p.pid)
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
        assert_eq!(find_running(&ps, &vc), Some(12));
        let pc = ["/Applications/My Apps/PhotoCraft.app/Contents/MacOS/PhotoCraft".to_owned()];
        assert_eq!(find_running(&ps, &pc), Some(13));
        assert_eq!(find_running(&ps, &["/Applications/FilmCraft.app/Contents/MacOS/FilmCraft".to_owned()]), None);
    }

    #[test]
    fn the_real_process_list_has_this_test() {
        let me = std::process::id();
        assert!(list().unwrap().iter().any(|p| p.pid == me));
    }
}
