//! Installing an agent CLI with one click: its maker's own installer, then the folder it lands in
//! put on the user's `PATH` (shell profile on macOS and Linux, the user's `Path` on Windows) when
//! it is not there yet, so `claude`, `codex` or `agy` works in a new terminal right away.
//!
//! | agent | macOS, Linux | Windows (PowerShell) | where it lands |
//! |---|---|---|---|
//! | Claude Code | `curl -fsSL https://claude.ai/install.sh \| bash` | `irm https://claude.ai/install.ps1 \| iex` | `~/.local/bin` (`%USERPROFILE%\.local\bin`) |
//! | Codex | `curl -fsSL https://chatgpt.com/codex/install.sh \| sh` | `irm https://chatgpt.com/codex/install.ps1 \| iex` | `~/.local/bin` (`%LOCALAPPDATA%\Programs\OpenAI\Codex\bin`) |
//! | Antigravity CLI (`agy`) | `curl -fsSL https://antigravity.google/cli/install.sh \| bash` | `irm https://antigravity.google/cli/install.ps1 \| iex` | `~/.local/bin` (`%LOCALAPPDATA%\agy\bin`) |
//!
//! These are the commands the makers document (code.claude.com/docs/en/setup, github.com/openai/codex,
//! antigravity.google). Codex's and Antigravity's installers also edit `PATH` themselves; Claude's
//! does not always, so CraftCrew checks every time: the shell a new terminal opens is asked for its
//! `PATH` (`$SHELL -ilc`), and only a missing folder is added, in a marked block of the profile
//! (`~/.zshrc`, `~/.bash_profile`/`~/.bashrc`, fish's `config.fish`, else `~/.profile`). Signing in
//! stays the user's: [`sign_in_command`] is what a terminal is opened with.

use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

use craftcrew_proto::AgentKind;

/// How long an installer may take.
pub const INSTALL_TIMEOUT: Duration = Duration::from_secs(15 * 60);

/// The marked block CraftCrew keeps in a shell profile.
pub const BLOCK_BEGIN: &str = "# >>> CraftCrew: agent CLIs on PATH >>>";
pub const BLOCK_END: &str = "# <<< CraftCrew: agent CLIs on PATH <<<";

/// The maker's installer script for `agent`: `.sh` on macOS and Linux, `.ps1` on Windows.
pub fn installer_url(agent: AgentKind, windows: bool) -> &'static str {
    match (agent, windows) {
        (AgentKind::Claude, false) => "https://claude.ai/install.sh",
        (AgentKind::Claude, true) => "https://claude.ai/install.ps1",
        (AgentKind::Codex, false) => "https://chatgpt.com/codex/install.sh",
        (AgentKind::Codex, true) => "https://chatgpt.com/codex/install.ps1",
        (AgentKind::Gemini, false) => "https://antigravity.google/cli/install.sh",
        (AgentKind::Gemini, true) => "https://antigravity.google/cli/install.ps1",
    }
}

/// The command that installs `agent`, as a person would type it (`program`, `args`).
pub fn installer_command(agent: AgentKind, windows: bool) -> (String, Vec<String>) {
    let url = installer_url(agent, windows);
    if windows {
        let powershell = std::env::var_os("SystemRoot")
            .map(|root| PathBuf::from(root).join("System32").join("WindowsPowerShell").join("v1.0").join("powershell.exe"))
            .filter(|p| p.is_file())
            .map_or_else(|| "powershell.exe".to_owned(), |p| p.display().to_string());
        (
            powershell,
            ["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command"]
                .map(str::to_owned)
                .into_iter()
                .chain([format!("irm {url} | iex")])
                .collect(),
        )
    } else {
        // Codex's script is POSIX sh, the others bash; `pipefail` so a failed download fails.
        let runner = if agent == AgentKind::Codex { "sh" } else { "bash" };
        ("/bin/bash".to_owned(), vec!["-c".to_owned(), format!("set -o pipefail; curl -fsSL {url} | {runner}")])
    }
}

/// The command a terminal is opened with to sign `agent` in through the subscription.
pub fn sign_in_args(agent: AgentKind) -> &'static [&'static str] {
    match agent {
        AgentKind::Claude => &["auth", "login"],
        AgentKind::Codex => &["login"],
        // `agy` asks for the Google account the first time it runs.
        AgentKind::Gemini => &[],
    }
}

/// What running an installer gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ran {
    pub success: bool,
    /// Its output, stdout and stderr together.
    pub output: String,
}

/// Run `program args` with `env` laid over the daemon's, its output into `log`, for at most
/// `timeout`.
pub fn run_installer(program: &str, args: &[String], env: &[(String, String)], log: &Path, timeout: Duration) -> Result<Ran, String> {
    if let Some(dir) = log.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let file = std::fs::File::create(log).map_err(|e| format!("{}: {e}", log.display()))?;
    let err = file.try_clone().map_err(|e| format!("{}: {e}", log.display()))?;
    let mut child = craftcrew_proto::process::command(program)
        .args(args)
        .envs(env.iter().map(|(k, v)| (k.as_str(), v.as_str())))
        .stdin(Stdio::null())
        .stdout(Stdio::from(file))
        .stderr(Stdio::from(err))
        .spawn()
        .map_err(|e| format!("cannot run {program}: {e}"))?;
    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() < timeout => std::thread::sleep(Duration::from_millis(200)),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("the installer did not finish in {} min; its output: {}", timeout.as_secs() / 60, log.display()));
            }
            Err(e) => return Err(format!("the installer: {e}")),
        }
    };
    let mut output = String::new();
    if let Ok(mut f) = std::fs::File::open(log) {
        let _ = f.read_to_string(&mut output);
    }
    Ok(Ran { success: status.success(), output })
}

/// The last `n` non-empty lines of `text` (an installer's output, for an error).
pub fn tail(text: &str, n: usize) -> String {
    let lines: Vec<&str> = text.lines().map(str::trim_end).filter(|l| !l.trim().is_empty()).collect();
    lines.get(lines.len().saturating_sub(n)..).unwrap_or_default().join("\n")
}

// ---- PATH on macOS and Linux -------------------------------------------------------------------

/// Which profile a new terminal of `shell` (`/bin/zsh`) reads, under `home`.
pub fn profile_for(shell: &str, home: &Path, macos: bool) -> PathBuf {
    let name = shell.rsplit('/').next().unwrap_or(shell);
    match name {
        "zsh" => home.join(".zshrc"),
        // Terminal.app opens login shells: bash reads ~/.bash_profile there, ~/.bashrc elsewhere.
        "bash" if macos => home.join(".bash_profile"),
        "bash" => home.join(".bashrc"),
        "fish" => home.join(".config").join("fish").join("config.fish"),
        _ => home.join(".profile"),
    }
}

/// `dir` as a profile writes it: `$HOME/…` under the home folder.
fn shell_dir(dir: &Path, home: &Path) -> String {
    dir.strip_prefix(home).map_or_else(|_| dir.display().to_string(), |rest| format!("$HOME/{}", rest.display()))
}

/// `profile`'s text with CraftCrew's block naming `dir` (one line per folder; the block is kept
/// and grown, the rest of the file untouched). `None`: `dir` is in the block already.
pub fn with_path_block(profile: &str, dir: &Path, home: &Path, fish: bool) -> Option<String> {
    let shown = shell_dir(dir, home);
    let line = if fish { format!("fish_add_path \"{shown}\"") } else { format!("export PATH=\"{shown}:$PATH\"") };
    match (profile.find(BLOCK_BEGIN), profile.find(BLOCK_END)) {
        (Some(begin), Some(end)) if begin < end => {
            let block = profile.get(begin..end).unwrap_or_default();
            if block.lines().any(|l| l.trim() == line) {
                return None;
            }
            let (before, after) = profile.split_at(end);
            Some(format!("{}{line}\n{after}", if before.ends_with('\n') { before.to_owned() } else { format!("{before}\n") }))
        }
        _ => {
            let mut text = profile.to_owned();
            if !text.is_empty() && !text.ends_with('\n') {
                text.push('\n');
            }
            text.push_str(&format!("\n{BLOCK_BEGIN}\n{line}\n{BLOCK_END}\n"));
            Some(text)
        }
    }
}

/// The `PATH` a new terminal of `shell` has: asked from an interactive login shell (it reads the
/// profiles), between markers so a profile's own output does not mix in.
pub fn shell_path(shell: &str) -> Option<String> {
    let mut child = craftcrew_proto::process::command(shell)
        .args(["-ilc", "printf '__CRAFTCREW_PATH__%s__END__' \"$PATH\""])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if started.elapsed() < Duration::from_secs(15) => std::thread::sleep(Duration::from_millis(50)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
    let mut out = String::new();
    child.stdout.take()?.read_to_string(&mut out).ok()?;
    parse_shell_path(&out)
}

/// The `PATH` between [`shell_path`]'s markers.
pub fn parse_shell_path(out: &str) -> Option<String> {
    let start = out.rfind("__CRAFTCREW_PATH__")? + "__CRAFTCREW_PATH__".len();
    let rest = out.get(start..)?;
    rest.find("__END__").and_then(|end| rest.get(..end)).map(str::to_owned)
}

/// Whether `dir` is one of `path`'s folders.
pub fn path_has(path: &str, dir: &Path, windows: bool) -> bool {
    let sep = if windows { ';' } else { ':' };
    let want = dir.display().to_string();
    let norm = |s: &str| {
        let s = s.trim().trim_end_matches(['/', '\\']).to_owned();
        if windows { s.to_lowercase() } else { s }
    };
    path.split(sep).any(|p| norm(p) == norm(&want))
}

/// Make sure a new terminal finds programs in `dir`: nothing when its shell's `PATH` has it,
/// else CraftCrew's block in the profile. What was done, for people (`None`: nothing to do).
pub fn ensure_on_shell_path(dir: &Path, home: &Path, shell: &str, macos: bool) -> Result<Option<String>, String> {
    if shell_path(shell).is_some_and(|p| path_has(&p, dir, false)) {
        return Ok(None);
    }
    let profile = profile_for(shell, home, macos);
    let fish = profile.extension().is_some_and(|e| e == "fish");
    let text = std::fs::read_to_string(&profile).unwrap_or_default();
    let Some(new) = with_path_block(&text, dir, home, fish) else { return Ok(None) };
    if let Some(parent) = profile.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    std::fs::write(&profile, new).map_err(|e| format!("{}: {e}", profile.display()))?;
    Ok(Some(format!("added {} to PATH in {}", shell_dir(dir, home), profile.display())))
}

// ---- PATH on Windows ---------------------------------------------------------------------------

/// The PowerShell that adds `dir` to the user's `Path` (`HKCU\Environment`) unless it is there,
/// printing `added` or `already`. `SetEnvironmentVariable` tells running programs (Explorer, so new
/// terminals) about the change.
pub fn windows_path_script(dir: &Path) -> String {
    let dir = dir.display().to_string().replace('\'', "''");
    format!(
        "$d = '{dir}'; $p = [Environment]::GetEnvironmentVariable('Path', 'User'); \
         $parts = @(); if ($p) {{ $parts = $p.Split(';') | Where-Object {{ $_ -ne '' }} }}; \
         if ($parts | Where-Object {{ $_.TrimEnd('\\') -ieq $d.TrimEnd('\\') }}) {{ 'already' }} \
         else {{ [Environment]::SetEnvironmentVariable('Path', (($parts + $d) -join ';'), 'User'); 'added' }}"
    )
}

/// Make sure a new terminal on Windows finds programs in `dir` (the user's `Path`).
pub fn ensure_on_windows_path(dir: &Path) -> Result<Option<String>, String> {
    let (powershell, _) = installer_command(AgentKind::Claude, true);
    let out = craftcrew_proto::process::command(&powershell)
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", &windows_path_script(dir)])
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("cannot run {powershell}: {e}"))?;
    let said = String::from_utf8_lossy(&out.stdout);
    if !out.status.success() {
        return Err(format!("the user's Path was not changed: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    Ok(said.contains("added").then(|| format!("added {} to your user Path (new terminals see it)", dir.display())))
}

/// The folder a found CLI should be reached through: the folder of the link itself (`~/.local/bin`
/// for Claude's `~/.local/bin/claude` → `~/.local/share/claude/versions/…`), not its target.
pub fn command_dir(found: &Path) -> Option<PathBuf> {
    found.parent().map(Path::to_path_buf)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_makers_installers() {
        assert_eq!(installer_url(AgentKind::Claude, false), "https://claude.ai/install.sh");
        assert_eq!(installer_url(AgentKind::Gemini, true), "https://antigravity.google/cli/install.ps1");
        let (program, args) = installer_command(AgentKind::Codex, false);
        assert_eq!(
            (program.as_str(), args.last().map(String::as_str)),
            ("/bin/bash", Some("set -o pipefail; curl -fsSL https://chatgpt.com/codex/install.sh | sh"))
        );
        let (_, args) = installer_command(AgentKind::Claude, true);
        assert_eq!(args.last().map(String::as_str), Some("irm https://claude.ai/install.ps1 | iex"));
        assert!(args.contains(&"Bypass".to_owned()));
        assert_eq!(sign_in_args(AgentKind::Claude), ["auth", "login"]);
        assert_eq!(tail("a\n\nb\nc\n", 2), "b\nc");
    }

    #[test]
    fn profiles_and_the_block() {
        let home = Path::new("/Users/ana");
        assert_eq!(profile_for("/bin/zsh", home, true), home.join(".zshrc"));
        assert_eq!(profile_for("/bin/bash", home, true), home.join(".bash_profile"));
        assert_eq!(profile_for("/usr/bin/bash", home, false), home.join(".bashrc"));
        assert_eq!(profile_for("/opt/homebrew/bin/fish", home, true), home.join(".config/fish/config.fish"));
        assert_eq!(profile_for("/bin/ksh", home, true), home.join(".profile"));

        let local = home.join(".local/bin");
        let first = with_path_block("alias ll='ls -l'", &local, home, false).unwrap();
        assert_eq!(first, format!("alias ll='ls -l'\n\n{BLOCK_BEGIN}\nexport PATH=\"$HOME/.local/bin:$PATH\"\n{BLOCK_END}\n"));
        assert_eq!(with_path_block(&first, &local, home, false), None, "already there");
        let second = with_path_block(&first, Path::new("/opt/tools/bin"), home, false).unwrap();
        assert!(second.contains("export PATH=\"$HOME/.local/bin:$PATH\"\nexport PATH=\"/opt/tools/bin:$PATH\"\n# <<<"), "{second}");
        assert_eq!(second.matches(BLOCK_BEGIN).count(), 1, "one block");
        assert!(with_path_block("", &local, home, true).unwrap().contains("fish_add_path \"$HOME/.local/bin\""));
    }

    #[test]
    fn paths() {
        assert_eq!(parse_shell_path("Welcome!\n__CRAFTCREW_PATH__/a:/b__END__").as_deref(), Some("/a:/b"));
        assert_eq!(parse_shell_path("nothing"), None);
        assert!(path_has("/usr/bin:/Users/ana/.local/bin/:/bin", Path::new("/Users/ana/.local/bin"), false));
        assert!(!path_has("/usr/bin:/bin", Path::new("/Users/ana/.local/bin"), false));
        assert!(path_has(r"C:\Windows;c:\users\ana\.local\bin\", Path::new(r"C:\Users\Ana\.local\bin"), true));
        let script = windows_path_script(Path::new(r"C:\Users\O'Neil\.local\bin"));
        assert!(script.contains(r"$d = 'C:\Users\O''Neil\.local\bin'"), "{script}");
        assert_eq!(command_dir(Path::new("/Users/ana/.local/bin/claude")), Some(PathBuf::from("/Users/ana/.local/bin")));
    }

    #[cfg(unix)]
    #[test]
    fn an_installer_runs_with_its_output_kept() {
        let tmp = tempfile::tempdir().unwrap();
        let log = tmp.path().join("logs/claude-install.log");
        let ok = run_installer(
            "/bin/sh",
            &["-c".into(), "echo installing; echo \"$WHO\" >&2".into()],
            &[("WHO".into(), "ana".into())],
            &log,
            Duration::from_secs(10),
        )
        .unwrap();
        assert!(ok.success);
        assert_eq!(ok.output, "installing\nana\n");
        let failed = run_installer("/bin/sh", &["-c".into(), "echo no network; exit 3".into()], &[], &log, Duration::from_secs(10)).unwrap();
        assert!(!failed.success);
        let slow = run_installer("/bin/sh", &["-c".into(), "sleep 5".into()], &[], &log, Duration::from_millis(300)).unwrap_err();
        assert!(slow.contains("did not finish"), "{slow}");
    }
}
