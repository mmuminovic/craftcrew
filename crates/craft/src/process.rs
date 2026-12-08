//! Which apps are running: the process list matched against an app's executable. Unix: `ps`;
//! Windows: PowerShell's `Get-CimInstance Win32_Process` (with `tasklist` for one pid and
//! `taskkill` to close or end one).

use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Process {
    pub pid: u32,
    /// The full command line.
    pub command: String,
}

/// Every process of every user: `ps -axww -o pid=,command=` (`ww`: never cut the line).
#[cfg(unix)]
pub fn list() -> Result<Vec<Process>, String> {
    let out = craftcrew_proto::process::command("ps").args(["-axww", "-o", "pid=,command="]).output().map_err(|e| format!("cannot run ps: {e}"))?;
    if !out.status.success() {
        return Err(format!("ps failed: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    Ok(parse_ps(&String::from_utf8_lossy(&out.stdout)))
}

/// Every process with a command line ([`cim_command`]). PowerShell takes a while to start, so
/// an answer is reused for [`LIST_CACHE`]: a scan of all apps asks once.
#[cfg(windows)]
pub fn list() -> Result<Vec<Process>, String> {
    use std::sync::{Mutex, OnceLock, PoisonError};
    use std::time::Instant;
    /// The last list and when it was read.
    type Cached = Option<(Instant, Vec<Process>)>;
    static CACHE: OnceLock<Mutex<Cached>> = OnceLock::new();
    let cache = CACHE.get_or_init(Mutex::default);
    if let Some((at, list)) = cache.lock().unwrap_or_else(PoisonError::into_inner).as_ref()
        && at.elapsed() < LIST_CACHE
    {
        return Ok(list.clone());
    }
    let command = cim_command(Path::new("powershell"));
    let (tool, args) = command.split_first().ok_or("no command")?;
    let out = craftcrew_proto::process::command(tool)
        .args(args)
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|e| format!("cannot run {tool}: {e}"))?;
    if !out.status.success() {
        return Err(format!("{tool} failed: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    let list = parse_cim(&String::from_utf8_lossy(&out.stdout));
    *cache.lock().unwrap_or_else(PoisonError::into_inner) = Some((Instant::now(), list.clone()));
    Ok(list)
}

/// How long a Windows process list is reused.
#[cfg(windows)]
const LIST_CACHE: std::time::Duration = std::time::Duration::from_millis(800);

/// `powershell -NoProfile -NonInteractive -Command …`: one line per process, `<pid>\t<command line>`.
pub fn cim_command(powershell: &Path) -> Vec<String> {
    vec![
        powershell.display().to_string(),
        "-NoProfile".into(),
        "-NonInteractive".into(),
        "-Command".into(),
        "Get-CimInstance Win32_Process | ForEach-Object { \"$($_.ProcessId)`t$($_.CommandLine)\" }".into(),
    ]
}

/// [`cim_command`]'s lines as processes; those without a command line (system processes, other
/// users' when not elevated) are left out.
pub fn parse_cim(output: &str) -> Vec<Process> {
    output
        .lines()
        .filter_map(|line| {
            let (pid, command) = line.split_once('\t')?;
            let command = command.trim();
            (!command.is_empty()).then(|| Some(Process { pid: pid.trim().parse().ok()?, command: command.to_owned() }))?
        })
        .collect()
}

/// `tasklist /FI "PID eq <pid>" /NH /FO CSV`: the process `pid`, if it runs.
pub fn tasklist_command(tasklist: &Path, pid: u32) -> Vec<String> {
    vec![tasklist.display().to_string(), "/FI".into(), format!("PID eq {pid}"), "/NH".into(), "/FO".into(), "CSV".into()]
}

/// Whether [`tasklist_command`]'s answer has a row for `pid` (`"name.exe","1234",…`; without
/// one it prints `INFO: No tasks are running …`).
pub fn tasklist_has(output: &str, pid: u32) -> bool {
    let wanted = pid.to_string();
    output.lines().any(|line| line.split(',').nth(1).is_some_and(|field| field.trim().trim_matches('"') == wanted))
}

/// `taskkill /PID <pid>`: Windows asks the process's windows to close (WM_CLOSE, as the close
/// button does), so the app may ask about unsaved changes. With `force` (`--force` only):
/// `taskkill /F /PID <pid>`, which ends it without asking.
pub fn taskkill_command(taskkill: &Path, pid: u32, force: bool) -> Vec<String> {
    let mut command = vec![taskkill.display().to_string()];
    if force {
        command.push("/F".into());
    }
    command.extend(["/PID".into(), pid.to_string()]);
    command
}

/// Run a command built as words; its stdout, or why it failed.
pub fn run_words(words: &[String]) -> Result<String, String> {
    let (tool, args) = words.split_first().ok_or("no command")?;
    let out = craftcrew_proto::process::command(tool)
        .args(args)
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|e| format!("cannot run {tool}: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        let said = [String::from_utf8_lossy(&out.stderr), String::from_utf8_lossy(&out.stdout)].join(" ");
        Err(format!("{tool}: {}", said.trim()))
    }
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
        // Windows' canonical paths start with `\\?\`, which no command line has.
        let real = real.strip_prefix(r"\\?\").map(str::to_owned).unwrap_or(real);
        if !forms.contains(&real) {
            forms.push(real);
        }
    }
    forms
}

/// The first process started from one of `forms` (the command line is the executable, maybe
/// followed by arguments).
pub fn find_running<'a>(processes: &'a [Process], forms: &[String]) -> Option<&'a Process> {
    processes.iter().find(|p| forms.iter().any(|f| started_from(&p.command, f, cfg!(windows))))
}

/// Whether `command` runs the executable `form`. On Windows the path may be in quotes
/// (`"C:\…\vectorcraft.exe" --control 7979`) and its case does not matter.
pub fn started_from(command: &str, form: &str, windows: bool) -> bool {
    let rest_ok = |rest: &str| rest.is_empty() || rest.starts_with(' ');
    if !windows {
        return command.strip_prefix(form).is_some_and(rest_ok);
    }
    if let Some(quoted) = command.strip_prefix('"') {
        return quoted.split_once('"').is_some_and(|(exe, rest)| exe.eq_ignore_ascii_case(form) && rest_ok(rest));
    }
    command.get(..form.len()).is_some_and(|head| head.eq_ignore_ascii_case(form)) && command.get(form.len()..).is_some_and(rest_ok)
}

/// The pids that listen on TCP `port` of this machine, on any address. `None`: it could not be
/// told (no tool for it here, or the tool failed), which is not "nobody".
///
/// Unix: `lsof -nP -iTCP:<port> -sTCP:LISTEN -Fp`, and where there is no `lsof` (many Linux
/// installs) `ss -H -ltnp`. Windows: `netstat -ano -p tcp`.
pub fn listeners(port: u16) -> Option<Vec<u32>> {
    let run = |tool: &str, args: &[&str]| {
        craftcrew_proto::process::command(tool).args(args).stdin(std::process::Stdio::null()).stderr(std::process::Stdio::null()).output().ok()
    };
    if cfg!(windows) {
        let out = run("netstat", &["-ano", "-p", "tcp"])?;
        return out.status.success().then(|| parse_netstat(&String::from_utf8_lossy(&out.stdout), port));
    }
    if let Some(out) = run("lsof", &["-nP", &format!("-iTCP:{port}"), "-sTCP:LISTEN", "-Fp"]) {
        // It exits with 1 when nothing matches: nobody listens.
        let text = String::from_utf8_lossy(&out.stdout);
        if out.status.success() || (out.status.code() == Some(1) && text.trim().is_empty()) {
            return Some(parse_lsof(&text));
        }
    }
    let out = run("ss", &["-H", "-ltnp"])?;
    out.status.success().then(|| parse_ss(&String::from_utf8_lossy(&out.stdout), port))
}

/// The pids of `lsof -Fp`: one `p<pid>` line per process.
pub fn parse_lsof(output: &str) -> Vec<u32> {
    let mut pids: Vec<u32> = output.lines().filter_map(|line| line.strip_prefix('p')?.trim().parse().ok()).collect();
    pids.dedup();
    pids
}

/// The pids of `ss -H -ltnp` that listen on `port`: `LISTEN 0 128 127.0.0.1:7979 0.0.0.0:*
/// users:(("vectorcraft",pid=4242,fd=12))`. A line without `users:` (another user's process)
/// names none.
pub fn parse_ss(output: &str, port: u16) -> Vec<u32> {
    let suffix = format!(":{port}");
    let mut pids = Vec::new();
    for line in output.lines() {
        let mut words = line.split_whitespace();
        if !words.nth(3).is_some_and(|local| local.ends_with(&suffix)) {
            continue;
        }
        for part in line.split("pid=").skip(1) {
            let digits: String = part.chars().take_while(char::is_ascii_digit).collect();
            if let Ok(pid) = digits.parse()
                && !pids.contains(&pid)
            {
                pids.push(pid);
            }
        }
    }
    pids
}

/// The pids of `netstat -ano -p tcp` that listen on `port`: `TCP 127.0.0.1:7979 0.0.0.0:0
/// LISTENING 4242`.
pub fn parse_netstat(output: &str, port: u16) -> Vec<u32> {
    let suffix = format!(":{port}");
    let mut pids = Vec::new();
    for line in output.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        if let [proto, local, _, state, pid] = words.as_slice()
            && proto.eq_ignore_ascii_case("tcp")
            && local.ends_with(&suffix)
            && state.eq_ignore_ascii_case("listening")
            && let Ok(pid) = pid.parse()
            && !pids.contains(&pid)
        {
            pids.push(pid);
        }
    }
    pids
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

/// Whether `pid` runs (`tasklist`).
#[cfg(windows)]
pub fn is_alive(pid: u32) -> bool {
    run_words(&tasklist_command(Path::new("tasklist"), pid)).is_ok_and(|out| tasklist_has(&out, pid))
}

/// Send SIGTERM to `pid` (`--force`).
#[cfg(unix)]
pub fn terminate(pid: u32) -> Result<(), String> {
    let target = i32::try_from(pid).ok().and_then(rustix::process::Pid::from_raw).ok_or_else(|| "invalid pid".to_owned())?;
    rustix::process::kill_process(target, rustix::process::Signal::TERM).map_err(|e| e.to_string())
}

/// `taskkill /F /PID <pid>` (`--force`).
#[cfg(windows)]
pub fn terminate(pid: u32) -> Result<(), String> {
    run_words(&taskkill_command(Path::new("taskkill"), pid, true)).map(drop)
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
        use craftcrew_proto::process::{CREATE_NEW_PROCESS_GROUP, CREATE_NO_WINDOW};
        use std::os::windows::process::CommandExt as _;
        // No console window either (`craftcrew_proto::process::command`).
        command.creation_flags(CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW)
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
    fn who_listens_on_a_port() {
        assert_eq!(parse_lsof("p4242\nf12\np4242\np77\n"), [4242, 77]);
        assert_eq!(parse_lsof(""), Vec::<u32>::new());
        let ss = "LISTEN 0 128 127.0.0.1:7979 0.0.0.0:* users:((\"vectorcraft\",pid=4242,fd=12))\n\
                  LISTEN 0 128 0.0.0.0:17979 0.0.0.0:* users:((\"other\",pid=9,fd=3))\n\
                  LISTEN 0 128 [::]:7979 [::]:* users:((\"a\",pid=4242,fd=13),(\"b\",pid=51,fd=13))\n\
                  LISTEN 0 128 127.0.0.1:7980 0.0.0.0:*\n";
        assert_eq!(parse_ss(ss, 7979), [4242, 51]);
        assert_eq!(parse_ss(ss, 7980), Vec::<u32>::new());
        let netstat = "  Proto  Local Address          Foreign Address        State           PID\r\n\
                       \x20 TCP    127.0.0.1:7979         0.0.0.0:0              LISTENING       4242\r\n\
                       \x20 TCP    127.0.0.1:17979        0.0.0.0:0              LISTENING       9\r\n\
                       \x20 TCP    127.0.0.1:7979         127.0.0.1:50123        ESTABLISHED     4242\r\n";
        assert_eq!(parse_netstat(netstat, 7979), [4242]);
        // This test's own listener, asked of the system (where it has a tool for that).
        let mine = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = mine.local_addr().unwrap().port();
        if let Some(pids) = listeners(port) {
            assert_eq!(pids, [std::process::id()]);
        }
        drop(mine);
        assert!(listeners(port).is_none_or(|pids| pids.is_empty()));
    }

    #[test]
    fn control_port_on_the_command_line() {
        assert_eq!(control_port_from_command("/A.app/Contents/MacOS/A --control 7979 x.svg"), Some(7979));
        assert_eq!(control_port_from_command("/A.app/Contents/MacOS/A --control=7979"), None, "VectorCraft treats this as a file");
        assert_eq!(control_port_from_command("/A.app/Contents/MacOS/A"), None);
        assert_eq!(control_port_from_command("/A.app/Contents/MacOS/A --control 0"), None);
    }

    #[test]
    fn windows_process_list() {
        let out = "4\t\r\n812\t\"C:\\Users\\ana\\.craftcrew\\apps\\vectorcraft\\0.9.0\\vectorcraft.exe\" --control 7979\r\n\
                   900\tC:\\Windows\\explorer.exe\r\nnot a line\r\nx\tbroken\r\n";
        assert_eq!(
            parse_cim(out),
            [
                Process { pid: 812, command: r#""C:\Users\ana\.craftcrew\apps\vectorcraft\0.9.0\vectorcraft.exe" --control 7979"#.into() },
                Process { pid: 900, command: r"C:\Windows\explorer.exe".into() },
            ],
            "no command line (system processes) is left out"
        );
        let words = cim_command(Path::new("powershell"));
        assert_eq!(words[..4], ["powershell", "-NoProfile", "-NonInteractive", "-Command"]);
        assert!(words[4].starts_with("Get-CimInstance Win32_Process") && words[4].contains("$($_.ProcessId)`t$($_.CommandLine)"), "{words:?}");
    }

    #[test]
    fn windows_paths_in_command_lines() {
        let form = r"C:\Users\ana\.craftcrew\apps\vectorcraft\0.9.0\vectorcraft.exe";
        assert!(started_from(r#""C:\Users\Ana\.CraftCrew\apps\vectorcraft\0.9.0\VectorCraft.exe" --control 7979"#, form, true), "quotes, case");
        assert!(started_from(r"c:\users\ana\.craftcrew\apps\vectorcraft\0.9.0\vectorcraft.exe", form, true));
        assert!(started_from(&format!("{form} --control 7979"), form, true));
        assert!(!started_from(&format!("{form}.bak --control 7979"), form, true));
        assert!(!started_from(r#""C:\other\vectorcraft.exe" --control 7979"#, form, true));
        assert!(!started_from(&format!("\"{form}"), form, true), "no closing quote");
        // On Unix the case counts.
        assert!(!started_from(
            "/Applications/vectorcraft.app/Contents/MacOS/VectorCraft",
            "/Applications/VectorCraft.app/Contents/MacOS/VectorCraft",
            false
        ));
        assert_eq!(control_port_from_command(r#""C:\Program Files\x\vectorcraft.exe" --control 7979"#), Some(7979));
    }

    #[test]
    fn tasklist_and_taskkill() {
        assert_eq!(tasklist_command(Path::new("tasklist"), 812), ["tasklist", "/FI", "PID eq 812", "/NH", "/FO", "CSV"]);
        assert!(tasklist_has("\"vectorcraft.exe\",\"812\",\"Console\",\"1\",\"25,000 K\"\r\n", 812));
        assert!(!tasklist_has("INFO: No tasks are running which match the specified criteria.\r\n", 812));
        assert!(!tasklist_has("\"x.exe\",\"8120\",\"Console\",\"1\",\"1 K\"\r\n", 812), "another pid");
        // Never /F unless forced.
        assert_eq!(taskkill_command(Path::new("taskkill"), 812, false), ["taskkill", "/PID", "812"]);
        assert_eq!(taskkill_command(Path::new("taskkill"), 812, true), ["taskkill", "/F", "/PID", "812"]);
    }
}
