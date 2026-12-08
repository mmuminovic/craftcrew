//! `agents.install` and `agents.sign_in`: an agent CLI installed with one click and opened for its
//! sign-in (`craftcrew_agents::install`). The installer is the maker's own; CraftCrew adds only the
//! folder to `PATH` when a new terminal would not find the CLI, and never signs in for the user:
//! the sign-in runs in a terminal window the user sees.

use std::path::Path;

use craftcrew_agents::auth;
use craftcrew_agents::install::{self as agent_install, INSTALL_TIMEOUT};
use craftcrew_core::paths::Dir;
use craftcrew_core::repo::insert_audit;
use craftcrew_proto::AgentKind;
use craftcrew_proto::ipc::{AgentInstall, AgentSignIn};
use serde_json::json;

use crate::Daemon;

/// The user's login shell: `SHELL`, else the system's usual one.
fn login_shell() -> String {
    std::env::var("SHELL")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| if cfg!(target_os = "macos") { "/bin/zsh".into() } else { "/bin/bash".into() })
}

/// Install `agent`'s CLI unless it is there, make sure a new terminal finds it, and say how it is
/// signed in.
pub fn install(d: &Daemon, agent: AgentKind) -> Result<AgentInstall, String> {
    let name = auth::bin_name(agent);
    let home = std::env::home_dir().ok_or("the home folder is not known")?;
    let mut installed = false;
    let mut log_path = None;
    if auth::locate(agent).is_none() {
        let log = d.paths.ensure(Dir::Logs).map_err(|e| e.to_string())?.join("agents").join(format!("{name}-install.log"));
        let (program, args) = agent_install::installer_command(agent, cfg!(windows));
        log::info!("agents.install {agent}: {program} {}", args.join(" "));
        // The installers pick the profile by `SHELL` and need `HOME`; a daemon started from the
        // Dock may have neither.
        let env = [("SHELL".to_owned(), login_shell()), ("HOME".to_owned(), home.display().to_string())];
        let ran = agent_install::run_installer(&program, &args, &env, &log, INSTALL_TIMEOUT)?;
        installed = true;
        log_path = Some(log.display().to_string());
        let audit = json!({"agent": agent, "command": format!("{program} {}", args.join(" ")), "success": ran.success, "log": log});
        if let Err(e) = d.db.with(|c| insert_audit(c, "agent_install", None, &audit)) {
            log::warn!("agents.install: the audit row was not written: {e}");
        }
        if !ran.success {
            return Err(format!("the {name} installer failed (its output: {}):\n{}", log.display(), agent_install::tail(&ran.output, 8)));
        }
    }
    let found = auth::locate(agent).ok_or_else(|| {
        format!("the installer finished, but `{name}` is not where CraftCrew looks for it; its output: {}", log_path.as_deref().unwrap_or("-"))
    })?;
    let dir = agent_install::command_dir(&found).ok_or("the CLI has no folder")?;
    let path_change = if cfg!(windows) {
        agent_install::ensure_on_windows_path(&dir)?
    } else {
        agent_install::ensure_on_shell_path(&dir, &home, &login_shell(), cfg!(target_os = "macos"))?
    };
    if let Some(change) = &path_change {
        log::info!("agents.install {agent}: {change}");
    }
    Ok(AgentInstall { agent, installed, path_change, log: log_path, status: auth::check(agent) })
}

/// Open a terminal running `agent`'s sign-in (`claude auth login`, `codex login`, `agy`).
pub fn sign_in(agent: AgentKind) -> Result<AgentSignIn, String> {
    let name = auth::bin_name(agent);
    let found = auth::locate(agent).ok_or_else(|| format!("`{name}` is not installed: install it first"))?;
    let args = agent_install::sign_in_args(agent);
    let command = std::iter::once(quote(&found)).chain(args.iter().map(|a| (*a).to_owned())).collect::<Vec<_>>().join(" ");
    let opened = open_terminal(&found, args, &command);
    if let Err(e) = &opened {
        log::warn!("agents.sign_in {agent}: no terminal was opened: {e}");
    }
    Ok(AgentSignIn { agent, command, opened: opened.is_ok() })
}

/// `path` as a shell (or cmd) reads it: quoted when it has a space.
fn quote(path: &Path) -> String {
    let text = path.display().to_string();
    if !text.contains([' ', '\'', '"']) {
        return text;
    }
    if cfg!(windows) { format!("\"{text}\"") } else { format!("'{}'", text.replace('\'', r"'\''")) }
}

#[cfg(target_os = "macos")]
pub(crate) fn open_terminal(_program: &Path, _args: &[&str], command: &str) -> Result<(), String> {
    // Terminal.app runs it in a new window, in the user's own shell.
    let script = command.replace('\\', "\\\\").replace('"', "\\\"");
    let out = craftcrew_proto::process::command("/usr/bin/osascript")
        .args(["-e", "tell application \"Terminal\"", "-e", "activate", "-e", &format!("do script \"{script}\""), "-e", "end tell"])
        .output()
        .map_err(|e| format!("osascript: {e}"))?;
    if out.status.success() { Ok(()) } else { Err(String::from_utf8_lossy(&out.stderr).trim().to_owned()) }
}

#[cfg(windows)]
fn open_terminal(program: &Path, args: &[&str], _command: &str) -> Result<(), String> {
    use std::os::windows::process::CommandExt as _;
    // `start` gives the sign-in a console window of its own, which stays open (`cmd /k`).
    let line = format!("/c start \"Sign in\" cmd /k \"\"{}\" {}\"", program.display(), args.join(" "));
    let status = craftcrew_proto::process::command("cmd").raw_arg(line).status().map_err(|e| format!("cmd: {e}"))?;
    if status.success() { Ok(()) } else { Err(format!("cmd ended with {status}")) }
}

#[cfg(all(unix, not(target_os = "macos")))]
pub(crate) fn open_terminal(_program: &Path, _args: &[&str], command: &str) -> Result<(), String> {
    for terminal in ["x-terminal-emulator", "gnome-terminal", "konsole", "xterm"] {
        let mut cmd = craftcrew_proto::process::command(terminal);
        if terminal == "gnome-terminal" {
            cmd.args(["--", "sh", "-c", &format!("{command}; exec \"$SHELL\"")]);
        } else {
            cmd.args(["-e", "sh", "-c", &format!("{command}; exec \"$SHELL\"")]);
        }
        if cmd.spawn().is_ok() {
            return Ok(());
        }
    }
    Err("no terminal program was found".into())
}
