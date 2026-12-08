//! `craftcrew-app`: the desktop app. One window for the official ArtCraft apps, Claude Code, Codex
//! and Gemini (Google's Antigravity CLI);
//! everything it shows and does goes through `craftcrew daemon` (`craftcrew-ui-egui`).
//!
//! Usage: `craftcrew-app [--control <port>] [--demo]`, `craftcrew-app --version`, or
//! `craftcrew-app <command> …`
//!
//! - The program carries the whole command line (`craftcrew_cli`): with a command first
//!   (`craftcrew-app daemon`, `craftcrew-app mcp --task <id>`, `craftcrew-app doctor`) it is
//!   `craftcrew` and opens no window. So this one program is all CraftCrew needs: it starts its own
//!   daemon, and the agents reach the apps' tools through it.
//! - The daemon is reached on its socket (`$CRAFTCREW_HOME/craftcrew.sock`); when nothing answers, the
//!   app starts it with `craftcrew-app daemon` (this very program).
//!   A daemon already running when the app opens stays when it is this program's build and is
//!   replaced when it is another, so the window always talks to a daemon of its own build without
//!   ending the work of a terminal or an MCP client. Closing the app stops the daemon only when
//!   nothing works; with tasks going on it stays and finishes them (`daemon_start`).
//! - `--control <port>` (or `CRAFTCREW_CONTROL_PORT`) starts the control channel on 127.0.0.1
//!   only: JSON lines, `ui.state`, `ui.screenshot`, … (see `craftcrew_ui_egui::control`).
//! - `--demo` shows a made-up state (the sketch's example) without a daemon, to look at the
//!   screens; nothing is started or changed.
//!
//! On Windows it is a window program (no console opens with it), so `--help`, the log and the
//! commands' output print nowhere there unless they are redirected (the agents' MCP connection is a
//! pipe, so it works).
#![cfg_attr(windows, windows_subsystem = "windows")]

mod control_server;
mod daemon_start;

use std::time::Duration;

use craftcrew_ui_egui::CraftCrewApp;
use craftcrew_ui_egui::link::{DaemonLink, LinkConfig};
use craftcrew_ui_egui::state::UiState;

/// The app icon, 256 px (assets/icon-256.png).
const ICON: &[u8] = include_bytes!("../../../assets/icon-256.png");

const USAGE: &str = "Usage: craftcrew-app [--control <port>] [--demo]

  --control <port>   control channel on 127.0.0.1:<port> (JSON lines: ui.state, ui.screenshot, …);
                     same as CRAFTCREW_CONTROL_PORT
  --demo             sample state without the daemon (to look at the screens); nothing is started
  -V, --version      the version and the commit this app was built from";

/// What `craftcrew-app --version` prints: the version with the commit, as `craftcrew --version`
/// does (`craftcrew_cli::VERSION_LONG`: both programs are one build).
fn version_line() -> String {
    format!("craftcrew-app {}", craftcrew_cli::VERSION_LONG)
}

/// `args` (after the program's name) ask for the version.
fn wants_version(args: &[std::ffi::OsString]) -> bool {
    args.first().is_some_and(|a| a == "--version" || a == "-V")
}

#[derive(Debug)]
struct Args {
    control: Option<u16>,
    demo: bool,
}

fn parse_args(mut args: impl Iterator<Item = String>) -> Result<Option<Args>, String> {
    let mut control = match std::env::var("CRAFTCREW_CONTROL_PORT") {
        Ok(p) if !p.is_empty() => Some(p.parse().map_err(|_| format!("CRAFTCREW_CONTROL_PORT is not a port: {p}"))?),
        _ => None,
    };
    let mut demo = false;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--demo" => demo = true,
            "--control" => {
                let port = args.next().ok_or("--control needs a port")?;
                control = Some(port.parse().map_err(|_| format!("--control: \"{port}\" is not a port"))?);
            }
            "-h" | "--help" => return Ok(None),
            other => return Err(format!("unknown argument \"{other}\"\n\n{USAGE}")),
        }
    }
    Ok(Some(Args { control, demo }))
}

struct App {
    app: CraftCrewApp,
    /// Stop the daemon when the window closes, unless work goes on (not in `--demo`, which never
    /// started one).
    stop_daemon: bool,
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.app.logic(ctx);
    }

    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        self.app.raw_input_hook(raw);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.app.ui(ui);
    }

    fn on_exit(&mut self) {
        if self.stop_daemon
            && let Err(e) = daemon_start::stop_if_idle()
        {
            log::warn!("the daemon was not stopped: {e}");
        }
    }
}

/// Whether `args` (after the program's name) are a command for the CLI rather than the window's
/// options: anything that is not an option (`daemon`, `mcp`, `doctor`, …).
fn is_cli(args: &[std::ffi::OsString]) -> bool {
    args.first().is_some_and(|a| !a.to_string_lossy().starts_with('-'))
}

/// The programs an update replaced on Windows (`<name>.old` next to this one, renamed while they
/// ran), now that their window and daemon are gone. One still running stays for the next time.
fn remove_replaced() {
    let Some(folder) = std::env::current_exe().ok().and_then(|exe| exe.parent().map(std::path::Path::to_path_buf)) else { return };
    let Ok(entries) = std::fs::read_dir(&folder) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if (name.starts_with("craftcrew") || name.starts_with("README.txt")) && name.ends_with(".old") {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

fn main() -> std::process::ExitCode {
    let all: Vec<std::ffi::OsString> = std::env::args_os().collect();
    if is_cli(all.get(1..).unwrap_or_default()) {
        return craftcrew_cli::main_from(std::iter::once("craftcrew".into()).chain(all.into_iter().skip(1)));
    }
    if wants_version(all.get(1..).unwrap_or_default()) {
        println!("{}", version_line());
        return std::process::ExitCode::SUCCESS;
    }
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    let args = match parse_args(std::env::args().skip(1)) {
        Ok(Some(args)) => args,
        Ok(None) => {
            println!("{USAGE}");
            return std::process::ExitCode::SUCCESS;
        }
        Err(e) => {
            eprintln!("error: {e}");
            return std::process::ExitCode::from(2);
        }
    };
    let socket = craftcrew_core::paths::Paths::from_env().map(|p| p.socket());
    // A daemon left running (by an earlier window, the CLI or `craftcrew mcp`) may be from another
    // build: only then it is stopped, and the link starts this build's daemon. One of this build
    // goes on with whatever it is doing.
    let stop_daemon = !args.demo && socket.is_ok();
    if stop_daemon && let Err(e) = daemon_start::stop_other_build() {
        log::warn!("a daemon of another build was not stopped: {e}");
    }
    if cfg!(windows) {
        remove_replaced();
    }
    let mut viewport = egui::ViewportBuilder::default().with_title("CraftCrew").with_inner_size([1440.0, 900.0]).with_min_inner_size([1024.0, 640.0]);
    // The icon (drawn in VectorCraft: assets/icon.svg), for the window and the Dock.
    match eframe::icon_data::from_png_bytes(ICON) {
        Ok(icon) => viewport = viewport.with_icon(icon),
        Err(e) => log::warn!("the app icon was not loaded: {e}"),
    }
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    let result = eframe::run_native(
        "CraftCrew",
        options,
        Box::new(move |cc| {
            craftcrew_ui_egui::theme::apply(&cc.egui_ctx);
            let mut app = match socket {
                _ if args.demo => CraftCrewApp::demo(),
                Ok(socket) => {
                    let config = LinkConfig {
                        socket,
                        client: format!("craftcrew-app {}", env!("CARGO_PKG_VERSION")),
                        starter: Some(Box::new(daemon_start::start)),
                        retry: Duration::from_secs(3),
                    };
                    // The window opens on the sessions: the conversation is where the work starts.
                    let state = UiState { screen: craftcrew_ui_egui::state::Screen::Sessions, ..UiState::default() };
                    CraftCrewApp::new(state).with_link(DaemonLink::spawn(config, cc.egui_ctx.clone()))
                }
                Err(e) => CraftCrewApp::new(UiState::unavailable(e.to_string())),
            };
            // Shown on a thread of its own: delivering one may take a moment.
            app = app.with_notifier(|notice: &craftcrew_ui_egui::notify::Notice| {
                let (title, body) = (notice.title.clone(), notice.body.clone());
                std::thread::spawn(move || {
                    if let Err(e) = notify_rust::Notification::new().summary(&title).body(&body).appname("CraftCrew").show() {
                        log::warn!("notification not shown: {e}");
                    }
                });
            });
            if let Some(port) = args.control {
                app = app.with_control(control_server::start(port, cc.egui_ctx.clone()));
            }
            Ok(Box::new(App { app, stop_daemon }))
        }),
    );
    match result {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: the window did not open: {e}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Option<Args>, String> {
        parse_args(args.iter().map(|a| (*a).to_owned()))
    }

    #[test]
    fn arguments() {
        assert_eq!(parse(&["--control", "7990"]).unwrap().unwrap().control, Some(7990));
        assert!(parse(&["--help"]).unwrap().is_none());
        assert!(parse(&["--demo"]).unwrap().unwrap().demo);
        assert!(!parse(&[]).unwrap().unwrap().demo);
        assert!(parse(&["--control"]).unwrap_err().contains("needs a port"));
        assert!(parse(&["--control", "x"]).unwrap_err().contains("is not a port"));
        assert!(parse(&["--nesto"]).unwrap_err().contains("unknown argument"));
    }

    #[test]
    fn a_command_goes_to_the_cli() {
        let args = |a: &[&str]| a.iter().map(std::ffi::OsString::from).collect::<Vec<_>>();
        assert!(is_cli(&args(&["daemon", "--foreground"])));
        assert!(is_cli(&args(&["mcp", "--task", "abc"])));
        assert!(!is_cli(&args(&["--control", "7990"])));
        assert!(!is_cli(&args(&["--demo"])));
        assert!(!is_cli(&[]));
    }

    #[test]
    fn the_version_with_the_commit() {
        let args = |a: &[&str]| a.iter().map(std::ffi::OsString::from).collect::<Vec<_>>();
        assert!(wants_version(&args(&["--version"])) && wants_version(&args(&["-V"])));
        assert!(!wants_version(&args(&["--demo", "--version"])) && !wants_version(&[]));
        assert!(!is_cli(&args(&["--version"])), "the window's own, not the command line's");
        let line = version_line();
        assert!(line.starts_with(concat!("craftcrew-app ", env!("CARGO_PKG_VERSION"))), "{line}");
        assert_eq!(line, format!("craftcrew-app {}", craftcrew_cli::VERSION_LONG));
    }
}
