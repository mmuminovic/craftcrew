//! Starting an agent process: the one place where `claude` / `codex` are spawned.
//!
//! - No shell: the binary is executed directly with its arguments.
//! - `env_clear()`, then exactly the environment from [`build_agent_env`] (the user's minus API
//!   keys, plus [`SpawnOptions::extra_env`]).
//! - Its own process group (`process_group(0)`), so the agent and everything it starts (MCP
//!   servers, tools) can be stopped together with [`AgentProcess::signal_group`]. On Windows the
//!   group is the process tree and the tools are `taskkill` and `tasklist`
//!   ([`signal_process_group`], [`group_exists`]); nothing there has run on a real Windows yet.
//! - stdout and stderr are pipes; stdin as [`AgentStdin`] says.
//! - A binary named `codex` always gets [`CODEX_FORCE_CHATGPT_ARGS`] first.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use crate::env::{build_agent_env, process_env};

/// Global Codex options that refuse any login except ChatGPT, so an API key can never be used
/// even if one reached Codex some other way.
///
/// Checked against the installed Codex (codex-cli 0.162.1, 2026-10-12), without spending the
/// subscription:
/// - `codex -c forced_login_method="chatgpt" login status` → "Logged in using ChatGPT", exit 0;
/// - `codex -c forced_login_method="api" login status` → "Not logged in", exit 1 (the option is
///   honoured);
/// - `codex -c forced_login_method="bogus" login status` → "unknown variant `bogus`, expected
///   `chatgpt` or `api` in `forced_login_method`", exit 1 (the key is known to this version);
/// - `codex --strict-config … login status` → "`--strict-config` is not supported for `codex
///   login`" (`--strict-config` exists only on `codex exec`, so it is not part of these args).
///
/// The value is TOML (`-c` parses it), hence the quotes inside the argument.
pub const CODEX_FORCE_CHATGPT_ARGS: [&str; 2] = ["-c", "forced_login_method=\"chatgpt\""];

const CODEX_FORCE_CHATGPT_KEY: &str = "forced_login_method=";

/// What the agent reads on stdin.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum AgentStdin {
    /// Nothing (`/dev/null`).
    #[default]
    Null,
    /// A pipe the caller writes to: [`AgentProcess::child`]`.stdin`.
    Piped,
    /// These bytes, written by a background thread; then stdin is closed.
    Bytes(Vec<u8>),
}

#[derive(Debug, Clone, Default)]
pub struct SpawnOptions {
    /// Working directory (`~/CraftCrew/tasks/<id>/`); `None` keeps CraftCrew's.
    pub cwd: Option<PathBuf>,
    pub stdin: AgentStdin,
    /// Laid over the user's environment; removed variables stay removed.
    pub extra_env: Vec<(String, String)>,
}

#[derive(Debug, thiserror::Error)]
pub enum SpawnError {
    #[error("cannot start the agent {}: {source}", bin.display())]
    Spawn { bin: PathBuf, source: std::io::Error },
    #[error("cannot start a thread for the agent's input: {0}")]
    StdinThread(std::io::Error),
}

/// A running agent. Its pid is also its process group id.
#[derive(Debug)]
pub struct AgentProcess {
    pub child: Child,
    /// The arguments it was started with (after [`CODEX_FORCE_CHATGPT_ARGS`] were added).
    pub args: Vec<String>,
    /// Names of the variables left out of its environment (never their values).
    pub removed_env: Vec<String>,
}

impl AgentProcess {
    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    /// Sends `signal` to the agent's whole process group (the agent and everything it started).
    pub fn signal_group(&self, signal: GroupSignal) -> std::io::Result<()> {
        signal_process_group(self.pid(), signal)
    }
}

/// What to send a process group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupSignal {
    /// SIGINT (Ctrl-C).
    Interrupt,
    /// SIGTERM.
    Terminate,
    /// SIGKILL.
    Kill,
}

/// Send `signal` to the process group led by `pid`. Windows has no signals: `taskkill /T` asks the
/// process tree to close, and with [`GroupSignal::Kill`] ends it (`/F`).
///
/// An error of kind [`std::io::ErrorKind::NotFound`] means there is no such group (it is gone);
/// any other error means the signal could not be delivered while the group may still be there.
/// On Windows that is the usual answer to a soft `taskkill` for a console program, which has no
/// window to close ("This process can only be terminated forcefully (with /F option)"): the
/// caller must go on to [`GroupSignal::Kill`], as [`crate::run`]'s escalation does.
pub fn signal_process_group(pid: u32, signal: GroupSignal) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use rustix::process::Signal;
        let group = i32::try_from(pid)
            .ok()
            .and_then(rustix::process::Pid::from_raw)
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidInput, "invalid agent pid"))?;
        let signal = match signal {
            GroupSignal::Interrupt => Signal::INT,
            GroupSignal::Terminate => Signal::TERM,
            GroupSignal::Kill => Signal::KILL,
        };
        rustix::process::kill_process_group(group, signal).map_err(|e| match e {
            rustix::io::Errno::SRCH => std::io::Error::new(std::io::ErrorKind::NotFound, "no such process group"),
            other => std::io::Error::from(other),
        })
    }
    #[cfg(windows)]
    {
        let pid = pid.to_string();
        let out = craftcrew_proto::process::command("taskkill").args(taskkill_args(&pid, signal)).stdin(Stdio::null()).output()?;
        taskkill_result(out.status.code(), &String::from_utf8_lossy(&out.stderr))
    }
}

/// `taskkill`'s arguments for `signal`: the whole tree of `pid`, by force only for
/// [`GroupSignal::Kill`].
#[cfg(any(windows, test))]
fn taskkill_args(pid: &str, signal: GroupSignal) -> Vec<&str> {
    let mut args = vec!["/T", "/PID", pid];
    if signal == GroupSignal::Kill {
        args.insert(0, "/F");
    }
    args
}

/// `taskkill`'s exit code for "ERROR: The process "<pid>" not found.".
#[cfg(any(windows, test))]
const TASKKILL_NOT_FOUND: i32 = 128;

/// What `taskkill` said, as [`signal_process_group`]'s result: exit 0 is delivered, exit 128 is
/// "no such process" ([`std::io::ErrorKind::NotFound`]), anything else is a failure with its
/// stderr (a console program asked to close without `/F`, access denied).
#[cfg(any(windows, test))]
fn taskkill_result(code: Option<i32>, stderr: &str) -> std::io::Result<()> {
    match code {
        Some(0) => Ok(()),
        Some(TASKKILL_NOT_FOUND) => Err(std::io::Error::new(std::io::ErrorKind::NotFound, "no such process")),
        _ => Err(std::io::Error::other(format!("taskkill: {}", stderr.trim()))),
    }
}

/// Whether the process group led by `pid` still has a process. On Windows: whether the process
/// `pid` itself is still listed by `tasklist` (its children cannot be asked about once it is
/// gone); when `tasklist` cannot be run the answer is `true`, so a caller that is stopping the
/// group goes on to end it by force rather than take it for gone.
pub fn group_exists(pid: u32) -> bool {
    #[cfg(unix)]
    {
        i32::try_from(pid).ok().and_then(rustix::process::Pid::from_raw).is_some_and(|g| rustix::process::test_kill_process_group(g).is_ok())
    }
    #[cfg(windows)]
    {
        let filter = format!("PID eq {pid}");
        match craftcrew_proto::process::command("tasklist").args(["/FI", filter.as_str(), "/FO", "CSV", "/NH"]).stdin(Stdio::null()).output() {
            Ok(out) if out.status.success() => tasklist_has(&String::from_utf8_lossy(&out.stdout), pid),
            _ => true,
        }
    }
}

/// Whether `tasklist /FO CSV /NH` output lists the process `pid`: a line
/// `"image.exe","<pid>","Console","1","12,345 K"`. With no such process it prints one line of
/// text instead ("INFO: No tasks are running which match the specified criteria.", in the
/// system's language).
#[cfg(any(windows, test))]
fn tasklist_has(output: &str, pid: u32) -> bool {
    let pid = pid.to_string();
    output.lines().any(|line| line.split(',').nth(1).is_some_and(|field| field.trim().trim_matches('"') == pid))
}

/// Put `command` in a process group of its own (Unix `setpgid`, Windows `CREATE_NEW_PROCESS_GROUP`).
fn own_process_group(command: &mut Command) -> &mut Command {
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

/// Starts the agent `bin` with `args` (see the module docs for how).
pub fn spawn_agent_process(bin: &Path, args: &[String], options: SpawnOptions) -> Result<AgentProcess, SpawnError> {
    spawn_with_base(bin, args, options, process_env())
}

/// The variable a task's agent is started with: the task's id (`extra_env` of the task's run).
/// `craftcrew` started by the agent reads it and says in `hello` whose it is; the daemon then
/// lets it decide no approval and change no setting unless the task runs in Dangerous mode.
pub const TASK_VAR: &str = craftcrew_proto::ipc::TASK_VAR;

/// [`spawn_agent_process`] with an explicit base environment instead of this process's.
fn spawn_with_base(bin: &Path, args: &[String], options: SpawnOptions, base: Vec<(String, String)>) -> Result<AgentProcess, SpawnError> {
    // Only the task's own id reaches its agent, never one CraftCrew itself was started under.
    let base = base.into_iter().filter(|(name, _)| name != TASK_VAR);
    let (env, removed_env) = build_agent_env(base, &options.extra_env);
    if !removed_env.is_empty() {
        log::warn!("agent {}: removed from the environment (billing goes through the subscription): {}", bin.display(), removed_env.join(", "));
    }
    let args = agent_args(bin, args);

    let mut command = craftcrew_proto::process::command(bin);
    own_process_group(command.args(&args).env_clear().envs(env)).stdout(Stdio::piped()).stderr(Stdio::piped());
    command.stdin(match options.stdin {
        AgentStdin::Null => Stdio::null(),
        AgentStdin::Piped | AgentStdin::Bytes(_) => Stdio::piped(),
    });
    if let Some(cwd) = &options.cwd {
        command.current_dir(cwd);
    }
    let mut child = command.spawn().map_err(|source| SpawnError::Spawn { bin: bin.to_owned(), source })?;

    if let AgentStdin::Bytes(bytes) = options.stdin
        && let Some(mut stdin) = child.stdin.take()
    {
        let writer = std::thread::Builder::new().name("agent-stdin".into()).spawn(move || {
            // The agent may exit before reading everything; that shows up in its exit status.
            if let Err(e) = stdin.write_all(&bytes) {
                log::debug!("the agent's input was not fully written: {e}");
            }
        });
        if let Err(e) = writer {
            let _ = child.kill();
            let _ = child.wait();
            return Err(SpawnError::StdinThread(e));
        }
    }
    Ok(AgentProcess { child, args, removed_env })
}

/// What a CLI that was run to its end left ([`run_to_end`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finished {
    /// The arguments it really got.
    pub args: Vec<String>,
    /// Names of the variables left out of its environment.
    pub removed_env: Vec<String>,
    /// It ended by itself with exit code 0.
    pub success: bool,
    /// How it ended, for people ("exit status: 1", "signal: 9 (SIGKILL)").
    pub status: String,
    pub stdout: String,
    pub stderr: String,
    /// It was ended at the time limit.
    pub timed_out: bool,
    /// It was ended because `stop` said so.
    pub stopped: bool,
    pub took: std::time::Duration,
}

fn read_all(pipe: Option<impl std::io::Read + Send + 'static>) -> Option<std::thread::JoinHandle<String>> {
    std::thread::Builder::new()
        .name("agent-output".into())
        .spawn(move || {
            let mut bytes = Vec::new();
            if let Some(mut pipe) = pipe {
                let _ = pipe.read_to_end(&mut bytes);
            }
            String::from_utf8_lossy(&bytes).into_owned()
        })
        .ok()
}

/// Starts `bin` like [`spawn_agent_process`] and waits for its end, keeping everything it prints:
/// for a short run whose output is read afterwards (one picture from an agent's image tool), not
/// for a task (that is [`crate::run::run_adapter`]). At `limit`, or as soon as `stop` says so (it
/// is asked about ten times a second), the whole process group is ended.
pub fn run_to_end(
    bin: &Path,
    args: &[String],
    options: SpawnOptions,
    limit: std::time::Duration,
    stop: &dyn Fn() -> bool,
) -> Result<Finished, SpawnError> {
    let started = std::time::Instant::now();
    let mut p = spawn_agent_process(bin, args, options)?;
    let out = read_all(p.child.stdout.take());
    let err = read_all(p.child.stderr.take());
    let (mut timed_out, mut stopped) = (false, false);
    let ended = loop {
        match p.child.try_wait() {
            Ok(Some(status)) => break Ok(status),
            Ok(None) => {
                timed_out = started.elapsed() >= limit;
                stopped = !timed_out && stop();
                if timed_out || stopped {
                    let _ = p.signal_group(GroupSignal::Kill);
                    let _ = p.child.kill();
                    break p.child.wait();
                }
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            Err(e) => {
                let _ = p.signal_group(GroupSignal::Kill);
                let _ = p.child.kill();
                break Err(e);
            }
        }
    };
    let text = |reader: Option<std::thread::JoinHandle<String>>| reader.and_then(|r| r.join().ok()).unwrap_or_default();
    Ok(Finished {
        args: p.args.clone(),
        removed_env: p.removed_env.clone(),
        success: !timed_out && !stopped && ended.as_ref().is_ok_and(std::process::ExitStatus::success),
        status: ended.map_or_else(|e| format!("could not be waited for: {e}"), |s| s.to_string()),
        stdout: text(out),
        stderr: text(err),
        timed_out,
        stopped,
        took: started.elapsed(),
    })
}

/// `PATH=<folder of bin>:<this process's PATH>`: a Node CLI (`#!/usr/bin/env node`) found outside
/// `PATH` (nvm, `~/.local/bin`) needs its own folder there. `None` for a bare name.
pub fn path_with_bin_dir(bin: &Path) -> Option<(String, String)> {
    let dir = bin.parent().filter(|d| !d.as_os_str().is_empty())?;
    let mut dirs = vec![dir.to_owned()];
    dirs.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()));
    let path = std::env::join_paths(dirs).ok()?;
    Some(("PATH".to_owned(), path.to_string_lossy().into_owned()))
}

/// `path` with the folder of `bin` in front (once): the `PATH` an agent CLI is started with when
/// the caller gives one.
pub fn path_with_dir_first(bin: &Path, path: &str) -> String {
    let Some(dir) = bin.parent().filter(|d| !d.as_os_str().is_empty()) else { return path.to_owned() };
    let mut dirs = vec![dir.to_owned()];
    dirs.extend(std::env::split_paths(path).filter(|d| d != dir));
    std::env::join_paths(dirs).map_or_else(|_| path.to_owned(), |p| p.to_string_lossy().into_owned())
}

/// The binary is Codex: `codex`, on Windows also `codex.cmd` / `codex.exe` (`PATHEXT`).
fn is_codex(bin: &Path) -> bool {
    let program = |ext: &std::ffi::OsStr| ["exe", "cmd", "bat", "com"].iter().any(|e| ext.eq_ignore_ascii_case(e));
    bin.file_name().is_some_and(|name| name == "codex") || (bin.file_stem().is_some_and(|s| s == "codex") && bin.extension().is_some_and(program))
}

/// `args` as Codex must get them: [`CODEX_FORCE_CHATGPT_ARGS`] first, and any other
/// `forced_login_method` setting dropped (`-c`/`--config <v>`, `--config=<v>`). Other binaries'
/// arguments are returned unchanged.
pub fn agent_args(bin: &Path, args: &[String]) -> Vec<String> {
    if !is_codex(bin) {
        return args.to_vec();
    }
    let sets_login = |value: &str| value.trim_start().starts_with(CODEX_FORCE_CHATGPT_KEY);
    let mut out: Vec<String> = CODEX_FORCE_CHATGPT_ARGS.iter().map(|s| (*s).to_owned()).collect();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if (arg == "-c" || arg == "--config") && iter.as_slice().first().is_some_and(|v| sets_login(v)) {
            iter.next();
        } else if !arg.strip_prefix("--config=").is_some_and(sets_login) {
            out.push(arg.clone());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use std::io::Read as _;
    use std::time::{Duration, Instant};

    use super::*;

    #[test]
    fn a_given_path_keeps_the_cli_folder_first() {
        let path = path_with_dir_first(Path::new("/opt/node/bin/claude"), "/opt/homebrew/opt/ffmpeg-full/bin:/opt/node/bin:/usr/bin");
        assert_eq!(path, "/opt/node/bin:/opt/homebrew/opt/ffmpeg-full/bin:/usr/bin");
    }

    #[test]
    fn codex_by_its_name_on_every_platform() {
        for codex in ["/x/codex", "codex", "C:/npm/codex.cmd", "C:/npm/codex.EXE"] {
            assert!(is_codex(Path::new(codex)), "{codex}");
        }
        for other in ["/x/claude", "/x/codex.js", "/x/codex-cli", "codex.cmd.bak"] {
            assert!(!is_codex(Path::new(other)), "{other}");
        }
    }

    fn strings(s: &[&str]) -> Vec<String> {
        s.iter().map(|s| (*s).to_owned()).collect()
    }

    fn output(mut p: AgentProcess) -> String {
        let mut out = String::new();
        p.child.stdout.take().unwrap().read_to_string(&mut out).unwrap();
        assert!(p.child.wait().unwrap().success());
        out
    }

    #[test]
    fn the_agent_sees_only_the_cleaned_environment() {
        let base =
            strings(&["PATH", "/usr/bin:/bin", "HOME", "/Users/x", "ANTHROPIC_API_KEY", "sk-ant", "ANTHROPIC_MODEL", "opus", TASK_VAR, "another"])
                .chunks(2)
                .map(|kv| (kv[0].clone(), kv[1].clone()))
                .collect();
        let opts = SpawnOptions { extra_env: vec![("OPENAI_API_KEY".into(), "sk".into()), (TASK_VAR.into(), "7".into())], ..Default::default() };
        let p = spawn_with_base(Path::new("/usr/bin/env"), &[], opts, base).unwrap();
        assert_eq!(p.removed_env, ["ANTHROPIC_API_KEY", "OPENAI_API_KEY"]);
        let mut lines: Vec<String> = output(p).lines().map(str::to_owned).collect();
        lines.sort();
        // Nothing of this test process's own environment (e.g. CARGO, USER) leaks through.
        assert_eq!(lines, ["ANTHROPIC_MODEL=opus", "CRAFTCREW_TASK=7", "HOME=/Users/x", "PATH=/usr/bin:/bin"]);
    }

    #[test]
    fn the_real_environment_is_cleaned_too() {
        let p = spawn_agent_process(Path::new("/usr/bin/env"), &[], SpawnOptions::default()).unwrap();
        let out = output(p);
        assert!(out.lines().any(|l| l.starts_with("PATH=")));
        assert!(!out.lines().any(|l| l.split('=').next().is_some_and(crate::env::is_removed)));
    }

    #[test]
    fn runs_in_its_own_process_group_without_a_shell() {
        let p = spawn_agent_process(Path::new("/bin/sleep"), &strings(&["30"]), SpawnOptions::default()).unwrap();
        let pid = rustix::process::Pid::from_raw(i32::try_from(p.pid()).unwrap()).unwrap();
        assert_eq!(rustix::process::getpgid(Some(pid)).unwrap(), pid);
        assert_ne!(rustix::process::getpgid(None).unwrap(), pid);
        p.signal_group(GroupSignal::Kill).unwrap();
        let mut child = p.child;
        let started = Instant::now();
        while child.try_wait().unwrap().is_none() {
            assert!(started.elapsed() < Duration::from_secs(5), "the group was not killed");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    #[test]
    fn arguments_are_not_interpreted_by_a_shell() {
        let p = spawn_agent_process(Path::new("/bin/echo"), &strings(&["$HOME", "a;b", "*"]), SpawnOptions::default()).unwrap();
        assert_eq!(output(p), "$HOME a;b *\n");
    }

    #[test]
    fn stdin_bytes_and_cwd() {
        let dir = tempfile::tempdir().unwrap();
        let opts = SpawnOptions { stdin: AgentStdin::Bytes(b"hello".to_vec()), ..Default::default() };
        assert_eq!(output(spawn_agent_process(Path::new("/bin/cat"), &[], opts).unwrap()), "hello");
        let opts = SpawnOptions { cwd: Some(dir.path().to_owned()), ..Default::default() };
        let out = output(spawn_agent_process(Path::new("/bin/pwd"), &strings(&["-P"]), opts).unwrap());
        assert_eq!(Path::new(out.trim()), dir.path().canonicalize().unwrap());
    }

    #[test]
    fn a_missing_binary_is_an_error() {
        let err = spawn_agent_process(Path::new("/nonexistent/claude"), &[], SpawnOptions::default()).unwrap_err();
        assert!(err.to_string().contains("/nonexistent/claude"), "{err}");
    }

    #[test]
    fn codex_always_gets_the_chatgpt_login() {
        let codex = Path::new("/opt/bin/codex");
        let forced = ["-c", "forced_login_method=\"chatgpt\""];
        assert_eq!(agent_args(codex, &strings(&["exec", "hi"])), strings(&[forced[0], forced[1], "exec", "hi"]));
        // Already there: not repeated.
        assert_eq!(agent_args(codex, &strings(&["exec", "-c", forced[1], "hi"])), strings(&[forced[0], forced[1], "exec", "hi"]));
        // Any other login method is dropped, in every spelling.
        assert_eq!(
            agent_args(
                codex,
                &strings(&[
                    "-c",
                    "forced_login_method=\"api\"",
                    "-c",
                    "model=\"o3\"",
                    "--config",
                    "forced_login_method=api",
                    "--config=forced_login_method=api",
                    "exec"
                ])
            ),
            strings(&[forced[0], forced[1], "-c", "model=\"o3\"", "exec"])
        );
        // Claude is left alone.
        assert_eq!(agent_args(Path::new("/x/claude"), &strings(&["-p", "hi"])), strings(&["-p", "hi"]));
    }

    #[test]
    #[cfg_attr(
        not(target_os = "macos"),
        ignore = "macOS only: skipped on Linux by name before (.stepnotch/ci-linux.sh); why it fails there is not recorded"
    )]
    fn a_binary_named_codex_is_started_with_the_chatgpt_login() {
        let dir = tempfile::tempdir().unwrap();
        let codex = dir.path().join("codex");
        std::os::unix::fs::symlink("/bin/echo", &codex).unwrap();
        let p = spawn_agent_process(&codex, &strings(&["login", "status"]), SpawnOptions::default()).unwrap();
        assert_eq!(output(p), "-c forced_login_method=\"chatgpt\" login status\n");
    }

    /// What `taskkill` and `tasklist` answer on Windows, read on any platform.
    #[test]
    fn windows_answers_are_read_as_gone_failed_or_there() {
        assert_eq!(taskkill_args("4242", GroupSignal::Interrupt), ["/T", "/PID", "4242"]);
        assert_eq!(taskkill_args("4242", GroupSignal::Terminate), ["/T", "/PID", "4242"]);
        assert_eq!(taskkill_args("4242", GroupSignal::Kill), ["/F", "/T", "/PID", "4242"]);
        assert!(taskkill_result(Some(0), "").is_ok());
        let gone = taskkill_result(Some(128), "ERROR: The process \"4242\" not found.\r\n").unwrap_err();
        assert_eq!(gone.kind(), std::io::ErrorKind::NotFound);
        // A console program has no window to close: not gone, and the caller must use force.
        let soft = "ERROR: The process with PID 4242 (child process of PID 1) could not be terminated.\r\nReason: This process can only be terminated forcefully (with /F option).\r\n";
        let failed = taskkill_result(Some(1), soft).unwrap_err();
        assert_ne!(failed.kind(), std::io::ErrorKind::NotFound);
        assert!(failed.to_string().contains("terminated forcefully"), "{failed}");
        assert_ne!(taskkill_result(None, "").unwrap_err().kind(), std::io::ErrorKind::NotFound);

        let listed = "\"claude.exe\",\"4242\",\"Console\",\"1\",\"212,344 K\"\r\n";
        assert!(tasklist_has(listed, 4242));
        assert!(!tasklist_has(listed, 424), "the whole number");
        assert!(!tasklist_has(listed, 1), "the session column is not a pid");
        assert!(!tasklist_has("INFO: No tasks are running which match the specified criteria.\r\n", 4242));
        assert!(!tasklist_has("", 4242));
    }

    /// A group that is not there is `NotFound`, which the escalation reads as gone.
    #[test]
    fn a_group_that_is_gone_is_not_found() {
        use std::os::unix::process::CommandExt as _;
        let mut child = Command::new("/bin/sh").args(["-c", "exit 0"]).process_group(0).spawn().unwrap();
        let pid = child.id();
        child.wait().unwrap();
        assert_eq!(signal_process_group(pid, GroupSignal::Interrupt).unwrap_err().kind(), std::io::ErrorKind::NotFound);
        assert!(!group_exists(pid));
        assert_eq!(signal_process_group(0, GroupSignal::Interrupt).unwrap_err().kind(), std::io::ErrorKind::InvalidInput);
    }
}
