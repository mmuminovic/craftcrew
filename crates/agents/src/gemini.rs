//! Gemini: `agy` (Antigravity CLI) in stream-json mode, the prompt on stdin.
//!
//! ```text
//! agy --input-format stream-json --output-format stream-json --print-timeout 24h
//!     [--conversation <conversation_id>] [--model <model>] [--effort <effort>]
//!     --add-dir ~/CraftCrew/exchange [--add-dir …] <mode flags>
//! stdin: {"event":"user","message":{"content":"<prompt>"}}
//! ```
//!
//! From the official headless page (`https://antigravity.google/docs/cli/headless/`); every flag
//! is in `agy --help` of agy 1.4.3 (`--print-timeout` there: "0 waits until the turn completes",
//! the default). No task has run through the real CLI yet.
//!
//! - `-p` / `--print` takes the prompt as its value (`agy -p "…"`), so it is not used: the prompt
//!   would be on the command line. `--input-format stream-json` reads `user` events from stdin
//!   instead (one JSON line each, "a prompt passed as a flag is dropped"), and the process exits
//!   once stdin is closed and the turn is over — the runner writes the prompt and closes it.
//! - `--print-timeout` is how long a run may wait for its answer, `5m` by default, which would end
//!   long tasks; CraftCrew stops a run itself (cancel, `max_turns`), so it is a day.
//! - `--conversation <id>` continues the conversation `init` named (`conversation_id`).
//! - `--effort` is left out for a model whose slug already names one (`gemini-3.8-flash-high`,
//!   [`crate::models::effort_in_name`]): `agy models` lists each effort of such a model apart.
//! - Material folders get `--add-dir` too (as for Claude); what the agent may change there is up to
//!   the mode.
//! - `agy` has no system prompt file: CraftCrew's instructions go at the start of the prompt of a
//!   new conversation, as for Codex; a continued one already has them.
//! - `agy` asks before an MCP tool runs, and a headless run denies a tool it cannot ask about
//!   ("soft-denied", exit 0). The hub enforces the apps' permissions itself, so the task's
//!   settings allow the `craftcrew` server outright ([`workspace_settings`]).
//! - No `--max-turns`: the parser counts the finished tool steps and asks the runner to stop the
//!   process when there are more than `max_turns`, as for Codex.
//!
//! Parser: `init` → `SessionStarted`; `step_update` of an `agent_response` → its `text_delta`s
//! joined, `Text` once the step is `DONE`; of a `tool` → `ToolCall` (`ACTIVE`) and `ToolResult`
//! (`DONE`, + `Screenshot` for the hub's `app_screenshot`, `FileWritten` for one of
//! [`WRITE_TOOLS`]); `result` → `Usage` + `Done`, before them one `Error` naming the tools in its
//! `denied_actions` ([`crate::adapter::refused_event`]; the field is in agy 1.5's changelog, its
//! items were not seen in a real run, so a name is read from a string or an object), and a
//! `status` other than `SUCCESS` → `Error` first (`LimitReached` before it when it is the usage
//! limit, [`GEMINI_NOT_LOGGED_IN`] for a run without a sign-in:
//! [`is_gemini_auth_error`]) and `Done { ok: false }`.
//! `context_tokens` is the `input_tokens` of the last agent response step that reports usage.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

use craftcrew_proto::{AgentEvent, AgentKind, CraftApp, PermissionMode};
use serde_json::{Value, json};

use crate::adapter::{AgentAdapter, AgentRunOptions, CommandSpec, LineParser};
use crate::auth::{GEMINI_NOT_LOGGED_IN, is_gemini_auth_error};
use crate::claude::{EXCHANGE_DIR, SCREENSHOT_TOOL, summarize};
use crate::limits::detect_limit;
use crate::permissions::{PermissionArgsOpts, Protected, permission_args, write_denied};

/// How long one run may wait for its answer (`--print-timeout`): long enough never to end a task.
pub const PRINT_TIMEOUT: &str = "24h";

/// The CraftCrew MCP server as `agy` names it in a permission rule.
pub const CRAFTCREW_MCP_RULE: &str = "mcp(craftcrew/*)";

/// The folder of a workspace's `agy` files, in the task's (or session's) folder.
pub const AGENTS_DIR: &str = ".agents";

/// The workspace's MCP servers (`https://antigravity.google/docs/mcp/`: "Workspace local setups:
/// configured in your active project under `.agents/mcp_config.json`"), relative to the folder.
/// `agy` has no flag for an MCP configuration file.
pub const MCP_CONFIG_FILE: &str = ".agents/mcp_config.json";

/// Where the runner writes [`workspace_settings`], relative to the task's folder. Not confirmed:
/// the docs name the user's `~/.gemini/antigravity-cli/settings.json` and a workspace's
/// `.agents/mcp_config.json`, but no workspace settings file.
pub const WORKSPACE_SETTINGS_FILE: &str = ".agents/settings.json";

/// In [`AGENTS_DIR`]: the names of the files CraftCrew wrote there, one per line. A file not
/// listed is the user's and is never written over.
pub const MANAGED_LIST: &str = ".craftcrew-managed";

/// The user's own MCP servers, which every `agy` loads besides a workspace's: relative to the
/// home folder (the docs give `~/.gemini/config/mcp_config.json`; the CLI's own folder is
/// `~/.gemini/antigravity-cli/`). `agy` has nothing like Claude's `--strict-mcp-config`, so
/// `isolate_mcp` cannot keep them out; `doctor` names them.
pub const USER_MCP_CONFIGS: &[&str] = &[".gemini/config/mcp_config.json", ".gemini/antigravity-cli/mcp_config.json"];

#[derive(Debug, Clone, Copy, Default)]
pub struct GeminiAdapter;

impl AgentAdapter for GeminiAdapter {
    fn kind(&self) -> AgentKind {
        AgentKind::Gemini
    }

    fn build_command(&self, opts: &AgentRunOptions) -> CommandSpec {
        let mut args: Vec<String> = ["--input-format", "stream-json", "--output-format", "stream-json", "--print-timeout", PRINT_TIMEOUT]
            .iter()
            .map(|a| (*a).to_owned())
            .collect();
        let is_resume = opts.resume_session_id.is_some();
        if let Some(conversation) = &opts.resume_session_id {
            args.extend(["--conversation".to_owned(), conversation.clone()]);
        }
        if let Some(model) = &opts.model {
            args.extend(["--model".to_owned(), model.clone()]);
        }
        if let Some(effort) = &opts.effort
            && !opts.model.as_deref().is_some_and(crate::models::effort_in_name)
        {
            args.extend(["--effort".to_owned(), effort.clone()]);
        }
        for dir in std::iter::once(opts.workspace_dir.join(EXCHANGE_DIR)).chain(opts.extra_dirs.iter().cloned()).chain(opts.read_dirs.iter().cloned())
        {
            args.extend(["--add-dir".to_owned(), dir.display().to_string()]);
        }
        args.extend(permission_args(AgentKind::Gemini, opts.permission, &PermissionArgsOpts::of(opts, is_resume)));
        let mut prompt = match (&opts.instructions, is_resume) {
            (Some(instructions), false) => format!("{}\n\n---\n\n{}", instructions.trim_end(), opts.prompt),
            _ => opts.prompt.clone(),
        };
        // `agy` takes no pictures with a prompt (its stream-json input: "`text` is the only
        // supported block type", and it has no flag for a file): it is told which files they
        // are and to look at each itself.
        if !opts.images.is_empty() {
            prompt.push_str(&format!("\n\n---\n{}", crate::adapter::pictures_note(&opts.images, PICTURES_HOW)));
        }
        CommandSpec { bin: opts.bin.clone().unwrap_or_else(|| PathBuf::from("agy")), args, stdin: Some(user_event(&prompt)) }
    }

    fn new_parser(&self, opts: &AgentRunOptions) -> Box<dyn LineParser> {
        Box::new(GeminiParser::new(opts.max_turns))
    }
}

/// How `agy` gets the pictures of a prompt: by their paths.
const PICTURES_HOW: &str = "not attached: open each with your file viewer before you answer";

/// The prompt as one stream-json input line: `{"event":"user","message":{"content":"…"}}`.
pub fn user_event(prompt: &str) -> String {
    format!("{}\n", json!({"event": "user", "message": {"content": prompt}}))
}

/// The task folder's `agy` settings ([`WORKSPACE_SETTINGS_FILE`]): the `craftcrew` MCP server's
/// tools run without a question in every mode, because a headless run would deny them; the hub
/// decides what each app allows.
pub fn workspace_settings(mode: PermissionMode) -> Value {
    workspace_settings_for(mode, Path::new(""), &Protected::default())
}

/// [`workspace_settings`] for a run in the folder `dir`, with deny rules for what is `protected`
/// (a deny wins over every allow: "Deny > Ask > Allow"):
///
/// - the material folders may not be written (`write_file(<folder>)`): `agy` gets them with
///   `--add-dir` (it cannot read outside its workspace otherwise), and `accept-edits` would write
///   there without asking. One that `dir` is in gets no rule ([`write_denied`]);
/// - CraftCrew's secrets may be neither read nor written (`read_file(<path>)`,
///   `write_file(<path>)`).
///
/// The dangerous mode has no deny rule at all: it is the user's "no limits", as for the other
/// agents. The MCP rule is the same in every mode: what differs is in the flags and the hub.
pub fn workspace_settings_for(mode: PermissionMode, dir: &Path, protected: &Protected<'_>) -> Value {
    let mut permissions = json!({"allow": [CRAFTCREW_MCP_RULE]});
    if mode != PermissionMode::Dangerous {
        let rule = |tool: &str, path: &Path| Value::String(format!("{tool}({})", path.display()));
        let mut deny: Vec<Value> = write_denied(protected.read_only, &[dir]).into_iter().map(|d| rule("write_file", d)).collect();
        for secret in protected.secret_dirs.iter().chain(protected.secret_files) {
            deny.extend([rule("read_file", secret), rule("write_file", secret)]);
        }
        if !deny.is_empty() {
            permissions["deny"] = Value::Array(deny);
        }
    }
    json!({ "permissions": permissions })
}

/// The workspace MCP configuration ([`MCP_CONFIG_FILE`]) with the CraftCrew hub as its only server:
/// `craftcrew mcp --task <id>`. `tool_deadline` is the server's `timeoutSeconds`
/// (`https://antigravity.google/docs/mcp`: "for connecting to the server and listing its tools,
/// and for each tool call"; 3 minutes for a tool call when left out), so a followed export is
/// not given up on.
pub fn mcp_config(craftcrew: &Path, task_id: &str, tool_deadline: Duration) -> Value {
    json!({"mcpServers": {"craftcrew": {
        "command": craftcrew.display().to_string(), "args": ["mcp", "--task", task_id], "timeoutSeconds": tool_deadline.as_secs(),
    }}})
}

/// Writes [`MCP_CONFIG_FILE`] and [`WORKSPACE_SETTINGS_FILE`] in `dir` (the task's or session's
/// folder), only the user may read them, and lists them in `.agents/`[`MANAGED_LIST`]. A file of
/// that name CraftCrew did not write stays as it is, and the error says so.
pub fn write_workspace_files(
    dir: &Path,
    craftcrew: &Path,
    task_id: &str,
    mode: PermissionMode,
    protected: &Protected<'_>,
    tool_deadline: Duration,
) -> std::io::Result<()> {
    let agents = dir.join(AGENTS_DIR);
    std::fs::create_dir_all(&agents)?;
    let list = agents.join(MANAGED_LIST);
    let mut managed: Vec<String> =
        std::fs::read_to_string(&list).unwrap_or_default().lines().map(str::trim).filter(|l| !l.is_empty()).map(str::to_owned).collect();
    let files =
        [(MCP_CONFIG_FILE, mcp_config(craftcrew, task_id, tool_deadline)), (WORKSPACE_SETTINGS_FILE, workspace_settings_for(mode, dir, protected))];
    for (rel, _) in &files {
        let path = dir.join(rel);
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        if path.exists() && !managed.contains(&name) {
            return Err(std::io::Error::new(
                std::io::ErrorKind::AlreadyExists,
                format!("{} is not CraftCrew's (Gemini needs its own there); move it out of the folder", path.display()),
            ));
        }
    }
    for (rel, value) in &files {
        let path = dir.join(rel);
        write_private(&path, &format!("{value:#}\n"))?;
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        if !managed.contains(&name) {
            managed.push(name);
        }
    }
    std::fs::write(&list, format!("# Written by CraftCrew before every Gemini task; it replaces only these files.\n{}\n", managed.join("\n")))
}

/// `text` in `path`, which only the user may read (on Windows the folders under %USERPROFILE%
/// are the user's own already).
fn write_private(path: &Path, text: &str) -> std::io::Result<()> {
    use std::io::Write as _;
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::{OpenOptionsExt as _, PermissionsExt as _};
        options.mode(0o600);
        // An earlier file keeps its mode through `open`.
        if path.exists() {
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
        }
    }
    options.open(path)?.write_all(text.as_bytes())
}

/// The names of the MCP servers in the user's own `agy` configurations ([`USER_MCP_CONFIGS`]) under
/// `home`: what a Gemini task loads besides the hub. Read only, never changed.
pub fn user_mcp_servers(home: &Path) -> Vec<String> {
    let mut names: Vec<String> = USER_MCP_CONFIGS
        .iter()
        .filter_map(|rel| std::fs::read_to_string(home.join(rel)).ok())
        .filter_map(|text| serde_json::from_str::<Value>(&text).ok())
        .filter_map(|v| v.get("mcpServers").and_then(Value::as_object).map(|m| m.keys().cloned().collect::<Vec<_>>()))
        .flatten()
        .collect();
    names.sort_unstable();
    names.dedup();
    names
}

/// `agy`'s own tools that write a file, and the parameters that may name it. The names are the
/// ones in the agy 1.5.25 binary (`write_to_file`, `replace_file_content`,
/// `multi_replace_file_content`, with `TargetFile`); a real run was not recorded, so the plainer
/// names and keys are accepted too.
pub const WRITE_TOOLS: &[&str] = &["write_to_file", "replace_file_content", "multi_replace_file_content", "write_file", "create_file", "edit_file"];
const WRITE_PATH_KEYS: &[&str] = &["TargetFile", "target_file", "file_path", "path", "AbsolutePath", "absolute_path"];

/// The tool a `denied_actions` item names: a string, or an object with the tool's name.
fn denied_tool(action: &Value) -> String {
    let named = ["tool_name", "tool", "name", "action"].iter().find_map(|k| action.get(*k).and_then(Value::as_str));
    action.as_str().or(named).filter(|n| !n.trim().is_empty()).unwrap_or("a tool").to_owned()
}

/// `agy --output-format stream-json` → events.
#[derive(Debug, Default)]
pub struct GeminiParser {
    max_turns: Option<u32>,
    /// Finished tool steps.
    steps: u32,
    /// `step_index` of the tool steps whose `ToolCall` was sent.
    started: HashSet<u64>,
    /// The `text_delta`s of the agent response being written.
    text: String,
    last_message: Option<String>,
    context_tokens: Option<u64>,
    stop: Option<String>,
}

impl GeminiParser {
    pub fn new(max_turns: Option<u32>) -> Self {
        Self { max_turns, ..Self::default() }
    }

    fn step(&mut self, step: &Value) -> Vec<AgentEvent> {
        let done = step.get("state").and_then(Value::as_str) == Some("DONE");
        match step.get("step_type").and_then(Value::as_str) {
            Some("agent_response") => {
                if let Some(delta) = step.get("text_delta").and_then(Value::as_str) {
                    self.text.push_str(delta);
                }
                if let Some(input) = step.get("usage").and_then(|u| u.get("input_tokens")).and_then(Value::as_u64) {
                    self.context_tokens = Some(input);
                }
                if !done {
                    return Vec::new();
                }
                let text = std::mem::take(&mut self.text);
                if text.trim().is_empty() {
                    return Vec::new();
                }
                self.last_message = Some(text.clone());
                vec![AgentEvent::Text { text }]
            }
            Some("tool") => self.tool(step, done),
            _ => Vec::new(),
        }
    }

    fn tool(&mut self, step: &Value, done: bool) -> Vec<AgentEvent> {
        let info = step.get("tool_info").unwrap_or(&Value::Null);
        let name = step.get("tool_name").or_else(|| info.get("name")).and_then(Value::as_str).unwrap_or("?").to_owned();
        let input = info.get("parameters").cloned().unwrap_or(Value::Null);
        let index = step.get("step_index").and_then(Value::as_u64);
        let mut events = Vec::new();
        let first = index.is_none_or(|i| self.started.insert(i));
        if !done {
            if first {
                events.push(AgentEvent::ToolCall { name, input });
            }
            return events;
        }
        if first {
            events.push(AgentEvent::ToolCall { name: name.clone(), input: input.clone() });
        }
        let error = info.get("error").filter(|e| !e.is_null());
        let ok = error.is_none();
        let text = match error {
            Some(e) => e.get("message").and_then(Value::as_str).map_or_else(|| e.to_string(), str::to_owned),
            None => output_text(info.get("output")),
        };
        let shot = if ok { screenshot(&name, &input, &text) } else { None };
        let written = if ok { crate::adapter::written_file(&name, &input, WRITE_TOOLS, WRITE_PATH_KEYS) } else { None };
        events.push(AgentEvent::ToolResult { name: Some(name), ok, summary: summarize(&text) });
        events.extend(shot);
        events.extend(written);
        self.steps += 1;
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

    fn result(&mut self, result: &Value) -> Vec<AgentEvent> {
        let usage = result.get("usage").unwrap_or(&Value::Null);
        let tokens = |key: &str| usage.get(key).and_then(Value::as_u64);
        let turns = result.get("num_turns").and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok());
        let usage = AgentEvent::Usage {
            input_tokens: tokens("input_tokens"),
            output_tokens: tokens("output_tokens"),
            turns: turns.or(Some(self.steps)),
            cache_read_tokens: tokens("cache_read_tokens"),
            cache_write_tokens: None,
            context_tokens: self.context_tokens,
        };
        let response = result.get("response").and_then(Value::as_str).filter(|t| !t.trim().is_empty()).map(str::to_owned);
        let status = result.get("status").and_then(Value::as_str).unwrap_or_default();
        // The actions a headless run was not permitted to take (`denied_actions`, since agy
        // 1.5): said once, before the result.
        let denied: Vec<String> =
            result.get("denied_actions").and_then(Value::as_array).map(|d| d.iter().map(denied_tool).collect()).unwrap_or_default();
        let refused = crate::adapter::refused_event(&denied);
        if status == "SUCCESS" {
            let mut events: Vec<AgentEvent> = refused.into_iter().collect();
            events.extend([usage, AgentEvent::Done { ok: true, final_text: response.or_else(|| self.last_message.clone()) }]);
            return events;
        }
        let said = result.get("error").and_then(Value::as_str).filter(|e| !e.trim().is_empty()).map(str::to_owned);
        let said = said.unwrap_or_else(|| format!("Gemini did not finish the task (status {})", if status.is_empty() { "unknown" } else { status }));
        let message = if is_gemini_auth_error(&said) { GEMINI_NOT_LOGGED_IN.to_owned() } else { said.clone() };
        let mut events: Vec<AgentEvent> = detect_limit(AgentKind::Gemini, &said).map(|l| l.event()).into_iter().collect();
        events.extend(refused);
        events.push(AgentEvent::Error { message: message.clone() });
        events.push(usage);
        events.push(AgentEvent::Done { ok: false, final_text: Some(message) });
        events
    }
}

impl LineParser for GeminiParser {
    fn parse_line(&mut self, line: &str) -> Vec<AgentEvent> {
        // Stopped for too many steps: what follows is the process going down.
        if self.stop.is_some() {
            return Vec::new();
        }
        let Ok(v) = serde_json::from_str::<Value>(line) else {
            log::debug!("gemini: not JSON: {line}");
            return Vec::new();
        };
        match v.get("event").and_then(Value::as_str) {
            Some("init") => v
                .get("conversation_id")
                .and_then(Value::as_str)
                .map(|id| AgentEvent::SessionStarted { session_id: id.to_owned() })
                .into_iter()
                .collect(),
            Some("step_update") => match v.get("step_update") {
                Some(step) => self.step(step),
                None => Vec::new(),
            },
            Some("result") => match v.get("result") {
                Some(result) => self.result(result),
                None => Vec::new(),
            },
            _ => {
                log::debug!("gemini: unrecognized line: {line}");
                Vec::new()
            }
        }
    }

    fn stop_reason(&self) -> Option<&str> {
        self.stop.as_deref()
    }

    // The only reason this parser stops a run is its turns.
    fn out_of_turns(&self) -> bool {
        self.stop.is_some()
    }
}

/// A tool's output as text: a string as it is, anything else as JSON.
fn output_text(output: Option<&Value>) -> String {
    match output {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
    }
}

/// The screenshot a successful `app_screenshot` produced (`{"path": …}`), for the app it was
/// asked of. `agy`'s name for an MCP tool is not documented, so it is matched by its end.
fn screenshot(name: &str, input: &Value, output: &str) -> Option<AgentEvent> {
    if !name.ends_with(SCREENSHOT_TOOL) {
        return None;
    }
    let app: CraftApp = input.get("app")?.as_str()?.parse().ok()?;
    let parsed: Value = serde_json::from_str(output).ok()?;
    Some(AgentEvent::Screenshot { app, path: parsed.get("path")?.as_str()?.to_owned() })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts() -> AgentRunOptions {
        let mut o = AgentRunOptions::new("/Users/ana/CraftCrew/tasks/abc123", "/Users/ana/CraftCrew", "Draw a logo", PermissionMode::Standard);
        o.instructions = Some("You are a CraftCrew agent. Work only through the apps' tools.\n".into());
        o
    }

    fn strings(s: &[&str]) -> Vec<String> {
        s.iter().map(|a| (*a).to_owned()).collect()
    }

    fn fixture(name: &str) -> String {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../testkit/fixtures/gemini").join(name);
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    fn parse_all(p: &mut GeminiParser, text: &str) -> Vec<AgentEvent> {
        text.lines().filter(|l| !l.trim().is_empty()).flat_map(|l| p.parse_line(l)).collect()
    }

    #[test]
    fn a_new_conversation() {
        let mut o = opts();
        o.extra_dirs = vec!["/Users/ana/CraftCrew/sessions/s1".into()];
        o.read_dirs = vec!["/Users/ana/Pictures/Concert".into()];
        let spec = GeminiAdapter.build_command(&o);
        assert_eq!(spec.bin, PathBuf::from("agy"));
        assert_eq!(
            spec.args,
            strings(&[
                "--input-format",
                "stream-json",
                "--output-format",
                "stream-json",
                "--print-timeout",
                "24h",
                "--add-dir",
                "/Users/ana/CraftCrew/exchange",
                "--add-dir",
                "/Users/ana/CraftCrew/sessions/s1",
                "--add-dir",
                "/Users/ana/Pictures/Concert",
                "--mode",
                "accept-edits",
                "--sandbox",
            ])
        );
        // The prompt only on stdin, as one `user` event, after CraftCrew's instructions.
        let stdin = spec.stdin.unwrap();
        assert!(stdin.ends_with('\n') && stdin.lines().count() == 1, "{stdin:?}");
        let event: Value = serde_json::from_str(stdin.trim_end()).unwrap();
        assert_eq!(event["event"], "user");
        assert_eq!(event["message"]["content"], "You are a CraftCrew agent. Work only through the apps' tools.\n\n---\n\nDraw a logo");
        assert!(!spec.args.iter().any(|a| a.contains("Draw") || a == "-p"));
    }

    #[test]
    fn a_continued_conversation_with_a_model() {
        let mut o = opts();
        o.resume_session_id = Some("c3b66b04-872b-4fbe-a3a4-058a026ef20a".into());
        o.model = Some("gemini-3.8-flash-medium".into());
        let spec = GeminiAdapter.build_command(&o);
        let args = spec.args.join(" ");
        assert!(args.contains("--conversation c3b66b04-872b-4fbe-a3a4-058a026ef20a --model gemini-3.8-flash-medium --add-dir"), "{args}");
        let event: Value = serde_json::from_str(spec.stdin.unwrap().trim_end()).unwrap();
        assert_eq!(event["message"]["content"], "Draw a logo", "the conversation keeps the instructions");
    }

    #[test]
    fn every_mode_has_its_flags() {
        let mut o = opts();
        for (mode, flags) in [
            (PermissionMode::Read, &["--mode", "plan", "--sandbox"][..]),
            (PermissionMode::Standard, &["--mode", "accept-edits", "--sandbox"][..]),
            (PermissionMode::Auto, &["--mode", "auto"][..]),
            (PermissionMode::Dangerous, &["--dangerously-skip-permissions"][..]),
        ] {
            o.permission = mode;
            let args = GeminiAdapter.build_command(&o).args;
            let tail = args.get(args.len() - flags.len()..).unwrap();
            assert_eq!(tail, flags, "{mode}");
            assert_eq!(args.iter().filter(|a| a.starts_with("--mode") || a.starts_with("--dangerously")).count(), 1, "{mode}: {args:?}");
        }
    }

    #[test]
    fn a_prompt_with_quotes_and_newlines_stays_one_line() {
        let line = user_event("Say \"hi\"\nthen {stop}");
        assert_eq!(line.lines().count(), 1);
        let v: Value = serde_json::from_str(line.trim_end()).unwrap();
        assert_eq!(v["message"]["content"], "Say \"hi\"\nthen {stop}");
    }

    #[test]
    fn the_craftcrew_server_is_allowed_in_every_mode() {
        for mode in PermissionMode::ALL {
            let settings = workspace_settings(*mode);
            assert_eq!(settings["permissions"]["allow"], json!(["mcp(craftcrew/*)"]), "{mode}");
        }
    }

    #[test]
    fn material_is_read_but_never_written_and_the_secrets_neither() {
        let task = Path::new("/Users/ana/CraftCrew/tasks/abc123");
        let material: Vec<PathBuf> = vec!["/Users/ana/Pictures/Concert".into()];
        let tokens: Vec<PathBuf> = vec!["/Users/ana/.craftcrew/tokens".into()];
        let config: Vec<PathBuf> = vec!["/Users/ana/.craftcrew/config.toml".into()];
        let protected = Protected { read_only: &material, secret_dirs: &tokens, secret_files: &config };
        let expected = json!([
            "write_file(/Users/ana/Pictures/Concert)",
            "read_file(/Users/ana/.craftcrew/tokens)",
            "write_file(/Users/ana/.craftcrew/tokens)",
            "read_file(/Users/ana/.craftcrew/config.toml)",
            "write_file(/Users/ana/.craftcrew/config.toml)",
        ]);
        for mode in [PermissionMode::Read, PermissionMode::Standard, PermissionMode::Auto] {
            let s = workspace_settings_for(mode, task, &protected);
            assert_eq!(s["permissions"]["deny"], expected, "{mode}");
            assert_eq!(s["permissions"]["allow"], json!(["mcp(craftcrew/*)"]), "{mode}");
        }
        assert!(workspace_settings(PermissionMode::Read)["permissions"].get("deny").is_none(), "nothing protected, no rule");
        // Material the task's own folder is in cannot be denied: the task could write nothing.
        let around: Vec<PathBuf> = vec!["/Users/ana/CraftCrew".into(), "/Users/ana/Pictures/Concert".into()];
        let s = workspace_settings_for(PermissionMode::Standard, task, &Protected { read_only: &around, ..Protected::default() });
        assert_eq!(s["permissions"]["deny"], json!(["write_file(/Users/ana/Pictures/Concert)"]));
    }

    /// "Dangerously skip permissions" is complete: no deny rule, whatever is protected.
    #[test]
    fn dangerous_has_no_deny_rule() {
        let material: Vec<PathBuf> = vec!["/Users/ana/Pictures/Concert".into()];
        let tokens: Vec<PathBuf> = vec!["/Users/ana/.craftcrew/tokens".into()];
        let config: Vec<PathBuf> = vec!["/Users/ana/.craftcrew/config.toml".into()];
        let protected = Protected { read_only: &material, secret_dirs: &tokens, secret_files: &config };
        let s = workspace_settings_for(PermissionMode::Dangerous, Path::new("/Users/ana/CraftCrew/tasks/abc123"), &protected);
        assert_eq!(s, json!({"permissions": {"allow": ["mcp(craftcrew/*)"]}}));
        let dir = tempfile::tempdir().unwrap();
        write_workspace_files(
            dir.path(),
            Path::new("/usr/local/bin/craftcrew"),
            "abc123",
            PermissionMode::Dangerous,
            &protected,
            Duration::from_secs(3900),
        )
        .unwrap();
        let written: Value = serde_json::from_str(&std::fs::read_to_string(dir.path().join(WORKSPACE_SETTINGS_FILE)).unwrap()).unwrap();
        assert!(written["permissions"].get("deny").is_none(), "{written}");
        // And the flags hold nothing but the CLI's own dangerous one after the folders.
        let mut o = opts();
        o.permission = PermissionMode::Dangerous;
        o.read_dirs = material.clone();
        o.secret_dirs = tokens.clone();
        o.secret_files = config.clone();
        let args = GeminiAdapter.build_command(&o).args;
        assert_eq!(args.last().map(String::as_str), Some("--dangerously-skip-permissions"));
        assert!(!args.iter().any(|a| a.contains(".craftcrew") || a.contains("deny")), "{args:?}");
    }

    #[test]
    fn the_workspace_files_are_craftcrews_own() {
        let dir = tempfile::tempdir().unwrap();
        let craftcrew = Path::new("/Applications/CraftCrew.app/Contents/MacOS/craftcrew");
        write_workspace_files(dir.path(), craftcrew, "abc123", PermissionMode::Standard, &Protected::default(), Duration::from_secs(3900)).unwrap();
        let mcp: Value = serde_json::from_str(&std::fs::read_to_string(dir.path().join(MCP_CONFIG_FILE)).unwrap()).unwrap();
        assert_eq!(
            mcp,
            json!({"mcpServers": {"craftcrew": {"command": craftcrew.display().to_string(), "args": ["mcp", "--task", "abc123"], "timeoutSeconds": 3900}}})
        );
        let settings: Value = serde_json::from_str(&std::fs::read_to_string(dir.path().join(WORKSPACE_SETTINGS_FILE)).unwrap()).unwrap();
        assert_eq!(settings, workspace_settings(PermissionMode::Standard));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            let mode = std::fs::metadata(dir.path().join(MCP_CONFIG_FILE)).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        // The next task replaces them.
        write_workspace_files(dir.path(), craftcrew, "def456", PermissionMode::Read, &Protected::default(), Duration::from_secs(3900)).unwrap();
        assert!(std::fs::read_to_string(dir.path().join(MCP_CONFIG_FILE)).unwrap().contains("def456"));
        let list = std::fs::read_to_string(dir.path().join(AGENTS_DIR).join(MANAGED_LIST)).unwrap();
        assert_eq!(list.lines().filter(|l| !l.starts_with('#')).collect::<Vec<_>>(), ["mcp_config.json", "settings.json"]);

        // A user's own file is never written over.
        let other = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(other.path().join(AGENTS_DIR)).unwrap();
        std::fs::write(other.path().join(MCP_CONFIG_FILE), "{\"mcpServers\": {}}").unwrap();
        let e = write_workspace_files(other.path(), craftcrew, "abc123", PermissionMode::Standard, &Protected::default(), Duration::from_secs(3900))
            .unwrap_err();
        assert!(e.to_string().contains("is not CraftCrew's"), "{e}");
        assert_eq!(std::fs::read_to_string(other.path().join(MCP_CONFIG_FILE)).unwrap(), "{\"mcpServers\": {}}");
        assert!(!other.path().join(WORKSPACE_SETTINGS_FILE).exists(), "nothing written when one is not ours");
    }

    #[test]
    fn the_users_own_mcp_servers_are_named() {
        let home = tempfile::tempdir().unwrap();
        assert!(user_mcp_servers(home.path()).is_empty());
        std::fs::create_dir_all(home.path().join(".gemini/config")).unwrap();
        std::fs::write(
            home.path().join(".gemini/config/mcp_config.json"),
            r#"{"mcpServers": {"github": {"command": "gh"}, "sql": {"serverUrl": "x"}}}"#,
        )
        .unwrap();
        assert_eq!(user_mcp_servers(home.path()), ["github", "sql"]);
    }

    #[test]
    fn ok_fixture() {
        let mut p = GeminiParser::new(None);
        let events = parse_all(&mut p, &fixture("ok.jsonl"));
        assert_eq!(
            events,
            [
                AgentEvent::SessionStarted { session_id: "c3b66b04-872b-4fbe-a3a4-058a026ef20a".into() },
                AgentEvent::Text { text: "OK".into() },
                AgentEvent::Usage {
                    input_tokens: Some(9120),
                    output_tokens: Some(2),
                    turns: Some(1),
                    cache_read_tokens: Some(4096),
                    cache_write_tokens: None,
                    context_tokens: Some(9120),
                },
                AgentEvent::Done { ok: true, final_text: Some("OK".into()) },
            ]
        );
    }

    #[test]
    fn mcp_tools_fixture() {
        let mut p = GeminiParser::new(None);
        let events = parse_all(&mut p, &fixture("mcp-tools.jsonl"));
        let calls: Vec<&str> =
            events.iter().filter_map(|e| if let AgentEvent::ToolCall { name, .. } = e { Some(name.as_str()) } else { None }).collect();
        assert_eq!(calls, ["mcp_craftcrew_app_execute", "mcp_craftcrew_app_screenshot"], "one call per step, ACTIVE repeated or not");
        assert!(events.contains(&AgentEvent::ToolCall {
            name: "mcp_craftcrew_app_execute".into(),
            input: json!({"app": "vectorcraft", "command": "shape.rect", "params": {"w": 120, "h": 80}}),
        }));
        assert!(events.contains(&AgentEvent::ToolResult {
            name: Some("mcp_craftcrew_app_execute".into()),
            ok: true,
            summary: r#"{"ok":true,"id":"shape-7"}"#.into()
        }));
        assert!(
            events.contains(&AgentEvent::Screenshot {
                app: CraftApp::VectorCraft,
                path: "/Users/ana/CraftCrew/tasks/abc123/screenshots/01.png".into()
            })
        );
        assert!(events.contains(&AgentEvent::Text { text: "I drew a 120×80 rectangle and took a screenshot.".into() }));
        assert!(matches!(events.last(), Some(AgentEvent::Done { ok: true, .. })));
        assert!(matches!(events.iter().rev().nth(1), Some(AgentEvent::Usage { turns: Some(3), context_tokens: Some(15230), .. })), "{events:?}");
    }

    #[test]
    fn error_fixture() {
        let mut p = GeminiParser::new(None);
        let events = parse_all(&mut p, &fixture("error.jsonl"));
        assert!(events.contains(&AgentEvent::ToolResult {
            name: Some("mcp_craftcrew_app_execute".into()),
            ok: false,
            summary: "unknown command: shape.circle".into()
        }));
        let n = events.len();
        let tail = events.get(n - 3..).unwrap();
        assert_eq!(tail.first(), Some(&AgentEvent::Error { message: "model gemini-9 is not available".into() }));
        assert!(matches!(tail.get(1), Some(AgentEvent::Usage { .. })));
        assert_eq!(tail.get(2), Some(&AgentEvent::Done { ok: false, final_text: Some("model gemini-9 is not available".into()) }));
    }

    #[test]
    fn limit_fixture() {
        let mut p = GeminiParser::new(None);
        let events = parse_all(&mut p, &fixture("limit.jsonl"));
        assert!(matches!(events.get(1), Some(AgentEvent::LimitReached { resets_at_ms: Some(_), .. })), "{events:?}");
        assert!(matches!(events.get(2), Some(AgentEvent::Error { message }) if message.contains("quota")));
        assert!(matches!(events.last(), Some(AgentEvent::Done { ok: false, .. })));
    }

    #[test]
    fn not_signed_in_says_what_to_do() {
        let mut p = GeminiParser::new(None);
        let events = p.parse_line(r#"{"event":"result","result":{"conversation_id":"x","status":"ERROR","error":"authentication required"}}"#);
        assert_eq!(events.first(), Some(&AgentEvent::Error { message: GEMINI_NOT_LOGGED_IN.into() }));
        assert!(matches!(events.last(), Some(AgentEvent::Done { ok: false, .. })));
        // What a signed-out agy 1.5.25 printed after its minute of waiting, as recorded.
        let mut p = GeminiParser::new(None);
        let events = parse_all(&mut p, &fixture("signed-out.jsonl"));
        assert_eq!(events.first(), Some(&AgentEvent::Error { message: GEMINI_NOT_LOGGED_IN.into() }), "{events:?}");
        assert!(!events.iter().any(|e| matches!(e, AgentEvent::LimitReached { .. } | AgentEvent::SessionStarted { .. })), "{events:?}");
        assert_eq!(events.last(), Some(&AgentEvent::Done { ok: false, final_text: Some(GEMINI_NOT_LOGGED_IN.into()) }));
        let canceled = p.parse_line(r#"{"event":"result","result":{"conversation_id":"x","status":"CANCELED"}}"#);
        assert_eq!(canceled.first(), Some(&AgentEvent::Error { message: "Gemini did not finish the task (status CANCELED)".into() }));
    }

    #[test]
    fn unknown_lines_give_nothing() {
        let mut p = GeminiParser::new(None);
        assert!(p.parse_line("not json").is_empty());
        assert!(p.parse_line(r#"{"event":"future_thing"}"#).is_empty());
        assert!(p.parse_line(r#"{"event":"step_update","step_update":{"step_type":"checkpoint","state":"DONE"}}"#).is_empty());
        assert!(p.parse_line(r#"{"event":"step_update","step_update":{"step_type":"agent_response","state":"DONE","text_delta":"  "}}"#).is_empty());
    }

    #[test]
    fn too_many_tool_steps_stop_the_run() {
        let mut p = GeminiParser::new(Some(1));
        let step = |i: u32| {
            format!(
                r#"{{"event":"step_update","step_update":{{"conversation_id":"x","step_index":{i},"state":"DONE","step_type":"tool","tool_name":"view_file","tool_info":{{"name":"view_file","parameters":{{}},"output":"ok"}}}}}}"#
            )
        };
        assert_eq!(p.parse_line(&step(1)).len(), 2);
        assert_eq!(p.stop_reason(), None);
        let over = p.parse_line(&step(2));
        let why = crate::adapter::turns_exceeded(Some(1));
        assert_eq!(over.last(), Some(&AgentEvent::Done { ok: false, final_text: Some(why.clone()) }));
        assert_eq!(p.stop_reason(), Some(why.as_str()));
        assert!(p.parse_line(&step(3)).is_empty(), "nothing after the stop");
    }
}
