//! Starting and stopping the official apps with their control channel. The user's open work is
//! never cut off: quitting goes through the app's own quit (which offers to save), force only
//! when asked, and restarting a running app needs a confirmation.

use std::fs::{DirBuilder, File, OpenOptions};
use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use craftcrew_proto::CraftApp;
use craftcrew_proto::ipc::{AlwaysOn, AppStarted, AppState, AppStatus, AppStopped, ChannelState, QuitHow};
use serde_json::{Value, json};

use crate::catalog::{Quit, entry};
use crate::discover::{Found, find};
use crate::probe::{CallError, call, probe};
use crate::process::is_alive;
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
    /// `/usr/bin/osascript`.
    pub osascript: PathBuf,
    /// `/bin/launchctl`.
    pub launchctl: PathBuf,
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
                DirBuilder::new().recursive(true).mode(0o700).create(dir).map_err(|e| token_err(e.to_string()))?;
            }
            let mut bytes = [0u8; 32];
            File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut bytes)).map_err(|e| token_err(e.to_string()))?;
            let token: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
            let mut file = OpenOptions::new().write(true).create_new(true).mode(0o600).open(path).map_err(|e| token_err(e.to_string()))?;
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
    let Found::Installed(installed) = find(app, &cfg.scan.app_dirs, cfg.scan.settings(app).path.as_deref()) else {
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
    let token = match scan.token_file(app) {
        Some(file) => {
            let token = ensure_token(&file)?;
            args.extend(["--control-token-file".into(), file.display().to_string()]);
            Some(token)
        }
        None => None,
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
    let mut command = Command::new(&installed.executable);
    command.args(&args).process_group(0).stdin(Stdio::null()).stdout(log.try_clone().map_err(io)?).stderr(log);
    // The flags decide; an inherited variable must not contradict them (PhotoCraft refuses a
    // token and a token file together).
    command.env_remove(catalog.port_env);
    for var in catalog.token_file_env.into_iter().chain(catalog.token.then_some("PHOTOCRAFT_CONTROL_TOKEN")) {
        command.env_remove(var);
    }
    if let Some((read, write)) = catalog.automation_root_env {
        command.env_remove(read).env_remove(write);
    }
    let mut child = command.spawn().map_err(|source| ManageError::Spawn { app, source })?;

    let result = wait_for_channel(cfg, app, port, token.as_deref(), &mut child, &log_path);
    // Reap the app when it quits, so it does not linger as a zombie of the daemon.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    result?;
    Ok(AppStarted { status: status_of(&scan, app), attached: false, port, port_changed })
}

fn wait_for_channel(cfg: &ManageConfig, app: CraftApp, port: u16, token: Option<&str>, child: &mut Child, log: &Path) -> Result<(), ManageError> {
    let started = Instant::now();
    let token = entry(app).token.then_some(token);
    loop {
        if probe(port, token, Duration::from_millis(500)) == ChannelState::Responds {
            return Ok(());
        }
        if let Ok(Some(status)) = child.try_wait() {
            return Err(ManageError::ExitedEarly { app, status: status.to_string(), log: log.to_owned() });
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
        let target = i32::try_from(pid).ok().and_then(rustix::process::Pid::from_raw);
        let sent = target
            .ok_or_else(|| "invalid pid".to_owned())
            .and_then(|p| rustix::process::kill_process(p, rustix::process::Signal::TERM).map_err(|e| e.to_string()));
        sent.map_err(|message| ManageError::Signal { app, pid, message })?;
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

/// Send the app the quit that lets the user save (see [`Quit`]).
fn ask_to_quit(cfg: &ManageConfig, app: CraftApp, status: &AppStatus) -> Result<QuitHow, ManageError> {
    let token = cfg.scan.token(app);
    let token = token.as_ref().map(Option::as_deref);
    let port = status.control_port.unwrap_or_else(|| cfg.scan.port(app));
    let timeout = Duration::from_secs(5);
    let channel = status.channel == ChannelState::Responds;
    let request = match (channel, entry(app).quit) {
        (true, Quit::Method) => Some(("app.quit", json!({}))),
        (true, Quit::Command) => Some(("engine.execute", json!({"command": "app.quit", "params": {}}))),
        (true, Quit::MethodIfClean) => documents_clean(port, token).then(|| ("app.quit", json!({}))),
        _ => None,
    };
    if let Some((method, params)) = request {
        match call(port, token, method, params, timeout) {
            Ok(_) => return Ok(QuitHow::Channel),
            Err(CallError::Refused(message)) => return Err(ManageError::Quit { app, message }),
            // The channel went away meanwhile: quit through macOS.
            Err(_) => {}
        }
    }
    let bundle = status.path.as_deref().map(PathBuf::from).ok_or(ManageError::NotInstalled(app))?;
    quit_with_osascript(cfg, app, &bundle)?;
    Ok(QuitHow::Os)
}

/// `ui.inspect` says every open document is saved.
fn documents_clean(port: u16, token: Option<Option<&str>>) -> bool {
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
    let mut command = Command::new(&cfg.osascript);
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
    let catalog = entry(app);
    let mut names: Vec<&str> = vec![catalog.port_env];
    names.extend(catalog.token_file_env);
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
    let mut vars = vec![(catalog.port_env.to_owned(), port.to_string())];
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
    Ok(AlwaysOn { app, on, port: Some(port), port_changed, vars })
}

fn launchctl(cfg: &ManageConfig, args: &[&str]) -> Result<(), ManageError> {
    let err = |message: String| ManageError::Launchctl { args: args.join(" "), message };
    let out = Command::new(&cfg.launchctl).args(args).output().map_err(|e| err(e.to_string()))?;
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
}
