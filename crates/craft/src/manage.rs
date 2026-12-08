//! Starting and stopping the official apps with their control channel. The user's open work is
//! never cut off: quitting goes through the app's own quit (which offers to save), force only
//! when asked, and restarting a running app needs a confirmation.

use std::fs::OpenOptions;
use std::io::Write;
use std::net::{Ipv4Addr, TcpListener};
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use craftcrew_proto::CraftApp;
use craftcrew_proto::ipc::{AlwaysOn, AppStarted, AppState, AppStatus, AppStopped, ChannelState, Os, QuitHow};
use serde_json::{Value, json};

use crate::catalog::{Quit, TokenStyle, entry};
use crate::discover::Found;
use crate::probe::{Auth, CallError, Readiness, call, readiness};
use crate::process::{create_private_dir, create_private_file, is_alive, own_process_group, random_bytes, run_words, taskkill_command, terminate};
use crate::scan::{ScanConfig, status_of};

/// How long `start` waits for a new app's channel.
pub const CHANNEL_TIMEOUT: Duration = Duration::from_secs(20);
/// How long `stop` waits for the app to quit (it may be asking the user about unsaved work).
pub const STOP_TIMEOUT: Duration = Duration::from_secs(30);
/// How far past the wanted port `start` looks for a free one.
const PORT_SEARCH: u16 = 200;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManageConfig {
    pub scan: ScanConfig,
    /// `~/.craftcrew/logs/apps`: `<app>.log`.
    pub logs_dir: PathBuf,
    /// Read root when none is configured (`~`).
    pub default_read_root: PathBuf,
    /// Write root when none is configured (`~/CraftCrew`).
    pub default_write_root: PathBuf,
    /// `/usr/bin/osascript` (macOS only).
    pub osascript: PathBuf,
    /// `/bin/launchctl` (macOS only).
    pub launchctl: PathBuf,
    /// `wmctrl` (Linux with X11 or XWayland): closes an app's windows the regular way.
    pub wmctrl: PathBuf,
    /// `taskkill` (Windows): without `/F` it asks a process's windows to close (WM_CLOSE).
    pub taskkill: PathBuf,
    pub channel_timeout: Duration,
    pub stop_timeout: Duration,
}

#[derive(Debug, thiserror::Error)]
pub enum ManageError {
    #[error("{} is not installed", .0.display_name())]
    NotInstalled(CraftApp),
    #[error("{} cannot be started: {problem}", .app.display_name())]
    Broken { app: CraftApp, problem: String },
    #[error(
        "{} is running without a control channel (pid {pid}); `craftcrew apps restart {app}` closes it (you can save your changes) and starts it with the channel",
        .app.display_name()
    )]
    RunningWithoutChannel { app: CraftApp, pid: u32 },
    #[error("{} is running (pid {pid}); a restart needs confirmation", .app.display_name())]
    NeedsConfirmation { app: CraftApp, pid: u32 },
    #[error("no free port for {} from {from} to {}", .app.display_name(), .from.saturating_add(PORT_SEARCH))]
    NoFreePort { app: CraftApp, from: u16 },
    #[error("token {path}: {message}")]
    Token { path: PathBuf, message: String },
    #[error("{path}: {source}")]
    Io { path: PathBuf, source: std::io::Error },
    #[error("cannot start {}: {source}", .app.display_name())]
    Spawn { app: CraftApp, source: std::io::Error },
    #[error("{} quit right after starting ({status}); see {}", .app.display_name(), .log.display())]
    ExitedEarly { app: CraftApp, status: String, log: PathBuf },
    #[error("{} is started, but the channel on port {port} does not answer even after {secs} s; see {}", .app.display_name(), .log.display())]
    ChannelTimeout { app: CraftApp, port: u16, secs: u64, log: PathBuf },
    #[error(
        "{} (pid {pid}) is still running after {secs} s: it is probably waiting for you to decide whether to save changes. Answer in the app and try again, or add --force",
        .app.display_name()
    )]
    StillRunning { app: CraftApp, pid: u32, secs: u64 },
    #[error("{} did not accept the request to quit: {message}", .app.display_name())]
    Quit { app: CraftApp, message: String },
    #[error("cannot send SIGTERM to {} (pid {pid}): {message}", .app.display_name())]
    Signal { app: CraftApp, pid: u32, message: String },
    #[error("launchctl {args}: {message}")]
    Launchctl { args: String, message: String },
    #[error("{what} is for macOS only; on this platform CraftCrew starts the apps with their channel itself (`craftcrew apps start`)")]
    Unsupported { what: String },
    #[error("{name} has no environment variable for its port, so it cannot get its channel when opened from the Dock or Finder; CraftCrew starts it with the channel itself (`craftcrew apps start {app}`)", name = app.display_name())]
    NoPortEnv { app: CraftApp },
    #[error("{name} works without its window: agents use {app}-cli in the task's folder, so CraftCrew does not start it with a channel. Open it yourself to look at a result.", name = app.display_name())]
    Headless { app: CraftApp },
}

// ---- ports ------------------------------------------------------------------------------------

fn port_is_free(port: u16) -> bool {
    TcpListener::bind((Ipv4Addr::LOCALHOST, port)).is_ok()
}

/// The port for `app`: the configured (or catalog) one unless another app has it or, with
/// `must_be_free`, something listens there; then the next port that is neither. Second
/// element: whether it differs from the configured one (and should be written to config).
pub fn assign_port(scan: &ScanConfig, app: CraftApp, must_be_free: bool) -> Result<(u16, bool), ManageError> {
    let wanted = scan.port(app);
    let others: Vec<u16> = CraftApp::ALL.iter().filter(|a| **a != app).map(|a| scan.port(*a)).collect();
    let mut port = wanted;
    for _ in 0..PORT_SEARCH {
        if port != 0 && !others.contains(&port) && (!must_be_free || port_is_free(port)) {
            return Ok((port, port != wanted));
        }
        port = port.checked_add(1).ok_or(ManageError::NoFreePort { app, from: wanted })?;
    }
    Err(ManageError::NoFreePort { app, from: wanted })
}

// ---- token ------------------------------------------------------------------------------------

/// A new token in `path`, in place of the old one. An app that runs keeps the old one until it
/// is started again (with the file); until then CraftCrew's calls are refused.
pub fn new_token(path: &Path) -> Result<String, ManageError> {
    match std::fs::remove_file(path) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(ManageError::Token { path: path.to_owned(), message: e.to_string() }),
    }
    ensure_token(path)
}

/// The token in `path`, created (0600, in a 0700 folder) with 32 random bytes as hex if missing.
pub fn ensure_token(path: &Path) -> Result<String, ManageError> {
    let token_err = |message: String| ManageError::Token { path: path.to_owned(), message };
    match std::fs::read_to_string(path) {
        Ok(text) => {
            let token = text.trim().to_ascii_lowercase();
            if token.len() == 64 && token.bytes().all(|b| b.is_ascii_hexdigit()) {
                Ok(token)
            } else {
                Err(token_err("is not 64 hexadecimal characters".into()))
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            if let Some(dir) = path.parent() {
                create_private_dir(dir).map_err(|e| token_err(e.to_string()))?;
            }
            let bytes = random_bytes().map_err(|e| token_err(e.to_string()))?;
            let token: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
            let mut file = create_private_file(path).map_err(|e| token_err(e.to_string()))?;
            writeln!(file, "{token}").map_err(|e| token_err(e.to_string()))?;
            Ok(token)
        }
        Err(e) => Err(token_err(e.to_string())),
    }
}

// ---- automation roots --------------------------------------------------------------------------

/// Read and write root for an app that supports them: the first configured ones, else `~` and
/// `~/CraftCrew`. The apps take one of each, and VectorCraft refuses to start unless they exist.
fn automation_roots(cfg: &ManageConfig, app: CraftApp) -> Result<Option<(PathBuf, PathBuf)>, ManageError> {
    if !entry(app).automation_roots {
        return Ok(None);
    }
    let settings = cfg.scan.settings(app);
    let read = settings.automation_read_roots.first().cloned().unwrap_or_else(|| cfg.default_read_root.clone());
    let write = settings.automation_write_roots.first().cloned().unwrap_or_else(|| cfg.default_write_root.clone());
    for dir in [&read, &write] {
        std::fs::create_dir_all(dir).map_err(|source| ManageError::Io { path: dir.clone(), source })?;
    }
    Ok(Some((read, write)))
}

// ---- start ------------------------------------------------------------------------------------

/// Start `app` with its control channel and wait until the channel answers. An app already
/// running with its channel is only attached to; one running without it is reported, never
/// restarted here.
pub fn start(cfg: &ManageConfig, app: CraftApp) -> Result<AppStarted, ManageError> {
    if app.works_headless() {
        return Err(ManageError::Headless { app });
    }
    let status = status_of(&cfg.scan, app);
    match status.state {
        AppState::NotInstalled => return Err(ManageError::NotInstalled(app)),
        AppState::RunningWithChannel => {
            let port = status.control_port.unwrap_or_else(|| cfg.scan.port(app));
            return Ok(AppStarted { status, attached: true, port, port_changed: false });
        }
        AppState::RunningWithoutChannel => return Err(ManageError::RunningWithoutChannel { app, pid: status.pid.unwrap_or(0) }),
        AppState::NotRunning => {}
    }
    let Found::Installed(installed) = cfg.scan.find(app) else {
        return Err(ManageError::NotInstalled(app));
    };
    if !installed.executable.is_file() {
        return Err(ManageError::Broken { app, problem: installed.problem.unwrap_or_else(|| "no executable file".into()) });
    }
    let (port, port_changed) = assign_port(&cfg.scan, app, true)?;
    let mut scan = cfg.scan.clone();
    scan.apps.entry(app).or_default().control_port = Some(port);

    let catalog = entry(app);
    let mut args: Vec<String> = vec!["--control".into(), port.to_string()];
    // A token CraftCrew makes is ready before the app starts; one the app makes is read once
    // its channel answers (`wait_for_channel`).
    let token = match (catalog.token, scan.token_file_at(app, port)) {
        (Some(style), Some(file)) if style.craftcrew_makes() => {
            let token = ensure_token(&file)?;
            if style == TokenStyle::AuthFirst {
                args.extend(["--control-token-file".into(), file.display().to_string()]);
            }
            Some(token)
        }
        _ => None,
    };
    if let Some((read, write)) = automation_roots(cfg, app)? {
        args.extend(["--automation-read-root".into(), read.display().to_string()]);
        args.extend(["--automation-write-root".into(), write.display().to_string()]);
    }

    std::fs::create_dir_all(&cfg.logs_dir).map_err(|source| ManageError::Io { path: cfg.logs_dir.clone(), source })?;
    let log_path = cfg.logs_dir.join(format!("{app}.log"));
    let io = |source| ManageError::Io { path: log_path.clone(), source };
    let mut log = OpenOptions::new().create(true).append(true).open(&log_path).map_err(io)?;
    writeln!(log, "--- {} craftcrew: {} {}", unix_seconds(), installed.executable.display(), args.join(" ")).map_err(io)?;
    let mut command = craftcrew_proto::process::command(&installed.executable);
    own_process_group(command.args(&args)).stdin(Stdio::null()).stdout(log.try_clone().map_err(io)?).stderr(log);
    // The flags decide; an inherited variable must not contradict them (PhotoCraft refuses a
    // token and a token file together).
    for var in catalog.port_env.into_iter().chain(catalog.token_file_env).chain(catalog.token_env) {
        command.env_remove(var);
    }
    // FilmCraft (and the apps without a token-file flag) take the token only from the
    // environment (never from the arguments, which `ps` shows).
    if let (Some(style), Some(env), Some(token)) = (catalog.token, catalog.token_env, &token)
        && style.from_env()
    {
        command.env(env, token);
    }
    command.envs(catalog.launch_env.iter().copied());
    if let Some((read, write)) = catalog.automation_root_env {
        command.env_remove(read).env_remove(write);
    }
    let mut child = command.spawn().map_err(|source| ManageError::Spawn { app, source })?;

    let result = wait_for_channel(cfg, &scan, app, port, token.as_deref(), &mut child, &log_path);
    // Reap the app when it quits, so it does not linger as a zombie of the daemon.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    result?;
    Ok(AppStarted { status: status_of(&scan, app), attached: false, port, port_changed })
}

fn wait_for_channel(
    cfg: &ManageConfig,
    scan: &crate::ScanConfig,
    app: CraftApp,
    port: u16,
    token: Option<&str>,
    child: &mut Child,
    log: &Path,
) -> Result<(), ManageError> {
    let started = Instant::now();
    let app_makes = entry(app).token.is_some_and(|s| !s.craftcrew_makes());
    loop {
        // An app that makes its own token writes it as its channel starts: read it each time.
        let own = if app_makes { scan.token_at(app, port).flatten() } else { None };
        let auth = Auth::of(app, own.as_deref().or(token));
        // A channel that listens while the app still starts ("… is still starting; send the
        // request again") is not ready: the first command would fail.
        let state = readiness(port, auth, Duration::from_millis(500));
        if state == Readiness::Ready {
            return Ok(());
        }
        if let Ok(Some(status)) = child.try_wait() {
            return Err(ManageError::ExitedEarly { app, status: status.to_string(), log: log.to_owned() });
        }
        // Still starting when the time is up: the channel is there, and the client waits on.
        if state == Readiness::Starting && started.elapsed() >= cfg.channel_timeout {
            log::warn!("{} still says it is starting after {} s; going on", app.display_name(), cfg.channel_timeout.as_secs());
            return Ok(());
        }
        if started.elapsed() >= cfg.channel_timeout {
            return Err(ManageError::ChannelTimeout { app, port, secs: cfg.channel_timeout.as_secs(), log: log.to_owned() });
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn unix_seconds() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

// ---- stop -------------------------------------------------------------------------------------

/// Quit `app` the regular way, so it can ask about unsaved work, and wait for it; SIGTERM only
/// with `force`.
pub fn stop(cfg: &ManageConfig, app: CraftApp, force: bool) -> Result<AppStopped, ManageError> {
    let status = status_of(&cfg.scan, app);
    match status.state {
        AppState::NotInstalled => return Err(ManageError::NotInstalled(app)),
        AppState::NotRunning => return Ok(AppStopped { app, was_running: false, how: None }),
        AppState::RunningWithChannel | AppState::RunningWithoutChannel => {}
    }
    let pid = status.pid.unwrap_or(0);
    let (how, wait) = if force {
        let ended = if cfg!(windows) { run_words(&taskkill_command(&cfg.taskkill, pid, true)).map(drop) } else { terminate(pid) };
        ended.map_err(|message| ManageError::Signal { app, pid, message })?;
        (QuitHow::Signal, Duration::from_secs(10))
    } else {
        (ask_to_quit(cfg, app, &status)?, cfg.stop_timeout)
    };
    let started = Instant::now();
    while is_alive(pid) {
        if started.elapsed() >= wait {
            return Err(ManageError::StillRunning { app, pid, secs: wait.as_secs() });
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Ok(AppStopped { app, was_running: true, how: Some(how) })
}

/// The channel request of a quit that asks about unsaved work; `None`: through the system.
fn quit_request(quit: Quit) -> Option<(&'static str, Value)> {
    match quit {
        Quit::Method => Some(("app.quit", json!({}))),
        Quit::Command(id) => Some(("engine.execute", json!({"command": id, "params": {}}))),
        Quit::Menu(id) => Some(("ui.menu.invoke", json!({"id": id}))),
        Quit::MethodIfClean | Quit::Os => None,
    }
}

/// Send the app the quit that lets the user save (see [`Quit`]).
fn ask_to_quit(cfg: &ManageConfig, app: CraftApp, status: &AppStatus) -> Result<QuitHow, ManageError> {
    let port = status.control_port.unwrap_or_else(|| cfg.scan.port(app));
    let token = cfg.scan.token_at(app, port).flatten();
    let token = Auth::of(app, token.as_deref());
    let timeout = Duration::from_secs(5);
    let channel = status.channel == ChannelState::Responds;
    let request = match (channel, entry(app).quit) {
        (true, Quit::MethodIfClean) => documents_clean(port, token).then(|| ("app.quit", json!({}))),
        (true, quit) => quit_request(quit),
        (false, _) => None,
    };
    if let Some((method, params)) = request {
        match call(port, token, method, params, timeout) {
            Ok(_) => return Ok(QuitHow::Channel),
            Err(CallError::Refused(message)) => return Err(ManageError::Quit { app, message }),
            // The channel went away meanwhile: quit through macOS.
            Err(_) => {}
        }
    }
    let env = |key: &str| std::env::var(key).ok().filter(|v| !v.trim().is_empty());
    match os_quit(cfg.scan.platform().os, env("DISPLAY").as_deref(), env("XDG_SESSION_TYPE").as_deref()) {
        OsQuit::AppleScript => {
            let bundle = status.path.as_deref().map(PathBuf::from).ok_or(ManageError::NotInstalled(app))?;
            quit_with_osascript(cfg, app, &bundle)?;
            Ok(QuitHow::Os)
        }
        OsQuit::Wmctrl => {
            let pid = status.pid.ok_or_else(|| ManageError::Quit { app, message: "no process to close".into() })?;
            quit_with_window_manager(cfg, app, pid)?;
            Ok(QuitHow::WindowManager)
        }
        OsQuit::Taskkill => {
            let pid = status.pid.ok_or_else(|| ManageError::Quit { app, message: "no process to close".into() })?;
            run_words(&taskkill_command(&cfg.taskkill, pid, false))
                .map_err(|message| ManageError::Quit { app, message: format!("{message}; {}", close_it_yourself(app)) })?;
            Ok(QuitHow::WindowManager)
        }
        OsQuit::Unavailable(reason) => Err(ManageError::Quit { app, message: format!("{reason}: {}", close_it_yourself(app)) }),
    }
}

/// What the user can do when CraftCrew cannot close `app` the regular way.
fn close_it_yourself(app: CraftApp) -> String {
    format!("close {}'s window yourself (it asks about unsaved changes); `--force` ends it without asking", app.display_name())
}

/// How the system is asked to quit an app whose channel cannot do it (see [`Quit::Os`]), the
/// way that closes its window as a click on its close button does, so it asks about unsaved work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OsQuit {
    /// macOS: `osascript … quit` on the bundle.
    AppleScript,
    /// Linux with an X display (X11, or XWayland under Wayland): `wmctrl -i -c` on each window of
    /// the app's process (`_NET_CLOSE_WINDOW`).
    Wmctrl,
    /// Windows: `taskkill /PID <pid>` without `/F`, which sends WM_CLOSE to the process's windows.
    Taskkill,
    /// No regular way here: why.
    Unavailable(String),
}

/// The way for `os`, from `DISPLAY` and `XDG_SESSION_TYPE`.
pub fn os_quit(os: Os, display: Option<&str>, session_type: Option<&str>) -> OsQuit {
    match os {
        Os::MacOs => OsQuit::AppleScript,
        Os::Linux if display.is_some() => OsQuit::Wmctrl,
        Os::Linux if session_type == Some("wayland") => {
            OsQuit::Unavailable("on Wayland without an X display there is no common way for CraftCrew to close an app's window".into())
        }
        Os::Linux => OsQuit::Unavailable("there is no X display (DISPLAY is not set), so CraftCrew cannot close the app's window".into()),
        Os::Windows => OsQuit::Taskkill,
    }
}

/// The windows in `wmctrl -lp` output, as `(window id, pid)`: the columns are the id (`0x…`), the
/// desktop (`-1` when sticky), the pid (`0` when unknown), the host and the title.
pub fn parse_wmctrl(output: &str) -> Vec<(String, u32)> {
    output
        .lines()
        .filter_map(|line| {
            let mut columns = line.split_whitespace();
            let id = columns.next()?.to_owned();
            let _desktop = columns.next()?;
            let pid = columns.next()?.parse().ok()?;
            id.starts_with("0x").then_some((id, pid))
        })
        .collect()
}

/// The `wmctrl` calls that close each window of `pid` in `windows` (`wmctrl -i -c <id>`).
pub fn close_commands(wmctrl: &Path, windows: &[(String, u32)], pid: u32) -> Vec<Vec<String>> {
    windows.iter().filter(|(_, p)| *p == pid).map(|(id, _)| vec![wmctrl.display().to_string(), "-i".into(), "-c".into(), id.clone()]).collect()
}

/// Ask the window manager to close every window of `pid`, without waiting for the app's answer.
fn quit_with_window_manager(cfg: &ManageConfig, app: CraftApp, pid: u32) -> Result<(), ManageError> {
    let failed = |message: String| ManageError::Quit { app, message };
    let listed = match craftcrew_proto::process::command(&cfg.wmctrl).arg("-lp").stdin(Stdio::null()).output() {
        Ok(out) if out.status.success() => String::from_utf8_lossy(&out.stdout).into_owned(),
        Ok(out) => return Err(failed(format!("wmctrl -lp: {}; {}", String::from_utf8_lossy(&out.stderr).trim(), close_it_yourself(app)))),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(failed(format!(
                "install wmctrl (`sudo apt install wmctrl`) so CraftCrew can close {} the regular way, or {}",
                app.display_name(),
                close_it_yourself(app)
            )));
        }
        Err(e) => return Err(failed(format!("{}: {e}", cfg.wmctrl.display()))),
    };
    let commands = close_commands(&cfg.wmctrl, &parse_wmctrl(&listed), pid);
    if commands.is_empty() {
        return Err(failed(format!("pid {pid} has no X11 window CraftCrew can reach (a native Wayland window?); {}", close_it_yourself(app))));
    }
    for command in commands {
        let Some((tool, args)) = command.split_first() else { continue };
        let out = craftcrew_proto::process::command(tool).args(args).stdin(Stdio::null()).output().map_err(|e| failed(format!("{tool}: {e}")))?;
        if !out.status.success() {
            return Err(failed(format!("{}: {}", command.join(" "), String::from_utf8_lossy(&out.stderr).trim())));
        }
    }
    Ok(())
}

/// `ui.inspect` says every open document is saved.
fn documents_clean(port: u16, token: Auth<'_>) -> bool {
    call(port, token, "ui.inspect", json!({}), Duration::from_secs(5))
        .ok()
        .and_then(|r| r.get("documents").and_then(Value::as_array).cloned())
        .is_some_and(|docs| docs.iter().all(|d| d.get("dirty") == Some(&Value::Bool(false))))
}

/// The AppleScript that quits the app at `bundle`, if it runs: without waiting for its answer,
/// since the app may first ask the user about unsaved work.
pub fn quit_script(bundle: &Path) -> Vec<String> {
    let path = bundle.display().to_string().replace('\\', "\\\\").replace('"', "\\\"");
    vec![
        format!("if application \"{path}\" is running then"),
        "ignoring application responses".into(),
        format!("tell application \"{path}\" to quit"),
        "end ignoring".into(),
        "end if".into(),
    ]
}

fn quit_with_osascript(cfg: &ManageConfig, app: CraftApp, bundle: &Path) -> Result<(), ManageError> {
    let mut command = craftcrew_proto::process::command(&cfg.osascript);
    for line in quit_script(bundle) {
        command.arg("-e").arg(line);
    }
    let out = command.output().map_err(|e| ManageError::Quit { app, message: format!("{}: {e}", cfg.osascript.display()) })?;
    if out.status.success() {
        Ok(())
    } else {
        Err(ManageError::Quit { app, message: format!("osascript: {}", String::from_utf8_lossy(&out.stderr).trim()) })
    }
}

// ---- restart ----------------------------------------------------------------------------------

/// Quit `app` regularly (or with `force`) and start it with its channel. Restarting an app that
/// runs needs `confirmed`: the user may have open work.
pub fn restart(cfg: &ManageConfig, app: CraftApp, confirmed: bool, force: bool) -> Result<AppStarted, ManageError> {
    let status = status_of(&cfg.scan, app);
    if status.state == AppState::NotInstalled {
        return Err(ManageError::NotInstalled(app));
    }
    if status.running {
        if !confirmed {
            return Err(ManageError::NeedsConfirmation { app, pid: status.pid.unwrap_or(0) });
        }
        stop(cfg, app, force)?;
    }
    start(cfg, app)
}

// ---- always on --------------------------------------------------------------------------------

/// `launchctl setenv` the variables that turn `app`'s channel on when it is opened from the Dock
/// or Finder (`on`), or remove them. They last until logout, so the daemon applies them again
/// when it starts.
pub fn always_on(cfg: &ManageConfig, app: CraftApp, on: bool) -> Result<AlwaysOn, ManageError> {
    if cfg.scan.platform().os != Os::MacOs {
        return Err(ManageError::Unsupported { what: "The channel from the Dock and Finder (`launchctl setenv`)".into() });
    }
    let catalog = entry(app);
    let Some(port_env) = catalog.port_env else {
        return Err(ManageError::NoPortEnv { app });
    };
    let mut names: Vec<&str> = vec![port_env];
    names.extend(catalog.token_file_env);
    let token_itself = catalog.token_env.filter(|_| catalog.token.is_some_and(TokenStyle::from_env));
    names.extend(token_itself);
    if let Some((read, write)) = catalog.automation_root_env {
        names.extend([read, write]);
    }
    if !on {
        for name in &names {
            launchctl(cfg, &["unsetenv", name])?;
        }
        let vars = names.iter().map(|n| ((*n).to_owned(), String::new())).collect();
        return Ok(AlwaysOn { app, on, port: None, port_changed: false, vars });
    }
    // The app itself may be running on its port, so the port only has to be unique.
    let (port, port_changed) = assign_port(&cfg.scan, app, false)?;
    let mut vars = vec![(port_env.to_owned(), port.to_string())];
    if let (Some(env), Some(file)) = (catalog.token_file_env, cfg.scan.token_file(app)) {
        ensure_token(&file)?;
        vars.push((env.to_owned(), file.display().to_string()));
    }
    if let (Some((read_env, write_env)), Some((read, write))) = (catalog.automation_root_env, automation_roots(cfg, app)?) {
        vars.push((read_env.to_owned(), read.display().to_string()));
        vars.push((write_env.to_owned(), write.display().to_string()));
    }
    for (name, value) in &vars {
        launchctl(cfg, &["setenv", name, value])?;
    }
    // FilmCraft reads the token itself from its environment; the result names only its file.
    if let (Some(env), Some(file)) = (token_itself, cfg.scan.token_file(app)) {
        let token = ensure_token(&file)?;
        launchctl(cfg, &["setenv", env, &token]).map_err(|e| match e {
            ManageError::Launchctl { message, .. } => ManageError::Launchctl { args: format!("setenv {env} <token>"), message },
            e => e,
        })?;
        vars.push((env.to_owned(), format!("the token in {}", file.display())));
    }
    Ok(AlwaysOn { app, on, port: Some(port), port_changed, vars })
}

fn launchctl(cfg: &ManageConfig, args: &[&str]) -> Result<(), ManageError> {
    let err = |message: String| ManageError::Launchctl { args: args.join(" "), message };
    let out = craftcrew_proto::process::command(&cfg.launchctl).args(args).output().map_err(|e| err(e.to_string()))?;
    if out.status.success() { Ok(()) } else { Err(err(String::from_utf8_lossy(&out.stderr).trim().to_owned())) }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::os::unix::fs::PermissionsExt;

    use super::*;
    use crate::scan::AppSettings;

    fn scan_with_ports(ports: &[(CraftApp, u16)]) -> ScanConfig {
        let apps: BTreeMap<CraftApp, AppSettings> =
            ports.iter().map(|(a, p)| (*a, AppSettings { control_port: Some(*p), ..AppSettings::default() })).collect();
        ScanConfig { apps, ..ScanConfig::default() }
    }

    #[test]
    fn ports_are_unique_between_apps() {
        // DesignCraft's documented 7979 is VectorCraft's.
        let scan = scan_with_ports(&[(CraftApp::DesignCraft, 7979)]);
        assert_eq!(assign_port(&scan, CraftApp::DesignCraft, false).unwrap(), (7981, true), "7979 is VectorCraft's, 7980 LightCraft's");
        // Whichever app is assigned moves off the other's port; the result goes to config, so the
        // two never meet again.
        assert_eq!(assign_port(&scan, CraftApp::VectorCraft, false).unwrap(), (7981, true));
        let defaults = ScanConfig::default();
        let ports: Vec<u16> = CraftApp::ALL.iter().map(|a| assign_port(&defaults, *a, false).unwrap().0).collect();
        let mut unique = ports.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), CraftApp::ALL.len(), "{ports:?}");
    }

    #[test]
    fn a_taken_port_moves_to_the_next_free_one() {
        let taken = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = taken.local_addr().unwrap().port();
        let scan = scan_with_ports(&[(CraftApp::FilmCraft, port)]);
        let (got, changed) = assign_port(&scan, CraftApp::FilmCraft, true).unwrap();
        assert!(changed && got > port, "{got}");
        assert_eq!(assign_port(&scan, CraftApp::FilmCraft, false).unwrap(), (port, false), "only uniqueness without the check");
        drop(taken);
    }

    #[test]
    fn tokens_are_made_once_and_private() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("tokens/photocraft.token");
        let token = ensure_token(&path).unwrap();
        assert_eq!(token.len(), 64);
        assert!(token.bytes().all(|b| b.is_ascii_hexdigit()));
        let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&path), 0o600);
        assert_eq!(mode(path.parent().unwrap()), 0o700);
        assert_eq!(ensure_token(&path).unwrap(), token, "an existing token is kept");
        assert_ne!(ensure_token(&tmp.path().join("other.token")).unwrap(), token);
        std::fs::write(&path, "short").unwrap();
        assert!(ensure_token(&path).unwrap_err().to_string().contains("is not 64 hexadecimal characters"));
    }

    #[test]
    fn the_quit_script_targets_the_bundle_and_does_not_wait() {
        let s = quit_script(Path::new("/Applications/Vector \"X\".app"));
        assert_eq!(s[0], r#"if application "/Applications/Vector \"X\".app" is running then"#);
        assert_eq!(s[1], "ignoring application responses");
        assert_eq!(s[2], r#"tell application "/Applications/Vector \"X\".app" to quit"#);
    }

    fn config_for(tmp: &Path, os: Os, wmctrl: PathBuf) -> ManageConfig {
        ManageConfig {
            scan: ScanConfig {
                platform: Some(craftcrew_proto::ipc::Platform { os, arch: craftcrew_proto::ipc::Arch::X86_64 }),
                ..ScanConfig::default()
            },
            logs_dir: tmp.join("logs"),
            default_read_root: tmp.to_owned(),
            default_write_root: tmp.to_owned(),
            osascript: tmp.join("no-osascript"),
            launchctl: tmp.join("no-launchctl"),
            wmctrl,
            taskkill: tmp.join("no-taskkill"),
            channel_timeout: Duration::from_secs(1),
            stop_timeout: Duration::from_secs(1),
        }
    }

    #[test]
    fn the_way_to_close_a_window_on_each_platform() {
        assert_eq!(quit_request(Quit::Command("ui.quit")), Some(("engine.execute", json!({"command": "ui.quit", "params": {}}))));
        assert_eq!(quit_request(Quit::Menu("ui.quit")), Some(("ui.menu.invoke", json!({"id": "ui.quit"}))));
        assert_eq!(quit_request(Quit::Method), Some(("app.quit", json!({}))));
        assert_eq!((quit_request(Quit::Os), quit_request(Quit::MethodIfClean)), (None, None));
        assert_eq!(os_quit(Os::MacOs, None, None), OsQuit::AppleScript);
        assert_eq!(os_quit(Os::Linux, Some(":0"), Some("x11")), OsQuit::Wmctrl);
        assert_eq!(os_quit(Os::Linux, Some(":0"), Some("wayland")), OsQuit::Wmctrl, "XWayland");
        assert!(matches!(os_quit(Os::Linux, None, Some("wayland")), OsQuit::Unavailable(r) if r.contains("Wayland")));
        assert!(matches!(os_quit(Os::Linux, None, None), OsQuit::Unavailable(r) if r.contains("DISPLAY")));
        assert_eq!(os_quit(Os::Windows, None, None), OsQuit::Taskkill);
    }

    #[test]
    fn wmctrl_windows_and_close_commands() {
        let out = "0x03a00003  0 4242   host VectorCraft — logo.vectorcraft\n\
                   0x03a0000a -1 4242   host Save changes?\n\
                   0x01200007  0 77     host Terminal\n\
                   0x01400001  0 0      host  \n\
                   garbage\n";
        let windows = parse_wmctrl(out);
        assert_eq!(
            windows,
            [("0x03a00003".to_owned(), 4242), ("0x03a0000a".to_owned(), 4242), ("0x01200007".to_owned(), 77), ("0x01400001".to_owned(), 0)]
        );
        let wmctrl = Path::new("/usr/bin/wmctrl");
        assert_eq!(
            close_commands(wmctrl, &windows, 4242),
            [
                ["/usr/bin/wmctrl", "-i", "-c", "0x03a00003"].map(str::to_owned).to_vec(),
                ["/usr/bin/wmctrl", "-i", "-c", "0x03a0000a"].map(str::to_owned).to_vec()
            ]
        );
        assert!(close_commands(wmctrl, &windows, 999).is_empty(), "another pid's windows are not touched");
        assert!(parse_wmctrl("").is_empty());
    }

    #[test]
    fn closing_through_wmctrl() {
        let tmp = tempfile::tempdir().unwrap();
        let log = tmp.path().join("wmctrl.log");
        let script = tmp.path().join("wmctrl");
        std::fs::write(
            &script,
            format!(
                "#!/bin/sh\necho \"$*\" >> {log}\nif [ \"$1\" = -lp ]; then printf '0x03a00003  0 4242 host VectorCraft\\n0x01200007  0 77 host Terminal\\n'; fi\n",
                log = log.display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        let cfg = config_for(tmp.path(), Os::Linux, script);
        quit_with_window_manager(&cfg, CraftApp::PhotoCraft, 4242).unwrap();
        assert_eq!(std::fs::read_to_string(&log).unwrap(), "-lp\n-i -c 0x03a00003\n", "only the app's window");

        // A process without an X window (Wayland), and no wmctrl at all: the user is told what to do.
        let e = quit_with_window_manager(&cfg, CraftApp::PhotoCraft, 999).unwrap_err().to_string();
        assert!(e.contains("pid 999 has no X11 window") && e.contains("close PhotoCraft's window yourself") && e.contains("`--force`"), "{e}");
        let missing = config_for(tmp.path(), Os::Linux, tmp.path().join("no-wmctrl"));
        let e = quit_with_window_manager(&missing, CraftApp::FigCraft, 4242).unwrap_err().to_string();
        assert_eq!(
            e,
            "FigCraft did not accept the request to quit: install wmctrl (`sudo apt install wmctrl`) so CraftCrew can close FigCraft the regular way, \
             or close FigCraft's window yourself (it asks about unsaved changes); `--force` ends it without asking"
        );
    }

    #[test]
    fn always_on_is_for_macos_only() {
        let tmp = tempfile::tempdir().unwrap();
        let cfg = config_for(tmp.path(), Os::Linux, "wmctrl".into());
        let e = always_on(&cfg, CraftApp::VectorCraft, true).unwrap_err();
        assert_eq!(
            e.to_string(),
            "The channel from the Dock and Finder (`launchctl setenv`) is for macOS only; on this platform CraftCrew starts the apps with their channel itself (`craftcrew apps start`)"
        );
    }

    #[test]
    fn closing_on_windows_through_taskkill() {
        let tmp = tempfile::tempdir().unwrap();
        let log = tmp.path().join("taskkill.log");
        let script = tmp.path().join("taskkill");
        std::fs::write(&script, format!("#!/bin/sh\necho \"$*\" >> {}\n", log.display())).unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        let mut cfg = config_for(tmp.path(), Os::Windows, "wmctrl".into());
        cfg.taskkill = script;
        // PhotoCraft quits through the system (its channel's `app.quit` would not ask).
        let status = AppStatus {
            app: CraftApp::PhotoCraft,
            state: AppState::RunningWithChannel,
            installed: true,
            path: Some("C:/apps/photocraft/0.7.0".into()),
            version: Some("0.7.0".into()),
            running: true,
            pid: Some(4242),
            control_port: Some(7878),
            channel: ChannelState::Responds,
            cli_version: None,
            cli_matches: None,
            problem: None,
            started_by_craftcrew: false,
            source: craftcrew_proto::AppSource::Release,
            commit: None,
        };
        assert_eq!(ask_to_quit(&cfg, CraftApp::PhotoCraft, &status).unwrap(), QuitHow::WindowManager);
        assert_eq!(std::fs::read_to_string(&log).unwrap(), "/PID 4242\n", "WM_CLOSE, never /F");
        cfg.taskkill = tmp.path().join("no-taskkill");
        let e = ask_to_quit(&cfg, CraftApp::PhotoCraft, &status).unwrap_err().to_string();
        assert!(e.contains("close PhotoCraft's window yourself"), "{e}");
    }
}
