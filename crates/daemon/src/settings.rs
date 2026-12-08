//! How `config.toml` stands, said where the user looks: a file that cannot be used (no task
//! starts until it is fixed) and settings CraftCrew does not know (a name typed wrong changes
//! nothing) are in `doctor`, in the log once per change, and pushed to the clients
//! (`Push::Settings`).

use std::sync::{Mutex, PoisonError};
use std::time::SystemTime;

use craftcrew_core::config::{Config, ConfigError, load_config, unknown_settings};
use craftcrew_proto::ipc::Push;
use craftcrew_proto::settings::{SettingsHealth, UnknownSetting};

use crate::Daemon;

/// What was said last, so the same thing is not said every time the scheduler looks.
#[derive(Default)]
pub(crate) struct State {
    told: Mutex<Told>,
}

#[derive(Default)]
struct Told {
    /// The file the unknown settings were read from (its time and size): read again when it changes.
    file: Option<(SystemTime, u64)>,
    error: Option<String>,
    unknown: Vec<UnknownSetting>,
}

/// The file as it stands now (`doctor`).
pub fn health(d: &Daemon) -> SettingsHealth {
    health_of(d, &load_config(&d.paths))
}

/// The configuration for the scheduler: `None` while the file cannot be used. What is wrong with
/// the file is logged and pushed when it changes, and when it is right again.
pub(crate) fn load(d: &Daemon) -> Option<Config> {
    let file = stamp(d);
    let config = load_config(&d.paths);
    if config.is_ok() {
        // The file did not change since it was looked at: its unknown settings did not either.
        let told = d.settings.told.lock().unwrap_or_else(PoisonError::into_inner);
        if told.error.is_none() && told.file.is_some() && told.file == file {
            return config.ok();
        }
    }
    tell(d, &health_of(d, &config), file);
    config.ok()
}

fn health_of(d: &Daemon, config: &Result<Config, ConfigError>) -> SettingsHealth {
    match config {
        Ok(_) => SettingsHealth { error: None, unknown: unknown_settings(&d.paths).unwrap_or_default(), waiting_tasks: 0 },
        Err(e) => SettingsHealth { error: Some(one_line(&e.to_string())), unknown: Vec::new(), waiting_tasks: crate::runner::waiting(d) },
    }
}

fn stamp(d: &Daemon) -> Option<(SystemTime, u64)> {
    let meta = std::fs::metadata(d.paths.config_file()).ok()?;
    Some((meta.modified().ok()?, meta.len()))
}

/// Say `health` if it is not what was said last.
fn tell(d: &Daemon, health: &SettingsHealth, file: Option<(SystemTime, u64)>) {
    {
        let mut told = d.settings.told.lock().unwrap_or_else(PoisonError::into_inner);
        let same = told.error == health.error && told.unknown == health.unknown;
        let was_ok = told.error.is_none() && told.unknown.is_empty();
        told.file = file;
        if same {
            return;
        }
        told.error.clone_from(&health.error);
        told.unknown.clone_from(&health.unknown);
        match &health.error {
            Some(_) => {
                for line in health.lines() {
                    log::error!("settings: {line}");
                }
            }
            None if health.unknown.is_empty() => {
                if !was_ok {
                    log::info!("settings: {} is used as it is written again", d.paths.config_file().display());
                }
            }
            None => {
                for line in health.lines() {
                    log::warn!("settings: {}: {line}", d.paths.config_file().display());
                }
            }
        }
    }
    d.server.push(&Push::Settings(health.clone()));
}

/// A parse error of the TOML reader in one line: it comes with a drawing of the place
/// (`1 | max_turns = = 5` and a caret under it), which a log line and `doctor` cannot hold.
/// "…: TOML parse error at line 1, column 13: invalid string (`max_turns = = 5`)".
fn one_line(message: &str) -> String {
    let lines: Vec<&str> = message.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let Some(caret) = lines.iter().position(|l| l.starts_with('|') && l.contains('^')) else {
        return lines.join(" ");
    };
    let head = lines.iter().take(caret).filter(|l| !l.starts_with('|') && !is_source_line(l)).copied().collect::<Vec<_>>().join(" ");
    let source = lines.iter().take(caret).find(|l| is_source_line(l)).and_then(|l| l.split_once('|')).map(|(_, text)| text.trim());
    let why = lines.iter().skip(caret + 1).copied().collect::<Vec<_>>().join(", ");
    match (why.is_empty(), source) {
        (false, Some(source)) => format!("{head}: {why} (`{source}`)"),
        (false, None) => format!("{head}: {why}"),
        (true, Some(source)) => format!("{head} (`{source}`)"),
        (true, None) => head,
    }
}

/// `12 | text`: the line of the file in the reader's drawing.
fn is_source_line(line: &str) -> bool {
    line.split_once('|').is_some_and(|(n, _)| !n.trim().is_empty() && n.trim().chars().all(|c| c.is_ascii_digit()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_parse_error_fits_one_line() {
        // As the TOML reader writes it (the real one is in the CLI's `settings_health` test).
        let e = "TOML parse error at line 1, column 13\n  |\n1 | max_turns = = 5\n  |             ^\nstring values must be quoted, expected literal string\n";
        let line = one_line(&format!("/h/config.toml is not valid: {e}"));
        assert_eq!(
            line,
            "/h/config.toml is not valid: TOML parse error at line 1, column 13: string values must be quoted, expected literal string (`max_turns = = 5`)"
        );
        assert_eq!(one_line("unknown app \"x\" in \"apps.x\""), "unknown app \"x\" in \"apps.x\"");
        assert_eq!(one_line("a\n  b\n\nc"), "a b c");
    }
}
