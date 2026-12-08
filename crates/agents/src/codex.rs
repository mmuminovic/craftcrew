//! Codex: `codex exec --json`, the prompt on stdin (`-`).
//!
//! ```text
//! codex -c forced_login_method="chatgpt" exec --json --skip-git-repo-check -C <task folder>
//!       --add-dir ~/CraftCrew/exchange [--add-dir …] <mode flags>
//!       [<the user's MCP servers off>]
//!       -c mcp_servers.craftcrew.command="<craftcrew>" -c mcp_servers.craftcrew.args=["mcp","--task","<id>"]
//!       -c mcp_servers.craftcrew.env_vars=["CRAFTCREW_HOME","CRAFTCREW_WORKSPACE"]
//!       [-c features.plugins=false [-c skills.config=[{path="…/SKILL.md",enabled=false},…]]]
//!       -c features.image_generation=false [-m <model>] [-c model_reasoning_effort="<effort>"] [--output-schema <file>] -
//! codex -c forced_login_method="chatgpt" exec resume <thread_id> --json --skip-git-repo-check
//!       <-c sandbox_mode=… | dangerous flag> <the same MCP, plugin and skill settings> [-m <model>]
//!       [-c model_reasoning_effort="<effort>"] [--output-schema <file>] -
//! ```
//!
//! - **The user's own skills, plugins and MCP servers stay out** (`isolate_skills`,
//!   `isolate_mcp`; both on by default), for a new and a resumed run alike, since a `-c` setting
//!   holds for one process. Checked on codex-cli 0.171.0 with `codex debug prompt-input` and `codex
//!   mcp list`, which send nothing to the model:
//!   - `isolate_skills`: [`PLUGINS_OFF`] (`-c features.plugins=false`, what `--disable plugins`
//!     sets) takes away every plugin with its skills, its hooks and its MCP servers. The key
//!     rather than the flag, because Codex refuses to start for a feature flag it does not know
//!     ("Unknown feature flag") but ignores an unknown key, so an older Codex still runs. Then one
//!     `-c skills.config=[{path="<SKILL.md>",enabled=false},…]` with every skill file of the user's
//!     ([`user_extras`]: under `~/.agents/skills`, however deep and through links, and under
//!     `~/.codex/skills`). A path that is not there does no harm. The CLI's own skills in
//!     `~/.codex/skills/.system` are never listed and stay: `imagegen` is the way to pictures
//!     through the subscription. So do the skills in the task's own folder.
//!   - `isolate_mcp`: `-c mcp_servers.<name>.enabled=false` for each server in the user's
//!     `config.toml` but `craftcrew` (`mcp list`: `disabled`). A name that cannot be a bare key
//!     (a dot in it) goes in one `-c mcp_servers={"<name>"={enabled=false}}`, which must come
//!     first: an inline table for `mcp_servers` drops the dotted settings before it. Only servers
//!     that are in the file may be named: for any other, Codex stops with "invalid transport in
//!     `mcp_servers.<name>`".
//! - **No picture from Codex's own image tool in a task** ([`IMAGES_OFF`], what `--disable
//!   image_generation` sets), new and resumed alike: a Codex agent that used it would leave the
//!   file in `$CODEX_HOME/generated_images`, outside the task, with no trace and no count. Every
//!   agent asks the hub's `generate_image` instead, and that starts the one run with the tool on
//!   ([`image_command`]).
//! - The MCP hub is given with `-c`, so the user's `~/.codex/config.toml` stays untouched. Checked
//!   on codex-cli 0.162.1: `codex -c 'mcp_servers.craftcrew.command="/usr/local/bin/craftcrew"' -c
//!   'mcp_servers.craftcrew.args=["mcp","--task","abc123"]' mcp list` lists `craftcrew
//!   /usr/local/bin/craftcrew mcp --task abc123 enabled` (and `mcp get craftcrew` the same), so no
//!   temporary `CODEX_HOME` is needed. The values are TOML; a path is written as a JSON string,
//!   which is also a valid TOML basic string.
//! - Codex starts a stdio MCP server with only a few of its own variables (`HOME`, `PATH`,
//!   `LANG`, … — on 0.162.1 a server that dumps `env` saw no `CRAFTCREW_HOME`), so `craftcrew mcp` would
//!   look for the daemon of the default home. `env_vars` passes [`HUB_ENV_VARS`] on by name (a
//!   variable that is not set is left out); their values never land in the arguments.
//! - Unlike Claude there is no "only these servers": `-c mcp_servers={…}` is merged into the
//!   user's table, not put in its place, hence one setting per server of the user's (above).
//!   `--ignore-user-config` would leave the whole file out, the user's model and other choices
//!   with it, and `exec resume` would then not find what the session was started with.
//! - `exec resume` has no `-C` or `--add-dir`: a resumed run gets the task folder as the process's
//!   working directory (the runner always starts it there) and keeps the session's folders.
//! - `--skip-git-repo-check`: the task folder is not a git repository, and Codex refuses to run
//!   in one that is not without it.
//! - CraftCrew's instructions go at the start of the prompt of a new session (Codex has no system
//!   prompt file); a resumed session already has them.
//! - The effort is the config key `model_reasoning_effort` (in codex-cli 0.163.0; it has no flag
//!   for it), set with `-c` for a new and a resumed session alike; its values are a model's
//!   `supported_reasoning_levels` (`codex debug models`).
//! - Codex has no `--max-turns`: the parser counts the finished items (all but reasoning) and asks
//!   the runner to stop the process when there are more than `max_turns`.
//!
//! Parser: `thread.started` → `SessionStarted`; `agent_message` → `Text`; `mcp_tool_call` →
//! `ToolCall` / `ToolResult` (+ `Screenshot` for the hub's `app_screenshot`); `turn.completed`
//! → `Usage` (`input_tokens` includes the cached ones; no context size) + `Done` with the last message; `error` / `turn.failed` → `LimitReached` when it is
//! the usage limit ([`detect_limit`]), `Error` otherwise, and `turn.failed` → `Done { ok: false }`.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use craftcrew_proto::{AgentEvent, AgentKind, CraftApp};
use serde_json::Value;

use crate::adapter::{AgentAdapter, AgentRunOptions, CommandSpec, LineParser};
use crate::claude::{EXCHANGE_DIR, SCREENSHOT_TOOL, summarize};
use crate::limits::detect_limit;
use crate::permissions::{PermissionArgsOpts, permission_args};
use crate::spawn::CODEX_FORCE_CHATGPT_ARGS;

/// Codex's live web search, for `exec` and `exec resume` alike (codex-cli 0.163.0).
pub const WEB_SEARCH: &str = "web_search=\"live\"";

/// The CraftCrew hub's name among Codex's MCP servers: never turned off.
pub const HUB_SERVER: &str = "craftcrew";

/// Turns Codex's plugins off for one run (what `--disable plugins` sets): their skills, hooks and
/// MCP servers.
pub const PLUGINS_OFF: &str = "features.plugins=false";

/// Turns Codex's own image tool off for one run (what `--disable image_generation` sets). Every
/// task's run gets it: a picture is made only through the hub's `generate_image`, which logs the
/// prompt, counts the pictures of a message and asks the user past the limit. The key rather
/// than the flag, as for [`PLUGINS_OFF`]: a Codex that does not know the feature still starts.
pub const IMAGES_OFF: &str = "features.image_generation=false";

/// Turns the image tool on: for the run that makes one picture ([`image_command`]).
pub const IMAGES_ON: &str = "features.image_generation=true";

/// Under `~/.codex/skills`: the CLI's own skills (`imagegen`, …), which stay.
pub const SYSTEM_SKILLS_DIR: &str = ".system";

/// A skill's file.
const SKILL_FILE: &str = "SKILL.md";

/// How deep under a skills folder a `SKILL.md` is looked for, and how many are listed at most (a
/// link that leads back up ends there instead of going round).
const SKILL_DEPTH: usize = 8;
const SKILL_FILES_MAX: usize = 2000;

/// What `craftcrew mcp` needs of the agent's environment to reach the right daemon.
pub const HUB_ENV_VARS: &[&str] = &["CRAFTCREW_HOME", "CRAFTCREW_WORKSPACE"];

#[derive(Debug, Clone, Copy, Default)]
pub struct CodexAdapter;

impl AgentAdapter for CodexAdapter {
    fn kind(&self) -> AgentKind {
        AgentKind::Codex
    }

    fn build_command(&self, opts: &AgentRunOptions) -> CommandSpec {
        let mut args: Vec<String> = CODEX_FORCE_CHATGPT_ARGS.iter().map(|a| (*a).to_owned()).collect();
        args.push("exec".to_owned());
        let is_resume = opts.resume_session_id.is_some();
        if let Some(thread) = &opts.resume_session_id {
            args.extend(["resume".to_owned(), thread.clone()]);
        }
        args.extend(["--json".to_owned(), "--skip-git-repo-check".to_owned()]);
        if !is_resume {
            args.extend(["-C".to_owned(), opts.cwd.display().to_string()]);
            for dir in std::iter::once(opts.workspace_dir.join(EXCHANGE_DIR)).chain(opts.extra_dirs.iter().cloned()) {
                args.extend(["--add-dir".to_owned(), dir.display().to_string()]);
            }
        }
        args.extend(permission_args(AgentKind::Codex, opts.permission, &PermissionArgsOpts::of(opts, is_resume)));
        // Live web search (references, templates, stock pictures; files are saved with the hub's
        // `fetch_file`). A setting rather than `--search`, which `exec resume` does not take.
        args.extend(["-c".to_owned(), WEB_SEARCH.to_owned()]);
        // The user's own MCP servers off, before the hub's keys (an inline table would drop them).
        if opts.isolate_mcp {
            args.extend(mcp_off_args(&opts.codex_user_mcp_servers));
        }
        if let Some(hub) = &opts.mcp_hub {
            args.extend(["-c".to_owned(), format!("mcp_servers.craftcrew.command={}", toml_string(&hub.craftcrew.display().to_string()))]);
            let list: Vec<String> = hub.args().iter().map(|a| toml_string(a)).collect();
            args.extend(["-c".to_owned(), format!("mcp_servers.craftcrew.args=[{}]", list.join(","))]);
            let vars: Vec<String> = HUB_ENV_VARS.iter().map(|v| toml_string(v)).collect();
            args.extend(["-c".to_owned(), format!("mcp_servers.craftcrew.env_vars=[{}]", vars.join(","))]);
        }
        // The user's plugins and skills off; the CLI's own skills and the folder's stay.
        if opts.isolate_skills {
            args.extend(["-c".to_owned(), PLUGINS_OFF.to_owned()]);
            if let Some(setting) = skills_off(&opts.codex_user_skills) {
                args.extend(["-c".to_owned(), setting]);
            }
        }
        // No picture from Codex's own tool in a task: only through the hub's `generate_image`.
        args.extend(["-c".to_owned(), IMAGES_OFF.to_owned()]);
        if let Some(model) = &opts.model {
            args.extend(["-m".to_owned(), model.clone()]);
        }
        if let Some(effort) = &opts.effort {
            args.extend(["-c".to_owned(), format!("model_reasoning_effort={}", toml_string(effort))]);
        }
        if let Some(schema) = &opts.output_schema {
            args.extend(["--output-schema".to_owned(), schema.display().to_string()]);
        }
        args.push("-".to_owned());
        let prompt = match (&opts.instructions, is_resume) {
            (Some(instructions), false) => format!("{}\n\n---\n\n{}", instructions.trim_end(), opts.prompt),
            _ => opts.prompt.clone(),
        };
        CommandSpec { bin: opts.bin.clone().unwrap_or_else(|| PathBuf::from("codex")), args, stdin: Some(prompt) }
    }

    fn new_parser(&self, opts: &AgentRunOptions) -> Box<dyn LineParser> {
        Box::new(CodexParser::new(opts.max_turns))
    }
}

/// One picture from Codex's own image tool, for the hub's `generate_image`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageRun {
    /// An empty folder of its own: the run's working root.
    pub cwd: PathBuf,
    /// What to make (`craftcrew_core::generate::generator_prompt`); goes on stdin.
    pub prompt: String,
    /// Pictures to go by, absolute.
    pub references: Vec<PathBuf>,
    /// The CLI to run; `None`: `codex`.
    pub bin: Option<PathBuf>,
}

/// The command for one picture:
///
/// ```text
/// codex -c forced_login_method="chatgpt" exec [-i <reference>]… --json --skip-git-repo-check
///       --ephemeral --ignore-user-config --ignore-rules -C <cwd> --sandbox read-only
///       -c features.image_generation=true -c features.plugins=false -c model_reasoning_effort="low" -
/// ```
///
/// - Only generation: the image tool on, nothing of the user's loaded (`--ignore-user-config`: no
///   MCP servers, model or profile of theirs; the sign-in still comes from `CODEX_HOME`,
///   `--ignore-rules`, plugins off), no hub, a read-only sandbox in an empty folder, and no
///   session kept (`--ephemeral`), so the user's Codex history does not fill with one-picture
///   conversations.
/// - `-i` takes several files, so each reference has its own `-i` and they stand before the
///   other options: what follows the last one is an option, never taken for a file.
/// - **Not confirmed by a real run** (docs/SMOKE.md › How to check an agent's image tool; `cargo
///   xtask smoke --generate codex` runs exactly this command): that `codex exec` offers the image
///   tool at all, that it saves the picture under a read-only sandbox and with `--ephemeral`,
///   and that `-i` files reach the tool as references. What the run leaves is read by
///   [`image_output`].
pub fn image_command(run: &ImageRun) -> CommandSpec {
    let mut args: Vec<String> = CODEX_FORCE_CHATGPT_ARGS.iter().map(|a| (*a).to_owned()).collect();
    args.push("exec".to_owned());
    for reference in &run.references {
        args.extend(["-i".to_owned(), reference.display().to_string()]);
    }
    args.extend(["--json", "--skip-git-repo-check", "--ephemeral", "--ignore-user-config", "--ignore-rules", "-C"].map(str::to_owned));
    args.push(run.cwd.display().to_string());
    args.extend(["--sandbox", "read-only", "-c", IMAGES_ON, "-c", PLUGINS_OFF, "-c", "model_reasoning_effort=\"low\"", "-"].map(str::to_owned));
    CommandSpec { bin: run.bin.clone().unwrap_or_else(|| PathBuf::from("codex")), args, stdin: Some(run.prompt.clone()) }
}

/// What an image run left, as far as its output says ([`image_output`]).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ImageOutput {
    /// Files the output names as the picture, the most trusted first: the image tool's own item,
    /// then the agent's answer, then any other event. None of them is checked here.
    pub named: Vec<PathBuf>,
    /// Folders the picture may be in when nothing names it: where Codex keeps what its tool made.
    pub folders: Vec<PathBuf>,
    /// The prompt as the tool rewrote it.
    pub revised_prompt: Option<String>,
    /// The agent's last message.
    pub answer: Option<String>,
    /// The run's own error (`error`, `turn.failed`), when it printed one.
    pub error: Option<String>,
}

const PICTURE_TYPES: &[&str] = &["png", "jpg", "jpeg", "webp"];

fn is_picture_path(text: &str) -> bool {
    let path = Path::new(text);
    path.is_absolute() && path.extension().and_then(|e| e.to_str()).is_some_and(|e| PICTURE_TYPES.iter().any(|p| e.eq_ignore_ascii_case(p)))
}

/// Every string in `v` that is the absolute path of a picture.
fn picture_paths(v: &Value, out: &mut Vec<PathBuf>) {
    match v {
        Value::String(s) if is_picture_path(s.trim()) => out.push(PathBuf::from(s.trim())),
        Value::Array(list) => list.iter().for_each(|x| picture_paths(x, out)),
        Value::Object(map) => map.values().for_each(|x| picture_paths(x, out)),
        _ => {}
    }
}

/// What the image run printed (`stdout`, the `--json` events) says of the picture; `codex_home`
/// is the run's `CODEX_HOME` (`~/.codex`).
///
/// **Every fact that no real run has confirmed yet is in this one function** (the audit found
/// them in Codex's binary and its `imagegen` skill, not in a run; `cargo xtask smoke --generate
/// codex` records what a real run prints, and this function is then made to fit):
///
/// 1. *The event.* The binary has an `ImageGenerationItem` with `saved_path` and
///    `revised_prompt`, so the picture is expected as `item.completed` with an item whose type
///    names an image (`image_generation`) and whose `saved_path` is the file. Whether `codex exec
///    --json` prints that item at all is not known.
/// 2. *The file.* Codex's own skill says the tool saves under `$CODEX_HOME/generated_images/`;
///    the layout below it is not known.
///
/// So nothing here depends on one of them alone: the item's path comes first, then picture paths
/// in the agent's answer (the prompt asks for the path on a line of its own), then any picture
/// path in any event, and `folders` names where to look for a new file when nothing was named.
pub fn image_output(stdout: &str, codex_home: &Path) -> ImageOutput {
    let (mut from_tool, mut from_answer, mut from_events) = (Vec::new(), Vec::new(), Vec::new());
    let mut out = ImageOutput { folders: vec![codex_home.join("generated_images")], ..ImageOutput::default() };
    for v in stdout.lines().filter_map(|l| serde_json::from_str::<Value>(l).ok()) {
        match v["type"].as_str() {
            Some("error") => out.error = v["message"].as_str().map(str::to_owned).or(out.error),
            Some("turn.failed") => out.error = v["error"]["message"].as_str().map(str::to_owned).or(out.error),
            _ => {}
        }
        let item = &v["item"];
        let kind = item["type"].as_str().unwrap_or_default();
        if v["type"] == "item.completed" && kind == "agent_message" {
            if let Some(text) = item["text"].as_str().filter(|t| !t.trim().is_empty()) {
                out.answer = Some(text.to_owned());
                from_answer = text.lines().map(|l| l.trim().trim_matches('`')).filter(|l| is_picture_path(l)).map(PathBuf::from).collect();
            }
        } else if kind.contains("image") {
            for key in ["saved_path", "savedPath", "path"] {
                if let Some(path) = item[key].as_str().filter(|p| !p.trim().is_empty()) {
                    from_tool.push(PathBuf::from(path.trim()));
                }
            }
            if let Some(revised) = item["revised_prompt"].as_str().or_else(|| item["revisedPrompt"].as_str()).filter(|r| !r.trim().is_empty()) {
                out.revised_prompt = Some(revised.trim().to_owned());
            }
            picture_paths(item, &mut from_events);
        } else {
            picture_paths(&v, &mut from_events);
        }
    }
    for path in from_tool.into_iter().chain(from_answer).chain(from_events) {
        if !out.named.contains(&path) {
            out.named.push(path);
        }
    }
    out
}

/// A TOML basic string: a JSON string is one (`"`, `\\`, `\n`, `\uXXXX` escapes).
fn toml_string(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_else(|_| format!("\"{}\"", s.replace(['"', '\\'], "")))
}

/// Whether `name` can be written as a bare key in a dotted `-c` setting.
fn bare_key(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// The `-c` settings that turn the user's MCP servers `names` off (never [`HUB_SERVER`]): first
/// one inline table for the names that are no bare key, then a dotted setting per name.
fn mcp_off_args(names: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    let names: Vec<&str> = names.iter().map(String::as_str).filter(|n| !n.is_empty() && *n != HUB_SERVER && seen.insert(*n)).collect();
    let mut args = Vec::new();
    let quoted: Vec<String> = names.iter().filter(|n| !bare_key(n)).map(|n| format!("{}={{enabled=false}}", toml_string(n))).collect();
    if !quoted.is_empty() {
        args.extend(["-c".to_owned(), format!("mcp_servers={{{}}}", quoted.join(","))]);
    }
    for name in names.iter().filter(|n| bare_key(n)) {
        args.extend(["-c".to_owned(), format!("mcp_servers.{name}.enabled=false")]);
    }
    args
}

/// `skills.config=[{path="…",enabled=false},…]` for the skill files `files`; `None` without any.
fn skills_off(files: &[PathBuf]) -> Option<String> {
    if files.is_empty() {
        return None;
    }
    let entries: Vec<String> = files.iter().map(|f| format!("{{path={},enabled=false}}", toml_string(&f.display().to_string()))).collect();
    Some(format!("skills.config=[{}]", entries.join(",")))
}

/// What a Codex run loads of the user's own unless it is told not to.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CodexUserExtras {
    /// Every `SKILL.md` under `~/.agents/skills` and `~/.codex/skills` (the CLI's own in
    /// [`SYSTEM_SKILLS_DIR`] apart), sorted.
    pub skills: Vec<PathBuf>,
    /// The plugins `config.toml` has and does not turn off (`name@marketplace`), sorted. Each may
    /// bring skills, hooks and MCP servers.
    pub plugins: Vec<String>,
    /// The MCP servers in `config.toml` but [`HUB_SERVER`], sorted.
    pub mcp_servers: Vec<String>,
}

/// Codex's own folder: `codex_home_var` (the variable `CODEX_HOME`) when set, else `<home>/.codex`.
pub fn codex_home(home: &Path, codex_home_var: Option<&std::ffi::OsStr>) -> PathBuf {
    match codex_home_var.filter(|v| !v.is_empty()) {
        Some(dir) => PathBuf::from(dir),
        None => home.join(".codex"),
    }
}

/// The user's own skills, plugins and MCP servers a Codex run would load: read from `home` (the
/// home folder) and `codex_home` ([`codex_home`]), nothing is changed. A `config.toml` that is
/// missing or does not parse names no plugins and no servers (and is logged).
pub fn user_extras(home: &Path, codex_home: &Path) -> CodexUserExtras {
    let mut skills = Vec::new();
    skill_files(&home.join(".agents").join("skills"), None, SKILL_DEPTH, &mut skills);
    skill_files(&codex_home.join("skills"), Some(SYSTEM_SKILLS_DIR), SKILL_DEPTH, &mut skills);
    skills.sort();
    skills.dedup();
    let config_file = codex_home.join("config.toml");
    let config = match std::fs::read_to_string(&config_file) {
        Ok(text) => text.parse::<toml::Table>().unwrap_or_else(|e| {
            log::warn!("{}: {e}; the user's Codex MCP servers and plugins are not known", config_file.display());
            toml::Table::new()
        }),
        Err(_) => toml::Table::new(),
    };
    let table = |key: &str| config.get(key).and_then(toml::Value::as_table);
    let mut mcp_servers: Vec<String> = table("mcp_servers").map(|t| t.keys().filter(|n| *n != HUB_SERVER).cloned().collect()).unwrap_or_default();
    mcp_servers.sort_unstable();
    let off = |plugin: &toml::Value| plugin.get("enabled").and_then(toml::Value::as_bool) == Some(false);
    let mut plugins: Vec<String> =
        table("plugins").map(|t| t.iter().filter(|(_, plugin)| !off(plugin)).map(|(name, _)| name.clone()).collect()).unwrap_or_default();
    plugins.sort_unstable();
    CodexUserExtras { skills, plugins, mcp_servers }
}

/// Every `SKILL.md` under `dir`, through links, at most `depth` folders down; `skip`: a folder
/// directly in `dir` that is left out.
fn skill_files(dir: &Path, skip: Option<&str>, depth: usize, found: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let mut entries: Vec<PathBuf> = entries.filter_map(Result::ok).map(|e| e.path()).collect();
    entries.sort();
    for path in entries {
        if found.len() >= SKILL_FILES_MAX {
            return;
        }
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        // `metadata` follows a link: a linked skill folder counts, as it does for Codex.
        let Ok(meta) = std::fs::metadata(&path) else { continue };
        if meta.is_file() && name == SKILL_FILE {
            found.push(path);
        } else if meta.is_dir() && depth > 0 && skip != Some(name.as_str()) {
            skill_files(&path, None, depth - 1, found);
        }
    }
}

/// `codex exec --json` → events.
#[derive(Debug, Default)]
pub struct CodexParser {
    max_turns: Option<u32>,
    /// Finished items that count as steps.
    steps: u32,
    started: HashSet<String>,
    last_message: Option<String>,
    last_error: Option<String>,
    turns: u32,
    stop: Option<String>,
}

impl CodexParser {
    pub fn new(max_turns: Option<u32>) -> Self {
        Self { max_turns, ..Self::default() }
    }

    fn tool_name(item: &Value) -> String {
        format!("mcp__{}__{}", item["server"].as_str().unwrap_or("?"), item["tool"].as_str().unwrap_or("?"))
    }

    fn item_started(&mut self, item: &Value) -> Vec<AgentEvent> {
        if item["type"] != "mcp_tool_call" {
            return Vec::new();
        }
        if let Some(id) = item["id"].as_str() {
            self.started.insert(id.to_owned());
        }
        vec![AgentEvent::ToolCall { name: Self::tool_name(item), input: item["arguments"].clone() }]
    }

    fn item_completed(&mut self, item: &Value) -> Vec<AgentEvent> {
        let kind = item["type"].as_str().unwrap_or_default();
        if kind != "reasoning" {
            self.steps += 1;
        }
        let mut events = match kind {
            "agent_message" => match item["text"].as_str().filter(|t| !t.trim().is_empty()) {
                Some(text) => {
                    self.last_message = Some(text.to_owned());
                    vec![AgentEvent::Text { text: text.to_owned() }]
                }
                None => Vec::new(),
            },
            "mcp_tool_call" => {
                let mut events = Vec::new();
                let id = item["id"].as_str().unwrap_or_default();
                if !self.started.remove(id) {
                    events.push(AgentEvent::ToolCall { name: Self::tool_name(item), input: item["arguments"].clone() });
                }
                let ok = item["status"] == "completed" && item["error"].is_null();
                let text = if ok { result_text(&item["result"]) } else { item["error"]["message"].as_str().unwrap_or("error").to_owned() };
                events.push(AgentEvent::ToolResult { name: Some(Self::tool_name(item)), ok, summary: summarize(&text) });
                if ok && item["tool"] == SCREENSHOT_TOOL {
                    events.extend(screenshot(&item["arguments"], &text));
                }
                events
            }
            _ => Vec::new(),
        };
        if let Some(max) = self.max_turns
            && self.steps > max
            && self.stop.is_none()
        {
            let why = crate::adapter::turns_exceeded(Some(max));
            self.stop = Some(why.clone());
            events.push(AgentEvent::Done { ok: false, final_text: Some(why) });
        }
        events
    }

    /// An `error` or `turn.failed` message: the usage limit, or an error (each message once).
    fn failure(&mut self, message: &str) -> Vec<AgentEvent> {
        if self.last_error.as_deref() == Some(message) {
            return Vec::new();
        }
        self.last_error = Some(message.to_owned());
        match detect_limit(AgentKind::Codex, message) {
            Some(limit) => vec![limit.event()],
            None => vec![AgentEvent::Error { message: message.to_owned() }],
        }
    }
}

impl LineParser for CodexParser {
    fn parse_line(&mut self, line: &str) -> Vec<AgentEvent> {
        // Stopped for too many steps: what follows is the process going down.
        if self.stop.is_some() {
            return Vec::new();
        }
        let Ok(v) = serde_json::from_str::<Value>(line) else {
            log::debug!("codex: not JSON: {line}");
            return Vec::new();
        };
        match v["type"].as_str() {
            Some("thread.started") => {
                v["thread_id"].as_str().map(|id| AgentEvent::SessionStarted { session_id: id.to_owned() }).into_iter().collect()
            }
            Some("item.started") => self.item_started(&v["item"]),
            Some("item.completed") => self.item_completed(&v["item"]),
            Some("turn.completed") => {
                self.turns += 1;
                let usage = &v["usage"];
                vec![
                    AgentEvent::Usage {
                        input_tokens: usage["input_tokens"].as_u64(),
                        output_tokens: usage["output_tokens"].as_u64(),
                        turns: Some(self.steps.max(self.turns)),
                        cache_read_tokens: usage["cached_input_tokens"].as_u64(),
                        cache_write_tokens: usage["cache_write_input_tokens"].as_u64(),
                        // Codex does not report the size of a single request.
                        context_tokens: None,
                    },
                    AgentEvent::Done { ok: true, final_text: self.last_message.clone() },
                ]
            }
            Some("error") => self.failure(v["message"].as_str().unwrap_or("error")),
            Some("turn.failed") => {
                let message = v["error"]["message"].as_str().unwrap_or("Codex did not finish the task").to_owned();
                let mut events = self.failure(&message);
                events.push(AgentEvent::Done { ok: false, final_text: Some(message) });
                events
            }
            _ => Vec::new(),
        }
    }

    fn stop_reason(&self) -> Option<&str> {
        self.stop.as_deref()
    }
}

/// The text of an MCP result: its text items (`[image]` for an image).
fn result_text(result: &Value) -> String {
    let Some(content) = result["content"].as_array() else { return String::new() };
    content
        .iter()
        .map(|c| match c["type"].as_str() {
            Some("text") => c["text"].as_str().unwrap_or_default().to_owned(),
            Some("image") => "[image]".to_owned(),
            _ => String::new(),
        })
        .filter(|t| !t.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn screenshot(arguments: &Value, result: &str) -> Option<AgentEvent> {
    let app: CraftApp = arguments["app"].as_str()?.parse().ok()?;
    let parsed: Value = serde_json::from_str(result).ok()?;
    Some(AgentEvent::Screenshot { app, path: parsed["path"].as_str()?.to_owned() })
}

#[cfg(test)]
mod tests {
    use craftcrew_proto::PermissionMode;

    use super::*;
    use crate::adapter::McpHub;

    fn opts() -> AgentRunOptions {
        let mut o = AgentRunOptions::new("/Users/ana/CraftCrew/tasks/abc123", "/Users/ana/CraftCrew", "Draw a logo", PermissionMode::Standard);
        o.mcp_hub = Some(McpHub { craftcrew: "/Applications/CraftCrew.app/Contents/MacOS/craftcrew".into(), task_id: "abc123".into() });
        o.instructions = Some("You are an CraftCrew agent. Work only through the apps' tools.\n".into());
        o
    }

    fn strings(s: &[&str]) -> Vec<String> {
        s.iter().map(|a| (*a).to_owned()).collect()
    }

    #[test]
    fn material_is_not_made_writable() {
        let mut o = AgentRunOptions::new("/Users/ana/CraftCrew/tasks/abc123", "/Users/ana/CraftCrew", "x", PermissionMode::Standard);
        o.read_dirs = vec!["/Users/ana/Pictures/Concert".into()];
        // Codex's sandbox reads everywhere; `--add-dir` would let it write there.
        assert!(!CodexAdapter.build_command(&o).args.iter().any(|a| a.contains("Pictures/Concert")));
    }

    /// The words of `args` that are `-c` settings whose key starts with `prefix`.
    fn settings<'a>(args: &'a [String], prefix: &str) -> Vec<&'a str> {
        args.windows(2).filter(|w| w[0] == "-c" && w[1].starts_with(prefix)).map(|w| w[1].as_str()).collect()
    }

    /// The user's own skills, plugins and MCP servers are turned off for a new and for a resumed
    /// run, each switch on its own, and with both off nothing of it is sent.
    #[test]
    fn the_users_skills_plugins_and_servers_stay_out() {
        let mut o = opts();
        o.codex_user_skills = vec!["/Users/ana/.agents/skills/ffmpeg-skill/SKILL.md".into(), "/Users/ana/.codex/skills/my \"own\"/SKILL.md".into()];
        o.codex_user_mcp_servers = vec!["node_repl".into(), "rea".into(), "craftcrew".into(), "chrome.devtools".into(), "rea".into()];
        let skills_off = r#"skills.config=[{path="/Users/ana/.agents/skills/ffmpeg-skill/SKILL.md",enabled=false},{path="/Users/ana/.codex/skills/my \"own\"/SKILL.md",enabled=false}]"#;
        let hub = |args: &[String]| settings(args, "mcp_servers.craftcrew.").len();
        for resume in [None, Some("0199fa4e-1111-7000-8000-000000000001")] {
            o.resume_session_id = resume.map(str::to_owned);
            (o.isolate_skills, o.isolate_mcp) = (true, true);
            let args = CodexAdapter.build_command(&o).args;
            assert_eq!(settings(&args, "features.plugins"), ["features.plugins=false"], "resume={resume:?}");
            assert_eq!(settings(&args, "skills."), [skills_off], "resume={resume:?}");
            // The hub is never turned off; a name with a dot goes in an inline table, first.
            assert_eq!(
                settings(&args, "mcp_servers").get(..3).unwrap(),
                [r#"mcp_servers={"chrome.devtools"={enabled=false}}"#, "mcp_servers.node_repl.enabled=false", "mcp_servers.rea.enabled=false"],
                "resume={resume:?}"
            );
            assert_eq!(hub(&args), 3, "the hub's own settings follow");
            assert_eq!(args.last().map(String::as_str), Some("-"), "the prompt still comes on stdin");
            assert_eq!(args.iter().any(|a| a == "resume"), resume.is_some());

            // Only the skills switch: plugins and skills off, the user's servers as they are.
            (o.isolate_skills, o.isolate_mcp) = (true, false);
            let args = CodexAdapter.build_command(&o).args;
            assert_eq!((settings(&args, "features.plugins").len(), settings(&args, "skills.").len()), (1, 1));
            assert_eq!(settings(&args, "mcp_servers").len(), 3, "only the hub: {args:?}");

            // Only the servers switch.
            (o.isolate_skills, o.isolate_mcp) = (false, true);
            let args = CodexAdapter.build_command(&o).args;
            assert!(settings(&args, "features.plugins").is_empty() && settings(&args, "skills.").is_empty(), "{args:?}");
            assert_eq!(settings(&args, "mcp_servers").len(), 6);

            // Isolation off: not one of the flags, whatever the user has.
            (o.isolate_skills, o.isolate_mcp) = (false, false);
            let args = CodexAdapter.build_command(&o).args;
            assert!(settings(&args, "features.plugins").is_empty() && settings(&args, "skills.").is_empty(), "{args:?}");
            assert_eq!(settings(&args, "mcp_servers"), settings(&args, "mcp_servers.craftcrew."), "only the hub: {args:?}");
            assert!(!args.iter().any(|a| a.contains("enabled=false") || a == "--disable"), "{args:?}");
        }
        // Nothing of the user's to turn off: only the plugins switch, and no empty list.
        let args = CodexAdapter.build_command(&opts()).args;
        assert_eq!(settings(&args, "features.plugins"), ["features.plugins=false"]);
        assert!(settings(&args, "skills.").is_empty() && !args.iter().any(|a| a.contains("enabled=false")), "{args:?}");
    }

    /// What is read from the user's folders: every `SKILL.md` but the CLI's own, the servers but
    /// the hub, the plugins that are on. Nothing is written.
    #[test]
    fn the_users_extras_are_read_from_their_folders() {
        let home = tempfile::tempdir().unwrap();
        let h = home.path();
        let skill = |rel: &str| {
            let dir = h.join(rel);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("SKILL.md"), "---\nname: x\ndescription: y\n---\n").unwrap();
        };
        skill(".agents/skills/alpha");
        skill(".agents/skills/nested/deep/beta");
        skill(".codex/skills/legacy");
        skill(".codex/skills/.system/imagegen");
        skill("elsewhere/gamma");
        std::fs::write(h.join(".agents/skills/alpha/notes.md"), "not a skill").unwrap();
        std::os::unix::fs::symlink(h.join("elsewhere/gamma"), h.join(".agents/skills/gamma")).unwrap();
        // A link that leads back up does not go round for ever.
        std::os::unix::fs::symlink(h.join(".agents/skills"), h.join(".agents/skills/nested/loop")).unwrap();
        std::fs::write(
            h.join(".codex/config.toml"),
            "model = \"gpt-6\"\n[mcp_servers.rea]\ncommand = \"rea\"\n[mcp_servers.rea.env]\nA = \"b\"\n[mcp_servers.craftcrew]\ncommand = \"x\"\n[mcp_servers.\"two.dots\"]\ncommand = \"y\"\n[plugins.\"ecc@ecc\"]\nenabled = true\n[plugins.\"off@market\"]\nenabled = false\n[plugins.\"bare@market\"]\n",
        )
        .unwrap();
        let codex = codex_home(h, None);
        assert_eq!(codex, h.join(".codex"));
        let extras = user_extras(h, &codex);
        let rel: Vec<String> = extras.skills.iter().map(|p| p.strip_prefix(h).unwrap().display().to_string()).collect();
        let direct: Vec<&str> = rel.iter().map(String::as_str).filter(|p| !p.contains("/loop/")).collect();
        assert_eq!(
            direct,
            [
                ".agents/skills/alpha/SKILL.md",
                ".agents/skills/gamma/SKILL.md",
                ".agents/skills/nested/deep/beta/SKILL.md",
                ".codex/skills/legacy/SKILL.md"
            ]
        );
        assert!(!rel.iter().any(|p| p.contains(".system")), "the CLI's own skills are never listed: {rel:?}");
        assert!(rel.len() < SKILL_FILES_MAX, "the loop ends: {}", rel.len());
        assert_eq!(extras.mcp_servers, ["rea", "two.dots"]);
        assert_eq!(extras.plugins, ["bare@market", "ecc@ecc"]);

        // `CODEX_HOME` elsewhere; no config and no skills there: nothing, and no error.
        let other = tempfile::tempdir().unwrap();
        assert_eq!(codex_home(h, Some(other.path().as_os_str())), other.path());
        assert_eq!(codex_home(h, Some(std::ffi::OsStr::new(""))), h.join(".codex"));
        let extras = user_extras(other.path(), other.path());
        assert_eq!(extras, CodexUserExtras::default());
        // A config that does not parse names nothing rather than failing the task.
        std::fs::write(other.path().join("config.toml"), "[mcp_servers.rea\ncommand = ").unwrap();
        assert_eq!(user_extras(other.path(), other.path()), CodexUserExtras::default());
    }

    #[test]
    fn a_new_session() {
        let spec = CodexAdapter.build_command(&opts());
        assert_eq!(spec.bin, PathBuf::from("codex"));
        assert_eq!(
            spec.args,
            strings(&[
                "-c",
                "forced_login_method=\"chatgpt\"",
                "exec",
                "--json",
                "--skip-git-repo-check",
                "-C",
                "/Users/ana/CraftCrew/tasks/abc123",
                "--add-dir",
                "/Users/ana/CraftCrew/exchange",
                "--sandbox",
                "workspace-write",
                "-c",
                r#"web_search="live""#,
                "-c",
                r#"mcp_servers.craftcrew.command="/Applications/CraftCrew.app/Contents/MacOS/craftcrew""#,
                "-c",
                r#"mcp_servers.craftcrew.args=["mcp","--task","abc123"]"#,
                "-c",
                r#"mcp_servers.craftcrew.env_vars=["CRAFTCREW_HOME","CRAFTCREW_WORKSPACE"]"#,
                "-c",
                "features.plugins=false",
                "-c",
                "features.image_generation=false",
                "-",
            ])
        );
        // CraftCrew's instructions first, then the user's prompt.
        assert_eq!(spec.stdin.as_deref(), Some("You are an CraftCrew agent. Work only through the apps' tools.\n\n---\n\nDraw a logo"));
    }

    #[test]
    fn a_resumed_session() {
        let mut o = opts();
        o.resume_session_id = Some("0199d1a2-7c3e-7f10-9b2a-5e8d4c6f1a20".into());
        o.model = Some("gpt-5.5-codex".into());
        let spec = CodexAdapter.build_command(&o);
        assert_eq!(
            spec.args,
            strings(&[
                "-c",
                "forced_login_method=\"chatgpt\"",
                "exec",
                "resume",
                "0199d1a2-7c3e-7f10-9b2a-5e8d4c6f1a20",
                "--json",
                "--skip-git-repo-check",
                "-c",
                "sandbox_mode=\"workspace-write\"",
                "-c",
                r#"web_search="live""#,
                "-c",
                r#"mcp_servers.craftcrew.command="/Applications/CraftCrew.app/Contents/MacOS/craftcrew""#,
                "-c",
                r#"mcp_servers.craftcrew.args=["mcp","--task","abc123"]"#,
                "-c",
                r#"mcp_servers.craftcrew.env_vars=["CRAFTCREW_HOME","CRAFTCREW_WORKSPACE"]"#,
                "-c",
                "features.plugins=false",
                "-c",
                "features.image_generation=false",
                "-m",
                "gpt-5.5-codex",
                "-",
            ])
        );
        assert_eq!(spec.stdin.as_deref(), Some("Draw a logo"), "the session keeps the instructions");
        o.permission = PermissionMode::Dangerous;
        assert!(CodexAdapter.build_command(&o).args.contains(&"--dangerously-bypass-approvals-and-sandbox".to_owned()));
    }

    /// A task's own run never has Codex's image tool (new, resumed, in every permission mode, with
    /// or without the user's skills): pictures go through the hub's `generate_image`.
    #[test]
    fn a_tasks_run_has_the_image_tool_off() {
        let off = |o: &AgentRunOptions| {
            let args = CodexAdapter.build_command(o).args;
            args.windows(2).filter(|w| w[0] == "-c" && w[1] == IMAGES_OFF).count() == 1 && !args.iter().any(|a| a == IMAGES_ON)
        };
        assert_eq!(IMAGES_OFF, "features.image_generation=false");
        let mut o = opts();
        assert!(off(&o));
        o.isolate_skills = false;
        o.isolate_mcp = false;
        assert!(off(&o));
        for mode in [PermissionMode::Read, PermissionMode::Standard, PermissionMode::Auto, PermissionMode::Dangerous] {
            o.permission = mode;
            assert!(off(&o), "{mode}");
        }
        o.resume_session_id = Some("0199d1a2-7c3e-7f10-9b2a-5e8d4c6f1a20".into());
        assert!(off(&o), "a resumed run");
    }

    #[test]
    fn the_image_run_has_only_the_image_tool() {
        let mut run = ImageRun { cwd: "/tmp/gen".into(), prompt: "Make exactly one picture".into(), references: Vec::new(), bin: None };
        let spec = image_command(&run);
        assert_eq!(spec.bin, PathBuf::from("codex"));
        assert_eq!(
            spec.args,
            strings(&[
                "-c",
                "forced_login_method=\"chatgpt\"",
                "exec",
                "--json",
                "--skip-git-repo-check",
                "--ephemeral",
                "--ignore-user-config",
                "--ignore-rules",
                "-C",
                "/tmp/gen",
                "--sandbox",
                "read-only",
                "-c",
                "features.image_generation=true",
                "-c",
                "features.plugins=false",
                "-c",
                "model_reasoning_effort=\"low\"",
                "-",
            ])
        );
        // The prompt is on stdin, never an argument; no hub, no folder besides its own.
        assert_eq!(spec.stdin.as_deref(), Some("Make exactly one picture"));
        assert!(!spec.args.iter().any(|a| a.contains("mcp_servers") || a == "--add-dir" || a.contains("bypass") || a == IMAGES_OFF));

        // Each reference has its own `-i`, before the other options.
        run.references = vec!["/s/assets/product.png".into(), "/s/assets/person.jpg".into()];
        run.bin = Some("/opt/codex".into());
        let spec = image_command(&run);
        assert_eq!(spec.bin, PathBuf::from("/opt/codex"));
        assert_eq!(spec.args[2..7], strings(&["exec", "-i", "/s/assets/product.png", "-i", "/s/assets/person.jpg"]));
        assert_eq!(spec.args[7], "--json");
    }

    #[test]
    fn the_image_runs_output_names_the_picture() {
        let home = Path::new("/home/ana/.codex");
        // The tool's own item first, then the answer, then anything else; each once.
        let out = image_output(
            concat!(
                r#"{"type":"thread.started","thread_id":"t1"}"#,
                "\n",
                r#"{"type":"item.completed","item":{"id":"i0","type":"image_generation","saved_path":"/home/ana/.codex/generated_images/t1/ig_1.png","revised_prompt":" A glass jar "}}"#,
                "\n",
                r#"{"type":"item.completed","item":{"id":"i1","type":"command_execution","command":"ls","aggregated_output":"/tmp/other.webp"}}"#,
                "\n",
                r#"{"type":"item.completed","item":{"id":"i2","type":"agent_message","text":"Done.\n`/home/ana/.codex/generated_images/t1/ig_1.png`\n/home/ana/copy.JPG\nrelative/x.png"}}"#,
                "\n",
                "not json\n"
            ),
            home,
        );
        assert_eq!(
            out.named,
            [PathBuf::from("/home/ana/.codex/generated_images/t1/ig_1.png"), "/home/ana/copy.JPG".into(), "/tmp/other.webp".into()]
        );
        assert_eq!(out.folders, [PathBuf::from("/home/ana/.codex/generated_images")]);
        assert_eq!(out.revised_prompt.as_deref(), Some("A glass jar"));
        assert!(out.answer.as_deref().unwrap().starts_with("Done."));
        assert_eq!(out.error, None);

        // No item of the tool: the answer's path still counts, and the folder is there to look in.
        let out = image_output(r#"{"type":"item.completed","item":{"type":"agent_message","text":"/home/ana/.codex/generated_images/a.png"}}"#, home);
        assert_eq!(out.named, [PathBuf::from("/home/ana/.codex/generated_images/a.png")]);
        // Nothing named, and the run's own error.
        let out = image_output(
            concat!(
                r#"{"type":"error","message":"You've hit your usage limit."}"#,
                "\n",
                r#"{"type":"turn.failed","error":{"message":"You've hit your usage limit. Try again at 3:05 PM."}}"#
            ),
            home,
        );
        assert!(out.named.is_empty() && out.answer.is_none());
        assert_eq!(out.error.as_deref(), Some("You've hit your usage limit. Try again at 3:05 PM."));
        assert_eq!(image_output("", home), ImageOutput { folders: vec![home.join("generated_images")], ..ImageOutput::default() });
    }

    #[test]
    fn paths_are_toml_strings() {
        assert_eq!(toml_string(r#"/Volumes/My "disk"/craftcrew"#), r#""/Volumes/My \"disk\"/craftcrew""#);
        let v: toml::Table = toml::from_str(&format!("v = {}", toml_string(r#"C:\a "b""#))).unwrap();
        assert_eq!(v["v"].as_str(), Some(r#"C:\a "b""#));
    }

    #[test]
    fn errors_once_and_limits() {
        let mut p = CodexParser::new(None);
        assert!(matches!(p.parse_line(r#"{"type":"error","message":"Reconnecting... 1/5"}"#)[..], [AgentEvent::Error { .. }]));
        let failed = p.parse_line(r#"{"type":"turn.failed","error":{"message":"Reconnecting... 1/5"}}"#);
        assert_eq!(failed, [AgentEvent::Done { ok: false, final_text: Some("Reconnecting... 1/5".into()) }]);
        let mut p = CodexParser::new(None);
        let limit = p.parse_line(r#"{"type":"error","message":"You've hit your usage limit. Upgrade to Plus, or try again in 2 hours."}"#);
        assert!(matches!(limit[..], [AgentEvent::LimitReached { resets_at_ms: Some(_), .. }]), "{limit:?}");
        assert!(p.parse_line("not json").is_empty());
        assert!(p.parse_line(r#"{"type":"item.completed","item":{"type":"reasoning","text":"x"}}"#).is_empty());
    }

    #[test]
    fn too_many_steps_stop_the_run() {
        let mut p = CodexParser::new(Some(1));
        let msg = |i: u32| format!(r#"{{"type":"item.completed","item":{{"id":"item_{i}","type":"agent_message","text":"step {i}"}}}}"#);
        assert_eq!(p.parse_line(&msg(0)).len(), 1);
        assert_eq!(p.stop_reason(), None);
        let over = p.parse_line(&msg(1));
        let why = crate::adapter::turns_exceeded(Some(1));
        assert!(why.starts_with("The agent used up its maximum number of turns (1) before finishing."), "{why}");
        assert_eq!(over.last(), Some(&AgentEvent::Done { ok: false, final_text: Some(why.clone()) }));
        assert_eq!(p.stop_reason(), Some(why.as_str()));
        assert!(p.parse_line(&msg(2)).is_empty(), "nothing after the stop");
    }
}
