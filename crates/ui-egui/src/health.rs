//! Settings › Health: what `doctor` found on this computer that the other cards do not show.
//! The settings file (`config.toml` that cannot be read stops every task; `Push::Settings` says so
//! the moment it happens), the narrator's programs (`afconvert`, `afplay`) and Edge TTS, API key
//! variables found in the environment (their names), the user's own MCP servers and skills that an
//! agent CLI loads besides CraftCrew's, and one line on the media tools (their own group,
//! Settings › Media tools, has the rows and the installs: this card only says how they stand).
//!
//! [`Health::findings`] turns the report into lines; [`card`] draws them.

use craftcrew_proto::deps::{DepState, DepStatus};
use craftcrew_proto::ipc::{DoctorReport, NarrationHealth};
use craftcrew_proto::isolation::CodexUserExtras;
use craftcrew_proto::settings::SettingsHealth;
use egui::{Align, Layout};

use crate::icons::{self, Icon};
use crate::kit::{self, Button};
use crate::shell::Action;
use crate::state::UiState;
use crate::theme::{TOKENS, font};

/// What `doctor` said, as the card needs it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Health {
    /// `doctor` has answered.
    pub known: bool,
    pub settings: SettingsHealth,
    pub narration: NarrationHealth,
    /// API variables (names) in the environment the window was started from.
    pub shell_api_vars: Vec<String>,
    /// The same for the daemon's.
    pub daemon_api_vars: Vec<String>,
    /// The user's own MCP servers that `agy` loads in every task.
    pub gemini_mcp_servers: Vec<String>,
    pub codex: CodexUserExtras,
    pub deps: Vec<DepStatus>,
}

/// How much a line matters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Ok,
    /// Worth knowing; nothing is wrong.
    Note,
    /// Something will not work.
    Warning,
    /// Nothing works until it is fixed.
    Problem,
}

/// One line of the card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub level: Level,
    pub title: String,
    pub text: String,
    /// "Show config.toml": the line can lead to the settings file.
    pub show_settings: bool,
}

impl Finding {
    fn new(level: Level, title: &str, text: impl Into<String>) -> Self {
        Self { level, title: title.to_owned(), text: text.into(), show_settings: false }
    }
}

/// The narrator's lines.
pub const EDGE: &str = "Free narration (Edge TTS)";
pub const CONVERT: &str = "Narration as WAV (afconvert)";
pub const PLAY: &str = "Playing sound (afplay)";

fn listed(names: &[String]) -> String {
    names.join(", ")
}

impl Health {
    pub fn of(report: &DoctorReport) -> Self {
        Self {
            known: true,
            settings: report.settings.clone(),
            narration: report.narration.clone(),
            shell_api_vars: report.shell_api_vars.clone(),
            daemon_api_vars: report.daemon_api_vars.clone(),
            gemini_mcp_servers: report.gemini_user_mcp_servers.clone(),
            codex: report.codex_user.clone(),
            deps: report.deps.clone(),
        }
    }

    /// The worst of the lines: what the card's badge and the sidebar say.
    pub fn level(&self) -> Level {
        self.findings().iter().map(|f| f.level).max().unwrap_or(Level::Ok)
    }

    /// How many lines say something is wrong.
    pub fn troubles(&self) -> usize {
        self.findings().iter().filter(|f| f.level >= Level::Warning).count()
    }

    /// The card's lines, in its order.
    pub fn findings(&self) -> Vec<Finding> {
        let mut out = vec![self.settings_file()];
        out.extend(self.narrator());
        out.push(self.api_variables());
        out.extend(self.own_servers());
        out.extend(self.media_tools());
        out
    }

    fn settings_file(&self) -> Finding {
        const TITLE: &str = "Settings file";
        let s = &self.settings;
        if let Some(error) = &s.error {
            let waiting = match s.waiting_tasks {
                0 => String::new(),
                1 => " 1 task waits for it.".to_owned(),
                n => format!(" {n} tasks wait for it."),
            };
            let mut f =
                Finding::new(Level::Problem, TITLE, format!("config.toml cannot be used: {error}. No task starts until it is fixed.{waiting}"));
            f.show_settings = true;
            return f;
        }
        if !s.unknown.is_empty() {
            let names: Vec<String> = s
                .unknown
                .iter()
                .map(|u| match &u.nearest {
                    Some(nearest) => format!("{} (did you mean {nearest}?)", u.key),
                    None => u.key.clone(),
                })
                .collect();
            let (count, verb) = if names.len() == 1 { ("A setting".to_owned(), "is") } else { (format!("{} settings", names.len()), "are") };
            let mut f = Finding::new(
                Level::Warning,
                TITLE,
                format!("{count} in config.toml {verb} not known and changes nothing: {}. What was meant keeps its default.", listed(&names)),
            );
            f.show_settings = true;
            return f;
        }
        Finding::new(Level::Ok, TITLE, "config.toml is read as it is written.")
    }

    fn narrator(&self) -> Vec<Finding> {
        let n = &self.narration;
        let mac = cfg!(target_os = "macos");
        let edge = match (n.edge_ok, &n.edge_problem) {
            (Some(true), _) => Finding::new(Level::Ok, EDGE, "The last narration with the free Edge voices worked."),
            (Some(false), problem) => Finding::new(
                Level::Warning,
                EDGE,
                format!(
                    "The last narration with the Edge voices failed: {}. It needs the internet.",
                    problem.as_deref().unwrap_or("no reason given")
                ),
            ),
            (None, _) => Finding::new(Level::Note, EDGE, "Not used yet since the daemon started: the first narration or preview tries it."),
        };
        let convert = if n.afconvert {
            Finding::new(Level::Ok, CONVERT, "Found: narration is saved as WAV for the apps.")
        } else if mac {
            Finding::new(
                Level::Warning,
                CONVERT,
                "afconvert was not found: narration stays MP3 and cannot be saved as WAV. It is part of macOS (/usr/bin/afconvert).",
            )
        } else {
            Finding::new(Level::Note, CONVERT, "afconvert is a macOS program: here narration is converted another way or stays MP3.")
        };
        let play = if n.afplay {
            Finding::new(Level::Ok, PLAY, "Found: voice previews and sounds play in the window.")
        } else if mac {
            Finding::new(
                Level::Warning,
                PLAY,
                "afplay was not found: voice previews and the play button of a sound make no sound. It is part of macOS (/usr/bin/afplay).",
            )
        } else {
            Finding::new(Level::Note, PLAY, "afplay is a macOS program: here a sound opens in the system's player instead.")
        };
        vec![edge, convert, play]
    }

    fn api_variables(&self) -> Finding {
        const TITLE: &str = "API keys in the environment";
        let mut where_: Vec<String> = Vec::new();
        if !self.daemon_api_vars.is_empty() {
            where_.push(format!("{} in the daemon's environment", listed(&self.daemon_api_vars)));
        }
        if !self.shell_api_vars.is_empty() {
            where_.push(format!("{} where this window was started", listed(&self.shell_api_vars)));
        }
        if where_.is_empty() {
            return Finding::new(Level::Ok, TITLE, "None found. Agents run on your subscriptions only.");
        }
        Finding::new(
            Level::Warning,
            TITLE,
            format!(
                "Found {}. CraftCrew's agents never get them and stay on your subscriptions, but a claude or codex you run by hand there would bill the API.",
                where_.join("; ")
            ),
        )
    }

    fn own_servers(&self) -> Vec<Finding> {
        let mut out = Vec::new();
        if !self.gemini_mcp_servers.is_empty() {
            out.push(Finding::new(
                Level::Note,
                "Antigravity's own MCP servers",
                format!(
                    "A Gemini task also loads your own MCP servers ({}), from ~/.gemini/config/mcp_config.json: agy cannot leave them out.",
                    listed(&self.gemini_mcp_servers)
                ),
            ));
        }
        let c = &self.codex;
        if !c.is_empty() {
            out.push(Finding::new(Level::Note, "Codex's own skills and MCP servers", c.lines().join(" ")));
        }
        out
    }

    /// One line on the media tools: how many of the required ones are missing. The rows and the
    /// installs are Settings › Media tools.
    fn media_tools(&self) -> Option<Finding> {
        const TITLE: &str = "Media tools";
        if self.deps.is_empty() {
            return None;
        }
        let wrong = |d: &&DepStatus| matches!(d.state, DepState::Missing | DepState::TooOld | DepState::Incomplete);
        let required: Vec<String> = self.deps.iter().filter(|d| !d.optional).filter(wrong).map(|d| d.title.clone()).collect();
        let optional: Vec<String> = self.deps.iter().filter(|d| d.optional).filter(wrong).map(|d| d.title.clone()).collect();
        Some(if !required.is_empty() {
            Finding::new(
                Level::Warning,
                TITLE,
                format!("Not ready: {}. Videos and sound cannot be read or edited without them; see Media tools in the Settings.", listed(&required)),
            )
        } else if !optional.is_empty() {
            Finding::new(Level::Note, TITLE, format!("The required ones are ready. Optional and not ready: {}.", listed(&optional)))
        } else {
            Finding::new(Level::Ok, TITLE, "Ready.")
        })
    }
}

fn mark(level: Level) -> (Icon, egui::Color32) {
    let t = TOKENS;
    match level {
        Level::Ok => (Icon::CheckCircle, t.ok),
        Level::Note => (Icon::Info, t.faint),
        Level::Warning => (Icon::Alert, t.warn),
        Level::Problem => (Icon::XCircle, t.danger),
    }
}

/// The card: a line per finding (what is wrong first is not reordered: the order is fixed, so a
/// line is where it was the last time), "Check again", and the settings file where a line is
/// about it.
pub fn card(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let health = state.health.clone();
    let sub = if !health.known {
        "Checking this computer…".to_owned()
    } else {
        match health.troubles() {
            0 => "Everything CraftCrew checks on this computer is fine".to_owned(),
            1 => "1 thing needs a look".to_owned(),
            n => format!("{n} things need a look"),
        }
    };
    crate::settings_screen::group(ui, Icon::Gauge, "Health", &sub, |ui| {
        if !health.known {
            ui.horizontal(|ui| {
                ui.add(egui::Spinner::new().size(14.0).color(t.accent_text));
                ui.label(kit::text("Asking the daemon what it found (the agents' CLIs answer slowly)…", font::body(), t.muted));
            });
            return;
        }
        ui.spacing_mut().item_spacing.y = 10.0;
        for f in health.findings() {
            let (icon, color) = mark(f.level);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                icons::show(ui, icon, 16.0, color);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(kit::text(&f.title, font::body_strong(), t.text));
                    let color = match f.level {
                        Level::Problem => t.danger_text,
                        Level::Warning => t.warn_text,
                        Level::Ok | Level::Note => t.muted,
                    };
                    ui.add(egui::Label::new(kit::text(&f.text, font::small(), color)).wrap());
                    if f.show_settings
                        && let Some(path) = state.settings.path.clone()
                        && ui.add(Button::ghost(crate::platform::in_file_manager("Show config.toml")).small().icon(Icon::Reveal)).clicked()
                    {
                        actions.push(Action::Reveal(path));
                    }
                });
            });
        }
        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
            if ui
                .add(Button::secondary("Check again").small().icon(Icon::Refresh))
                .on_hover_text("Asks the daemon again: the agents' CLIs, the apps, the narrator's programs, the environment. No prompt is sent.")
                .clicked()
            {
                actions.push(Action::RecheckAgents);
            }
        });
    });
}

/// What to say on every screen when the settings file became unusable: no task starts while it
/// is so. `None` when it reads.
pub fn settings_notice(settings: &SettingsHealth) -> Option<(String, String)> {
    let error = settings.error.as_deref()?;
    Some(("config.toml cannot be used, so no task starts. Settings › Health says what is wrong.".to_owned(), error.to_owned()))
}

#[cfg(test)]
mod tests {
    use craftcrew_proto::settings::UnknownSetting;

    use super::*;

    fn fine() -> Health {
        Health {
            known: true,
            narration: NarrationHealth { edge_ok: Some(true), afconvert: true, afplay: true, ..NarrationHealth::default() },
            ..Health::default()
        }
    }

    fn line(h: &Health, title: &str) -> Finding {
        h.findings().into_iter().find(|f| f.title == title).unwrap_or_else(|| Finding::new(Level::Ok, title, "(no such line)"))
    }

    #[test]
    fn a_healthy_computer_has_nothing_to_look_at() {
        let h = fine();
        assert_eq!((h.level(), h.troubles()), (Level::Ok, 0));
        assert_eq!(
            h.findings().iter().map(|f| f.title.as_str()).collect::<Vec<_>>(),
            ["Settings file", EDGE, CONVERT, PLAY, "API keys in the environment"]
        );
    }

    #[test]
    fn what_is_wrong_is_said_with_what_follows_from_it() {
        // The settings file.
        let mut h = fine();
        h.settings = SettingsHealth { error: Some("line 4: expected a value".into()), unknown: vec![], waiting_tasks: 2 };
        let f = line(&h, "Settings file");
        assert_eq!((f.level, f.show_settings), (Level::Problem, true));
        assert_eq!(f.text, "config.toml cannot be used: line 4: expected a value. No task starts until it is fixed. 2 tasks wait for it.");
        assert_eq!(h.level(), Level::Problem);
        h.settings = SettingsHealth {
            error: None,
            unknown: vec![UnknownSetting { key: "sessions.ask_frist".into(), nearest: Some("sessions.ask_first".into()) }],
            waiting_tasks: 0,
        };
        let f = line(&h, "Settings file");
        assert_eq!(f.level, Level::Warning);
        assert!(
            f.text.starts_with("A setting in config.toml is not known and changes nothing: sessions.ask_frist (did you mean sessions.ask_first?)."),
            "{}",
            f.text
        );
        // The narrator's programs.
        let mut h = fine();
        h.narration.afplay = false;
        h.narration.edge_ok = Some(false);
        h.narration.edge_problem = Some("no route to host".into());
        let play = line(&h, PLAY);
        if cfg!(target_os = "macos") {
            assert_eq!(play.level, Level::Warning);
            assert!(play.text.starts_with("afplay was not found: voice previews and the play button of a sound make no sound."), "{}", play.text);
            assert_eq!(h.troubles(), 2);
        } else {
            assert_eq!(play.level, Level::Note);
        }
        assert_eq!(line(&h, EDGE).text, "The last narration with the Edge voices failed: no route to host. It needs the internet.");
        // API variables: the names, and where.
        let mut h = fine();
        h.daemon_api_vars = vec!["ANTHROPIC_API_KEY".into()];
        h.shell_api_vars = vec!["OPENAI_API_KEY".into(), "ANTHROPIC_API_KEY".into()];
        let f = line(&h, "API keys in the environment");
        assert_eq!(f.level, Level::Warning);
        assert!(
            f.text
                .starts_with("Found ANTHROPIC_API_KEY in the daemon's environment; OPENAI_API_KEY, ANTHROPIC_API_KEY where this window was started."),
            "{}",
            f.text
        );
        // The user's own servers are a note, not a fault.
        let mut h = fine();
        h.gemini_mcp_servers = vec!["figma".into(), "notion".into()];
        let f = line(&h, "Antigravity's own MCP servers");
        assert_eq!(f.level, Level::Note);
        assert!(f.text.contains("(figma, notion)"));
        assert_eq!(h.troubles(), 0);
    }

    #[test]
    fn the_media_tools_get_one_line() {
        let dep = |title: &str, optional: bool, state: DepState| DepStatus {
            id: craftcrew_proto::deps::DepId::ALL[0],
            title: title.into(),
            purpose: String::new(),
            optional,
            state,
            path: None,
            version: None,
            lacking: vec![],
            problem: None,
            recipe: None,
            checked_at: 0,
            deep: false,
        };
        let mut h = fine();
        assert!(h.findings().iter().all(|f| f.title != "Media tools"), "nothing known: no line");
        h.deps =
            vec![dep("FFmpeg (full build)", false, DepState::Missing), dep("Whisper", true, DepState::Missing), dep("Python", false, DepState::Ok)];
        let f = line(&h, "Media tools");
        assert_eq!(f.level, Level::Warning);
        assert!(f.text.starts_with("Not ready: FFmpeg (full build)."), "{}", f.text);
        h.deps = vec![dep("FFmpeg (full build)", false, DepState::Ok), dep("Whisper", true, DepState::Missing)];
        assert_eq!(line(&h, "Media tools").text, "The required ones are ready. Optional and not ready: Whisper.");
        // A tool that did not answer is never called missing.
        h.deps = vec![dep("FFmpeg (full build)", false, DepState::Unknown)];
        assert_eq!(line(&h, "Media tools").level, Level::Ok);
    }
}
