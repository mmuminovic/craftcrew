//! Every app at once, as `AppStatus`: installed where and which version, running or not,
//! channel answering on which port, which `<app>-cli`. Nothing is started or stopped.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Duration;

use orkestar_proto::CraftApp;
use orkestar_proto::ipc::{AppStatus, ChannelState};

use crate::catalog::entry;
use crate::discover::{Found, cli_version_from_path, find, installed_cli};
use crate::probe::{PROBE_TIMEOUT, probe};
use crate::process::{self, executable_forms, find_running};

/// Per-app settings (`[apps.<app>]` in `config.toml`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AppSettings {
    pub path: Option<PathBuf>,
    pub control_port: Option<u16>,
    pub token_file: Option<PathBuf>,
    pub cli_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScanConfig {
    /// Folders searched for `<App>.app`, `~` already expanded.
    pub app_dirs: Vec<PathBuf>,
    pub apps: BTreeMap<CraftApp, AppSettings>,
    /// `~/.orkestar/bin`: `<app>/<version>/<app>-cli`.
    pub bin_dir: PathBuf,
    /// `~/.orkestar/tokens`: `<app>`, the token file when none is configured.
    pub tokens_dir: PathBuf,
    /// How long each channel probe may take; `None` = [`PROBE_TIMEOUT`].
    pub probe_timeout: Option<Duration>,
}

/// The status of all six apps, in catalog order.
pub fn scan(config: &ScanConfig) -> Vec<AppStatus> {
    let (processes, ps_problem) = match process::list() {
        Ok(p) => (p, None),
        Err(e) => (Vec::new(), Some(e)),
    };
    let timeout = config.probe_timeout.unwrap_or(PROBE_TIMEOUT);
    CraftApp::ALL
        .iter()
        .map(|&app| {
            let settings = config.apps.get(&app).cloned().unwrap_or_default();
            let cli_version = match &settings.cli_path {
                Some(path) => path.is_file().then(|| cli_version_from_path(path).unwrap_or_else(|| "nepoznata".to_owned())),
                None => installed_cli(app, &config.bin_dir).map(|(version, _)| version),
            };
            let installed = match find(app, &config.app_dirs, settings.path.as_deref()) {
                Found::Installed(i) => i,
                Found::Missing { problem } => {
                    return AppStatus {
                        app,
                        installed: false,
                        path: None,
                        version: None,
                        running: false,
                        pid: None,
                        control_port: None,
                        channel: ChannelState::NoAnswer,
                        cli_version,
                        problem,
                    };
                }
            };
            let catalog = entry(app);
            let pid = find_running(&processes, &executable_forms(&installed.bundle, &installed.executable));
            let port = settings.control_port.unwrap_or(catalog.default_port);
            let token = catalog.token.then(|| {
                let file = settings.token_file.clone().unwrap_or_else(|| config.tokens_dir.join(app.as_str()));
                std::fs::read_to_string(file).ok().map(|t| t.trim().to_owned()).filter(|t| !t.is_empty())
            });
            let channel = probe(port, token.as_ref().map(Option::as_deref), timeout);
            let mut problems: Vec<String> = installed.problem.iter().cloned().chain(ps_problem.clone()).collect();
            if pid.is_none() && channel != ChannelState::NoAnswer {
                problems.push(format!("port {port} odgovara, a aplikacija ne radi: koristi ga nešto drugo"));
            }
            AppStatus {
                app,
                installed: true,
                path: Some(installed.bundle.display().to_string()),
                version: installed.version,
                running: pid.is_some(),
                pid,
                control_port: Some(port),
                channel,
                cli_version,
                problem: (!problems.is_empty()).then(|| problems.join("; ")),
            }
        })
        .collect()
}
