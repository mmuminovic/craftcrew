//! Every app at once, as `AppStatus`: installed where and which version, running or not,
//! channel answering on which port, which `<app>-cli`. Nothing is started or stopped.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use craftcrew_proto::CraftApp;
use craftcrew_proto::ipc::{AppState, AppStatus, ChannelState, Platform};

use crate::catalog::entry;
use crate::discover::{Found, InstallKind, Installed, Places, cli_version_from_path, installed_cli, locate, portable_cli};
use crate::probe::{Auth, PROBE_TIMEOUT, probe};
use crate::process::{self, Process, control_port_from_command, executable_forms, find_running};

/// Per-app settings (`[apps.<app>]` in `config.toml`), paths with `~` expanded.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AppSettings {
    pub path: Option<PathBuf>,
    pub control_port: Option<u16>,
    pub token_file: Option<PathBuf>,
    pub cli_path: Option<PathBuf>,
    pub automation_read_roots: Vec<PathBuf>,
    pub automation_write_roots: Vec<PathBuf>,
    /// The official package, or built from source (`apps.<app>.source`).
    pub source: craftcrew_proto::AppSource,
    /// The repository to build from (`apps.<app>.repo`).
    pub repo: Option<String>,
    /// The tag to build (`apps.<app>.git_ref`); empty counts as none.
    pub git_ref: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScanConfig {
    /// Folders searched for `<App>.app`, `~` already expanded.
    pub app_dirs: Vec<PathBuf>,
    pub apps: BTreeMap<CraftApp, AppSettings>,
    /// `~/.craftcrew/bin`: `<app>/<version>/<app>-cli`.
    pub bin_dir: PathBuf,
    /// `~/.craftcrew/apps`: portable installs, `<app>/<version>/` and `<app>/current`.
    pub apps_dir: PathBuf,
    /// The platform whose layout is looked for; `None` = [`crate::releases::host_platform`].
    pub platform: Option<Platform>,
    /// `~/.craftcrew/tokens`: `<app>.token`, the token file when none is configured.
    pub tokens_dir: PathBuf,
    /// How long each channel probe may take; `None` = [`PROBE_TIMEOUT`].
    pub probe_timeout: Option<Duration>,
    /// Windows' `reg.exe`, which finds the official installs; `None` =
    /// [`crate::windows::reg_tool`].
    pub reg: Option<PathBuf>,
}

impl ScanConfig {
    pub fn settings(&self, app: CraftApp) -> AppSettings {
        self.apps.get(&app).cloned().unwrap_or_default()
    }

    /// The port CraftCrew uses for `app`: configured, else the catalog's.
    pub fn port(&self, app: CraftApp) -> u16 {
        self.settings(app).control_port.unwrap_or(entry(app).default_port)
    }

    /// The token file of an app that wants one, for its channel on CraftCrew's port.
    pub fn token_file(&self, app: CraftApp) -> Option<PathBuf> {
        self.token_file_at(app, self.port(app))
    }

    /// The token file of an app that wants one, for its channel on `port`: configured, else
    /// `<tokens_dir>/<app>.token` (a token CraftCrew makes), else the file the app writes for that
    /// port ([`crate::catalog::TokenStyle::AppFile`], under the user's `HOME`).
    pub fn token_file_at(&self, app: CraftApp, port: u16) -> Option<PathBuf> {
        let style = entry(app).token?;
        if let Some(file) = self.settings(app).token_file {
            return Some(file);
        }
        match style {
            crate::catalog::TokenStyle::AppFile(own) => own.path(port, &|var| std::env::var(var).ok()),
            _ => Some(self.tokens_dir.join(format!("{app}.token"))),
        }
    }

    /// The token of an app that wants one: `Some(None)` when its file is missing or empty.
    pub fn token(&self, app: CraftApp) -> Option<Option<String>> {
        self.token_at(app, self.port(app))
    }

    /// The token of an app that wants one, for its channel on `port`.
    pub fn token_at(&self, app: CraftApp, port: u16) -> Option<Option<String>> {
        entry(app).token?;
        Some(self.token_file_at(app, port).and_then(|f| std::fs::read_to_string(f).ok()).map(|t| t.trim().to_owned()).filter(|t| !t.is_empty()))
    }

    pub fn platform(&self) -> Platform {
        self.platform.unwrap_or_else(crate::releases::host_platform)
    }

    /// Where `app` is installed (`docs/APPS.md` › Portable installs for Linux and Windows).
    pub fn find(&self, app: CraftApp) -> Found {
        let settings = self.settings(app);
        let platform = self.platform();
        // Built from source: the portable layout on every platform, not a bundle.
        if settings.source == craftcrew_proto::AppSource::Git && settings.path.is_none() {
            return crate::discover::find_portable(app, &self.apps_dir, platform.os);
        }
        let reg = self.reg();
        let places = Places { platform, app_dirs: &self.app_dirs, apps_dir: &self.apps_dir, reg: &reg };
        locate(app, places, settings.path.as_deref())
    }

    /// The `<app>-cli` to use, as `(version, path)`: `apps.<app>.cli_path`; for a portable or a
    /// Windows installer's install the one beside the app; else the newest CraftCrew installed in
    /// `bin_dir`.
    pub fn cli(&self, app: CraftApp, installed: Option<&Installed>) -> Option<(String, PathBuf)> {
        if let Some(path) = self.settings(app).cli_path {
            return path.is_file().then(|| (cli_version_from_path(&path).unwrap_or_else(|| "unknown".to_owned()), path));
        }
        // In the app's own bundle: always the app's version (SolidCraft).
        if let Some(i) = installed.filter(|i| i.kind == InstallKind::AppBundle && entry(app).cli_in_bundle) {
            let path = i.bundle.join("Contents").join("MacOS").join(entry(app).cli);
            if path.is_file() {
                return Some((i.version.clone().unwrap_or_else(|| "unknown".to_owned()), path));
            }
        }
        if let Some(i) = installed.filter(|i| i.kind != InstallKind::AppBundle) {
            let path = portable_cli(app, &i.bundle, self.platform().os);
            return path.is_file().then(|| (i.version.clone().unwrap_or_else(|| "unknown".to_owned()), path));
        }
        installed_cli(app, &self.bin_dir)
    }

    /// The `reg.exe` to read the registry with.
    pub fn reg(&self) -> PathBuf {
        self.reg.clone().unwrap_or_else(crate::windows::reg_tool)
    }

    fn timeout(&self) -> Duration {
        self.probe_timeout.unwrap_or(PROBE_TIMEOUT)
    }
}

/// The status of every app, in catalog order.
pub fn scan(config: &ScanConfig) -> Vec<AppStatus> {
    let (processes, ps_problem) = processes();
    CraftApp::ALL.iter().map(|&app| status(config, app, &processes, ps_problem.as_deref())).collect()
}

/// The status of one app.
pub fn status_of(config: &ScanConfig, app: CraftApp) -> AppStatus {
    let (processes, ps_problem) = processes();
    status(config, app, &processes, ps_problem.as_deref())
}

fn processes() -> (Vec<Process>, Option<String>) {
    match process::list() {
        Ok(p) => (p, None),
        Err(e) => (Vec::new(), Some(e)),
    }
}

fn status(config: &ScanConfig, app: CraftApp, processes: &[Process], ps_problem: Option<&str>) -> AppStatus {
    let found = config.find(app);
    let cli_version = config.cli(app, if let Found::Installed(i) = &found { Some(i) } else { None }).map(|(version, _)| version);
    let installed = match found {
        Found::Installed(i) => i,
        Found::Missing { problem } => {
            return AppStatus {
                app,
                state: AppState::NotInstalled,
                installed: false,
                path: None,
                version: None,
                running: false,
                pid: None,
                control_port: None,
                channel: ChannelState::NoAnswer,
                cli_version,
                cli_matches: None,
                problem,
                started_by_craftcrew: false,
                source: craftcrew_proto::AppSource::Release,
                commit: None,
            };
        }
    };
    let forms = executable_forms(&installed.bundle, &installed.executable);
    let running = find_running(processes, &forms);
    // An app started with `--control <port>` by hand listens there, whatever CraftCrew would use.
    let port = running.and_then(|p| control_port_from_command(&p.command)).unwrap_or_else(|| config.port(app));
    let token = config.token_at(app, port).flatten();
    let mut channel = probe(port, Auth::of(app, token.as_deref()), config.timeout());
    // Something answers on the port: it must be this app. A second app started by hand on the
    // same documented port, or one whose own bind failed for it, would take this app's commands.
    let stranger = running.filter(|_| channel != ChannelState::NoAnswer).and_then(|p| stranger_on(port, p, processes, &forms));
    if stranger.is_some() {
        channel = ChannelState::NoAnswer;
    }
    let state = match (running.is_some(), channel) {
        (false, _) => AppState::NotRunning,
        (true, ChannelState::NoAnswer) => AppState::RunningWithoutChannel,
        (true, _) => AppState::RunningWithChannel,
    };
    let mut problems: Vec<String> = installed.problem.iter().cloned().chain(ps_problem.map(str::to_owned)).collect();
    if running.is_none() && channel != ChannelState::NoAnswer {
        problems.push(format!("port {port} answers, but the app is not running: something else uses it"));
    }
    if let Some(who) = stranger {
        problems.push(format!(
            "port {port} is answered by another program ({who}), not by {}: it has no control channel of its own there",
            app.display_name()
        ));
    }
    let cli_matches = craftcrew_proto::ipc::cli_matches(installed.version.as_deref(), cli_version.as_deref());
    AppStatus {
        app,
        state,
        installed: true,
        path: Some(installed.bundle.display().to_string()),
        version: installed.version,
        running: running.is_some(),
        pid: running.map(|p| p.pid),
        control_port: Some(port),
        channel,
        cli_matches,
        cli_version,
        problem: (!problems.is_empty()).then(|| problems.join("; ")),
        started_by_craftcrew: false,
        source: installed.source,
        commit: installed.commit.as_deref().map(short_commit),
    }
}

/// Who listens on `port` when it is not the app running as `running`: "pid 4242, `figcraft`".
/// `None`: the app itself (any process started from its executable `forms`), or it cannot be
/// told (no tool to ask, a listener that started after the process list was read).
fn stranger_on(port: u16, running: &Process, processes: &[Process], forms: &[String]) -> Option<String> {
    let pids = process::listeners(port)?;
    if pids.is_empty() || pids.contains(&running.pid) {
        return None;
    }
    let listening: Vec<Process> = processes.iter().filter(|p| pids.contains(&p.pid)).cloned().collect();
    if listening.is_empty() || find_running(&listening, forms).is_some() {
        return None;
    }
    listening.first().map(|p| {
        let program = p.command.split_whitespace().next().unwrap_or_default();
        let name = Path::new(program).file_name().and_then(|n| n.to_str()).unwrap_or(program);
        format!("pid {}, `{name}`", p.pid)
    })
}

/// A commit for people: its first 7 characters.
pub fn short_commit(commit: &str) -> String {
    commit.chars().take(7).collect()
}
