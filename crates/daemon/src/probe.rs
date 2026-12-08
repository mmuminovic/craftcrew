//! A version's commands and official MCP tools right after it is installed, read headless from
//! the release's `<app>-cli` (no window, no channel, not the user's profile), so a new version
//! is known before it first runs. The headless list lacks the commands only the window has
//! (`ui: true`); it is stored with `source = "cli"` and replaced by the app's own
//! `engine.commands` at the first connection (`crate::commands`).
//!
//! The CLI runs as `<app>-cli mcp` with [`official::headless_args_at`] (VectorCraft `--headless`,
//! else it looks for the app on 7979), held to a scratch folder
//! (`~/.craftcrew/cache/headless-probe/<app>-<version>/`, deleted afterwards) that is also its
//! `HOME` and profile folder. The list comes the way [`headless_list`] says. Each step may take
//! [`STEP_TIMEOUT`], so the whole probe ends within a minute; the process is ended in any case.

use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

use craftcrew_core::db::now_ms;
use craftcrew_core::paths::Dir;
use craftcrew_core::repo::{Capabilities, CommandsSource, get_capabilities, put_capabilities};
use craftcrew_craft::capabilities::{HeadlessList, headless_commands, headless_list, parse};
use craftcrew_craft::catalog::CATALOG;
use craftcrew_mcp::StdioClient;
use craftcrew_proto::CraftApp;
use craftcrew_proto::ipc::InstallDone;
use serde_json::{Value, json};

use crate::Daemon;
use crate::official;

/// One step of the probe: starting and `initialize`, `tools/list`, the command list. Three steps
/// make at most a minute.
const STEP_TIMEOUT: Duration = Duration::from_secs(20);

/// After an install, update, rollback or build: read the commands and tools of the installed
/// version from its `<app>-cli` when nothing is stored for it yet. A stored list is left alone
/// (the app's own, or an earlier headless one). A failure is a warning in `done`.
pub fn after_install(d: &Daemon, app: CraftApp, done: &mut InstallDone) {
    let name = app.display_name();
    let (cli, _, version) = match official::cli(d, app) {
        Ok(found) => found,
        Err(why) => {
            log::info!("{name}: the commands are read when the app first runs with its channel ({})", why.describe(app));
            return;
        }
    };
    match d.db.with(|c| get_capabilities(c, app, &version)) {
        Ok(Some(_)) => return,
        Ok(None) => {}
        Err(e) => {
            log::warn!("{name} {version}: capabilities: {e}");
            return;
        }
    }
    match read_and_store(d, app, &cli, &version) {
        Ok(caps) => crate::reviews::summarize(d, app, &caps.version),
        Err(e) => {
            log::warn!("{name} {version}: the command list was not read headless: {e}");
            done.warnings
                .push(format!("the command list of {name} {version} was not read: {e}; it is read when the app first runs with its channel"));
        }
    }
}

/// The commands and tools of the installed `version`, read headless from `cli` and stored.
pub fn read_and_store(d: &Daemon, app: CraftApp, cli: &Path, version: &str) -> Result<Capabilities, String> {
    let caps = read(d, app, cli, version)?;
    d.db.with(|c| put_capabilities(c, &caps)).map_err(|e| e.to_string())?;
    Ok(caps)
}

/// The commands and tools of the installed `version`, read headless from `cli` in a scratch
/// folder under the cache (deleted afterwards), not stored.
pub fn read(d: &Daemon, app: CraftApp, cli: &Path, version: &str) -> Result<Capabilities, String> {
    let scratch = d.paths.dir(Dir::Cache).join("headless-probe").join(format!("{app}-{version}"));
    let result = fetch_headless(app, cli, version, &scratch).map(|(commands, tools)| {
        let tools: Vec<Value> = tools.iter().map(official::classified).collect();
        log::info!(
            "{} {version}: read {} commands and {} official tools headless from {app}-cli",
            app.display_name(),
            parse(app, &commands).len(),
            tools.len()
        );
        Capabilities {
            app,
            version: version.to_owned(),
            commands,
            tools: Some(Value::Array(tools)),
            fetched_at: now_ms(),
            source: CommandsSource::Cli,
        }
    });
    if let Err(e) = std::fs::remove_dir_all(&scratch)
        && e.kind() != std::io::ErrorKind::NotFound
    {
        log::warn!("{}: {e}", scratch.display());
    }
    result
}

/// The command list (as `engine.commands` gives it) and the official MCP's tools of `cli`,
/// run headless in `scratch`.
pub fn fetch_headless(app: CraftApp, cli: &Path, version: &str, scratch: &Path) -> Result<(Value, Vec<Value>), String> {
    let files = scratch.join("files");
    std::fs::create_dir_all(&files).map_err(|e| format!("{}: {e}", files.display()))?;
    let envs = probe_env(scratch);
    for (_, dir) in &envs {
        std::fs::create_dir_all(dir).map_err(|e| format!("{dir}: {e}"))?;
    }
    let args = official::headless_args_at(app, Some(version), &files, &files);
    let mut client = StdioClient::start(cli, &args, &envs, STEP_TIMEOUT).map_err(|e| format!("{app}-cli mcp: {e}"))?;
    let tools = client.list_tools().map_err(|e| format!("{app}-cli mcp: tools/list: {e}"))?;
    let text = match headless_list(app) {
        HeadlessList::Tool(tool) => {
            let result = client.call_tool(tool, json!({})).map_err(|e| format!("{app}-cli mcp: {tool}: {e}"))?;
            let text: String = result.content.iter().filter_map(|c| c.get("text").and_then(Value::as_str)).collect();
            if result.is_error {
                return Err(format!("{app}-cli mcp: {tool}: {text}"));
            }
            text
        }
        HeadlessList::Cli(cli_args) => {
            // One process at a time.
            drop(client);
            output(cli, cli_args, &envs).map_err(|e| format!("{app}-cli {}: {e}", cli_args.join(" ")))?
        }
    };
    let commands = headless_commands(&text).map_err(|e| format!("{app}-cli: {e}"))?;
    Ok((commands, tools))
}

/// The environment of a probe: `HOME`, every app's profile variable and the XDG and Windows
/// folders point into `scratch`, so the CLI neither reads nor writes the user's settings.
/// Everything else is the daemon's own (nothing is added).
fn probe_env(scratch: &Path) -> Vec<(String, String)> {
    let home = scratch.join("home");
    let at = |path: PathBuf| path.display().to_string();
    let mut envs = vec![
        ("HOME".to_owned(), at(home.clone())),
        ("XDG_CONFIG_HOME".to_owned(), at(home.join(".config"))),
        ("XDG_DATA_HOME".to_owned(), at(home.join(".local").join("share"))),
        ("XDG_STATE_HOME".to_owned(), at(home.join(".local").join("state"))),
        ("XDG_CACHE_HOME".to_owned(), at(home.join(".cache"))),
        ("APPDATA".to_owned(), at(home.join("AppData").join("Roaming"))),
        ("LOCALAPPDATA".to_owned(), at(home.join("AppData").join("Local"))),
    ];
    // FigCraft has no variable of its own (the catalog's is not read): `HOME` holds it.
    for entry in &CATALOG {
        envs.push((entry.profile_env.to_owned(), at(scratch.join("profile").join(entry.app.as_str()))));
    }
    envs
}

/// What `cli args` prints, within [`STEP_TIMEOUT`] (then it is killed).
fn output(cli: &Path, args: &[&str], envs: &[(String, String)]) -> Result<String, String> {
    let mut child = craftcrew_proto::process::command(cli)
        .args(args)
        .envs(envs.iter().map(|(k, v)| (k.as_str(), v.as_str())))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|e| format!("{}: {e}", cli.display()))?;
    let Some(mut stdout) = child.stdout.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return Err("no output pipe".into());
    };
    // Read while it runs, so a long list never fills the pipe.
    let reader = std::thread::spawn(move || {
        let mut text = String::new();
        stdout.read_to_string(&mut text).map(|_| text)
    });
    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Ok(status),
            Ok(None) if started.elapsed() < STEP_TIMEOUT => std::thread::sleep(Duration::from_millis(50)),
            Ok(None) => break Err(format!("no answer within {} s", STEP_TIMEOUT.as_secs())),
            Err(e) => break Err(e.to_string()),
        }
    };
    if status.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    let text = reader.join().map_err(|_| "the output was not read".to_owned())?.map_err(|e| e.to_string());
    match status? {
        s if s.success() => text,
        s => Err(format!("exited with {s}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_probe_keeps_to_its_scratch_folder() {
        let scratch = Path::new("/c/cache/headless-probe/vectorcraft-0.16.0");
        let envs = probe_env(scratch);
        let get = |k: &str| envs.iter().find(|(key, _)| key == k).map(|(_, v)| v.as_str());
        assert_eq!(get("HOME"), Some("/c/cache/headless-probe/vectorcraft-0.16.0/home"));
        for var in [
            "VECTORCRAFT_CONFIG_DIR",
            "PHOTOCRAFT_CONFIG_DIR",
            "LIGHTCRAFT_CONFIG_DIR",
            "DESIGNCRAFT_CONFIG_DIR",
            "EFFECTCRAFT_CONFIG_DIR",
            "SOUNDCRAFT_CONFIG_DIR",
            "FILMCRAFT_DATA_DIR",
        ] {
            assert!(get(var).is_some_and(|v| v.starts_with("/c/cache/headless-probe/vectorcraft-0.16.0/profile/")), "{var}");
        }
        assert!(envs.iter().all(|(_, v)| v.starts_with("/c/cache/headless-probe/vectorcraft-0.16.0/")), "{envs:?}");
    }
}
