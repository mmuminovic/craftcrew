//! `app.commands` and `app.diff`: what each app version can do. The list (`engine.commands`) is
//! read from the app whenever CraftCrew connects to it anew and its installed version has none
//! stored yet, or only the headless one read from `<app>-cli` after installing (`crate::probe`,
//! `source = "cli"`, without the window's commands), so an update is noticed at the first
//! connection after it. Lists are kept per (app, version) in `capabilities`; the app's own list
//! is never replaced by a headless one. Each stored list is compared with the previous version's
//! (`crate::reviews`), and the list given out carries the user's reviews. `{headless: true}`
//! (`craftcrew app <APP> commands --headless`) reads the installed version's list on demand from
//! its CLI, never opening the app.

use craftcrew_core::db::now_ms;
use craftcrew_core::repo::{Capabilities, CommandsSource, get_capabilities, list_capabilities, put_capabilities};
use craftcrew_craft::capabilities::{diff, fetch, filter, parse};
use craftcrew_craft::control::ControlClient;
use craftcrew_craft::discover::Found;
use craftcrew_proto::CraftApp;
use craftcrew_proto::ipc::{AppCommands, AppState, CommandsDiff, WhatsNew};

use crate::Daemon;

/// The installed version of `app`, from its bundle's `Info.plist` (the app is not asked).
pub fn installed_version(d: &Daemon, app: CraftApp) -> Result<String, String> {
    let scan = crate::methods::manage_config(d)?.scan;
    let name = app.display_name();
    match scan.find(app) {
        Found::Installed(i) => i.version.ok_or_else(|| format!("{name}: its installation does not say its version ({})", i.bundle.display())),
        Found::Missing { problem } => Err(problem.unwrap_or_else(|| format!("{name} is not installed"))),
    }
}

fn stored(d: &Daemon, app: CraftApp, version: &str) -> Result<Option<Capabilities>, String> {
    d.db.with(|c| get_capabilities(c, app, version)).map_err(|e| e.to_string())
}

/// Whether `version` still needs the app's own list: none stored, or only the headless one.
fn needs_list(d: &Daemon, app: CraftApp, version: &str) -> Result<bool, String> {
    Ok(stored(d, app, version)?.is_none_or(|c| c.source == CommandsSource::Cli))
}

/// Store `commands` (an `engine.commands` reply) under `version`, keeping the official MCP's
/// tools stored with them.
fn store(d: &Daemon, app: CraftApp, version: String, commands: serde_json::Value) -> Result<Capabilities, String> {
    let tools = stored(d, app, &version)?.and_then(|c| c.tools);
    let caps = Capabilities { app, version, commands, tools, fetched_at: now_ms(), source: CommandsSource::App };
    d.db.with(|c| put_capabilities(c, &caps)).map_err(|e| e.to_string())?;
    log::info!("{} {}: read {} commands", app.display_name(), caps.version, parse(app, &caps.commands).len());
    // What it brought, compared again now that the whole list is known.
    crate::reviews::summarize(d, app, &caps.version);
    Ok(caps)
}

/// After `client` connected to `app` anew: read the commands if this version has none stored,
/// or only the headless list. A failure is only logged; it never fails the call that connected.
pub fn on_connect(d: &Daemon, app: CraftApp, client: &mut ControlClient) {
    let result = installed_version(d, app).and_then(|version| {
        if !needs_list(d, app, &version)? {
            return Ok(());
        }
        store(d, app, version, fetch(client).map_err(|e| e.to_string())?).map(drop)
    });
    if let Err(e) = result {
        log::warn!("{}: commands were not read: {e}", app.display_name());
    }
}

/// After `craftcrew apps start|restart` (CraftCrew now reaches the app): read the commands of a version
/// seen for the first time, or known only from its CLI. A failure is only logged.
pub fn after_start(d: &Daemon, app: CraftApp) {
    let result = installed_version(d, app).and_then(|version| {
        if !needs_list(d, app, &version)? {
            return Ok(());
        }
        let commands = crate::app_calls::with_client_quietly(d, app, fetch)?.map_err(|e| e.to_string())?;
        store(d, app, version, commands).map(drop)
    });
    if let Err(e) = result {
        log::warn!("{}: commands were not read: {e}", app.display_name());
    }
}

/// The stored list of `app` at `version` (default: the installed one). When there is none (or
/// `refresh`), the installed version is asked, if it runs with its channel.
pub fn commands(d: &Daemon, app: CraftApp, version: Option<String>, refresh: bool, pattern: Option<&str>) -> Result<AppCommands, String> {
    let installed = installed_version(d, app);
    let version = match version {
        Some(v) => v,
        None => installed.clone()?,
    };
    let before = stored(d, app, &version)?;
    let caps = match before {
        Some(caps) if !refresh => caps,
        _ if installed.as_deref().ok() != Some(version.as_str()) => return Err(not_stored(d, app, &version)),
        // An app agents use only headless: its list comes from its CLI, never from its window.
        _ if app.works_headless() => {
            let (cli, _, cli_version) = crate::official::cli(d, app).map_err(|why| why.describe(app))?;
            crate::probe::read_and_store(d, app, &cli, &cli_version)?
        }
        _ => {
            let name = app.display_name();
            match crate::app_calls::with_client_quietly(d, app, fetch) {
                Ok(Ok(commands)) => store(d, app, version, commands)?,
                Ok(Err(e)) => return Err(format!("{name} {version}: commands were not read ({e})")),
                // No channel: say what is stored, unless the user asked to read again.
                Err(_) if before.is_none() => return Err(not_stored(d, app, &version)),
                Err(e) => return Err(format!("{name} {version}: commands were not read ({e})")),
            }
        }
    };
    Ok(answer(d, app, caps, pattern))
}

/// `app.commands {headless: true}`: the installed version's list read now from its `<app>-cli`,
/// headless (no window, no channel, not the user's profile: `crate::probe`). It is stored unless
/// the app's own list is: that one also has the window's commands, so it is kept, and the
/// answer is the CLI's list.
pub fn commands_headless(d: &Daemon, app: CraftApp, version: Option<String>, pattern: Option<&str>) -> Result<AppCommands, String> {
    let installed = installed_version(d, app)?;
    if let Some(other) = version.filter(|v| *v != installed) {
        return Err(format!(
            "{} {other} is not installed (installed: {installed}); only the installed version's {app}-cli is read headless",
            app.display_name()
        ));
    }
    let (cli, _, version) = crate::official::cli(d, app).map_err(|why| why.describe(app))?;
    let caps = if needs_list(d, app, &version)? {
        let caps = crate::probe::read_and_store(d, app, &cli, &version)?;
        crate::reviews::summarize(d, app, &caps.version);
        caps
    } else {
        crate::probe::read(d, app, &cli, &version)?
    };
    Ok(answer(d, app, caps, pattern))
}

/// The list given out: `caps` classified, with the user's reviews, filtered by `pattern`.
fn answer(d: &Daemon, app: CraftApp, caps: Capabilities, pattern: Option<&str>) -> AppCommands {
    let mut all = parse(app, &caps.commands);
    crate::reviews::overlay(d, app, &mut all);
    let total = all.len();
    let commands = match pattern {
        Some(p) => filter(all, p),
        None => all,
    };
    AppCommands { app, version: caps.version, fetched_at: caps.fetched_at, total, commands }
}

/// `app.read_commands`: the whole list of the installed version read from the app (started with
/// its channel when CraftCrew cannot reach it), stored and compared again with the previous
/// version's; then what it brought. The Updates screen's "Read the full list from …", for a list
/// known only from the CLI or a comparison that looks wrong.
pub fn read_from_app(d: &Daemon, app: CraftApp) -> Result<Vec<WhatsNew>, String> {
    let version = installed_version(d, app)?;
    let name = app.display_name();
    let cfg = crate::methods::manage_config(d)?;
    let running = match craftcrew_craft::status_of(&cfg.scan, app).state {
        AppState::RunningWithChannel => true,
        AppState::NotRunning => false,
        AppState::RunningWithoutChannel => {
            return Err(format!(
                "{name} is open without CraftCrew's control channel: restart it from CraftCrew (Apps › Restart, or `craftcrew apps restart {app}`) and try again"
            ));
        }
        AppState::NotInstalled => return Err(format!("{name} is not installed")),
    };
    if !running {
        crate::methods::start_app(d, app)?;
    }
    // Just started, `after_start` read the list; read it here otherwise (or when that failed).
    if running || needs_list(d, app, &version)? {
        commands(d, app, Some(version), true, None)?;
    }
    crate::reviews::whats_new(d, Some(app))
}

/// What changed between two stored versions of `app`.
pub fn diff_versions(d: &Daemon, app: CraftApp, old: &str, new: &str) -> Result<CommandsDiff, String> {
    let get = |version: &str| stored(d, app, version)?.ok_or_else(|| not_stored(d, app, version));
    let (before, after) = (get(old)?, get(new)?);
    Ok(diff(app, old, &before.commands, new, &after.commands))
}

/// "Nothing stored for that version", with the versions that are.
/// The stored list of the installed version of `app`, without asking the app: `None` when it
/// is not installed, `Err((version, why))` when that version has no list yet.
pub(crate) fn stored_of_installed(d: &Daemon, app: CraftApp) -> Option<Result<Capabilities, (String, String)>> {
    let version = installed_version(d, app).ok()?;
    Some(match stored(d, app, &version) {
        Ok(Some(caps)) => Ok(caps),
        Ok(None) => Err((version.clone(), not_stored(d, app, &version))),
        Err(e) => Err((version, e)),
    })
}

fn not_stored(d: &Daemon, app: CraftApp, version: &str) -> String {
    let name = app.display_name();
    let versions: Vec<String> = d.db.with(|c| list_capabilities(c, app)).unwrap_or_default().into_iter().map(|c| c.version).collect();
    let known = if versions.is_empty() { "none".to_owned() } else { versions.join(", ") };
    format!(
        "no commands stored for {name} {version} (stored versions: {known}). CraftCrew reads the installed version's commands when it connects to the app: `craftcrew apps start {app}`"
    )
}
