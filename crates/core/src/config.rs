//! `~/.craftcrew/config.toml`: the one configuration every part of CraftCrew reads.
//!
//! The file is created with commented defaults on first use. `set` and `save` edit it through
//! `toml_edit`, so the user's comments and layout survive; every edit is re-parsed before it
//! is written, and an edit that would not load leaves the old file in place.

use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write as _};
use std::path::{Path, PathBuf};

use craftcrew_proto::settings::UnknownSetting;
use craftcrew_proto::{AgentKind, AppSource, CraftApp, PermissionMode, RunMode, SessionMode, TtsProvider};
use serde::{Deserialize, Serialize};
use toml_edit::{Array, DocumentMut, Item, Table, TableLike, Value};

use crate::paths::{Paths, PathsError};

/// The configuration, with defaults for everything the file leaves out.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Folders searched for installed ArtCraft apps (`~` is the user's home).
    pub app_dirs: Vec<PathBuf>,
    /// Where new official releases are installed.
    pub install_dir: PathBuf,
    pub default_agent: AgentKind,
    pub default_mode: RunMode,
    /// Global default permission mode; `[apps.<app>]` may override it per app.
    pub default_permission: PermissionMode,
    /// The desktop app asks before running in `dangerous` mode; the CLI never asks.
    pub confirm_dangerous: bool,
    /// A task in `dangerous` mode still asks before an app that is open without the control
    /// channel is restarted with it (`Hub::ready`). `false` (the default): it restarts the app
    /// itself, the regular way, and writes it to the audit; the other modes always ask.
    pub ask_before_restart_in_dangerous: bool,
    /// Most turns an agent may take in one task.
    pub max_turns: u32,
    /// Seconds to wait for the user to approve a risky action before refusing it.
    pub approval_timeout_s: u64,
    /// Agents get only the CraftCrew MCP hub, none of the user's own MCP servers
    /// (`claude --strict-mcp-config`; Codex: `-c mcp_servers.<name>.enabled=false` for each server
    /// in `~/.codex/config.toml`; `agy` cannot leave its own out).
    pub isolate_mcp: bool,
    /// Agents get only CraftCrew's skills (and the CLI's built-in ones), none of the user's own:
    /// Claude Code none from `~/.claude` (`claude --setting-sources project,local`), Codex none
    /// from `~/.agents/skills` and `~/.codex/skills` and no plugins (`-c features.plugins=false`,
    /// `-c skills.config=[…]`).
    pub isolate_skills: bool,
    pub concurrency: Concurrency,
    /// `[agents.<agent>]`: the model and effort each agent uses when a task does not choose.
    pub agents: Agents,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub apps: BTreeMap<CraftApp, AppConfig>,
    pub updates: Updates,
    pub apps_lifecycle: AppsLifecycle,
    pub ui: Ui,
    pub skills: Skills,
    pub sessions: Sessions,
    pub narration: Narration,
    pub images: Images,
    pub hub: HubSettings,
    pub media: Media,
    pub history: History,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            // Bundles are a macOS thing; elsewhere apps are portable installs in `~/.craftcrew/apps`.
            app_dirs: if cfg!(target_os = "macos") { vec!["/Applications".into(), "~/Applications".into()] } else { Vec::new() },
            install_dir: if cfg!(target_os = "macos") { "/Applications".into() } else { PathBuf::new() },
            default_agent: AgentKind::Claude,
            default_mode: RunMode::PerApp,
            default_permission: PermissionMode::Standard,
            confirm_dangerous: true,
            ask_before_restart_in_dangerous: false,
            max_turns: 40,
            approval_timeout_s: 300,
            isolate_mcp: true,
            isolate_skills: true,
            concurrency: Concurrency::default(),
            agents: Agents::default(),
            apps: BTreeMap::new(),
            updates: Updates::default(),
            apps_lifecycle: AppsLifecycle::default(),
            ui: Ui::default(),
            skills: Skills::default(),
            sessions: Sessions::default(),
            narration: Narration::default(),
            images: Images::default(),
            hub: HubSettings::default(),
            media: Media::default(),
            history: History::default(),
        }
    }
}

/// `[agents.<agent>]`: what an agent uses when a task does not choose; empty: the CLI's own
/// default. Not checked when read: a model or effort the CLI does not offer is refused when a task
/// is sent (`craftcrew agents models` lists what each offers).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AgentDefaults {
    pub model: String,
    pub effort: String,
}

impl AgentDefaults {
    pub fn model(&self) -> Option<String> {
        Some(self.model.trim().to_owned()).filter(|m| !m.is_empty())
    }

    pub fn effort(&self) -> Option<String> {
        Some(self.effort.trim().to_owned()).filter(|e| !e.is_empty())
    }
}

/// `[agents]`: one table per agent.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Agents {
    pub claude: AgentDefaults,
    pub codex: AgentDefaults,
    pub gemini: AgentDefaults,
}

impl Agents {
    pub fn of(&self, agent: AgentKind) -> &AgentDefaults {
        match agent {
            AgentKind::Claude => &self.claude,
            AgentKind::Codex => &self.codex,
            AgentKind::Gemini => &self.gemini,
        }
    }
}

/// How many tasks may run at once.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Concurrency {
    pub global: u32,
    /// Per app with a window: tasks in one app share its window and document.
    pub per_app: u32,
    pub claude: u32,
    pub codex: u32,
    pub gemini: u32,
}

impl Default for Concurrency {
    fn default() -> Self {
        Self { global: 3, per_app: 1, claude: 2, codex: 2, gemini: 1 }
    }
}

/// `[apps.<app>]`: settings for one ArtCraft app.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    /// The `.app` bundle, when it is not in one of `app_dirs`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<PathBuf>,
    /// Control channel port, instead of the app's default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub control_port: Option<u16>,
    /// Control channel token (PhotoCraft).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_file: Option<PathBuf>,
    /// Folders the app may read files from when driven by CraftCrew.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub automation_read_roots: Vec<PathBuf>,
    /// Folders the app may write files to when driven by CraftCrew.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub automation_write_roots: Vec<PathBuf>,
    /// Permission mode for this app, instead of the global `default_permission`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_permission: Option<PermissionMode>,
    /// The official `<app>-cli`, instead of the one CraftCrew installed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cli_path: Option<PathBuf>,
    /// Turn the control channel on even when the app is opened from the Dock or Finder
    /// (`launchctl setenv`, applied again by the daemon at start).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub always_on: bool,
    /// Where the app comes from: the official package, or built from its git repository.
    #[serde(skip_serializing_if = "is_release")]
    pub source: AppSource,
    /// The git repository to build from; `None`: `https://github.com/<owner>/<app>` (the app's GitHub
    /// account in the catalog: `storytold` for the official apps).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repo: Option<String>,
    /// The tag (or other ref) to build; `None` or empty: `v<version>` of the latest release.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub git_ref: Option<String>,
}

fn is_release(source: &AppSource) -> bool {
    *source == AppSource::Release
}

/// Official releases and updates.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Updates {
    pub check_every_hours: u32,
    /// Latest release of an app; `{app}` is replaced by its name. Tests use a local `file://`.
    pub release_url: String,
    /// The release of one version (`craftcrew install-cli` takes the installed one); `{app}` and
    /// `{version}` are replaced.
    pub release_tag_url: String,
    /// Previous `.app` versions kept in `~/.craftcrew/old-versions` for rolling back.
    pub keep_old_versions: u32,
    /// CraftCrew's own newest release; a newer one is offered with an Update button (it is never
    /// installed by itself). Tests use a local `file://`.
    pub self_release_url: String,
}

impl Default for Updates {
    fn default() -> Self {
        Self {
            check_every_hours: 6,
            release_url: "https://api.github.com/repos/{owner}/{app}/releases/latest".into(),
            release_tag_url: "https://api.github.com/repos/{owner}/{app}/releases/tags/v{version}".into(),
            keep_old_versions: 2,
            self_release_url: "https://api.github.com/repos/mmuminovic/craftcrew/releases/latest".into(),
        }
    }
}

/// The CraftCrew desktop app.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ui {
    /// Port of the desktop app's own control channel (`ui.screenshot`, …).
    pub control_port: u16,
    /// macOS notifications from the desktop app: a task done, failed, waiting for an approval,
    /// a subscription limit, a new official release. Off until turned on.
    pub notifications: bool,
}

impl Default for Ui {
    fn default() -> Self {
        Self { control_port: 7990, notifications: false }
    }
}

/// `[skills]`: the skills agents get in their working folder (`craftcrew_core::skills`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Skills {
    /// Skills agents do not get unless a session chooses them (by name).
    pub disabled: Vec<String>,
    /// The user's own skill libraries (`~/.claude/skills`, `~/.agents/skills`): folders a session
    /// may choose text skills from (`craftcrew_core::skill_sources`). Empty: none is looked at.
    pub sources: Vec<String>,
}

/// `[apps_lifecycle]`: when CraftCrew quits the apps it started itself (never the ones the user
/// opened), the regular way, so they still ask about unsaved changes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppsLifecycle {
    /// Quit them when the daemon stops (`craftcrew daemon --stop`, closing the desktop app).
    pub quit_on_daemon_stop: bool,
    /// Quit them after this many minutes with no task running; `0`: never.
    pub idle_quit_minutes: u32,
}

impl Default for AppsLifecycle {
    fn default() -> Self {
        Self { quit_on_daemon_stop: true, idle_quit_minutes: 0 }
    }
}

/// `[history]`: how long CraftCrew keeps its own past (`crate::retention`). Both `0` (the
/// default): everything is kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct History {
    /// Days the tasks that are one app command, the files in `prompts/` and the command lists of
    /// old app versions are kept; `0`: for good.
    pub keep_days: u32,
    /// Days the events of a task (what the agent reported step by step) are kept; `0`: for good.
    /// A task's prompt, answer and files, the audit and the events of each session's last message
    /// stay whatever this says.
    pub keep_events_days: u32,
}

/// `[sessions]`: conversations in one folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sessions {
    /// How a new session gives its messages to agents: an agent per app (each app its own agent
    /// and conversation, several apps through a coordinator) or one agent for every app.
    pub default_mode: SessionMode,
    /// A message starts a fresh agent conversation (with the session's journal) instead of
    /// resuming the last one when that one's last request read more than this many tokens;
    /// `0`: always resume.
    pub fresh_after_tokens: u64,
    /// The model of the coordinator, which plans a message for several apps in a session with an
    /// agent per app and writes its answer (a cheaper one will do); empty: the message's own.
    pub coordinator_model: String,
    /// The coordinator's effort; empty: the message's own.
    pub coordinator_effort: String,
    /// A session's agent may ask a quick quiz before it works, when the request can go clearly
    /// different ways or the user's own material would make it far better
    /// (`craftcrew_proto::questions`); `false`: it always decides itself.
    pub ask_first: bool,
    /// In work in phases, each phase starts a fresh agent conversation: the plan, the reports of
    /// the phases it builds on and the journal carry what it needs; `false`: it goes on with the
    /// lane's conversation.
    pub phase_fresh: bool,
    /// Work in phases, the default of a new project: the plan and every phase that ends well are
    /// approved by themselves (as Approve, locked the same way).
    pub auto_accept: bool,
    /// Work in phases, the default of a new project: after an approval (the user's or
    /// Auto-accept's) the next phase starts by itself; `false`: it waits for `phases.start_next`.
    pub auto_next: bool,
    /// Most turns an agent may take in one run of a part of a session (a message, a step of a
    /// crew, a phase), unless the message says its own; outside sessions: `max_turns`.
    pub max_turns: u32,
    /// How many times a part of a session that ran out of its turns goes on by itself, in the
    /// same conversation, before it fails; `0`: it fails the first time.
    pub auto_continue: u32,
    /// A running part of a session whose agent gave no sign for this many minutes is marked as
    /// stalled (it is not stopped); a job the hub follows may be silent for `hub.job_minutes`.
    /// `0`: nothing is marked.
    pub stall_minutes: u32,
    /// A part of a session whose run takes longer than this many minutes is stopped (its end
    /// reason: `timed_out`); the time it waits for the user's approval is not counted. `0`: no
    /// limit.
    pub max_minutes: u32,
}

impl Sessions {
    /// How long a running part may be silent before it is marked as stalled; `None`: never.
    pub fn stall_after(&self) -> Option<std::time::Duration> {
        (self.stall_minutes > 0).then(|| std::time::Duration::from_secs(u64::from(self.stall_minutes) * 60))
    }

    /// How long one run of a part may take; `None`: as long as it does.
    pub fn run_limit(&self) -> Option<std::time::Duration> {
        (self.max_minutes > 0).then(|| std::time::Duration::from_secs(u64::from(self.max_minutes) * 60))
    }
}

impl Default for Sessions {
    fn default() -> Self {
        Self {
            default_mode: SessionMode::PerApp,
            fresh_after_tokens: 150_000,
            coordinator_model: String::new(),
            coordinator_effort: String::new(),
            ask_first: true,
            phase_fresh: true,
            auto_accept: false,
            auto_next: false,
            max_turns: 80,
            auto_continue: 2,
            stall_minutes: 20,
            max_minutes: 0,
        }
    }
}

/// `[images]`: pictures made from a prompt by an agent CLI's own image tool, on that agent's
/// subscription (the hub's `generate_image`). A session's Options › Images may say otherwise.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Images {
    /// Agents may make pictures with `generate_image`.
    pub generate: bool,
    /// How many pictures one message may make before the user is asked to allow each further one.
    pub max_per_message: u32,
}

impl Default for Images {
    fn default() -> Self {
        Self { generate: true, max_per_message: crate::generate::MAX_PER_MESSAGE }
    }
}

/// `[hub]`: what the CraftCrew MCP hub lets one answer and one tool list cost the agent that
/// reads them (`craftcrew_core::hub::HubLimits`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HubSettings {
    /// Most official tools of one app in the agent's tool list; the others are reached through
    /// `app_tools` and `app_tool`. 0: none is listed.
    pub official_tools: u32,
    /// Most kilobytes of one app's official tool definitions in the tool list.
    pub official_tools_kb: u32,
    /// Most characters of one answer's text; a longer reply is cut and saved whole in the task's
    /// `replies` folder.
    pub reply_chars: u32,
    /// The longest edge, in pixels, of a picture an answer carries (the file stays whole).
    pub screenshot_px: u32,
    /// Most kilobytes of a picture an answer carries.
    pub screenshot_kb: u32,
    /// How many minutes a long job of a video or audio app (a FilmCraft export, an EffectCraft
    /// render, a SoundCraft bounce) is followed before the answer is that it still runs.
    pub job_minutes: u32,
}

impl Default for HubSettings {
    fn default() -> Self {
        Self { official_tools: 12, official_tools_kb: 16, reply_chars: 30_000, screenshot_px: 1568, screenshot_kb: 400, job_minutes: 60 }
    }
}

impl HubSettings {
    /// How long a long job is followed.
    pub fn job_limit(&self) -> std::time::Duration {
        std::time::Duration::from_secs(u64::from(self.job_minutes.max(1)) * 60)
    }

    /// The settings as the hub takes them.
    pub fn limits(&self) -> crate::hub::HubLimits {
        let n = |v: u32| usize::try_from(v).unwrap_or(usize::MAX);
        crate::hub::HubLimits {
            reply_chars: n(self.reply_chars),
            shot_side: self.screenshot_px,
            shot_bytes: n(self.screenshot_kb).saturating_mul(1000),
            official_tools: n(self.official_tools),
            official_bytes: n(self.official_tools_kb).saturating_mul(1000),
        }
    }
}

/// `[media]`: the media tools (`craftcrew_core::deps`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Media {
    /// A folder with the user's own copy of ffmpeg-skill, used instead of the pinned one under
    /// `~/.craftcrew/tools` (`~` is the user's home); empty: the pinned one.
    pub skill_dir: String,
    /// How many minutes a media tool started in the background (`media_run {background: true}`)
    /// may work before it is stopped.
    pub job_minutes: u32,
}

impl Default for Media {
    fn default() -> Self {
        Self { skill_dir: String::new(), job_minutes: 120 }
    }
}

impl Media {
    /// How long a background media job may run.
    pub fn job_limit(&self) -> std::time::Duration {
        std::time::Duration::from_secs(u64::from(self.job_minutes.max(1)) * 60)
    }
}

/// `[narration]`: the narrator, which speaks a text an agent wrote (`craftcrew-tts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Narration {
    /// Who speaks when a session or a call does not say.
    pub provider: TtsProvider,
    /// Most characters in one `narrate` call.
    pub max_chars: u32,
    pub edge: EdgeNarration,
    pub elevenlabs: ElevenLabsNarration,
}

impl Default for Narration {
    fn default() -> Self {
        Self { provider: TtsProvider::Edge, max_chars: 5000, edge: EdgeNarration::default(), elevenlabs: ElevenLabsNarration::default() }
    }
}

/// `[narration.edge]`: Microsoft Edge "Read aloud" (free, no key, an unofficial endpoint).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct EdgeNarration {
    /// A locale (`en-US`, `bs-BA`).
    pub language: String,
    /// A voice's `ShortName` (`en-US-AriaNeural`).
    pub voice: String,
    /// Speaking rate, `-50%`..`+100%`.
    pub rate: String,
    /// Pitch, e.g. `+0Hz`, `-5Hz`.
    pub pitch: String,
    /// The synthesis endpoint (`wss`); tests use a local server.
    pub url: String,
    /// The voice list.
    pub voices_url: String,
    /// The Edge version the requests say they come from.
    pub client_version: String,
}

impl Default for EdgeNarration {
    fn default() -> Self {
        Self {
            language: "en-US".into(),
            voice: "en-US-AriaNeural".into(),
            rate: "+0%".into(),
            pitch: "+0Hz".into(),
            url: "wss://speech.platform.bing.com/consumer/speech/synthesize/readaloud/edge/v1".into(),
            voices_url: "https://speech.platform.bing.com/consumer/speech/synthesize/readaloud/voices/list".into(),
            client_version: "143.0.3650.75".into(),
        }
    }
}

/// `[narration.elevenlabs]`: ElevenLabs (paid; the key is in `~/.craftcrew/tokens/elevenlabs`,
/// never here).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ElevenLabsNarration {
    pub model: String,
    /// A `voice_id`; empty: none chosen yet.
    pub voice: String,
    /// The voice's name, shown in the app.
    pub voice_name: String,
    /// ISO 639-1 (`bs`, `en`); empty: the model detects it.
    pub language: String,
    /// 0.7 (slower) to 1.2 (faster).
    pub speed: f64,
    /// 0 (more expressive) to 1 (steadier).
    pub stability: f64,
    /// How closely the voice keeps to the original, 0 to 1.
    pub similarity: f64,
    /// The API's address; tests use a local server.
    pub url: String,
}

impl Default for ElevenLabsNarration {
    fn default() -> Self {
        Self {
            model: "eleven_multilingual_v2".into(),
            voice: String::new(),
            voice_name: String::new(),
            language: String::new(),
            speed: 1.0,
            stability: 0.5,
            similarity: 0.75,
            url: "https://api.elevenlabs.io".into(),
        }
    }
}

/// The apps' folders in [`DEFAULT_TOML`], which is the macOS file.
const MAC_APP_DIRS: &str = r#"# Folders where CraftCrew looks for installed ArtCraft apps (~ is your home folder).
app_dirs = ["/Applications", "~/Applications"]
# Where new official releases are installed.
install_dir = "/Applications"
"#;

/// What Linux and Windows have in their place.
const PORTABLE_APP_DIRS: &str = r#"# macOS only: folders with installed .app bundles, and where new ones go. On Linux and Windows
# CraftCrew unpacks the official portable packages into ~/.craftcrew/apps/<app>/<version>/.
app_dirs = []
install_dir = ""
"#;

/// The file written on first use: [`DEFAULT_TOML`] on macOS; elsewhere without the macOS app
/// folders.
pub fn default_toml() -> String {
    if cfg!(target_os = "macos") { DEFAULT_TOML.to_owned() } else { DEFAULT_TOML.replace(MAC_APP_DIRS, PORTABLE_APP_DIRS) }
}

/// The file written on first use on macOS: `Config::default()`, explained ([`default_toml`]).
pub const DEFAULT_TOML: &str = r#"# CraftCrew — settings.
# Change them here or with `craftcrew config set <key> <value>`; comments stay.

# Folders where CraftCrew looks for installed ArtCraft apps (~ is your home folder).
app_dirs = ["/Applications", "~/Applications"]
# Where new official releases are installed.
install_dir = "/Applications"

# Agent when a task does not say otherwise: claude | codex | gemini
default_agent = "claude"
# How tasks run: per_app (agent per app) | single (one agent for all apps)
default_mode = "per_app"
# Permission mode: read | standard | auto | dangerous ("Dangerously skip permissions")
default_permission = "standard"
# The desktop app asks for confirmation before working in dangerous mode (the CLI does not ask).
confirm_dangerous = true
# An app you opened yourself (from the Dock) has no control channel, and CraftCrew must restart it
# to work in it. A task in dangerous mode does that without asking: the app quits the regular way
# (it still asks you about unsaved changes, and is never quit by force) and the restart is in the
# audit. true: ask first, as the other modes always do.
ask_before_restart_in_dangerous = false
# Most turns an agent may take in one task.
max_turns = 40
# How many seconds to wait for you to approve a risky action before it is denied.
approval_timeout_s = 300
# Agents get only the CraftCrew MCP hub, none of your other MCP servers (Claude Code and Codex;
# Gemini's agy cannot leave its own out).
isolate_mcp = true
# Agents get only CraftCrew's skills, none of your own: Claude Code none from ~/.claude (your
# settings, CLAUDE.md and plugins there stay out too), Codex none from ~/.agents/skills and
# ~/.codex/skills and none of its plugins (with their hooks and MCP servers).
isolate_skills = true

# How many tasks may run at the same time.
[concurrency]
# in total
global = 3
# per app with a window (tasks share the same window and document)
per_app = 1
# Claude Code agents
claude = 2
# Codex agents
codex = 2
# Gemini (Antigravity CLI) agents
gemini = 1

# Model and effort each agent uses when a task does not choose: empty is the CLI's own default.
# `craftcrew agents models` lists what each CLI offers.
[agents.claude]
model = ""
effort = ""
[agents.codex]
model = ""
effort = ""
[agents.gemini]
model = ""
effort = ""

# Per-app settings: [apps.<app>] with the app's name in lowercase ([apps.vectorcraft],
# [apps.photocraft], [apps.deckcraft], …; `craftcrew apps` lists them). Everything is optional,
# for example:
#
# [apps.photocraft]
# path = "/Volumes/Tools/PhotoCraft.app"   # bundle outside the app_dirs folders
# control_port = 7878                      # control channel port
# token_file = "/path/to/token"            # control channel token
# automation_read_roots = ["~/CraftCrew"]   # where the app may read files from
# automation_write_roots = ["~/CraftCrew"]  # where the app may write files
# default_permission = "read"              # permission mode for this app only
# cli_path = "/path/to/photocraft-cli"     # the official <app>-cli
# always_on = true                         # channel even when opened from the Dock (craftcrew apps always-on)
#
# [apps.vectorcraft]
# source = "git"     # "release" (the official package, default) | "git" (build from source: craftcrew build)
# repo = "https://github.com/storytold/vectorcraft"   # the repository to build from (default: github.com/<owner>/<app>)
# git_ref = "v0.9.0" # the tag to build; empty: the tag of the latest release, v<version>

# Official releases and updates.
[updates]
# Every how many hours to check for new releases.
check_every_hours = 6
# Where the latest release is read from; {owner} is the app's GitHub account (storytold for the
# official apps, the community app's own one otherwise) and {app} is the app name.
release_url = "https://api.github.com/repos/{owner}/{app}/releases/latest"
# The release of one version (craftcrew install-cli takes the installed one); {version} is the version.
release_tag_url = "https://api.github.com/repos/{owner}/{app}/releases/tags/v{version}"
# How many previous app versions are kept for rolling back (~/.craftcrew/old-versions).
keep_old_versions = 2
# CraftCrew's own newest release: when there is a newer one, the window shows an Update button
# (CraftCrew never updates by itself).
self_release_url = "https://api.github.com/repos/mmuminovic/craftcrew/releases/latest"

# The CraftCrew desktop app.
# The apps CraftCrew started itself (never the ones you opened). They are quit the regular way,
# so an app with unsaved changes asks you and stays open until you answer.
[apps_lifecycle]
# Quit them when the daemon stops (craftcrew daemon --stop, or closing the desktop app).
quit_on_daemon_stop = true
# Quit them after this many minutes with no task running; 0: never. The next task starts them again.
idle_quit_minutes = 0

[ui]
# Port of the app's own control channel.
control_port = 7990
# macOS notifications (task done, failed, waiting for approval, plan limit, new release).
notifications = false

# Skills: how-tos agents get in their working folder (.claude/skills); built-in ones and yours
# from ~/.craftcrew/skills/<name>/SKILL.md (one named like a built-in replaces it).
[skills]
# Skills agents do not get, by name, e.g. ["promo-video"].
disabled = []
# Your own skill libraries, e.g. ["~/.claude/skills", "~/.agents/skills"]: a session may choose
# the skills there that are only text (`craftcrew skills list --all`). They are only read, and
# none is given to an agent unless a session chooses it. Empty: no library is looked at.
sources = []

# Sessions: conversations in one folder (~/CraftCrew/sessions/<id>).
[sessions]
# How a new session works: per_app (each app has its own agent and conversation; a message for
# several apps goes through a coordinator) | single (one agent for every app).
default_mode = "per_app"
# A message resumes the agent's conversation of the message before, so its context keeps growing.
# When the last request of that conversation read more than this many tokens, the next message
# starts a fresh conversation instead, with the session's journal (crew.md). 0: always resume.
fresh_after_tokens = 150000
# In a session with an agent per app, a message for several apps is planned by a coordinator, which
# also writes the answer; it reads no app and works with few tokens, so a cheaper model will do,
# e.g. "claude-haiku-5-5". Empty: the message's own model.
coordinator_model = ""
# The coordinator's effort, e.g. "low". Empty: the message's own effort.
coordinator_effort = ""
# Before it works, a session's agent may ask a quick quiz (a few clicks, always with "Not sure: do
# what you think is best") when the request can go clearly different ways, or ask for your own
# material (a product photo, the logo, footage) when it would make the result far better.
# false: it never asks and decides itself.
ask_first = true
# Work in phases (a message sent with "Plan first"): each phase starts a fresh agent conversation,
# since the plan, the reports of the phases it builds on and crew.md carry what it needs.
# false: a phase goes on with the conversation of the message before it.
phase_fresh = true
# Work in phases, for a new project (a message can choose otherwise): Auto-accept approves the plan
# and every phase that ends well by itself; Auto-next starts the next phase after an approval. Both:
# CraftCrew goes from the plan to the last phase without stopping, and you review it afterwards.
auto_accept = false
auto_next = false
# Most turns an agent may take in one run of a message, a step or a phase of a session (work in a
# session is bigger than a single task; outside sessions: max_turns above).
max_turns = 80
# A part of a session that runs out of its turns is not a failure yet: it goes on by itself in the
# same conversation, at most this many times. 0: it fails the first time, and you press Continue.
auto_continue = 2
# A part of a session whose agent gives no sign of life for this many minutes (no text, no tool
# call, no progress of a job) is marked as stalled, so you see that it may hang; it is not stopped.
# A job CraftCrew follows (an export, a render) may be silent for job_minutes of [hub]. 0: never.
stall_minutes = 20
# Stop a part of a session whose run takes longer than this many minutes (waiting for your
# approval is not counted); what it made stays and Continue goes on. 0: no limit.
max_minutes = 0

# History: how long CraftCrew keeps its own past. 0 keeps it for good (the default). With a number
# of days the daemon cleans up once a day; `craftcrew history prune --older-than <DAYS> --dry-run`
# shows what would go. The audit, every task's prompt, answer and files, and the steps of each
# session's last message are never removed.
[history]
# Days the steps of a task are kept (what the agent reported as it worked: the bulk of the
# database). Older tasks still show their prompt and their answer.
keep_events_days = 0
# Days the rest is kept: tasks that are one command sent to an app (a screenshot, `craftcrew app
# call`), the files in ~/.craftcrew/prompts of tasks that ended, and the command lists of app
# versions beyond the newest five.
keep_days = 0

# The narrator: CraftCrew speaks a text an agent wrote and saves it as a WAV (with SRT subtitles)
# in the task's or session's folder; the agent then puts it on an audio track.
[narration]
# Who speaks when a session does not choose: edge (Microsoft Edge TTS, free, no key) |
# elevenlabs (paid; the API key is kept in ~/.craftcrew/tokens/elevenlabs, never here).
provider = "edge"
# Most characters in one narrate call.
max_chars = 5000

# Microsoft Edge TTS (the unofficial "Read aloud" endpoint of the Edge browser).
[narration.edge]
# Language (a locale, e.g. "bs-BA") and voice (its ShortName; craftcrew tts voices lists them).
language = "en-US"
voice = "en-US-AriaNeural"
# Speaking rate, -50%..+100%.
rate = "+0%"
# Pitch, e.g. "+0Hz" or "-5Hz".
pitch = "+0Hz"
url = "wss://speech.platform.bing.com/consumer/speech/synthesize/readaloud/edge/v1"
voices_url = "https://speech.platform.bing.com/consumer/speech/synthesize/readaloud/voices/list"
# The Edge version the requests say they come from.
client_version = "143.0.3650.75"

# ElevenLabs (paid, your API key from Settings › Narrator).
[narration.elevenlabs]
model = "eleven_multilingual_v2"
# The voice: its voice_id, and the name the app shows.
voice = ""
voice_name = ""
# ISO 639-1 language code, e.g. "bs" or "en"; empty: the model detects it.
language = ""
# Speed, 0.7 (slower) to 1.2 (faster).
speed = 1.0
# Stability, 0 (more expressive) to 1 (steadier).
stability = 0.5
# How closely the voice keeps to the original, 0 to 1.
similarity = 0.75
url = "https://api.elevenlabs.io"

# Pictures from a prompt: an agent asks CraftCrew's generate_image tool, and CraftCrew has the
# image tool of an agent CLI make it on that CLI's subscription (Codex on the ChatGPT plan), saves
# it in assets/generated and logs the prompt in GENERATED.md there. No API key is used, ever.
[images]
# false: agents make no pictures from a prompt (a session's Options > Images can say otherwise).
generate = true
# Pictures one message may make before you are asked to allow each further one.
max_per_message = 8

# What the CraftCrew MCP hub lets one tool list and one answer cost the agent that reads them.
[hub]
# Most official tools of one app (<app>-cli mcp) in the agent's tool list, and most kilobytes of
# their definitions; an app may offer hundreds. The agent reaches the others through app_tools and
# app_tool. 0 tools: none is listed.
official_tools = 12
official_tools_kb = 16
# Most characters of one answer; a longer reply of an app is cut and saved whole in the task's
# replies folder.
reply_chars = 30000
# A screenshot in an answer: its longest edge in pixels and most kilobytes. The file in the task's
# screenshots folder stays whole.
screenshot_px = 1568
screenshot_kb = 400
# How many minutes an export, a render or a bounce of FilmCraft, EffectCraft and SoundCraft is
# followed before the answer is that it still runs (the work itself goes on in the app, and
# app_wait follows it further).
job_minutes = 60

# The media tools: FFmpeg driven by the ffmpeg-skill tool pack (craftcrew deps).
[media]
# A folder with your own copy of ffmpeg-skill (e.g. "~/.claude/skills/ffmpeg-skill"), used instead
# of the pinned one CraftCrew downloads into ~/.craftcrew/tools; empty: the pinned one.
skill_dir = ""
# How many minutes a media tool started in the background (a long render or export) may work
# before it is stopped. A call that is not in the background ends after ten minutes.
job_minutes = 120
"#;

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error(transparent)]
    Paths(#[from] PathsError),
    #[error("cannot read {path}: {source}")]
    Read { path: PathBuf, source: std::io::Error },
    #[error("cannot write {path}: {source}")]
    Write { path: PathBuf, source: std::io::Error },
    #[error("{path} is not valid: {message}")]
    Syntax { path: PathBuf, message: String },
    #[error("{path}: {source}")]
    InFile { path: PathBuf, source: Box<ConfigError> },
    #[error("unknown setting \"{key}\"{}; there are: {}", did_you_mean(key), known_keys())]
    UnknownKey { key: String },
    #[error("unknown app \"{app}\" in \"{key}\"; allowed values: {}", CraftApp::NAMES.join(", "))]
    UnknownApp { key: String, app: String },
    #[error("invalid value \"{value}\" for \"{key}\"; {expected}")]
    InvalidValue { key: String, value: String, expected: String },
    #[error("\"{key}\" is not a table, so it cannot hold \"{child}\"")]
    NotATable { key: String, child: String },
    #[error("cannot write the settings: {0}")]
    Serialize(String),
}

/// What a setting holds.
#[derive(Debug, Clone, Copy)]
enum Kind {
    Text,
    TextList,
    Bool,
    Int { min: i64, max: i64 },
    Float { min: f64, max: f64 },
    Choice(&'static [&'static str]),
}

const COUNT: Kind = Kind::Int { min: 1, max: 4_294_967_295 };
const PORT: Kind = Kind::Int { min: 1, max: 65_535 };

/// Every setting `get` and `set` know; `*` stands for an app name.
const KEYS: &[(&str, Kind)] = &[
    ("app_dirs", Kind::TextList),
    ("install_dir", Kind::Text),
    ("default_agent", Kind::Choice(AgentKind::NAMES)),
    ("default_mode", Kind::Choice(RunMode::NAMES)),
    ("default_permission", Kind::Choice(PermissionMode::NAMES)),
    ("confirm_dangerous", Kind::Bool),
    ("ask_before_restart_in_dangerous", Kind::Bool),
    ("max_turns", COUNT),
    ("approval_timeout_s", COUNT),
    ("isolate_mcp", Kind::Bool),
    ("isolate_skills", Kind::Bool),
    ("concurrency.global", COUNT),
    ("concurrency.per_app", COUNT),
    ("concurrency.claude", COUNT),
    ("concurrency.codex", COUNT),
    ("concurrency.gemini", COUNT),
    ("agents.claude.model", Kind::Text),
    ("agents.claude.effort", Kind::Text),
    ("agents.codex.model", Kind::Text),
    ("agents.codex.effort", Kind::Text),
    ("agents.gemini.model", Kind::Text),
    ("agents.gemini.effort", Kind::Text),
    ("apps.*.path", Kind::Text),
    ("apps.*.control_port", PORT),
    ("apps.*.token_file", Kind::Text),
    ("apps.*.automation_read_roots", Kind::TextList),
    ("apps.*.automation_write_roots", Kind::TextList),
    ("apps.*.default_permission", Kind::Choice(PermissionMode::NAMES)),
    ("apps.*.cli_path", Kind::Text),
    ("apps.*.always_on", Kind::Bool),
    ("apps.*.source", Kind::Choice(AppSource::NAMES)),
    ("apps.*.repo", Kind::Text),
    ("apps.*.git_ref", Kind::Text),
    ("updates.check_every_hours", COUNT),
    ("updates.release_url", Kind::Text),
    ("updates.release_tag_url", Kind::Text),
    ("updates.keep_old_versions", Kind::Int { min: 0, max: 4_294_967_295 }),
    ("updates.self_release_url", Kind::Text),
    ("ui.control_port", PORT),
    ("apps_lifecycle.quit_on_daemon_stop", Kind::Bool),
    ("apps_lifecycle.idle_quit_minutes", Kind::Int { min: 0, max: 4_294_967_295 }),
    ("ui.notifications", Kind::Bool),
    ("skills.disabled", Kind::TextList),
    ("skills.sources", Kind::TextList),
    ("sessions.default_mode", Kind::Choice(SessionMode::NAMES)),
    ("sessions.fresh_after_tokens", Kind::Int { min: 0, max: i64::MAX }),
    ("sessions.coordinator_model", Kind::Text),
    ("sessions.coordinator_effort", Kind::Text),
    ("sessions.ask_first", Kind::Bool),
    ("sessions.phase_fresh", Kind::Bool),
    ("sessions.auto_accept", Kind::Bool),
    ("sessions.auto_next", Kind::Bool),
    ("history.keep_days", Kind::Int { min: 0, max: 36_500 }),
    ("history.keep_events_days", Kind::Int { min: 0, max: 36_500 }),
    ("sessions.max_turns", COUNT),
    ("sessions.auto_continue", Kind::Int { min: 0, max: 20 }),
    ("sessions.stall_minutes", Kind::Int { min: 0, max: 1440 }),
    ("sessions.max_minutes", Kind::Int { min: 0, max: 10_080 }),
    ("images.generate", Kind::Bool),
    ("images.max_per_message", Kind::Int { min: 0, max: 1000 }),
    ("narration.provider", Kind::Choice(TtsProvider::NAMES)),
    ("narration.max_chars", Kind::Int { min: 1, max: 100_000 }),
    ("narration.edge.language", Kind::Text),
    ("narration.edge.voice", Kind::Text),
    ("narration.edge.rate", Kind::Text),
    ("narration.edge.pitch", Kind::Text),
    ("narration.edge.url", Kind::Text),
    ("narration.edge.voices_url", Kind::Text),
    ("narration.edge.client_version", Kind::Text),
    ("narration.elevenlabs.model", Kind::Text),
    ("narration.elevenlabs.voice", Kind::Text),
    ("narration.elevenlabs.voice_name", Kind::Text),
    ("narration.elevenlabs.language", Kind::Text),
    ("narration.elevenlabs.speed", Kind::Float { min: 0.7, max: 1.2 }),
    ("narration.elevenlabs.stability", Kind::Float { min: 0.0, max: 1.0 }),
    ("narration.elevenlabs.similarity", Kind::Float { min: 0.0, max: 1.0 }),
    ("narration.elevenlabs.url", Kind::Text),
    ("hub.official_tools", Kind::Int { min: 0, max: 1000 }),
    ("hub.official_tools_kb", Kind::Int { min: 1, max: 1000 }),
    ("hub.reply_chars", Kind::Int { min: 2000, max: 1_000_000 }),
    ("hub.screenshot_px", Kind::Int { min: 256, max: 8192 }),
    ("hub.screenshot_kb", Kind::Int { min: 50, max: 20_000 }),
    ("hub.job_minutes", Kind::Int { min: 1, max: 1440 }),
    ("media.skill_dir", Kind::Text),
    ("media.job_minutes", Kind::Int { min: 1, max: 1440 }),
];

fn known_keys() -> String {
    KEYS.iter().map(|(k, _)| k.replace('*', "<app>")).collect::<Vec<_>>().join(", ")
}

fn did_you_mean(key: &str) -> String {
    nearest_key(key).map(|nearest| format!(" (did you mean \"{nearest}\"?)")).unwrap_or_default()
}

/// The known setting closest to `key`, when it is close enough to be what was meant: a letter
/// or two apart (`default_permision`), or the right name in the wrong table (`ask_first` for
/// `sessions.ask_first`). For a setting of an app (`apps.photocraft.contol_port`) the answer names
/// that app.
pub fn nearest_key(key: &str) -> Option<String> {
    let parts: Vec<&str> = key.split('.').collect();
    let app = match parts.as_slice() {
        ["apps", app, ..] if app.parse::<CraftApp>().is_ok() => *app,
        _ => "<app>",
    };
    let last = parts.last().copied().unwrap_or(key);
    let mut best: Option<(usize, String)> = None;
    for (known, _) in KEYS {
        let known = known.replace('*', app);
        if known == key {
            return None;
        }
        // The whole name, or only its last part when the table is missing or wrong.
        let whole = distance(key, &known);
        let tail = known.rsplit('.').next().map_or(usize::MAX, |known_last| distance(last, known_last).saturating_add(1));
        let d = whole.min(tail);
        if best.as_ref().is_none_or(|(least, _)| d < *least) {
            best = Some((d, known));
        }
    }
    // Close enough: at most a third of the name is different.
    best.filter(|(d, known)| *d <= (key.chars().count().min(known.chars().count()) / 3).max(1)).map(|(_, known)| known)
}

/// The number of letters to add, remove or replace to make `a` into `b` (Levenshtein).
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut previous = row.first().copied().unwrap_or(0);
        if let Some(first) = row.first_mut() {
            *first = i + 1;
        }
        for (j, cb) in b.iter().enumerate() {
            let above = row.get(j + 1).copied().unwrap_or(usize::MAX);
            let left = row.get(j).copied().unwrap_or(usize::MAX);
            let cost = previous + usize::from(ca != *cb);
            previous = above;
            if let Some(cell) = row.get_mut(j + 1) {
                *cell = cost.min(above.saturating_add(1)).min(left.saturating_add(1));
            }
        }
    }
    row.last().copied().unwrap_or(0)
}

/// The settings in `config.toml` that CraftCrew does not know, in the file's order: a name typed
/// wrong is otherwise accepted without a word, and the setting that was meant keeps its default.
/// A file that does not exist yet has none; one that does not parse is an error.
pub fn unknown_settings(paths: &Paths) -> Result<Vec<UnknownSetting>, ConfigError> {
    let path = paths.config_file();
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(source) => return Err(ConfigError::Read { path, source }),
    };
    let doc = parse_document(&text, &path)?;
    let mut found = Vec::new();
    unknown_in(doc.as_table(), "", &mut found);
    Ok(found)
}

fn unknown_in(table: &dyn TableLike, prefix: &str, found: &mut Vec<UnknownSetting>) {
    for (k, item) in table.iter() {
        let key = join(prefix, k);
        // A table of settings is looked into; anything else must be a setting itself.
        let known = match item.as_table_like() {
            Some(sub) if check_known(&key).is_ok() && kind_of(&key).is_err() => {
                unknown_in(sub, &key, found);
                true
            }
            _ => kind_of(&key).is_ok(),
        };
        if !known {
            found.push(UnknownSetting { nearest: nearest_key(&key), key });
        }
    }
}

impl Kind {
    /// What is allowed, for error messages.
    fn expected(self) -> String {
        match self {
            Kind::Text => "text expected".into(),
            Kind::TextList => r#"a list expected, e.g. ["/Applications", "~/Applications"] or /Applications,~/Applications"#.into(),
            Kind::Bool => "allowed values: true, false".into(),
            Kind::Int { min, max } => format!("a whole number from {min} to {max} expected"),
            Kind::Float { min, max } => format!("a number from {min} to {max} expected"),
            Kind::Choice(names) => format!("allowed values: {}", names.join(", ")),
        }
    }

    fn accepts(self, v: &Value) -> bool {
        match (self, v) {
            (Kind::Text, Value::String(_)) | (Kind::Bool, Value::Boolean(_)) => true,
            (Kind::TextList, Value::Array(a)) => a.iter().all(|v| v.is_str()),
            (Kind::Int { min, max }, Value::Integer(i)) => (min..=max).contains(i.value()),
            (Kind::Float { min, max }, Value::Float(f)) => (min..=max).contains(f.value()),
            // `speed = 1` in a hand-edited file is a number too.
            (Kind::Float { min, max }, Value::Integer(i)) => (min..=max).contains(&(*i.value() as f64)),
            (Kind::Choice(names), Value::String(s)) => names.contains(&s.value().as_str()),
            _ => false,
        }
    }

    /// A value typed on the command line. Text may be given bare or as a TOML string, a list
    /// as a TOML array or comma separated.
    fn parse_input(self, raw: &str) -> Option<Value> {
        let trimmed = raw.trim();
        let value = match self {
            Kind::Text | Kind::Choice(_) => Value::from(unquote(raw)),
            Kind::Bool => Value::from(trimmed.parse::<bool>().ok()?),
            Kind::Int { .. } => Value::from(trimmed.parse::<i64>().ok()?),
            Kind::Float { .. } => Value::from(trimmed.parse::<f64>().ok()?),
            Kind::TextList if trimmed.starts_with('[') => trimmed.parse::<Value>().ok()?,
            Kind::TextList => Value::Array(trimmed.split(',').map(str::trim).filter(|s| !s.is_empty()).collect::<Array>()),
        };
        self.accepts(&value).then_some(value)
    }
}

/// `"text"` / `'text'` → `text`; anything else unchanged.
fn unquote(raw: &str) -> String {
    let t = raw.trim();
    if (t.starts_with('"') || t.starts_with('\''))
        && let Ok(Value::String(s)) = t.parse::<Value>()
    {
        return s.into_value();
    }
    raw.to_owned()
}

/// A value as the user would type it back: text bare, everything else as TOML.
fn show(v: &Value) -> String {
    match v {
        Value::String(s) => s.value().clone(),
        other => other.clone().decorated("", "").to_string(),
    }
}

/// `key` with the app name checked and replaced by `*`, e.g. `apps.photocraft.control_port`
/// → `apps.*.control_port`.
fn pattern(key: &str) -> Result<String, ConfigError> {
    let mut parts: Vec<&str> = key.split('.').collect();
    if let ["apps", app, ..] = parts.as_slice() {
        app.parse::<CraftApp>().map_err(|_| ConfigError::UnknownApp { key: key.to_owned(), app: (*app).to_owned() })?;
        if let Some(slot) = parts.get_mut(1) {
            *slot = "*";
        }
    }
    Ok(parts.join("."))
}

/// The kind of the setting `key`.
fn kind_of(key: &str) -> Result<Kind, ConfigError> {
    let pattern = pattern(key)?;
    KEYS.iter().find(|(k, _)| *k == pattern).map(|(_, kind)| *kind).ok_or_else(|| ConfigError::UnknownKey { key: key.to_owned() })
}

/// `key` is a setting or a table of settings (`concurrency`, `apps`, `apps.photocraft`).
fn check_known(key: &str) -> Result<(), ConfigError> {
    let pattern = pattern(key)?;
    let prefix = format!("{pattern}.");
    let known = KEYS.iter().any(|(k, _)| *k == pattern || k.starts_with(&prefix));
    if known { Ok(()) } else { Err(ConfigError::UnknownKey { key: key.to_owned() }) }
}

/// Make sure `~/.craftcrew` (0700) with `config.toml`, and `~/CraftCrew` with its folders, exist.
/// Returns the config file's path. An existing file is left as it is.
pub fn init(paths: &Paths) -> Result<PathBuf, ConfigError> {
    paths.ensure_home()?;
    paths.ensure_workspace()?;
    let path = paths.config_file();
    match OpenOptions::new().write(true).create_new(true).open(&path) {
        Ok(mut file) => file.write_all(default_toml().as_bytes()).map_err(|source| ConfigError::Write { path: path.clone(), source })?,
        Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
        Err(source) => return Err(ConfigError::Write { path, source }),
    }
    Ok(path)
}

/// Load the configuration, creating the file (and folders) on first use.
pub fn load_config(paths: &Paths) -> Result<Config, ConfigError> {
    let path = init(paths)?;
    let text = read(&path)?;
    parse(&text, &path)
}

/// Write `config` to the file, keeping comments and layout; settings that are no longer set
/// are removed, unknown ones are kept.
pub fn save(paths: &Paths, config: &Config) -> Result<(), ConfigError> {
    let path = init(paths)?;
    let mut doc = parse_document(&read(&path)?, &path)?;
    let fresh = toml::to_string(config).map_err(|e| ConfigError::Serialize(e.to_string()))?;
    let fresh = parse_document(&fresh, &path)?;
    merge(doc.as_table_mut(), fresh.as_table(), "");
    let text = doc.to_string();
    parse(&text, &path)?;
    write_atomic(&path, &text)
}

/// The effective value of `key` (from the file, or the default), formatted for the user: text
/// as is, other values and tables as TOML. `None` for a known setting that is not set.
pub fn get(paths: &Paths, key: &str) -> Result<Option<String>, ConfigError> {
    check_known(key)?;
    let config = load_config(paths)?;
    let effective = toml::Value::try_from(&config).map_err(|e| ConfigError::Serialize(e.to_string()))?;
    let mut cur = &effective;
    for part in key.split('.') {
        match cur.get(part) {
            Some(v) => cur = v,
            None => return Ok(None),
        }
    }
    Ok(Some(match cur {
        toml::Value::String(s) => s.clone(),
        toml::Value::Table(t) => toml::to_string(t).map_err(|e| ConfigError::Serialize(e.to_string()))?.trim_end().to_owned(),
        other => other.to_string(),
    }))
}

/// Set `key` to `value` (as typed on the command line), keeping the file's comments. The new
/// file is re-parsed before it is written; if it would not load, the old file stays.
pub fn set(paths: &Paths, key: &str, value: &str) -> Result<Config, ConfigError> {
    let kind = kind_of(key)?;
    let value = kind.parse_input(value).ok_or_else(|| ConfigError::InvalidValue {
        key: key.to_owned(),
        value: value.to_owned(),
        expected: kind.expected(),
    })?;
    let path = init(paths)?;
    let mut doc = parse_document(&read(&path)?, &path)?;
    put(&mut doc, key, value)?;
    let text = doc.to_string();
    let config = parse(&text, &path)?;
    write_atomic(&path, &text)?;
    Ok(config)
}

/// Remove `key` from `config.toml`, so its default applies again (e.g. an app's own
/// `default_permission`: the global one then). A key that is not set is fine.
pub fn unset(paths: &Paths, key: &str) -> Result<Config, ConfigError> {
    kind_of(key)?;
    let path = init(paths)?;
    let mut doc = parse_document(&read(&path)?, &path)?;
    let parts: Vec<&str> = key.split('.').collect();
    if let Some((last, parents)) = parts.split_last() {
        let mut table: Option<&mut dyn TableLike> = Some(doc.as_table_mut());
        for part in parents {
            table = table.and_then(|t| t.get_mut(part)).and_then(Item::as_table_like_mut);
        }
        if let Some(table) = table {
            table.remove(last);
        }
    }
    let text = doc.to_string();
    let config = parse(&text, &path)?;
    write_atomic(&path, &text)?;
    Ok(config)
}

fn read(path: &Path) -> Result<String, ConfigError> {
    fs::read_to_string(path).map_err(|source| ConfigError::Read { path: path.to_owned(), source })
}

fn parse_document(text: &str, path: &Path) -> Result<DocumentMut, ConfigError> {
    text.parse().map_err(|e: toml_edit::TomlError| ConfigError::Syntax { path: path.to_owned(), message: e.to_string() })
}

/// Parse and check a whole file: settings first (messages naming the key), then the
/// structure.
fn parse(text: &str, path: &Path) -> Result<Config, ConfigError> {
    let doc = parse_document(text, path)?;
    validate(doc.as_table(), "").map_err(|e| ConfigError::InFile { path: path.to_owned(), source: Box::new(e) })?;
    toml::from_str(text).map_err(|e| ConfigError::Syntax { path: path.to_owned(), message: e.to_string() })
}

/// Check every known setting in `table`; unknown settings are left alone.
fn validate(table: &dyn TableLike, prefix: &str) -> Result<(), ConfigError> {
    for (k, item) in table.iter() {
        let key = join(prefix, k);
        if let Some(sub) = item.as_table_like() {
            if prefix == "apps" {
                pattern(&key)?;
            }
            validate(sub, &key)?;
        } else if let Some(v) = item.as_value() {
            match kind_of(&key) {
                Ok(kind) if !kind.accepts(v) => {
                    return Err(ConfigError::InvalidValue { key, value: show(v), expected: kind.expected() });
                }
                Ok(_) | Err(ConfigError::UnknownKey { .. }) => {}
                Err(e) => return Err(e),
            }
        }
    }
    Ok(())
}

/// Replace the file atomically (following a symlink), keeping its permissions.
fn write_atomic(path: &Path, text: &str) -> Result<(), ConfigError> {
    let target = fs::canonicalize(path).unwrap_or_else(|_| path.to_owned());
    let mut tmp = target.clone().into_os_string();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    let err = |source| ConfigError::Write { path: target.clone(), source };
    fs::write(&tmp, text).map_err(err)?;
    if let Ok(meta) = fs::metadata(&target) {
        fs::set_permissions(&tmp, meta.permissions()).map_err(err)?;
    }
    fs::rename(&tmp, &target).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        err(e)
    })
}

fn join(prefix: &str, key: &str) -> String {
    if prefix.is_empty() { key.to_owned() } else { format!("{prefix}.{key}") }
}

/// Put `value` at the dotted `key`, creating tables on the way and keeping an existing
/// value's comments.
fn put(doc: &mut DocumentMut, key: &str, value: Value) -> Result<(), ConfigError> {
    let parts: Vec<&str> = key.split('.').collect();
    let Some((last, parents)) = parts.split_last() else {
        return Err(ConfigError::UnknownKey { key: key.to_owned() });
    };
    let mut table: &mut dyn TableLike = doc.as_table_mut();
    let mut walked = String::new();
    for part in parents {
        walked = join(&walked, part);
        let item = table.entry(part).or_insert_with(|| {
            let mut t = Table::new();
            t.set_implicit(true);
            Item::Table(t)
        });
        table = item.as_table_like_mut().ok_or_else(|| ConfigError::NotATable { key: walked.clone(), child: key.to_owned() })?;
    }
    match table.get_mut(last) {
        Some(Item::Value(old)) => replace_value(old, value),
        Some(item) => *item = Item::Value(value),
        None => {
            table.insert(last, Item::Value(value));
        }
    }
    Ok(())
}

/// Replace `old` with `new`, keeping the comments around `old`.
fn replace_value(old: &mut Value, new: Value) {
    let decor = old.decor().clone();
    *old = new;
    *old.decor_mut() = decor;
}

/// Bring `old` in line with `new`: changed values are replaced (keeping their comments),
/// missing ones added, known settings absent from `new` removed (with tables they leave
/// empty). Unknown settings stay.
fn merge(old: &mut dyn TableLike, new: &dyn TableLike, prefix: &str) {
    for (k, new_item) in new.iter() {
        let key = join(prefix, k);
        match old.get_mut(k) {
            Some(old_item) => match (old_item.as_table_like_mut(), new_item.as_table_like()) {
                (Some(old_table), Some(new_table)) => merge(old_table, new_table, &key),
                _ => match (old_item, new_item.as_value()) {
                    (Item::Value(old_value), Some(new_value)) => {
                        if !same(old_value, new_value) {
                            replace_value(old_value, new_value.clone());
                        }
                    }
                    (old_item, _) => *old_item = new_item.clone(),
                },
            },
            // A new table is built up rather than copied, so it goes at the end of the file
            // instead of where it sat in `new`.
            None => match new_item.as_table() {
                Some(new_table) => {
                    let mut table = Table::new();
                    table.set_implicit(new_table.is_implicit());
                    merge(&mut table, new_table, &key);
                    old.insert(k, Item::Table(table));
                }
                None => {
                    old.insert(k, new_item.clone());
                }
            },
        }
    }
    let gone: Vec<String> = old.iter().map(|(k, _)| k.to_owned()).filter(|k| !new.contains_key(k)).collect();
    let empty = Table::new();
    for k in gone {
        let key = join(prefix, &k);
        let remove = match old.get_mut(&k).map(Item::as_table_like_mut) {
            Some(Some(table)) => {
                merge(table, &empty, &key);
                table.is_empty() && check_known(&key).is_ok()
            }
            Some(None) => kind_of(&key).is_ok(),
            None => false,
        };
        if remove {
            old.remove(&k);
        }
    }
}

/// Same TOML value, however it is written.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::String(a), Value::String(b)) => a.value() == b.value(),
        (Value::Integer(a), Value::Integer(b)) => a.value() == b.value(),
        (Value::Float(a), Value::Float(b)) => a.value() == b.value(),
        (Value::Boolean(a), Value::Boolean(b)) => a.value() == b.value(),
        (Value::Datetime(a), Value::Datetime(b)) => a.value() == b.value(),
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b.iter()).all(|(a, b)| same(a, b)),
        (Value::InlineTable(a), Value::InlineTable(b)) => a.len() == b.len() && a.iter().all(|(k, a)| b.get(k).is_some_and(|b| same(a, b))),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp() -> (tempfile::TempDir, Paths) {
        let tmp = tempfile::tempdir().unwrap();
        let paths = Paths::new(tmp.path().join("home"), tmp.path().join("CraftCrew"));
        (tmp, paths)
    }

    fn file(paths: &Paths) -> String {
        fs::read_to_string(paths.config_file()).unwrap()
    }

    fn unknown(paths: &Paths) -> Vec<(String, Option<String>)> {
        unknown_settings(paths).unwrap().into_iter().map(|u| (u.key, u.nearest)).collect()
    }

    #[test]
    fn a_setting_typed_wrong_is_named_with_the_one_that_was_meant() {
        let (_tmp, paths) = temp();
        assert!(unknown(&paths).is_empty(), "no file yet");
        init(&paths).unwrap();
        assert!(unknown(&paths).is_empty(), "the file CraftCrew writes has only known settings");

        let defaults = default_toml();
        assert!(defaults.contains("\n[sessions]\n"), "{defaults}");
        let text = format!(
            "default_permision = \"read\"\nask_first = false\n{}\n[apps.photocraft]\ncontol_port = 7001\nalways_on = true\n\n[colours]\nred = 1\n",
            defaults.replace("\n[sessions]\n", "\n[sessions]\nask_frist = true\n")
        );
        fs::write(paths.config_file(), text).unwrap();
        // The file loads, and the settings that were meant keep their defaults.
        let config = load_config(&paths).unwrap();
        assert_eq!(config.default_permission, PermissionMode::Standard);
        let mut found = unknown(&paths);
        found.sort();
        assert_eq!(
            found,
            [
                ("apps.photocraft.contol_port".to_owned(), Some("apps.photocraft.control_port".to_owned())),
                ("ask_first".to_owned(), Some("sessions.ask_first".to_owned())),
                ("colours".to_owned(), None),
                ("default_permision".to_owned(), Some("default_permission".to_owned())),
                ("sessions.ask_frist".to_owned(), Some("sessions.ask_first".to_owned())),
            ]
        );
        let said = unknown_settings(&paths).unwrap().first().map(ToString::to_string).unwrap();
        assert_eq!(said, "unknown setting \"default_permision\" (did you mean \"default_permission\"?)");

        // `config set` with the same mistake says it too.
        let e = set(&paths, "default_permision", "read").unwrap_err().to_string();
        assert!(e.starts_with("unknown setting \"default_permision\" (did you mean \"default_permission\"?); there are: app_dirs, "), "{e}");
        let e = set(&paths, "qqqqqq", "1").unwrap_err().to_string();
        assert!(e.starts_with("unknown setting \"qqqqqq\"; there are: "), "{e}");

        // A file that does not parse is an error here as everywhere.
        fs::write(paths.config_file(), "default_permission = = \"read\"\n").unwrap();
        assert!(matches!(unknown_settings(&paths), Err(ConfigError::Syntax { .. })));
    }

    #[test]
    fn every_setting_of_the_configuration_is_a_known_key() {
        // What `Config` writes must never be reported as unknown: a field added to it without a
        // line in `KEYS` fails here.
        let mut config = Config::default();
        for app in CraftApp::ALL {
            config.apps.insert(
                *app,
                AppConfig {
                    path: Some("/a".into()),
                    control_port: Some(7000),
                    token_file: Some("/t".into()),
                    automation_read_roots: vec!["/r".into()],
                    automation_write_roots: vec!["/w".into()],
                    default_permission: Some(PermissionMode::Read),
                    cli_path: Some("/c".into()),
                    repo: Some("o/r".into()),
                    git_ref: Some("main".into()),
                    ..AppConfig::default()
                },
            );
        }
        let text = toml::to_string(&config).unwrap();
        let doc = parse_document(&text, Path::new("config.toml")).unwrap();
        let mut found = Vec::new();
        unknown_in(doc.as_table(), "", &mut found);
        assert_eq!(found, [], "{text}");
        assert_eq!((distance("kitten", "sitting"), distance("", "abc"), distance("same", "same")), (3, 3, 0));
        assert_eq!(nearest_key("max_turns"), None, "a known key has no nearest");
    }

    #[test]
    fn default_file_is_the_default_config() {
        assert_eq!(toml::from_str::<Config>(&default_toml()).unwrap(), Config::default());
        assert!(DEFAULT_TOML.contains(MAC_APP_DIRS));
        let portable = DEFAULT_TOML.replace(MAC_APP_DIRS, PORTABLE_APP_DIRS);
        let elsewhere = toml::from_str::<Config>(&portable).unwrap();
        assert_eq!((elsewhere.app_dirs.len(), elsewhere.install_dir.as_os_str().is_empty()), (0, true));
        assert!(!portable.contains("\"/Applications\""));
        assert_eq!(toml::from_str::<Config>("").unwrap(), Config::default());
    }

    #[test]
    fn first_load_creates_file_and_workspace() {
        let (_tmp, paths) = temp();
        assert_eq!(load_config(&paths).unwrap(), Config::default());
        assert_eq!(file(&paths), default_toml());
        assert!(file(&paths).contains("# Permission mode: read | standard | auto | dangerous"));
        for dir in ["tasks", "exchange", "screenshots"] {
            assert!(paths.workspace().join(dir).is_dir(), "{dir}");
        }
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(fs::metadata(paths.home()).unwrap().permissions().mode() & 0o777, 0o700);
    }

    #[test]
    fn existing_file_is_left_alone() {
        let (_tmp, paths) = temp();
        paths.ensure_home().unwrap();
        fs::write(paths.config_file(), "max_turns = 7\n").unwrap();
        let config = load_config(&paths).unwrap();
        assert_eq!(config.max_turns, 7);
        assert_eq!(config.concurrency, Concurrency::default());
        assert_eq!(file(&paths), "max_turns = 7\n");
    }

    #[test]
    fn set_keeps_comments() {
        let (_tmp, paths) = temp();
        let config = set(&paths, "default_permission", "dangerous").unwrap();
        assert_eq!(config.default_permission, PermissionMode::Dangerous);
        assert_eq!(get(&paths, "default_permission").unwrap().as_deref(), Some("dangerous"));
        let expected = default_toml().replace(r#"default_permission = "standard""#, r#"default_permission = "dangerous""#);
        assert_eq!(file(&paths), expected, "only the value changes");
    }

    #[test]
    fn set_keeps_trailing_comment_and_formats_values() {
        let (_tmp, paths) = temp();
        paths.ensure_home().unwrap();
        fs::write(paths.config_file(), "[concurrency]\nglobal = 3   # in total\n").unwrap();
        set(&paths, "concurrency.global", "5").unwrap();
        set(&paths, "app_dirs", "/Applications, ~/Apps").unwrap();
        set(&paths, "confirm_dangerous", "false").unwrap();
        assert!(!load_config(&paths).unwrap().ask_before_restart_in_dangerous, "not asked unless the user says so");
        set(&paths, "ask_before_restart_in_dangerous", "true").unwrap();
        assert!(load_config(&paths).unwrap().ask_before_restart_in_dangerous);
        set(&paths, "updates.release_url", "file:///tmp/{app}.json").unwrap();
        let text = file(&paths);
        assert!(text.contains("global = 5   # in total"), "{text}");
        let config = load_config(&paths).unwrap();
        assert_eq!(config.concurrency.global, 5);
        assert_eq!(config.app_dirs, [PathBuf::from("/Applications"), PathBuf::from("~/Apps")]);
        assert!(!config.confirm_dangerous);
        assert_eq!(config.updates.release_url, "file:///tmp/{app}.json");
        assert_eq!(get(&paths, "app_dirs").unwrap().as_deref(), Some(r#"["/Applications", "~/Apps"]"#));
        assert_eq!(get(&paths, "concurrency.global").unwrap().as_deref(), Some("5"));
    }

    #[test]
    fn unset_brings_the_default_back() {
        let (_tmp, paths) = temp();
        set(&paths, "apps.photocraft.default_permission", "read").unwrap();
        set(&paths, "apps.photocraft.control_port", "7900").unwrap();
        assert_eq!(load_config(&paths).unwrap().apps[&CraftApp::PhotoCraft].default_permission, Some(PermissionMode::Read));
        let config = unset(&paths, "apps.photocraft.default_permission").unwrap();
        assert_eq!(config.apps[&CraftApp::PhotoCraft].default_permission, None);
        assert_eq!(config.apps[&CraftApp::PhotoCraft].control_port, Some(7900), "the rest stays");
        unset(&paths, "apps.lightcraft.control_port").unwrap();
        unset(&paths, "max_turns").unwrap();
        assert!(unset(&paths, "no.such").is_err());
    }

    #[test]
    fn set_accepts_toml_syntax() {
        let (_tmp, paths) = temp();
        set(&paths, "app_dirs", r#"["/A", "/B"]"#).unwrap();
        set(&paths, "install_dir", r#""/My Apps""#).unwrap();
        set(&paths, "default_agent", "gemini").unwrap();
        assert_eq!(load_config(&paths).unwrap().default_agent, AgentKind::Gemini);
        set(&paths, "default_agent", "'codex'").unwrap();
        let config = load_config(&paths).unwrap();
        assert_eq!(config.app_dirs, [PathBuf::from("/A"), PathBuf::from("/B")]);
        assert_eq!(config.install_dir, PathBuf::from("/My Apps"));
        assert_eq!(config.default_agent, AgentKind::Codex);
    }

    #[test]
    fn per_app_settings() {
        let (_tmp, paths) = temp();
        set(&paths, "apps.photocraft.control_port", "7979").unwrap();
        set(&paths, "apps.photocraft.default_permission", "dangerous").unwrap();
        set(&paths, "apps.photocraft.automation_write_roots", "/tmp/a,/tmp/b").unwrap();
        let config = load_config(&paths).unwrap();
        let app = config.apps.get(&CraftApp::PhotoCraft).unwrap();
        assert_eq!(app.control_port, Some(7979));
        assert_eq!(app.default_permission, Some(PermissionMode::Dangerous));
        assert_eq!(app.automation_write_roots, [PathBuf::from("/tmp/a"), PathBuf::from("/tmp/b")]);
        assert!(file(&paths).contains("[apps.photocraft]\ncontrol_port = 7979\n"), "{}", file(&paths));
        assert_eq!(get(&paths, "apps.photocraft.control_port").unwrap().as_deref(), Some("7979"));
        assert_eq!(get(&paths, "apps.vectorcraft.control_port").unwrap(), None);
        assert_eq!(get(&paths, "apps.vectorcraft").unwrap(), None);
        assert!(get(&paths, "apps").unwrap().unwrap().contains("[photocraft]"));
    }

    #[test]
    fn apps_lifecycle_settings() {
        let (_tmp, paths) = temp();
        assert_eq!(load_config(&paths).unwrap().apps_lifecycle, AppsLifecycle { quit_on_daemon_stop: true, idle_quit_minutes: 0 });
        set(&paths, "apps_lifecycle.idle_quit_minutes", "30").unwrap();
        set(&paths, "apps_lifecycle.quit_on_daemon_stop", "false").unwrap();
        assert_eq!(load_config(&paths).unwrap().apps_lifecycle, AppsLifecycle { quit_on_daemon_stop: false, idle_quit_minutes: 30 });
        assert!(file(&paths).contains("# Quit them after this many minutes with no task running; 0: never."), "comments stay");
    }

    #[test]
    fn invalid_values_are_refused_and_file_stays() {
        let (_tmp, paths) = temp();
        set(&paths, "max_turns", "12").unwrap();
        let before = file(&paths);
        let cases = [
            ("default_permission", "sometimes", "allowed values: read, standard, auto, dangerous"),
            ("default_agent", "gpt", "allowed values: claude, codex, gemini"),
            ("default_mode", "both", "allowed values: per_app, single"),
            ("apps.lightcraft.default_permission", "all", "allowed values: read, standard, auto, dangerous"),
            ("confirm_dangerous", "yes", "allowed values: true, false"),
            ("ask_before_restart_in_dangerous", "1", "allowed values: true, false"),
            ("max_turns", "0", "a whole number from 1 to 4294967295 expected"),
            ("concurrency.global", "three", "a whole number from 1"),
            ("ui.control_port", "70000", "a whole number from 1 to 65535 expected"),
            ("app_dirs", "[1, 2]", "a list expected"),
            ("apps_lifecycle.idle_quit_minutes", "-5", "a whole number from 0 to 4294967295 expected"),
            ("apps_lifecycle.idle_quit_minutes", "soon", "a whole number from 0"),
            ("apps_lifecycle.quit_on_daemon_stop", "maybe", "allowed values: true, false"),
        ];
        for (key, value, allowed) in cases {
            let e = set(&paths, key, value).unwrap_err();
            let msg = e.to_string();
            assert!(matches!(e, ConfigError::InvalidValue { .. }), "{key}: {e:?}");
            assert!(msg.starts_with(&format!("invalid value \"{value}\" for \"{key}\"; ")), "{msg}");
            assert!(msg.contains(allowed), "{msg}");
        }
        assert_eq!(file(&paths), before);
    }

    #[test]
    fn unknown_keys_and_apps_are_refused() {
        let (_tmp, paths) = temp();
        let e = set(&paths, "default_permision", "dangerous").unwrap_err();
        assert!(matches!(e, ConfigError::UnknownKey { .. }));
        assert!(e.to_string().contains("unknown setting \"default_permision\" (did you mean \"default_permission\"?); there are: app_dirs"), "{e}");
        assert!(e.to_string().contains("apps.<app>.control_port"), "{e}");
        let e = set(&paths, "apps.illustrator.control_port", "1").unwrap_err();
        assert!(e.to_string().contains("unknown app \"illustrator\""), "{e}");
        assert!(e.to_string().contains(&craftcrew_proto::CraftApp::NAMES.join(", ")), "{e}");
        assert!(set(&paths, "apps.vectorcraft.location", "/x").is_err());
        assert!(set(&paths, "concurrency", "3").is_err());
        assert!(set(&paths, "", "3").is_err());
        assert!(get(&paths, "nothing").is_err());
        assert!(get(&paths, "concurrency").unwrap().unwrap().contains("global = 3"));
    }

    #[test]
    fn set_refuses_to_write_a_file_that_would_not_load() {
        let (_tmp, paths) = temp();
        paths.ensure_home().unwrap();
        // `ui` is a value here, so `ui.control_port` cannot go in it.
        fs::write(paths.config_file(), "ui = 1\n").unwrap();
        let e = set(&paths, "ui.control_port", "8000").unwrap_err();
        assert!(matches!(e, ConfigError::NotATable { .. }), "{e:?}");
        assert_eq!(file(&paths), "ui = 1\n");
    }

    #[test]
    fn set_rechecks_the_whole_file_before_writing() {
        let (_tmp, paths) = temp();
        paths.ensure_home().unwrap();
        // `concurrency` must be a table: the edit itself is fine, the result would not load.
        fs::write(paths.config_file(), "concurrency = 5\n").unwrap();
        let e = set(&paths, "max_turns", "10").unwrap_err();
        assert!(matches!(e, ConfigError::Syntax { .. }), "{e:?}");
        assert_eq!(file(&paths), "concurrency = 5\n");
    }

    #[test]
    fn hand_edited_mistakes_are_reported_with_the_key() {
        let (_tmp, paths) = temp();
        paths.ensure_home().unwrap();
        fs::write(paths.config_file(), "[apps.photocraft]\ndefault_permission = \"whatever\"\n").unwrap();
        let e = load_config(&paths).unwrap_err().to_string();
        assert!(e.contains("config.toml: invalid value \"whatever\" for \"apps.photocraft.default_permission\""), "{e}");
        assert!(e.contains("read, standard, auto, dangerous"), "{e}");

        fs::write(paths.config_file(), "[apps.gimp]\ncontrol_port = 1\n").unwrap();
        assert!(load_config(&paths).unwrap_err().to_string().contains("unknown app \"gimp\""));

        fs::write(paths.config_file(), "max_turns = \n").unwrap();
        assert!(matches!(load_config(&paths), Err(ConfigError::Syntax { .. })));

        // Fixing the value with `set` works even though the file does not load.
        fs::write(paths.config_file(), "# my comment\ndefault_permission = \"whatever\"\n").unwrap();
        set(&paths, "default_permission", "auto").unwrap();
        assert_eq!(file(&paths), "# my comment\ndefault_permission = \"auto\"\n");
    }

    #[test]
    fn unknown_settings_in_the_file_are_kept() {
        let (_tmp, paths) = temp();
        paths.ensure_home().unwrap();
        fs::write(paths.config_file(), "future_setting = 1\n").unwrap();
        assert_eq!(load_config(&paths).unwrap(), Config::default());
        set(&paths, "max_turns", "9").unwrap();
        assert!(file(&paths).contains("future_setting = 1"));
    }

    #[test]
    fn each_agent_has_its_model_and_effort() {
        let (_tmp, paths) = temp();
        let config = load_config(&paths).unwrap();
        assert_eq!(config.agents, Agents::default());
        assert_eq!((config.agents.of(AgentKind::Codex).model(), config.agents.of(AgentKind::Codex).effort()), (None, None));
        let text = file(&paths);
        assert!(text.contains("# `craftcrew agents models` lists what each CLI offers.\n[agents.claude]\nmodel = \"\"\neffort = \"\"\n"), "{text}");
        assert!(text.contains("[agents.gemini]\nmodel = \"\"\neffort = \"\"\n"), "{text}");
        set(&paths, "agents.codex.effort", "high").unwrap();
        set(&paths, "agents.claude.model", "opus").unwrap();
        set(&paths, "sessions.coordinator_effort", "low").unwrap();
        let config = load_config(&paths).unwrap();
        assert_eq!(config.agents.of(AgentKind::Codex).effort().as_deref(), Some("high"));
        assert_eq!(config.agents.of(AgentKind::Claude).model().as_deref(), Some("opus"));
        assert_eq!(config.sessions.coordinator_effort, "low");
        assert_eq!(get(&paths, "agents.codex.effort").unwrap().as_deref(), Some("high"));
        // An effort no CLI knows still reads: it is refused when a task is sent.
        set(&paths, "agents.gemini.effort", "enormous").unwrap();
        assert_eq!(load_config(&paths).unwrap().agents.gemini.effort, "enormous");
    }

    #[test]
    fn save_merges_into_the_commented_file() {
        let (_tmp, paths) = temp();
        let mut config = load_config(&paths).unwrap();
        config.default_permission = PermissionMode::Dangerous;
        config.concurrency.codex = 4;
        config.apps.insert(CraftApp::VectorCraft, AppConfig { control_port: Some(7981), ..AppConfig::default() });
        save(&paths, &config).unwrap();
        let text = file(&paths);
        assert!(text.contains("(\"Dangerously skip permissions\")\ndefault_permission = \"dangerous\"\n"), "{text}");
        assert!(text.contains("# Codex agents\ncodex = 4\n"), "{text}");
        assert!(text.contains("# Gemini (Antigravity CLI) agents\ngemini = 1\n"), "{text}");
        assert!(text.contains("[apps.vectorcraft]\ncontrol_port = 7981\n"), "{text}");
        assert_eq!(load_config(&paths).unwrap(), config);

        // Unsetting a per-app value removes it; saving the same config changes nothing.
        config.apps.clear();
        save(&paths, &config).unwrap();
        assert!(!file(&paths).contains("control_port = 7981"));
        let before = file(&paths);
        save(&paths, &config).unwrap();
        assert_eq!(file(&paths), before);
        assert_eq!(load_config(&paths).unwrap(), config);
    }

    #[test]
    fn save_keeps_how_unchanged_values_are_written() {
        let (_tmp, paths) = temp();
        paths.ensure_home().unwrap();
        let text = "app_dirs = [\n  '/Applications', # system\n  '~/Applications',\n]\nmax_turns = 40\n";
        fs::write(paths.config_file(), text).unwrap();
        let config = load_config(&paths).unwrap();
        save(&paths, &config).unwrap();
        assert!(file(&paths).starts_with(text), "{}", file(&paths));
    }

    #[test]
    fn narration_settings() {
        let (_tmp, paths) = temp();
        let config = load_config(&paths).unwrap();
        assert_eq!(config.narration.provider, TtsProvider::Edge);
        assert_eq!(config.narration.edge.voice, "en-US-AriaNeural");
        assert_eq!(config.narration.elevenlabs.model, "eleven_multilingual_v2");
        assert!(file(&paths).contains("[narration.edge]\n"));

        set(&paths, "narration.edge.voice", "bs-BA-VesnaNeural").unwrap();
        set(&paths, "narration.edge.language", "bs-BA").unwrap();
        set(&paths, "narration.provider", "elevenlabs").unwrap();
        set(&paths, "narration.elevenlabs.voice", "21m00Tcm4TlvDq8ikWAM").unwrap();
        set(&paths, "narration.elevenlabs.speed", "1.1").unwrap();
        set(&paths, "narration.elevenlabs.stability", "1").unwrap();
        set(&paths, "narration.max_chars", "8000").unwrap();
        let text = file(&paths);
        assert!(text.contains("# Language (a locale, e.g. \"bs-BA\") and voice"), "comments stay: {text}");
        assert!(text.contains("voice = \"bs-BA-VesnaNeural\"\n"), "{text}");
        assert!(text.contains("speed = 1.1\n"), "{text}");
        let config = load_config(&paths).unwrap();
        assert_eq!(config.narration.provider, TtsProvider::ElevenLabs);
        assert_eq!(config.narration.edge.voice, "bs-BA-VesnaNeural");
        assert_eq!(config.narration.edge.language, "bs-BA");
        assert_eq!(config.narration.elevenlabs.voice, "21m00Tcm4TlvDq8ikWAM");
        assert_eq!(config.narration.elevenlabs.speed, 1.1);
        assert_eq!(config.narration.elevenlabs.stability, 1.0);
        assert_eq!(config.narration.max_chars, 8000);
        assert_eq!(get(&paths, "narration.edge.voice").unwrap().as_deref(), Some("bs-BA-VesnaNeural"));
        assert_eq!(get(&paths, "narration.elevenlabs.similarity").unwrap().as_deref(), Some("0.75"));
        assert!(get(&paths, "narration.edge").unwrap().unwrap().contains("rate = \"+0%\""));

        let before = file(&paths);
        let cases = [
            ("narration.provider", "polly", "allowed values: edge, elevenlabs"),
            ("narration.elevenlabs.speed", "2", "a number from 0.7 to 1.2 expected"),
            ("narration.elevenlabs.stability", "-0.1", "a number from 0 to 1 expected"),
            ("narration.elevenlabs.similarity", "high", "a number from 0 to 1 expected"),
            ("narration.max_chars", "0", "a whole number from 1 to 100000 expected"),
        ];
        for (key, value, allowed) in cases {
            let e = set(&paths, key, value).unwrap_err();
            assert!(matches!(e, ConfigError::InvalidValue { .. }), "{key}: {e:?}");
            assert!(e.to_string().contains(allowed), "{e}");
        }
        assert!(matches!(set(&paths, "narration.edge.speaker", "x"), Err(ConfigError::UnknownKey { .. })));
        assert_eq!(file(&paths), before);

        fs::write(paths.config_file(), "[narration]\nprovider = \"google\"\n").unwrap();
        let e = load_config(&paths).unwrap_err().to_string();
        assert!(e.contains("invalid value \"google\" for \"narration.provider\""), "{e}");
        fs::write(paths.config_file(), "[narration.elevenlabs]\nspeed = 1\n").unwrap();
        assert_eq!(load_config(&paths).unwrap().narration.elevenlabs.speed, 1.0, "a whole number is a number too");
    }

    #[test]
    fn hub_settings() {
        let (_tmp, paths) = temp();
        let config = load_config(&paths).unwrap();
        assert_eq!(config.hub, HubSettings::default());
        assert_eq!(config.hub.limits(), crate::hub::HubLimits::default(), "the file's defaults are the hub's");
        assert!(file(&paths).contains("official_tools = 12\nofficial_tools_kb = 16\n"));
        set(&paths, "hub.official_tools", "0").unwrap();
        set(&paths, "hub.official_tools_kb", "8").unwrap();
        set(&paths, "hub.reply_chars", "12000").unwrap();
        set(&paths, "hub.screenshot_px", "1024").unwrap();
        set(&paths, "hub.screenshot_kb", "200").unwrap();
        assert_eq!(config.hub.job_limit(), std::time::Duration::from_secs(3600));
        set(&paths, "hub.job_minutes", "90").unwrap();
        assert_eq!(load_config(&paths).unwrap().hub.job_limit(), std::time::Duration::from_secs(5400));
        let limits = load_config(&paths).unwrap().hub.limits();
        assert_eq!(
            limits,
            crate::hub::HubLimits { reply_chars: 12_000, shot_side: 1024, shot_bytes: 200_000, official_tools: 0, official_bytes: 8000 }
        );
        for (key, value, why) in [
            ("hub.official_tools", "-1", "a whole number from 0 to 1000 expected"),
            ("hub.official_tools_kb", "0", "a whole number from 1 to 1000 expected"),
            ("hub.reply_chars", "100", "a whole number from 2000 to 1000000 expected"),
            ("hub.screenshot_px", "64", "a whole number from 256 to 8192 expected"),
            ("hub.job_minutes", "0", "a whole number from 1 to 1440 expected"),
        ] {
            let e = set(&paths, key, value).unwrap_err().to_string();
            assert!(e.contains(why), "{key}: {e}");
        }
        // A background media job: two hours unless the settings say otherwise.
        assert_eq!(config.media.job_limit(), std::time::Duration::from_secs(7200));
        set(&paths, "media.job_minutes", "30").unwrap();
        assert_eq!(load_config(&paths).unwrap().media.job_limit(), std::time::Duration::from_secs(1800));
        assert!(set(&paths, "media.job_minutes", "0").unwrap_err().to_string().contains("a whole number from 1 to 1440 expected"));
        // A file from before the section: the defaults.
        fs::write(paths.config_file(), "max_turns = 10\n").unwrap();
        assert_eq!(load_config(&paths).unwrap().hub, HubSettings::default());
        assert_eq!(load_config(&paths).unwrap().media, Media::default());
    }

    /// `KEYS` lists exactly the settings of `Config`.
    #[test]
    fn keys_match_the_config_struct() {
        let mut config = Config::default();
        config.apps.insert(
            CraftApp::FilmCraft,
            AppConfig {
                control_port: Some(1),
                token_file: Some("/t".into()),
                automation_read_roots: vec!["/r".into()],
                automation_write_roots: vec!["/w".into()],
                default_permission: Some(PermissionMode::Read),
                cli_path: Some("/c".into()),
                path: Some("/p.app".into()),
                always_on: true,
                source: AppSource::Git,
                repo: Some("/src/filmcraft".into()),
                git_ref: Some("v0.6.0".into()),
            },
        );
        let doc: DocumentMut = toml::to_string(&config).unwrap().parse().unwrap();
        fn leaves(table: &dyn TableLike, prefix: &str, out: &mut Vec<String>) {
            for (k, item) in table.iter() {
                let key = join(prefix, k);
                match item.as_table_like() {
                    Some(t) => leaves(t, &key, out),
                    None => out.push(pattern(&key).unwrap()),
                }
            }
        }
        let mut found = Vec::new();
        leaves(doc.as_table(), "", &mut found);
        found.sort();
        let mut keys: Vec<String> = KEYS.iter().map(|(k, _)| (*k).to_owned()).collect();
        keys.sort();
        assert_eq!(found, keys);
        validate(doc.as_table(), "").unwrap();
    }
}
