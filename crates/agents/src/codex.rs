//! Codex: `codex exec --json`, the prompt on stdin (`-`).
//!
//! ```text
//! codex -c forced_login_method="chatgpt" exec --json --skip-git-repo-check -C <task folder>
//!       --add-dir ~/CraftCrew/exchange [--add-dir …] <mode flags>
//!       [<the user's MCP servers off>]
//!       -c mcp_servers.craftcrew.command="<craftcrew>" -c mcp_servers.craftcrew.args=["mcp","--task","<id>"]
//!       -c mcp_servers.craftcrew.env_vars=["CRAFTCREW_HOME","CRAFTCREW_WORKSPACE"]
//!       -c mcp_servers.craftcrew.tool_timeout_sec=3900
//!       [-c features.plugins=false [-c skills.config=[{path="…/SKILL.md",enabled=false},…]]]
//!       [-m <model>] [-c model_reasoning_effort="<effort>"] [--output-schema <file>] -
//!       (with pictures: `--image <file>` for each after the mode flags, new and resumed alike,
//!       and the prompt ends with which file each one is)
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
//! `ToolCall` / `ToolResult` (+ `Screenshot` for the hub's `app_screenshot`). What Codex does
//! outside the hub is said too: `command_execution` → `ToolCall` [`SHELL_TOOL`] `{command}` when
//! it starts and `ToolResult` when it ends (`ok` only for `status: "completed"` with exit code 0;
//! the summary is what it printed); `file_change` → `ToolCall` [`PATCH_TOOL`] `{path, changes}`,
//! `ToolResult` and a `FileWritten` for every file it added or updated; `web_search` → `ToolCall`
//! [`SEARCH_TOOL`] `{query}` and `ToolResult`. A command with `status: "declined"` was refused:
//! the end of the turn names the refused calls in one `Error`
//! ([`crate::adapter::refused_event`]) and stays `Done { ok: true }` when Codex finished.
//! `todo_list`, `error` items and anything else are not events (they count as steps). The item
//! shapes follow Codex's `exec --json` schema and the names in the codex-cli 0.171.0 binary; a
//! real run with them was not recorded. `turn.completed`
//! → `Usage` (`input_tokens` includes the cached ones; no context size) + `Done` with the last message; `error` / `turn.failed` → `LimitReached` when it is
//! the usage limit ([`detect_limit`]), `Error` otherwise, and `turn.failed` → `Done { ok: false }`.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use craftcrew_proto::{AgentEvent, AgentKind, CraftApp};
use serde_json::{Value, json};

use crate::adapter::{AgentAdapter, AgentRunOptions, CommandSpec, LineParser};
use crate::claude::{EXCHANGE_DIR, SCREENSHOT_TOOL, summarize};
use crate::limits::detect_limit;
use crate::permissions::{PermissionArgsOpts, permission_args};
use crate::spawn::CODEX_FORCE_CHATGPT_ARGS;

/// Codex's live web search, for `exec` and `exec resume` alike (codex-cli 0.163.0).
pub const WEB_SEARCH: &str = "web_search=\"live\"";

/// The key of an MCP server's settings for how long one tool call may take, in seconds (60 when
/// left out: "Override the default 60s per-tool timeout for an MCP server").
pub const TOOL_TIMEOUT_KEY: &str = "tool_timeout_sec";

/// The CraftCrew hub's name among Codex's MCP servers: never turned off.
pub const HUB_SERVER: &str = "craftcrew";

/// Turns Codex's plugins off for one run (what `--disable plugins` sets): their skills, hooks and
/// MCP servers.
pub const PLUGINS_OFF: &str = "features.plugins=false";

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
        // The pictures of the prompt, one flag each (`--image` takes every word after it, and
        // what follows here is always a flag).
        for image in &opts.images {
            args.extend(["--image".to_owned(), image.file.display().to_string()]);
        }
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
            // Codex gives up on a tool after 60 s unless told; the hub follows an export for an hour.
            args.extend(["-c".to_owned(), format!("mcp_servers.craftcrew.{TOOL_TIMEOUT_KEY}={}", opts.mcp_tool_deadline.as_secs())]);
        }
        // The user's plugins and skills off; the CLI's own skills and the folder's stay.
        if opts.isolate_skills {
            args.extend(["-c".to_owned(), PLUGINS_OFF.to_owned()]);
            if let Some(setting) = skills_off(&opts.codex_user_skills) {
                args.extend(["-c".to_owned(), setting]);
            }
        }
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
        let mut prompt = match (&opts.instructions, is_resume) {
            (Some(instructions), false) => format!("{}\n\n---\n\n{}", instructions.trim_end(), opts.prompt),
            _ => opts.prompt.clone(),
        };
        if !opts.images.is_empty() {
            prompt.push_str(&format!("\n\n---\n{}", crate::adapter::pictures_note(&opts.images, "attached")));
        }
        CommandSpec { bin: opts.bin.clone().unwrap_or_else(|| PathBuf::from("codex")), args, stdin: Some(prompt) }
    }

    fn new_parser(&self, opts: &AgentRunOptions) -> Box<dyn LineParser> {
        Box::new(CodexParser::new(opts.max_turns))
    }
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

/// What Codex's own work outside the hub is called in the events: a shell command
/// (`command_execution`), a patch to files (`file_change`) and a web search (`web_search`).
pub const SHELL_TOOL: &str = "shell";
pub const PATCH_TOOL: &str = "apply_patch";
pub const SEARCH_TOOL: &str = "web_search";

/// `codex exec --json` → events.
#[derive(Debug, Default)]
pub struct CodexParser {
    max_turns: Option<u32>,
    /// Finished items that count as steps.
    steps: u32,
    started: HashSet<String>,
    /// The tool of each call that was refused (`status: "declined"`), said when the turn ends.
    refused: Vec<String>,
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

    /// The call a `command_execution` item is: `shell {command}`.
    fn shell_call(item: &Value) -> AgentEvent {
        AgentEvent::ToolCall { name: SHELL_TOOL.to_owned(), input: json!({"command": item["command"].as_str().unwrap_or_default()}) }
    }

    fn item_started(&mut self, item: &Value) -> Vec<AgentEvent> {
        // A patch and a search say what they are only when they finish.
        let call = match item["type"].as_str() {
            Some("mcp_tool_call") => AgentEvent::ToolCall { name: Self::tool_name(item), input: item["arguments"].clone() },
            Some("command_execution") => Self::shell_call(item),
            _ => return Vec::new(),
        };
        if let Some(id) = item["id"].as_str() {
            self.started.insert(id.to_owned());
        }
        vec![call]
    }

    /// A finished shell command: `{command, aggregated_output, exit_code, status}` with `status`
    /// `completed`, `failed` or `declined` (refused by the approval policy).
    fn command_finished(&mut self, item: &Value) -> Vec<AgentEvent> {
        let mut events = Vec::new();
        if !self.started.remove(item["id"].as_str().unwrap_or_default()) {
            events.push(Self::shell_call(item));
        }
        let output = item["aggregated_output"].as_str().unwrap_or_default();
        let code = item["exit_code"].as_i64();
        let (ok, summary) = match item["status"].as_str() {
            Some("declined") => {
                self.refused.push(SHELL_TOOL.to_owned());
                (false, "refused by the permission mode".to_owned())
            }
            status => {
                let ok = status == Some("completed") && code.is_none_or(|c| c == 0);
                let said = summarize(output);
                (ok, if said.is_empty() && !ok { code.map_or_else(|| "failed".to_owned(), |c| format!("exit code {c}")) } else { said })
            }
        };
        events.push(AgentEvent::ToolResult { name: Some(SHELL_TOOL.to_owned()), ok, summary });
        events
    }

    /// A finished patch: `{changes: [{path, kind: add|update|delete}], status}`. Every file it
    /// added or updated is a written file.
    fn files_changed(item: &Value) -> Vec<AgentEvent> {
        let changes: Vec<(&str, &str)> = item["changes"]
            .as_array()
            .map(|c| c.iter().filter_map(|c| Some((c["path"].as_str()?, c["kind"].as_str().unwrap_or("update")))).collect())
            .unwrap_or_default();
        let ok = item["status"] == "completed";
        let mut input = json!({"changes": item["changes"]});
        if let Some((path, _)) = changes.first() {
            input["path"] = json!(path);
        }
        // The result names the files; their whole paths are in the call.
        let file = |path: &str| Path::new(path).file_name().map_or_else(|| path.to_owned(), |n| n.to_string_lossy().into_owned());
        let said: Vec<String> = changes.iter().map(|(path, kind)| format!("{kind} {}", file(path))).collect();
        let summary = if ok { said.join(", ") } else { format!("the patch was not applied: {}", said.join(", ")) };
        let mut events = vec![
            AgentEvent::ToolCall { name: PATCH_TOOL.to_owned(), input },
            AgentEvent::ToolResult { name: Some(PATCH_TOOL.to_owned()), ok, summary: summarize(&summary) },
        ];
        if ok {
            events.extend(changes.iter().filter(|(_, kind)| *kind != "delete").map(|(path, _)| AgentEvent::FileWritten { path: (*path).to_owned() }));
        }
        events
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
            "command_execution" => self.command_finished(item),
            "file_change" => Self::files_changed(item),
            "web_search" => {
                let name = SEARCH_TOOL.to_owned();
                let input = json!({"query": item["query"].as_str().unwrap_or_default()});
                vec![
                    AgentEvent::ToolCall { name: name.clone(), input },
                    AgentEvent::ToolResult { name: Some(name), ok: true, summary: String::new() },
                ]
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
                let mut events: Vec<AgentEvent> = crate::adapter::refused_event(&std::mem::take(&mut self.refused)).into_iter().collect();
                events.extend([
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
                ]);
                events
            }
            Some("error") => self.failure(v["message"].as_str().unwrap_or("error")),
            Some("turn.failed") => {
                let message = v["error"]["message"].as_str().unwrap_or("Codex did not finish the task").to_owned();
                let mut events: Vec<AgentEvent> = crate::adapter::refused_event(&std::mem::take(&mut self.refused)).into_iter().collect();
                events.extend(self.failure(&message));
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
            assert_eq!(settings(&args, "features."), ["features.plugins=false"], "resume={resume:?}");
            assert_eq!(settings(&args, "skills."), [skills_off], "resume={resume:?}");
            // The hub is never turned off; a name with a dot goes in an inline table, first.
            assert_eq!(
                settings(&args, "mcp_servers").get(..3).unwrap(),
                [r#"mcp_servers={"chrome.devtools"={enabled=false}}"#, "mcp_servers.node_repl.enabled=false", "mcp_servers.rea.enabled=false"],
                "resume={resume:?}"
            );
            assert_eq!(hub(&args), 4, "the hub's own settings follow");
            assert_eq!(args.last().map(String::as_str), Some("-"), "the prompt still comes on stdin");
            assert_eq!(args.iter().any(|a| a == "resume"), resume.is_some());

            // Only the skills switch: plugins and skills off, the user's servers as they are.
            (o.isolate_skills, o.isolate_mcp) = (true, false);
            let args = CodexAdapter.build_command(&o).args;
            assert_eq!((settings(&args, "features.").len(), settings(&args, "skills.").len()), (1, 1));
            assert_eq!(settings(&args, "mcp_servers").len(), 4, "only the hub: {args:?}");

            // Only the servers switch.
            (o.isolate_skills, o.isolate_mcp) = (false, true);
            let args = CodexAdapter.build_command(&o).args;
            assert!(settings(&args, "features.").is_empty() && settings(&args, "skills.").is_empty(), "{args:?}");
            assert_eq!(settings(&args, "mcp_servers").len(), 7, "three of the user's off, four of the hub");

            // Isolation off: not one of the flags, whatever the user has.
            (o.isolate_skills, o.isolate_mcp) = (false, false);
            let args = CodexAdapter.build_command(&o).args;
            assert!(settings(&args, "features.").is_empty() && settings(&args, "skills.").is_empty(), "{args:?}");
            assert_eq!(settings(&args, "mcp_servers"), settings(&args, "mcp_servers.craftcrew."), "only the hub: {args:?}");
            assert!(!args.iter().any(|a| a.contains("enabled=false") || a == "--disable"), "{args:?}");
        }
        // Nothing of the user's to turn off: only the plugins switch, and no empty list.
        let args = CodexAdapter.build_command(&opts()).args;
        assert_eq!(settings(&args, "features."), ["features.plugins=false"]);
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
                "mcp_servers.craftcrew.tool_timeout_sec=3900",
                "-c",
                "features.plugins=false",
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
                "mcp_servers.craftcrew.tool_timeout_sec=3900",
                "-c",
                "features.plugins=false",
                "-m",
                "gpt-5.5-codex",
                "-",
            ])
        );
        assert_eq!(spec.stdin.as_deref(), Some("Draw a logo"), "the session keeps the instructions");
        o.permission = PermissionMode::Dangerous;
        assert!(CodexAdapter.build_command(&o).args.contains(&"--dangerously-bypass-approvals-and-sandbox".to_owned()));
    }

    /// Items as the stream may also give them: a command that was never announced, one that
    /// failed without printing, a patch without changes, an item of a kind not known here.
    #[test]
    fn commands_patches_and_searches_at_the_edges() {
        let mut p = CodexParser::new(None);
        let done = |p: &mut CodexParser, item: Value| p.parse_line(&json!({"type": "item.completed", "item": item}).to_string());
        assert_eq!(
            done(
                &mut p,
                json!({"id": "a", "type": "command_execution", "command": "false", "aggregated_output": "", "exit_code": 2, "status": "failed"})
            ),
            [
                AgentEvent::ToolCall { name: "shell".into(), input: json!({"command": "false"}) },
                AgentEvent::ToolResult { name: Some("shell".into()), ok: false, summary: "exit code 2".into() },
            ]
        );
        // `completed` with an exit code that is not 0 is not a success either.
        let events = done(
            &mut p,
            json!({"id": "b", "type": "command_execution", "command": "grep x", "aggregated_output": "", "exit_code": 1, "status": "completed"}),
        );
        assert_eq!(events.last(), Some(&AgentEvent::ToolResult { name: Some("shell".into()), ok: false, summary: "exit code 1".into() }));
        assert_eq!(
            done(&mut p, json!({"id": "c", "type": "file_change", "status": "completed"})),
            [
                AgentEvent::ToolCall { name: "apply_patch".into(), input: json!({"changes": null}) },
                AgentEvent::ToolResult { name: Some("apply_patch".into()), ok: true, summary: String::new() },
            ]
        );
        assert!(done(&mut p, json!({"id": "d", "type": "todo_list", "items": [{"text": "x", "completed": false}]})).is_empty());
        // Nothing was refused: the turn ends with its usage and nothing before it.
        let end = p.parse_line(r#"{"type":"turn.completed","usage":{"input_tokens":1,"output_tokens":1}}"#);
        assert!(matches!(end[..], [AgentEvent::Usage { turns: Some(4), .. }, AgentEvent::Done { ok: true, .. }]), "{end:?}");

        // Refused commands are named when the turn fails too, and only once.
        let mut p = CodexParser::new(None);
        for id in ["a", "b"] {
            done(
                &mut p,
                json!({"id": id, "type": "command_execution", "command": "rm -rf x", "aggregated_output": "", "exit_code": null, "status": "declined"}),
            );
        }
        let end = p.parse_line(r#"{"type":"turn.failed","error":{"message":"stopped"}}"#);
        assert_eq!(end.first(), Some(&AgentEvent::Error { message: "2 tool calls were refused by the permission mode: shell (2)".into() }));
        assert!(matches!(end.last(), Some(AgentEvent::Done { ok: false, .. })));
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
