//! `craftcrew-proto` (L0): the types every CraftCrew crate and process agrees on.
//!
//! Agent kinds, permission modes, task states, agent events, ArtCraft app identifiers and the
//! messages exchanged between `craftcrew`, the desktop app and `craftcrew daemon` over the local socket.
//! Plain data only (serde), no I/O, so the thin UI can depend on it.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

pub mod audit;
pub mod captions;
pub mod deps;
pub mod drift;
pub mod history;
pub mod ipc;
pub mod isolation;
pub mod phases;
pub mod playback;
pub mod process;
pub mod proposal;
pub mod questions;
pub mod results;
pub mod settings;
pub mod skills;
pub mod subject;
pub mod text;

/// A value that is not one of an enum's names.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("unknown value \"{value}\" for {what}; allowed values: {}", .allowed.join(", "))]
pub struct ParseError {
    /// What was being parsed, for people (`"agent"`, `"permission mode"`, …).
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

// After `named_enum!`, which it uses.
pub mod media;
pub mod transcript;
pub mod tts;
pub use tts::{Narrator, TtsCredits, TtsLanguage, TtsModel, TtsProvider, TtsVoice, WordTiming};

pub mod capabilities;
pub mod ending;
pub mod handoff;
pub mod images;
pub mod progress;

named_enum! {
    /// Which coding agent runs a task (a local CLI on the user's subscription, never an API).
    pub enum AgentKind ("agent") {
        /// Claude Code: `claude`, signed in with claude.ai (Pro/Max).
        Claude = "claude",
        /// Codex: `codex`, signed in with ChatGPT (Plus/Pro).
        Codex = "codex",
        /// Gemini: `agy` (Antigravity CLI), signed in with a Google AI Pro/Ultra account.
        Gemini = "gemini",
    }
}

impl AgentKind {
    /// An agent CraftCrew works without: when its CLI is not installed, nothing needs fixing
    /// (Gemini; Claude Code and Codex are expected).
    pub const fn is_extra(self) -> bool {
        matches!(self, Self::Gemini)
    }
}

named_enum! {
    /// How much an agent may do, both in its own sandbox and in the apps (CraftCrew MCP hub).
    #[derive(Default)]
    pub enum PermissionMode ("permission mode") {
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
    /// The name people see; `dangerous` keeps the name users know from the CLIs.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Read => "Read only",
            Self::Standard => "Standard",
            Self::Auto => "Auto",
            Self::Dangerous => "Dangerously skip permissions",
        }
    }

    /// One sentence on what the mode allows, for the agent and in the apps.
    pub const fn description(self) -> &'static str {
        match self {
            Self::Read => "The agent only looks: it reads files and app state and takes screenshots, but changes nothing.",
            Self::Standard => {
                "The agent changes files only in ~/CraftCrew and uses the apps' tools, without a shell; risky actions in the apps ask for your approval."
            }
            Self::Auto => "The agent works on its own, without asking; risky actions in the apps are refused instead of asking you.",
            Self::Dangerous => {
                "Everything is allowed and nothing is asked: the agent works without a sandbox and without approvals. Every task is written to the audit log."
            }
        }
    }

    /// "Dangerously skip permissions": shown with a red badge and written to the audit log.
    pub const fn is_dangerous(self) -> bool {
        matches!(self, Self::Dangerous)
    }
}

named_enum! {
    /// Where a task's permission mode came from, strongest first.
    pub enum PermissionSource ("permission source") {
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
    /// For people.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Explicit => "chosen for the task",
            Self::RecipeStep => "recipe step",
            Self::AppDefault => "app default",
            Self::Global => "global default",
        }
    }
}

named_enum! {
    /// An official ArtCraft app.
    pub enum CraftApp ("app") {
        VectorCraft = "vectorcraft",
        PhotoCraft = "photocraft",
        LightCraft = "lightcraft",
        DesignCraft = "designcraft",
        EffectCraft = "effectcraft",
        FilmCraft = "filmcraft",
        FigCraft = "figcraft",
        SoundCraft = "soundcraft",
        DeckCraft = "deckcraft",
        GridCraft = "gridcraft",
        WordCraft = "wordcraft",
        PdfCraft = "pdfcraft",
        CADCraft = "cadcraft",
        SolidCraft = "solidcraft",
        TextureCraft = "texturecraft",
        MaterialCraft = "materialcraft",
        AniCraft = "anicraft",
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
            Self::FigCraft => "FigCraft",
            Self::SoundCraft => "SoundCraft",
            Self::DeckCraft => "DeckCraft",
            Self::GridCraft => "GridCraft",
            Self::WordCraft => "WordCraft",
            Self::PdfCraft => "PdfCraft",
            Self::CADCraft => "CADCraft",
            Self::SolidCraft => "SolidCraft",
            Self::TextureCraft => "TextureCraft",
            Self::MaterialCraft => "MaterialCraft",
            Self::AniCraft => "AniCraft",
        }
    }

    /// Agents work in this app only through its official `<app>-cli mcp`, headless and confined
    /// to the task's folder, never in its window: the window's channel has nothing an agent can
    /// use (PdfCraft: only `ui.*`, and every save or export opens the system's file panel), or
    /// there is no channel at all (AniCraft: its window takes no requests; `anicraft-cli` is its
    /// whole engine, in the app's bundle).
    pub const fn works_headless(self) -> bool {
        match self {
            Self::VectorCraft
            | Self::PhotoCraft
            | Self::LightCraft
            | Self::DesignCraft
            | Self::EffectCraft
            | Self::FilmCraft
            | Self::FigCraft
            | Self::SoundCraft
            | Self::DeckCraft
            | Self::GridCraft
            | Self::WordCraft
            | Self::CADCraft
            | Self::SolidCraft
            | Self::TextureCraft
            | Self::MaterialCraft => false,
            Self::PdfCraft | Self::AniCraft => true,
        }
    }

    /// The group the app is shown in (the Apps screen, the app picker, `docs/APPS.md`).
    pub const fn group(self) -> AppGroup {
        match self {
            Self::VectorCraft | Self::PhotoCraft | Self::LightCraft | Self::FigCraft => AppGroup::Images,
            Self::EffectCraft | Self::FilmCraft | Self::SoundCraft | Self::AniCraft => AppGroup::VideoAudio,
            Self::DesignCraft | Self::DeckCraft | Self::GridCraft | Self::WordCraft | Self::PdfCraft => AppGroup::Documents,
            Self::CADCraft | Self::SolidCraft | Self::TextureCraft | Self::MaterialCraft => AppGroup::ThreeD,
        }
    }
}

named_enum! {
    /// A group of apps that make the same kind of work.
    pub enum AppGroup ("app group") {
        /// Pictures, vectors, photos and interface design.
        Images = "images",
        /// Motion graphics, video and sound.
        VideoAudio = "video-audio",
        /// Pages, documents, slides, spreadsheets and PDFs.
        Documents = "documents",
        /// 3D models, materials, textures and technical drawings.
        ThreeD = "3d",
    }
}

impl AppGroup {
    /// For people.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Images => "Images & design",
            Self::VideoAudio => "Video & audio",
            Self::Documents => "Documents",
            Self::ThreeD => "3D & CAD",
        }
    }

    /// The apps of this group, in catalog order.
    pub fn apps(self) -> impl Iterator<Item = CraftApp> {
        CraftApp::ALL.iter().copied().filter(move |a| a.group() == self)
    }
}

named_enum! {
    /// What a transfer does with the exported file in the destination app.
    pub enum TransferAs ("transfer mode") {
        /// Into the active document (place / import).
        Place = "place",
        /// As a new document.
        Open = "open",
    }
}

impl TransferAs {
    /// For people.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Place => "place into the active document",
            Self::Open => "open as a new document",
        }
    }
}

named_enum! {
    /// What a command of an app does, for the permission policy (`docs/ARCHITECTURE.md`
    /// § Permission modes).
    pub enum CommandKind ("command kind") {
        /// Only looks: inspecting, listing, the command catalog.
        Read = "read",
        /// Changes the document or the app's state; the user can undo or redo it in the app.
        Modify = "modify",
        /// One of the risky actions (`docs/APPS.md` § Risky actions).
        Risky = "risky",
    }
}

impl CommandKind {
    /// For people.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Modify => "modify",
            Self::Risky => "risky",
        }
    }
}

named_enum! {
    /// Why a command is risky: the columns of `docs/APPS.md` § Risky actions.
    pub enum Risk ("risk") {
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
        /// New in the installed version, suspicious by its name, and not reviewed by the user yet
        /// (the rules take it for an edit only by default).
        Unreviewed = "unreviewed",
    }
}

named_enum! {
    /// What the user decided a command is (`craftcrew app <app> review <id> --as …`), for every
    /// version of the app from then on.
    pub enum ReviewVerdict ("verdict") {
        /// An edit: allowed as edits are.
        Edit = "edit",
        /// Risky: asked about in Standard, refused in Auto.
        Risky = "risky",
    }
}

impl Risk {
    /// What the agent wants to do, as an imperative for the approval question
    /// ("PhotoCraft wants to: close the document without saving").
    pub const fn wish(self) -> &'static str {
        match self {
            Self::Quit => "quit the app",
            Self::Discard => "close the document without saving",
            Self::Overwrite => "save over an existing file",
            Self::Files => "delete or move files",
            Self::Code => "install or run code",
            Self::Profile => "change settings for good",
            Self::Outside => "reach outside the app",
            Self::Unreviewed => "use a command new in this version that you have not reviewed",
        }
    }

    /// For people.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Quit => "quits the app",
            Self::Discard => "drops unsaved changes",
            Self::Overwrite => "writes over an existing file",
            Self::Files => "deletes or moves files",
            Self::Code => "installs or runs code",
            Self::Profile => "changes settings for good",
            Self::Outside => "reaches outside the app",
            Self::Unreviewed => "is new and not reviewed yet",
        }
    }
}

named_enum! {
    /// What `craftcrew install|update|install-cli|rollback` does to an app.
    pub enum InstallAction ("action") {
        /// The latest official release of an app that is not installed, with its `<app>-cli`.
        Install = "install",
        /// The installed app (and its `<app>-cli`) to the latest official release.
        Update = "update",
        /// The `<app>-cli` of the installed version.
        InstallCli = "install_cli",
        /// Back to the previous version kept in `~/.craftcrew/old-versions`.
        Rollback = "rollback",
        /// Build the app from its source at a release's tag (`craftcrew build`), in place of
        /// the installed one.
        Build = "build",
    }
}

named_enum! {
    /// Where an app comes from (`apps.<app>.source`).
    #[derive(Default)]
    pub enum AppSource ("source") {
        /// The official package of a release.
        #[default]
        Release = "release",
        /// Built from its git repository at a release's tag (`cargo build --release --locked`).
        Git = "git",
    }
}

named_enum! {
    /// How a prompt is spread over the chosen apps.
    #[derive(Default)]
    pub enum RunMode ("run mode") {
        /// One agent per app, all working at once.
        #[default]
        PerApp = "per_app",
        /// One agent gets the tools of every chosen app.
        Single = "single",
    }
}

named_enum! {
    /// How a session's messages are given to agents (`sessions.mode`).
    #[derive(Default)]
    pub enum SessionMode ("session mode") {
        /// One agent for every app: each message resumes the conversation of the last message to
        /// the same agent.
        #[default]
        Single = "single",
        /// An agent per app: each app has its own conversation (a lane), resumed only by messages
        /// for that app; the session's journal (`crew.md`) is what they share.
        PerApp = "per_app",
    }
}

named_enum! {
    /// Where a task is in its life.
    pub enum TaskState ("task state") {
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
    /// Where a session's work in phases is (`phases.get`, `craftcrew_proto::phases`).
    pub enum ProjectState ("project state") {
        /// The agent is writing the plan (or the user answers its questions).
        Planning = "planning",
        /// The plan waits for the user: approve, improve or decline.
        PlanReview = "plan_review",
        /// A phase is working.
        Running = "running",
        /// A phase ended (or failed) and waits for the user, or the next phase waits to start.
        PhaseReview = "phase_review",
        /// Every phase was approved.
        Done = "done",
        /// The user declined the plan.
        Declined = "declined",
        /// The user closed it (`phases.cancel`).
        Cancelled = "cancelled",
        /// The plan could not be made (an error, or not valid twice).
        Failed = "failed",
    }
}

impl ProjectState {
    /// Still going: the session's plain messages wait until it is over.
    pub const fn is_open(self) -> bool {
        matches!(self, Self::Planning | Self::PlanReview | Self::Running | Self::PhaseReview)
    }
}

named_enum! {
    /// Where one phase of a project is.
    pub enum PhaseState ("phase state") {
        /// Not started yet.
        Pending = "pending",
        Running = "running",
        /// Ended with its report; waits for the user's decision.
        Review = "review",
        /// Approved: its files are locked.
        Approved = "approved",
        /// Declined: its version folders are in `_declined/`.
        Declined = "declined",
        /// Its task failed or was cancelled.
        Failed = "failed",
        /// A phase it depends on changed after it ran.
        Stale = "stale",
    }
}

named_enum! {
    /// The user's decision on a plan or a phase (`phases.decide`).
    pub enum PhaseDecision ("decision") {
        /// Accept it: the plan's phases start; a phase is locked.
        Approve = "approve",
        /// Run it again with the user's comment.
        Improve = "improve",
        /// Reject it: a plan ends the project; a phase's folders go to `_declined/`.
        Decline = "decline",
    }
}

named_enum! {
    /// Where a step of a recipe run is.
    pub enum RecipeStepState ("step state") {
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

    /// For people.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Running => "running",
            Self::WaitingApproval => "waiting for approval",
            Self::Done => "done",
            Self::Failed => "failed",
            Self::Skipped => "skipped",
            Self::Cancelled => "cancelled",
        }
    }
}

named_enum! {
    /// What a task does.
    pub enum TaskKind ("task kind") {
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
    pub enum ApprovalDecision ("decision") {
        Approved = "approved",
        Denied = "denied",
        /// Approved, and the same action is approved from now on.
        Always = "always",
        /// Nobody answered within `approval_timeout_s`: refused.
        TimedOut = "timed_out",
    }
}

/// What an agent reports while it works (parsed from `claude` / `codex` output, or from the
/// CraftCrew MCP hub). Times are unix milliseconds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AgentEvent {
    SessionStarted {
        session_id: String,
    },
    Text {
        text: String,
    },
    ToolCall {
        name: String,
        input: serde_json::Value,
    },
    ToolResult {
        name: Option<String>,
        ok: bool,
        summary: String,
    },
    Screenshot {
        app: CraftApp,
        path: String,
    },
    FileWritten {
        path: String,
    },
    /// A picture made from a prompt by an agent CLI's own image tool (the hub's `generate_image`),
    /// on that agent's subscription. A `FileWritten` for the same file follows.
    Generated {
        path: String,
        /// What was asked for, as the agent wrote it.
        prompt: String,
        /// Whose image tool made it.
        generator: AgentKind,
        #[serde(default)]
        width: u32,
        #[serde(default)]
        height: u32,
        /// Which picture of its message this is (from 1), and how many a message may make before
        /// the user is asked (`images.max_per_message`, or the session's).
        #[serde(default)]
        n: u32,
        #[serde(default)]
        max: u32,
        /// How long the generator took.
        #[serde(default)]
        seconds: u32,
    },
    /// Long work that is still running (an export, a render the hub follows): `text` says what
    /// and how far, as a line; `done` of `total` when it can be counted (a percentage: of 100).
    Progress {
        text: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        done: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        total: Option<u64>,
    },
    /// What the CLI reported at the end of a run. `input_tokens` is everything read, cached or
    /// not; `cache_read_tokens` / `cache_write_tokens` are the parts of it read from / written to
    /// the prompt cache; `context_tokens` is the size of the last request (Claude only). The last
    /// three are newer: events stored before them still read.
    Usage {
        input_tokens: Option<u64>,
        output_tokens: Option<u64>,
        turns: Option<u32>,
        #[serde(default)]
        cache_read_tokens: Option<u64>,
        #[serde(default)]
        cache_write_tokens: Option<u64>,
        #[serde(default)]
        context_tokens: Option<u64>,
    },
    LimitReached {
        resets_at_ms: Option<i64>,
        raw: String,
    },
    /// A risky action waits for the user. The subject is one key: `app`, or `tool` for a hub tool
    /// that works without an app.
    ApprovalNeeded {
        request_id: String,
        #[serde(flatten)]
        subject: subject::Subject,
        action: String,
    },
    Error {
        message: String,
    },
    Done {
        ok: bool,
        final_text: Option<String>,
    },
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
        round_trips(AgentKind::ALL, &["claude", "codex", "gemini"]);
        round_trips(PermissionMode::ALL, &["read", "standard", "auto", "dangerous"]);
        round_trips(PermissionSource::ALL, &["explicit", "recipe_step", "app_default", "global"]);
        // The ids are the display names in lowercase (`display_names_match_ids`).
        round_trips(CraftApp::ALL, CraftApp::NAMES);
        round_trips(RunMode::ALL, &["per_app", "single"]);
        round_trips(TaskState::ALL, &["queued", "running", "waiting_approval", "done", "failed", "limited", "cancelled"]);
        round_trips(TaskKind::ALL, &["agent", "app_command", "transfer", "recipe_step"]);
        round_trips(ApprovalDecision::ALL, &["approved", "denied", "always", "timed_out"]);
    }

    #[test]
    fn progress_events() {
        let e = AgentEvent::Progress { text: "FilmCraft: file.exportMedia 42% (job 3, 35 s)".into(), done: Some(42), total: Some(100) };
        let json = serde_json::to_string(&e).unwrap();
        assert_eq!(json, r#"{"type":"progress","text":"FilmCraft: file.exportMedia 42% (job 3, 35 s)","done":42,"total":100}"#);
        assert_eq!(serde_json::from_str::<AgentEvent>(&json).unwrap(), e);
        // Without a count: only the text.
        let e: AgentEvent = serde_json::from_str(r#"{"type":"progress","text":"SoundCraft: file.bounce_mix (95 s)"}"#).unwrap();
        assert_eq!(e, AgentEvent::Progress { text: "SoundCraft: file.bounce_mix (95 s)".into(), done: None, total: None });
        assert_eq!(serde_json::to_string(&e).unwrap(), r#"{"type":"progress","text":"SoundCraft: file.bounce_mix (95 s)"}"#);
        assert_eq!(text::progress_line("FilmCraft: file.exportMedia 42% (job 3, 35 s)"), "… FilmCraft: file.exportMedia 42% (job 3, 35 s)");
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
    fn every_app_has_a_group() {
        let grouped: usize = AppGroup::ALL.iter().map(|g| g.apps().count()).sum();
        assert_eq!(grouped, CraftApp::ALL.len());
        assert_eq!(CraftApp::SoundCraft.group(), AppGroup::VideoAudio);
        assert_eq!(AppGroup::ThreeD.label(), "3D & CAD");
        assert_eq!("video-audio".parse::<AppGroup>().ok(), Some(AppGroup::VideoAudio));
    }

    #[test]
    fn permission_mode_labels() {
        assert_eq!(PermissionMode::Dangerous.label(), "Dangerously skip permissions");
        assert_eq!(
            PermissionMode::ALL.iter().map(|m| m.label()).collect::<Vec<_>>(),
            ["Read only", "Standard", "Auto", "Dangerously skip permissions"]
        );
        assert_eq!(PermissionMode::ALL.iter().filter(|m| m.is_dangerous()).count(), 1);
        assert!(PermissionMode::ALL.iter().all(|m| !m.description().is_empty()));
    }

    #[test]
    fn terminal_states() {
        let terminal: Vec<TaskState> = TaskState::ALL.iter().copied().filter(|s| s.is_terminal()).collect();
        assert_eq!(terminal, [TaskState::Done, TaskState::Failed, TaskState::Limited, TaskState::Cancelled]);
    }

    #[test]
    fn unknown_name_lists_allowed_values() {
        let e = "sometimes".parse::<PermissionMode>().unwrap_err();
        assert_eq!(e.to_string(), "unknown value \"sometimes\" for permission mode; allowed values: read, standard, auto, dangerous");
        let e = serde_json::from_str::<CraftApp>("\"VectorCraft\"").unwrap_err();
        assert!(e.to_string().contains("allowed values: vectorcraft, photocraft"), "{e}");
    }

    #[test]
    fn defaults() {
        assert_eq!(PermissionMode::default(), PermissionMode::Standard);
        assert_eq!(RunMode::default(), RunMode::PerApp);
    }

    #[test]
    fn usage_stored_before_the_cache_fields_still_reads() {
        let old: AgentEvent = serde_json::from_str(r#"{"type":"usage","input_tokens":31419,"output_tokens":184,"turns":1}"#).unwrap();
        assert_eq!(
            old,
            AgentEvent::Usage {
                input_tokens: Some(31_419),
                output_tokens: Some(184),
                turns: Some(1),
                cache_read_tokens: None,
                cache_write_tokens: None,
                context_tokens: None,
            }
        );
        let new = AgentEvent::Usage {
            input_tokens: Some(25_633),
            output_tokens: Some(56),
            turns: Some(1),
            cache_read_tokens: Some(10_469),
            cache_write_tokens: Some(15_162),
            context_tokens: Some(25_633),
        };
        assert_eq!(serde_json::from_str::<AgentEvent>(&serde_json::to_string(&new).unwrap()).unwrap(), new);
    }
}
