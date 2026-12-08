//! The CraftCrew MCP hub: the only MCP server agents see (`craftcrew mcp --task <id>` → daemon).
//!
//! For one task it offers tools limited to the task's apps, puts every call through the
//! permission policy ([`crate::policy`]), makes sure the app runs with its control channel, and
//! turns every call into events of the task (`ToolCall`, `ToolResult`, `Screenshot`). The
//! daemon does the I/O through [`HubBackend`]; nothing is cached between calls.
//!
//! | tool | what it does |
//! |---|---|
//! | `apps_list` | the task's apps: installed, running, channel, version, permission mode |
//! | `app_commands` | the app's commands (`engine.commands`), classified; call it before working |
//! | `app_execute` | `engine.execute {command, params}` |
//! | `app_call` | any control-channel method |
//! | `app_inspect` | `ui.inspect` |
//! | `app_screenshot` | PNG of the window into `<task>/screenshots/NN-<app>.png`, also as image content |
//! | `app_ui` | `ui.click`, `ui.key`, `ui.menu.invoke` |
//! | `workspace_info` | the task's folders and modes |
//! | `render_html` | an HTML or SVG file of the task into a PNG of a given size in the assets folder, with the Chromium browser on this computer and the network closed ([`crate::render`]) |
//! | `transfer` | the active document of one app into another, without AI ([`crate::transfer`]) |
//! | `narrate` | speak a text with the task's narrator into `<name>.wav` (and `.srt`, `.words.json`) in the assets folder (a session's `assets/`) |
//! | `narration_voices` | the narrator's voices, optionally of one language (at most 60) |
//! | `captions_merge` | the `.srt` files of several clips as one, each moved to its clip's start and numbered again ([`crate::captions`]) |
//! | `transcribe` | the speech of a video or sound file as an `.srt`, a `.words.json` and a `.txt` in the assets folder ([`crate::transcript`]) |
//! | `fetch_file` | download a reference, template, mock-up, stock photo, sound or font from the web into the assets folder's `references/` ([`crate::fetch`]) |
//! | `image_info` | what image files are (pixel size, format, color mode, bits, ppi, ICC profile, alpha, bytes), read from their headers ([`crate::image_info`]); in every mode |
//! | `media_tools` | the media tools (the tool pack's: probe, look, cut, captions, sound, exports…), or one tool's arguments and examples ([`crate::media`]) |
//! | `media_run` | run one media tool on files, without an app: checked, decided by the policy, its outputs recorded |
//!
//! An app that does not run is started with its channel. One that runs without it (opened from
//! the Dock) is not restarted behind the user's back: the agent is told, and an approval request
//! to restart it is made. A call the policy wants approved is refused with the reason and an
//! approval request is made (the approval flow itself comes later).

use std::path::{Path, PathBuf};

use craftcrew_mcp::ToolResult;
use craftcrew_proto::ipc::{AppCommands, AppState, AppStatus, ChannelState, Said};
use craftcrew_proto::{AgentEvent, ApprovalDecision, CommandKind, CraftApp, Narrator, PermissionMode, TtsProvider, TtsVoice};
use serde_json::{Value, json};

use crate::fetch::{FetchArgs, Fetched};
use crate::policy::{AppCall, Classification, Decision, Policy};
use crate::render::{RenderArgs, Rendered};

/// What the daemon does for the hub.
pub trait HubBackend {
    /// The permission mode for `app` in this task.
    fn mode(&self, app: CraftApp) -> PermissionMode;
    fn app_status(&mut self, app: CraftApp) -> Result<AppStatus, String>;
    /// Start `app` with its control channel.
    fn start_app(&mut self, app: CraftApp) -> Result<(), String>;
    /// A request on `app`'s control channel; `read` allows one automatic retry.
    fn call(&mut self, app: CraftApp, method: &str, params: Value, read: bool) -> Result<Value, String>;
    /// The app's commands (stored for its version, or read from it).
    fn commands(&mut self, app: CraftApp, filter: Option<&str>) -> Result<AppCommands, String>;
    /// A PNG of `app`'s window written to `out` (an empty file made for it):
    /// `{path, width, height, bytes}`.
    fn screenshot(&mut self, app: CraftApp, out: &Path) -> Result<Value, String>;
    /// Ask the user to approve an action and wait for the answer (or `approval_timeout_s`):
    /// returns the request's number and the decision. The task waits (`WaitingApproval`)
    /// meanwhile; an earlier "always for this task" for the same action in the same app answers
    /// at once.
    fn ask_approval(&mut self, ask: &ApprovalAsk) -> Result<(i64, ApprovalDecision), String>;
    /// Quit `app` (it asks about unsaved changes) and start it again with its channel: after the
    /// user approved it.
    fn restart_app(&mut self, app: CraftApp) -> Result<(), String>;
    /// Record an event of the task (stored and pushed to subscribers).
    fn event(&mut self, event: AgentEvent);
    /// The tools of `app`'s official MCP server (`<app>-cli mcp`), or why there are none.
    fn official_tools(&mut self, app: CraftApp) -> Official;
    /// A call to one of them (already allowed by the policy).
    fn official_call(&mut self, app: CraftApp, tool: &str, arguments: &Value) -> Result<ToolResult, String>;
    /// The task works in headless sessions of the official CLIs, not in the apps' windows: no app
    /// is started or restarted for it, and `call`, `screenshot` and the official tools go to its
    /// sessions.
    fn headless(&self) -> bool {
        false
    }
    /// `app` is used headless in this task: the whole task is, or the app is one agents use only
    /// through its CLI ([`CraftApp::works_headless`]). Its window is never started for it.
    fn headless_app(&self, app: CraftApp) -> bool {
        self.headless() || app.works_headless()
    }
    /// Speak `req` with the task's narrator into `<out_dir>/<name>.wav` (and `.srt`), never over
    /// a file, and write it to the audit. An error is already what the agent should tell the user.
    fn narrate(&mut self, req: &NarrateArgs, out_dir: &Path) -> Result<Said, String>;
    /// The voices of `provider` (default: the task's narrator, then the settings), of `language`.
    fn narration_voices(&mut self, provider: Option<TtsProvider>, language: Option<&str>) -> Result<Vec<TtsVoice>, String>;
    /// Write the speech of `req.source` as `<out_dir>/<name>.srt`, `.words.json` and `.txt`, never
    /// over a file, and write it to the audit ([`crate::transcript`]). An error is already what
    /// the agent should be told (a missing program or speech model, with how to install it).
    fn transcribe(&mut self, req: &crate::transcript::TranscribeArgs, out_dir: &Path) -> Result<craftcrew_proto::transcript::Transcribed, String> {
        let _ = (req, out_dir);
        Err("Speech to text is not available here.".into())
    }
    /// Download `req.url` into `out_dir` (made if missing) as `<name>.<ext>`, never over a file,
    /// and note its source in `SOURCES.md` there ([`crate::fetch`]). An error is already what the
    /// agent should be told.
    fn fetch_file(&mut self, req: &FetchArgs, out_dir: &Path) -> Result<Fetched, String> {
        let _ = (req, out_dir);
        Err("Fetching files is not available here.".into())
    }
    /// Render the page `req.page` into `<out_dir>/<name>.png` (the folder made if missing) of
    /// `req.width` × `req.height` pixels, never over a file, with nothing loaded from the network
    /// ([`crate::render`]). An error is already what the agent should be told.
    fn render_html(&mut self, req: &RenderArgs, out_dir: &Path) -> Result<Rendered, String> {
        let _ = (req, out_dir);
        Err("Rendering pages is not available here.".into())
    }

    /// The folders of the task's material (the user's own files and folders, outside the
    /// workspace): `image_info` reads there too.
    fn material_folders(&self) -> Vec<PathBuf> {
        Vec::new()
    }

    /// The permission mode of a task without apps (its own, or the settings' default): what the
    /// tools that need no app are decided by.
    fn task_mode(&self) -> PermissionMode {
        PermissionMode::default()
    }
    /// The tools of the media engine (its server's `tools/list`), started for the task on first
    /// use as `server` says. An error is already what the agent should be told (a missing
    /// dependency).
    fn media_tools(&mut self, server: &crate::media::Server<'_>) -> Result<Vec<Value>, String> {
        let _ = server;
        Err("The media tools are not available here.".into())
    }
    /// Examples of the media tool `tool`, where the tool pack has them.
    fn media_examples(&mut self, tool: &str) -> Option<Value> {
        let _ = tool;
        None
    }
    /// One call of a media tool (already allowed by the policy, its paths checked).
    fn media_call(&mut self, server: &crate::media::Server<'_>, tool: &str, arguments: &Value) -> Result<ToolResult, String> {
        let _ = (server, tool, arguments);
        Err("The media tools are not available here.".into())
    }
    /// Write an audit record of the task.
    fn audit(&mut self, action: &str, details: &Value) {
        let _ = (action, details);
    }
}

/// The arguments of `narrate`, checked.
#[derive(Debug, Clone, PartialEq)]
pub struct NarrateArgs {
    pub text: String,
    /// A file name without extension (letters, digits, `-`, `_`).
    pub name: String,
    /// An Edge `ShortName`, an ElevenLabs `voice_id`, or a voice's exact name.
    pub voice: Option<String>,
    pub language: Option<String>,
    pub provider: Option<TtsProvider>,
    /// Edge's speaking rate (`+10%`).
    pub rate: Option<String>,
    /// ElevenLabs' speed (0.7–1.2).
    pub speed: Option<f64>,
}

/// Most characters of one `narrate`, when the task does not say (`narration.max_chars`).
pub const NARRATION_MAX_CHARS: usize = 5000;
/// The largest picture `render_html` also returns as image content, in bytes.
const RENDER_INLINE_MAX: u64 = 3 * 1024 * 1024;

/// Most voices one `narration_voices` answer lists.
pub const VOICES_MAX: usize = 60;

/// One approval to ask for.
#[derive(Debug, Clone, PartialEq)]
pub struct ApprovalAsk {
    pub app: CraftApp,
    /// The kind of action: the command id or method (`file.close`, `app.quit`, `apps.restart`).
    /// "Always for this task" covers the same kind in the same app.
    pub action: String,
    pub params: Value,
    /// What the agent wants, for the user: "close the document without saving (`file.close`)".
    pub question: String,
}

/// The official MCP server of an app (`<app>-cli mcp`), as the hub sees it.
#[derive(Debug, Clone, PartialEq)]
pub enum Official {
    /// Its tool definitions, as the server gives them.
    Tools(Vec<Value>),
    /// No `<app>-cli` is installed.
    NoCli,
    /// The CLI is not from the app's release: it is not used.
    VersionMismatch { app_version: String, cli_version: String },
    /// It could not be used now (the app has no channel, the server failed, …).
    Unavailable(String),
}

impl Official {
    /// For `apps_list`, in English (the model reads it).
    pub fn describe(&self, app: CraftApp) -> String {
        match self {
            Self::Tools(tools) => format!("{} tools as {app}__<tool>", tools.len()),
            Self::NoCli => format!("{app}-cli is not installed (`craftcrew install-cli {app}` installs it)"),
            Self::VersionMismatch { app_version, cli_version } => format!(
                "not used: {app}-cli {cli_version} is not from the release of {} {app_version} (`craftcrew install-cli {app}` installs the matching one)",
                app.display_name()
            ),
            Self::Unavailable(why) => format!("not available now: {why}"),
        }
    }
}

/// Official tools that run a command of the app by id: decided as that command.
const COMMAND_TOOLS: &[&str] = &["command_run", "run_command", "invoke_menu", "command", "exec"];
/// Official tools that run several commands: decided step by step.
const BATCH_TOOLS: &[&str] = &["command_batch", "batch"];
/// Official tools that call any channel method: decided as that method.
const CHANNEL_TOOLS: &[&str] = &["ui_control"];

/// The task the hub serves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HubTask {
    pub id: String,
    pub apps: Vec<CraftApp>,
    /// `~/CraftCrew/tasks/<id>/`.
    pub workdir: PathBuf,
    /// `~/CraftCrew`.
    pub workspace: PathBuf,
    /// Where files moved between apps go: `~/CraftCrew/exchange`, or a session's `exchange/`
    /// (`craftcrew_core::runner::exchange_dir`).
    pub exchange: PathBuf,
    /// Where the results go: the task folder, or in a session the version folder of the
    /// message's app (`<app>/v<K>/`; with several apps the session folder, and each app's in
    /// `results_by_app`) ([`crate::layout`]).
    pub results: PathBuf,
    /// In a session, each app's version folder for this message's results (`<app>/v<K>/`);
    /// empty for a plain task.
    pub results_by_app: Vec<(CraftApp, PathBuf)>,
    /// Where the pieces made in the apps go (and `narrate`'s voice-overs): the task folder, or a
    /// session's `assets/`.
    pub assets: PathBuf,
    /// The session's narrator; `None`: the settings' (`[narration]`).
    pub narrator: Option<Narrator>,
}

pub const INSTRUCTIONS: &str = "CraftCrew connects you to the user's ArtCraft apps through their control channels \
(or, for an app that works without its window, its headless command line). Only the apps of this task are available (see apps_list). \
Before working in an app, call app_commands to learn what its installed version can do (ids; then with a filter for \
parameters); then run commands with \
app_execute, look with app_inspect and app_screenshot, and use app_ui only when no command does the job. Always \
give file paths: files go in the task's folders (see workspace_info: results, assets, exchange). Risky actions (quitting, \
closing without saving, overwriting files outside ~/CraftCrew, deleting files, plug-ins) may need the user's approval \
or be refused, depending on the permission mode; a refusal says why. When an app's official MCP server is installed, its \
richer tools are offered too, named <app>__<tool> (e.g. vectorcraft__doc_inspect); they go through the same permissions. \
For a voice-over, narrate speaks your text with the session's narrator into a WAV (and an .srt, and a .words.json of the \
words' timings) in the assets folder; put it under the video yourself (captions_merge makes the .srt files of several clips one). Narrate only when the user asked for a voice-over or narration: never add one on your own. \
Unless the user chose them, pick the language (the one the voice-over is in) and the voice that fits the video best \
(narration_voices with that language) yourself, and pass both on every clip. \
When a real reference would make the result much better (a template, a mock-up, a stock photo, a texture, a sound effect, \
a font), find it on the web and save it with fetch_file into the references folder, then open and edit it in the apps; \
prefer free-to-use sources and pass the page and the license. \
To check an image file (exact pixel size, color mode, bits, ppi, ICC profile, alpha, bytes), call image_info with the files \
or their folder: it reads the headers itself, in every permission mode, so no shell tool is needed for that. \
For work on media files themselves (inspecting a file, looking at a video's frames, cutting, joining, captions, sound and \
loudness, delivery exports), use the media tools, which need no app: media_tools lists them and gives one tool's arguments, \
media_run runs one.";

/// The tool definitions for `apps` (descriptions in English, for the model). A task without apps
/// (a session's coordinator, which only plans) gets none that work in an app; the media tools
/// need none and stay.
pub fn tool_definitions(apps: &[CraftApp]) -> Vec<Value> {
    let all = all_tool_definitions(apps);
    if !apps.is_empty() {
        return all;
    }
    all.into_iter()
        .filter(|t| {
            matches!(
                t["name"].as_str(),
                Some("apps_list" | "workspace_info" | crate::transcript::TOOL | crate::media::TOOLS_TOOL | crate::media::RUN_TOOL)
            )
        })
        .collect()
}

fn all_tool_definitions(apps: &[CraftApp]) -> Vec<Value> {
    let names: Vec<&str> = apps.iter().map(|a| a.as_str()).collect();
    let app = json!({"type": "string", "enum": names, "description": "One of this task's apps."});
    let object =
        |props: Value, required: &[&str]| json!({"type": "object", "properties": props, "required": required, "additionalProperties": false});
    vec![
        json!({"name": "apps_list", "description": "The apps of this task: installed version, whether it runs with CraftCrew's control channel, and the permission mode.",
               "inputSchema": object(json!({}), &[]), "annotations": {"readOnlyHint": true}}),
        json!({"name": "app_commands", "description": "The commands the app's installed version offers (engine.commands), classified as read, modify or risky. Without a filter: every command id, by kind. With a filter: the matching commands with their labels and parameters. Call it before working in an app (ids and parameters differ between apps and versions), then again with a filter for the commands you need.",
               "inputSchema": object(json!({"app": app, "filter": {"type": "string", "description": "One or more words (space or comma separated): commands whose id or label contains any of them, e.g. \"export save\"."}}), &["app"]),
               "annotations": {"readOnlyHint": true}}),
        json!({"name": "app_execute", "description": "Run one command of the app (engine.execute), e.g. {\"command\": \"file.new\", \"params\": {}}. Always pass file paths in params; a command without one may open a dialog.",
               "inputSchema": object(json!({"app": app, "command": {"type": "string"}, "params": {"type": "object"}}), &["app", "command"])}),
        json!({"name": "app_call", "description": "Call any method of the app's control channel (e.g. document.inspect, ui.render). Prefer app_execute for commands.",
               "inputSchema": object(json!({"app": app, "method": {"type": "string"}, "params": {"type": "object"}}), &["app", "method"])}),
        json!({"name": "app_inspect", "description": "The app's UI state (ui.inspect): windows, documents, panels, selection.",
               "inputSchema": object(json!({"app": app}), &["app"]), "annotations": {"readOnlyHint": true}}),
        json!({"name": "app_screenshot", "description": "A PNG of the app's window, saved in the task's screenshots folder and returned as an image.",
               "inputSchema": object(json!({"app": app}), &["app"]), "annotations": {"readOnlyHint": true}}),
        json!({"name": "app_ui", "description": "Real input in the app: click at window coordinates (action click, x, y, count), press a key (action key, key, modifiers) or invoke a menu command as a click on it (action menu, command). Use only when no command does the job.",
               "inputSchema": object(json!({"app": app, "action": {"type": "string", "enum": ["click", "key", "menu"]},
                   "x": {"type": "number"}, "y": {"type": "number"}, "count": {"type": "integer"},
                   "key": {"type": "string"}, "modifiers": {"type": "array", "items": {"type": "string"}},
                   "command": {"type": "string"}}), &["app", "action"])}),
        json!({"name": "workspace_info", "description": "This task's folders (task folder, where its results go (in a session: one folder per app, results_by_app) and the pieces made in the apps, screenshots, the exchange folder shared between apps) and the permission mode per app.",
               "inputSchema": object(json!({}), &[]), "annotations": {"readOnlyHint": true}}),
        json!({"name": "render_html", "description": "Render an HTML or SVG file of this task into a PNG of exactly width × height pixels, with the Chromium browser on this computer, saved in the assets folder (see workspace_info), never over another file. For a picture made from code: a poster, a chart, a card, a typographic layout. The page must stand alone: its images, fonts, styles and scripts are files in the task's folders (relative paths) or inline; nothing is loaded from the network, and a page that names a network address is refused. Size the layout with CSS for the given size (width and height are the viewport, one CSS pixel per pixel), not with window.innerHeight read at load. Returns the PNG's path and size, and the picture itself: look at it before you call it done.",
               "inputSchema": object(json!({
                   "path": {"type": "string", "description": "The .html or .svg file, absolute or relative to the task folder; inside the task's folders."},
                   "width": {"type": "integer", "minimum": crate::render::MIN_SIDE, "maximum": crate::render::MAX_SIDE, "description": "The picture's width in pixels."},
                   "height": {"type": "integer", "minimum": crate::render::MIN_SIDE, "maximum": crate::render::MAX_SIDE, "description": "The picture's height in pixels."},
                   "name": {"type": "string", "description": "The picture's file name without extension (letters, digits, - and _); default: the page's name. A taken name gets -2, -3, …"}}), &["path", "width", "height"]),
               "annotations": {"readOnlyHint": false}}),
        json!({"name": "narrate", "description": "Speak a narration (voice-over) with the session's narrator and save it as a WAV in the assets folder (see workspace_info), with an .srt of its timing; only when the user asked for a voice-over or narration. Returns the files, the duration and the voice. Put the WAV under the video yourself (FilmCraft: file.import, then timeline.place with audioTrack; EffectCraft: file.import with addToComp).",
               "inputSchema": object(json!({
                   "text": {"type": "string", "description": "What to say, as it should be spoken."},
                   "name": {"type": "string", "description": "The file name without extension (letters, digits, - and _); default narration. A taken name gets -2, -3, …"},
                   "voice": {"type": "string", "description": "The voice that fits the video, from narration_voices: an Edge ShortName (en-US-AriaNeural), an ElevenLabs voice_id, or a voice's exact name. Leave it out only when the user chose the session's voice."},
                   "language": {"type": "string", "description": "The language the text is in: a locale such as sr-RS or en-US for Edge, an ISO 639-1 code such as sr or en for ElevenLabs. ElevenLabs takes a model that speaks it when the settings' one does not."},
                   "provider": {"type": "string", "enum": ["edge", "elevenlabs"], "description": "Who speaks, instead of the session's narrator."},
                   "rate": {"type": "string", "description": "Edge only: speaking rate, e.g. +10% or -15%."},
                   "speed": {"type": "number", "minimum": 0.7, "maximum": 1.2, "description": "ElevenLabs only: speed, 0.7 to 1.2."}}), &["text"]),
               "annotations": {"readOnlyHint": false}}),
        json!({"name": "narration_voices", "description": "The voices of the session's narrator (or of provider), optionally for one language: id, name, language, gender, description. Use it to pick the voice that fits the video. ElevenLabs: every voice speaks every language of a multilingual model; those whose language lists it come first and sound most native.",
               "inputSchema": object(json!({
                   "language": {"type": "string", "description": "Only voices of this language, e.g. bs-BA or bs."},
                   "provider": {"type": "string", "enum": ["edge", "elevenlabs"]}}), &[]),
               "annotations": {"readOnlyHint": true}}),
        json!({"name": "captions_merge", "description": "Merge the subtitle files of several clips into one .srt for the whole cut: each clip's subtitles are moved to where the clip starts in the cut (at_s), put in order of time and numbered again from 1. Saved in the assets folder as <name>.srt, never over another file; the clips' own files stay as they are. A subtitle that would still show when the next clip's first one starts ends there. Returns the file, how many subtitles it holds and when the last one ends.",
               "inputSchema": object(json!({
                   "clips": {"type": "array", "minItems": 1, "description": "One entry for each clip of the cut, in any order.",
                       "items": {"type": "object", "properties": {
                           "srt": {"type": "string", "description": "The clip's .srt file (narrate returns it): absolute, or relative to the assets folder. It must be in this task's folders."},
                           "at_s": {"type": "number", "minimum": 0, "description": "Where the clip starts in the cut, in seconds (0 for the first)."}},
                           "required": ["srt", "at_s"]}},
                   "name": {"type": "string", "description": "The file name without extension (letters, digits, - and _); default captions. A taken name gets -2, -3, …"}}), &["clips"]),
               "annotations": {"readOnlyHint": false}}),
        json!({"name": crate::transcript::TOOL, "description": "Turn the speech of a video or sound file into text with the speech model on this computer (whisper.cpp; nothing is sent anywhere): writes <name>.srt (subtitles), <name>.words.json (when each word is heard, in milliseconds: the same form narrate writes) and <name>.txt (plain text) into the assets folder (see workspace_info), never over another file. Returns the three files, the language and the length. Use it to find what is said where before cutting, for captions, for removing pauses and for picking short clips; it needs no app. In FilmCraft, run transcript.set with {\"item\": <the clip's project item id>, \"transcript\": \"<the .words.json>\"}: the hub sends the words in FilmCraft's ticks, and transcript.removePauses, transcript.removeFillers and transcript.createCaptions then work on them. A long recording takes a while (about a minute for ten); the program or the model missing is an error that says how the user installs it.",
               "inputSchema": object(json!({
                   "path": {"type": "string", "description": "The video or sound file: absolute, or relative to the task folder or the assets folder. It must be in this task's folders or its material."},
                   "language": {"type": "string", "description": "The language spoken, as two letters (en, de, bs). Leave it out when you do not know: the model finds out, and a wrong guess shows in the text."},
                   "name": {"type": "string", "description": "The files' name without extension (letters, digits, - and _); default: the recording's name. A taken name gets -2, -3, …"}}), &["path"]),
               "annotations": {"readOnlyHint": false}}),
        json!({"name": "fetch_file", "description": "Download one file you found on the web (a reference photo, a template, a mock-up, a stock image or video, a texture, a sound effect or music, a font, a PDF) into the references folder (references/ in the assets folder, see workspace_info), never over another file, and note where it came from in SOURCES.md there. Give the file's own address, not the page's (an image's src, a download link). Only images, audio, video, fonts and PDF; at most 200 MB. Prefer free-to-use sources (Unsplash, Pexels, Pixabay, Openverse, Wikimedia Commons, Freesound, Google Fonts) and pass the page and the license. Returns the saved path: open it in the app.",
               "inputSchema": object(json!({
                   "url": {"type": "string", "description": "The file's http(s) address."},
                   "name": {"type": "string", "description": "A file name without extension (letters, digits, - and _); default: from the address. The extension comes from the file itself."},
                   "source": {"type": "string", "description": "The page the file was found on."},
                   "license": {"type": "string", "description": "Its license as the page states it (CC0, Unsplash License, CC BY 4.0, …)."}}), &["url"]),
               "annotations": {"readOnlyHint": false, "openWorldHint": true}}),
        json!({"name": "image_info", "description": "What image files are, read from their headers without opening an app: per file {path, width, height (pixels as stored), format (png, jpeg, webp, tiff, gif, psd, psb, avif, heic), mode (rgb, gray, indexed, cmyk, lab, bitmap, …), bits (per channel), ppi, icc (the embedded color profile's name; null: none), alpha, bytes}; a JPEG also its chroma subsampling, and orientation when a viewer turns the picture. Use it to check your exports and the user's material (exact pixel size, sRGB, 300 ppi, file size) instead of a shell tool. Works in every permission mode, changes nothing. Paths inside ~/CraftCrew or the task's material folders; a relative path is taken from the task folder. A file that is not an image answers with `error`.",
               "inputSchema": object(json!({
                   "paths": {"type": "array", "items": {"type": "string"}, "minItems": 1,
                             "description": "Image files, or folders (every image in them, subfolders included). At most 500 files in one answer."}}), &["paths"]),
               "annotations": {"readOnlyHint": true}}),
        json!({"name": "transfer", "description": "Move the active document of one app into another in one step: export it into ~/CraftCrew/exchange as `<document>-<time>.<format>` (a new file, never over another), then place it into the destination's active document (as: place) or open it there as a new document (as: open). Returns the file and a screenshot of the destination. When an app cannot do a step this way, it says why and does nothing: then do the steps yourself with app_execute.",
               "inputSchema": object(json!({"from_app": app, "to_app": app,
                   "format": {"type": "string", "description": "The export format, as the source app names it (png, jpg, svg, pdf, …)."},
                   "as": {"type": "string", "enum": ["place", "open"]},
                   "name": {"type": "string", "description": "A file name in exchange instead of the generated one; writing over an existing file is risky (needs the user's approval or is refused)."}}),
                   &["from_app", "to_app", "format", "as"])}),
    ]
    .into_iter()
    .chain(crate::media::definitions())
    .collect()
}

/// One tool call, checked.
#[derive(Debug, Clone, PartialEq)]
enum HubCall {
    AppsList,
    WorkspaceInfo,
    /// Render a page of the task into a PNG in the assets folder.
    RenderHtml(RenderArgs),
    Commands {
        app: CraftApp,
        filter: Option<String>,
    },
    /// A request on the app's control channel.
    Channel {
        app: CraftApp,
        method: String,
        params: Value,
    },
    Screenshot {
        app: CraftApp,
    },
    /// A transfer between two of the task's apps.
    Transfer(craftcrew_proto::ipc::TransferRequest),
    /// A tool of the app's official MCP server.
    Official {
        app: CraftApp,
        tool: String,
        arguments: Value,
    },
    /// Speak a text into `out_dir` (the task's assets folder).
    Narrate(NarrateArgs),
    NarrationVoices {
        provider: Option<TtsProvider>,
        language: Option<String>,
    },
    /// Merge the clips' subtitle files into one in the assets folder.
    CaptionsMerge(crate::captions::MergeArgs),
    /// `transcribe`: checked when it runs, where the task's material is known.
    Transcribe {
        path: String,
        language: Option<String>,
        name: Option<String>,
    },
    /// Download a file from the web into the references folder.
    Fetch(FetchArgs),
    /// What image files are, from their headers.
    ImageInfo {
        paths: Vec<String>,
    },
    /// The media tools, or one tool's arguments and examples.
    MediaTools {
        tool: Option<String>,
    },
    /// One media tool, on files (no app).
    MediaRun {
        tool: String,
        arguments: Value,
    },
}

impl HubCall {
    fn app(&self) -> Option<CraftApp> {
        match self {
            // A transfer makes both of its apps ready itself.
            Self::AppsList
            | Self::WorkspaceInfo
            | Self::RenderHtml(_)
            | Self::Transfer(_)
            | Self::Narrate(_)
            | Self::NarrationVoices { .. }
            | Self::CaptionsMerge(_)
            | Self::Transcribe { .. }
            | Self::Fetch(_)
            | Self::ImageInfo { .. } => None,
            Self::MediaTools { .. } | Self::MediaRun { .. } => None,
            Self::Commands { app, .. } | Self::Channel { app, .. } | Self::Screenshot { app } | Self::Official { app, .. } => Some(*app),
        }
    }
}

pub struct Hub {
    task: HubTask,
    policy: Policy,
    /// Most characters of one `narrate` (`narration.max_chars`).
    max_narration_chars: usize,
}

impl Hub {
    pub fn new(task: HubTask) -> Self {
        let policy = Policy::new(task.workspace.clone());
        Self { task, policy, max_narration_chars: NARRATION_MAX_CHARS }
    }

    /// `narration.max_chars` instead of [`NARRATION_MAX_CHARS`].
    pub fn with_max_narration_chars(mut self, max: usize) -> Self {
        self.max_narration_chars = max;
        self
    }

    pub fn task(&self) -> &HubTask {
        &self.task
    }

    pub(crate) fn policy(&self) -> &Policy {
        &self.policy
    }

    /// CraftCrew's tools, then each app's official ones as `<app>__<tool>`.
    pub fn tools(&self, backend: &mut dyn HubBackend) -> Vec<Value> {
        let mut tools = tool_definitions(&self.task.apps);
        for app in &self.task.apps {
            match backend.official_tools(*app) {
                Official::Tools(list) => tools.extend(list.iter().filter_map(|t| official_definition(*app, t))),
                other => log::info!("hub: {}: official MCP: {}", app.display_name(), other.describe(*app)),
            }
        }
        tools
    }

    /// Run tool `name`: checked, decided, done and recorded.
    pub fn call(&self, backend: &mut dyn HubBackend, name: &str, args: &Value) -> ToolResult {
        backend.event(AgentEvent::ToolCall { name: name.to_owned(), input: args.clone() });
        let mut screenshot = None;
        let result = self.run(backend, name, args, &mut screenshot);
        let (ok, summary) = match &result {
            Ok(r) => (!r.is_error, summary(r)),
            Err(e) => (false, e.clone()),
        };
        backend.event(AgentEvent::ToolResult { name: Some(name.to_owned()), ok, summary: crate::hub::short(&summary) });
        if let Some((app, path)) = screenshot {
            backend.event(AgentEvent::Screenshot { app, path });
        }
        result.unwrap_or_else(ToolResult::error)
    }

    fn run(&self, backend: &mut dyn HubBackend, name: &str, args: &Value, shot: &mut Option<(CraftApp, String)>) -> Result<ToolResult, String> {
        let call = self.parse(name, args)?;
        if backend.headless() {
            if matches!(call, HubCall::Transfer(_)) {
                return Err("This task works in headless sessions, without the apps' windows: `transfer` moves documents between windows. Export and open files in the task folder instead.".into());
            }
        } else if let HubCall::Transfer(t) = &call
            && let Some(app) = [t.from, Some(t.to)].into_iter().flatten().find(|a| backend.headless_app(*a))
        {
            return Err(format!(
                "{name} works without its window, in its {app}-cli: `transfer` moves documents between windows. Export the file into the task folder and open it with {name}'s tools (or the other way round).",
                name = app.display_name()
            ));
        } else if let Some(app) = call.app() {
            if backend.headless_app(app) {
                let status = backend.app_status(app)?;
                if !status.installed {
                    return Err(format!("{} is not installed on this computer.", app.display_name()));
                }
            } else if matches!(call, HubCall::Commands { .. }) {
                // What a version can do is stored once it was read: answering it starts nothing,
                // so a question about an app ("can it export ProRes?") does not open the app.
                // Only an app whose list was never read is started, to read it.
                if backend.commands(app, None).is_err() {
                    self.ready(backend, app)?;
                }
            } else {
                self.ready(backend, app)?;
            }
        }
        match call {
            HubCall::AppsList => {
                let apps: Vec<Value> = self
                    .task
                    .apps
                    .iter()
                    .map(|app| match backend.app_status(*app) {
                        Ok(s) if backend.headless_app(*app) => json!({"app": app, "installed": s.installed, "version": s.version,
                            "headless": true, "window": "not used: work through its commands and official tools; files stay in the task folder",
                            "mode": backend.mode(*app), "official_mcp": backend.official_tools(*app).describe(*app)}),
                        Ok(s) => json!({"app": app, "installed": s.installed, "version": s.version, "running": s.running,
                            "channel": s.state == AppState::RunningWithChannel, "mode": backend.mode(*app),
                            "official_mcp": backend.official_tools(*app).describe(*app)}),
                        Err(e) => json!({"app": app, "error": e}),
                    })
                    .collect();
                Ok(json_text(&json!({"apps": apps})))
            }
            HubCall::WorkspaceInfo => {
                let modes: serde_json::Map<String, Value> = self.task.apps.iter().map(|a| (a.as_str().to_owned(), json!(backend.mode(*a)))).collect();
                Ok(json_text(&json!({
                    "task_id": self.task.id,
                    "task_folder": self.task.workdir,
                    "results": self.task.results,
                    "results_by_app": self.results_by_app(),
                    "assets": self.task.assets,
                    "screenshots": self.task.workdir.join("screenshots"),
                    "exchange": self.task.exchange,
                    "workspace": self.task.workspace,
                    "modes": modes,
                })))
            }
            HubCall::RenderHtml(args) => {
                // The strictest mode of the task's apps, as the agent itself gets.
                let mode = self.task.apps.iter().map(|a| backend.mode(*a)).min().unwrap_or_default();
                if mode == PermissionMode::Read {
                    return Err("render_html writes a file; this task is read only (permission mode \"Read only\"). Tell the user.".into());
                }
                let made = backend.render_html(&args, &self.task.assets)?;
                backend.event(AgentEvent::FileWritten { path: made.path.display().to_string() });
                let mut answer = json!({"path": made.path, "width": made.width, "height": made.height, "bytes": made.bytes, "page": args.page});
                if (made.width, made.height) != (args.width, args.height) {
                    answer["note"] = json!(format!("The browser made {} × {} instead of {} × {}.", made.width, made.height, args.width, args.height));
                }
                let mut result = json_text(&answer);
                // The picture itself, so the agent sees what it made (a large one is opened from the path).
                if made.bytes <= RENDER_INLINE_MAX
                    && let Ok(png) = std::fs::read(&made.path)
                {
                    result.content.push(json!({"type": "image", "data": base64(&png), "mimeType": "image/png"}));
                }
                Ok(result)
            }
            HubCall::Commands { app, filter } => {
                self.allowed(backend, app, "engine.commands", &json!({}), Some(&read()))?;
                let list = backend.commands(app, None)?;
                Ok(compact_text(&commands_answer(app, &list, filter.as_deref())))
            }
            HubCall::Channel { app, method, params } => {
                let class = AppCall::new(&method, &params).command().and_then(|(id, _)| self.classification(backend, app, id));
                let read_only = self.allowed(backend, app, &method, &params, class.as_ref())?;
                // FilmCraft's `transcript.set` may name a `.words.json` instead of carrying the words.
                let params = self.with_words(backend, app, &method, params)?;
                let reply = backend.call(app, &method, params, read_only)?;
                Ok(json_text(&reply))
            }
            HubCall::Official { app, tool, arguments } => {
                let Official::Tools(tools) = backend.official_tools(app) else {
                    return Err(format!("{app}__{tool}: {}", backend.official_tools(app).describe(app)));
                };
                let definition = tools.iter().find(|t| t.get("name").and_then(Value::as_str) == Some(tool.as_str()));
                let Some(definition) = definition else {
                    return Err(format!("{}'s official MCP server has no tool `{tool}`", app.display_name()));
                };
                // Decided as what it does on the channel, where that is known.
                let (method, params, class) = if COMMAND_TOOLS.contains(&tool.as_str()) {
                    let id =
                        ["id", "command", "command_id"].iter().find_map(|k| arguments.get(*k).and_then(Value::as_str)).unwrap_or_default().to_owned();
                    let params = json!({"command": id, "params": arguments.get("params").cloned().unwrap_or_else(|| json!({}))});
                    let class = self.classification(backend, app, &id);
                    ("engine.execute".to_owned(), params, class)
                } else if BATCH_TOOLS.contains(&tool.as_str()) {
                    ("command.batch".to_owned(), arguments.clone(), Some(Classification { kind: CommandKind::Modify, risk: None, note: None }))
                } else if CHANNEL_TOOLS.contains(&tool.as_str())
                    && let Some(method) = arguments.get("method").and_then(Value::as_str)
                {
                    (method.to_owned(), arguments.get("params").cloned().unwrap_or_else(|| json!({})), None)
                } else {
                    (tool.clone(), arguments.clone(), Some(craftcrew_craft::capabilities::classify_tool(definition).into()))
                };
                self.allowed(backend, app, &method, &params, class.as_ref())?;
                backend.official_call(app, &tool, &arguments)
            }
            HubCall::Transfer(t) => {
                let done = crate::transfer::run(self, backend, &t).map_err(|e| e.to_string())?;
                let mut result = json_text(&json!({
                    "file": done.file, "document": done.document, "screenshot": done.screenshot, "summary": done.summary_text(&t),
                }));
                if let Some(png) = done.screenshot.as_ref().and_then(|p| std::fs::read(p).ok()) {
                    result.content.push(json!({"type": "image", "data": base64(&png), "mimeType": "image/png"}));
                }
                Ok(result)
            }
            HubCall::MediaTools { tool } => {
                let (mode, folders) = self.media_scope(backend);
                let tools = backend.media_tools(&folders.server(mode != PermissionMode::Dangerous))?;
                match tool {
                    None => Ok(compact_text(&crate::media::listing(&tools))),
                    Some(name) => {
                        let definition = crate::media::find(&tools, &name)?;
                        let examples = backend.media_examples(&name);
                        Ok(compact_text(&crate::media::detail(definition, examples.as_ref())))
                    }
                }
            }
            HubCall::MediaRun { tool, arguments } => {
                let (mode, folders) = self.media_scope(backend);
                let fenced = mode != PermissionMode::Dangerous;
                let tools = backend.media_tools(&folders.server(fenced))?;
                let definition = crate::media::find(&tools, &tool)?;
                let role = crate::media::Role::of(definition);
                // Every path is resolved and checked here, before the server hears of the call.
                let checked = crate::media::check(definition, &arguments, &folders, fenced)?;
                match self.policy.media(mode, &tool, &checked.effect) {
                    Decision::Allow => {}
                    Decision::Deny { reason } => return Err(format!("Not allowed in mode \"{}\": {reason}", mode.label())),
                    // The approvals of a tool without an app come with their own unit; until
                    // then a risky media call is refused, and says how to do it without the risk.
                    Decision::NeedsApproval { reason, .. } => {
                        return Err(format!(
                            "This needs the user's approval ({reason}), and the media tools cannot ask for one yet. It was NOT done. Write a new file in {} instead, or tell the user what you need.",
                            folders.results.display()
                        ));
                    }
                }
                if role == crate::media::Role::Looks {
                    std::fs::create_dir_all(&folders.screenshots).map_err(|e| format!("{}: {e}", folders.screenshots.display()))?;
                }
                let since = std::time::SystemTime::now();
                let mut result = backend.media_call(&folders.server(fenced), &tool, &checked.arguments)?;
                let files = if role == crate::media::Role::Reads {
                    Vec::new()
                } else {
                    crate::media::written(&result, &checked.outputs, &checked.inputs, since)
                };
                for file in &files {
                    backend.event(AgentEvent::FileWritten { path: file.display().to_string() });
                }
                // Follow-up (apps-core, wave 1): the server's progress becomes
                // `AgentEvent::Progress` of the task once that event is in the tree; the daemon
                // has it already (`official::report_progress`).
                if role != crate::media::Role::Reads || !fenced {
                    backend.audit(
                        "media_run",
                        &json!({"tool": tool, "mode": mode, "fenced": fenced, "role": role.label(), "ok": !result.is_error, "files": files}),
                    );
                }
                if role == crate::media::Role::Looks {
                    result.content.extend(crate::media::look_images(&files));
                }
                Ok(result)
            }
            HubCall::Narrate(args) => {
                // The strictest mode of the task's apps, as the agent itself gets.
                let mode = self.task.apps.iter().map(|a| backend.mode(*a)).min().unwrap_or_default();
                if mode == PermissionMode::Read {
                    return Err("Narration writes a file; this task is read only (permission mode \"Read only\"). Tell the user.".into());
                }
                let said = backend.narrate(&args, &self.task.assets)?;
                for file in std::iter::once(&said.audio).chain(said.srt.as_ref()).chain(said.words.as_ref()) {
                    backend.event(AgentEvent::FileWritten { path: file.display().to_string() });
                }
                let mut answer = json!({
                    "audio": said.audio, "srt": said.srt, "words": said.words, "duration_s": (said.duration_ms as f64 / 100.0).round() / 10.0,
                    "provider": said.provider, "voice": said.voice, "language": said.language, "chars": said.chars,
                });
                if let Some(note) = &said.note {
                    answer["note"] = json!(note);
                }
                Ok(json_text(&answer))
            }
            HubCall::Fetch(args) => {
                // The strictest mode of the task's apps, as the agent itself gets.
                let mode = self.task.apps.iter().map(|a| backend.mode(*a)).min().unwrap_or_default();
                if mode == PermissionMode::Read {
                    return Err(
                        "fetch_file writes a file; this task is read only (permission mode \"Read only\"). Tell the user which file you would use."
                            .into(),
                    );
                }
                let dir = self.task.assets.join(crate::fetch::REFERENCES);
                let got = backend.fetch_file(&args, &dir)?;
                backend.event(AgentEvent::FileWritten { path: got.path.display().to_string() });
                Ok(json_text(&json!({
                    "path": got.path, "kind": got.kind, "bytes": got.bytes, "sources": dir.join(crate::fetch::SOURCES),
                    "note": "Open it in the app that edits it; say in your answer what you took from where.",
                })))
            }
            // Reading only: allowed in every mode, inside the workspace and the task's material.
            HubCall::ImageInfo { paths } => {
                let mut roots = vec![self.task.workspace.clone()];
                roots.extend(backend.material_folders());
                Ok(json_text(&crate::image_info::answer(&paths, &self.task.workdir, &roots)?))
            }
            HubCall::NarrationVoices { provider, language } => {
                let voices = backend.narration_voices(provider, language.as_deref())?;
                let total = voices.len();
                let listed: Vec<Value> = voices
                    .iter()
                    .take(VOICES_MAX)
                    .map(|v| {
                        let language = v.locale.clone().or_else(|| (!v.languages.is_empty()).then(|| v.languages.join(",")));
                        json!({"id": v.id, "name": v.name, "language": language, "gender": v.gender, "description": v.description})
                    })
                    .collect();
                let mut answer = json!({"voices": listed, "total": total});
                if total > VOICES_MAX {
                    answer["note"] = json!(format!("The first {VOICES_MAX} of {total}; pass `language` for the voices of one language."));
                }
                Ok(compact_text(&answer))
            }
            HubCall::CaptionsMerge(args) => {
                // The strictest mode of the task's apps, as the agent itself gets.
                let mode = self.task.apps.iter().map(|a| backend.mode(*a)).min().unwrap_or_default();
                if mode == PermissionMode::Read {
                    return Err("Merging subtitles writes a file; this task is read only (permission mode \"Read only\"). Tell the user.".into());
                }
                // A clip's file may be anywhere in the task's own folders, nowhere else.
                let task = &self.task;
                let mut roots = vec![task.workdir.clone(), task.assets.clone(), task.results.clone(), task.exchange.clone()];
                roots.extend(task.results_by_app.iter().map(|(_, dir)| dir.clone()));
                let merged = crate::captions::merge(&args, &roots, &task.assets)?;
                backend.event(AgentEvent::FileWritten { path: merged.path.display().to_string() });
                let mut answer = json!({
                    "srt": merged.path, "subtitles": merged.cues, "clips": args.clips.len(),
                    "end_s": (merged.end_ms as f64 / 100.0).round() / 10.0,
                });
                if merged.shortened > 0 {
                    answer["shortened"] = json!(merged.shortened);
                    answer["note"] = json!(format!(
                        "{} subtitle(s) were cut short where the next clip's first one starts; if that is not meant, check the clips' at_s.",
                        merged.shortened
                    ));
                }
                Ok(json_text(&answer))
            }
            HubCall::Transcribe { path, language, name } => {
                // It needs no app: decided like the media tools, and it reads what they may read.
                let (mode, folders) = self.media_scope(backend);
                if mode == PermissionMode::Read {
                    return Err("transcribe writes files; this task is read only (permission mode \"Read only\"). Tell the user.".into());
                }
                let task = &self.task;
                let roots = (mode != PermissionMode::Dangerous).then_some(folders.readable.as_slice());
                let args = crate::transcript::args(&path, language.as_deref(), name.as_deref(), &[&task.workdir, &task.assets], roots)?;
                let made = backend.transcribe(&args, &task.assets)?;
                for file in [&made.srt, &made.words, &made.text] {
                    backend.event(AgentEvent::FileWritten { path: file.display().to_string() });
                }
                let mut answer = json!({
                    "srt": made.srt, "words": made.words, "text": made.text, "language": made.language, "word_count": made.word_count,
                    "duration_s": (made.duration_ms as f64 / 100.0).round() / 10.0, "model": made.model, "source": args.source,
                    "note": "Read the text before you rely on it: names, numbers and rare words are where a speech model errs. Correct the files, not your memory of them.",
                });
                if task.apps.contains(&CraftApp::FilmCraft) {
                    answer["filmcraft"] = json!(format!(
                        "After importing the recording: app_execute transcript.set with {{\"item\": <its project item id>, \"transcript\": \"{}\"}}; then transcript.inspect, transcript.removePauses, transcript.removeFillers and transcript.createCaptions work on these words.",
                        made.words.display()
                    ));
                }
                Ok(json_text(&answer))
            }
            HubCall::Screenshot { app } => {
                let dir = self.task.workdir.join("screenshots");
                let out = reserve_numbered(&dir, app)?;
                let params = json!({"path": out});
                if let Err(e) = self.allowed(backend, app, "ui.screenshot", &params, None) {
                    let _ = std::fs::remove_file(&out);
                    return Err(e);
                }
                let shot_result = match backend.screenshot(app, &out) {
                    Ok(v) => v,
                    Err(e) => {
                        let _ = std::fs::remove_file(&out);
                        return Err(e);
                    }
                };
                let path = shot_result.get("path").and_then(Value::as_str).map_or_else(|| out.display().to_string(), str::to_owned);
                let png = std::fs::read(&path).map_err(|e| format!("{path}: {e}"))?;
                *shot = Some((app, path.clone()));
                let mut result = json_text(&shot_result);
                result.content.push(json!({"type": "image", "data": base64(&png), "mimeType": "image/png"}));
                Ok(result)
            }
        }
    }

    /// The call checked: a known tool, its arguments, and an app of this task.
    fn parse(&self, name: &str, args: &Value) -> Result<HubCall, String> {
        let text = |key: &str| args.get(key).and_then(Value::as_str).map(str::to_owned);
        let need = |key: &str| text(key).ok_or_else(|| format!("`{name}` needs `{key}`"));
        let object = |key: &str| match args.get(key) {
            None | Some(Value::Null) => Ok(json!({})),
            Some(v @ Value::Object(_)) => Ok(v.clone()),
            Some(_) => Err(format!("`{key}` must be an object")),
        };
        let app = || -> Result<CraftApp, String> {
            let given = need("app")?;
            let app: CraftApp = given.parse().map_err(|_| format!("unknown app `{given}`"))?;
            if !self.task.apps.contains(&app) {
                let mine: Vec<&str> = self.task.apps.iter().map(|a| a.as_str()).collect();
                return Err(format!("{} is not one of this task's apps ({}); the task can only use those.", app.display_name(), mine.join(", ")));
            }
            Ok(app)
        };
        Ok(match name {
            "apps_list" => HubCall::AppsList,
            "workspace_info" => HubCall::WorkspaceInfo,
            "render_html" => {
                let roots = [self.task.workdir.clone(), self.task.results.clone(), self.task.assets.clone(), self.task.exchange.clone()];
                let page = crate::render::page_path(&need("path")?, &self.task.workdir, &roots)?;
                let whole = |key: &str| args.get(key).and_then(|v| v.as_i64().or_else(|| v.as_f64().filter(|f| f.fract() == 0.0).map(|f| f as i64)));
                let (width, height) = crate::render::size(whole("width"), whole("height"))?;
                let given = text("name");
                let name = crate::render::picture_name(given.as_deref(), &page)?;
                let size = std::fs::metadata(&page).map(|m| m.len()).map_err(|e| format!("{}: {e}", page.display()))?;
                if size > crate::render::MAX_PAGE_BYTES {
                    return Err(format!(
                        "{} is {} MB; a page may be at most {} MB.",
                        page.display(),
                        size / 1_048_576,
                        crate::render::MAX_PAGE_BYTES / 1_048_576
                    ));
                }
                let source = std::fs::read(&page).map_err(|e| format!("{}: {e}", page.display()))?;
                if let Some(address) = crate::render::network_address(&String::from_utf8_lossy(&source)) {
                    return Err(crate::render::refused(&address));
                }
                HubCall::RenderHtml(RenderArgs { page, width, height, name })
            }
            "app_commands" => HubCall::Commands { app: app()?, filter: text("filter") },
            "app_execute" => HubCall::Channel {
                app: app()?,
                method: "engine.execute".into(),
                params: json!({"command": need("command")?, "params": object("params")?}),
            },
            "app_call" => HubCall::Channel { app: app()?, method: need("method")?, params: object("params")? },
            "app_inspect" => HubCall::Channel { app: app()?, method: "ui.inspect".into(), params: json!({}) },
            "app_screenshot" => HubCall::Screenshot { app: app()? },
            "narrate" => HubCall::Narrate(self.narrate_args(args)?),
            "fetch_file" => {
                let url = need("url")?.trim().to_owned();
                crate::fetch::check_url(&url)?;
                let given = text("name");
                let name = crate::fetch::file_name(given.as_deref(), &url)?;
                // One line each: they are written into `SOURCES.md`.
                let opt = |key: &str| text(key).and_then(|s| crate::fetch::clean_field(&s));
                HubCall::Fetch(FetchArgs { url, name, source: opt("source"), license: opt("license") })
            }
            "image_info" => {
                // One path as a string is taken as a list of one.
                let paths: Vec<String> = match args.get("paths") {
                    Some(Value::String(one)) => vec![one.clone()],
                    Some(Value::Array(list)) => list.iter().filter_map(Value::as_str).map(str::to_owned).collect(),
                    _ => Vec::new(),
                };
                let paths: Vec<String> = paths.into_iter().filter(|p| !p.trim().is_empty()).collect();
                if paths.is_empty() {
                    return Err("`image_info` needs `paths`: a list of image files or folders".into());
                }
                if paths.len() > crate::image_info::MAX_FILES {
                    return Err(format!("`image_info` takes at most {} paths; give their folder instead", crate::image_info::MAX_FILES));
                }
                HubCall::ImageInfo { paths }
            }
            "narration_voices" => HubCall::NarrationVoices {
                provider: text("provider").map(|p| parse_provider(&p)).transpose()?,
                language: text("language").filter(|l| !l.trim().is_empty()),
            },
            "captions_merge" => HubCall::CaptionsMerge(crate::captions::merge_args(args)?),
            crate::transcript::TOOL => HubCall::Transcribe { path: need("path")?, language: text("language"), name: text("name") },
            crate::media::TOOLS_TOOL => HubCall::MediaTools { tool: text("tool").map(|t| t.trim().to_owned()).filter(|t| !t.is_empty()) },
            crate::media::RUN_TOOL => HubCall::MediaRun { tool: need("tool")?.trim().to_owned(), arguments: object("arguments")? },
            "transfer" => {
                let mine = |key: &str| -> Result<CraftApp, String> {
                    let given = need(key)?;
                    let app: CraftApp = given.parse().map_err(|_| format!("unknown app `{given}`"))?;
                    if !self.task.apps.contains(&app) {
                        return Err(format!("{} is not one of this task's apps; the task can only use those.", app.display_name()));
                    }
                    Ok(app)
                };
                let as_ = need("as")?.parse::<craftcrew_proto::TransferAs>().map_err(|e| e.to_string())?;
                HubCall::Transfer(craftcrew_proto::ipc::TransferRequest {
                    from: Some(mine("from_app")?),
                    file: None,
                    to: mine("to_app")?,
                    format: need("format")?,
                    as_,
                    name: text("name").filter(|n| !n.trim().is_empty()),
                    with_agent: false,
                    agent: None,
                    permission: None,
                })
            }
            "app_ui" => {
                let app = app()?;
                let (method, params) = match need("action")?.as_str() {
                    "click" => {
                        let coord = |k: &str| args.get(k).and_then(Value::as_f64).ok_or_else(|| format!("`click` needs `{k}`"));
                        let mut p = json!({"x": coord("x")?, "y": coord("y")?});
                        if let Some(count) = args.get("count").and_then(Value::as_u64) {
                            p["count"] = json!(count);
                        }
                        ("ui.click", p)
                    }
                    "key" => {
                        let mut p = json!({"key": need("key")?});
                        if let Some(m) = args.get("modifiers").filter(|m| m.is_array()) {
                            p["modifiers"] = m.clone();
                        }
                        ("ui.key", p)
                    }
                    "menu" => ("ui.menu.invoke", json!({"command": need("command")?})),
                    other => return Err(format!("unknown action `{other}` (click, key, menu)")),
                };
                HubCall::Channel { app, method: method.into(), params }
            }
            other => match other.split_once("__") {
                Some((prefix, tool)) if prefix.parse::<CraftApp>().is_ok() => {
                    let app = prefix.parse::<CraftApp>().map_err(|e| e.to_string())?;
                    if !self.task.apps.contains(&app) {
                        return Err(format!("{} is not one of this task's apps; its tools cannot be used.", app.display_name()));
                    }
                    HubCall::Official { app, tool: tool.to_owned(), arguments: args.clone() }
                }
                _ => return Err(format!("unknown tool `{other}`")),
            },
        })
    }

    /// `narrate`'s arguments, checked before anything is spoken.
    fn narrate_args(&self, args: &Value) -> Result<NarrateArgs, String> {
        let text = |key: &str| args.get(key).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned);
        let spoken = text("text").ok_or("`narrate` needs `text`: what to say")?;
        let chars = spoken.chars().count();
        if chars > self.max_narration_chars {
            return Err(format!(
                "The text has {chars} characters; one narration takes at most {}. Split it into several clips (name them, e.g. part-1, part-2).",
                self.max_narration_chars
            ));
        }
        let name = text("name").unwrap_or_else(|| "narration".to_owned());
        if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
            return Err(format!(
                "`name` \"{name}\" may hold only letters, digits, - and _ (no folders, dots or spaces): the file goes in the assets folder."
            ));
        }
        let rate = text("rate");
        if let Some(rate) = &rate
            && !signed_percent(rate)
        {
            return Err(format!("`rate` \"{rate}\" must look like +10% or -15% (from -50% to +100%)."));
        }
        let speed = match args.get("speed") {
            None | Some(Value::Null) => None,
            Some(v) => match v.as_f64() {
                Some(speed) if (0.7..=1.2).contains(&speed) => Some(speed),
                _ => return Err(format!("`speed` {v} must be a number from 0.7 to 1.2.")),
            },
        };
        Ok(NarrateArgs {
            text: spoken,
            name,
            voice: text("voice"),
            language: text("language"),
            provider: text("provider").map(|p| parse_provider(&p)).transpose()?,
            rate,
            speed,
        })
    }

    /// The app runs with its channel: started if it does not run; refused (with an approval
    /// request to restart it) if it runs without one.
    pub(crate) fn ready(&self, backend: &mut dyn HubBackend, app: CraftApp) -> Result<(), String> {
        let status = backend.app_status(app)?;
        let name = app.display_name();
        match status.state {
            AppState::NotInstalled => Err(format!("{name} is not installed on this computer.")),
            AppState::NotRunning => {
                log::info!("hub: starting {name} with its channel for task {}", self.task.id);
                backend.start_app(app).map_err(|e| format!("{name} could not be started: {e}"))
            }
            AppState::RunningWithoutChannel => {
                let ask = ApprovalAsk {
                    app,
                    action: "apps.restart".into(),
                    params: json!({"app": app}),
                    question: "restart the app with the control channel (it is open without it; it quits normally, so it asks about unsaved changes)"
                        .into(),
                };
                let (id, decision) = backend.ask_approval(&ask)?;
                match decision {
                    ApprovalDecision::Approved | ApprovalDecision::Always => {
                        backend.restart_app(app).map_err(|e| format!("{name} could not be restarted with CraftCrew's control channel: {e}"))
                    }
                    ApprovalDecision::Denied => Err(format!(
                        "{name} is open without CraftCrew's control channel, and the user did not allow restarting it (request #{id}). It cannot be used in this task; tell the user."
                    )),
                    ApprovalDecision::TimedOut => Err(format!(
                        "{name} is open without CraftCrew's control channel; restarting it needs the user's approval, and none came in time (request #{id}). It was not restarted."
                    )),
                }
            }
            AppState::RunningWithChannel => match status.channel {
                ChannelState::TokenMissing => Err(format!("{name} requires a control token that CraftCrew does not have.")),
                ChannelState::TokenRejected => Err(format!("{name} rejected CraftCrew's control token.")),
                ChannelState::Responds | ChannelState::NoAnswer => Ok(()),
            },
        }
    }

    /// `params` of a channel call as it is sent: FilmCraft's `transcript.set` that names a
    /// `.words.json` of this task (what `transcribe` or `narrate` wrote) as its `transcript` gets
    /// the words themselves in its place, in FilmCraft's ticks ([`crate::transcript::film_import`]).
    /// The agent could not write them out: an hour of speech is some nine thousand words.
    fn with_words(&self, backend: &mut dyn HubBackend, app: CraftApp, method: &str, mut params: Value) -> Result<Value, String> {
        let named =
            app == CraftApp::FilmCraft && AppCall::new(method, &params).command().is_some_and(|(id, p)| crate::transcript::names_words_file(id, p));
        if !named {
            return Ok(params);
        }
        let (mode, folders) = self.media_scope(backend);
        let roots = (mode != PermissionMode::Dangerous).then_some(folders.readable.as_slice());
        if let Some(inner) = params.get_mut("params") {
            crate::transcript::film_import(inner, &[&self.task.assets, &self.task.workdir], roots)?;
        }
        Ok(params)
    }

    /// The mode the media tools are decided in and the folders they work in: the strictest mode
    /// of the task's apps, as the agent itself gets (a task without apps: its own); the task's
    /// folders to write in, and with them the material and the workspace to read.
    fn media_scope(&self, backend: &mut dyn HubBackend) -> (PermissionMode, crate::media::Folders) {
        let mode = self.task.apps.iter().map(|a| backend.mode(*a)).min().unwrap_or_else(|| backend.task_mode());
        let task = &self.task;
        let mut writable = vec![task.workdir.clone(), task.results.clone(), task.assets.clone(), task.exchange.clone()];
        writable.extend(task.results_by_app.iter().map(|(_, dir)| dir.clone()));
        writable.dedup();
        let mut readable = writable.clone();
        readable.extend(backend.material_folders());
        readable.push(task.workspace.clone());
        let folders = crate::media::Folders {
            home: task.workdir.clone(),
            writable,
            readable,
            screenshots: task.workdir.join("screenshots"),
            results: task.results.clone(),
        };
        (mode, folders)
    }

    /// In a session, each app's folder for this message's results (`<app>/v<K>`); none for a
    /// plain task.
    fn results_by_app(&self) -> Value {
        Value::Object(self.task.results_by_app.iter().map(|(a, dir)| (a.as_str().to_owned(), json!(dir))).collect())
    }

    /// The stored classification of command `id`, if the app's list has it.
    pub(crate) fn classification(&self, backend: &mut dyn HubBackend, app: CraftApp, id: &str) -> Option<Classification> {
        let list = backend.commands(app, None).ok()?;
        list.commands.iter().find(|c| c.id == id).map(Classification::from)
    }

    /// The policy's decision for `method params` on `app`; `Ok(read_only)` when allowed.
    pub(crate) fn allowed(
        &self,
        backend: &mut dyn HubBackend,
        app: CraftApp,
        method: &str,
        params: &Value,
        class: Option<&Classification>,
    ) -> Result<bool, String> {
        let mode = backend.mode(app);
        let call = AppCall::new(method, params);
        let (key, step_params) = call.command().unwrap_or((method, params));
        // A batch's steps as the app's list classifies them (with the user's reviews).
        let list = if crate::policy::batch_steps(step_params).is_empty() { None } else { backend.commands(app, None).ok() };
        let steps = |id: &str| list.as_ref().and_then(|l| l.commands.iter().find(|c| c.id == id)).map(Classification::from);
        match self.policy.decide_with(mode, app, &call, class, &steps) {
            Decision::Allow => {
                let kind = class.map_or_else(|| craftcrew_craft::capabilities::classify(app, key).kind, |c| c.kind);
                Ok(kind == CommandKind::Read)
            }
            decision => self.settle(backend, app, key, params, decision).map(|()| false),
        }
    }

    /// A decision carried out: allowed, refused with the reason, or asked of the user (and
    /// waited for). `key` is what was decided (a command id or method).
    pub(crate) fn settle(&self, backend: &mut dyn HubBackend, app: CraftApp, key: &str, params: &Value, decision: Decision) -> Result<(), String> {
        let mode = backend.mode(app);
        match decision {
            Decision::Allow => Ok(()),
            Decision::Deny { reason } => Err(format!("Not allowed in mode \"{}\": {reason}", mode.label())),
            Decision::NeedsApproval { reason, risk } => {
                let wish = risk.map_or("do a risky action", craftcrew_proto::Risk::wish);
                // A command waiting for review is asked about as it is: which, and since when.
                let question = if risk == Some(craftcrew_proto::Risk::Unreviewed) { reason.clone() } else { format!("{wish} (`{key}`)") };
                let ask = ApprovalAsk { app, action: key.to_owned(), params: params.clone(), question };
                let (id, decision) = backend.ask_approval(&ask)?;
                match decision {
                    ApprovalDecision::Approved | ApprovalDecision::Always => Ok(()),
                    ApprovalDecision::Denied => {
                        Err(format!("The user did not allow this ({reason}; request #{id}). It was NOT done; do not try it again in another way."))
                    }
                    ApprovalDecision::TimedOut => Err(format!(
                        "This needs the user's approval ({reason}), and no answer came in time (request #{id}). It was NOT done. Continue with other work or tell the user what you need."
                    )),
                }
            }
        }
    }
}

fn parse_provider(text: &str) -> Result<TtsProvider, String> {
    text.trim().to_ascii_lowercase().parse().map_err(|_| format!("unknown `provider` \"{text}\": edge or elevenlabs"))
}

/// `+10%`, `-15%`: a sign, 1 to 3 digits, `%`.
fn signed_percent(rate: &str) -> bool {
    let Some(digits) = rate.strip_suffix('%').and_then(|r| r.strip_prefix(['+', '-'])) else { return false };
    (1..=3).contains(&digits.len()) && digits.bytes().all(|b| b.is_ascii_digit())
}

/// An official tool as the hub offers it: `<app>__<tool>`, its description marked.
fn official_definition(app: CraftApp, tool: &Value) -> Option<Value> {
    let name = tool.get("name").and_then(Value::as_str)?;
    let mut t = tool.clone();
    if let Some(map) = t.as_object_mut() {
        map.remove("craftcrew");
    }
    t["name"] = json!(format!("{app}__{name}"));
    let description = tool.get("description").and_then(Value::as_str).unwrap_or_default();
    t["description"] = json!(format!("[{}, official {app}-cli] {description}", app.display_name()));
    Some(t)
}

fn read() -> Classification {
    Classification { kind: CommandKind::Read, risk: None, note: None }
}

/// Detail (label, parameters) for at most this many commands in one `app_commands` answer.
pub const COMMANDS_DETAIL: usize = 60;

/// What `app_commands` answers. A whole list with every command's parameters is hundreds of
/// thousands of characters (PhotoCraft has ~900 commands), more than a model takes at once: without
/// a filter it is the ids by kind; with one (one or more words, any of them in the id or label)
/// the matching commands with their parameters, or only their ids when there are too many.
pub fn commands_answer(app: CraftApp, list: &AppCommands, filter: Option<&str>) -> Value {
    let words: Vec<String> =
        filter.unwrap_or_default().split(|c: char| c.is_whitespace() || c == ',').filter(|w| !w.is_empty()).map(str::to_lowercase).collect();
    let matching: Vec<&craftcrew_proto::ipc::CommandInfo> = list
        .commands
        .iter()
        .filter(|c| {
            words.is_empty()
                || words.iter().any(|w| c.id.to_lowercase().contains(w) || c.label.as_deref().is_some_and(|l| l.to_lowercase().contains(w)))
        })
        .collect();
    let ids_by_kind = |list: &[&craftcrew_proto::ipc::CommandInfo]| {
        let mut by: std::collections::BTreeMap<&str, Vec<&str>> = std::collections::BTreeMap::new();
        for c in list {
            by.entry(c.kind.as_str()).or_default().push(c.id.as_str());
        }
        json!(by)
    };
    let mut answer = json!({"app": app, "version": list.version, "total": list.total, "matching": matching.len()});
    if words.is_empty() || matching.len() > COMMANDS_DETAIL {
        answer["ids"] = ids_by_kind(&matching);
        answer["note"] = json!(format!(
            "Only ids, by kind (read, modify, risky). Call app_commands again with `filter` (one or more words, e.g. \"export save\") \
             for the labels and parameters of up to {COMMANDS_DETAIL} commands."
        ));
        return answer;
    }
    answer["commands"] = matching
        .iter()
        .map(|c| {
            let mut v = json!({"id": c.id, "kind": c.kind});
            if let Some(label) = &c.label {
                v["label"] = json!(label);
            }
            if let Some(params) = &c.params {
                v["params"] = params.clone();
            }
            if let Some(risk) = c.risk {
                v["risk"] = json!(risk.label());
            }
            v
        })
        .collect();
    answer
}

/// JSON on one line: for long answers, where indentation would only cost the model.
fn compact_text(v: &Value) -> ToolResult {
    ToolResult::text(v.to_string())
}

fn json_text(v: &Value) -> ToolResult {
    ToolResult::text(serde_json::to_string_pretty(v).unwrap_or_else(|_| v.to_string()))
}

fn summary(r: &ToolResult) -> String {
    r.content
        .iter()
        .filter_map(|c| c.get("text").and_then(Value::as_str))
        .collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// At most 300 characters, cut on a character.
pub fn short(text: &str) -> String {
    const MAX: usize = 300;
    if text.chars().count() <= MAX { text.to_owned() } else { format!("{}…", text.chars().take(MAX - 1).collect::<String>()) }
}

/// A new, empty `<dir>/NN-<app>.png` with the next number (`01-vectorcraft.png`, …).
pub(crate) fn reserve_numbered(dir: &Path, app: CraftApp) -> Result<PathBuf, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let taken = std::fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .filter_map(|e| e.ok())
        .filter_map(|e| e.file_name().to_str().and_then(|n| n.split('-').next()).and_then(|n| n.parse::<u32>().ok()))
        .max()
        .unwrap_or(0);
    for n in taken + 1..taken + 1000 {
        let path = dir.join(format!("{n:02}-{app}.png"));
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(_) => return Ok(path),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(format!("{}: {e}", path.display())),
        }
    }
    Err(format!("{}: no free number for a screenshot", dir.display()))
}

/// Standard base64 with padding.
pub fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let sym = |i: u32| ALPHABET.get((i & 63) as usize).map_or('=', |b| char::from(*b));
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = |i: usize| u32::from(chunk.get(i).copied().unwrap_or(0));
        let n = (b(0) << 16) | (b(1) << 8) | b(2);
        out.push(sym(n >> 18));
        out.push(sym(n >> 12));
        out.push(if chunk.len() > 1 { sym(n >> 6) } else { '=' });
        out.push(if chunk.len() > 2 { sym(n) } else { '=' });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn command(id: &str, label: &str, kind: &str) -> craftcrew_proto::ipc::CommandInfo {
        serde_json::from_value(json!({"id": id, "label": label, "shortcut": null, "params": "{path, format?}", "enabled": true,
            "kind": kind, "risk": null, "note": null, "basis": "test"}))
        .unwrap()
    }

    #[test]
    fn app_commands_is_short_without_a_filter() {
        let mut commands = vec![
            command("file.new", "New", "modify"),
            command("document.export", "Export…", "modify"),
            command("file.saveAs", "Save As…", "risky"),
            command("doc.inspect", "Inspect", "read"),
        ];
        let list = AppCommands { app: CraftApp::VectorCraft, version: "0.9.0".into(), fetched_at: 0, total: 4, commands: commands.clone() };
        // Without a filter: ids by kind, no parameters.
        let all = commands_answer(CraftApp::VectorCraft, &list, None);
        assert_eq!(all["ids"], json!({"modify": ["file.new", "document.export"], "risky": ["file.saveAs"], "read": ["doc.inspect"]}));
        assert!(all.get("commands").is_none() && all["note"].as_str().unwrap().contains("`filter`"));
        assert_eq!((all["total"].as_u64(), all["matching"].as_u64()), (Some(4), Some(4)));
        // Several words at once, in ids or labels: the matching ones with their parameters.
        let some = commands_answer(CraftApp::VectorCraft, &list, Some("export, save"));
        let ids: Vec<&str> = some["commands"].as_array().unwrap().iter().map(|c| c["id"].as_str().unwrap()).collect();
        assert_eq!(ids, ["document.export", "file.saveAs"]);
        assert_eq!(some["commands"][0]["params"], "{path, format?}");
        assert_eq!(some["commands"][0]["label"], "Export…");
        // Too many matches: ids only again.
        commands.extend((0..COMMANDS_DETAIL).map(|n| command(&format!("filter.f{n}"), "Filter", "modify")));
        let list = AppCommands { total: commands.len(), commands, ..list };
        let many = commands_answer(CraftApp::VectorCraft, &list, Some("filter"));
        assert_eq!(many["matching"].as_u64(), Some(COMMANDS_DETAIL as u64));
        assert!(many.get("commands").is_some(), "{COMMANDS_DETAIL} still with detail");
        let more = commands_answer(CraftApp::VectorCraft, &list, Some("filter new"));
        assert!(more.get("commands").is_none() && more["ids"]["modify"].as_array().unwrap().len() == COMMANDS_DETAIL + 1);
    }

    #[test]
    fn base64_matches_the_standard() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
        let all: Vec<u8> = (0..=255).collect();
        assert_eq!(craftcrew_craft::control::base64_decode(&base64(&all)), Some(all));
    }

    #[test]
    fn screenshots_are_numbered() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("screenshots");
        assert_eq!(reserve_numbered(&dir, CraftApp::VectorCraft).unwrap(), dir.join("01-vectorcraft.png"));
        assert_eq!(reserve_numbered(&dir, CraftApp::PhotoCraft).unwrap(), dir.join("02-photocraft.png"));
        std::fs::write(dir.join("07-x.png"), "").unwrap();
        assert_eq!(reserve_numbered(&dir, CraftApp::VectorCraft).unwrap(), dir.join("08-vectorcraft.png"));
    }

    #[test]
    fn tools_name_only_the_tasks_apps() {
        let tools = tool_definitions(&[CraftApp::VectorCraft, CraftApp::FilmCraft]);
        let names: Vec<&str> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
        assert_eq!(
            names,
            [
                "apps_list",
                "app_commands",
                "app_execute",
                "app_call",
                "app_inspect",
                "app_screenshot",
                "app_ui",
                "workspace_info",
                "render_html",
                "narrate",
                "narration_voices",
                "captions_merge",
                "transcribe",
                "fetch_file",
                "image_info",
                "transfer",
                "media_tools",
                "media_run"
            ]
        );
        assert_eq!(tools[8]["inputSchema"]["required"], json!(["path", "width", "height"]));
        assert_eq!(tools[11]["inputSchema"]["required"], json!(["clips"]));
        assert_eq!(tools[11]["inputSchema"]["properties"]["clips"]["items"]["required"], json!(["srt", "at_s"]));
        assert_eq!(tools[12]["inputSchema"]["required"], json!(["path"]));
        assert_eq!(tools[12]["annotations"]["readOnlyHint"], json!(false));
        assert_eq!(tools[13]["inputSchema"]["required"], json!(["url"]));
        assert_eq!(tools[14]["inputSchema"]["required"], json!(["paths"]));
        assert_eq!(tools[14]["annotations"]["readOnlyHint"], json!(true));
        assert_eq!(tools[15]["inputSchema"]["properties"]["to_app"]["enum"], json!(["vectorcraft", "filmcraft"]));
        assert_eq!(tools[9]["inputSchema"]["required"], json!(["text"]));
        assert_eq!(tools[10]["annotations"]["readOnlyHint"], json!(true));
        assert_eq!(tools[2]["inputSchema"]["properties"]["app"]["enum"], json!(["vectorcraft", "filmcraft"]));
        assert!(tools[1]["description"].as_str().unwrap().contains("Call it before working"));
    }

    #[test]
    fn no_apps_no_app_tools() {
        let names: Vec<String> = tool_definitions(&[]).iter().filter_map(|t| t["name"].as_str().map(str::to_owned)).collect();
        // Speech to text and the media tools need no app.
        assert_eq!(names, ["apps_list", "workspace_info", "transcribe", "media_tools", "media_run"]);
    }

    fn task(apps: &[CraftApp], workdir: &Path) -> HubTask {
        HubTask {
            id: "t".into(),
            apps: apps.to_vec(),
            workdir: workdir.into(),
            workspace: "/w".into(),
            exchange: "/w/exchange".into(),
            results: workdir.into(),
            results_by_app: Vec::new(),
            assets: workdir.into(),
            narrator: None,
        }
    }

    #[test]
    fn calls_are_checked() {
        let hub = Hub::new(task(&[CraftApp::VectorCraft], Path::new("/w/tasks/t")));
        assert!(
            hub.parse("app_execute", &json!({"app": "photocraft", "command": "x"}))
                .unwrap_err()
                .contains("is not one of this task's apps (vectorcraft)")
        );
        assert!(hub.parse("app_execute", &json!({"app": "vectorcraft"})).unwrap_err().contains("needs `command`"));
        assert!(hub.parse("app_execute", &json!({"app": "nope", "command": "x"})).unwrap_err().contains("unknown app"));
        assert!(hub.parse("nope", &json!({})).unwrap_err().contains("unknown tool"));
        assert_eq!(
            hub.parse("app_ui", &json!({"app": "vectorcraft", "action": "menu", "command": "file.new"})).unwrap(),
            HubCall::Channel { app: CraftApp::VectorCraft, method: "ui.menu.invoke".into(), params: json!({"command": "file.new"}) }
        );
        assert_eq!(
            hub.parse("app_ui", &json!({"app": "vectorcraft", "action": "click", "x": 10, "y": 20.5})).unwrap(),
            HubCall::Channel { app: CraftApp::VectorCraft, method: "ui.click".into(), params: json!({"x": 10.0, "y": 20.5}) }
        );
        assert!(hub.parse("app_ui", &json!({"app": "vectorcraft", "action": "drag"})).is_err());
        assert!(hub.parse("app_call", &json!({"app": "vectorcraft", "method": "x", "params": [1]})).is_err());
        assert!(
            hub.parse("transfer", &json!({"from_app": "vectorcraft", "to_app": "photocraft", "format": "png", "as": "place"}))
                .unwrap_err()
                .contains("PhotoCraft is not one of this task's apps")
        );
        assert!(hub.parse("transfer", &json!({"from_app": "vectorcraft", "to_app": "vectorcraft", "format": "png", "as": "x"})).is_err());
        assert!(matches!(
            hub.parse("transfer", &json!({"from_app": "vectorcraft", "to_app": "vectorcraft", "format": "png", "as": "open", "name": " "})).unwrap(),
            HubCall::Transfer(t) if t.name.is_none() && t.as_ == craftcrew_proto::TransferAs::Open
        ));
    }

    /// A backend that only narrates: it records what it was asked and every event.
    struct Narrating {
        mode: PermissionMode,
        asked: Vec<(NarrateArgs, PathBuf)>,
        events: Vec<AgentEvent>,
        voices: Vec<TtsVoice>,
        fail: Option<String>,
    }

    impl Narrating {
        fn new(mode: PermissionMode) -> Self {
            Self { mode, asked: vec![], events: vec![], voices: vec![], fail: None }
        }
    }

    impl HubBackend for Narrating {
        fn mode(&self, _: CraftApp) -> PermissionMode {
            self.mode
        }
        fn app_status(&mut self, _: CraftApp) -> Result<AppStatus, String> {
            Err("no apps here".into())
        }
        fn start_app(&mut self, _: CraftApp) -> Result<(), String> {
            Err("no apps here".into())
        }
        fn call(&mut self, _: CraftApp, _: &str, _: Value, _: bool) -> Result<Value, String> {
            Err("no apps here".into())
        }
        fn commands(&mut self, _: CraftApp, _: Option<&str>) -> Result<AppCommands, String> {
            Err("no apps here".into())
        }
        fn screenshot(&mut self, _: CraftApp, _: &Path) -> Result<Value, String> {
            Err("no apps here".into())
        }
        fn ask_approval(&mut self, _: &ApprovalAsk) -> Result<(i64, ApprovalDecision), String> {
            Err("no approvals here".into())
        }
        fn restart_app(&mut self, _: CraftApp) -> Result<(), String> {
            Err("no apps here".into())
        }
        fn event(&mut self, event: AgentEvent) {
            self.events.push(event);
        }
        fn official_tools(&mut self, _: CraftApp) -> Official {
            Official::NoCli
        }
        fn official_call(&mut self, _: CraftApp, _: &str, _: &Value) -> Result<ToolResult, String> {
            Err("no official tools here".into())
        }
        fn narrate(&mut self, req: &NarrateArgs, out_dir: &Path) -> Result<Said, String> {
            self.asked.push((req.clone(), out_dir.to_owned()));
            if let Some(e) = &self.fail {
                return Err(e.clone());
            }
            Ok(Said {
                audio: out_dir.join(format!("{}.wav", req.name)),
                srt: Some(out_dir.join(format!("{}.srt", req.name))),
                words: Some(out_dir.join(format!("{}.words.json", req.name))),
                duration_ms: 3456,
                provider: TtsProvider::Edge,
                voice: "en-US-AriaNeural".into(),
                language: Some("en-US".into()),
                chars: req.text.chars().count(),
                note: None,
            })
        }
        fn narration_voices(&mut self, _: Option<TtsProvider>, language: Option<&str>) -> Result<Vec<TtsVoice>, String> {
            Ok(self.voices.iter().filter(|v| language.is_none_or(|l| v.locale.as_deref().is_some_and(|x| x.starts_with(l)))).cloned().collect())
        }
    }

    /// A backend where VectorCraft is used headless: it records what was asked of it.
    struct HeadlessVector {
        started: Vec<CraftApp>,
        calls: Vec<(CraftApp, String)>,
    }

    impl HubBackend for HeadlessVector {
        fn mode(&self, _: CraftApp) -> PermissionMode {
            PermissionMode::Standard
        }
        fn app_status(&mut self, app: CraftApp) -> Result<AppStatus, String> {
            Ok(AppStatus {
                app,
                state: AppState::NotRunning,
                installed: true,
                path: Some("/Applications/X.app".into()),
                version: Some("1.0.0".into()),
                running: false,
                pid: None,
                control_port: None,
                channel: craftcrew_proto::ipc::ChannelState::NoAnswer,
                cli_version: Some("1.0.0".into()),
                problem: None,
                started_by_craftcrew: false,
                source: craftcrew_proto::AppSource::Release,
                commit: None,
            })
        }
        fn start_app(&mut self, app: CraftApp) -> Result<(), String> {
            self.started.push(app);
            Ok(())
        }
        fn call(&mut self, app: CraftApp, method: &str, _: Value, _: bool) -> Result<Value, String> {
            self.calls.push((app, method.to_owned()));
            Ok(json!({"documents": []}))
        }
        fn commands(&mut self, _: CraftApp, _: Option<&str>) -> Result<AppCommands, String> {
            Err("no list here".into())
        }
        fn screenshot(&mut self, _: CraftApp, _: &Path) -> Result<Value, String> {
            Err("no window".into())
        }
        fn ask_approval(&mut self, _: &ApprovalAsk) -> Result<(i64, ApprovalDecision), String> {
            Err("no approvals here".into())
        }
        fn restart_app(&mut self, _: CraftApp) -> Result<(), String> {
            Err("no restarts here".into())
        }
        fn event(&mut self, _: AgentEvent) {}
        fn official_tools(&mut self, _: CraftApp) -> Official {
            Official::Tools(vec![])
        }
        fn official_call(&mut self, _: CraftApp, _: &str, _: &Value) -> Result<ToolResult, String> {
            Err("no official tools here".into())
        }
        fn headless_app(&self, app: CraftApp) -> bool {
            app == CraftApp::VectorCraft
        }
        fn narrate(&mut self, _: &NarrateArgs, _: &Path) -> Result<Said, String> {
            Err("no narrator".into())
        }
        fn narration_voices(&mut self, _: Option<TtsProvider>, _: Option<&str>) -> Result<Vec<TtsVoice>, String> {
            Ok(vec![])
        }
    }

    #[test]
    fn an_app_used_headless_is_never_started() {
        let hub = Hub::new(task(&[CraftApp::VectorCraft, CraftApp::PhotoCraft], Path::new("/w/tasks/t")));
        let mut backend = HeadlessVector { started: vec![], calls: vec![] };
        let r = hub.call(&mut backend, "app_inspect", &json!({"app": "vectorcraft"}));
        assert!(!r.is_error, "{}", text_of(&r));
        assert_eq!(backend.calls, [(CraftApp::VectorCraft, "ui.inspect".to_owned())]);
        assert!(backend.started.is_empty(), "its window is not started");
        // The other app is made ready as always.
        hub.call(&mut backend, "app_inspect", &json!({"app": "photocraft"}));
        assert_eq!(backend.started, [CraftApp::PhotoCraft]);

        let list: Value = serde_json::from_str(&text_of(&hub.call(&mut backend, "apps_list", &json!({})))).unwrap();
        assert_eq!(list["apps"][0]["headless"], true);
        assert!(list["apps"][0].get("running").is_none(), "{list}");
        assert!(list["apps"][1].get("headless").is_none(), "{list}");

        let r = hub.call(&mut backend, "transfer", &json!({"from_app": "photocraft", "to_app": "vectorcraft", "format": "png", "as": "open"}));
        assert!(r.is_error && text_of(&r).contains("VectorCraft works without its window"), "{}", text_of(&r));
    }

    fn text_of(r: &ToolResult) -> String {
        r.content.iter().filter_map(|c| c.get("text").and_then(Value::as_str)).collect()
    }

    #[test]
    fn narrate_writes_into_the_task_folder_and_reports_it() {
        let hub = Hub::new(task(&[CraftApp::FilmCraft], Path::new("/w/tasks/t")));
        let mut backend = Narrating::new(PermissionMode::Standard);
        let r = hub.call(&mut backend, "narrate", &json!({"text": "  Welcome to the show.  ", "name": "intro", "voice": "Aria", "speed": 1.1}));
        assert!(!r.is_error, "{}", text_of(&r));
        let answer: Value = serde_json::from_str(&text_of(&r)).unwrap();
        assert_eq!(answer["audio"], "/w/tasks/t/intro.wav");
        assert_eq!(answer["srt"], "/w/tasks/t/intro.srt");
        assert_eq!(answer["words"], "/w/tasks/t/intro.words.json");
        assert_eq!(answer["duration_s"], 3.5);
        assert_eq!(
            (answer["provider"].as_str(), answer["voice"].as_str(), answer["chars"].as_u64()),
            (Some("edge"), Some("en-US-AriaNeural"), Some(20))
        );
        assert!(answer.get("note").is_none());
        let (args, dir) = &backend.asked[0];
        assert_eq!(dir, Path::new("/w/tasks/t"));
        assert_eq!(
            args,
            &NarrateArgs {
                text: "Welcome to the show.".into(),
                name: "intro".into(),
                voice: Some("Aria".into()),
                language: None,
                provider: None,
                rate: None,
                speed: Some(1.1),
            }
        );
        let written: Vec<&str> = backend
            .events
            .iter()
            .filter_map(|e| match e {
                AgentEvent::FileWritten { path } => Some(path.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(written, ["/w/tasks/t/intro.wav", "/w/tasks/t/intro.srt", "/w/tasks/t/intro.words.json"]);
        // Without a name: narration.
        hub.call(&mut backend, "narrate", &json!({"text": "Hi"}));
        assert_eq!(backend.asked[1].0.name, "narration");
    }

    #[test]
    fn narrate_writes_into_a_sessions_assets() {
        let mut t = task(&[CraftApp::FilmCraft], Path::new("/w/sessions/s1"));
        t.results = "/w/sessions/s1/filmcraft/v2".into();
        t.results_by_app = vec![(CraftApp::FilmCraft, "/w/sessions/s1/filmcraft/v2".into())];
        t.assets = "/w/sessions/s1/assets".into();
        let hub = Hub::new(t);
        let mut backend = Narrating::new(PermissionMode::Standard);
        let r = hub.call(&mut backend, "narrate", &json!({"text": "Welcome.", "name": "intro", "voice": "Aria"}));
        assert!(!r.is_error, "{}", text_of(&r));
        assert_eq!(backend.asked[0].1, Path::new("/w/sessions/s1/assets"));
        let info: Value = serde_json::from_str(&text_of(&hub.call(&mut backend, "workspace_info", &json!({})))).unwrap();
        assert_eq!((info["results"].as_str(), info["assets"].as_str()), (Some("/w/sessions/s1/filmcraft/v2"), Some("/w/sessions/s1/assets")));
        assert_eq!(info["results_by_app"], json!({"filmcraft": "/w/sessions/s1/filmcraft/v2"}));
    }

    #[test]
    fn image_info_reads_in_every_mode_inside_the_tasks_folders_and_starts_no_app() {
        struct Reading {
            mode: PermissionMode,
            material: Vec<PathBuf>,
            touched: Vec<&'static str>,
        }
        impl HubBackend for Reading {
            fn mode(&self, _: CraftApp) -> PermissionMode {
                self.mode
            }
            fn app_status(&mut self, _: CraftApp) -> Result<AppStatus, String> {
                self.touched.push("app_status");
                Err("no app".into())
            }
            fn start_app(&mut self, _: CraftApp) -> Result<(), String> {
                self.touched.push("start_app");
                Err("no app".into())
            }
            fn call(&mut self, _: CraftApp, _: &str, _: Value, _: bool) -> Result<Value, String> {
                self.touched.push("call");
                Err("no app".into())
            }
            fn commands(&mut self, _: CraftApp, _: Option<&str>) -> Result<AppCommands, String> {
                Err("no app".into())
            }
            fn screenshot(&mut self, _: CraftApp, _: &Path) -> Result<Value, String> {
                Err("no app".into())
            }
            fn ask_approval(&mut self, _: &ApprovalAsk) -> Result<(i64, ApprovalDecision), String> {
                self.touched.push("ask_approval");
                Err("no".into())
            }
            fn restart_app(&mut self, _: CraftApp) -> Result<(), String> {
                Err("no".into())
            }
            fn event(&mut self, _: AgentEvent) {}
            fn official_tools(&mut self, _: CraftApp) -> Official {
                Official::NoCli
            }
            fn official_call(&mut self, _: CraftApp, _: &str, _: &Value) -> Result<ToolResult, String> {
                Err("no".into())
            }
            fn narrate(&mut self, _: &NarrateArgs, _: &Path) -> Result<Said, String> {
                Err("no".into())
            }
            fn narration_voices(&mut self, _: Option<TtsProvider>, _: Option<&str>) -> Result<Vec<TtsVoice>, String> {
                Ok(Vec::new())
            }
            fn material_folders(&self) -> Vec<PathBuf> {
                self.material.clone()
            }
        }

        let dir = tempfile::tempdir().unwrap();
        let (workspace, material, private) = (dir.path().join("CraftCrew"), dir.path().join("Shoot"), dir.path().join("Private"));
        let workdir = workspace.join("sessions/s1");
        for folder in [&workdir.join("photocraft/v1"), &material, &private] {
            std::fs::create_dir_all(folder).unwrap();
        }
        // The smallest GIF header: 3 × 2 pixels, no color table.
        let gif = b"GIF89a\x03\0\x02\0\0\0\0;";
        for file in [workdir.join("photocraft/v1/hero.gif"), material.join("raw.gif"), private.join("secret.gif")] {
            std::fs::write(file, gif).unwrap();
        }
        let mut t = task(&[CraftApp::PhotoCraft], &workdir);
        t.workspace = workspace.clone();
        let hub = Hub::new(t);

        // Read only: the tool changes nothing, so it answers; no app is asked or started for it.
        let mut backend = Reading { mode: PermissionMode::Read, material: vec![material.clone()], touched: Vec::new() };
        let r = hub.call(&mut backend, "image_info", &json!({"paths": ["photocraft/v1", material.join("raw.gif")]}));
        assert!(!r.is_error, "{}", text_of(&r));
        let got: Value = serde_json::from_str(&text_of(&r)).unwrap();
        assert_eq!(got["count"], 2);
        assert_eq!(
            got["files"][0],
            json!({"path": workdir.join("photocraft/v1/hero.gif"), "width": 3, "height": 2, "format": "gif", "mode": "indexed", "bits": 8,
                   "ppi": null, "icc": null, "alpha": false, "bytes": 14})
        );
        assert_eq!(got["files"][1]["path"], json!(material.join("raw.gif")));
        assert!(backend.touched.is_empty(), "{:?}", backend.touched);

        // Outside the workspace and the material: refused, in every mode.
        for mode in [PermissionMode::Read, PermissionMode::Standard, PermissionMode::Dangerous] {
            backend.mode = mode;
            let r = hub.call(&mut backend, "image_info", &json!({"paths": [private.join("secret.gif")]}));
            assert!(r.is_error && text_of(&r).contains("outside this task's folders"), "{mode:?}: {}", text_of(&r));
            let r = hub.call(&mut backend, "image_info", &json!({"paths": ["../../../Private"]}));
            assert!(r.is_error && text_of(&r).contains("outside this task's folders"), "{mode:?}: {}", text_of(&r));
        }
        // A folder that is not the task's material is outside too.
        backend.material.clear();
        assert!(hub.call(&mut backend, "image_info", &json!({"paths": [material.join("raw.gif")]})).is_error);

        // One path as a string is taken; none is an error that says what to pass.
        let r = hub.call(&mut backend, "image_info", &json!({"paths": "photocraft/v1/hero.gif"}));
        assert!(!r.is_error, "{}", text_of(&r));
        for nothing in [json!({}), json!({"paths": []}), json!({"paths": [" "]})] {
            let r = hub.call(&mut backend, "image_info", &nothing);
            assert!(r.is_error && text_of(&r).contains("needs `paths`"), "{}", text_of(&r));
        }
        let many: Vec<String> = (0..=crate::image_info::MAX_FILES).map(|i| format!("{i}.png")).collect();
        assert!(text_of(&hub.call(&mut backend, "image_info", &json!({"paths": many}))).contains("at most 500"));
    }

    #[test]
    fn fetch_file_saves_into_the_references_and_is_checked_first() {
        struct Fetching {
            mode: PermissionMode,
            asked: Vec<(FetchArgs, PathBuf)>,
            events: Vec<AgentEvent>,
        }
        impl HubBackend for Fetching {
            fn mode(&self, _: CraftApp) -> PermissionMode {
                self.mode
            }
            fn app_status(&mut self, _: CraftApp) -> Result<AppStatus, String> {
                Err("no app".into())
            }
            fn start_app(&mut self, _: CraftApp) -> Result<(), String> {
                Err("no app".into())
            }
            fn call(&mut self, _: CraftApp, _: &str, _: Value, _: bool) -> Result<Value, String> {
                Err("no app".into())
            }
            fn commands(&mut self, _: CraftApp, _: Option<&str>) -> Result<AppCommands, String> {
                Err("no app".into())
            }
            fn screenshot(&mut self, _: CraftApp, _: &Path) -> Result<Value, String> {
                Err("no app".into())
            }
            fn ask_approval(&mut self, _: &ApprovalAsk) -> Result<(i64, ApprovalDecision), String> {
                Err("no".into())
            }
            fn restart_app(&mut self, _: CraftApp) -> Result<(), String> {
                Err("no".into())
            }
            fn event(&mut self, event: AgentEvent) {
                self.events.push(event);
            }
            fn official_tools(&mut self, _: CraftApp) -> Official {
                Official::NoCli
            }
            fn official_call(&mut self, _: CraftApp, _: &str, _: &Value) -> Result<ToolResult, String> {
                Err("no".into())
            }
            fn narrate(&mut self, _: &NarrateArgs, _: &Path) -> Result<Said, String> {
                Err("no".into())
            }
            fn narration_voices(&mut self, _: Option<TtsProvider>, _: Option<&str>) -> Result<Vec<TtsVoice>, String> {
                Ok(Vec::new())
            }
            fn fetch_file(&mut self, req: &FetchArgs, out_dir: &Path) -> Result<Fetched, String> {
                self.asked.push((req.clone(), out_dir.to_owned()));
                Ok(Fetched { path: out_dir.join(format!("{}.jpg", req.name)), kind: "image", bytes: 42 })
            }
        }
        let mut t = task(&[CraftApp::PhotoCraft], Path::new("/w/sessions/s"));
        t.assets = PathBuf::from("/w/sessions/s/assets");
        let hub = Hub::new(t);
        let mut backend = Fetching { mode: PermissionMode::Standard, asked: Vec::new(), events: Vec::new() };
        let r = hub.call(
            &mut backend,
            "fetch_file",
            &json!({"url": "https://images.example.com/p/sneaker.jpg?w=2000", "source": "https://example.com/p", "license": " CC0 "}),
        );
        assert!(!r.is_error, "{}", text_of(&r));
        let (args, dir) = &backend.asked[0];
        assert_eq!(dir, Path::new("/w/sessions/s/assets/references"));
        assert_eq!(
            args,
            &FetchArgs {
                url: "https://images.example.com/p/sneaker.jpg?w=2000".into(),
                name: "sneaker".into(),
                source: Some("https://example.com/p".into()),
                license: Some("CC0".into())
            }
        );
        assert!(text_of(&r).contains("/w/sessions/s/assets/references/sneaker.jpg"), "{}", text_of(&r));
        assert!(backend.events.iter().any(|e| matches!(e, AgentEvent::FileWritten { path } if path.ends_with("sneaker.jpg"))));
        // Checked before anything is downloaded.
        for (args, why) in [
            (json!({}), "needs `url`"),
            (json!({"url": "http://127.0.0.1:7979/"}), "private network"),
            (json!({"url": "file:///etc/hosts"}), "not an http(s) address"),
            (json!({"url": "https://x.com/a.png", "name": "../a"}), "only letters"),
        ] {
            let r = hub.call(&mut backend, "fetch_file", &args);
            assert!(r.is_error && text_of(&r).contains(why), "{args}: {}", text_of(&r));
        }
        assert_eq!(backend.asked.len(), 1);
        // Read only: refused.
        let mut read = Fetching { mode: PermissionMode::Read, asked: Vec::new(), events: Vec::new() };
        let r = hub.call(&mut read, "fetch_file", &json!({"url": "https://x.com/a.png"}));
        assert!(r.is_error && text_of(&r).contains("read only"), "{}", text_of(&r));
        assert!(read.asked.is_empty());
    }

    #[test]
    fn captions_merge_makes_one_file_of_two_clips_in_the_assets_folder() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("tasks/t");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("intro.srt"), "1\n00:00:00,100 --> 00:00:01,400\nWelcome to the show.\n\n").unwrap();
        std::fs::write(dir.join("outro.srt"), "1\n00:00:00,000 --> 00:00:01,300\nSee you soon.\n\n2\n00:00:01,400 --> 00:00:02,400\nBye.\n\n")
            .unwrap();
        let hub = Hub::new(task(&[CraftApp::FilmCraft], &dir));
        let mut backend = Narrating::new(PermissionMode::Standard);
        let clips = json!([{"srt": dir.join("intro.srt"), "at_s": 0}, {"srt": "outro.srt", "at_s": 8.5}]);
        let r = hub.call(&mut backend, "captions_merge", &json!({"clips": clips, "name": "cut"}));
        assert!(!r.is_error, "{}", text_of(&r));
        let answer: Value = serde_json::from_str(&text_of(&r)).unwrap();
        let out = dir.join("cut.srt");
        assert_eq!(answer, json!({"srt": out, "subtitles": 3, "clips": 2, "end_s": 10.9}));
        assert_eq!(
            std::fs::read_to_string(&out).unwrap(),
            "1\n00:00:00,100 --> 00:00:01,400\nWelcome to the show.\n\n\
             2\n00:00:08,500 --> 00:00:09,800\nSee you soon.\n\n\
             3\n00:00:09,900 --> 00:00:10,900\nBye.\n\n"
        );
        assert!(backend.events.contains(&AgentEvent::FileWritten { path: out.display().to_string() }));
        assert!(backend.asked.is_empty(), "nothing is spoken");

        // A file outside the task's folders is not read, and what is wrong is said.
        let outside = tmp.path().join("other.srt");
        std::fs::write(&outside, "1\n00:00:00,000 --> 00:00:01,000\nNo.\n\n").unwrap();
        let r = hub.call(&mut backend, "captions_merge", &json!({"clips": [{"srt": outside, "at_s": 0}]}));
        assert!(r.is_error && text_of(&r).contains("clip 1:") && text_of(&r).contains("outside this task's folders"), "{}", text_of(&r));
        let r = hub.call(&mut backend, "captions_merge", &json!({"clips": [{"srt": "intro.srt"}]}));
        assert!(r.is_error && text_of(&r).contains("clip 1 needs `at_s`"), "{}", text_of(&r));
        assert!(!dir.join("captions.srt").exists());

        // Read only: nothing is written.
        let mut read = Narrating::new(PermissionMode::Read);
        let r = hub.call(&mut read, "captions_merge", &json!({"clips": [{"srt": "intro.srt", "at_s": 0}]}));
        assert!(r.is_error && text_of(&r).contains("Merging subtitles writes a file; this task is read only"), "{}", text_of(&r));
        assert!(!dir.join("captions.srt").exists());
    }

    /// A backend with FilmCraft running and speech to text that "hears" three words: it records
    /// what was asked of both.
    struct Transcribing {
        mode: PermissionMode,
        material: Vec<PathBuf>,
        asked: Vec<(crate::transcript::TranscribeArgs, PathBuf)>,
        sent: Vec<(String, Value)>,
        events: Vec<AgentEvent>,
        fail: Option<String>,
    }

    impl Transcribing {
        fn new(mode: PermissionMode) -> Self {
            Self { mode, material: vec![], asked: vec![], sent: vec![], events: vec![], fail: None }
        }
    }

    impl HubBackend for Transcribing {
        fn mode(&self, _: CraftApp) -> PermissionMode {
            self.mode
        }
        fn app_status(&mut self, app: CraftApp) -> Result<AppStatus, String> {
            Ok(AppStatus {
                app,
                state: AppState::RunningWithChannel,
                installed: true,
                path: Some("/Applications/FilmCraft.app".into()),
                version: Some("0.20.1".into()),
                running: true,
                pid: Some(1),
                control_port: Some(9876),
                channel: craftcrew_proto::ipc::ChannelState::Responds,
                cli_version: Some("0.20.1".into()),
                problem: None,
                started_by_craftcrew: true,
                source: craftcrew_proto::AppSource::Release,
                commit: None,
            })
        }
        fn start_app(&mut self, _: CraftApp) -> Result<(), String> {
            Ok(())
        }
        fn call(&mut self, _: CraftApp, method: &str, params: Value, _: bool) -> Result<Value, String> {
            self.sent.push((method.to_owned(), params));
            Ok(json!({"item": 7, "words": 2}))
        }
        fn commands(&mut self, _: CraftApp, _: Option<&str>) -> Result<AppCommands, String> {
            Err("no list here".into())
        }
        fn screenshot(&mut self, _: CraftApp, _: &Path) -> Result<Value, String> {
            Err("no window".into())
        }
        fn ask_approval(&mut self, _: &ApprovalAsk) -> Result<(i64, ApprovalDecision), String> {
            Ok((1, ApprovalDecision::Approved))
        }
        fn restart_app(&mut self, _: CraftApp) -> Result<(), String> {
            Err("no restarts here".into())
        }
        fn event(&mut self, event: AgentEvent) {
            self.events.push(event);
        }
        fn official_tools(&mut self, _: CraftApp) -> Official {
            Official::NoCli
        }
        fn official_call(&mut self, _: CraftApp, _: &str, _: &Value) -> Result<ToolResult, String> {
            Err("no official tools here".into())
        }
        fn narrate(&mut self, _: &NarrateArgs, _: &Path) -> Result<Said, String> {
            Err("no narrator".into())
        }
        fn narration_voices(&mut self, _: Option<TtsProvider>, _: Option<&str>) -> Result<Vec<TtsVoice>, String> {
            Ok(vec![])
        }
        fn task_mode(&self) -> PermissionMode {
            self.mode
        }
        fn material_folders(&self) -> Vec<PathBuf> {
            self.material.clone()
        }
        fn transcribe(
            &mut self,
            req: &crate::transcript::TranscribeArgs,
            out_dir: &Path,
        ) -> Result<craftcrew_proto::transcript::Transcribed, String> {
            self.asked.push((req.clone(), out_dir.to_owned()));
            if let Some(e) = &self.fail {
                return Err(e.clone());
            }
            let file = |ending: &str| out_dir.join(format!("{}.{ending}", req.name));
            Ok(craftcrew_proto::transcript::Transcribed {
                srt: file("srt"),
                words: file("words.json"),
                text: file("txt"),
                language: req.language.clone().or(Some("en".into())),
                duration_ms: 61_240,
                word_count: 3,
                model: Some("base".into()),
            })
        }
    }

    /// A task folder with `talk.mp4`, a material folder with `interview.mov` and a file outside both.
    fn transcribe_lab(apps: &[CraftApp]) -> (tempfile::TempDir, PathBuf, Hub) {
        let tmp = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(tmp.path()).unwrap();
        for dir in ["w/tasks/t", "material", "elsewhere"] {
            std::fs::create_dir_all(root.join(dir)).unwrap();
        }
        for file in ["w/tasks/t/talk.mp4", "material/interview.mov", "elsewhere/private.mp4"] {
            std::fs::write(root.join(file), b"x").unwrap();
        }
        let mut task = task(apps, &root.join("w/tasks/t"));
        task.workspace = root.join("w");
        task.exchange = root.join("w/exchange");
        (tmp, root, Hub::new(task))
    }

    #[test]
    fn transcribe_reads_the_tasks_files_and_writes_into_the_assets_folder() {
        let (_tmp, root, hub) = transcribe_lab(&[CraftApp::FilmCraft]);
        let dir = root.join("w/tasks/t");
        let mut backend = Transcribing::new(PermissionMode::Standard);
        backend.material = vec![root.join("material")];

        let r = hub.call(&mut backend, "transcribe", &json!({"path": "talk.mp4", "language": "en-GB"}));
        assert!(!r.is_error, "{}", text_of(&r));
        let (req, out_dir) = backend.asked.remove(0);
        assert_eq!((req.source, req.language.as_deref(), req.name.as_str()), (dir.join("talk.mp4"), Some("en"), "talk"));
        assert_eq!(out_dir, dir, "the assets folder");
        let answer: Value = serde_json::from_str(&text_of(&r)).unwrap();
        assert_eq!(answer["srt"], json!(dir.join("talk.srt")));
        assert_eq!(answer["words"], json!(dir.join("talk.words.json")));
        assert_eq!(answer["text"], json!(dir.join("talk.txt")));
        assert_eq!((answer["language"].as_str(), answer["word_count"].as_u64(), answer["duration_s"].as_f64()), (Some("en"), Some(3), Some(61.2)));
        // A FilmCraft task is told how the words get into the app.
        let how = answer["filmcraft"].as_str().unwrap();
        assert!(how.contains("transcript.set") && how.contains("talk.words.json"), "{how}");
        let written: Vec<&str> =
            backend.events.iter().filter_map(|e| if let AgentEvent::FileWritten { path } = e { Some(path.as_str()) } else { None }).collect();
        assert_eq!(written.len(), 3);
        assert!(written.iter().all(|p| p.starts_with(dir.to_str().unwrap())), "{written:?}");

        // The user's material is read too; a file that is neither the task's nor material is not.
        let material = root.join("material/interview.mov");
        let r = hub.call(&mut backend, "transcribe", &json!({"path": material, "name": "interview-1"}));
        assert!(!r.is_error, "{}", text_of(&r));
        assert_eq!((backend.asked[0].0.name.as_str(), backend.asked[0].0.language.as_deref()), ("interview-1", None));
        let outside = root.join("elsewhere/private.mp4");
        let r = hub.call(&mut backend, "transcribe", &json!({"path": outside}));
        assert!(r.is_error && text_of(&r).contains("outside this task's folders and its material"), "{}", text_of(&r));
        let r = hub.call(&mut backend, "transcribe", &json!({}));
        assert!(r.is_error && text_of(&r).contains("`transcribe` needs `path`"), "{}", text_of(&r));
        assert_eq!(backend.asked.len(), 1, "nothing was listened to for either");

        // What is missing comes to the agent as the backend said it.
        backend.fail = Some("Speech to text is not ready on this computer: the speech model is missing.".into());
        let r = hub.call(&mut backend, "transcribe", &json!({"path": "talk.mp4"}));
        assert!(r.is_error && text_of(&r).contains("the speech model is missing"), "{}", text_of(&r));
    }

    #[test]
    fn transcribe_by_mode_and_without_an_app() {
        // Read only: nothing is listened to.
        let (_tmp, root, hub) = transcribe_lab(&[CraftApp::FilmCraft]);
        let mut read = Transcribing::new(PermissionMode::Read);
        let r = hub.call(&mut read, "transcribe", &json!({"path": "talk.mp4"}));
        assert!(r.is_error && text_of(&r).contains("transcribe writes files; this task is read only"), "{}", text_of(&r));
        assert!(read.asked.is_empty());
        // Dangerous: any file of the computer.
        let mut dangerous = Transcribing::new(PermissionMode::Dangerous);
        let r = hub.call(&mut dangerous, "transcribe", &json!({"path": root.join("elsewhere/private.mp4")}));
        assert!(!r.is_error, "{}", text_of(&r));

        // A task without apps (a coordinator, a talk-only message) has the tool, in its own mode.
        let (_tmp, _, hub) = transcribe_lab(&[]);
        let mut backend = Transcribing::new(PermissionMode::Standard);
        let names: Vec<String> = hub.tools(&mut backend).iter().filter_map(|t| t["name"].as_str().map(str::to_owned)).collect();
        assert!(names.contains(&"transcribe".to_owned()), "{names:?}");
        let r = hub.call(&mut backend, "transcribe", &json!({"path": "talk.mp4"}));
        assert!(!r.is_error, "{}", text_of(&r));
        let answer: Value = serde_json::from_str(&text_of(&r)).unwrap();
        assert!(answer.get("filmcraft").is_none(), "{answer}");
        let mut read = Transcribing::new(PermissionMode::Read);
        assert!(hub.call(&mut read, "transcribe", &json!({"path": "talk.mp4"})).is_error);
    }

    #[test]
    fn filmcraft_gets_the_words_of_a_words_file_in_ticks() {
        let (_tmp, root, hub) = transcribe_lab(&[CraftApp::FilmCraft]);
        let dir = root.join("w/tasks/t");
        let words = json!({"language": "en", "duration_ms": 2000, "words": [{"text": "Hello", "start_ms": 100, "end_ms": 400}, {"text": "world.", "start_ms": 450, "end_ms": 800}]});
        std::fs::write(dir.join("talk.words.json"), words.to_string()).unwrap();
        std::fs::write(root.join("elsewhere/other.words.json"), words.to_string()).unwrap();
        let mut backend = Transcribing::new(PermissionMode::Auto);

        let set = |transcript: Value| json!({"app": "filmcraft", "command": "transcript.set", "params": {"item": 7, "transcript": transcript}});
        let r = hub.call(&mut backend, "app_execute", &set(json!("talk.words.json")));
        assert!(!r.is_error, "{}", text_of(&r));
        let (method, params) = backend.sent.remove(0);
        assert_eq!(method, "engine.execute");
        assert_eq!(
            params,
            json!({"command": "transcript.set", "params": {"item": 7, "transcript": {
                "language": "en",
                "speakers": [{"name": "Speaker 1"}],
                "words": [
                    {"text": "Hello", "start": 25_401_600_000u64, "end": 101_606_400_000u64, "speaker": 0},
                    {"text": "world.", "start": 114_307_200_000u64, "end": 203_212_800_000u64, "speaker": 0},
                ],
            }}})
        );

        // The words themselves go as the agent wrote them; so does every other command.
        let own = json!({"language": "en", "words": [{"text": "Hi", "start": 0, "end": 254_016_000u64}]});
        assert!(!hub.call(&mut backend, "app_execute", &set(own.clone())).is_error);
        assert_eq!(backend.sent.remove(0).1["params"]["transcript"], own);
        let other = json!({"app": "filmcraft", "command": "captions.import", "params": {"path": "talk.words.json", "transcript": "talk.words.json"}});
        assert!(!hub.call(&mut backend, "app_execute", &other).is_error);
        assert_eq!(backend.sent.remove(0).1["params"]["transcript"], "talk.words.json");

        // A words file outside the task's folders is not read, and nothing is sent.
        let r = hub.call(&mut backend, "app_execute", &set(json!(root.join("elsewhere/other.words.json"))));
        assert!(r.is_error && text_of(&r).contains("outside this task's folders"), "{}", text_of(&r));
        let r = hub.call(&mut backend, "app_execute", &set(json!("missing.words.json")));
        assert!(r.is_error && text_of(&r).contains("does not exist"), "{}", text_of(&r));
        assert!(backend.sent.is_empty());
    }

    #[test]
    fn narrate_is_refused_in_read_mode_and_checked_before_speaking() {
        let hub = Hub::new(task(&[CraftApp::FilmCraft], Path::new("/w/tasks/t"))).with_max_narration_chars(10);
        let mut backend = Narrating::new(PermissionMode::Read);
        let r = hub.call(&mut backend, "narrate", &json!({"text": "Hello"}));
        assert!(r.is_error && text_of(&r).contains("Narration writes a file; this task is read only"), "{}", text_of(&r));
        assert!(backend.asked.is_empty());
        backend.voices = vec![TtsVoice { id: "bs-BA-VesnaNeural".into(), locale: Some("bs-BA".into()), ..TtsVoice::default() }];
        assert!(!hub.call(&mut backend, "narration_voices", &json!({})).is_error, "listing voices reads only");

        let mut backend = Narrating::new(PermissionMode::Standard);
        let cases = [
            (json!({}), "needs `text`"),
            (json!({"text": "   "}), "needs `text`"),
            (json!({"text": "Hello there, everyone"}), "at most 10"),
            (json!({"text": "Hi", "name": "../x"}), "only letters, digits"),
            (json!({"text": "Hi", "name": "a b"}), "only letters, digits"),
            (json!({"text": "Hi", "name": "sub/clip"}), "only letters, digits"),
            (json!({"text": "Hi", "provider": "polly"}), "edge or elevenlabs"),
            (json!({"text": "Hi", "speed": 2}), "0.7 to 1.2"),
            (json!({"text": "Hi", "speed": "fast"}), "0.7 to 1.2"),
            (json!({"text": "Hi", "rate": "fast"}), "+10%"),
        ];
        for (args, expected) in cases {
            let e = hub.parse("narrate", &args).unwrap_err();
            assert!(e.contains(expected), "{args}: {e}");
        }
        assert!(backend.asked.is_empty());
        let ok = hub.parse("narrate", &json!({"text": "Hi", "provider": "ElevenLabs", "rate": "-15%", "speed": 0.7})).unwrap();
        assert!(matches!(ok, HubCall::Narrate(a) if a.provider == Some(TtsProvider::ElevenLabs) && a.rate.as_deref() == Some("-15%")));
        // A provider's error reaches the agent as it is: it says what to tell the user.
        backend.fail = Some("ElevenLabs has no key: ask the user to add it in Settings › Narrator, or use provider edge.".into());
        let r = hub.call(&mut backend, "narrate", &json!({"text": "Hi"}));
        assert!(r.is_error && text_of(&r).contains("use provider edge"));
    }

    #[test]
    fn voices_are_listed_at_most_sixty() {
        let hub = Hub::new(task(&[CraftApp::FilmCraft], Path::new("/w/tasks/t")));
        let mut backend = Narrating::new(PermissionMode::Standard);
        backend.voices = (0..70)
            .map(|i| TtsVoice {
                id: format!("en-US-V{i}Neural"),
                name: format!("V{i}"),
                locale: Some(if i == 0 { "bs-BA".into() } else { "en-US".into() }),
                gender: Some("Female".into()),
                ..TtsVoice::default()
            })
            .collect();
        let all: Value = serde_json::from_str(&text_of(&hub.call(&mut backend, "narration_voices", &json!({})))).unwrap();
        assert_eq!(all["voices"].as_array().unwrap().len(), VOICES_MAX);
        assert_eq!(all["total"], 70);
        assert!(all["note"].as_str().unwrap().contains("pass `language`"));
        let bosnian: Value = serde_json::from_str(&text_of(&hub.call(&mut backend, "narration_voices", &json!({"language": "bs"})))).unwrap();
        assert_eq!(bosnian["voices"], json!([{"id": "en-US-V0Neural", "name": "V0", "language": "bs-BA", "gender": "Female", "description": null}]));
        assert!(bosnian.get("note").is_none());
    }

    #[test]
    fn the_coordinator_gets_no_narration() {
        let names: Vec<String> = tool_definitions(&[]).iter().filter_map(|t| t["name"].as_str().map(str::to_owned)).collect();
        assert!(!names.iter().any(|n| n.starts_with("narrat")), "{names:?}");
        let hub = Hub::new(task(&[CraftApp::SoundCraft], Path::new("/w")));
        let mut backend = Narrating::new(PermissionMode::Standard);
        let names: Vec<String> = hub.tools(&mut backend).iter().filter_map(|t| t["name"].as_str().map(str::to_owned)).collect();
        assert!(names.contains(&"narrate".to_owned()) && names.contains(&"narration_voices".to_owned()));
        assert!(INSTRUCTIONS.contains("narrate"));
    }
    /// A media engine with three tools, which writes what a call's `output` names.
    struct Media {
        mode: PermissionMode,
        material: Vec<PathBuf>,
        /// The calls that reached the server, with whether it was fenced.
        calls: Vec<(String, Value, bool)>,
        events: Vec<AgentEvent>,
        audit: Vec<Value>,
        /// Why the engine cannot start (a missing dependency).
        missing: Option<String>,
    }

    impl Media {
        fn new(mode: PermissionMode) -> Self {
            Self { mode, material: Vec::new(), calls: Vec::new(), events: Vec::new(), audit: Vec::new(), missing: None }
        }

        fn written(&self) -> Vec<String> {
            self.events.iter().filter_map(|e| if let AgentEvent::FileWritten { path } = e { Some(path.clone()) } else { None }).collect()
        }
    }

    impl HubBackend for Media {
        fn mode(&self, _: CraftApp) -> PermissionMode {
            self.mode
        }
        fn app_status(&mut self, _: CraftApp) -> Result<AppStatus, String> {
            Err("no apps here".into())
        }
        fn start_app(&mut self, _: CraftApp) -> Result<(), String> {
            Err("no apps here".into())
        }
        fn call(&mut self, _: CraftApp, _: &str, _: Value, _: bool) -> Result<Value, String> {
            Err("no apps here".into())
        }
        fn commands(&mut self, _: CraftApp, _: Option<&str>) -> Result<AppCommands, String> {
            Err("no apps here".into())
        }
        fn screenshot(&mut self, _: CraftApp, _: &Path) -> Result<Value, String> {
            Err("no apps here".into())
        }
        fn ask_approval(&mut self, _: &ApprovalAsk) -> Result<(i64, ApprovalDecision), String> {
            Err("no approvals here".into())
        }
        fn restart_app(&mut self, _: CraftApp) -> Result<(), String> {
            Err("no apps here".into())
        }
        fn event(&mut self, event: AgentEvent) {
            self.events.push(event);
        }
        fn official_tools(&mut self, _: CraftApp) -> Official {
            Official::NoCli
        }
        fn official_call(&mut self, _: CraftApp, _: &str, _: &Value) -> Result<ToolResult, String> {
            Err("no official tools here".into())
        }
        fn narrate(&mut self, _: &NarrateArgs, _: &Path) -> Result<Said, String> {
            Err("no narrator here".into())
        }
        fn narration_voices(&mut self, _: Option<TtsProvider>, _: Option<&str>) -> Result<Vec<TtsVoice>, String> {
            Err("no narrator here".into())
        }
        fn task_mode(&self) -> PermissionMode {
            self.mode
        }
        fn material_folders(&self) -> Vec<PathBuf> {
            self.material.clone()
        }
        fn media_tools(&mut self, _: &crate::media::Server<'_>) -> Result<Vec<Value>, String> {
            if let Some(why) = &self.missing {
                return Err(why.clone());
            }
            let tool = |name: &str, read_only: bool| {
                json!({"name": name, "description": format!("{name} a media file."),
                       "inputSchema": {"type": "object", "properties": {"input": {"type": "string"}, "output": {"type": "string"}}},
                       "annotations": {"readOnlyHint": read_only}})
            };
            Ok(vec![tool("probe", true), tool("look", false), tool("cut", false)])
        }
        fn media_examples(&mut self, tool: &str) -> Option<Value> {
            (tool == "cut").then(|| json!([{"command": "cut.py in.mp4 --start 1:20 --end 2:05"}]))
        }
        fn media_call(&mut self, server: &crate::media::Server<'_>, tool: &str, arguments: &Value) -> Result<ToolResult, String> {
            self.calls.push((tool.to_owned(), arguments.clone(), server.roots.is_some()));
            let Some(output) = arguments.get("output").and_then(Value::as_str) else { return Ok(ToolResult::text("{\"duration\": 4.0}")) };
            std::fs::write(output, b"\x89PNG\r\n\x1a\n").map_err(|e| format!("{output}: {e}"))?;
            Ok(ToolResult::text(json!({"output": output}).to_string()))
        }
        fn audit(&mut self, action: &str, details: &Value) {
            self.audit.push(json!({"action": action, "details": details}));
        }
    }

    /// A workspace with the task's folder, a material folder and a file outside both.
    fn media_lab() -> (tempfile::TempDir, PathBuf, Hub) {
        let tmp = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(tmp.path()).unwrap();
        for dir in ["w/tasks/t", "material", "elsewhere"] {
            std::fs::create_dir_all(root.join(dir)).unwrap();
        }
        for file in ["material/clip.mp4", "w/tasks/t/done.mp4", "elsewhere/clip.mp4"] {
            std::fs::write(root.join(file), b"x").unwrap();
        }
        let workdir = root.join("w/tasks/t");
        let task = HubTask {
            id: "t".into(),
            apps: Vec::new(),
            workdir: workdir.clone(),
            workspace: root.join("w"),
            exchange: root.join("w/exchange"),
            results: workdir.clone(),
            results_by_app: Vec::new(),
            assets: workdir,
            narrator: None,
        };
        (tmp, root, Hub::new(task))
    }

    #[test]
    fn media_tools_are_listed_and_described_without_an_app() {
        let (_tmp, _, hub) = media_lab();
        let mut backend = Media::new(PermissionMode::Read);
        let names: Vec<String> = hub.tools(&mut backend).iter().filter_map(|t| t["name"].as_str().map(str::to_owned)).collect();
        assert_eq!(names, ["apps_list", "workspace_info", "transcribe", "media_tools", "media_run"]);
        let list: Value = serde_json::from_str(&text_of(&hub.call(&mut backend, "media_tools", &json!({})))).unwrap();
        assert_eq!(list["tools"][0], json!({"tool": "probe", "does": "probe a media file.", "role": "reads", "reads_only": true}));
        assert_eq!(list["tools"].as_array().unwrap().len(), 3);
        let cut: Value = serde_json::from_str(&text_of(&hub.call(&mut backend, "media_tools", &json!({"tool": "cut"})))).unwrap();
        assert_eq!((&cut["role"], &cut["examples"][0]["command"]), (&json!("writes"), &json!("cut.py in.mp4 --start 1:20 --end 2:05")));
        assert!(cut["arguments"]["properties"]["output"].is_object());
        assert!(text_of(&hub.call(&mut backend, "media_tools", &json!({"tool": "nope"}))).contains("no media tool `nope`"));
        assert!(text_of(&hub.call(&mut backend, "media_run", &json!({"arguments": {}}))).contains("needs `tool`"));
        assert!(INSTRUCTIONS.contains("media_tools") && INSTRUCTIONS.contains("media_run"));
    }

    #[test]
    fn media_run_by_mode() {
        use PermissionMode::{Auto, Dangerous, Read, Standard};
        let (_tmp, root, hub) = media_lab();
        let home = root.join("w/tasks/t");
        let clip = root.join("material/clip.mp4");
        // The same four calls in every mode: a reading, a new file in the task's folder, one over
        // a file that is there, and one outside the task's folders.
        let reading = json!({"tool": "probe", "arguments": {"input": clip}});
        let new_file = |n: usize| json!({"tool": "cut", "arguments": {"input": clip, "output": format!("cut-{n}.mp4")}});
        let over = json!({"tool": "cut", "arguments": {"input": clip, "output": "done.mp4"}});
        let outside = json!({"tool": "cut", "arguments": {"input": clip, "output": root.join("elsewhere/out.mp4")}});
        for (n, (mode, expected)) in
            [(Read, [true, false, false, false]), (Standard, [true, true, false, false]), (Auto, [true, true, false, false]), (Dangerous, [true; 4])]
                .into_iter()
                .enumerate()
        {
            std::fs::write(home.join("done.mp4"), b"x").unwrap();
            let _ = std::fs::remove_file(root.join("elsewhere/out.mp4"));
            let mut backend = Media::new(mode);
            backend.material = vec![root.join("material")];
            let results: Vec<ToolResult> =
                [&reading, &new_file(n), &over, &outside].into_iter().map(|c| hub.call(&mut backend, "media_run", c)).collect();
            let allowed: Vec<bool> = results.iter().map(|r| !r.is_error).collect();
            assert_eq!(allowed, expected, "{mode}: {:?}", results.iter().map(text_of).collect::<Vec<_>>());
            // What was refused never reached the server.
            assert_eq!(backend.calls.len(), expected.iter().filter(|ok| **ok).count(), "{mode}");
            assert!(backend.calls.iter().all(|(_, _, fenced)| *fenced == (mode != Dangerous)), "{mode}");
            let said: Vec<String> = results.iter().map(text_of).collect();
            match mode {
                Read => assert!(said[1].contains("Not allowed in mode \"Read only\"") && said[1].contains("writes a file"), "{}", said[1]),
                Standard => {
                    assert!(said[2].contains("needs the user's approval") && said[2].contains("write over the existing file"), "{}", said[2]);
                    assert!(said[3].contains("outside this task's folders") && said[3].contains("NOT done"), "{}", said[3]);
                }
                Auto => assert!(said[2].contains("in Auto mode risky actions are denied without asking"), "{}", said[2]),
                Dangerous => assert!(root.join("elsewhere/out.mp4").is_file()),
            }
            if expected[1] {
                // The new file is an event of the task and a record in the audit.
                let file = home.join(format!("cut-{n}.mp4")).display().to_string();
                assert!(backend.written().contains(&file), "{mode}: {:?}", backend.written());
                let record = &backend.audit[if mode == Dangerous { 1 } else { 0 }];
                assert_eq!(
                    (&record["action"], &record["details"]["tool"], &record["details"]["files"][0]),
                    (&json!("media_run"), &json!("cut"), &json!(file))
                );
                assert_eq!(record["details"]["fenced"], json!(mode != Dangerous));
            }
            // A reading is audited only where nothing fences it.
            assert_eq!(backend.audit.iter().filter(|a| a["details"]["tool"] == "probe").count(), usize::from(mode == Dangerous), "{mode}");
        }
    }

    #[test]
    fn a_media_path_outside_what_the_task_may_read_is_refused_before_the_server() {
        let (_tmp, root, hub) = media_lab();
        for mode in [PermissionMode::Read, PermissionMode::Standard, PermissionMode::Auto] {
            let mut backend = Media::new(mode);
            let r = hub.call(&mut backend, "media_run", &json!({"tool": "probe", "arguments": {"input": root.join("elsewhere/clip.mp4")}}));
            assert!(r.is_error && text_of(&r).contains("outside the folders this task may read"), "{mode}: {}", text_of(&r));
            // The material is readable only when the task has it.
            let r = hub.call(&mut backend, "media_run", &json!({"tool": "probe", "arguments": {"input": root.join("material/clip.mp4")}}));
            assert!(r.is_error, "{mode}");
            let r = hub.call(&mut backend, "media_run", &json!({"tool": "cut", "arguments": {"input": root.join("material/clip.mp4")}}));
            assert!(r.is_error);
            assert!(backend.calls.is_empty(), "{mode}: {:?}", backend.calls);
        }
    }

    #[test]
    fn a_look_works_in_read_mode_and_comes_back_as_pictures() {
        let (_tmp, root, hub) = media_lab();
        let mut backend = Media::new(PermissionMode::Read);
        backend.material = vec![root.join("material")];
        let r = hub.call(&mut backend, "media_run", &json!({"tool": "look", "arguments": {"input": root.join("material/clip.mp4")}}));
        assert!(!r.is_error, "{}", text_of(&r));
        let shot = root.join("w/tasks/t/screenshots/01-look.png");
        assert!(shot.is_file());
        assert_eq!(backend.calls[0].1["output"], json!(shot));
        assert_eq!(r.content.iter().filter(|c| c["type"] == "image" && c["mimeType"] == "image/png").count(), 1);
        assert_eq!(backend.written(), [shot.display().to_string()]);
        // Anywhere else it is a file like any other, which the Read only mode does not write.
        let r = hub.call(
            &mut backend,
            "media_run",
            &json!({"tool": "look", "arguments": {"input": root.join("material/clip.mp4"), "output": "sheet.png"}}),
        );
        assert!(r.is_error && text_of(&r).contains("Read only"), "{}", text_of(&r));
    }

    #[test]
    fn a_missing_dependency_is_told_in_a_sentence() {
        let (_tmp, _, hub) = media_lab();
        let mut backend = Media::new(PermissionMode::Standard);
        backend.missing = Some("The media tools are not ready on this computer: FFmpeg is missing. Tell the user.".into());
        for (tool, args) in [("media_tools", json!({})), ("media_run", json!({"tool": "probe", "arguments": {}}))] {
            let r = hub.call(&mut backend, tool, &args);
            assert!(r.is_error && text_of(&r).contains("FFmpeg is missing"), "{}", text_of(&r));
        }
    }
}
