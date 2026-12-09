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
//! | `app_tools` | the tools of the app's official MCP server: names by kind, or with `filter` their descriptions and arguments |
//! | `app_tool` | call any of them by name (the few listed as `<app>__<tool>` too) |
//! | `app_execute` | `engine.execute {command, params}` |
//! | `app_call` | any control-channel method |
//! | `app_inspect` | `ui.inspect` |
//! | `app_screenshot` | PNG of the window into `<task>/screenshots/NN-<app>.png`, and a copy scaled to fit ([`HubLimits`]) as image content; `scale` and `region` choose what is shown |
//! | `app_ui` | `ui.click`, `ui.key`, `ui.menu.invoke` |
//! | `workspace_info` | the task's folders and modes |
//! | `render_html` | an HTML or SVG file of the task into a PNG of a given size in the assets folder, with the Chromium browser on this computer and the network closed ([`crate::render`]) |
//! | `generate_image` | one picture from a prompt, made by an agent CLI's own image tool on its subscription, into the assets folder's `generated/` with its prompt logged; counted per message ([`crate::generate`]) |
//! | `transfer` | the active document of one app into another, without AI ([`crate::transfer`]) |
//! | `narrate` | speak a text with the task's narrator into `<name>.wav` (and `.srt`, `.words.json`) in the assets folder (a session's `assets/`) |
//! | `narration_voices` | the narrator's voices, optionally of one language (at most 60) |
//! | `captions_merge` | the `.srt` files of several clips as one, each moved to its clip's start and numbered again ([`crate::captions`]) |
//! | `transcribe` | the speech of a video or sound file as an `.srt`, a `.words.json` and a `.txt` in the assets folder ([`crate::transcript`]) |
//! | `fetch_file` | download a reference, template, mock-up, stock photo, sound or font from the web into the assets folder's `references/` ([`crate::fetch`]) |
//! | `image_info` | what image files are (pixel size, format, color mode, bits, ppi, ICC profile, alpha, bytes), read from their headers ([`crate::image_info`]); in every mode |
//! | `images_batch` | one operation on many image files without an agent per file: convert, resize, develop with a preset, or a recorded action list, done by the app's installed command line program; the results are new files in the task's folder ([`craftcrew_proto::images`]) |
//! | `media_tools` | the media tools (the tool pack's: probe, look, cut, captions, sound, exports…), or one tool's arguments and examples ([`crate::media`]) |
//! | `media_run` | run one media tool on files, without an app: checked, decided by the policy, its outputs recorded; `background: true` starts it as a job |
//! | `media_job` | how far a media tool started in the background is, or its result; waits up to `wait_seconds` |
//!
//! An app that does not run is started with its channel. One that runs without it (opened from
//! the Dock) is not restarted behind the user's back: an approval request to restart it is made
//! and the call waits for the answer. The one exception is the mode in which the user chose to
//! be asked nothing: a task in Dangerous mode restarts it itself ([`Hub::ready`]), the regular
//! way (the app still asks about unsaved changes; it is never quit by force), with an audit row
//! (`app_restart`) and a task event that say so; `ask_before_restart_in_dangerous` brings the
//! question back. A call the policy wants approved is refused with the reason and an approval
//! request is made.
//!
//! An app's official server may offer hundreds of tools (LightCraft 409, a quarter of a megabyte
//! of definitions): the tool list carries a ranked few per app ([`HubLimits::official_tools`],
//! [`HubLimits::official_bytes`]), and `app_tools` / `app_tool` reach every one of them through
//! the same permission check.
//!
//! An answer never costs more than [`HubLimits`] allows: a long reply is cut and saved whole in
//! `<task>/replies/`, data sent as base64 goes into a file there, and a picture is scaled down
//! (the file on disk stays whole).

use std::path::{Path, PathBuf};
use std::time::Duration;

use craftcrew_mcp::ToolResult;
use craftcrew_proto::ipc::{AppCommands, AppState, AppStatus, ChannelState, Said};
use craftcrew_proto::subject::Subject;
use craftcrew_proto::{AgentEvent, ApprovalDecision, CommandKind, CraftApp, Narrator, PermissionMode, TtsProvider, TtsVoice};
use serde_json::{Value, json};

use crate::fetch::{FetchArgs, Fetched};
use crate::generate::{GenerateArgs, Generated, ImageBudget, Shape};
use crate::policy::{AppCall, Classification, Decision, Policy, ToolEffect};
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
    /// Quit `app` the regular way (it asks about unsaved changes; never by force) and start it
    /// again with its channel: after the user approved it, or for a task in Dangerous mode.
    fn restart_app(&mut self, app: CraftApp) -> Result<(), String>;
    /// The setting `ask_before_restart_in_dangerous`: a task in Dangerous mode still asks before
    /// an app that is open without its channel is restarted.
    fn ask_before_restart_in_dangerous(&self) -> bool {
        false
    }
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
    /// The PNG `full` as an answer carries it: the part and scale `view` asks for, within
    /// `limits` (the file itself is not changed). Here, where nothing can scale a picture, the
    /// file as it is.
    fn reduce_png(&mut self, full: &Path, view: &ShotView, limits: &HubLimits) -> Result<Reduced, String> {
        let _ = (view, limits);
        let png = std::fs::read(full).map_err(|e| format!("{}: {e}", full.display()))?;
        let (width, height) = craftcrew_craft::control::png_size(&png).ok_or_else(|| format!("{} is not a PNG", full.display()))?;
        Ok(Reduced { png, width, height, full_width: width, full_height: height, x: 0, y: 0, scale: 1.0 })
    }
    /// Follow long work that already runs in `app` (`app_wait`): its job `job` (the render queue
    /// where the app has one), then the file `path` until it stopped growing, for `limit` at most
    /// (`None`: as long as a job is followed). The job's result; an error when it failed, was
    /// cancelled, or still runs after `limit`. [`HubBackend::call`] already follows the long work
    /// it starts; this picks up work started with `"wait": false` or left running. Here, where
    /// no app can be asked, only a file is waited for.
    fn wait(&mut self, app: CraftApp, job: Option<&Value>, path: Option<&Path>, limit: Option<Duration>) -> Result<Value, String> {
        let _ = app;
        match (job, path) {
            (None, Some(path)) => {
                crate::transfer::wait_for_file(path, limit.unwrap_or(crate::transfer::EXPORT_WAIT))?;
                let bytes = std::fs::metadata(path).map(|m| m.len()).unwrap_or_default();
                Ok(json!({"path": path, "bytes": bytes}))
            }
            _ => Err("Following an app's jobs is not available here.".into()),
        }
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

    /// Whether the task may make pictures from a prompt, how many its message has made and how
    /// many it may make before the user is asked ([`crate::generate`]).
    fn image_budget(&mut self) -> ImageBudget {
        ImageBudget::default()
    }
    /// Make the picture `req` describes with an agent CLI's own image tool, on that agent's
    /// subscription, and save it in `out_dir` (made if missing) as `<name>.<ext>`, never over a
    /// file, with its entry in `GENERATED.md` there and a row in the audit. An error is already
    /// what the agent should be told: no generator, the plan's limit, not a picture.
    fn generate_image(&mut self, req: &GenerateArgs, out_dir: &Path) -> Result<Generated, String> {
        let _ = (req, out_dir);
        Err("No picture can be generated here.".into())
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
    /// Start a media tool that writes (already allowed, its paths checked) in the background:
    /// the job's id. When it ends, the backend records what it wrote and its audit record.
    fn media_start(&mut self, server: &crate::media::Server<'_>, job: &crate::media::Job) -> Result<String, String> {
        let _ = (server, job);
        Err("The media tools are not available here.".into())
    }
    /// Where the task's background job `id` is, after waiting up to `wait` for its end.
    fn media_job(&mut self, id: &str, wait: Duration) -> Result<crate::media::JobReport, String> {
        let _ = (id, wait);
        Err("The media tools are not available here.".into())
    }
    /// Run `batch` (checked, and allowed by the policy) with the app's command line program: a
    /// relative input is taken from `base`, every input is inside `roots` (`None`: no fence, the
    /// Dangerous mode), and the results go into `<results>/<out>/`, never over a file. An error
    /// is already what the agent should be told (a path outside, a missing program), and means
    /// nothing was run.
    fn images_batch(
        &mut self,
        batch: &craftcrew_proto::images::ImagesBatch,
        base: &Path,
        roots: Option<&[PathBuf]>,
        results: &Path,
    ) -> Result<craftcrew_proto::images::ImagesBatchDone, String> {
        let _ = (batch, base, roots, results);
        Err("Batch work on image files is not available here.".into())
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

/// The audit action of an app restarted with its channel without asking: a task in Dangerous
/// mode found it open without one ([`Hub::ready`]).
pub const APP_RESTART: &str = "app_restart";

/// Most voices one `narration_voices` answer lists.
pub const VOICES_MAX: usize = 60;

/// What one answer may cost the agent that reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HubLimits {
    /// Most characters of an answer's text; a longer reply is cut and saved whole in the task's
    /// `replies/` folder.
    pub reply_chars: usize,
    /// The longest edge, in pixels, of a picture given back (a model scales down what is larger).
    pub shot_side: u32,
    /// Most bytes of a picture given back.
    pub shot_bytes: usize,
    /// Most official tools of one app in the tool list (`<app>__<tool>`); the others are reached
    /// through `app_tools` and `app_tool`.
    pub official_tools: usize,
    /// Most bytes of one app's official tool definitions in the tool list.
    pub official_bytes: usize,
}

impl Default for HubLimits {
    fn default() -> Self {
        Self { reply_chars: 30_000, shot_side: 1568, shot_bytes: 400_000, official_tools: 12, official_bytes: 16_000 }
    }
}

/// The part of a picture an agent wants to see, and how large.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ShotView {
    /// A factor up to 1 on the picture's own size; `None`: as large as the limits allow.
    pub scale: Option<f64>,
    /// `[x, y, width, height]` in the picture's own pixels; `None`: all of it.
    pub region: Option<[u32; 4]>,
}

/// A picture as an answer carries it ([`HubBackend::reduce_png`]).
#[derive(Debug, Clone, PartialEq)]
pub struct Reduced {
    pub png: Vec<u8>,
    pub width: u32,
    pub height: u32,
    /// The size of the picture it was made from.
    pub full_width: u32,
    pub full_height: u32,
    /// Where its top left corner is in that picture.
    pub x: u32,
    pub y: u32,
    /// Its size over the size of the part it shows.
    pub scale: f64,
}

impl Reduced {
    /// What the answer says about the picture it carries, so a point in it can be found in the
    /// whole one.
    fn shown(&self) -> Value {
        let mut shown = json!({"width": self.width, "height": self.height});
        let part = (self.x, self.y) != (0, 0) || self.scale < 1.0;
        if part {
            shown["x"] = json!(self.x);
            shown["y"] = json!(self.y);
            shown["scale"] = json!((self.scale * 10_000.0).round() / 10_000.0);
            shown["note"] = json!(
                "The image is a scaled-down copy: a point (ix, iy) in it is (x + ix / scale, y + iy / scale) in the saved picture. Pass `region` [x, y, width, height] in the saved picture's pixels to see a part in more detail."
            );
        }
        shown
    }
}

/// One approval to ask for.
#[derive(Debug, Clone, PartialEq)]
pub struct ApprovalAsk {
    /// What it is about: an app, or a hub tool that works without one (`media_run`, `narrate`…).
    pub subject: Subject,
    /// The kind of action: the command id or method (`file.close`, `app.quit`, `apps.restart`);
    /// for a hub tool what it would do (`cut.overwrite`). "Always for this task" covers the same
    /// kind for the same subject.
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
            Self::Tools(tools) => {
                format!("{} tools as {app}__<tool> (the main ones are in the tool list; app_tools names all, app_tool calls any)", tools.len())
            }
            Self::NoCli => format!("{app}-cli is not installed (`craftcrew install-cli {app}` installs it)"),
            Self::VersionMismatch { app_version, cli_version } => format!(
                "not used: {app}-cli {cli_version} is not from the release of {} {app_version} (`craftcrew install-cli {app}` installs the matching one)",
                app.display_name()
            ),
            Self::Unavailable(why) => format!("not available now: {why}"),
        }
    }
}

/// Official tools that run a command of the app by id: decided as that command. (The names the
/// installed CLIs use: `command_run` and `run_command` in most, `execute` in CADCraft, DesignCraft,
/// SolidCraft, SoundCraft and WordCraft, `execute_command` in EffectCraft and GridCraft,
/// `ui_menu_invoke` in MaterialCraft, PhotoCraft and TextureCraft, `anicraft_run` in AniCraft.)
const COMMAND_TOOLS: &[&str] =
    &["command_run", "run_command", "invoke_menu", "ui_menu_invoke", "command", "exec", "execute", "execute_command", "anicraft_run"];
/// Official tools that run several commands: decided step by step.
const BATCH_TOOLS: &[&str] = &["command_batch", "batch", "anicraft_run_script"];
/// Official tools that call any channel method: decided as that method (`ui_control` is
/// FilmCraft's, `control_call` PhotoCraft's).
const CHANNEL_TOOLS: &[&str] = &["ui_control", "control_call"];

/// Official tools that list the app's commands: `app_commands` answers the same.
const LIST_TOOLS: &[&str] = &["command_list", "list_commands", "describe_command", "menu_list", "anicraft_commands"];
/// Words in the name of an official tool that gives real input to the window (or looks at it):
/// what `app_ui`, `app_inspect` and `app_screenshot` do.
const INPUT_WORDS: &[&str] = &["ui", "pointer", "key", "click", "drag", "type", "ime", "dialog", "menu", "screenshot", "gesture"];
/// What an official tool's name says it does, in the order a short list wants them: look at the
/// document, get content in, get results out, read, change.
const RANKED_WORDS: &[&[&str]] = &[
    &["inspect", "info", "state", "status"],
    &["open", "new", "import", "place"],
    &["save", "export", "render", "bounce", "bake"],
    &["get", "query", "read", "list", "find", "measure", "extract"],
    &["set", "add", "create", "insert", "write", "apply", "draw", "select", "format"],
];
/// The prefix of an official tool that is one command of the app under another name
/// (LightCraft: `cmd_<id with . as _>`, 392 of its 409 tools).
const MIRROR_PREFIX: &str = "cmd_";
/// Most characters of an official tool's description in the tool list; `app_tools` gives all of
/// it (LightCraft's `export` describes itself in 7 000).
const LISTED_DESCRIPTION: usize = 1500;
/// Descriptions and arguments for at most this many tools in one `app_tools` answer.
pub const TOOLS_DETAIL: usize = 20;

/// Words for the thing an app works on: a tool named for it (`doc_open`) comes before one named
/// for a part (`link_open`).
const MAIN_NOUNS: &[&str] = &["doc", "document", "project", "session", "file", "workbook", "presentation", "design", "drawing", "package"];

/// [`official_rank`]: tier, what it does, not named for the document, words in the name.
type Rank = (u8, usize, bool, usize);

/// Where an official tool stands when only a few fit in the tool list (lower first): the tier
/// (the app's own high-level tools, then real input in the window, then the tools CraftCrew's
/// own repeat: `app_execute`, `app_commands`), what its name says it does ([`RANKED_WORDS`]),
/// and how general it is (named for the document, with fewer words).
fn official_rank(name: &str) -> Rank {
    let words: Vec<&str> = name.split(['_', '.', '-']).collect();
    let tier = if COMMAND_TOOLS.contains(&name) || BATCH_TOOLS.contains(&name) || CHANNEL_TOOLS.contains(&name) || LIST_TOOLS.contains(&name) {
        2
    } else if words.iter().any(|w| INPUT_WORDS.contains(w)) {
        1
    } else {
        0
    };
    let does = RANKED_WORDS.iter().position(|group| words.iter().any(|w| group.contains(w))).unwrap_or(RANKED_WORDS.len());
    (tier, does, !words.iter().any(|w| MAIN_NOUNS.contains(w)), words.len())
}

/// The official tools the tool list carries for `app`, as offered (`<app>__<tool>`): the best
/// ranked that fit `limits` together. Within a tier the kinds of tools take turns (one that
/// inspects, one that opens, one that saves, …), so a server of two hundred tools is not listed
/// as its twelve inspectors. A description is cut at [`LISTED_DESCRIPTION`]; the mirrors of
/// single commands (`cmd_…`) are never listed: `app_execute` runs those.
pub fn official_short_list(app: CraftApp, tools: &[Value], limits: &HubLimits) -> Vec<Value> {
    let mut ranked: Vec<(&Value, &str, Rank)> = tools
        .iter()
        .filter_map(|t| {
            let name = t.get("name").and_then(Value::as_str).filter(|n| !n.starts_with(MIRROR_PREFIX))?;
            Some((t, name, official_rank(name)))
        })
        .collect();
    ranked.sort_by_key(|(_, _, rank)| *rank);
    // Its place among the tools of its tier that do the same thing.
    let mut turns: std::collections::HashMap<(u8, usize), usize> = std::collections::HashMap::new();
    let mut in_turn: Vec<((u8, usize, usize), &Value, &str)> = ranked
        .into_iter()
        .map(|(tool, name, (tier, does, ..))| {
            let turn = turns.entry((tier, does)).or_default();
            *turn += 1;
            ((tier, *turn, does), tool, name)
        })
        .collect();
    in_turn.sort_by_key(|(key, ..)| *key);
    let mut listed = Vec::new();
    let mut bytes = 0;
    for (_, tool, name) in in_turn {
        // Not worth looking further: no definition is this small.
        if listed.len() >= limits.official_tools || bytes + 100 > limits.official_bytes {
            break;
        }
        let Some(mut definition) = official_definition(app, tool) else { continue };
        if let Some(description) = definition.get("description").and_then(Value::as_str)
            && description.chars().count() > LISTED_DESCRIPTION
        {
            let head: String = description.chars().take(LISTED_DESCRIPTION).collect();
            definition["description"] = json!(format!("{head}… (cut: app_tools with filter \"{name}\" gives all of it)"));
        }
        let size = definition.to_string().len();
        if bytes + size <= limits.official_bytes {
            bytes += size;
            listed.push(definition);
        }
    }
    listed
}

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
    /// A task in no app that makes material (a crew's media step, a phase without apps): it
    /// gets the tools that make pictures, voice-overs and files besides the media tools. A
    /// task that only plans (a coordinator, a planner) does not.
    pub media: bool,
}

pub const INSTRUCTIONS: &str = "CraftCrew connects you to the user's ArtCraft apps through their control channels \
(or, for an app that works without its window, its headless command line). Only the apps of this task are available (see apps_list). \
Before working in an app, call app_commands to learn what its installed version can do (ids; then with a filter for \
parameters); then run commands with \
app_execute, look with app_inspect and app_screenshot, and use app_ui only when no command does the job. Always \
give file paths: files go in the task's folders (see workspace_info: results, assets, exchange). A screenshot comes \
back scaled to fit (pass region to see a part in detail); a reply too long to carry is cut and saved whole in the task's \
replies folder, and the answer says where. An export, a render or a bounce is followed for you: app_execute and \
transfer answer when the file is complete, however long that takes, so never pass \"wait\": true to a command; when an \
answer says the work still runs, app_wait follows it further. Risky actions (quitting, \
closing without saving, overwriting files outside ~/CraftCrew, deleting files, plug-ins) may need the user's approval \
or be refused, depending on the permission mode; a refusal says why. When an app's official MCP server is installed, its \
richer tools are offered too: the main ones in the tool list, named <app>__<tool> (e.g. vectorcraft__doc_inspect), and \
every one of them through app_tools (their names; with a filter, descriptions and arguments) and app_tool (call one by \
name); they go through the same permissions. \
For a voice-over, narrate speaks your text with the session's narrator into a WAV (and an .srt, and a .words.json of the \
words' timings) in the assets folder; put it under the video yourself (captions_merge makes the .srt files of several clips one). Narrate only when the user asked for a voice-over or narration: never add one on your own. \
Unless the user chose them, pick the language (the one the voice-over is in) and the voice that fits the video best \
(narration_voices with that language) yourself, and pass both on every clip. \
When a real reference would make the result much better (a template, a mock-up, a stock photo, a texture, a sound effect, \
a font), find it on the web and save it with fetch_file into the references folder, then open and edit it in the apps; \
prefer free-to-use sources and pass the page and the license. \
For a picture no app can draw and no stock photo gives (a scene, a product in a setting, a texture, a background, an \
illustration), generate_image makes it from your description with an agent CLI's own image tool on the user's subscription and \
saves it in the assets folder's generated/ with the prompt logged; it costs the user's plan allowance, so make only pictures the \
work needs, look at each one, and never ask it for text, a logo or a label (add those in the app). \
To check an image file (exact pixel size, color mode, bits, ppi, ICC profile, alpha, bytes), call image_info with the files \
or their folder: it reads the headers itself, in every permission mode, so no shell tool is needed for that. \
For the same operation on many image files (another format, another pixel size, a develop preset, a recorded action list), call \
images_batch once with the files or their folder instead of opening them one by one: PhotoCraft's or LightCraft's command line \
program does it without a window, every result is a new file in the task's folder, and the answer is a row per file. \
For work on media files themselves (inspecting a file, looking at a video's frames, cutting, joining, captions, sound and \
loudness, delivery exports), use the media tools, which need no app: media_tools lists them and gives one tool's arguments, \
media_run runs one. A render or export that may take more than a few minutes: media_run with background: true, then media_job \
with the id it gives until it has ended; a job is stopped when the task ends, so wait for it before you finish.";

/// The tool definitions for `apps` (descriptions in English, for the model). A task without apps
/// (a session's coordinator, which only plans) gets none that work in an app; `image_info`,
/// `images_batch` and the media tools need none and stay.
pub fn tool_definitions(apps: &[CraftApp]) -> Vec<Value> {
    tool_definitions_for(apps, false)
}

/// The tools a media task (no app, `media`) gets on top of those of a task without apps: what
/// makes pictures, voice-overs, captions and files.
pub const MEDIA_TASK_TOOLS: &[&str] = &["render_html", "generate_image", "narrate", "narration_voices", "captions_merge", "fetch_file"];

/// [`tool_definitions`]; `media`: a task without apps that makes material keeps
/// [`MEDIA_TASK_TOOLS`] too.
pub fn tool_definitions_for(apps: &[CraftApp], media: bool) -> Vec<Value> {
    let all = all_tool_definitions(apps);
    if !apps.is_empty() {
        return all;
    }
    all.into_iter()
        .filter(|t| {
            matches!(
                t["name"].as_str(),
                Some(
                    "apps_list"
                        | "workspace_info"
                        | crate::transcript::TOOL
                        | "image_info"
                        | "images_batch"
                        | crate::media::TOOLS_TOOL
                        | crate::media::RUN_TOOL
                        | crate::media::JOB_TOOL
                )
            ) || (media && t["name"].as_str().is_some_and(|n| MEDIA_TASK_TOOLS.contains(&n)))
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
        json!({"name": "app_tools", "description": "The tools of the app's official MCP server (its richer, higher-level tools; only the main ones are in the tool list as <app>__<tool>). Without a filter: every tool's name, by kind. With a filter: the matching tools with their descriptions and arguments. Call any of them with app_tool.",
               "inputSchema": object(json!({"app": app, "filter": {"type": "string", "description": "One or more words (space or comma separated): tools whose name or description contains any of them, e.g. \"export render\"."}}), &["app"]),
               "annotations": {"readOnlyHint": true}}),
        json!({"name": "app_tool", "description": "Call one tool of the app's official MCP server by name (see app_tools), e.g. {\"app\": \"lightcraft\", \"tool\": \"query_photos\", \"arguments\": {}}. It goes through the same permissions as every other call.",
               "inputSchema": object(json!({"app": app, "tool": {"type": "string", "description": "The tool's name, as app_tools gives it."}, "arguments": {"type": "object", "description": "The tool's arguments (see app_tools with a filter)."}}), &["app", "tool"])}),
        json!({"name": "app_wait", "description": "Wait for long work that already runs in the app: a job (pass job, the id a command answered with when you gave it \"wait\": false, or the one an answer said was still running), EffectCraft's render queue (no job), and/or a file being written (path) until it stopped growing. Answers with the job's result; an error when it failed or was cancelled. Rarely needed: app_execute and transfer already follow an export, a render or a bounce to its end.",
               "inputSchema": object(json!({"app": app,
                   "job": {"type": ["string", "integer"], "description": "The job's id."},
                   "path": {"type": "string", "description": "The file the work writes."},
                   "timeout_s": {"type": "number", "exclusiveMinimum": 0, "description": "Wait at most this many seconds (default: as long as a job is followed, an hour unless the settings say otherwise)."}}), &["app"]),
               "annotations": {"readOnlyHint": true}}),
        json!({"name": "app_inspect", "description": "The app's UI state (ui.inspect): windows, documents, panels, selection.",
               "inputSchema": object(json!({"app": app}), &["app"]), "annotations": {"readOnlyHint": true}}),
        json!({"name": "app_screenshot", "description": "A PNG of the app's window, saved whole in the task's screenshots folder and returned as an image scaled to fit (at most 1568 px on the long edge). For detail, pass region to see a part of it at a larger scale.",
               "inputSchema": object(json!({"app": app,
                   "region": {"type": "array", "items": {"type": "integer", "minimum": 0}, "minItems": 4, "maxItems": 4, "description": "[x, y, width, height] in the saved screenshot's pixels: show only this part."},
                   "scale": {"type": "number", "exclusiveMinimum": 0, "maximum": 1, "description": "A factor on the screenshot's own size (1 = its own pixels, as far as the limits allow); default: as large as fits."}}), &["app"]),
               "annotations": {"readOnlyHint": true}}),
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
        json!({"name": "generate_image", "description": "Make one picture from a description with an agent CLI's own image tool, on the user's subscription (no API key, no image service of CraftCrew's), saved in generated/ in the assets folder (see workspace_info), never over another file, with the prompt logged in GENERATED.md there. For what the apps cannot draw and a stock photo does not give: a scene, a product in a setting, a person, a texture, a background, an illustration. Describe what the picture shows: subject, setting, light, framing, style, what must not be in it. Never ask for text, a logo or a label in the picture: they come out wrong; add them in the app. Pass the user's own pictures (the product, a person, a style) as references and say what to keep from each. It takes up to a few minutes and uses the user's plan allowance: a message may make a limited number (the answer says how many are left) and then each further one needs the user's approval. Not available in a read-only task, and it says so when no generator is installed or the plan's limit is reached; then make the picture another way (render_html, fetch_file) or write the prompt for the user. Returns the file, its real size and the picture itself: look at it, and open it in the app to finish it.",
               "inputSchema": object(json!({
                   "prompt": {"type": "string", "description": "What the picture shows, in full sentences; at most 4000 characters."},
                   "references": {"type": "array", "maxItems": crate::generate::MAX_REFERENCES, "items": {"type": "string"},
                       "description": "PNG, JPEG or WebP files to go by, in the order the prompt names them: paths inside the task's folders or its material; a relative path is taken from the task folder."},
                   "size": {"type": "string", "description": "The shape: auto (default), square, landscape or portrait; a ratio such as 16:9 or pixels such as 1536x1024 are taken as the nearest of them. The generator chooses its own pixel size (a square came as 1254 x 1254): the answer has the real one; crop and scale in the app."},
                   "name": {"type": "string", "description": "The picture's file name without extension (letters, digits, - and _); default image. A taken name gets -2, -3, …"}}), &["prompt"]),
               "annotations": {"readOnlyHint": false, "openWorldHint": true}}),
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
        json!({"name": "images_batch", "description": "One operation on many image files, done by the app's installed command line program without a window and without you opening each file: op convert (another format; photocraft-cli), resize (another pixel size; photocraft-cli), develop (a photo or camera raw file developed with a preset or a settings file; lightcraft-cli), actions (a recorded action list played on each; photocraft-cli). Every result is a NEW file in <results>/<out>/ (see workspace_info), named <stem>_<width>x<height>.<ext>; a name that is taken gets -2, -3, …, so nothing is ever written over, and the originals are never touched. A file that fails does not stop the others: the answer has a row per file ({input, output, width, height} or {input, error}) and the failed ones are also in errors.txt there. Inputs inside ~/CraftCrew or the task's material folders; a relative path is taken from the task folder. Not in the Read only mode; `actions` needs the user's approval (an action list can run any command). Without the program the answer says how to install it; tell the user. Try three files first and check them (image_info, and look at one) before the whole folder. For work that differs per file, or that needs your eyes on each picture, work in the app instead.",
               "inputSchema": object(json!({
                   "op": {"type": "string", "enum": craftcrew_proto::images::BatchOp::NAMES},
                   "inputs": {"type": "array", "items": {"type": "string"}, "minItems": 1,
                              "description": "Image files, or folders (every image in a folder, not in its subfolders). At most 2000 files."},
                   "format": {"type": "string", "description": "The format written: png, jpg, webp, tif, … Needed by convert; without it resize and actions keep each file's own format, and develop writes jpg."},
                   "quality": {"type": "integer", "minimum": 1, "maximum": 100, "description": "JPEG or WebP quality (a WebP with a quality is lossy, without one lossless)."},
                   "long_edge": {"type": "integer", "minimum": 1, "description": "[resize, develop] The longer side in pixels, proportions kept."},
                   "width": {"type": "integer", "minimum": 1, "description": "[resize] The frame's width in pixels. Alone: that width, the height follows."},
                   "height": {"type": "integer", "minimum": 1, "description": "[resize] The frame's height in pixels. Alone: that height, the width follows."},
                   "fit": {"type": "string", "enum": ["fit", "fill"], "description": "[resize, with width and height] fit (default): the whole picture inside the frame, so one side may be shorter. fill: exactly width × height, what sticks out cut off evenly from the middle."},
                   "enlarge": {"type": "boolean", "description": "[resize] Also make smaller pictures larger. Default false: a picture is never enlarged (with fill it then keeps the frame's proportions at the size it has)."},
                   "preset": {"type": "string", "description": "[develop] The id of a LightCraft preset (its presets.list)."},
                   "settings": {"type": "string", "description": "[develop] Instead of preset: a file of develop settings (.lcpreset, an XMP preset or a partial settings JSON)."},
                   "actions": {"type": "string", "description": "[actions] The action list: an actions.json, a droplet or a Photoshop Actions file (.atn)."},
                   "action": {"type": "string", "description": "[actions] Which action of a set to play."},
                   "out": {"type": "string", "description": "The folder for the results under the results folder (a name: letters, digits, - and _); default: converted, resized, developed or actions."}}),
                   &["op", "inputs"]),
               "annotations": {"readOnlyHint": false}}),
        json!({"name": "transfer", "description": "Move the active document of one app (from_app), or a file (from_file: a picture you fetched, generated or made), into another app in one step. A document is exported into ~/CraftCrew/exchange as `<document>-<time>.<format>` and a file is copied there (a new file, never over another); then it is placed into the destination's active document (as: place) or opened there as a new document (as: open). Returns the file and a screenshot of the destination. Placing a picture into a PhotoCraft document goes this way. When an app cannot do a step this way, it says why and does nothing: then do the steps yourself with app_execute.",
               "inputSchema": object(json!({"from_app": app, "to_app": app,
                   "from_file": {"type": "string", "description": "Instead of from_app: a file inside ~/CraftCrew or the task's material (absolute, or relative to the task folder). Its extension is the format."},
                   "format": {"type": "string", "description": "With from_app: the export format, as the source app names it (png, jpg, svg, pdf, …)."},
                   "as": {"type": "string", "enum": ["place", "open"]},
                   "name": {"type": "string", "description": "A file name in exchange instead of the generated one; writing over an existing file is risky (needs the user's approval or is refused)."}}),
                   &["to_app", "as"])}),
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
    /// Make a picture from a prompt with an agent CLI's image tool, into `assets/generated/`.
    GenerateImage {
        prompt: String,
        /// As given: checked against the task's folders and material when it runs.
        references: Vec<String>,
        shape: Shape,
        name: String,
    },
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
        view: ShotView,
    },
    /// A transfer between two of the task's apps.
    Transfer(craftcrew_proto::ipc::TransferRequest),
    /// The tools of the app's official MCP server.
    Tools {
        app: CraftApp,
        filter: Option<String>,
    },
    /// A tool of the app's official MCP server.
    Official {
        app: CraftApp,
        tool: String,
        arguments: Value,
    },
    /// Follow long work that already runs in the app.
    Wait {
        app: CraftApp,
        job: Option<Value>,
        path: Option<PathBuf>,
        timeout: Option<Duration>,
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
    /// One operation on many image files, by an app's command line program.
    ImagesBatch(craftcrew_proto::images::ImagesBatch),
    /// The media tools, or one tool's arguments and examples.
    MediaTools {
        tool: Option<String>,
    },
    /// One media tool, on files (no app); `background`: started, and read later as a job.
    MediaRun {
        tool: String,
        arguments: Value,
        background: bool,
    },
    /// How far a media tool started in the background is, or its result.
    MediaJob {
        id: String,
        wait: Duration,
    },
}

impl HubCall {
    fn app(&self) -> Option<CraftApp> {
        match self {
            // A transfer makes both of its apps ready itself.
            Self::AppsList
            | Self::WorkspaceInfo
            | Self::RenderHtml(_)
            | Self::GenerateImage { .. }
            | Self::Transfer(_)
            | Self::Narrate(_)
            | Self::NarrationVoices { .. }
            | Self::CaptionsMerge(_)
            | Self::Transcribe { .. }
            | Self::Fetch(_)
            | Self::ImageInfo { .. } => None,
            // Done by the app's command line program: its window is neither needed nor started.
            Self::ImagesBatch(_) => None,
            Self::MediaTools { .. } | Self::MediaRun { .. } | Self::MediaJob { .. } => None,
            Self::Commands { app, .. }
            | Self::Tools { app, .. }
            | Self::Channel { app, .. }
            | Self::Screenshot { app, .. }
            | Self::Wait { app, .. }
            | Self::Official { app, .. } => Some(*app),
        }
    }
}

pub struct Hub {
    task: HubTask,
    policy: Policy,
    /// Most characters of one `narrate` (`narration.max_chars`).
    max_narration_chars: usize,
    limits: HubLimits,
    /// Who calls, when it is not the task's agent ([`Hub::asking_for`]).
    asker: Option<String>,
}

impl Hub {
    pub fn new(task: HubTask) -> Self {
        let policy = Policy::new(task.workspace.clone());
        Self { task, policy, max_narration_chars: NARRATION_MAX_CHARS, limits: HubLimits::default(), asker: None }
    }

    /// For a caller that is not the task's agent (`who`: "recipe \"Cut all\", step `cut`, run
    /// r1"): a call is decided and asked about as any task's is, the question the user gets names
    /// `who` after it, and what a refusal says is for a person to read (the step's error), not
    /// advice for an agent.
    pub fn asking_for(mut self, who: impl Into<String>) -> Self {
        self.asker = Some(who.into());
        self
    }

    /// With `folder` as a place where a new file is risky too: CraftCrew's own folder
    /// ([`Policy::with_guarded`]).
    pub fn with_guarded(mut self, folder: impl Into<PathBuf>) -> Self {
        self.policy = self.policy.with_guarded(folder);
        self
    }

    /// Other limits on what an answer carries than the defaults.
    pub fn with_limits(mut self, limits: HubLimits) -> Self {
        self.limits = limits;
        self
    }

    pub fn limits(&self) -> &HubLimits {
        &self.limits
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

    /// CraftCrew's tools, then the main official ones of each app as `<app>__<tool>`
    /// ([`official_short_list`]; `app_tools` and `app_tool` reach the others).
    pub fn tools(&self, backend: &mut dyn HubBackend) -> Vec<Value> {
        let mut tools = tool_definitions_for(&self.task.apps, self.task.media);
        for app in &self.task.apps {
            match backend.official_tools(*app) {
                Official::Tools(list) => tools.extend(official_short_list(*app, &list, &self.limits)),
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
        // An error is as bounded as an answer: its beginning says what went wrong.
        result.unwrap_or_else(|e| {
            ToolResult::error(if e.len() > self.limits.reply_chars { e.chars().take(self.limits.reply_chars).collect() } else { e })
        })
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
            } else if matches!(call, HubCall::Tools { .. }) {
                // The same for its official tools: stored per version, read from a running app.
                if matches!(backend.official_tools(app), Official::Unavailable(_)) {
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
                // A new picture in the task's own folder: refused only when the task is read only.
                self.tool_allowed_as(backend, "render_html", "render_html", "render_html", &ToolEffect::Write, &json!({"name": args.name})).map_err(
                    |r| match r {
                        Refused::Mode { mode: PermissionMode::Read, .. } => {
                            "render_html writes a file; this task is read only (permission mode \"Read only\"). Tell the user.".to_owned()
                        }
                        other => other.told(),
                    },
                )?;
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
                // One form for every spelling of a command (`{id}`, `command`, `command.run`): what
                // is decided is what is sent.
                let (method, params) = match crate::policy::normalize(app, &method, &params) {
                    Ok(normalized) => normalized,
                    // Dangerous: nothing is checked, so the call goes as the agent wrote it.
                    Err(_) if backend.mode(app) == PermissionMode::Dangerous => (method, params),
                    Err(e) => return Err(e),
                };
                let class = match AppCall::new(&method, &params).command() {
                    Some((id, _)) => self.classification(backend, app, id),
                    // A method no rule knows may be a command of the app (GridCraft takes any
                    // command id as a method): then its list says what it is.
                    None if craftcrew_craft::capabilities::classify(app, &method).basis == craftcrew_craft::capabilities::UNKNOWN => {
                        self.classification(backend, app, &method)
                    }
                    None => None,
                };
                let read_only = self.allowed(backend, app, &method, &params, class.as_ref())?;
                let what = AppCall::new(&method, &params).command().map_or(method.clone(), |(id, _)| id.to_owned());
                // FilmCraft's `transcript.set` may name a `.words.json` instead of carrying the words.
                let params = self.with_words(backend, app, &method, params)?;
                let reply = backend.call(app, &method, params, read_only)?;
                Ok(self.bounded(backend, app, &what, reply))
            }
            HubCall::Wait { app, job, path, timeout } => {
                // Only asks (the job list, the render queue, a file's size): a read in every mode.
                self.allowed(backend, app, "jobs.list", &json!({}), Some(&read()))?;
                let reply = backend.wait(app, job.as_ref(), path.as_deref(), timeout)?;
                Ok(self.bounded(backend, app, "wait", reply))
            }
            HubCall::Tools { app, filter } => match backend.official_tools(app) {
                Official::Tools(tools) => {
                    let listed = official_short_list(app, &tools, &self.limits);
                    Ok(compact_text(&tools_answer(app, &tools, &listed, filter.as_deref(), self.limits.reply_chars)))
                }
                other => Err(format!("{}'s official tools: {}", app.display_name(), other.describe(app))),
            },
            HubCall::Official { app, tool, arguments } => {
                let Official::Tools(tools) = backend.official_tools(app) else {
                    return Err(format!("{app}__{tool}: {}", backend.official_tools(app).describe(app)));
                };
                let definition = tools.iter().find(|t| t.get("name").and_then(Value::as_str) == Some(tool.as_str()));
                let Some(definition) = definition else {
                    // A tool that works only headless is not offered with the window: say what is.
                    if let Some(instead) = craftcrew_craft::capabilities::headless_only_tool(app, &tool) {
                        return Err(format!(
                            "{app}__{tool} works only in a headless task, not with {}'s window; nothing was sent. Instead: {instead}.",
                            app.display_name()
                        ));
                    }
                    return Err(format!("{}'s official MCP server has no tool `{tool}` (app_tools lists them)", app.display_name()));
                };
                // Decided as what it does on the channel, where that is known.
                let (method, params, class) = if COMMAND_TOOLS.contains(&tool.as_str()) {
                    let id =
                        ["id", "command", "command_id"].iter().find_map(|k| arguments.get(*k).and_then(Value::as_str)).unwrap_or_default().to_owned();
                    if id.trim().is_empty() && backend.mode(app) != PermissionMode::Dangerous {
                        return Err(format!("{app}__{tool} needs the command's id (see the tool's arguments); nothing was sent"));
                    }
                    let params = json!({"command": id, "params": arguments.get("params").cloned().unwrap_or_else(|| json!({}))});
                    let class = self.classification(backend, app, &id);
                    ("engine.execute".to_owned(), params, class)
                } else if let Some(id) = self.mirrored(backend, app, &tool) {
                    // One command under a tool's name: decided as the command, with its parameters.
                    let class = self.classification(backend, app, &id);
                    ("engine.execute".to_owned(), json!({"command": id, "params": arguments}), class)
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
                let result = backend.official_call(app, &tool, &arguments)?;
                Ok(self.bounded_result(backend, app, &tool, result))
            }
            HubCall::Transfer(mut t) => {
                // A file is read only from where the task may read: the workspace and its material.
                if let Some(file) = &t.file {
                    if backend.mode(t.to) == PermissionMode::Read {
                        return Err(format!(
                            "A transfer changes {}'s document; this task is read only (permission mode \"Read only\"). Tell the user.",
                            t.to.display_name()
                        ));
                    }
                    let mut roots = vec![self.task.workspace.clone()];
                    roots.extend(backend.material_folders());
                    t.file = Some(transfer_source(Path::new(file), &roots)?.display().to_string());
                }
                let done = crate::transfer::run(self, backend, &t).map_err(|e| e.to_string())?;
                let mut result = json_text(&json!({
                    "file": done.file, "document": done.document, "screenshot": done.screenshot, "summary": done.summary_text(&t),
                }));
                if let Some(shown) = done.screenshot.as_ref().and_then(|p| backend.reduce_png(p, &ShotView::default(), &self.limits).ok()) {
                    result.content.push(image_content(&shown.png));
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
            HubCall::MediaJob { id, wait } => crate::media::job_answer(backend.media_job(&id, wait)?),
            HubCall::MediaRun { tool, arguments, background } => {
                let (mode, folders) = self.media_scope(backend);
                let fenced = mode != PermissionMode::Dangerous;
                let tools = backend.media_tools(&folders.server(fenced))?;
                let definition = crate::media::find(&tools, &tool)?;
                let role = crate::media::Role::of(definition);
                // Every path is resolved and checked here, before the server hears of the call.
                let mut checked = crate::media::check(definition, &arguments, &folders, fenced)?;
                // Risky (over a file, outside the task's folders): the user is asked, with the
                // media tools as the subject; "always for this task" covers the same tool and risk.
                let shown = json!({"tool": tool, "arguments": checked.arguments});
                let key = match &checked.effect {
                    ToolEffect::Risky { risk, .. } => format!("{tool}.{risk}"),
                    _ => tool.clone(),
                };
                let what = format!("media tool `{tool}`");
                let ask =
                    ToolAsk { tool: crate::media::RUN_TOOL, what: &what, action: &key, effect: &checked.effect, params: &shown, question: None };
                // What the user allowed is what is done: a file they let it replace is replaced.
                if let (_, Some(_)) = self.tool_asked(backend, &ask)? {
                    checked.approved(definition);
                }
                // What the user allowed outside the folders the server may touch is opened to it.
                let roots = crate::media::roots_for(&folders, &checked);
                let server = crate::media::Server { home: &folders.home, roots: fenced.then_some(roots.as_slice()) };
                if role == crate::media::Role::Looks {
                    std::fs::create_dir_all(&folders.screenshots).map_err(|e| format!("{}: {e}", folders.screenshots.display()))?;
                }
                // Long work: started, and read later with `media_job`. What it wrote and its
                // audit record are the backend's to note when it ends.
                if background && role == crate::media::Role::Writes {
                    let job = crate::media::Job {
                        tool: tool.clone(),
                        arguments: checked.arguments,
                        outputs: checked.outputs,
                        inputs: checked.inputs,
                        audit: json!({"tool": tool, "mode": mode, "fenced": fenced, "role": role.label()}),
                    };
                    let id = backend.media_start(&server, &job)?;
                    return Ok(crate::media::job_started(&id, &job));
                }
                // What runs, on the task's row, before the first word from the server: a media
                // tool may work for minutes. The server's own progress follows through the
                // backend (in the daemon `official::report_progress`).
                if role == crate::media::Role::Writes {
                    backend.event(AgentEvent::Progress { text: format!("media {tool}: started"), done: None, total: None });
                }
                let since = std::time::SystemTime::now();
                let mut result = backend.media_call(&server, &tool, &checked.arguments)?;
                let files = if role == crate::media::Role::Reads {
                    Vec::new()
                } else {
                    crate::media::written(&result, &checked.outputs, &checked.inputs, since)
                };
                for file in &files {
                    backend.event(AgentEvent::FileWritten { path: file.display().to_string() });
                }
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
                // A new file in the task's assets, never over one: allowed unless the task only reads.
                self.tool_allowed_as(backend, "narrate", "Narration", "narrate", &ToolEffect::Write, &json!({"name": args.name}))?;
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
                // A new file in the task's references: allowed unless the task only reads.
                self.tool_allowed(backend, "fetch_file", &ToolEffect::Write, &json!({"url": args.url, "name": args.name}))
                    .map_err(|r| r.told_with("Say which file you would use."))?;
                let dir = self.task.assets.join(crate::fetch::REFERENCES);
                let got = backend.fetch_file(&args, &dir)?;
                backend.event(AgentEvent::FileWritten { path: got.path.display().to_string() });
                Ok(json_text(&json!({
                    "path": got.path, "kind": got.kind, "bytes": got.bytes, "sources": dir.join(crate::fetch::SOURCES),
                    "note": "Open it in the app that edits it; say in your answer what you took from where.",
                })))
            }
            // Reading only: allowed in every mode, inside the workspace and the task's material.
            HubCall::GenerateImage { prompt, references, shape, name } => self.generate(backend, prompt, &references, shape, name),
            HubCall::ImageInfo { paths } => {
                let mut roots = vec![self.task.workspace.clone()];
                roots.extend(backend.material_folders());
                Ok(json_text(&crate::image_info::answer(&paths, &self.task.workdir, &roots)?))
            }
            HubCall::ImagesBatch(batch) => {
                let done = self.images_batch(backend, &batch)?;
                let answer = images_answer(&done);
                if done.done == 0 { Err(answer.to_string()) } else { Ok(compact_text(&answer)) }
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
                // A new file in the task's own folder: refused only when the task is read only.
                self.tool_allowed_as(
                    backend,
                    "captions_merge",
                    "Merging subtitles",
                    "captions_merge",
                    &ToolEffect::Write,
                    &json!({"name": args.name}),
                )
                .map_err(|r| match r {
                    Refused::Mode { mode: PermissionMode::Read, .. } => {
                        "Merging subtitles writes a file; this task is read only (permission mode \"Read only\"). Tell the user.".to_owned()
                    }
                    other => other.told(),
                })?;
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
                // It needs no app: decided like a media tool that writes new files into the task's
                // folders, and it reads what the media tools may read.
                let (_, folders) = self.media_scope(backend);
                let task = &self.task;
                let args = crate::transcript::args(&path, language.as_deref(), name.as_deref(), &[&task.workdir, &task.assets])?;
                let effect = if crate::transcript::inside(&args.source, &folders.readable) {
                    ToolEffect::Write
                } else {
                    ToolEffect::Fenced {
                        why: format!("{} is outside this task's folders and its material (see workspace_info)", args.source.display()),
                    }
                };
                let tool = crate::transcript::TOOL;
                self.tool_allowed_as(backend, tool, &format!("media tool `{tool}`"), tool, &effect, &json!({"path": args.source, "name": args.name}))
                    .map_err(|r| r.told_with("Nothing was transcribed; tell the user."))?;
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
            HubCall::Screenshot { app, view } => {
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
                *shot = Some((app, path.clone()));
                // The file stays whole; the answer carries a copy that fits.
                let mut answer = shot_result;
                match backend.reduce_png(Path::new(&path), &view, &self.limits) {
                    Ok(shown) => {
                        if answer.is_object() {
                            answer["shown"] = shown.shown();
                        }
                        let mut result = json_text(&answer);
                        result.content.push(image_content(&shown.png));
                        Ok(result)
                    }
                    Err(e) if view != ShotView::default() => Err(format!("{e} (the whole screenshot is saved: {path})")),
                    Err(e) => {
                        if answer.is_object() {
                            answer["note"] = json!(format!("The screenshot is saved, but it could not be shown here: {e}"));
                        }
                        Ok(json_text(&answer))
                    }
                }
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
            "generate_image" => {
                // One reference as a string is taken as a list of one.
                let references: Vec<String> = match args.get("references") {
                    Some(Value::String(one)) => vec![one.clone()],
                    Some(Value::Array(list)) => list.iter().filter_map(Value::as_str).map(str::to_owned).collect(),
                    _ => Vec::new(),
                };
                if references.len() > crate::generate::MAX_REFERENCES {
                    return Err(format!(
                        "`generate_image` takes at most {} references ({} given): pass the ones the picture must keep something from.",
                        crate::generate::MAX_REFERENCES,
                        references.len()
                    ));
                }
                HubCall::GenerateImage {
                    prompt: crate::generate::prompt(&need("prompt")?)?,
                    references,
                    shape: Shape::parse(text("size").as_deref().unwrap_or_default())?,
                    name: crate::generate::picture_name(text("name").as_deref())?,
                }
            }
            "app_commands" => HubCall::Commands { app: app()?, filter: text("filter") },
            "app_tools" => HubCall::Tools { app: app()?, filter: text("filter") },
            "app_tool" => {
                let app = app()?;
                let tool = need("tool")?;
                // The name as `app_tools` gives it, or as the tool list does (`<app>__<tool>`).
                let tool = tool.strip_prefix(&format!("{app}__")).unwrap_or(&tool).to_owned();
                let arguments = match args.get("arguments") {
                    None | Some(Value::Null) => json!({}),
                    Some(a) if a.is_object() => a.clone(),
                    Some(_) => return Err("`arguments` must be an object".into()),
                };
                HubCall::Official { app, tool, arguments }
            }
            "app_wait" => {
                let app = app()?;
                let job = match args.get("job") {
                    None | Some(Value::Null) => None,
                    Some(j) if j.is_string() || j.is_u64() => Some(j.clone()),
                    Some(_) => return Err("`job` must be the job's id (a number or a word)".into()),
                };
                // A relative path is one in the task folder.
                let path = text("path").filter(|p| !p.trim().is_empty()).map(|p| self.task.workdir.join(p));
                let timeout = match args.get("timeout_s") {
                    None | Some(Value::Null) => None,
                    Some(t) => match t.as_f64().filter(|s| s.is_finite() && *s > 0.0) {
                        Some(seconds) => Some(Duration::from_secs_f64(seconds.min(86_400.0))),
                        None => return Err("`timeout_s` must be a number of seconds above 0".into()),
                    },
                };
                HubCall::Wait { app, job, path, timeout }
            }
            "app_execute" => HubCall::Channel {
                app: app()?,
                method: "engine.execute".into(),
                params: json!({"command": need("command")?, "params": object("params")?}),
            },
            "app_call" => HubCall::Channel { app: app()?, method: need("method")?, params: object("params")? },
            "app_inspect" => HubCall::Channel { app: app()?, method: "ui.inspect".into(), params: json!({}) },
            "app_screenshot" => HubCall::Screenshot { app: app()?, view: shot_view(args)? },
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
            "images_batch" => {
                // One input as a string is taken as a list of one.
                let mut given = args.clone();
                if let Some(one) = args.get("inputs").and_then(Value::as_str) {
                    given["inputs"] = json!([one]);
                }
                let batch: craftcrew_proto::images::ImagesBatch = serde_json::from_value(given).map_err(|e| {
                    format!("`images_batch`: {e}. It takes `op` (convert, resize, develop or actions), `inputs` (a list of files or folders) and the operation's own arguments.")
                })?;
                batch.check().map_err(|e| format!("`images_batch`: {e}"))?;
                HubCall::ImagesBatch(batch)
            }
            "narration_voices" => HubCall::NarrationVoices {
                provider: text("provider").map(|p| parse_provider(&p)).transpose()?,
                language: text("language").filter(|l| !l.trim().is_empty()),
            },
            "captions_merge" => HubCall::CaptionsMerge(crate::captions::merge_args(args)?),
            crate::transcript::TOOL => HubCall::Transcribe { path: need("path")?, language: text("language"), name: text("name") },
            crate::media::TOOLS_TOOL => HubCall::MediaTools { tool: text("tool").map(|t| t.trim().to_owned()).filter(|t| !t.is_empty()) },
            crate::media::RUN_TOOL => {
                let background = match args.get("background") {
                    None | Some(Value::Null) => false,
                    Some(Value::Bool(b)) => *b,
                    Some(_) => return Err("`background` must be true or false".into()),
                };
                HubCall::MediaRun { tool: need("tool")?.trim().to_owned(), arguments: object("arguments")?, background }
            }
            crate::media::JOB_TOOL => {
                HubCall::MediaJob { id: need("id")?.trim().to_owned(), wait: crate::media::job_wait(args.get("wait_seconds"))? }
            }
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
                // One source: an app's active document, or a file (checked where it is run).
                let file = text("from_file").map(|f| f.trim().to_owned()).filter(|f| !f.is_empty());
                let (from, file, format) = match (args.get("from_app").is_some_and(|v| !v.is_null()), file) {
                    (true, Some(_)) => return Err("`transfer` takes `from_app` or `from_file`, not both".into()),
                    (false, None) => return Err("`transfer` needs a source: `from_app` (its active document) or `from_file` (a file)".into()),
                    (true, None) => (Some(mine("from_app")?), None, need("format")?),
                    (false, Some(file)) => {
                        let path = Path::new(&file);
                        let path = if path.is_absolute() { path.to_path_buf() } else { self.task.workdir.join(path) };
                        (None, Some(path.display().to_string()), String::new())
                    }
                };
                HubCall::Transfer(craftcrew_proto::ipc::TransferRequest {
                    from,
                    file,
                    to: mine("to_app")?,
                    format,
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

    /// The app runs with its channel: started if it does not run. One that runs without it is
    /// restarted with it: after the user's approval, or without asking for a task in Dangerous
    /// mode (unless `ask_before_restart_in_dangerous`), which writes what it did to the audit
    /// and to the task's events.
    pub(crate) fn ready(&self, backend: &mut dyn HubBackend, app: CraftApp) -> Result<(), String> {
        let status = backend.app_status(app)?;
        let name = app.display_name();
        match status.state {
            AppState::NotInstalled => Err(format!("{name} is not installed on this computer.")),
            AppState::NotRunning => {
                log::info!("hub: starting {name} with its channel for task {}", self.task.id);
                backend.start_app(app).map_err(|e| format!("{name} could not be started: {e}"))
            }
            // Dangerous mode asks nothing, here too. The quit is the regular one: an app with
            // unsaved changes asks the user and stays open, and the call fails rather than force it.
            AppState::RunningWithoutChannel if backend.mode(app).is_dangerous() && !backend.ask_before_restart_in_dangerous() => {
                log::warn!("hub: {name} is open without its channel: task {} (dangerous mode) restarts it without asking", self.task.id);
                let restarted = backend.restart_app(app);
                let details = json!({
                    "app": app,
                    "mode": PermissionMode::Dangerous,
                    "asked": false,
                    "why": "open without the control channel",
                    "result": if restarted.is_ok() { "ok" } else { "failed" },
                    "error": restarted.as_ref().err(),
                });
                backend.audit(APP_RESTART, &details);
                let text = match &restarted {
                    Ok(()) => format!(
                        "{name} was open without CraftCrew's control channel: restarted it with the channel, without asking (Dangerously skip permissions). It quit the regular way."
                    ),
                    Err(e) => format!(
                        "{name} was open without CraftCrew's control channel and could not be restarted with it (nothing was asked, nothing was forced): {e}"
                    ),
                };
                backend.event(AgentEvent::Progress { text, done: None, total: None });
                restarted.map_err(|e| {
                    format!(
                        "{name} is open without CraftCrew's control channel and could not be restarted with it: {e}. A task never quits an app by force: it may be asking the user about unsaved changes. It cannot be used in this task until the user answers in the app; tell the user."
                    )
                })
            }
            AppState::RunningWithoutChannel => {
                let ask = ApprovalAsk {
                    subject: app.into(),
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

    /// One batch on image files for the task, decided by its permission mode like a media tool
    /// that writes: refused in the Read only mode, new files in the task's own folder otherwise.
    /// An action list can run any command of the app, so it is asked for in the Standard mode,
    /// refused in Auto and allowed in Dangerous (which also reads outside the task's folders, as
    /// the media tools do; the results stay in the task's folder in every mode). The written
    /// files become events of the task. Also what the daemon runs for the user's own batch
    /// (`images.batch`) and for a recipe's `images` step.
    pub fn images_batch(
        &self,
        backend: &mut dyn HubBackend,
        batch: &craftcrew_proto::images::ImagesBatch,
    ) -> Result<craftcrew_proto::images::ImagesBatchDone, String> {
        batch.check()?;
        let (mode, folders) = self.media_scope(backend);
        let effect = if batch.op == craftcrew_proto::images::BatchOp::Actions {
            let why = format!("an action list can run any {} command, also one that writes elsewhere", batch.op.app().display_name());
            ToolEffect::Risky { why, risk: craftcrew_proto::Risk::Code }
        } else {
            ToolEffect::Write
        };
        // Asked about with the tool as the subject, in the batch's own words.
        let ask = ToolAsk {
            tool: "images_batch",
            what: "media tool `images_batch`",
            action: if matches!(effect, ToolEffect::Risky { .. }) { "images_batch.actions" } else { "images_batch" },
            effect: &effect,
            params: &json!(batch),
            question: Some(format!("{} (`images_batch`)", batch.summary())),
        };
        self.tool_decided(backend, &ask).map_err(|r| r.told_with("Nothing was done."))?;
        let roots = (mode != PermissionMode::Dangerous).then_some(folders.readable.as_slice());
        let done = backend.images_batch(batch, &folders.home, roots, &folders.results)?;
        for file in done.items.iter().filter_map(|i| i.output.as_ref()) {
            backend.event(AgentEvent::FileWritten { path: file.clone() });
        }
        Ok(done)
    }

    /// An app's reply as the answer's text, within the limits: data it sent as base64 goes into
    /// files in `<task>/replies/` (a PNG among them is shown, scaled to fit), and a reply longer
    /// than `reply_chars` is cut, with the whole of it saved there. `what` (the command or
    /// method) names the files.
    fn bounded(&self, backend: &mut dyn HubBackend, app: CraftApp, what: &str, mut reply: Value) -> ToolResult {
        let dir = self.task.workdir.join("replies");
        let stem = file_stem(app, what);
        let mut pictures = Vec::new();
        save_embedded(&mut reply, &dir, &stem, &mut pictures, &mut 0);
        let mut result = self.cut(&dir, &stem, "json", reply.to_string(), self.limits.reply_chars, || {
            serde_json::to_string_pretty(&reply).unwrap_or_else(|_| reply.to_string())
        });
        for picture in pictures.iter().take(SHOWN_PICTURES) {
            if let Ok(shown) = backend.reduce_png(picture, &ShotView::default(), &self.limits) {
                result.content.push(image_content(&shown.png));
            }
        }
        result
    }

    /// The result of an official tool within the limits: each text as [`Hub::bounded`] does it
    /// (together at most `reply_chars`), each picture scaled to fit, with the original saved.
    fn bounded_result(&self, backend: &mut dyn HubBackend, app: CraftApp, tool: &str, result: ToolResult) -> ToolResult {
        let dir = self.task.workdir.join("replies");
        let stem = file_stem(app, tool);
        let mut left = self.limits.reply_chars;
        let mut content = Vec::new();
        let mut shown_pictures = 0;
        for item in result.content {
            match item.get("type").and_then(Value::as_str) {
                Some("text") => {
                    let text = item.get("text").and_then(Value::as_str).unwrap_or_default();
                    // Most CLIs answer JSON as text: data in it goes into files, as from the channel.
                    let json = (text.len() >= EMBEDDED_MIN && text.trim_start().starts_with(['{', '[']))
                        .then(|| serde_json::from_str::<Value>(text).ok())
                        .flatten();
                    let mut pictures = Vec::new();
                    let (text, ext) = match json {
                        Some(mut value) => {
                            let mut saved = 0;
                            save_embedded(&mut value, &dir, &stem, &mut pictures, &mut saved);
                            (if saved > 0 { value.to_string() } else { text.to_owned() }, "json")
                        }
                        None => (text.to_owned(), "txt"),
                    };
                    let whole = text.clone();
                    let cut = self.cut(&dir, &stem, ext, text, left.max(CUT_FLOOR), || whole);
                    left = left
                        .saturating_sub(cut.content.iter().filter_map(|c| c.get("text").and_then(Value::as_str)).map(|t| t.chars().count()).sum());
                    content.extend(cut.content);
                    for picture in pictures {
                        if shown_pictures < SHOWN_PICTURES
                            && let Ok(shown) = backend.reduce_png(&picture, &ShotView::default(), &self.limits)
                        {
                            shown_pictures += 1;
                            content.push(image_content(&shown.png));
                        }
                    }
                }
                Some("image") => content.extend(self.bounded_image(backend, &dir, &stem, item)),
                _ => content.push(item),
            }
        }
        ToolResult { content, is_error: result.is_error }
    }

    /// A picture an official tool returned: as it is when it fits, else saved whole in `dir` and
    /// (a PNG) scaled to fit, with a line saying where the whole one is.
    fn bounded_image(&self, backend: &mut dyn HubBackend, dir: &Path, stem: &str, item: Value) -> Vec<Value> {
        let data = item.get("data").and_then(Value::as_str).unwrap_or_default();
        // Four characters of base64 are three bytes.
        if data.len() / 4 * 3 <= self.limits.shot_bytes {
            let fits = craftcrew_craft::control::base64_decode(data)
                .and_then(|bytes| craftcrew_craft::control::png_size(&bytes))
                .is_none_or(|(w, h)| w.max(h) <= self.limits.shot_side);
            if fits {
                return vec![item];
            }
        }
        let Some(bytes) = craftcrew_craft::control::base64_decode(data) else { return vec![item] };
        let ext = extension_of(&bytes);
        let saved = match save_new(dir, stem, ext, &bytes) {
            Ok(path) => path,
            Err(e) => {
                return vec![
                    json!({"type": "text", "text": format!("A picture of {} bytes was left out: it could not be saved ({e}).", bytes.len())}),
                ];
            }
        };
        match backend.reduce_png(&saved, &ShotView::default(), &self.limits) {
            Ok(shown) if ext == "png" => {
                let note =
                    json!({"picture": saved, "width": shown.full_width, "height": shown.full_height, "bytes": bytes.len(), "shown": shown.shown()});
                vec![json!({"type": "text", "text": note.to_string()}), image_content(&shown.png)]
            }
            _ => vec![json!({"type": "text", "text": json!({"picture": saved, "bytes": bytes.len(),
                "note": "Too large to show here; the picture is saved in this file."}).to_string()})],
        }
    }

    /// `text` as an answer of at most `limit` characters. A longer one is saved whole
    /// (`whole()`: the text to save) as `<dir>/NN-<stem>.<ext>`, and the answer is where it is,
    /// what it holds, and its beginning.
    fn cut(&self, dir: &Path, stem: &str, ext: &str, text: String, limit: usize, whole: impl FnOnce() -> String) -> ToolResult {
        // Bytes are at least characters: most replies are settled without counting.
        if text.len() <= limit {
            return ToolResult::text(text);
        }
        let chars = text.chars().count();
        if chars <= limit {
            return ToolResult::text(text);
        }
        let mut about = json!({"truncated": true, "chars": chars});
        match save_new(dir, stem, ext, whole().as_bytes()) {
            Ok(path) => {
                about["full"] = json!(path);
                about["note"] = json!(format!(
                    "The reply has {chars} characters, more than an answer carries ({limit}). Its beginning follows; all of it is in the file `full`. Read the part you need there, or ask for less (a filter, ids, a narrower command)."
                ));
            }
            Err(e) => {
                about["note"] = json!(format!(
                    "The reply has {chars} characters, more than an answer carries ({limit}), and it could not be saved ({e}). Its beginning follows; ask for less (a filter, ids, a narrower command)."
                ));
            }
        }
        if ext == "json"
            && let Ok(value) = serde_json::from_str::<Value>(&text)
        {
            about["holds"] = outline(&value);
        }
        let about = about.to_string();
        let room = limit.saturating_sub(about.chars().count() + 1);
        let head: String = text.chars().take(room).collect();
        let mut result = ToolResult::text(about);
        if !head.is_empty() {
            result.content.push(json!({"type": "text", "text": format!("{head}…")}));
        }
        result
    }

    /// The mode the media tools are decided in and the folders they work in: the strictest mode
    /// of the task's apps, as the agent itself gets (a task without apps: its own); the task's
    /// folders to write in, and with them the material and the workspace to read.
    fn media_scope(&self, backend: &mut dyn HubBackend) -> (PermissionMode, crate::media::Folders) {
        let mode = self.tool_mode(backend);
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

    /// The command an official tool named `cmd_<id with . as _>` runs, if the app's list has it.
    fn mirrored(&self, backend: &mut dyn HubBackend, app: CraftApp, tool: &str) -> Option<String> {
        let rest = tool.strip_prefix(MIRROR_PREFIX)?;
        let list = backend.commands(app, None).ok()?;
        list.commands.iter().find(|c| c.id.replace('.', "_") == rest).map(|c| c.id.clone())
    }

    /// The stored classification of command `id`, if the app's list has it.
    pub(crate) fn classification(&self, backend: &mut dyn HubBackend, app: CraftApp, id: &str) -> Option<Classification> {
        let list = backend.commands(app, None).ok()?;
        list.commands.iter().find(|c| c.id == id).map(Classification::from)
    }

    /// A click by coordinates or a key press is real input: what it does depends on what is on
    /// the screen. While the app's prompt about unsaved work is open it may be the answer that
    /// drops the work, so the app's state is read first and the input decided as that
    /// ([`Policy::input_over_dialog`]). Only where a risky action is asked about or refused
    /// (Standard, Auto); input that is risky by itself (Cmd+Q, a named "Don't Save") is decided
    /// with the call, and Escape only cancels.
    fn input_guard(&self, backend: &mut dyn HubBackend, app: CraftApp, key: &str, params: &Value) -> Result<(), String> {
        use craftcrew_craft::capabilities::{click_risk, is_click_call, is_key_call, key_cancels, key_risk, unsaved_dialog};
        let mode = backend.mode(app);
        if !matches!(mode, PermissionMode::Standard | PermissionMode::Auto) {
            return Ok(());
        }
        let blind = (is_key_call(key) && !key_cancels(params) && key_risk(params).is_none())
            || (is_click_call(key) && params.get("x").is_some() && click_risk(params).is_none());
        if !blind {
            return Ok(());
        }
        // An app that cannot say what it shows is not held up by that.
        let Ok(state) = backend.call(app, "ui.inspect", json!({}), true) else { return Ok(()) };
        let Some(dialog) = unsaved_dialog(&state) else { return Ok(()) };
        self.settle(backend, app, key, params, self.policy.input_over_dialog(mode, app, &dialog))
    }

    /// EffectCraft's `renderQueue.render` names no file: it writes what the queue's items say, so
    /// by the call alone it is risky ("render outputs are not checked"). Here they are checked:
    /// the queue is read, and when every item has an output and each is inside the task's own
    /// folders, the render is decided as a change (Standard does not ask, Auto does not refuse).
    /// `None`: not that command, a mode where it makes no difference, or not every output is
    /// known to be there; the call is then decided as it always was.
    fn render_in_the_task(&self, backend: &mut dyn HubBackend, app: CraftApp, key: &str) -> Option<Classification> {
        if app != CraftApp::EffectCraft || key != "renderQueue.render" {
            return None;
        }
        if !matches!(backend.mode(app), PermissionMode::Standard | PermissionMode::Auto) {
            return None;
        }
        let queue = backend.call(app, "engine.execute", json!({"command": "renderQueue.list", "params": {}}), true).ok()?;
        let outputs = queue_outputs(&queue)?;
        let task = &self.task;
        let mut own = vec![task.workdir.clone(), task.results.clone(), task.assets.clone(), task.exchange.clone()];
        own.extend(task.results_by_app.iter().map(|(_, dir)| dir.clone()));
        let own: Vec<PathBuf> = own.iter().map(|dir| crate::policy::resolve(&crate::policy::lexical(dir))).collect();
        let inside = |path: &PathBuf| {
            let real = crate::policy::resolve(&crate::policy::lexical(path));
            path.is_absolute() && own.iter().any(|dir| real.starts_with(dir))
        };
        outputs.iter().all(inside).then_some(Classification { kind: CommandKind::Modify, risk: None, note: None })
    }

    /// The folders inside the workspace an allowed call writes into, made before it is sent: an
    /// app does not make them, and "no such folder" was the most common failed call.
    fn make_folders(&self, app: CraftApp, call: &AppCall<'_>, class: Option<&Classification>) {
        for folder in self.policy.folders_needed(app, call, class) {
            if !folder.is_dir()
                && let Err(e) = std::fs::create_dir_all(&folder)
            {
                log::warn!("hub: the folder {} could not be made: {e}", folder.display());
            }
        }
    }

    /// The policy's decision for `method params` on `app`; `Ok(read_only)` when allowed. An
    /// allowed call's folders in the workspace are made ([`Hub::make_folders`]).
    pub(crate) fn allowed(
        &self,
        backend: &mut dyn HubBackend,
        app: CraftApp,
        method: &str,
        params: &Value,
        class: Option<&Classification>,
    ) -> Result<bool, String> {
        let mode = backend.mode(app);
        // As the policy decides it: a command by its id, whichever spelling it came in.
        let normalized = crate::policy::normalize(app, method, params).ok();
        let call = AppCall::new(method, params);
        let known = normalized.as_ref().map(|(m, p)| AppCall::new(m, p));
        let (key, step_params) = known.as_ref().unwrap_or(&call).command().unwrap_or((method, params));
        // A batch's steps as the app's list classifies them (with the user's reviews).
        let list = if crate::policy::batch_steps(step_params).is_empty() { None } else { backend.commands(app, None).ok() };
        let steps = |id: &str| list.as_ref().and_then(|l| l.commands.iter().find(|c| c.id == id)).map(Classification::from);
        self.input_guard(backend, app, key, step_params)?;
        // A render whose every output is in the task's own folders is a plain change.
        let checked = self.render_in_the_task(backend, app, key);
        let class = checked.as_ref().or(class);
        let read_only = match self.policy.decide_with(mode, app, &call, class, &steps) {
            Decision::Allow => {
                let kind = class.map_or_else(|| craftcrew_craft::capabilities::classify(app, key).kind, |c| c.kind);
                kind == CommandKind::Read
            }
            decision => {
                self.settle(backend, app, key, params, decision)?;
                false
            }
        };
        self.make_folders(app, &call, class);
        Ok(read_only)
    }

    /// A decision carried out: allowed, refused with the reason, or asked of the user (and
    /// waited for). `key` is what was decided (a command id or method).
    pub(crate) fn settle(&self, backend: &mut dyn HubBackend, app: CraftApp, key: &str, params: &Value, decision: Decision) -> Result<(), String> {
        let mode = backend.mode(app);
        self.settle_for(backend, &app.into(), mode, key, params, decision)
    }

    /// [`Hub::settle`] for any subject, decided in `mode`.
    fn settle_for(
        &self,
        backend: &mut dyn HubBackend,
        subject: &Subject,
        mode: PermissionMode,
        key: &str,
        params: &Value,
        decision: Decision,
    ) -> Result<(), String> {
        self.carry_out(backend, subject, mode, key, params, decision, None).map(drop).map_err(Refused::told)
    }

    /// A decision carried out for `subject`: allowed (with the approval's id when the user was
    /// asked and said yes), or why not. `question` is what the user is
    /// asked when the decision needs them; without one it is the wish of the risk for an app's
    /// command, and the policy's reason for anything else.
    #[allow(clippy::too_many_arguments)]
    fn carry_out(
        &self,
        backend: &mut dyn HubBackend,
        subject: &Subject,
        mode: PermissionMode,
        key: &str,
        params: &Value,
        decision: Decision,
        question: Option<&str>,
    ) -> Result<Option<i64>, Refused> {
        match decision {
            Decision::Allow => Ok(None),
            Decision::Deny { reason } => Err(Refused::Mode { mode, reason }),
            Decision::NeedsApproval { reason, risk } => {
                let wish = risk.map_or("do a risky action", craftcrew_proto::Risk::wish);
                // A command waiting for review is asked about as it is: which, and since when. So
                // is a hub tool's call: its reason says which file, which no command id does.
                let question = match (question, subject) {
                    (Some(own), _) => own.to_owned(),
                    (None, Subject::App(_)) if risk != Some(craftcrew_proto::Risk::Unreviewed) => format!("{wish} (`{key}`)"),
                    _ => reason.clone(),
                };
                // Who asks, when it is not the task's agent: the user sees which recipe run waits.
                let question = match &self.asker {
                    Some(who) => format!("{question} ({who})"),
                    None => question,
                };
                let agent = self.asker.is_none();
                let ask = ApprovalAsk { subject: subject.clone(), action: key.to_owned(), params: params.clone(), question };
                let (id, decision) = backend.ask_approval(&ask).map_err(Refused::NotAsked)?;
                match decision {
                    ApprovalDecision::Approved | ApprovalDecision::Always => Ok(Some(id)),
                    ApprovalDecision::Denied => Err(Refused::Denied { reason, id, agent }),
                    ApprovalDecision::TimedOut => Err(Refused::TimedOut { reason, id, agent }),
                }
            }
        }
    }

    /// The mode the hub tools that work without an app are decided in: the strictest of the
    /// task's apps, as the agent itself gets; of a task without apps, its own.
    pub(crate) fn tool_mode(&self, backend: &mut dyn HubBackend) -> PermissionMode {
        self.task.apps.iter().map(|a| backend.mode(*a)).min().unwrap_or_else(|| backend.task_mode())
    }

    /// The gate of a hub tool that works without an app (`narrate`, `fetch_file`, `transcribe`,
    /// `images_batch`, `generate_image`, …): the policy decides `effect` in the task's mode
    /// ([`Policy::tool`]) and the decision is carried out. `Ok(mode)` when the call may go on:
    /// allowed, or risky and approved by the user (asked with the tool as the subject, and
    /// waited for). `Err` says why not: refused by the mode, by the user, or not answered in
    /// time; `?` turns it into what the agent is told ([`Refused::told`]). `params` is what the
    /// user is shown with the question.
    ///
    /// Call it after the arguments are checked and before anything is written:
    /// `self.tool_allowed(backend, "transcribe", &ToolEffect::Write, &json!({"path": path}))?;`
    pub(crate) fn tool_allowed(
        &self,
        backend: &mut dyn HubBackend,
        tool: &str,
        effect: &ToolEffect,
        params: &Value,
    ) -> Result<PermissionMode, Refused> {
        self.tool_allowed_as(backend, tool, &format!("`{tool}`"), tool, effect, params)
    }

    /// [`Hub::tool_allowed`] with its own words: `what` names the tool in what the agent and the
    /// user are told ("Narration", "media tool `cut`"), and `action` is the kind of action an
    /// "always for this task" covers (`cut.overwrite`; a risk's name is added to it).
    pub(crate) fn tool_allowed_as(
        &self,
        backend: &mut dyn HubBackend,
        tool: &str,
        what: &str,
        action: &str,
        effect: &ToolEffect,
        params: &Value,
    ) -> Result<PermissionMode, Refused> {
        let key = match effect {
            ToolEffect::Risky { risk, .. } => format!("{action}.{risk}"),
            _ => action.to_owned(),
        };
        self.tool_decided(backend, &ToolAsk { tool, what, action: &key, effect, params, question: None })
    }

    /// The one place a call of a hub tool without an app is decided: [`Policy::tool`] in the
    /// task's mode ([`Hub::tool_mode`]), and the decision carried out with the tool as the
    /// approval's subject. `Ok(mode)` when the call may go on; [`Refused`] says why not, for a
    /// tool that tells the agent in its own words what was not done ([`Refused::told`] is the
    /// sentence every tool may use).
    pub(crate) fn tool_decided(&self, backend: &mut dyn HubBackend, ask: &ToolAsk<'_>) -> Result<PermissionMode, Refused> {
        self.tool_asked(backend, ask).map(|(mode, _)| mode)
    }

    /// [`Hub::tool_decided`], which also says whether the user was asked: with the mode, the id
    /// of the approval when the call goes on because the user allowed it (now, or "always for
    /// this task" before).
    pub(crate) fn tool_asked(&self, backend: &mut dyn HubBackend, ask: &ToolAsk<'_>) -> Result<(PermissionMode, Option<i64>), Refused> {
        let mode = self.tool_mode(backend);
        let decision = self.policy.tool(mode, ask.what, ask.effect);
        let approval = self.carry_out(backend, &Subject::tool(ask.tool), mode, ask.action, ask.params, decision, ask.question.as_deref())?;
        Ok((mode, approval))
    }
}

impl From<Refused> for String {
    fn from(refused: Refused) -> Self {
        refused.told()
    }
}

/// A call of a hub tool that works without an app, as [`Hub::tool_decided`] decides it.
pub(crate) struct ToolAsk<'a> {
    /// The tool: the approval's subject.
    pub tool: &'a str,
    /// The tool in what the agent and the user are told ("Narration", "media tool `cut`").
    pub what: &'a str,
    /// The approval's action, whole: what an "always for this task" covers (`cut.overwrite`,
    /// `images_batch.actions`, `generate_image`).
    pub action: &'a str,
    pub effect: &'a ToolEffect,
    /// What the user is shown with the question.
    pub params: &'a Value,
    /// The question in the tool's own words; `None`: the policy's reason.
    pub question: Option<String>,
}

/// Why a call did not go on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Refused {
    /// The task's permission mode does not allow it.
    Mode { mode: PermissionMode, reason: String },
    /// The user said no (approval `id`). `agent`: an agent reads the refusal (and is told what
    /// to do next), not a person ([`Hub::asking_for`]).
    Denied { reason: String, id: i64, agent: bool },
    /// The user was asked and no answer came in time (approval `id`).
    TimedOut { reason: String, id: i64, agent: bool },
    /// The user could not be asked at all (the task has ended, the daemon could not store it).
    NotAsked(String),
}

impl Refused {
    /// What the agent is told (also what `?` makes of it where a tool's error is text).
    pub(crate) fn told(self) -> String {
        match self {
            Self::Mode { mode, reason } => format!("Not allowed in mode \"{}\": {reason}", mode.label()),
            Self::Denied { reason, id, agent: true } => {
                format!("The user did not allow this ({reason}; request #{id}). It was NOT done; do not try it again in another way.")
            }
            Self::Denied { reason, id, agent: false } => format!("Not allowed by the user ({reason}; request #{id}). It was NOT done."),
            Self::TimedOut { reason, id, agent } => format!(
                "This needs the user's approval ({reason}), and no answer came in time (request #{id}). It was NOT done. {}",
                if agent {
                    "Continue with other work or tell the user what you need."
                } else {
                    "Run it again and answer the question, or change it so that it needs no approval."
                }
            ),
            Self::NotAsked(why) => why,
        }
    }

    /// [`Refused::told`], with `tail` after a refusal by the mode ("Nothing was done."): what
    /// the user refused or did not answer already says that it was not done.
    pub(crate) fn told_with(self, tail: &str) -> String {
        match self {
            Self::Mode { .. } => format!("{}. {tail}", self.told().trim_end_matches('.')),
            other => other.told(),
        }
    }
}

impl Hub {
    /// `generate_image`: refused in a read-only task and when generation is off; past the
    /// message's count the user is asked (Standard), it is refused (Auto) or it goes on
    /// (Dangerous); then the backend's generator makes the picture.
    fn generate(
        &self,
        backend: &mut dyn HubBackend,
        prompt: String,
        references: &[String],
        shape: Shape,
        name: String,
    ) -> Result<ToolResult, String> {
        // Decided as every hub tool without an app is (`Hub::tool_decided`), in the strictest mode
        // of the task's apps: a picture is a new file in the task's own folders, so it is refused
        // only when the task is read only. Past the message's count it is a risky call (below).
        let tool = crate::generate::ACTION;
        let what = format!("media tool `{tool}`");
        let writes = ToolAsk { tool, what: &what, action: tool, effect: &ToolEffect::Write, params: &json!({"name": name}), question: None };
        self.tool_decided(backend, &writes).map_err(|r| match r {
            Refused::Mode { mode, reason } => format!(
                "Not allowed in mode \"{}\": {reason}. generate_image makes a file and uses the user's plan allowance. No picture was made; \
                 tell the user what you would generate.",
                mode.label()
            ),
            other => other.told(),
        })?;
        let budget = backend.image_budget();
        if !budget.allowed {
            return Err("Generating pictures is turned off for this work (Options › Images in the window, or `images.generate` in the settings). \
                 No picture was made. Make it another way (render_html for a picture from code, fetch_file for a stock photo, the apps' own \
                 tools), or write the prompt for the user and tell them."
                .into());
        }
        let mut roots = vec![self.task.workdir.clone(), self.task.results.clone(), self.task.assets.clone(), self.task.exchange.clone()];
        roots.extend(backend.material_folders());
        let references = references.iter().map(|r| crate::generate::reference_path(r, &self.task.workdir, &roots)).collect::<Result<Vec<_>, _>>()?;
        let args = GenerateArgs { prompt, references, shape, name };

        // Past the count: asked in Standard, refused in Auto, never asked in Dangerous.
        let n = budget.made.saturating_add(1);
        let over = format!("this message has made {} of the {} pictures a message may make", budget.made, budget.max);
        if budget.made >= budget.max {
            let past = ToolEffect::Risky {
                why: format!("{over}, and each further one uses more of the user's plan allowance"),
                risk: craftcrew_proto::Risk::Outside,
            };
            // Asked with the tool as the subject, so a task without an app can ask too; "always
            // for this task" lifts the limit for the task.
            let ask = ToolAsk {
                tool,
                what: &what,
                action: tool,
                effect: &past,
                params: &json!({"n": n, "max": budget.max, "prompt": short(&args.prompt)}),
                question: Some(format!(
                    "make picture {n} of this message with the image generator (the limit is {} a message; each one uses your plan's allowance)",
                    budget.max
                )),
            };
            self.tool_decided(backend, &ask).map_err(|r| match r {
                Refused::Mode { mode, reason } => format!(
                    "Not allowed in mode \"{}\": {reason}. No picture was made. Work with the pictures you have, or tell the user which ones are \
                     still missing.",
                    mode.label()
                ),
                Refused::Denied { id, .. } => format!(
                    "The user did not allow one more picture ({over}; request #{id}). No picture was made; do not ask again in this \
                     message. Work with the pictures you have."
                ),
                Refused::TimedOut { id, .. } => format!(
                    "One more picture needs the user's approval ({over}), and no answer came in time (request #{id}). No picture was \
                     made. Go on with the pictures you have and tell the user which ones are missing."
                ),
                Refused::NotAsked(why) => why,
            })?;
        }

        // What runs, on the task's row, before the generator answers: a picture takes from some
        // twenty seconds to a few minutes.
        backend.event(AgentEvent::Progress {
            text: format!("generate_image {}: picture {n} of this message is being made", args.name),
            done: None,
            total: None,
        });
        let made = backend.generate_image(&args, &crate::layout::generated_dir(&self.task.assets))?;
        backend.event(AgentEvent::Generated {
            path: made.path.display().to_string(),
            prompt: args.prompt.clone(),
            generator: made.generator,
            width: made.width,
            height: made.height,
            n,
            max: budget.max,
            seconds: made.seconds,
        });
        backend.event(AgentEvent::FileWritten { path: made.path.display().to_string() });
        let left = budget.max.saturating_sub(n);
        let count = if left > 0 {
            format!("Picture {n} of this message; {left} more before the user is asked.")
        } else {
            format!("Picture {n} of this message: the limit of {} is reached, each further one needs the user's approval.", budget.max)
        };
        // The generator chooses its own pixels: the real size is what counts, and a picture that
        // did not come in the shape asked for is said to be so.
        let size = if args.shape.fits(made.width, made.height) {
            format!(
                "It is {} × {} px: the generator chooses its own size, so cut or scale it in the app when an exact size is needed.",
                made.width, made.height
            )
        } else {
            format!(
                "It is {} × {} px, NOT the {} picture that was asked for: crop it in the app, or make it again with the shape described in the prompt.",
                made.width,
                made.height,
                args.shape.as_str()
            )
        };
        let answer = json!({
            "path": made.path, "width": made.width, "height": made.height, "bytes": made.bytes, "format": made.format,
            "size_asked": args.shape.as_str(),
            "generator": made.generator, "seconds": made.seconds,
            "log": made.path.with_file_name(crate::generate::LOG),
            "made_in_this_message": n, "limit": budget.max,
            "note": format!("{count} {size} Look at it before you use it."),
        });
        let mut result = json_text(&answer);
        // The picture itself, so the agent sees what was made (a large one is opened from the path).
        if made.bytes <= RENDER_INLINE_MAX
            && let Ok(bytes) = std::fs::read(&made.path)
        {
            let mime = match made.format.as_str() {
                "jpeg" => "image/jpeg",
                "webp" => "image/webp",
                _ => "image/png",
            };
            result.content.push(json!({"type": "image", "data": base64(&bytes), "mimeType": mime}));
        }
        Ok(result)
    }
}

/// Most written files one `images_batch` answer lists (the failed ones: all of the first 50).
const BATCH_LISTED: usize = 100;

/// What `images_batch` answers: the counts, a row per written file (the first [`BATCH_LISTED`])
/// and every failed input with its reason.
fn images_answer(done: &craftcrew_proto::images::ImagesBatchDone) -> Value {
    let written: Vec<Value> = done
        .items
        .iter()
        .filter(|i| i.output.is_some())
        .take(BATCH_LISTED)
        .map(|i| json!({"input": i.input, "output": i.output, "width": i.width, "height": i.height, "bytes": i.bytes}))
        .collect();
    let failed: Vec<Value> = done.items.iter().filter(|i| i.output.is_none()).take(50).map(|i| json!({"input": i.input, "error": i.error})).collect();
    let mut answer = json!({
        "op": done.op, "out_dir": done.out_dir, "done": done.done, "failed": done.failed, "program": done.program,
        "files": written, "failed_files": failed,
    });
    let mut notes = Vec::new();
    if done.done > BATCH_LISTED {
        notes.push(format!("The first {BATCH_LISTED} of {} written files are listed; all are in out_dir.", done.done));
    }
    if let Some(log) = &done.error_log {
        answer["error_log"] = json!(log);
        notes.push(
            "Some inputs failed: the others are done. Say in your answer which failed and why; do not report the batch as complete.".to_owned(),
        );
    }
    if done.cancelled {
        notes.push("The batch was stopped before the end.".to_owned());
    }
    if done.done == 0 {
        notes.push("No file was written.".to_owned());
    }
    if !notes.is_empty() {
        answer["note"] = json!(notes.join(" "));
    }
    answer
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

/// What `app_tools` answers. Without a filter: the names by kind (the mirrors of single commands
/// only counted). With one: the tools whose name or description has any of its words, best match
/// first, with description and arguments for as many as fit ([`TOOLS_DETAIL`], `room` characters)
/// and the names of the rest. `listed`: the tools the tool list carries.
pub fn tools_answer(app: CraftApp, tools: &[Value], listed: &[Value], filter: Option<&str>, room: usize) -> Value {
    let name_of = |t: &Value| t.get("name").and_then(Value::as_str).map(str::to_owned);
    let prefix = format!("{app}__");
    let listed: Vec<String> = listed.iter().filter_map(name_of).map(|n| n.strip_prefix(&prefix).unwrap_or(&n).to_owned()).collect();
    let kind_of = |t: &Value, name: &str| -> &'static str {
        if COMMAND_TOOLS.contains(&name) || BATCH_TOOLS.contains(&name) || CHANNEL_TOOLS.contains(&name) || name.starts_with(MIRROR_PREFIX) {
            "as the command it runs"
        } else {
            craftcrew_craft::capabilities::classify_tool(t).kind.as_str()
        }
    };
    let how = format!(
        "Call a tool with app_tool {{\"app\": \"{app}\", \"tool\": <name>, \"arguments\": {{…}}}}; the ones in `listed` are also in the tool list as {app}__<name>."
    );
    let words: Vec<String> =
        filter.unwrap_or_default().split(|c: char| c.is_whitespace() || c == ',').filter(|w| !w.is_empty()).map(str::to_lowercase).collect();
    let mut answer = json!({"app": app, "total": tools.len(), "listed": listed});
    if words.is_empty() {
        let mut by: std::collections::BTreeMap<&str, Vec<&str>> = std::collections::BTreeMap::new();
        let mut mirrors = 0;
        for tool in tools {
            let Some(name) = tool.get("name").and_then(Value::as_str) else { continue };
            if name.starts_with(MIRROR_PREFIX) {
                mirrors += 1;
            } else {
                by.entry(kind_of(tool, name)).or_default().push(name);
            }
        }
        answer["names"] = json!(by);
        if mirrors > 0 {
            answer["command_tools"] = json!(format!(
                "{mirrors} more are single commands under a tool's name ({MIRROR_PREFIX}<command id with . as _>): run those with app_execute and the command's id (app_commands lists them)."
            ));
        }
        answer["note"] = json!(format!(
            "Only names, by kind. Call app_tools again with `filter` (one or more words, e.g. \"export render\") for the descriptions and arguments of up to {TOOLS_DETAIL} tools. {how}"
        ));
        return answer;
    }
    // Best first: a word in the name counts more than one in the description.
    let mut matching: Vec<(usize, &Value, &str)> = tools
        .iter()
        .filter_map(|tool| {
            let name = tool.get("name").and_then(Value::as_str)?;
            let lower = name.to_lowercase();
            let description = tool.get("description").and_then(Value::as_str).unwrap_or_default().to_lowercase();
            let score: usize = words.iter().map(|w| if lower.contains(w) { 2 } else { usize::from(description.contains(w)) }).sum();
            (score > 0).then_some((score, tool, name))
        })
        .collect();
    matching.sort_by_key(|(score, _, name)| (std::cmp::Reverse(*score), name.starts_with(MIRROR_PREFIX), official_rank(name)));
    answer["matching"] = json!(matching.len());
    let mut detailed = Vec::new();
    let mut more = Vec::new();
    // Room is left for the names of the rest and the note.
    let mut left = room.saturating_sub(2000).max(1000);
    for (_, tool, name) in matching {
        let mut v = json!({"name": name, "kind": kind_of(tool, name)});
        if let Some(risk) = craftcrew_craft::capabilities::classify_tool(tool).risk.filter(|_| v["kind"] == "risky") {
            v["risk"] = json!(risk.label());
        }
        if let Some(description) = tool.get("description").filter(|d| d.is_string()) {
            v["description"] = description.clone();
        }
        if let Some(schema) = tool.get("inputSchema") {
            v["arguments"] = schema.clone();
        }
        let size = v.to_string().chars().count();
        if detailed.len() < TOOLS_DETAIL && size <= left {
            left -= size;
            detailed.push(v);
        } else {
            more.push(name);
        }
    }
    answer["tools"] = json!(detailed);
    if !more.is_empty() {
        // The names of hundreds of matches would be the whole answer.
        let shown: Vec<&str> = more.iter().copied().take(200).collect();
        answer["more"] = json!(shown);
        answer["note"] = json!(format!(
            "`more` names {} matching tools not described here ({} in all): filter more narrowly to see them. {how}",
            shown.len(),
            more.len()
        ));
    } else {
        answer["note"] = json!(how);
    }
    answer
}

/// A base64 string shorter than this stays in the reply (a thumbnail hash, a small icon).
const EMBEDDED_MIN: usize = 2048;
/// At most this many files are made from one reply; what is left is cut with the text.
const EMBEDDED_MAX: usize = 16;
/// At most this many pictures saved from a reply are also shown.
const SHOWN_PICTURES: usize = 2;
/// A text of an official tool's result is never cut below this, however much came before it.
const CUT_FLOOR: usize = 2000;

/// `scale` and `region` of `app_screenshot`, checked.
fn shot_view(args: &Value) -> Result<ShotView, String> {
    let scale = match args.get("scale") {
        None | Some(Value::Null) => None,
        Some(v) => match v.as_f64() {
            Some(scale) if scale > 0.0 && scale <= 1.0 => Some(scale),
            _ => return Err(format!("`scale` {v} must be a number above 0 and at most 1 (1 = the screenshot's own pixels).")),
        },
    };
    let region = match args.get("region") {
        None | Some(Value::Null) => None,
        Some(v) => {
            let numbers: Option<Vec<u32>> = v.as_array().and_then(|a| a.iter().map(|n| n.as_u64().and_then(|n| u32::try_from(n).ok())).collect());
            match numbers.as_deref() {
                Some([x, y, w, h]) if *w > 0 && *h > 0 => Some([*x, *y, *w, *h]),
                _ => return Err(format!("`region` {v} must be [x, y, width, height] in the screenshot's pixels, with a width and height above 0.")),
            }
        }
    };
    Ok(ShotView { scale, region })
}

fn image_content(png: &[u8]) -> Value {
    json!({"type": "image", "data": base64(png), "mimeType": "image/png"})
}

/// `<app>-<what>` for a file name: letters, digits, `.`, `-` and `_` of `what`, at most 60.
fn file_stem(app: CraftApp, what: &str) -> String {
    let clean: String = what.chars().map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') { c } else { '_' }).take(60).collect();
    format!("{app}-{}", clean.trim_matches('.'))
}

/// `bytes` in a new file `<dir>/NN-<stem>.<ext>` (the folder is made).
fn save_new(dir: &Path, stem: &str, ext: &str, bytes: &[u8]) -> Result<PathBuf, String> {
    let path = reserve_file(dir, stem, ext)?;
    std::fs::write(&path, bytes).map_err(|e| {
        let _ = std::fs::remove_file(&path);
        format!("{}: {e}", path.display())
    })?;
    Ok(path)
}

/// What kind of file `bytes` is, by how it begins.
fn extension_of(bytes: &[u8]) -> &'static str {
    let starts = |magic: &[u8]| bytes.starts_with(magic);
    let at = |offset: usize, magic: &[u8]| bytes.get(offset..offset + magic.len()) == Some(magic);
    if starts(b"\x89PNG\r\n\x1a\n") {
        "png"
    } else if starts(b"\xff\xd8\xff") {
        "jpg"
    } else if starts(b"GIF8") {
        "gif"
    } else if starts(b"%PDF") {
        "pdf"
    } else if starts(b"RIFF") && at(8, b"WEBP") {
        "webp"
    } else if starts(b"RIFF") && at(8, b"WAVE") {
        "wav"
    } else if at(4, b"ftyp") {
        "mp4"
    } else if starts(b"PK\x03\x04") {
        "zip"
    } else if starts(b"<svg") || starts(b"<?xml") {
        "svg"
    } else {
        "bin"
    }
}

/// The base64 a string holds, when it is long and nothing but base64 (or a `data:` address).
fn embedded(text: &str) -> Option<Vec<u8>> {
    if text.len() < EMBEDDED_MIN {
        return None;
    }
    let data = match text.strip_prefix("data:") {
        Some(rest) => rest.split_once(";base64,")?.1,
        None => text,
    };
    let base64 = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'=' | b'\n' | b'\r');
    if !data.bytes().all(base64) {
        return None;
    }
    craftcrew_craft::control::base64_decode(data)
}

/// Every long base64 string in `value` written to a file `<dir>/NN-<stem>-<key>.<ext>` and
/// replaced by where it is; the PNGs among them are noted in `pictures`. A file that cannot be
/// written leaves its string where it was.
fn save_embedded(value: &mut Value, dir: &Path, stem: &str, pictures: &mut Vec<PathBuf>, saved: &mut usize) {
    fn walk(value: &mut Value, key: &str, dir: &Path, stem: &str, pictures: &mut Vec<PathBuf>, saved: &mut usize) {
        match value {
            Value::Object(map) => map.iter_mut().for_each(|(k, v)| walk(v, k, dir, stem, pictures, saved)),
            Value::Array(items) => items.iter_mut().for_each(|v| walk(v, key, dir, stem, pictures, saved)),
            Value::String(text) if *saved < EMBEDDED_MAX => {
                let Some(bytes) = embedded(text) else { return };
                let ext = extension_of(&bytes);
                let name: String = key.chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_')).take(24).collect();
                let stem = if name.is_empty() { stem.to_owned() } else { format!("{stem}-{name}") };
                match save_new(dir, &stem, ext, &bytes) {
                    Ok(path) => {
                        *saved += 1;
                        *value = json!(format!("[saved as a file: {} ({} bytes)]", path.display(), bytes.len()));
                        if ext == "png" {
                            pictures.push(path);
                        }
                    }
                    Err(e) => log::warn!("hub: data in a reply was not saved: {e}"),
                }
            }
            _ => {}
        }
    }
    walk(value, "", dir, stem, pictures, saved);
}

/// What a reply too long to show holds: its keys with the size of each value (two levels).
fn outline(value: &Value) -> Value {
    fn size(value: &Value, depth: usize) -> Value {
        match value {
            Value::Object(map) if depth > 0 && map.len() <= 40 => Value::Object(map.iter().map(|(k, v)| (k.clone(), size(v, depth - 1))).collect()),
            Value::Object(map) => json!(format!("object with {} keys", map.len())),
            Value::Array(items) => json!(format!("list of {}", items.len())),
            Value::String(text) if text.len() > 200 => json!(format!("text of {} characters", text.chars().count())),
            other => other.clone(),
        }
    }
    size(value, 2)
}

/// The file a `transfer` starts from, with links resolved: an existing file inside one of `roots`
/// (the workspace, the task's material). The error says which it is not.
fn transfer_source(file: &Path, roots: &[PathBuf]) -> Result<PathBuf, String> {
    let real = file.canonicalize().map_err(|_| format!("{}: there is no such file", file.display()))?;
    if !real.is_file() {
        return Err(format!("{}: not a file (a transfer moves one file)", file.display()));
    }
    let roots: Vec<PathBuf> = roots.iter().filter_map(|r| r.canonicalize().ok()).collect();
    if !roots.iter().any(|r| real.starts_with(r)) {
        return Err(format!(
            "{} is outside ~/CraftCrew and this task's material: `transfer` reads only files there. Copy it into the task folder first (fetch_file for a link).",
            file.display()
        ));
    }
    Ok(real)
}

/// The output file of every item of a render queue (`renderQueue.list`: `{items: [{output, …}]}`;
/// also a bare list, and `queue` / `renderQueue` for `items`, `path` / `outputPath` / `file` for
/// `output`). `None`: no items, or an item without an output: what the render writes is not known.
fn queue_outputs(queue: &Value) -> Option<Vec<PathBuf>> {
    let items = ["items", "queue", "renderQueue"].iter().find_map(|k| queue.get(*k).and_then(Value::as_array)).or_else(|| queue.as_array())?;
    if items.is_empty() {
        return None;
    }
    let output = |item: &Value| ["output", "path", "outputPath", "file"].iter().find_map(|k| item.get(*k).and_then(Value::as_str)).map(PathBuf::from);
    items.iter().map(output).collect()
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
    reserve_file(dir, app.as_str(), "png")
}

/// A new, empty `<dir>/NN-<stem>.<ext>` with the next number in the folder (made if missing).
fn reserve_file(dir: &Path, stem: &str, ext: &str) -> Result<PathBuf, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let taken = std::fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .filter_map(|e| e.ok())
        .filter_map(|e| e.file_name().to_str().and_then(|n| n.split('-').next()).and_then(|n| n.parse::<u32>().ok()))
        .max()
        .unwrap_or(0);
    for n in taken + 1..taken + 1000 {
        let path = dir.join(format!("{n:02}-{stem}.{ext}"));
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(_) => return Ok(path),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(format!("{}: {e}", path.display())),
        }
    }
    Err(format!("{}: no free number for a file", dir.display()))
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
                "app_tools",
                "app_tool",
                "app_wait",
                "app_inspect",
                "app_screenshot",
                "app_ui",
                "workspace_info",
                "render_html",
                "generate_image",
                "narrate",
                "narration_voices",
                "captions_merge",
                "transcribe",
                "fetch_file",
                "image_info",
                "images_batch",
                "transfer",
                "media_tools",
                "media_run",
                "media_job"
            ]
        );
        let tool = |name: &str| tools.iter().find(|t| t["name"] == name).unwrap();
        assert_eq!(tool("render_html")["inputSchema"]["required"], json!(["path", "width", "height"]));
        assert_eq!(tool("generate_image")["inputSchema"]["required"], json!(["prompt"]));
        assert_eq!(tool("generate_image")["inputSchema"]["properties"]["references"]["maxItems"], json!(crate::generate::MAX_REFERENCES));
        assert_eq!(tool("captions_merge")["inputSchema"]["required"], json!(["clips"]));
        assert_eq!(tool("captions_merge")["inputSchema"]["properties"]["clips"]["items"]["required"], json!(["srt", "at_s"]));
        assert_eq!(tool("fetch_file")["inputSchema"]["required"], json!(["url"]));
        assert_eq!(tool("image_info")["inputSchema"]["required"], json!(["paths"]));
        assert_eq!(tool("image_info")["annotations"]["readOnlyHint"], json!(true));
        assert_eq!(tool("images_batch")["inputSchema"]["required"], json!(["op", "inputs"]));
        assert_eq!(tool("transfer")["inputSchema"]["properties"]["to_app"]["enum"], json!(["vectorcraft", "filmcraft"]));
        assert_eq!(tool("narrate")["inputSchema"]["required"], json!(["text"]));
        assert_eq!(tool("narration_voices")["annotations"]["readOnlyHint"], json!(true));
        assert_eq!(tool("app_execute")["inputSchema"]["properties"]["app"]["enum"], json!(["vectorcraft", "filmcraft"]));
        assert_eq!(tool("app_tool")["inputSchema"]["required"], json!(["app", "tool"]));
        assert_eq!(tool("app_tools")["annotations"]["readOnlyHint"], json!(true));
        assert!(tool("app_commands")["description"].as_str().unwrap().contains("Call it before working"));
        assert_eq!(tool("transcribe")["inputSchema"]["required"], json!(["path"]));
        assert_eq!(tool("transcribe")["annotations"]["readOnlyHint"], json!(false));
    }

    #[test]
    fn a_media_task_makes_pictures_and_voice_overs_without_an_app() {
        let names: Vec<String> = tool_definitions_for(&[], true).iter().filter_map(|t| t["name"].as_str().map(str::to_owned)).collect();
        for tool in MEDIA_TASK_TOOLS.iter().chain(&["media_run", "image_info"]) {
            assert!(names.iter().any(|n| n == tool), "{tool}: {names:?}");
        }
        assert!(!names.iter().any(|n| n.starts_with("app_") || n == "transfer"), "{names:?}");
    }

    #[test]
    fn no_apps_no_app_tools() {
        let names: Vec<String> = tool_definitions(&[]).iter().filter_map(|t| t["name"].as_str().map(str::to_owned)).collect();
        // Speech to text, reading image files, batch work on them and the media tools need no app.
        assert_eq!(names, ["apps_list", "workspace_info", "transcribe", "image_info", "images_batch", "media_tools", "media_run", "media_job"]);
    }

    /// A backend where the task's app is open without its control channel (opened from the
    /// Dock): it records what the hub asked, restarted, audited and reported.
    struct OpenedFromTheDock {
        mode: PermissionMode,
        ask_in_dangerous: bool,
        answer: ApprovalDecision,
        quits: Result<(), String>,
        asked: Vec<ApprovalAsk>,
        restarted: Vec<CraftApp>,
        audits: Vec<(String, Value)>,
        events: Vec<AgentEvent>,
    }

    impl OpenedFromTheDock {
        fn new(mode: PermissionMode) -> Self {
            Self {
                mode,
                ask_in_dangerous: false,
                answer: ApprovalDecision::Approved,
                quits: Ok(()),
                asked: vec![],
                restarted: vec![],
                audits: vec![],
                events: vec![],
            }
        }
    }

    impl HubBackend for OpenedFromTheDock {
        fn mode(&self, _: CraftApp) -> PermissionMode {
            self.mode
        }
        fn app_status(&mut self, app: CraftApp) -> Result<AppStatus, String> {
            Ok(AppStatus {
                app,
                state: AppState::RunningWithoutChannel,
                installed: true,
                path: Some("/Applications/X.app".into()),
                version: Some("1.0.0".into()),
                running: true,
                pid: Some(1),
                control_port: None,
                channel: craftcrew_proto::ipc::ChannelState::NoAnswer,
                cli_version: None,
                cli_matches: None,
                problem: None,
                started_by_craftcrew: false,
                source: craftcrew_proto::AppSource::Release,
                commit: None,
            })
        }
        fn start_app(&mut self, _: CraftApp) -> Result<(), String> {
            Err("it runs already".into())
        }
        fn call(&mut self, _: CraftApp, _: &str, _: Value, _: bool) -> Result<Value, String> {
            Err("no channel".into())
        }
        fn commands(&mut self, _: CraftApp, _: Option<&str>) -> Result<AppCommands, String> {
            Err("no channel".into())
        }
        fn screenshot(&mut self, _: CraftApp, _: &Path) -> Result<Value, String> {
            Err("no channel".into())
        }
        fn ask_approval(&mut self, ask: &ApprovalAsk) -> Result<(i64, ApprovalDecision), String> {
            self.asked.push(ask.clone());
            Ok((7, self.answer))
        }
        fn restart_app(&mut self, app: CraftApp) -> Result<(), String> {
            self.restarted.push(app);
            self.quits.clone()
        }
        fn ask_before_restart_in_dangerous(&self) -> bool {
            self.ask_in_dangerous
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
            Ok(vec![])
        }
        fn audit(&mut self, action: &str, details: &Value) {
            self.audits.push((action.to_owned(), details.clone()));
        }
    }

    /// An app opened without its channel: Dangerous mode restarts it without asking and says so
    /// in the audit and in the task's events; every other mode asks, as before.
    #[test]
    fn dangerous_mode_restarts_an_app_without_asking_and_the_others_ask() {
        let app = CraftApp::PhotoCraft;
        let hub = Hub::new(task(&[app], Path::new("/w/tasks/t")));

        let mut b = OpenedFromTheDock::new(PermissionMode::Dangerous);
        hub.ready(&mut b, app).unwrap();
        assert!(b.asked.is_empty(), "nothing is asked: {:?}", b.asked);
        assert_eq!(b.restarted, [app]);
        assert_eq!(
            b.audits,
            [(
                "app_restart".to_owned(),
                json!({"app": "photocraft", "mode": "dangerous", "asked": false, "why": "open without the control channel", "result": "ok", "error": null})
            )]
        );
        assert_eq!(
            b.events,
            [AgentEvent::Progress {
                text: "PhotoCraft was open without CraftCrew's control channel: restarted it with the channel, without asking (Dangerously skip permissions). It quit the regular way."
                    .into(),
                done: None,
                total: None
            }]
        );

        // The other modes ask as before, and restart only after a yes; no row of this kind
        // (the approval is in the audit by itself).
        for mode in [PermissionMode::Standard, PermissionMode::Auto, PermissionMode::Read] {
            let mut b = OpenedFromTheDock::new(mode);
            hub.ready(&mut b, app).unwrap();
            assert_eq!(b.asked.len(), 1, "{mode}");
            assert_eq!((b.asked[0].action.as_str(), b.asked[0].subject.app()), ("apps.restart", Some(app)), "{mode}");
            assert!(b.asked[0].question.starts_with("restart the app with the control channel"), "{mode}");
            assert_eq!((b.restarted.as_slice(), b.audits.len(), b.events.len()), (&[app][..], 0, 0), "{mode}");

            let mut denied = OpenedFromTheDock { answer: ApprovalDecision::Denied, ..OpenedFromTheDock::new(mode) };
            let e = hub.ready(&mut denied, app).unwrap_err();
            assert!(e.contains("the user did not allow restarting it (request #7)"), "{mode}: {e}");
            assert!(denied.restarted.is_empty(), "{mode}");
            let mut late = OpenedFromTheDock { answer: ApprovalDecision::TimedOut, ..OpenedFromTheDock::new(mode) };
            assert!(hub.ready(&mut late, app).unwrap_err().contains("none came in time (request #7). It was not restarted."), "{mode}");
            assert!(late.restarted.is_empty(), "{mode}");
        }
    }

    /// With `ask_before_restart_in_dangerous` a task in Dangerous mode asks too. And the quit is
    /// never forced: an app that stays open (it asks about unsaved changes) is an error the agent
    /// reads, with the audit row and the event saying it was tried.
    #[test]
    fn dangerous_mode_asks_before_a_restart_when_the_setting_says_so_and_never_forces_a_quit() {
        let app = CraftApp::PhotoCraft;
        let hub = Hub::new(task(&[app], Path::new("/w/tasks/t")));
        let mut asks = OpenedFromTheDock { ask_in_dangerous: true, ..OpenedFromTheDock::new(PermissionMode::Dangerous) };
        hub.ready(&mut asks, app).unwrap();
        assert_eq!((asks.asked.len(), asks.restarted.as_slice(), asks.audits.len()), (1, &[app][..], 0));
        let mut denied =
            OpenedFromTheDock { ask_in_dangerous: true, answer: ApprovalDecision::Denied, ..OpenedFromTheDock::new(PermissionMode::Dangerous) };
        assert!(hub.ready(&mut denied, app).is_err());
        assert!(denied.restarted.is_empty());

        let mut open = OpenedFromTheDock {
            quits: Err("PhotoCraft is still running: it may be asking about unsaved changes".into()),
            ..OpenedFromTheDock::new(PermissionMode::Dangerous)
        };
        let e = hub.ready(&mut open, app).unwrap_err();
        assert!(
            e.starts_with("PhotoCraft is open without CraftCrew's control channel and could not be restarted with it: PhotoCraft is still running")
                && e.contains("A task never quits an app by force"),
            "{e}"
        );
        assert_eq!(open.restarted, [app], "tried once, the regular way");
        assert_eq!(
            (open.audits[0].0.as_str(), &open.audits[0].1["result"], &open.audits[0].1["asked"]),
            ("app_restart", &json!("failed"), &json!(false))
        );
        assert!(
            matches!(&open.events[0], AgentEvent::Progress { text, .. } if text.contains("could not be restarted with it (nothing was asked, nothing was forced)"))
        );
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
            media: false,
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
        // A file instead of an app's document: one source, a relative path from the task folder.
        let file = |args: Value| match hub.parse("transfer", &args) {
            Ok(HubCall::Transfer(t)) => Ok((t.from, t.file, t.format)),
            Ok(_) => Err("not a transfer".to_owned()),
            Err(e) => Err(e),
        };
        assert_eq!(
            file(json!({"from_file": "assets/references/hero.png", "to_app": "vectorcraft", "as": "place"})),
            Ok((None, Some("/w/tasks/t/assets/references/hero.png".to_owned()), String::new()))
        );
        assert_eq!(file(json!({"from_file": "/w/x.svg", "to_app": "vectorcraft", "as": "open"})).unwrap().1.as_deref(), Some("/w/x.svg"));
        assert!(
            file(json!({"from_file": "/w/x.svg", "from_app": "vectorcraft", "format": "svg", "to_app": "vectorcraft", "as": "open"}))
                .unwrap_err()
                .contains("not both")
        );
        assert!(file(json!({"to_app": "vectorcraft", "as": "open"})).unwrap_err().contains("needs a source"));
        assert!(file(json!({"from_app": "vectorcraft", "to_app": "vectorcraft", "as": "open"})).unwrap_err().contains("`format`"));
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
                cli_matches: None,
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

    /// A backend with one running app: it records what reached the app and what the user was
    /// asked (and says no), and offers official tools that run commands.
    struct Recording {
        mode: PermissionMode,
        sent: Vec<(String, Value)>,
        asked: Vec<String>,
        official: Vec<(String, Value)>,
        /// What the app answers (default `{"ok": true}`) and what an official tool returns.
        reply: Option<Value>,
        official_result: Option<ToolResult>,
        /// The PNG `ui.screenshot` writes.
        shot: Option<Vec<u8>>,
        /// The official server's tools instead of the five that run commands.
        tools: Option<Vec<Value>>,
        /// What `app_wait` asked to follow: the job, the file, for how long.
        waited: Vec<(Option<Value>, Option<PathBuf>, Option<Duration>)>,
    }

    impl Recording {
        fn new(mode: PermissionMode) -> Self {
            Self { mode, sent: vec![], asked: vec![], official: vec![], reply: None, official_result: None, shot: None, tools: None, waited: vec![] }
        }
    }

    impl HubBackend for Recording {
        fn mode(&self, _: CraftApp) -> PermissionMode {
            self.mode
        }
        fn app_status(&mut self, app: CraftApp) -> Result<AppStatus, String> {
            Ok(AppStatus {
                app,
                state: AppState::RunningWithChannel,
                installed: true,
                path: Some("/Applications/X.app".into()),
                version: Some("1.0.0".into()),
                running: true,
                pid: Some(1),
                control_port: Some(7979),
                channel: craftcrew_proto::ipc::ChannelState::Responds,
                cli_version: Some("1.0.0".into()),
                cli_matches: None,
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
            Ok(self.reply.clone().unwrap_or_else(|| json!({"ok": true})))
        }
        fn wait(&mut self, _: CraftApp, job: Option<&Value>, path: Option<&Path>, limit: Option<Duration>) -> Result<Value, String> {
            self.waited.push((job.cloned(), path.map(Path::to_path_buf), limit));
            Ok(self.reply.clone().unwrap_or_else(|| json!({"state": "done"})))
        }
        fn commands(&mut self, app: CraftApp, _: Option<&str>) -> Result<AppCommands, String> {
            let mut waiting = command("layer.purgeAll", "Purge All", "risky");
            waiting.risk = Some(craftcrew_proto::Risk::Unreviewed);
            waiting.note = Some("new in 1.0.0 and not reviewed yet".into());
            let commands =
                vec![command("file.new", "New", "modify"), command("layers.list", "Layers", "read"), command("sheet.wipe", "Wipe", "risky"), waiting];
            Ok(AppCommands { app, version: "1.0.0".into(), fetched_at: 0, total: commands.len(), commands })
        }
        fn screenshot(&mut self, _: CraftApp, out: &Path) -> Result<Value, String> {
            let png = self.shot.clone().ok_or("no window")?;
            std::fs::write(out, &png).map_err(|e| e.to_string())?;
            let (width, height) = craftcrew_craft::control::png_size(&png).ok_or("not a PNG")?;
            Ok(json!({"path": out, "width": width, "height": height, "bytes": png.len()}))
        }
        fn ask_approval(&mut self, ask: &ApprovalAsk) -> Result<(i64, ApprovalDecision), String> {
            self.asked.push(ask.action.clone());
            Ok((self.asked.len() as i64, ApprovalDecision::Denied))
        }
        fn restart_app(&mut self, _: CraftApp) -> Result<(), String> {
            Err("no restarts here".into())
        }
        fn event(&mut self, _: AgentEvent) {}
        fn official_tools(&mut self, _: CraftApp) -> Official {
            if let Some(tools) = &self.tools {
                return Official::Tools(tools.clone());
            }
            let tool = |name: &str| json!({"name": name, "description": "", "inputSchema": {"type": "object"}});
            Official::Tools(["execute", "execute_command", "ui_menu_invoke", "control_call", "batch"].into_iter().map(tool).collect())
        }
        fn official_call(&mut self, _: CraftApp, tool: &str, arguments: &Value) -> Result<ToolResult, String> {
            self.official.push((tool.to_owned(), arguments.clone()));
            Ok(self.official_result.clone().unwrap_or_else(|| ToolResult::text("done")))
        }
        fn headless_app(&self, _: CraftApp) -> bool {
            false
        }
        fn narrate(&mut self, _: &NarrateArgs, _: &Path) -> Result<Said, String> {
            Err("no narrator".into())
        }
        fn narration_voices(&mut self, _: Option<TtsProvider>, _: Option<&str>) -> Result<Vec<TtsVoice>, String> {
            Ok(vec![])
        }
    }

    /// A server shaped like LightCraft's: 17 tools of its own (one of them 7.5 KB), then one tool
    /// per command, `count` in all.
    fn large_server(count: usize) -> Vec<Value> {
        let own = [
            "command_list",
            "command_run",
            "command_batch",
            "doc_inspect",
            "render_preview",
            "list_commands",
            "run_command",
            "import",
            "query_photos",
            "select_photos",
            "list_controls",
            "get_develop",
            "set_develop",
            "apply_preset",
            "crop",
            "render_photo",
            "export",
        ];
        let tool = |name: String, chars: usize, read: bool| {
            json!({"name": name, "description": format!("{name}. {}", "x".repeat(chars)), "inputSchema": {"type": "object", "additionalProperties": true},
                   "annotations": {"readOnlyHint": read, "destructiveHint": !read}})
        };
        let mirrors = ["layers.list", "file.new", "sheet.wipe", "layer.purgeAll"].map(|id| format!("cmd_{}", id.replace('.', "_")));
        own.iter()
            .map(|n| tool((*n).to_owned(), if *n == "export" { 7300 } else { 900 }, matches!(*n, "doc_inspect" | "query_photos" | "get_develop")))
            .chain(mirrors.into_iter().map(|n| tool(n, 450, false)))
            .chain((0..count).map(|i| tool(format!("cmd_library_action{i}"), 450, false)))
            .take(count)
            .collect()
    }

    #[test]
    fn the_tool_list_carries_a_ranked_few_official_tools() {
        let hub = Hub::new(task(&[CraftApp::LightCraft], Path::new("/w/tasks/t")));
        let mut backend = Recording::new(PermissionMode::Standard);
        let server = large_server(400);
        assert!(serde_json::to_string(&server).unwrap().len() > 200_000);
        backend.tools = Some(server.clone());
        let tools = hub.tools(&mut backend);
        let size = serde_json::to_string(&tools).unwrap().len();
        assert!(size < 40_000, "the whole tool list: {size}");
        let official: Vec<&Value> = tools.iter().filter(|t| t["name"].as_str().unwrap().starts_with("lightcraft__")).collect();
        let names: Vec<&str> = official.iter().map(|t| t["name"].as_str().unwrap().trim_start_matches("lightcraft__")).collect();
        // The app's own tools, the kinds in turn (one that inspects, opens, saves, reads, changes, …);
        // `export` with its description cut; no tool that CraftCrew's own repeat, no mirror of a command.
        assert_eq!(
            names,
            [
                "doc_inspect",
                "import",
                "export",
                "query_photos",
                "select_photos",
                "crop",
                "render_preview",
                "list_controls",
                "set_develop",
                "render_photo",
                "get_develop",
                "apply_preset"
            ]
        );
        assert!(official.iter().map(|t| t.to_string().len()).sum::<usize>() <= 16_000);
        assert!(official[0]["description"].as_str().unwrap().starts_with("[LightCraft, official lightcraft-cli] doc_inspect."));
        let export = official[2]["description"].as_str().unwrap();
        assert!(export.chars().count() < 1600 && export.ends_with("… (cut: app_tools with filter \"export\" gives all of it)"), "{}", export.len());

        // Nothing but mirrors: none is listed.
        backend.tools = Some(server.iter().filter(|t| t["name"].as_str().unwrap().starts_with("cmd_")).cloned().collect());
        assert!(!hub.tools(&mut backend).iter().any(|t| t["name"].as_str().unwrap().starts_with("lightcraft__")));
        // Two hundred tools of the app's own, each with 5 KB of arguments (PdfCraft): as many as fit in the bytes.
        backend.tools = Some(
            (0..200).map(|i| json!({"name": format!("doc_action{i}"), "inputSchema": {"type": "object", "description": "y".repeat(5000)}})).collect(),
        );
        let official: Vec<Value> = hub.tools(&mut backend).into_iter().filter(|t| t["name"].as_str().unwrap().starts_with("lightcraft__")).collect();
        assert_eq!(official.len(), 3);
        // Other limits, from the settings.
        let hub =
            Hub::new(task(&[CraftApp::LightCraft], Path::new("/w/tasks/t"))).with_limits(HubLimits { official_tools: 2, ..HubLimits::default() });
        backend.tools = Some(server.clone());
        let listed = official_short_list(CraftApp::LightCraft, &server, hub.limits());
        assert_eq!(listed.iter().map(|t| t["name"].as_str().unwrap()).collect::<Vec<_>>(), ["lightcraft__doc_inspect", "lightcraft__import"]);
        let none = HubLimits { official_tools: 0, ..HubLimits::default() };
        assert!(official_short_list(CraftApp::LightCraft, &server, &none).is_empty());
        // A small server is listed whole, the tools CraftCrew's own repeat last.
        let small: Vec<Value> =
            ["command_list", "command_run", "ui_inspect", "ui_screenshot", "open_file"].iter().map(|n| json!({"name": n})).collect();
        let listed = official_short_list(CraftApp::VectorCraft, &small, &HubLimits::default());
        assert_eq!(
            listed.iter().map(|t| t["name"].as_str().unwrap()).collect::<Vec<_>>(),
            [
                "vectorcraft__open_file",
                "vectorcraft__ui_inspect",
                "vectorcraft__ui_screenshot",
                "vectorcraft__command_list",
                "vectorcraft__command_run"
            ]
        );
        // A large server's document tools before the tools of its parts, the kinds in turn.
        let names = [
            "link_open",
            "ocr_status",
            "doc_set_info",
            "doc_info",
            "doc_open",
            "page_render",
            "doc_save",
            "doc_list",
            "text_font_import",
            "doc_close",
        ];
        let pdf: Vec<Value> = names.iter().map(|n| json!({"name": n})).collect();
        let listed = official_short_list(CraftApp::PdfCraft, &pdf, &HubLimits { official_tools: 6, ..HubLimits::default() });
        assert_eq!(
            listed.iter().map(|t| t["name"].as_str().unwrap().trim_start_matches("pdfcraft__")).collect::<Vec<_>>(),
            ["doc_info", "doc_open", "doc_save", "doc_list", "doc_close", "doc_set_info"]
        );
    }

    #[test]
    fn app_tools_names_every_official_tool_and_describes_the_ones_asked_for() {
        let hub = Hub::new(task(&[CraftApp::LightCraft], Path::new("/w/tasks/t")));
        let mut backend = Recording::new(PermissionMode::Read);
        backend.tools = Some(large_server(400));
        let r = hub.call(&mut backend, "app_tools", &json!({"app": "lightcraft"}));
        assert!(!r.is_error, "{}", text_of(&r));
        assert!(text_of(&r).len() < 3000, "{}", text_of(&r).len());
        let all: Value = serde_json::from_str(&text_of(&r)).unwrap();
        assert_eq!(all["total"], 400);
        assert_eq!(all["listed"].as_array().unwrap().len(), 12);
        assert_eq!(
            all["names"]["read"],
            json!(["command_list", "doc_inspect", "render_preview", "list_commands", "query_photos", "list_controls", "get_develop"])
        );
        assert_eq!(all["names"]["as the command it runs"], json!(["command_run", "command_batch", "run_command"]));
        assert!(all["names"]["risky"].as_array().unwrap().contains(&json!("export")));
        assert!(
            all["command_tools"].as_str().unwrap().starts_with("383 more are single commands under a tool's name (cmd_<command id with . as _>)")
        );
        assert!(all["note"].as_str().unwrap().contains("app_tool {\"app\": \"lightcraft\", \"tool\": <name>"));

        // With a filter: descriptions and arguments, the best match first.
        let r = hub.call(&mut backend, "app_tools", &json!({"app": "lightcraft", "filter": "develop preset"}));
        let found: Value = serde_json::from_str(&text_of(&r)).unwrap();
        assert_eq!(found["matching"], 3);
        let names: Vec<&str> = found["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
        assert_eq!(names, ["get_develop", "set_develop", "apply_preset"]);
        assert_eq!(found["tools"][0]["kind"], "read");
        assert_eq!(found["tools"][1]["arguments"], json!({"type": "object", "additionalProperties": true}));
        assert!(found["tools"][1]["description"].as_str().unwrap().starts_with("set_develop. xxx"));
        // Hundreds match: twenty are described, the rest named, and the answer still fits.
        let r = hub.call(&mut backend, "app_tools", &json!({"app": "lightcraft", "filter": "library"}));
        assert!(text_of(&r).chars().count() <= 30_000, "{}", text_of(&r).len());
        let many: Value = serde_json::from_str(&text_of(&r)).unwrap();
        assert_eq!(
            (many["matching"].as_u64(), many["tools"].as_array().unwrap().len(), many["more"].as_array().unwrap().len()),
            (Some(379), 20, 200)
        );
        assert!(many["note"].as_str().unwrap().contains("200 matching tools not described here (359 in all)"));
        assert_eq!(many["tools"][0]["kind"], "as the command it runs");
        // The 7.5 KB one alone.
        let r = hub.call(&mut backend, "app_tools", &json!({"app": "lightcraft", "filter": "export"}));
        let one: Value = serde_json::from_str(&text_of(&r)).unwrap();
        assert_eq!((one["tools"][0]["name"].as_str(), one["tools"][0]["risk"].as_str()), (Some("export"), Some("writes over an existing file")));
        // Nothing was sent to the app or asked of the user for any of this.
        assert!(backend.official.is_empty() && backend.asked.is_empty() && backend.sent.is_empty());
        // No official server: said.
        let mut none = Narrating::new(PermissionMode::Standard);
        let hub = Hub::new(task(&[CraftApp::VectorCraft], Path::new("/w/tasks/t")));
        let r = hub.call(&mut none, "app_tools", &json!({"app": "vectorcraft"}));
        assert!(r.is_error && text_of(&r).contains("vectorcraft-cli is not installed"), "{}", text_of(&r));
    }

    /// `app_tool` reaches every tool of the server, listed or not, and each call is decided
    /// first: by what the tool is, or as the command it runs.
    #[test]
    fn every_official_tool_is_called_through_app_tool_and_decided() {
        let hub = Hub::new(task(&[CraftApp::LightCraft], Path::new("/w/tasks/t")));
        let server = large_server(400);
        let name = |t: &Value| t["name"].as_str().unwrap().to_owned();
        // What each one runs as, for the tools that run a command.
        let arguments = |tool: &str| match tool {
            "command_run" => json!({"id": "file.new"}),
            "run_command" => json!({"command": "file.new"}),
            "command_batch" => json!({"steps": [{"command": "file.new"}]}),
            _ => json!({}),
        };
        // Read only: what reads goes through, everything else is refused before it is sent.
        let mut backend = Recording::new(PermissionMode::Read);
        backend.tools = Some(server.clone());
        let reads =
            ["command_list", "doc_inspect", "render_preview", "list_commands", "query_photos", "list_controls", "get_develop", "cmd_layers_list"];
        for tool in server.iter().map(name) {
            let r = hub.call(&mut backend, "app_tool", &json!({"app": "lightcraft", "tool": tool, "arguments": arguments(&tool)}));
            assert_eq!(!r.is_error, reads.contains(&tool.as_str()), "{tool} in read mode: {}", text_of(&r));
        }
        assert_eq!(backend.official.iter().map(|(t, _)| t.as_str()).collect::<Vec<_>>(), reads);
        assert!(backend.asked.is_empty());

        // Standard: every tool reaches the server, but for the risky ones, which ask first: the
        // save-like `export`, and the mirrors of the commands the app's list marks risky.
        let mut backend = Recording::new(PermissionMode::Standard);
        backend.tools = Some(server.clone());
        let asks = ["export", "cmd_sheet_wipe", "cmd_layer_purgeAll"];
        for tool in server.iter().map(name) {
            let r = hub.call(&mut backend, "app_tool", &json!({"app": "lightcraft", "tool": tool, "arguments": arguments(&tool)}));
            assert_eq!(r.is_error, asks.contains(&tool.as_str()), "{tool} in standard mode: {}", text_of(&r));
        }
        assert_eq!(backend.official.len(), 400 - asks.len());
        assert_eq!(backend.asked, ["export", "sheet.wipe", "layer.purgeAll"], "a mirror is asked about as its command");

        // The name as the tool list gives it works too, and the direct name of a tool that is not listed.
        let r = hub.call(&mut backend, "app_tool", &json!({"app": "lightcraft", "tool": "lightcraft__crop", "arguments": {"ratio": "4:5"}}));
        assert!(!r.is_error, "{}", text_of(&r));
        assert_eq!(backend.official.last(), Some(&("crop".to_owned(), json!({"ratio": "4:5"}))));
        assert!(!hub.call(&mut backend, "lightcraft__cmd_library_action7", &json!({})).is_error);
        // Checked first.
        for (args, why) in [
            (json!({"app": "lightcraft"}), "`app_tool` needs `tool`"),
            (json!({"app": "lightcraft", "tool": "crop", "arguments": [1]}), "`arguments` must be an object"),
            (json!({"app": "lightcraft", "tool": "nope"}), "has no tool `nope` (app_tools lists them)"),
            (json!({"app": "filmcraft", "tool": "crop"}), "not one of this task's apps"),
        ] {
            let r = hub.call(&mut backend, "app_tool", &args);
            assert!(r.is_error && text_of(&r).contains(why), "{args}: {}", text_of(&r));
        }
    }

    /// The smallest PNG there is: one pixel (its bytes are only looked at as far as the header).
    fn png_header(width: u32, height: u32) -> Vec<u8> {
        let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        png.extend_from_slice(&width.to_be_bytes());
        png.extend_from_slice(&height.to_be_bytes());
        png.extend_from_slice(&[8, 6, 0, 0, 0]);
        png
    }

    fn texts(r: &ToolResult) -> Vec<&str> {
        r.content.iter().filter_map(|c| c.get("text").and_then(Value::as_str)).collect()
    }

    /// The folder a call writes into is made before the call goes out, when it is in the
    /// workspace and the call is allowed; outside the workspace nothing is made.
    #[test]
    fn the_folder_of_a_write_in_the_workspace_is_made_first() {
        let tmp = tempfile::tempdir().unwrap();
        let (workspace, outside) = (tmp.path().join("CraftCrew"), tmp.path().join("Desktop"));
        std::fs::create_dir_all(&workspace).unwrap();
        std::fs::create_dir_all(&outside).unwrap();
        let mut t = task(&[CraftApp::VectorCraft], &workspace.join("tasks/t"));
        t.workspace.clone_from(&workspace);
        let hub = Hub::new(t);
        let mut backend = Recording::new(PermissionMode::Standard);
        let export = |path: &Path| json!({"app": "vectorcraft", "command": "document.export", "params": {"path": path, "format": "png"}});

        let inside = workspace.join("tasks/t/a/b/c.png");
        assert!(!hub.call(&mut backend, "app_execute", &export(&inside)).is_error);
        assert!(workspace.join("tasks/t/a/b").is_dir(), "the file's folder, not the file");
        assert!(!inside.exists());
        // A folder the command writes into; a batch's steps; a screenshot to a path.
        let frames = workspace.join("tasks/t/frames");
        assert!(
            !hub.call(&mut backend, "app_execute", &json!({"app": "vectorcraft", "command": "export.slices", "params": {"outDir": frames}})).is_error
        );
        assert!(frames.is_dir());
        let batch = json!({"app": "vectorcraft", "command": "command.batch", "params": {"commands": [
            {"command": "shape.rect", "params": {}},
            {"command": "document.export", "params": {"path": workspace.join("tasks/t/batch/one.svg")}}]}});
        assert!(!hub.call(&mut backend, "app_execute", &batch).is_error);
        assert!(workspace.join("tasks/t/batch").is_dir());
        let shot = json!({"app": "vectorcraft", "method": "ui.render", "params": {"path": workspace.join("tasks/t/renders/page.png")}});
        assert!(!hub.call(&mut backend, "app_call", &shot).is_error);
        assert!(workspace.join("tasks/t/renders").is_dir());
        // Reading a file makes nothing.
        let open = json!({"app": "vectorcraft", "command": "file.open", "params": {"path": workspace.join("tasks/t/missing/logo.svg")}});
        assert!(!hub.call(&mut backend, "app_execute", &open).is_error);
        assert!(!workspace.join("tasks/t/missing").exists());

        // Outside the workspace: sent as before, and no folder is made.
        let elsewhere = outside.join("new/poster.png");
        assert!(!hub.call(&mut backend, "app_execute", &export(&elsewhere)).is_error);
        assert!(!outside.join("new").exists());
        assert_eq!(backend.sent.len(), 6);

        // A call that is refused makes nothing either.
        let mut read_only = Recording::new(PermissionMode::Read);
        let refused = hub.call(&mut read_only, "app_execute", &export(&workspace.join("tasks/t/refused/c.png")));
        assert!(refused.is_error && !workspace.join("tasks/t/refused").exists());
    }

    /// A click by coordinates or a key press while the app asks about unsaved work is asked
    /// about (Standard) or refused (Auto); Escape and Dangerous go through; nothing is looked
    /// up for other calls.
    #[test]
    fn real_input_over_the_prompt_about_unsaved_work() {
        let tmp = tempfile::tempdir().unwrap();
        let hub = Hub::new(task(&[CraftApp::VectorCraft], tmp.path()));
        let click = json!({"app": "vectorcraft", "action": "click", "x": 420, "y": 300});
        let enter = json!({"app": "vectorcraft", "action": "key", "key": "Enter"});
        let methods = |b: &Recording| b.sent.iter().map(|(m, _)| m.clone()).collect::<Vec<_>>();

        // Nothing is open: the state is read, then the input goes out.
        let mut backend = Recording::new(PermissionMode::Standard);
        assert!(!hub.call(&mut backend, "app_ui", &click).is_error);
        assert_eq!(methods(&backend), ["ui.inspect", "ui.click"]);
        assert!(backend.asked.is_empty());

        // The prompt is open.
        let mut backend = Recording::new(PermissionMode::Standard);
        backend.reply = Some(json!({"dialog": "saveChanges", "document": {"dirty": true}}));
        for input in [&click, &enter] {
            let r = hub.call(&mut backend, "app_ui", input);
            assert!(r.is_error && texts(&r)[0].contains("the prompt about unsaved changes (`saveChanges`) is open"), "{:?}", texts(&r));
        }
        assert_eq!(backend.asked, ["ui.click", "ui.key"]);
        assert_eq!(methods(&backend), ["ui.inspect", "ui.inspect"], "nothing reached the app but the look");
        // Escape cancels the prompt, a command and a named button are decided as themselves.
        assert!(!hub.call(&mut backend, "app_ui", &json!({"app": "vectorcraft", "action": "key", "key": "Escape"})).is_error);
        assert!(!hub.call(&mut backend, "app_execute", &json!({"app": "vectorcraft", "command": "shape.rect", "params": {"x": 1}})).is_error);
        assert_eq!(methods(&backend)[2..], ["ui.key", "engine.execute"]);
        let quit = hub.call(&mut backend, "app_ui", &json!({"app": "vectorcraft", "action": "key", "key": "q", "modifiers": ["cmd"]}));
        assert!(quit.is_error && texts(&quit)[0].contains("`ui.key` quits the app"), "{:?}", texts(&quit));
        assert_eq!(backend.sent.len(), 4, "Cmd+Q is asked about as it is, without a look");

        let mut auto = Recording::new(PermissionMode::Auto);
        auto.reply = Some(json!({"dialogs": [{"id": "discard", "kind": "unsavedChanges"}]}));
        let r = hub.call(&mut auto, "app_ui", &click);
        assert!(r.is_error && texts(&r)[0].contains("in Auto mode risky actions are denied without asking"), "{:?}", texts(&r));
        assert!(auto.asked.is_empty());

        let mut dangerous = Recording::new(PermissionMode::Dangerous);
        dangerous.reply = Some(json!({"dialog": "saveChanges"}));
        assert!(!hub.call(&mut dangerous, "app_ui", &click).is_error);
        assert_eq!(methods(&dangerous), ["ui.click"], "nothing is checked in Dangerous");
    }

    /// An EffectCraft render writes what its queue says. With every output in the task's own
    /// folders it is a change like an export there; with one elsewhere, or a queue that does not
    /// say, it is asked about (Standard) or refused (Auto) as before.
    #[test]
    fn a_render_into_the_tasks_folders_is_not_asked_about() {
        let tmp = tempfile::tempdir().unwrap();
        let workdir = tmp.path().join("CraftCrew/tasks/t");
        std::fs::create_dir_all(&workdir).unwrap();
        let mut t = task(&[CraftApp::EffectCraft], &workdir);
        t.workspace = tmp.path().join("CraftCrew");
        let hub = Hub::new(t);
        let render = json!({"app": "effectcraft", "command": "renderQueue.render", "params": {}});
        let methods = |b: &Recording| b.sent.iter().map(|(m, p)| p["command"].as_str().unwrap_or(m).to_owned()).collect::<Vec<_>>();
        let inside = json!({"rendering": false, "items": [
            {"index": 1, "output": workdir.join("renders/spot.mp4"), "status": "queued"},
            {"index": 2, "output": workdir.join("renders/spot-alpha.mov"), "status": "queued"}]});
        let outside = json!({"items": [{"index": 1, "output": workdir.join("a.mp4")}, {"index": 2, "output": tmp.path().join("Desktop/b.mp4")}]});

        for mode in [PermissionMode::Standard, PermissionMode::Auto] {
            let mut backend = Recording::new(mode);
            backend.reply = Some(inside.clone());
            let r = hub.call(&mut backend, "app_execute", &render);
            assert!(!r.is_error, "{mode}: {:?}", texts(&r));
            assert!(backend.asked.is_empty(), "{mode}");
            assert_eq!(methods(&backend), ["renderQueue.list", "renderQueue.render"], "{mode}");
        }
        // One output outside the task's folders; no items; an item that names no file; a link out.
        std::os::unix::fs::symlink(tmp.path(), workdir.join("out")).unwrap();
        let linked = json!({"items": [{"output": workdir.join("out/b.mp4")}]});
        for queue in [outside, json!({"items": []}), json!({"items": [{"index": 1, "status": "queued"}]}), json!({"ok": true}), linked] {
            let mut backend = Recording::new(PermissionMode::Standard);
            backend.reply = Some(queue.clone());
            let r = hub.call(&mut backend, "app_execute", &render);
            assert!(r.is_error && texts(&r)[0].contains("The user did not allow this"), "{queue}: {:?}", texts(&r));
            assert_eq!(backend.asked, ["renderQueue.render"], "{queue}");
            assert_eq!(methods(&backend), ["renderQueue.list"], "{queue}: the render was not sent");
            let mut auto = Recording::new(PermissionMode::Auto);
            auto.reply = Some(queue.clone());
            let r = hub.call(&mut auto, "app_execute", &render);
            assert!(r.is_error && texts(&r)[0].contains("render outputs are not checked"), "{queue}: {:?}", texts(&r));
        }
        // Dangerous asks nothing and looks at nothing; Read refuses without looking.
        let mut dangerous = Recording::new(PermissionMode::Dangerous);
        assert!(!hub.call(&mut dangerous, "app_execute", &render).is_error);
        assert_eq!(methods(&dangerous), ["renderQueue.render"]);
        let mut read = Recording::new(PermissionMode::Read);
        assert!(hub.call(&mut read, "app_execute", &render).is_error && read.sent.is_empty());
        // Another app's command of that name is not EffectCraft's queue.
        assert_eq!(queue_outputs(&json!([{"path": "/a.mp4"}])), Some(vec![PathBuf::from("/a.mp4")]));
    }

    /// `app_wait` only asks: it runs in every mode, sends nothing to the app, and hands the job,
    /// the file and the time to the backend.
    #[test]
    fn app_wait_follows_a_job_or_a_file_and_changes_nothing() {
        let tmp = tempfile::tempdir().unwrap();
        let hub = Hub::new(task(&[CraftApp::FilmCraft], tmp.path()));
        let mut backend = Recording::new(PermissionMode::Read);
        backend.reply = Some(json!({"command": "file.exportMedia", "path": "/out/film.mp4"}));
        let r = hub.call(&mut backend, "app_wait", &json!({"app": "filmcraft", "job": 3, "path": "out/film.mp4", "timeout_s": 90.5}));
        assert!(!r.is_error, "{:?}", texts(&r));
        assert!(texts(&r)[0].contains("\"path\":\"/out/film.mp4\""), "{:?}", texts(&r));
        // A relative path is one in the task folder.
        assert_eq!(backend.waited, [(Some(json!(3)), Some(tmp.path().join("out/film.mp4")), Some(Duration::from_millis(90_500)))]);
        assert!(backend.sent.is_empty() && backend.asked.is_empty(), "{:?}", backend.sent);

        // A job named by a word, no file, as long as jobs are followed.
        assert!(!hub.call(&mut backend, "app_wait", &json!({"app": "filmcraft", "job": "export-7"})).is_error);
        assert_eq!(backend.waited[1], (Some(json!("export-7")), None, None));
        // The render queue: neither.
        assert!(!hub.call(&mut backend, "app_wait", &json!({"app": "filmcraft"})).is_error);
        assert_eq!(backend.waited[2], (None, None, None));

        for (args, why) in [
            (json!({"app": "filmcraft", "job": {"id": 3}}), "`job` must be the job's id"),
            (json!({"app": "filmcraft", "job": 3, "timeout_s": 0}), "`timeout_s` must be a number of seconds above 0"),
            (json!({"app": "filmcraft", "job": 3, "timeout_s": "soon"}), "`timeout_s` must be a number of seconds above 0"),
            (json!({"app": "effectcraft", "job": 3}), "not one of this task's apps"),
        ] {
            let r = hub.call(&mut backend, "app_wait", &args);
            assert!(r.is_error && texts(&r)[0].contains(why), "{args}: {:?}", texts(&r));
        }
        assert_eq!(backend.waited.len(), 3);
        let tools = tool_definitions(&[CraftApp::FilmCraft]);
        let wait = tools.iter().find(|t| t["name"] == "app_wait").unwrap();
        assert_eq!((wait["inputSchema"]["required"].clone(), wait["annotations"]["readOnlyHint"].as_bool()), (json!(["app"]), Some(true)));
        assert!(INSTRUCTIONS.contains("never pass \"wait\": true") && INSTRUCTIONS.contains("app_wait"));
    }

    #[test]
    fn a_long_reply_is_cut_and_saved_whole() {
        let tmp = tempfile::tempdir().unwrap();
        let hub = Hub::new(task(&[CraftApp::VectorCraft], tmp.path()));
        let mut backend = Recording::new(PermissionMode::Standard);
        // A megabyte of UI state.
        let layers: Vec<Value> =
            (0..14_000).map(|n| json!({"id": n, "name": format!("Layer {n} — a rectangle with a long name"), "visible": true})).collect();
        let reply = json!({"documents": [{"title": "Poster", "layers": layers}], "tool": "select"});
        assert!(reply.to_string().len() > 1_000_000);
        backend.reply = Some(reply.clone());
        let r = hub.call(&mut backend, "app_inspect", &json!({"app": "vectorcraft"}));
        assert!(!r.is_error);
        let parts = texts(&r);
        let chars: usize = parts.iter().map(|t| t.chars().count()).sum();
        assert!(chars <= 30_000, "{chars}");
        assert!(chars > 29_000, "the room is used: {chars}");
        let about: Value = serde_json::from_str(parts[0]).unwrap();
        assert_eq!(about["truncated"], true);
        assert_eq!(about["chars"].as_u64(), Some(reply.to_string().chars().count() as u64));
        assert_eq!(about["holds"], json!({"documents": "list of 1", "tool": "select"}));
        assert!(about["note"].as_str().unwrap().contains("all of it is in the file `full`"));
        let full = PathBuf::from(about["full"].as_str().unwrap());
        assert_eq!(full, tmp.path().join("replies/01-vectorcraft-ui.inspect.json"));
        assert_eq!(serde_json::from_str::<Value>(&std::fs::read_to_string(&full).unwrap()).unwrap(), reply, "the whole reply is in the file");
        assert!(parts[1].starts_with("{\"documents\":[{") && parts[1].ends_with('…'), "its beginning follows");
        // The next one gets the next number; a short reply is given as it is, on one line, and saves nothing.
        let r = hub.call(&mut backend, "app_execute", &json!({"app": "vectorcraft", "command": "layers.list"}));
        assert!(texts(&r)[0].contains("replies/02-vectorcraft-layers.list.json"), "{}", texts(&r)[0]);
        backend.reply = Some(json!({"layers": [1, 2, 3]}));
        let r = hub.call(&mut backend, "app_execute", &json!({"app": "vectorcraft", "command": "layers.list"}));
        assert_eq!(texts(&r), ["{\"layers\":[1,2,3]}"]);
        assert_eq!(std::fs::read_dir(tmp.path().join("replies")).unwrap().count(), 2);
        // Other limits.
        let hub = Hub::new(task(&[CraftApp::VectorCraft], tmp.path())).with_limits(HubLimits { reply_chars: 2_000, ..HubLimits::default() });
        backend.reply = Some(reply);
        let r = hub.call(&mut backend, "app_inspect", &json!({"app": "vectorcraft"}));
        assert!(texts(&r).iter().map(|t| t.chars().count()).sum::<usize>() <= 2_000);
    }

    #[test]
    fn data_in_a_reply_goes_into_a_file() {
        let tmp = tempfile::tempdir().unwrap();
        let hub = Hub::new(task(&[CraftApp::PhotoCraft], tmp.path()));
        let mut backend = Recording::new(PermissionMode::Standard);
        // `ui.screenshot` without a path: the PNG comes back as base64.
        let mut png = png_header(640, 480);
        png.extend(std::iter::repeat_n(7u8, 300_000));
        let pdf: Vec<u8> = b"%PDF-1.7 ".iter().copied().chain(std::iter::repeat_n(b'x', 5000)).collect();
        backend.reply = Some(json!({"base64": base64(&png), "mime": "image/png", "width": 640, "height": 480,
            "pages": [{"data": format!("data:application/pdf;base64,{}", base64(&pdf))}], "thumb": base64(b"tiny"), "name": "A".repeat(5000) + " b"}));
        let r = hub.call(&mut backend, "app_call", &json!({"app": "photocraft", "method": "ui.screenshot"}));
        assert!(!r.is_error);
        let answer: Value = serde_json::from_str(texts(&r)[0]).unwrap();
        let shot = tmp.path().join("replies/01-photocraft-ui.screenshot-base64.png");
        assert_eq!(answer["base64"], format!("[saved as a file: {} ({} bytes)]", shot.display(), png.len()));
        assert_eq!(std::fs::read(&shot).unwrap(), png);
        let page = tmp.path().join("replies/02-photocraft-ui.screenshot-data.pdf");
        assert_eq!(std::fs::read(&page).unwrap(), pdf);
        assert!(answer["pages"][0]["data"].as_str().unwrap().contains("02-photocraft-ui.screenshot-data.pdf"));
        // A short string and a long text that is not base64 stay.
        assert_eq!(answer["thumb"], base64(b"tiny"));
        assert_eq!(answer["name"].as_str().unwrap().len(), 5002);
        assert!(texts(&r)[0].len() < 6000, "{}", texts(&r)[0].len());
        // The PNG is shown too.
        let images: Vec<&Value> = r.content.iter().filter(|c| c["type"] == "image").collect();
        assert_eq!(images.len(), 1);
        assert_eq!(images[0]["data"], base64(&png));
    }

    #[test]
    fn a_screenshot_is_saved_whole_and_shown_as_the_backend_reduces_it() {
        /// A backend whose pictures come back at half size.
        struct Halving(Recording, Vec<ShotView>);
        impl HubBackend for Halving {
            fn mode(&self, app: CraftApp) -> PermissionMode {
                self.0.mode(app)
            }
            fn app_status(&mut self, app: CraftApp) -> Result<AppStatus, String> {
                self.0.app_status(app)
            }
            fn start_app(&mut self, app: CraftApp) -> Result<(), String> {
                self.0.start_app(app)
            }
            fn call(&mut self, app: CraftApp, method: &str, params: Value, read: bool) -> Result<Value, String> {
                self.0.call(app, method, params, read)
            }
            fn commands(&mut self, app: CraftApp, filter: Option<&str>) -> Result<AppCommands, String> {
                self.0.commands(app, filter)
            }
            fn screenshot(&mut self, app: CraftApp, out: &Path) -> Result<Value, String> {
                self.0.screenshot(app, out)
            }
            fn ask_approval(&mut self, ask: &ApprovalAsk) -> Result<(i64, ApprovalDecision), String> {
                self.0.ask_approval(ask)
            }
            fn restart_app(&mut self, app: CraftApp) -> Result<(), String> {
                self.0.restart_app(app)
            }
            fn event(&mut self, event: AgentEvent) {
                self.0.event(event);
            }
            fn official_tools(&mut self, app: CraftApp) -> Official {
                self.0.official_tools(app)
            }
            fn official_call(&mut self, app: CraftApp, tool: &str, arguments: &Value) -> Result<ToolResult, String> {
                self.0.official_call(app, tool, arguments)
            }
            fn headless_app(&self, _: CraftApp) -> bool {
                false
            }
            fn narrate(&mut self, req: &NarrateArgs, out_dir: &Path) -> Result<Said, String> {
                self.0.narrate(req, out_dir)
            }
            fn narration_voices(&mut self, provider: Option<TtsProvider>, language: Option<&str>) -> Result<Vec<TtsVoice>, String> {
                self.0.narration_voices(provider, language)
            }
            fn reduce_png(&mut self, full: &Path, view: &ShotView, limits: &HubLimits) -> Result<Reduced, String> {
                self.1.push(*view);
                let (w, h) = craftcrew_craft::control::png_size(&std::fs::read(full).map_err(|e| e.to_string())?).ok_or("not a PNG")?;
                if view.region.is_some_and(|[x, ..]| x >= w) {
                    return Err("`region` is outside the picture".into());
                }
                assert_eq!((limits.shot_side, limits.shot_bytes), (1568, 400_000));
                Ok(Reduced { png: png_header(w / 2, h / 2), width: w / 2, height: h / 2, full_width: w, full_height: h, x: 0, y: 0, scale: 0.5 })
            }
        }
        let tmp = tempfile::tempdir().unwrap();
        // The task folder is in the workspace, as it always is: the screenshot's file is not "outside".
        let hub = Hub::new(HubTask { workspace: tmp.path().into(), ..task(&[CraftApp::VectorCraft], tmp.path()) });
        let mut inner = Recording::new(PermissionMode::Read);
        let full = png_header(3024, 1694);
        inner.shot = Some(full.clone());
        let mut backend = Halving(inner, vec![]);
        let r = hub.call(&mut backend, "app_screenshot", &json!({"app": "vectorcraft"}));
        assert!(!r.is_error, "{}", text_of(&r));
        let answer: Value = serde_json::from_str(&text_of(&r)).unwrap();
        let saved = tmp.path().join("screenshots/01-vectorcraft.png");
        assert_eq!(answer["path"], saved.display().to_string());
        assert_eq!((answer["width"].as_u64(), answer["height"].as_u64()), (Some(3024), Some(1694)));
        assert_eq!(std::fs::read(&saved).unwrap(), full, "the file is the whole screenshot");
        assert_eq!(
            (answer["shown"]["width"].as_u64(), answer["shown"]["height"].as_u64(), answer["shown"]["scale"].as_f64()),
            (Some(1512), Some(847), Some(0.5))
        );
        assert!(answer["shown"]["note"].as_str().unwrap().contains("ix / scale"));
        let image = r.content.iter().find(|c| c["type"] == "image").unwrap();
        assert_eq!(image["data"], base64(&png_header(1512, 847)), "the answer carries the reduced copy");
        // A part, larger.
        let r = hub.call(&mut backend, "app_screenshot", &json!({"app": "vectorcraft", "region": [100, 200, 800, 600], "scale": 1}));
        assert!(!r.is_error, "{}", text_of(&r));
        assert_eq!(backend.1, [ShotView::default(), ShotView { scale: Some(1.0), region: Some([100, 200, 800, 600]) }]);
        // A part that is not there: said, with where the whole screenshot is.
        let r = hub.call(&mut backend, "app_screenshot", &json!({"app": "vectorcraft", "region": [5000, 0, 10, 10]}));
        assert!(r.is_error && text_of(&r).contains("outside the picture") && text_of(&r).contains("03-vectorcraft.png"), "{}", text_of(&r));
        // Arguments are checked before the app is asked.
        for (args, why) in [
            (json!({"app": "vectorcraft", "scale": 2}), "`scale` 2 must be"),
            (json!({"app": "vectorcraft", "scale": 0}), "`scale` 0 must be"),
            (json!({"app": "vectorcraft", "region": [1, 2, 3]}), "`region` [1,2,3] must be"),
            (json!({"app": "vectorcraft", "region": [0, 0, 0, 5]}), "must be [x, y, width, height]"),
            (json!({"app": "vectorcraft", "region": "left"}), "must be [x, y, width, height]"),
        ] {
            assert!(hub.parse("app_screenshot", &args).unwrap_err().contains(why), "{args}");
        }
    }

    #[test]
    fn an_official_tools_result_is_bounded_too() {
        let tmp = tempfile::tempdir().unwrap();
        let hub = Hub::new(task(&[CraftApp::SoundCraft], tmp.path()));
        let mut backend = Recording::new(PermissionMode::Standard);
        let long = "x".repeat(100_000);
        let mut big = png_header(4000, 3000);
        big.extend(std::iter::repeat_n(1u8, 600_000));
        let small = png_header(100, 80);
        backend.official_result = Some(ToolResult {
            content: vec![
                json!({"type": "text", "text": long}),
                json!({"type": "image", "data": base64(&big), "mimeType": "image/png"}),
                json!({"type": "image", "data": base64(&small), "mimeType": "image/png"}),
                json!({"type": "text", "text": "done"}),
            ],
            is_error: false,
        });
        let r = hub.call(&mut backend, "soundcraft__execute", &json!({"command": "mix.solo"}));
        assert!(!r.is_error);
        let parts = texts(&r);
        assert!(parts.iter().map(|t| t.chars().count()).sum::<usize>() <= 30_000 + 400, "{}", parts.len());
        let about: Value = serde_json::from_str(parts[0]).unwrap();
        let saved = tmp.path().join("replies/01-soundcraft-execute.txt");
        assert_eq!(about["full"], saved.display().to_string());
        assert_eq!(std::fs::read_to_string(&saved).unwrap(), long);
        // The large picture is saved whole and noted; the small one passes as it is.
        let picture: Value = serde_json::from_str(parts[2]).unwrap();
        let png = tmp.path().join("replies/02-soundcraft-execute.png");
        assert_eq!(
            (picture["picture"].as_str(), picture["width"].as_u64(), picture["bytes"].as_u64()),
            (png.to_str(), Some(4000), Some(big.len() as u64))
        );
        assert_eq!(std::fs::read(&png).unwrap(), big);
        let images: Vec<&Value> = r.content.iter().filter(|c| c["type"] == "image").collect();
        assert_eq!(images.len(), 2);
        assert_eq!(images[1]["data"], base64(&small));
        assert_eq!(parts.last(), Some(&"done"));
    }

    /// Every spelling of a command through `app_call` is decided as `app_execute` decides it, and
    /// what reaches the app is the one form.
    #[test]
    fn an_alias_of_a_command_gets_the_commands_decision() {
        let hub = Hub::new(task(&[CraftApp::GridCraft], Path::new("/w/tasks/t")));
        let spellings = |id: &str| {
            vec![
                ("app_execute", json!({"app": "gridcraft", "command": id, "params": {"n": 1}})),
                ("app_call", json!({"app": "gridcraft", "method": "engine.execute", "params": {"command": id, "params": {"n": 1}}})),
                ("app_call", json!({"app": "gridcraft", "method": "engine.execute", "params": {"id": id, "params": {"n": 1}}})),
                ("app_call", json!({"app": "gridcraft", "method": "command", "params": {"id": id, "params": {"n": 1}}})),
                ("app_call", json!({"app": "gridcraft", "method": "command.run", "params": {"id": id, "params": {"n": 1}}})),
            ]
        };
        // (command, the mode, asked of the user, sent to the app)
        let cases = [
            // By its documented name, by its name alone, waiting for review, risky in the app's list only.
            ("app.quit", PermissionMode::Standard, true, false),
            ("file.close", PermissionMode::Standard, true, false),
            ("layer.purgeAll", PermissionMode::Standard, true, false),
            ("sheet.wipe", PermissionMode::Standard, true, false),
            ("app.quit", PermissionMode::Auto, false, false),
            ("layer.purgeAll", PermissionMode::Auto, false, false),
            ("file.new", PermissionMode::Read, false, false),
            ("layers.list", PermissionMode::Read, false, true),
            ("file.new", PermissionMode::Standard, false, true),
            ("file.new", PermissionMode::Auto, false, true),
            ("app.quit", PermissionMode::Dangerous, false, true),
        ];
        for (id, mode, asked, sent) in cases {
            for (tool, args) in spellings(id) {
                let mut backend = Recording::new(mode);
                let r = hub.call(&mut backend, tool, &args);
                assert_eq!(!r.is_error, sent, "{id} in {mode} as {args}: {}", text_of(&r));
                assert_eq!(backend.asked, if asked { vec![id.to_owned()] } else { vec![] }, "{id} in {mode} as {args}");
                let expected = if sent { vec![("engine.execute".to_owned(), json!({"command": id, "params": {"n": 1}}))] } else { vec![] };
                assert_eq!(backend.sent, expected, "{id} in {mode} as {args}");
            }
        }
        // A menu choice stays a menu choice, by `command` or by `id`.
        for params in [json!({"command": "app.quit"}), json!({"id": "app.quit"})] {
            let mut backend = Recording::new(PermissionMode::Standard);
            let r = hub.call(&mut backend, "app_call", &json!({"app": "gridcraft", "method": "ui.menu.invoke", "params": params}));
            assert!(r.is_error && backend.asked == ["app.quit"] && backend.sent.is_empty(), "{params}: {}", text_of(&r));
            let mut backend = Recording::new(PermissionMode::Dangerous);
            hub.call(&mut backend, "app_call", &json!({"app": "gridcraft", "method": "ui.menu.invoke", "params": params}));
            assert_eq!(backend.sent, [("ui.menu.invoke".to_owned(), json!({"command": "app.quit"}))]);
        }
        // GridCraft takes a command id as a method: decided as the app's list classifies it.
        let mut backend = Recording::new(PermissionMode::Standard);
        let r = hub.call(&mut backend, "app_call", &json!({"app": "gridcraft", "method": "sheet.wipe"}));
        assert!(r.is_error && backend.asked == ["sheet.wipe"] && backend.sent.is_empty(), "{}", text_of(&r));
        // A batch inside a batch is decided by its strictest step.
        let nested = json!({"app": "gridcraft", "method": "command.batch",
            "params": {"steps": [{"id": "file.new"}, {"id": "command.batch", "params": {"commands": [{"command": "layer.purgeAll"}]}}]}});
        let mut backend = Recording::new(PermissionMode::Standard);
        let r = hub.call(&mut backend, "app_call", &nested);
        assert!(r.is_error && backend.asked == ["command.batch"] && backend.sent.is_empty(), "{}", text_of(&r));
    }

    #[test]
    fn a_command_call_without_a_command_is_refused() {
        let hub = Hub::new(task(&[CraftApp::VectorCraft], Path::new("/w/tasks/t")));
        for mode in [PermissionMode::Read, PermissionMode::Standard, PermissionMode::Auto] {
            for (method, params) in [("engine.execute", json!({})), ("command", json!({"params": {}})), ("command.run", json!({"name": "x"}))] {
                let mut backend = Recording::new(mode);
                let r = hub.call(&mut backend, "app_call", &json!({"app": "vectorcraft", "method": method, "params": params}));
                assert!(r.is_error && text_of(&r).contains("needs the command's id in `command`"), "{method} in {mode}: {}", text_of(&r));
                assert!(backend.sent.is_empty() && backend.asked.is_empty());
            }
            let mut backend = Recording::new(mode);
            let two = json!({"app": "vectorcraft", "method": "engine.execute", "params": {"command": "layers.list", "id": "app.quit"}});
            assert!(text_of(&hub.call(&mut backend, "app_call", &two)).contains("names two commands"));
            assert!(backend.sent.is_empty());
        }
        // Dangerous checks nothing: the call goes as the agent wrote it.
        let mut backend = Recording::new(PermissionMode::Dangerous);
        hub.call(&mut backend, "app_call", &json!({"app": "vectorcraft", "method": "engine.execute", "params": {"x": 1}}));
        assert_eq!(backend.sent, [("engine.execute".to_owned(), json!({"x": 1}))]);
    }

    /// The official tools that run a command, a batch or a channel method are decided as what
    /// they run, under every name the CLIs give them.
    #[test]
    fn official_tools_that_run_commands_are_decided_as_the_command() {
        let hub = Hub::new(task(&[CraftApp::SoundCraft], Path::new("/w/tasks/t")));
        let risky = [
            ("soundcraft__execute", json!({"command": "app.quit"})),
            ("soundcraft__execute_command", json!({"id": "app.quit", "params": {}})),
            ("soundcraft__ui_menu_invoke", json!({"id": "app.quit"})),
            ("soundcraft__control_call", json!({"method": "app.quit"})),
            ("soundcraft__control_call", json!({"method": "command", "params": {"id": "app.quit"}})),
            ("soundcraft__batch", json!({"calls": [{"command": "mix.solo"}, {"command": "app.quit"}]})),
            ("soundcraft__batch", json!({"commands": [{"command": "batch", "params": {"calls": [{"command": "app.quit"}]}}]})),
        ];
        for (tool, args) in &risky {
            let mut backend = Recording::new(PermissionMode::Standard);
            let r = hub.call(&mut backend, tool, args);
            assert!(r.is_error && backend.asked.len() == 1 && backend.official.is_empty(), "{tool} {args}: {}", text_of(&r));
            let mut backend = Recording::new(PermissionMode::Auto);
            assert!(hub.call(&mut backend, tool, args).is_error && backend.asked.is_empty() && backend.official.is_empty(), "{tool} {args} in auto");
            // Dangerous: the tool runs with the arguments as they came.
            let mut backend = Recording::new(PermissionMode::Dangerous);
            assert!(!hub.call(&mut backend, tool, args).is_error, "{tool} {args} in dangerous");
            assert_eq!(backend.official, [(tool.trim_start_matches("soundcraft__").to_owned(), args.clone())]);
        }
        let mut backend = Recording::new(PermissionMode::Standard);
        assert!(!hub.call(&mut backend, "soundcraft__execute", &json!({"command": "mix.solo", "params": {"track": 1}})).is_error);
        assert_eq!(backend.official.len(), 1);
        let r = hub.call(&mut backend, "soundcraft__execute", &json!({"params": {}}));
        assert!(r.is_error && text_of(&r).contains("needs the command's id"), "{}", text_of(&r));
        let r = hub.call(&mut backend, "soundcraft__batch", &json!({"calls": [{"params": {}}]}));
        assert!(r.is_error && text_of(&r).contains("names no command"), "{}", text_of(&r));
        assert_eq!(backend.official.len(), 1);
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
        assert!(r.is_error && text_of(&r).contains("writes a file, and the Read only mode allows only reading. Say which file"), "{}", text_of(&r));
        assert!(read.asked.is_empty());
    }

    /// A backend whose generator "makes" a 96×64 PNG: what the hub itself decides around it.
    struct Generating {
        mode: PermissionMode,
        budget: ImageBudget,
        decision: Result<ApprovalDecision, String>,
        asks: Vec<ApprovalAsk>,
        made: Vec<(GenerateArgs, PathBuf)>,
        events: Vec<AgentEvent>,
    }
    impl Generating {
        fn new(mode: PermissionMode, made: u32) -> Self {
            Self {
                mode,
                budget: ImageBudget { allowed: true, made, max: 8 },
                decision: Ok(ApprovalDecision::Approved),
                asks: Vec::new(),
                made: Vec::new(),
                events: Vec::new(),
            }
        }
    }
    impl HubBackend for Generating {
        fn mode(&self, _: CraftApp) -> PermissionMode {
            self.mode
        }
        fn task_mode(&self) -> PermissionMode {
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
        fn ask_approval(&mut self, ask: &ApprovalAsk) -> Result<(i64, ApprovalDecision), String> {
            self.asks.push(ask.clone());
            self.decision.clone().map(|d| (7, d))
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
        fn image_budget(&mut self) -> ImageBudget {
            self.budget
        }
        fn generate_image(&mut self, req: &GenerateArgs, out_dir: &Path) -> Result<Generated, String> {
            self.made.push((req.clone(), out_dir.to_owned()));
            Ok(Generated {
                path: out_dir.join(format!("{}.png", req.name)),
                width: 96,
                height: 64,
                bytes: 300,
                format: "png".into(),
                generator: craftcrew_proto::AgentKind::Codex,
                generator_version: Some("0.171.0".into()),
                seconds: 21,
            })
        }
    }

    #[test]
    fn generate_image_makes_a_picture_in_the_assets_and_reports_it() {
        let tmp = tempfile::tempdir().unwrap();
        let session = tmp.path().canonicalize().unwrap().join("sessions/s");
        std::fs::create_dir_all(session.join("assets")).unwrap();
        // A PNG by its header: 8×8.
        std::fs::write(session.join("assets/product.png"), b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x08\0\0\0\x08\x08\x06\0\0\0\0\0\0\0").unwrap();
        let mut t = task(&[CraftApp::PhotoCraft, CraftApp::VectorCraft], &session);
        t.assets = session.join("assets");
        let hub = Hub::new(t);
        let mut backend = Generating::new(PermissionMode::Standard, 2);
        let r = hub.call(
            &mut backend,
            "generate_image",
            &json!({"prompt": "  A glass jar of honey.  ", "references": ["assets/product.png"], "size": "16:9", "name": "hero"}),
        );
        assert!(!r.is_error, "{}", text_of(&r));
        // The generator got the checked arguments and the folder for generated pictures.
        let (args, dir) = &backend.made[0];
        assert_eq!(dir, &session.join("assets/generated"));
        assert_eq!(
            args,
            &GenerateArgs {
                prompt: "A glass jar of honey.".into(),
                references: vec![session.join("assets/product.png")],
                shape: Shape::Landscape,
                name: "hero".into()
            }
        );
        // Inside the limit nobody is asked.
        assert!(backend.asks.is_empty());
        let answer: Value = serde_json::from_str(&text_of(&r)).unwrap();
        assert_eq!(answer["path"], json!(session.join("assets/generated/hero.png")));
        assert_eq!(answer["log"], json!(session.join("assets/generated/GENERATED.md")));
        assert_eq!((answer["width"].as_u64(), answer["height"].as_u64()), (Some(96), Some(64)));
        assert_eq!(
            (answer["generator"].as_str(), answer["made_in_this_message"].as_u64(), answer["limit"].as_u64()),
            (Some("codex"), Some(3), Some(8))
        );
        // The real size, and that the generator chose it; the count of this message.
        let note = answer["note"].as_str().unwrap();
        assert_eq!(answer["size_asked"], "landscape");
        assert!(note.contains("5 more before the user is asked") && note.contains("It is 96 × 64 px: the generator chooses its own size"), "{note}");
        // What runs is said before the generator answers; then `Generated` for the conversation
        // and `FileWritten` like every file the hub makes.
        let events: Vec<&AgentEvent> =
            backend.events.iter().filter(|e| !matches!(e, AgentEvent::ToolCall { .. } | AgentEvent::ToolResult { .. })).collect();
        let path = session.join("assets/generated/hero.png").display().to_string();
        assert_eq!(
            events,
            [
                &AgentEvent::Progress { text: "generate_image hero: picture 3 of this message is being made".into(), done: None, total: None },
                &AgentEvent::Generated {
                    path: path.clone(),
                    prompt: "A glass jar of honey.".into(),
                    generator: craftcrew_proto::AgentKind::Codex,
                    width: 96,
                    height: 64,
                    n: 3,
                    max: 8,
                    seconds: 21
                },
                &AgentEvent::FileWritten { path }
            ]
        );

        // A picture that did not come in the shape asked for is said to be so.
        let r = hub.call(&mut backend, "generate_image", &json!({"prompt": "A tall jar.", "size": "portrait"}));
        let answer: Value = serde_json::from_str(&text_of(&r)).unwrap();
        assert!(answer["note"].as_str().unwrap().contains("It is 96 × 64 px, NOT the portrait picture that was asked for"), "{answer}");

        // Checked before anything is generated.
        std::fs::write(session.join("assets/notes.txt"), "not a picture").unwrap();
        for (args, why) in [
            (json!({}), "needs `prompt`"),
            (json!({"prompt": "  "}), "`prompt` is empty"),
            (json!({"prompt": "x", "size": "huge"}), "`size`"),
            (json!({"prompt": "x", "name": "../a"}), "only letters"),
            (json!({"prompt": "x", "references": ["a", "b", "c", "d", "e"]}), "at most 4"),
            (json!({"prompt": "x", "references": ["assets/nothing.png"]}), "nothing.png"),
            (json!({"prompt": "x", "references": ["assets/notes.txt"]}), "notes.txt"),
            (json!({"prompt": "x", "references": ["/etc/hosts"]}), "/etc/hosts"),
        ] {
            let r = hub.call(&mut backend, "generate_image", &args);
            assert!(r.is_error && text_of(&r).contains(why), "{args}: {}", text_of(&r));
        }
        assert_eq!(backend.made.len(), 2, "nothing more was generated");
    }

    #[test]
    fn generate_image_is_refused_in_read_mode_when_turned_off_and_asks_past_the_limit() {
        let hub = Hub::new(task(&[CraftApp::PhotoCraft], Path::new("/w/tasks/t")));
        let ask = json!({"prompt": "A glass jar of honey."});

        // Read only: nothing is made, and the budget is not even looked at.
        let mut read = Generating::new(PermissionMode::Read, 0);
        let r = hub.call(&mut read, "generate_image", &ask);
        assert!(
            r.is_error && text_of(&r).contains("Not allowed in mode \"Read only\"") && text_of(&r).contains("tell the user what you would generate"),
            "{}",
            text_of(&r)
        );
        assert!(read.made.is_empty() && read.asks.is_empty() && !read.events.iter().any(|e| matches!(e, AgentEvent::Progress { .. })));

        // Turned off for this work (Options › Images, or the settings): its own words.
        let mut off = Generating::new(PermissionMode::Dangerous, 0);
        off.budget.allowed = false;
        let r = hub.call(&mut off, "generate_image", &ask);
        assert!(r.is_error && text_of(&r).contains("turned off") && text_of(&r).contains("render_html"), "{}", text_of(&r));
        assert!(off.made.is_empty());

        // The eighth picture of a message is made without a question; it says the limit is reached.
        let mut eighth = Generating::new(PermissionMode::Standard, 7);
        let r = hub.call(&mut eighth, "generate_image", &ask);
        assert!(!r.is_error && eighth.asks.is_empty(), "{}", text_of(&r));
        assert!(text_of(&r).contains("the limit of 8 is reached"), "{}", text_of(&r));

        // The ninth asks the user, about the tool itself, as its own kind of action.
        let mut ninth = Generating::new(PermissionMode::Standard, 8);
        let r = hub.call(&mut ninth, "generate_image", &ask);
        assert!(!r.is_error, "{}", text_of(&r));
        assert_eq!(ninth.asks.len(), 1);
        let asked = &ninth.asks[0];
        assert_eq!((&asked.subject, asked.action.as_str()), (&Subject::tool("generate_image"), "generate_image"));
        assert_eq!(asked.params, json!({"n": 9, "max": 8, "prompt": "A glass jar of honey."}));
        assert_eq!(
            asked.question,
            "make picture 9 of this message with the image generator (the limit is 8 a message; each one uses your plan's allowance)"
        );
        assert_eq!(ninth.made.len(), 1);
        assert!(ninth.events.iter().any(|e| matches!(e, AgentEvent::Generated { n: 9, max: 8, .. })));

        // "No" and no answer: each its own words, and nothing is made.
        for (decision, why) in [(ApprovalDecision::Denied, "did not allow one more picture"), (ApprovalDecision::TimedOut, "no answer came in time")]
        {
            let mut b = Generating::new(PermissionMode::Standard, 8);
            b.decision = Ok(decision);
            let r = hub.call(&mut b, "generate_image", &ask);
            assert!(r.is_error && text_of(&r).contains(why) && text_of(&r).contains("request #7"), "{}", text_of(&r));
            assert!(b.made.is_empty() && b.asks.len() == 1);
        }
        // "Auto" never asks: past the limit it is refused. A limit of 0 asks for every picture.
        let mut auto = Generating::new(PermissionMode::Auto, 8);
        let r = hub.call(&mut auto, "generate_image", &ask);
        assert!(
            r.is_error && text_of(&r).contains("Not allowed in mode \"Auto\"") && text_of(&r).contains("this message has made 8 of the 8 pictures"),
            "{}",
            text_of(&r)
        );
        assert!(auto.asks.is_empty() && auto.made.is_empty());
        // A task without an app asks too: the question is about the tool, not about an app.
        let bare = Hub::new(task(&[], Path::new("/w/tasks/t")));
        let mut alone = Generating::new(PermissionMode::Standard, 8);
        let r = bare.call(&mut alone, "generate_image", &ask);
        assert!(!r.is_error && alone.made.len() == 1, "{}", text_of(&r));
        assert_eq!(alone.asks.iter().map(|a| &a.subject).collect::<Vec<_>>(), [&Subject::tool("generate_image")]);
        // In its own mode: read only refuses, Auto refuses past the limit without asking.
        for mode in [PermissionMode::Read, PermissionMode::Auto] {
            let mut alone = Generating::new(mode, 8);
            let r = bare.call(&mut alone, "generate_image", &ask);
            assert!(r.is_error && text_of(&r).contains(&format!("Not allowed in mode \"{}\"", mode.label())), "{}", text_of(&r));
            assert!(alone.made.is_empty() && alone.asks.is_empty());
        }
        let mut none = Generating::new(PermissionMode::Standard, 0);
        none.budget.max = 0;
        assert!(!hub.call(&mut none, "generate_image", &ask).is_error);
        assert_eq!(none.asks.len(), 1);
        // "Dangerously skip permissions" asks nothing, whatever was made.
        let mut dangerous = Generating::new(PermissionMode::Dangerous, 40);
        let r = hub.call(&mut dangerous, "generate_image", &ask);
        assert!(!r.is_error && dangerous.asks.is_empty() && dangerous.made.len() == 1, "{}", text_of(&r));

        // A backend with no generator refuses, in its own words.
        let default_refusal = {
            struct Plain;
            impl HubBackend for Plain {
                fn mode(&self, _: CraftApp) -> PermissionMode {
                    PermissionMode::Standard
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
            }
            hub.call(&mut Plain, "generate_image", &ask)
        };
        assert!(default_refusal.is_error && text_of(&default_refusal).contains("No picture can be generated here"));
    }

    #[test]
    fn one_gate_decides_every_hub_tool_without_an_app() {
        let risky = ToolEffect::Risky { why: "it replaces a file that is there".into(), risk: craftcrew_proto::Risk::Overwrite };
        for apps in [&[][..], &[CraftApp::FilmCraft][..]] {
            let hub = Hub::new(task(apps, Path::new("/w/tasks/t")));
            for tool in ["transcribe", "images_batch", "generate_image", "render_html", "captions_merge", "narrate", "fetch_file", "media_run"] {
                // Standard: a risky call asks, and the question is about the tool itself.
                let mut standard = Generating::new(PermissionMode::Standard, 0);
                assert_eq!(hub.tool_allowed(&mut standard, tool, &risky, &json!({"output": "a.mp4"})), Ok(PermissionMode::Standard));
                let [asked] = standard.asks.as_slice() else { panic!("{tool}: {:?}", standard.asks) };
                assert_eq!((&asked.subject, asked.action.clone()), (&Subject::tool(tool), format!("{tool}.overwrite")));
                assert_eq!(asked.subject.app(), None, "{tool}: no app carries the question");
                assert_eq!(
                    (asked.params.clone(), asked.question.clone()),
                    (json!({"output": "a.mp4"}), format!("`{tool}`: it replaces a file that is there"))
                );
                // A write into the task's folders is not asked about.
                assert_eq!(hub.tool_allowed(&mut standard, tool, &ToolEffect::Write, &json!({})), Ok(PermissionMode::Standard));
                assert_eq!(standard.asks.len(), 1);
                // "No" and no answer are refusals of their own.
                let mut denied = Generating::new(PermissionMode::Standard, 0);
                denied.decision = Ok(ApprovalDecision::Denied);
                let refused = hub.tool_allowed(&mut denied, tool, &risky, &json!({})).unwrap_err();
                assert!(matches!(&refused, Refused::Denied { id: 7, .. }) && refused.clone().told().contains("request #7"), "{refused:?}");
                denied.decision = Ok(ApprovalDecision::TimedOut);
                assert!(matches!(hub.tool_allowed(&mut denied, tool, &risky, &json!({})), Err(Refused::TimedOut { id: 7, .. })));
                denied.decision = Err("task t has ended".into());
                assert_eq!(hub.tool_allowed(&mut denied, tool, &risky, &json!({})), Err(Refused::NotAsked("task t has ended".into())));
                // Auto refuses what is risky without asking; Read only also a plain write.
                let mut auto = Generating::new(PermissionMode::Auto, 0);
                let refused = hub.tool_allowed(&mut auto, tool, &risky, &json!({})).unwrap_err();
                assert!(matches!(&refused, Refused::Mode { mode: PermissionMode::Auto, .. }) && auto.asks.is_empty(), "{refused:?}");
                assert_eq!(hub.tool_allowed(&mut auto, tool, &ToolEffect::Write, &json!({})), Ok(PermissionMode::Auto));
                let mut read = Generating::new(PermissionMode::Read, 0);
                let refused = hub.tool_allowed(&mut read, tool, &ToolEffect::Write, &json!({})).unwrap_err();
                assert_eq!(
                    refused.clone().told_with("Nothing was done."),
                    format!(
                        "Not allowed in mode \"Read only\": `{tool}` writes a file, and the Read only mode allows only reading. Nothing was done."
                    )
                );
                assert!(matches!(refused, Refused::Mode { mode: PermissionMode::Read, .. }) && read.asks.is_empty());
                assert_eq!(hub.tool_allowed(&mut read, tool, &ToolEffect::Read, &json!({})), Ok(PermissionMode::Read));
                // Dangerous asks nothing.
                let mut dangerous = Generating::new(PermissionMode::Dangerous, 0);
                assert_eq!(hub.tool_allowed(&mut dangerous, tool, &risky, &json!({})), Ok(PermissionMode::Dangerous));
                assert!(dangerous.asks.is_empty());
            }
        }
    }

    #[test]
    fn a_caller_that_is_no_agent_is_named_in_the_question_and_told_in_words_for_a_person() {
        let risky =
            ToolEffect::Risky { why: "it would write over the existing file /w/tasks/t/same.mp4".into(), risk: craftcrew_proto::Risk::Overwrite };
        let hub = Hub::new(task(&[], Path::new("/w/tasks/t"))).asking_for("recipe \"Cut all\", step `cut`, run r1");
        let call =
            |backend: &mut Generating| hub.tool_allowed_as(backend, "media_run", "media tool `cut`", "cut", &risky, &json!({"output": "same.mp4"}));
        // Asked like any task's call, about the tool, with who asks after the question.
        let mut standard = Generating::new(PermissionMode::Standard, 0);
        assert_eq!(call(&mut standard), Ok(PermissionMode::Standard));
        let [asked] = standard.asks.as_slice() else { panic!("{:?}", standard.asks) };
        assert_eq!((&asked.subject, asked.action.as_str()), (&Subject::tool("media_run"), "cut.overwrite"));
        assert_eq!(
            asked.question,
            "media tool `cut`: it would write over the existing file /w/tasks/t/same.mp4 (recipe \"Cut all\", step `cut`, run r1)"
        );
        // "No" and no answer say what was asked, to a person: no advice for an agent.
        standard.decision = Ok(ApprovalDecision::Denied);
        assert_eq!(
            call(&mut standard).unwrap_err().told_with("Nothing was done."),
            "Not allowed by the user (media tool `cut`: it would write over the existing file /w/tasks/t/same.mp4; request #7). It was NOT done."
        );
        standard.decision = Ok(ApprovalDecision::TimedOut);
        assert_eq!(
            call(&mut standard).unwrap_err().told(),
            "This needs the user's approval (media tool `cut`: it would write over the existing file /w/tasks/t/same.mp4), and no answer came \
             in time (request #7). It was NOT done. Run it again and answer the question, or change it so that it needs no approval."
        );
        // An agent's own call is told what to do next.
        let agents = Hub::new(task(&[], Path::new("/w/tasks/t")));
        let said = agents.tool_allowed(&mut standard, "media_run", &risky, &json!({})).unwrap_err().told();
        assert!(said.ends_with("Continue with other work or tell the user what you need."), "{said}");
        // The modes decide as for any task.
        let mut auto = Generating::new(PermissionMode::Auto, 0);
        assert!(matches!(call(&mut auto), Err(Refused::Mode { mode: PermissionMode::Auto, .. })) && auto.asks.is_empty());
        let mut dangerous = Generating::new(PermissionMode::Dangerous, 0);
        assert!(call(&mut dangerous) == Ok(PermissionMode::Dangerous) && dangerous.asks.is_empty());
    }

    #[test]
    fn render_html_and_captions_merge_are_decided_by_the_gate_also_without_an_app() {
        // A task without an app is decided in its own mode, not in the default one.
        let tmp = tempfile::tempdir().unwrap();
        let dir = std::fs::canonicalize(tmp.path()).unwrap();
        std::fs::write(dir.join("page.html"), "<h1>Hello</h1>").unwrap();
        std::fs::write(dir.join("a.srt"), "1\n00:00:00,100 --> 00:00:01,400\nWelcome.\n\n").unwrap();
        let bare = Hub::new(task(&[], &dir));
        let page = json!({"path": "page.html", "width": 800, "height": 600});
        let clips = json!({"clips": [{"srt": "a.srt", "at_s": 0}]});
        let mut read = Generating::new(PermissionMode::Read, 0);
        for (tool, args, said) in [
            ("render_html", &page, "render_html writes a file; this task is read only"),
            ("captions_merge", &clips, "Merging subtitles writes a file; this task is read only"),
        ] {
            let r = bare.call(&mut read, tool, args);
            assert!(r.is_error && text_of(&r).contains(said), "{tool}: {}", text_of(&r));
            assert!(!dir.join("captions.srt").exists(), "nothing is written for a read-only task");
            // Allowed where the task may write: what comes back is the tool's own answer, not the gate's.
            for mode in [PermissionMode::Standard, PermissionMode::Auto, PermissionMode::Dangerous] {
                let mut writes = Generating::new(mode, 0);
                let r = bare.call(&mut writes, tool, args);
                assert!(!text_of(&r).contains("read only") && !text_of(&r).contains("Not allowed"), "{tool} in {mode:?}: {}", text_of(&r));
                assert!(writes.asks.is_empty(), "{tool}: a write into the task's folder is not asked about");
            }
        }
        assert!(read.asks.is_empty());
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
                cli_matches: None,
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
        let said = text_of(&r);
        assert!(r.is_error && said.starts_with("Not allowed in mode \"Standard\": media tool `transcribe`:"), "{said}");
        assert!(said.contains("private.mp4 is outside this task's folders and its material"), "{said}");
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
        let said = text_of(&r);
        assert!(r.is_error && said.contains("media tool `transcribe` writes a file, and the Read only mode allows only reading"), "{said}");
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
        assert!(r.is_error && text_of(&r).contains("Narration writes a file, and the Read only mode allows only reading"), "{}", text_of(&r));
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
        /// What the user answers to the next requests, in order (then: denied).
        answers: Vec<ApprovalDecision>,
        asked: Vec<ApprovalAsk>,
        /// The folders the server of the last call could touch.
        roots: Option<Vec<PathBuf>>,
        /// The jobs started in the background, and what `media_job` is told next.
        jobs: Vec<crate::media::Job>,
        report: Option<crate::media::JobState>,
        waits: Vec<Duration>,
    }

    impl Media {
        fn new(mode: PermissionMode) -> Self {
            Self {
                mode,
                material: Vec::new(),
                calls: Vec::new(),
                events: Vec::new(),
                audit: Vec::new(),
                missing: None,
                answers: Vec::new(),
                asked: Vec::new(),
                roots: None,
                jobs: Vec::new(),
                report: None,
                waits: Vec::new(),
            }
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
        fn ask_approval(&mut self, ask: &ApprovalAsk) -> Result<(i64, ApprovalDecision), String> {
            self.asked.push(ask.clone());
            let decision = if self.answers.is_empty() { ApprovalDecision::Denied } else { self.answers.remove(0) };
            Ok((self.asked.len() as i64, decision))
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
            // As in the tool pack: a tool that writes replaces a file only when told to.
            let mut cut = tool("cut", false);
            cut["inputSchema"]["properties"]["overwrite"] = json!({"type": "boolean"});
            Ok(vec![tool("probe", true), tool("look", false), cut])
        }
        fn media_examples(&mut self, tool: &str) -> Option<Value> {
            (tool == "cut").then(|| json!([{"command": "cut.py in.mp4 --start 1:20 --end 2:05"}]))
        }
        fn media_call(&mut self, server: &crate::media::Server<'_>, tool: &str, arguments: &Value) -> Result<ToolResult, String> {
            self.calls.push((tool.to_owned(), arguments.clone(), server.roots.is_some()));
            self.roots = server.roots.map(<[PathBuf]>::to_vec);
            let Some(output) = arguments.get("output").and_then(Value::as_str) else { return Ok(ToolResult::text("{\"duration\": 4.0}")) };
            std::fs::write(output, b"\x89PNG\r\n\x1a\n").map_err(|e| format!("{output}: {e}"))?;
            Ok(ToolResult::text(json!({"output": output}).to_string()))
        }
        fn media_start(&mut self, server: &crate::media::Server<'_>, job: &crate::media::Job) -> Result<String, String> {
            self.roots = server.roots.map(<[PathBuf]>::to_vec);
            self.jobs.push(job.clone());
            Ok(format!("m{}", self.jobs.len()))
        }
        fn media_job(&mut self, id: &str, wait: Duration) -> Result<crate::media::JobReport, String> {
            self.waits.push(wait);
            let Some(job) = id.strip_prefix('m').and_then(|n| n.parse::<usize>().ok()).and_then(|n| self.jobs.get(n.wrapping_sub(1))) else {
                return Err(format!("no media job \"{id}\" in this task"));
            };
            Ok(crate::media::JobReport {
                id: id.to_owned(),
                tool: job.tool.clone(),
                state: self.report.clone().unwrap_or(crate::media::JobState::Running),
                elapsed: Duration::from_secs(95),
                progress: Some("media export (job m1): 42% (encoding)".into()),
            })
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
            media: false,
        };
        (tmp, root, Hub::new(task))
    }

    #[test]
    fn media_tools_are_listed_and_described_without_an_app() {
        let (_tmp, _, hub) = media_lab();
        let mut backend = Media::new(PermissionMode::Read);
        let names: Vec<String> = hub.tools(&mut backend).iter().filter_map(|t| t["name"].as_str().map(str::to_owned)).collect();
        assert_eq!(names, ["apps_list", "workspace_info", "transcribe", "image_info", "images_batch", "media_tools", "media_run", "media_job"]);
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
                // Asked, and (here) refused by the user.
                Standard => {
                    assert!(said[2].contains("The user did not allow this") && said[2].contains("write over the existing file"), "{}", said[2]);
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
            // Only the Standard mode asks, and only about what is risky.
            let asked: Vec<&str> = backend.asked.iter().map(|a| a.action.as_str()).collect();
            assert_eq!(asked, if mode == Standard { vec!["cut.overwrite", "cut.files"] } else { Vec::new() }, "{mode}");
        }
    }

    #[test]
    fn a_risky_media_call_waits_for_the_user_in_standard() {
        use PermissionMode::{Auto, Dangerous, Standard};
        let (_tmp, root, hub) = media_lab();
        let home = root.join("w/tasks/t");
        let clip = root.join("material/clip.mp4");
        // Over a file that is there, said outright.
        let over = json!({"tool": "cut", "arguments": {"input": clip, "output": "done.mp4", "overwrite": true}});

        // Standard: the user is asked, with the media tools as the subject, and the call waits.
        let mut backend = Media::new(Standard);
        backend.material = vec![root.join("material")];
        backend.answers = vec![ApprovalDecision::Approved, ApprovalDecision::TimedOut, ApprovalDecision::Always];
        let r = hub.call(&mut backend, "media_run", &over);
        assert!(!r.is_error, "{}", text_of(&r));
        let ask = backend.asked[0].clone();
        assert_eq!((ask.subject.clone(), ask.action.as_str()), (Subject::tool("media_run"), "cut.overwrite"));
        assert_eq!(ask.question, format!("media tool `cut`: it would write over the existing file {}", home.join("done.mp4").display()));
        assert_eq!(ask.params, json!({"tool": "cut", "arguments": {"input": clip, "output": home.join("done.mp4"), "overwrite": true}}));
        // Approved: the server got the call as it was sent, and the file is an event and an audit record.
        assert_eq!(backend.calls.len(), 1);
        assert_eq!(backend.calls[0].1["overwrite"], true);
        assert_eq!(backend.written(), [home.join("done.mp4").display().to_string()]);
        assert_eq!(backend.audit.len(), 1);
        // No answer in time: not done, and said so.
        let r = hub.call(&mut backend, "media_run", &over);
        assert!(r.is_error && text_of(&r).contains("no answer came in time (request #2)") && text_of(&r).contains("NOT done"), "{}", text_of(&r));
        assert_eq!(backend.calls.len(), 1);
        // Outside the task's folders and everything the server may touch: once allowed, that
        // folder is opened to the server for the call.
        let outside = json!({"tool": "cut", "arguments": {"input": clip, "output": root.join("elsewhere/out.mp4")}});
        let r = hub.call(&mut backend, "media_run", &outside);
        assert!(!r.is_error && root.join("elsewhere/out.mp4").is_file(), "{}", text_of(&r));
        assert_eq!(backend.asked[2].action, "cut.files");
        let roots = backend.roots.clone().unwrap();
        assert!(roots.contains(&root.join("elsewhere")) && roots.contains(&root.join("w")), "{roots:?}");
        // A call that is not risky opens nothing more.
        let r = hub.call(&mut backend, "media_run", &json!({"tool": "cut", "arguments": {"input": clip, "output": "new.mp4"}}));
        assert!(!r.is_error && !backend.roots.clone().unwrap().contains(&root.join("elsewhere")), "{}", text_of(&r));
        assert_eq!(backend.asked.len(), 3);
        // What the user allowed outside the folders says nothing about replacing a file.
        assert_eq!(backend.calls[1].1.get("overwrite"), None, "{:?}", backend.calls[1]);

        // Over a file that is there, not said: the user is asked the same, and what they allow
        // is done: the tool, which replaces nothing by itself, is told to (`overwrite`). So the
        // user is not asked a second time for the call the agent would repeat.
        let unsaid = json!({"tool": "cut", "arguments": {"input": clip, "output": "done.mp4"}});
        let mut backend = Media::new(Standard);
        backend.material = vec![root.join("material")];
        backend.answers = vec![ApprovalDecision::Approved, ApprovalDecision::Denied];
        let r = hub.call(&mut backend, "media_run", &unsaid);
        assert!(!r.is_error, "{}", text_of(&r));
        assert_eq!(backend.asked[0].question, format!("media tool `cut`: it would write over the existing file {}", home.join("done.mp4").display()));
        assert_eq!(
            backend.asked[0].params,
            json!({"tool": "cut", "arguments": {"input": clip, "output": home.join("done.mp4")}}),
            "shown as it was asked for"
        );
        assert_eq!(backend.calls[0].1, json!({"input": clip, "output": home.join("done.mp4"), "overwrite": true}));
        // Refused: nothing reaches the tool.
        let r = hub.call(&mut backend, "media_run", &unsaid);
        assert!(r.is_error && backend.calls.len() == 1, "{}", text_of(&r));
        // A new file is sent as it was given.
        let r = hub.call(&mut backend, "media_run", &json!({"tool": "cut", "arguments": {"input": clip, "output": "fresh.mp4"}}));
        assert!(!r.is_error && backend.calls[1].1.get("overwrite").is_none(), "{}", text_of(&r));

        // Auto: refused without asking. Dangerous: done without asking.
        let mut auto = Media::new(Auto);
        auto.material = vec![root.join("material")];
        let r = hub.call(&mut auto, "media_run", &over);
        assert!(r.is_error && text_of(&r).contains("in Auto mode risky actions are denied without asking"), "{}", text_of(&r));
        assert!(auto.asked.is_empty() && auto.calls.is_empty());
        let mut dangerous = Media::new(Dangerous);
        let r = hub.call(&mut dangerous, "media_run", &over);
        assert!(!r.is_error && dangerous.asked.is_empty() && dangerous.calls.len() == 1, "{}", text_of(&r));
        // Nobody was asked there, so nothing is added to what the agent sent: the tool's own
        // refusal to replace a file stays the agent's to answer.
        let r = hub.call(&mut dangerous, "media_run", &unsaid);
        assert!(!r.is_error && dangerous.calls[1].1.get("overwrite").is_none(), "{}", text_of(&r));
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
    fn long_work_is_started_in_the_background_and_read_as_a_job() {
        use crate::media::JobState;
        use PermissionMode::{Read, Standard};
        let (_tmp, root, hub) = media_lab();
        let home = root.join("w/tasks/t");
        let clip = root.join("material/clip.mp4");
        let mut backend = Media::new(Standard);
        backend.material = vec![root.join("material")];
        let export = |output: &str| json!({"tool": "cut", "background": true, "arguments": {"input": clip, "output": output}});

        // Started: the id at once, nothing run in the call, and the backend has what it needs
        // to note the files and the audit record when the job ends.
        let r = hub.call(&mut backend, "media_run", &export("film.mp4"));
        let said: Value = serde_json::from_str(&text_of(&r)).unwrap();
        assert!(!r.is_error, "{said}");
        assert_eq!((&said["job"], &said["tool"], &said["state"]), (&json!("m1"), &json!("cut"), &json!("running")));
        assert_eq!(said["outputs"], json!([home.join("film.mp4")]));
        assert!(said["next"].as_str().unwrap().contains("media_job {\"id\": \"m1\""), "{said}");
        assert!(backend.calls.is_empty() && backend.written().is_empty() && backend.audit.is_empty());
        let job = backend.jobs[0].clone();
        assert_eq!((job.tool.as_str(), &job.arguments["output"]), ("cut", &json!(home.join("film.mp4"))));
        assert_eq!((job.outputs, job.inputs), (vec![home.join("film.mp4")], vec![clip.clone()]));
        assert_eq!(job.audit, json!({"tool": "cut", "mode": "standard", "fenced": true, "role": "writes"}));
        // A tool that only reads answers at once, whatever it is asked.
        let r = hub.call(&mut backend, "media_run", &json!({"tool": "probe", "background": true, "arguments": {"input": clip}}));
        assert!(!r.is_error && backend.calls.len() == 1 && backend.jobs.len() == 1, "{}", text_of(&r));
        // The policy comes first: a risky one asks (and is refused here), a task that only reads starts nothing.
        let r = hub.call(&mut backend, "media_run", &export("done.mp4"));
        assert!(r.is_error && text_of(&r).contains("The user did not allow this") && backend.jobs.len() == 1, "{}", text_of(&r));
        assert_eq!(backend.asked.len(), 1);
        let mut reading = Media::new(Read);
        let r = hub.call(&mut reading, "media_run", &export("film.mp4"));
        assert!(r.is_error && reading.jobs.is_empty(), "{}", text_of(&r));
        let r = hub.call(&mut backend, "media_run", &json!({"tool": "cut", "background": "yes", "arguments": {}}));
        assert!(text_of(&r).contains("`background` must be true or false"), "{}", text_of(&r));

        // Still running: how far, and what to do next.
        let r = hub.call(&mut backend, "media_job", &json!({"id": "m1"}));
        let said: Value = serde_json::from_str(&text_of(&r)).unwrap();
        assert!(!r.is_error);
        assert_eq!(
            (&said["state"], &said["elapsed_s"], &said["progress"]),
            (&json!("running"), &json!(95), &json!("media export (job m1): 42% (encoding)"))
        );
        assert!(said["next"].as_str().unwrap().contains("call media_job again"), "{said}");
        // Ended: a line about the job, then what the tool said.
        backend.report = Some(JobState::Ended { result: ToolResult::text("{\"output\": \"film.mp4\"}"), files: vec![home.join("film.mp4")] });
        let r = hub.call(&mut backend, "media_job", &json!({"id": "m1", "wait_seconds": 120}));
        let about: Value = serde_json::from_str(r.content[0]["text"].as_str().unwrap()).unwrap();
        assert!(!r.is_error);
        assert_eq!((&about["state"], &about["files"]), (&json!("done"), &json!([home.join("film.mp4")])));
        assert_eq!(r.content[1]["text"], "{\"output\": \"film.mp4\"}");
        // The tool's own failure is the job's.
        backend.report = Some(JobState::Ended { result: ToolResult::error("cut failed (exit 2)"), files: Vec::new() });
        let r = hub.call(&mut backend, "media_job", &json!({"id": "m1", "wait_seconds": 0}));
        assert!(r.is_error && r.content[0]["text"].as_str().unwrap().contains("\"state\":\"failed\""), "{}", text_of(&r));
        // No answer at all (stopped, out of time).
        backend.report = Some(JobState::Failed("it did not finish within 120 minutes and was stopped.".into()));
        let r = hub.call(&mut backend, "media_job", &json!({"id": "m1", "wait_seconds": 5000}));
        assert!(r.is_error && text_of(&r).contains("media job m1 (cut): it did not finish within 120 minutes"), "{}", text_of(&r));
        // The wait: thirty seconds unless said, never over ten minutes.
        assert_eq!(backend.waits, [30, 120, 0, 600].map(Duration::from_secs));
        for (args, why) in [
            (json!({}), "needs `id`"),
            (json!({"id": "m1", "wait_seconds": -1}), "`wait_seconds` must be a number of seconds, 0 or more"),
            (json!({"id": "m1", "wait_seconds": "long"}), "`wait_seconds` must be a number of seconds, 0 or more"),
            (json!({"id": "m7"}), "no media job \"m7\" in this task"),
        ] {
            let r = hub.call(&mut backend, "media_job", &args);
            assert!(r.is_error && text_of(&r).contains(why), "{args}: {}", text_of(&r));
        }
        // It only reads: a task that only reads may ask too.
        assert!(text_of(&hub.call(&mut reading, "media_job", &json!({"id": "m1"}))).contains("no media job"));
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
