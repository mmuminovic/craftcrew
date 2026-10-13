//! `orkestar-proto` (L0): the types every Orkestar crate and process agrees on.
//!
//! Agent kinds, permission modes, task states, agent events, ArtCraft app identifiers and the
//! messages exchanged between `ork`, the desktop app and `ork daemon` over the local socket.
//! Plain data only (serde), no I/O, so the thin UI can depend on it.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

pub mod ipc;
pub mod text;

/// A value that is not one of an enum's names.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("nepoznata vrednost „{value}“ za {what}; dozvoljene vrednosti: {}", .allowed.join(", "))]
pub struct ParseError {
    /// What was being parsed, in Serbian (`"agent"`, `"režim dozvola"`, …).
    pub what: &'static str,
    pub value: String,
    pub allowed: &'static [&'static str],
}

/// Defines a fieldless enum whose variants have one fixed name each, used everywhere: serde
/// (config, IPC), `Display` / `FromStr` (CLI) and `NAMES` (help and error messages).
macro_rules! named_enum {
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident ($what:literal) {
            $( $(#[$vmeta:meta])* $variant:ident = $str:literal, )+
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        $vis enum $name {
            $( $(#[$vmeta])* $variant, )+
        }

        impl $name {
            /// Every variant, in declaration order.
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];
            /// The names of `ALL`, as they appear in config files, the CLI and IPC.
            pub const NAMES: &'static [&'static str] = &[$($str),+];

            pub const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $str,)+
                }
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl FromStr for $name {
            type Err = ParseError;

            fn from_str(s: &str) -> Result<Self, ParseError> {
                match s {
                    $($str => Ok(Self::$variant),)+
                    _ => Err(ParseError { what: $what, value: s.to_owned(), allowed: Self::NAMES }),
                }
            }
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(self.as_str())
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let s = String::deserialize(deserializer)?;
                s.parse().map_err(serde::de::Error::custom)
            }
        }
    };
}

named_enum! {
    /// Which coding agent runs a task (a local CLI on the user's subscription, never an API).
    pub enum AgentKind ("agent") {
        /// Claude Code: `claude`, signed in with claude.ai (Pro/Max).
        Claude = "claude",
        /// Codex: `codex`, signed in with ChatGPT (Plus/Pro).
        Codex = "codex",
    }
}

named_enum! {
    /// How much an agent may do, both in its own sandbox and in the apps (Orkestar MCP hub).
    #[derive(Default)]
    pub enum PermissionMode ("režim dozvola") {
        /// Read only: inspect, screenshots, command lists.
        Read = "read",
        /// All commands; risky ones ask the user.
        #[default]
        Standard = "standard",
        /// All commands; risky ones are refused without asking.
        Auto = "auto",
        /// "Dangerously skip permissions": everything allowed, nothing asked.
        Dangerous = "dangerous",
    }
}

impl PermissionMode {
    /// The name people see, in Serbian; `dangerous` keeps the name users know from the CLIs.
    pub const fn label_sr(self) -> &'static str {
        match self {
            Self::Read => "Samo čitanje",
            Self::Standard => "Standardno",
            Self::Auto => "Automatski",
            Self::Dangerous => "Dangerously skip permissions",
        }
    }

    /// One sentence on what the mode allows, for the agent and in the apps.
    pub const fn description_sr(self) -> &'static str {
        match self {
            Self::Read => "Agent samo gleda: čita fajlove i stanje aplikacija, pravi snimke ekrana, ništa ne menja.",
            Self::Standard => {
                "Agent menja fajlove samo u ~/Orkestar i koristi alate aplikacija, bez shell-a; rizične radnje u aplikacijama traže tvoje odobrenje."
            }
            Self::Auto => "Agent radi sam, bez pitanja; rizične radnje u aplikacijama se odbijaju umesto da te pitaju.",
            Self::Dangerous => "Sve je dozvoljeno i ništa se ne pita: agent radi bez sandbox-a i bez odobrenja. Svaki zadatak se upisuje u audit.",
        }
    }

    /// "Dangerously skip permissions": shown with a red badge and written to the audit log.
    pub const fn is_dangerous(self) -> bool {
        matches!(self, Self::Dangerous)
    }
}

named_enum! {
    /// Where a task's permission mode came from, strongest first.
    pub enum PermissionSource ("izvor režima") {
        /// Chosen for this task (`--permissions`, `--dangerously-skip-permissions`, the prompt bar).
        Explicit = "explicit",
        /// The recipe step's own mode.
        RecipeStep = "recipe_step",
        /// `[apps.<app>].default_permission`.
        AppDefault = "app_default",
        /// The global `default_permission`.
        Global = "global",
    }
}

impl PermissionSource {
    /// For people, in Serbian.
    pub const fn label_sr(self) -> &'static str {
        match self {
            Self::Explicit => "izabrano za zadatak",
            Self::RecipeStep => "korak recepta",
            Self::AppDefault => "podrazumevano za aplikaciju",
            Self::Global => "globalno podrazumevano",
        }
    }
}

named_enum! {
    /// An official ArtCraft app.
    pub enum CraftApp ("aplikacija") {
        VectorCraft = "vectorcraft",
        PhotoCraft = "photocraft",
        LightCraft = "lightcraft",
        DesignCraft = "designcraft",
        EffectCraft = "effectcraft",
        FilmCraft = "filmcraft",
    }
}

impl CraftApp {
    /// The product name: the `.app` bundle and its executable are named after it
    /// (`VectorCraft.app/Contents/MacOS/VectorCraft`).
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::VectorCraft => "VectorCraft",
            Self::PhotoCraft => "PhotoCraft",
            Self::LightCraft => "LightCraft",
            Self::DesignCraft => "DesignCraft",
            Self::EffectCraft => "EffectCraft",
            Self::FilmCraft => "FilmCraft",
        }
    }
}

named_enum! {
    /// What a transfer does with the exported file in the destination app.
    pub enum TransferAs ("način prenosa") {
        /// Into the active document (place / import).
        Place = "place",
        /// As a new document.
        Open = "open",
    }
}

impl TransferAs {
    /// For people, in Serbian.
    pub const fn label_sr(self) -> &'static str {
        match self {
            Self::Place => "postavi u aktivni dokument",
            Self::Open => "otvori kao novi dokument",
        }
    }
}

named_enum! {
    /// What a command of an app does, for the permission policy (`docs/ARHITEKTURA.md`
    /// § Režimi dozvola).
    pub enum CommandKind ("vrsta komande") {
        /// Only looks: inspecting, listing, the command catalog.
        Read = "read",
        /// Changes the document or the app's state; the user can undo or redo it in the app.
        Modify = "modify",
        /// One of the risky actions (`docs/APLIKACIJE.md` § Rizične radnje).
        Risky = "risky",
    }
}

impl CommandKind {
    /// For people, in Serbian.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Read => "čitanje",
            Self::Modify => "izmena",
            Self::Risky => "rizično",
        }
    }
}

named_enum! {
    /// Why a command is risky: the columns of `docs/APLIKACIJE.md` § Rizične radnje.
    pub enum Risk ("rizik") {
        /// Quits the app.
        Quit = "quit",
        /// Closes or replaces a document and drops its unsaved changes.
        Discard = "discard",
        /// Writes a file and replaces one that is there.
        Overwrite = "overwrite",
        /// Deletes or moves files on disk.
        Files = "files",
        /// Installs or runs plug-ins, scripts or downloaded models.
        Code = "code",
        /// Changes the user's settings for good.
        Profile = "profile",
        /// Reaches outside the app: prints, opens other apps or the browser.
        Outside = "outside",
    }
}

impl Risk {
    /// What the agent wants to do, as an imperative for the approval question
    /// („PhotoCraft želi: zatvori dokument bez čuvanja“).
    pub const fn wish_sr(self) -> &'static str {
        match self {
            Self::Quit => "ugasi aplikaciju",
            Self::Discard => "zatvori dokument bez čuvanja",
            Self::Overwrite => "snimi preko postojećeg fajla",
            Self::Files => "obriši ili premesti fajlove",
            Self::Code => "instaliraj ili pokreni kod",
            Self::Profile => "trajno promeni podešavanja",
            Self::Outside => "izađi van aplikacije",
        }
    }

    /// For people, in Serbian.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Quit => "gasi aplikaciju",
            Self::Discard => "odbacuje nesačuvane izmene",
            Self::Overwrite => "piše preko postojećeg fajla",
            Self::Files => "briše ili premešta fajlove",
            Self::Code => "instalira ili pokreće kod",
            Self::Profile => "trajno menja podešavanja",
            Self::Outside => "izlazi van aplikacije",
        }
    }
}

named_enum! {
    /// What `ork install|update|install-cli|rollback` does to an app.
    pub enum InstallAction ("radnja") {
        /// The latest official release of an app that is not installed, with its `<app>-cli`.
        Install = "install",
        /// The installed app (and its `<app>-cli`) to the latest official release.
        Update = "update",
        /// The `<app>-cli` of the installed version.
        InstallCli = "install_cli",
        /// Back to the previous version kept in `~/.orkestar/stare-verzije`.
        Rollback = "rollback",
    }
}

named_enum! {
    /// How a prompt is spread over the chosen apps.
    #[derive(Default)]
    pub enum RunMode ("način rada") {
        /// One agent per app, all working at once.
        #[default]
        PerApp = "per_app",
        /// One agent gets the tools of every chosen app.
        Single = "single",
    }
}

named_enum! {
    /// Where a task is in its life.
    pub enum TaskState ("stanje zadatka") {
        Queued = "queued",
        Running = "running",
        /// Stopped until the user approves or denies a risky action.
        WaitingApproval = "waiting_approval",
        Done = "done",
        Failed = "failed",
        /// The subscription's usage limit was reached.
        Limited = "limited",
        Cancelled = "cancelled",
    }
}

impl TaskState {
    /// The task will not run again.
    pub const fn is_terminal(self) -> bool {
        matches!(self, Self::Done | Self::Failed | Self::Limited | Self::Cancelled)
    }
}

named_enum! {
    /// Where a step of a recipe run is.
    pub enum RecipeStepState ("stanje koraka") {
        /// Not started: its `needs` are not done yet, or an app it needs is busy.
        Pending = "pending",
        Running = "running",
        /// One of its tasks waits for the user's approval (the whole run waits).
        WaitingApproval = "waiting_approval",
        Done = "done",
        Failed = "failed",
        /// Not run: a step it needs failed or was skipped, or its app is not installed.
        Skipped = "skipped",
        Cancelled = "cancelled",
    }
}

impl RecipeStepState {
    /// Over for this run (`recipes.resume` starts the failed, skipped and cancelled ones again).
    pub const fn is_terminal(self) -> bool {
        matches!(self, Self::Done | Self::Failed | Self::Skipped | Self::Cancelled)
    }

    /// For people, in Serbian.
    pub const fn label_sr(self) -> &'static str {
        match self {
            Self::Pending => "čeka",
            Self::Running => "radi",
            Self::WaitingApproval => "čeka odobrenje",
            Self::Done => "gotovo",
            Self::Failed => "neuspeh",
            Self::Skipped => "preskočen",
            Self::Cancelled => "otkazan",
        }
    }
}

named_enum! {
    /// What a task does.
    pub enum TaskKind ("vrsta zadatka") {
        /// A Claude Code or Codex agent working from a prompt.
        Agent = "agent",
        /// One command run directly in an app.
        AppCommand = "app_command",
        /// A file moved from one app to another.
        Transfer = "transfer",
        /// One step of a recipe.
        RecipeStep = "recipe_step",
    }
}

named_enum! {
    /// The user's answer to a risky action.
    pub enum ApprovalDecision ("odluka") {
        Approved = "approved",
        Denied = "denied",
        /// Approved, and the same action is approved from now on.
        Always = "always",
        /// Nobody answered within `approval_timeout_s`: refused.
        TimedOut = "timed_out",
    }
}

/// What an agent reports while it works (parsed from `claude` / `codex` output, or from the
/// Orkestar MCP hub). Times are unix milliseconds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AgentEvent {
    SessionStarted { session_id: String },
    Text { text: String },
    ToolCall { name: String, input: serde_json::Value },
    ToolResult { name: Option<String>, ok: bool, summary: String },
    Screenshot { app: CraftApp, path: String },
    FileWritten { path: String },
    Usage { input_tokens: Option<u64>, output_tokens: Option<u64>, turns: Option<u32> },
    LimitReached { resets_at_ms: Option<i64>, raw: String },
    ApprovalNeeded { request_id: String, app: CraftApp, action: String },
    Error { message: String },
    Done { ok: bool, final_text: Option<String> },
}

#[cfg(test)]
mod tests {
    use super::*;

    fn round_trips<T>(all: &[T], names: &[&str])
    where
        T: Copy + PartialEq + fmt::Debug + fmt::Display + FromStr<Err = ParseError> + Serialize + for<'de> Deserialize<'de>,
    {
        assert_eq!(all.len(), names.len());
        for (v, name) in all.iter().zip(names) {
            assert_eq!(v.to_string(), *name);
            assert_eq!(name.parse::<T>().unwrap(), *v);
            let json = serde_json::to_string(v).unwrap();
            assert_eq!(json, format!("\"{name}\""));
            assert_eq!(serde_json::from_str::<T>(&json).unwrap(), *v);
        }
    }

    #[test]
    fn names_round_trip() {
        round_trips(AgentKind::ALL, &["claude", "codex"]);
        round_trips(PermissionMode::ALL, &["read", "standard", "auto", "dangerous"]);
        round_trips(PermissionSource::ALL, &["explicit", "recipe_step", "app_default", "global"]);
        round_trips(CraftApp::ALL, &["vectorcraft", "photocraft", "lightcraft", "designcraft", "effectcraft", "filmcraft"]);
        round_trips(RunMode::ALL, &["per_app", "single"]);
        round_trips(TaskState::ALL, &["queued", "running", "waiting_approval", "done", "failed", "limited", "cancelled"]);
        round_trips(TaskKind::ALL, &["agent", "app_command", "transfer", "recipe_step"]);
        round_trips(ApprovalDecision::ALL, &["approved", "denied", "always", "timed_out"]);
    }

    #[test]
    fn agent_events_are_tagged_by_type() {
        let e = AgentEvent::Screenshot { app: CraftApp::PhotoCraft, path: "/tmp/a.png".into() };
        assert_eq!(serde_json::to_string(&e).unwrap(), r#"{"type":"screenshot","app":"photocraft","path":"/tmp/a.png"}"#);
        let done: AgentEvent = serde_json::from_str(r#"{"type":"done","ok":true,"final_text":null}"#).unwrap();
        assert_eq!(done, AgentEvent::Done { ok: true, final_text: None });
    }

    #[test]
    fn display_names_match_ids() {
        for app in CraftApp::ALL {
            assert_eq!(app.display_name().to_ascii_lowercase(), app.as_str());
        }
    }

    #[test]
    fn permission_mode_labels() {
        assert_eq!(PermissionMode::Dangerous.label_sr(), "Dangerously skip permissions");
        assert_eq!(
            PermissionMode::ALL.iter().map(|m| m.label_sr()).collect::<Vec<_>>(),
            ["Samo čitanje", "Standardno", "Automatski", "Dangerously skip permissions"]
        );
        assert_eq!(PermissionMode::ALL.iter().filter(|m| m.is_dangerous()).count(), 1);
        assert!(PermissionMode::ALL.iter().all(|m| !m.description_sr().is_empty()));
    }

    #[test]
    fn terminal_states() {
        let terminal: Vec<TaskState> = TaskState::ALL.iter().copied().filter(|s| s.is_terminal()).collect();
        assert_eq!(terminal, [TaskState::Done, TaskState::Failed, TaskState::Limited, TaskState::Cancelled]);
    }

    #[test]
    fn unknown_name_lists_allowed_values_in_serbian() {
        let e = "sometimes".parse::<PermissionMode>().unwrap_err();
        assert_eq!(e.to_string(), "nepoznata vrednost „sometimes“ za režim dozvola; dozvoljene vrednosti: read, standard, auto, dangerous");
        let e = serde_json::from_str::<CraftApp>("\"VectorCraft\"").unwrap_err();
        assert!(e.to_string().contains("dozvoljene vrednosti: vectorcraft, photocraft"), "{e}");
    }

    #[test]
    fn defaults() {
        assert_eq!(PermissionMode::default(), PermissionMode::Standard);
        assert_eq!(RunMode::default(), RunMode::PerApp);
    }
}
