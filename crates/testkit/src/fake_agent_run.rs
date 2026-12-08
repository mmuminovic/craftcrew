//! `fake-agent` running a task, like `claude -p …` / `codex exec …` / `agy --input-format
//! stream-json …` (see [`crate::fake_agent`]).
//!
//! - Reads the prompt from stdin, and with `FAKE_ARGS_OUT` appends one JSON line: `{agent,
//!   argv, cwd, stdin, api_vars: {NAME: present}, images}`. `images` are the pictures it got with
//!   the prompt ([`images_got`]): Codex's `--image <file>` (`{path, media_type, bytes}`; a file
//!   that is not there has `bytes: null`), the image blocks of Claude's stream-json input
//!   (`{media_type, bytes}`, with `label`: the text block before it); `agy` takes none.
//! - Without `FAKE_MCP_CALLS`: prints the JSONL fixture `FAKE_FIXTURE` (default: the agent's
//!   `success.jsonl`; `agy`: `gemini/ok.jsonl`), waiting `FAKE_DELAY_MS` before each line.
//! - `FAKE_FIXTURE_DIR` (before `FAKE_FIXTURE`): a different answer for every run, e.g. a
//!   coordinator's plan, then its steps, then its answer. The folder holds `01.jsonl`,
//!   `02.jsonl`, …; each run takes the first one no run took before (it creates `.taken-NN` next to
//!   it, so runs at the same time take different ones). With none left the run fails (exit 2).
//! - With `FAKE_MCP_CALLS` (a JSON list of `{"tool", "arguments", "server"?}`; an argument
//!   `$APP` is the task's first app, asked with `apps_list`, `$TASK_DIR` its folder, asked with
//!   `workspace_info`): starts the MCP
//!   server from its own configuration (`--mcp-config <file|json>` for Claude, `-c
//!   mcp_servers.<name>.command=…`, `.args=…`, `.env=…` for Codex), sends `initialize`, then
//!   `tools/call` for each, and prints the events the real CLI would (Claude `tool_use` /
//!   `tool_result`, Codex `mcp_tool_call` items) around the results. `agy` takes its server
//!   from `.agents/mcp_config.json` in its working folder, makes the calls and prints its plain
//!   answer (its stream has no fixture for tool steps yet).
//! - `FAKE_WAIT_FILE`: the run prints nothing until that file exists (it looks every 10 ms, for
//!   at most [`WAIT_FILE_MAX`], then fails with exit 3). A test that must do something while the
//!   agent "works" (write a file the answer names, cancel the task) makes the file when it is
//!   done, instead of racing a `FAKE_DELAY_MS`. `{run}` in the path is the two-digit number of
//!   the `FAKE_FIXTURE_DIR` fixture the run took (`00` without one), so each run can have a file
//!   of its own. `FAKE_WAIT_AFTER` (a number): the run prints that many lines of its answer first
//!   and waits then — with 1, an agent that has said which session it is and is in the middle of
//!   its work (what a test stops the daemon under).
//! - `FAKE_IDLE_MS` (a number): the run says nothing for that long, once, at the same place (after
//!   the `FAKE_WAIT_AFTER` lines, once its `FAKE_WAIT_FILE` is there): an agent that hangs in the
//!   middle of its work — after a tool call, with `FAKE_WAIT_AFTER` up to that line — and then
//!   goes on.
//! - `FAKE_WRITE_FILES` (a JSON object `{"<path>": "<source>"}`): before it answers, the run
//!   "generates" those files, as an agent that made a picture or a clip would. A path is taken
//!   from the folder the run started in (the task's folder) unless it is absolute; folders on the
//!   way are made; `{run}` in it is the run's number, as for `FAKE_WAIT_FILE`. A source is the
//!   name of a media fixture (`image.png`, `clip.mp4`, …: [`crate::media`]), an absolute path of a
//!   file to copy, or `text:<content>` for a text file. A file that cannot be written fails the
//!   run (exit 4).
//! - Then writes `FAKE_STDERR` to stderr and exits with `FAKE_EXIT` (default 0).
//! - With nothing on stdin it is no run ([`empty_prompt`]): it answers as the real CLI does to an
//!   empty prompt, which is how `doctor` checks that a CLI still takes CraftCrew's arguments.
//!   `FAKE_EMPTY_PROMPT=<words>` makes it refuse an argument in those words instead (exit 2), and
//!   `FAKE_EMPTY_PROMPT=auto-unavailable` makes `agy` warn that the account has no Auto mode.
//! - `codex exec` with the image tool on (`-c features.image_generation=true`) is not a task: it
//!   "makes" one picture, as `FAKE_IMAGE` says ([`crate::fake_image`]); the arguments are still
//!   written to `FAKE_ARGS_OUT`.
//!
//! Each `FAKE_*` of a run may be given for one agent: `FAKE_FIXTURE_CLAUDE`, `FAKE_EXIT_CODEX`,
//! `FAKE_FIXTURE_GEMINI` (`agy` is the `gemini` agent), …

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, ExitCode, Stdio};
use std::time::Duration;

use serde_json::{Value, json};

/// The variables `FAKE_ARGS_OUT` reports on (present or not; never their values).
pub const API_VARS: &[&str] = &[
    "ANTHROPIC_API_KEY",
    "ANTHROPIC_AUTH_TOKEN",
    "ANTHROPIC_BASE_URL",
    "CLAUDE_CODE_USE_BEDROCK",
    "CLAUDE_CODE_USE_VERTEX",
    "OPENAI_API_KEY",
    "OPENAI_BASE_URL",
    "CODEX_API_KEY",
    "GEMINI_API_KEY",
    "GOOGLE_API_KEY",
    "GOOGLE_APPLICATION_CREDENTIALS",
    "GOOGLE_GENAI_USE_VERTEXAI",
    "GOOGLE_CLOUD_PROJECT",
];

/// The variables `FAKE_ARGS_OUT` gives the values of, as `tool_env` (none of them is a secret).
pub const TOOL_ENV_VARS: &[&str] = &["MCP_TOOL_TIMEOUT", "CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT", "MCP_TIMEOUT"];

/// How long a run waits for its `FAKE_WAIT_FILE` before it gives up.
pub const WAIT_FILE_MAX: Duration = Duration::from_secs(120);

const CLAUDE_SUCCESS: &str = include_str!("../fixtures/claude/success.jsonl");
const CODEX_SUCCESS: &str = include_str!("../fixtures/codex/success.jsonl");
const GEMINI_OK: &str = include_str!("../fixtures/gemini/ok.jsonl");

/// The session id the generated Claude stream uses.
pub const FAKE_SESSION_ID: &str = "fa4e0000-0000-4000-8000-000000000001";
/// The thread id the generated Codex stream uses.
pub const FAKE_THREAD_ID: &str = "0199fa4e-0000-7000-8000-000000000001";

/// Whether `args` start a task (rather than `--version`, `auth status`, `login status`).
pub fn is_run(agent: &str, args: &[String]) -> bool {
    match agent {
        "claude" => args.iter().any(|a| a == "-p" || a == "--print"),
        "codex" => skip_globals(args).first().is_some_and(|a| a == "exec" || a == "e"),
        // `-p "<prompt>"`, or the prompt as stream-json on stdin.
        "gemini" => args.iter().any(|a| matches!(a.as_str(), "-p" | "--print" | "--prompt" | "--input-format")),
        _ => false,
    }
}

/// What the real CLI answers when it is started for a task with nothing on stdin (stdout,
/// stderr, exit code), as Claude Code 2.1.339, codex-cli 0.171.0 and agy 1.5.25 do; `None`: the
/// prompt is among the arguments (`agy -p "<prompt>"`), so this is a run. `refusal`
/// (`FAKE_EMPTY_PROMPT`): the CLI refuses an argument instead, in these words and with exit 2;
/// `auto-unavailable` makes `agy` warn that the account has no Auto mode, as it does.
pub fn empty_prompt(agent: &str, args: &[String], refusal: Option<&str>) -> Option<(String, String, u8)> {
    let has = |flag: &str| args.iter().any(|a| a == flag);
    if agent == "gemini" && (has("-p") || has("--print") || has("--prompt")) {
        return None;
    }
    let agy_warning = "warning: --mode auto is not available for this account; continuing in the default mode.\n";
    match refusal {
        Some("auto-unavailable") if agent == "gemini" && !args.windows(2).any(|w| w[0] == "--mode" && w[1] == "auto") => {}
        Some("auto-unavailable") if agent != "gemini" => {}
        Some("auto-unavailable") => return Some((format!("{}\n", gemini_init()), agy_warning.to_owned(), 0)),
        Some(refusal) => return Some((String::new(), format!("{refusal}\n"), 2)),
        None => {}
    }
    Some(match agent {
        // With `--input-format stream-json` the end of stdin ends the run, quietly.
        "claude" if args.windows(2).any(|w| w[0] == "--input-format" && w[1] == "stream-json") => (String::new(), String::new(), 0),
        "claude" => (String::new(), "Error: Input must be provided either through stdin or as a prompt argument when using --print\n".to_owned(), 1),
        "codex" => (String::new(), "Reading prompt from stdin...\nNo prompt provided via stdin.\n".to_owned(), 1),
        _ => (format!("{}\n", gemini_init()), String::new(), 0),
    })
}

/// `agy`'s first event: the conversation it opened.
fn gemini_init() -> Value {
    json!({"event": "init", "conversation_id": FAKE_SESSION_ID, "init": {"cwd": std::env::current_dir().unwrap_or_default(), "tools": [], "permission_mode": "request-review"}})
}

/// Codex's arguments after the global `-c key=value` options.
fn skip_globals(args: &[String]) -> &[String] {
    let mut rest = args;
    while let [flag, _, tail @ ..] = rest
        && (flag == "-c" || flag == "--config")
    {
        rest = tail;
    }
    rest
}

/// `image/png`, `image/jpeg` or `image/webp` by how a file starts.
fn media_type(start: &[u8]) -> Option<&'static str> {
    if start.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("image/png")
    } else if start.starts_with(&[0xff, 0xd8, 0xff]) {
        Some("image/jpeg")
    } else if start.starts_with(b"RIFF") && start.get(8..12) == Some(b"WEBP".as_slice()) {
        Some("image/webp")
    } else {
        None
    }
}

/// The pictures a run got with its prompt, as the real CLI would take them: see the module's
/// documentation.
pub fn images_got(agent: &str, args: &[String], stdin: &str) -> Vec<Value> {
    match agent {
        // `-i, --image <FILE>...`: every word up to the next option.
        "codex" => {
            let mut files: Vec<&String> = Vec::new();
            let mut taking = false;
            for arg in args {
                if arg == "-i" || arg == "--image" {
                    taking = true;
                } else if arg.starts_with('-') {
                    taking = false;
                } else if taking {
                    files.push(arg);
                }
            }
            files
                .iter()
                .map(|file| {
                    let bytes = std::fs::read(file).ok();
                    json!({"path": file, "media_type": bytes.as_deref().and_then(media_type), "bytes": bytes.as_ref().map(Vec::len)})
                })
                .collect()
        }
        // `--input-format stream-json`: `{"type":"user","message":{"content":[{"type":"image",
        // "source":{"type":"base64","media_type","data"}}…]}}` on each line.
        "claude" if args.windows(2).any(|w| w[0] == "--input-format" && w[1] == "stream-json") => {
            let mut images = Vec::new();
            for message in stdin.lines().filter_map(|l| serde_json::from_str::<Value>(l).ok()) {
                let mut label = Value::Null;
                for block in message["message"]["content"].as_array().into_iter().flatten() {
                    match block["type"].as_str() {
                        Some("text") => label = block["text"].clone(),
                        Some("image") => {
                            let data = block["source"]["data"].as_str().unwrap_or_default();
                            let padding = data.bytes().rev().take_while(|b| *b == b'=').count();
                            let bytes = (data.len() / 4 * 3).saturating_sub(padding);
                            images.push(json!({"media_type": block["source"]["media_type"], "bytes": bytes, "label": std::mem::take(&mut label)}));
                        }
                        _ => {}
                    }
                }
            }
            images
        }
        _ => Vec::new(),
    }
}

/// One MCP server from the agent's configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpServer {
    pub name: String,
    pub command: String,
    pub args: Vec<String>,
    pub env: BTreeMap<String, String>,
    /// `None`: the server gets the agent's whole environment (Claude). `Some`: only these
    /// variables of it (Codex: [`CODEX_MCP_ENV`] and the server's `env_vars`), then `env`.
    pub inherit: Option<Vec<String>>,
}

/// What Codex passes on to a stdio MCP server of the agent's environment without `env_vars`
/// (seen on codex-cli 0.162.1: a server that dumps `env` got only these, no `CRAFTCREW_HOME`).
pub const CODEX_MCP_ENV: &[&str] = &["HOME", "LOGNAME", "PATH", "SHELL", "USER", "__CF_USER_TEXT_ENCODING", "LANG", "LC_ALL", "TERM", "TMPDIR", "TZ"];

/// One `tools/call` from `FAKE_MCP_CALLS`.
#[derive(Debug, Clone, PartialEq)]
pub struct McpCall {
    /// `None`: the first server.
    pub server: Option<String>,
    pub tool: String,
    pub arguments: Value,
}

/// What one call gave.
#[derive(Debug, Clone, PartialEq)]
pub struct CallOutcome {
    pub server: String,
    pub tool: String,
    pub arguments: Value,
    /// The result's `content` (or a text item with the JSON-RPC error).
    pub content: Value,
    pub structured: Value,
    pub is_error: bool,
}

fn has_placeholder(v: &Value, word: &str) -> bool {
    match v {
        Value::String(s) => s.contains(word),
        Value::Array(a) => a.iter().any(|x| has_placeholder(x, word)),
        Value::Object(m) => m.values().any(|x| has_placeholder(x, word)),
        _ => false,
    }
}

fn replace_placeholder(v: &mut Value, word: &str, value: &str) {
    match v {
        Value::String(s) if s.contains(word) => *s = s.replace(word, value),
        Value::Array(a) => a.iter_mut().for_each(|x| replace_placeholder(x, word, value)),
        Value::Object(m) => m.values_mut().for_each(|x| replace_placeholder(x, word, value)),
        _ => {}
    }
}

/// `FAKE_MCP_CALLS`: `[{"tool": "app_inspect", "arguments": {…}, "server": "craftcrew"}]`
/// (`name` works for `tool`).
pub fn parse_calls(text: &str) -> Result<Vec<McpCall>, String> {
    let list: Vec<Value> = serde_json::from_str(text).map_err(|e| format!("FAKE_MCP_CALLS is not a JSON list: {e}"))?;
    list.iter()
        .map(|c| {
            let tool = c.get("tool").or_else(|| c.get("name")).and_then(Value::as_str).ok_or("FAKE_MCP_CALLS: a call without `tool`")?;
            Ok(McpCall {
                server: c.get("server").and_then(Value::as_str).map(str::to_owned),
                tool: tool.to_owned(),
                arguments: c.get("arguments").cloned().unwrap_or_else(|| json!({})),
            })
        })
        .collect()
}

/// The MCP servers in the agent's arguments.
pub fn mcp_servers(agent: &str, args: &[String]) -> Result<Vec<McpServer>, String> {
    match agent {
        "claude" => claude_servers(args),
        "codex" => codex_servers(args),
        "gemini" => gemini_servers(),
        other => Err(format!("unknown agent {other}")),
    }
}

/// `agy` has no flag for MCP servers: it reads `.agents/mcp_config.json` in its working folder
/// (`{"mcpServers": {name: {command, args?, env?}}}`), which CraftCrew writes for the task.
fn gemini_servers() -> Result<Vec<McpServer>, String> {
    let file = Path::new(".agents").join("mcp_config.json");
    let text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    let config: Value = serde_json::from_str(&text).map_err(|e| format!("{}: invalid JSON: {e}", file.display()))?;
    let Some(map) = config.get("mcpServers").and_then(Value::as_object) else { return Ok(Vec::new()) };
    map.iter().map(|(name, s)| server_from_json(name, s, false)).collect()
}

/// `--mcp-config <file|json>…`: `{"mcpServers": {name: {command, args?, env?}}}`.
fn claude_servers(args: &[String]) -> Result<Vec<McpServer>, String> {
    let mut servers = Vec::new();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        let inline = arg.strip_prefix("--mcp-config=");
        if arg != "--mcp-config" && inline.is_none() {
            continue;
        }
        let values: Vec<&str> = match inline {
            Some(v) => vec![v],
            None => iter.clone().take_while(|a| !a.starts_with('-')).map(String::as_str).collect(),
        };
        for value in values {
            let text = if value.trim_start().starts_with('{') {
                value.to_owned()
            } else {
                std::fs::read_to_string(value).map_err(|e| format!("--mcp-config {value}: {e}"))?
            };
            let config: Value = serde_json::from_str(&text).map_err(|e| format!("--mcp-config: invalid JSON: {e}"))?;
            if let Some(map) = config.get("mcpServers").and_then(Value::as_object) {
                for (name, s) in map {
                    servers.push(server_from_json(name, s, false)?);
                }
            }
        }
    }
    Ok(servers)
}

fn server_from_json(name: &str, s: &Value, codex: bool) -> Result<McpServer, String> {
    let command = s.get("command").and_then(Value::as_str).ok_or_else(|| format!("MCP server {name} has no `command`"))?;
    let strings = |v: Option<&Value>| -> Vec<String> {
        v.and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect()).unwrap_or_default()
    };
    let env = s
        .get("env")
        .and_then(Value::as_object)
        .map(|m| m.iter().filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_owned()))).collect())
        .unwrap_or_default();
    let inherit = codex.then(|| CODEX_MCP_ENV.iter().map(|v| (*v).to_owned()).chain(strings(s.get("env_vars"))).collect());
    Ok(McpServer { name: name.to_owned(), command: command.to_owned(), args: strings(s.get("args")), env, inherit })
}

/// `-c mcp_servers.<name>.<field>=<toml>` and `-c mcp_servers.<name>={…}` (TOML values, as
/// Codex reads them; a value that is not TOML is a plain string).
fn codex_servers(args: &[String]) -> Result<Vec<McpServer>, String> {
    let mut tables: BTreeMap<String, serde_json::Map<String, Value>> = BTreeMap::new();
    for pair in args.windows(2) {
        let [flag, setting] = pair else { continue };
        if flag != "-c" && flag != "--config" {
            continue;
        }
        let Some((key, raw)) = setting.split_once('=') else { continue };
        let Some(path) = key.trim().strip_prefix("mcp_servers.") else { continue };
        let value = toml_value(raw);
        let (name, field) = match path.split_once('.') {
            Some((name, field)) => (name.trim_matches('"'), Some(field)),
            None => (path.trim_matches('"'), None),
        };
        let table = tables.entry(name.to_owned()).or_default();
        match (field, value) {
            (Some(field), value) => {
                table.insert(field.to_owned(), value);
            }
            (None, Value::Object(map)) => table.extend(map),
            (None, _) => return Err(format!("-c mcp_servers.{name}: expected a table")),
        }
    }
    // A server turned off (`-c mcp_servers.<name>.enabled=false`, how CraftCrew keeps the user's
    // own servers out) is not started, as in the real Codex.
    tables
        .iter()
        .filter(|(_, t)| t.get("enabled") != Some(&Value::Bool(false)))
        .map(|(name, t)| server_from_json(name, &Value::Object(t.clone()), true))
        .collect()
}

fn toml_value(raw: &str) -> Value {
    toml::from_str::<toml::Table>(&format!("v = {raw}"))
        .ok()
        .and_then(|mut t| t.remove("v"))
        .and_then(|v| serde_json::to_value(v).ok())
        .unwrap_or_else(|| Value::String(raw.to_owned()))
}

// ---- the generated streams ---------------------------------------------------------------------

/// The Claude stream-json lines around `outcomes`.
pub fn claude_stream(cwd: &str, servers: &[McpServer], outcomes: &[CallOutcome]) -> Vec<Value> {
    let mut tools: Vec<String> = ["Read", "Glob", "Grep", "Edit", "Write"].iter().map(|t| (*t).to_owned()).collect();
    tools.extend(outcomes.iter().map(|o| format!("mcp__{}__{}", o.server, o.tool)));
    let servers: Vec<Value> = servers.iter().map(|s| json!({"name": s.name, "status": "connected"})).collect();
    let session = FAKE_SESSION_ID;
    let message = |content: Value| {
        json!({"type": "assistant", "message": {"model": "claude-opus-5-5", "id": "msg_fake", "type": "message", "role": "assistant", "content": content,
            "stop_reason": null, "stop_sequence": null, "usage": {"input_tokens": 2, "output_tokens": 7}}, "parent_tool_use_id": null, "session_id": session})
    };
    let mut lines = vec![json!({"type": "system", "subtype": "init", "cwd": cwd, "session_id": session, "tools": tools, "mcp_servers": servers,
        "model": "claude-opus-5-5", "permissionMode": "default", "apiKeySource": "none", "claude_code_version": crate::fake_agent::CLAUDE_VERSION})];
    for (i, o) in outcomes.iter().enumerate() {
        let id = format!("toolu_fake{}", i + 1);
        lines.push(message(json!([{"type": "tool_use", "id": id, "name": format!("mcp__{}__{}", o.server, o.tool), "input": o.arguments}])));
        lines.push(json!({"type": "user", "message": {"role": "user", "content": [{"tool_use_id": id, "type": "tool_result", "content": o.content, "is_error": o.is_error}]},
            "parent_tool_use_id": null, "session_id": session}));
    }
    let text = done_text(outcomes);
    lines.push(message(json!([{"type": "text", "text": text}])));
    lines.push(
        json!({"type": "result", "subtype": "success", "is_error": false, "duration_ms": 10, "duration_api_ms": 5, "num_turns": outcomes.len() + 1,
        "result": text, "stop_reason": "end_turn", "session_id": session, "total_cost_usd": 0, "usage": {"input_tokens": 2, "output_tokens": 7},
        "permission_denials": [], "terminal_reason": "completed"}),
    );
    lines
}

/// The Codex `--json` lines around `outcomes`.
pub fn codex_stream(outcomes: &[CallOutcome]) -> Vec<Value> {
    let mut lines = vec![json!({"type": "thread.started", "thread_id": FAKE_THREAD_ID}), json!({"type": "turn.started"})];
    for (i, o) in outcomes.iter().enumerate() {
        let item = |status: &str, result: Value, error: Value| {
            json!({"id": format!("item_{i}"), "type": "mcp_tool_call", "server": o.server, "tool": o.tool, "arguments": o.arguments,
                "result": result, "error": error, "status": status})
        };
        lines.push(json!({"type": "item.started", "item": item("in_progress", Value::Null, Value::Null)}));
        let done = if o.is_error {
            let message = o.content.get(0).and_then(|c| c.get("text")).and_then(Value::as_str).unwrap_or("error");
            item("failed", Value::Null, json!({"message": message}))
        } else {
            item("completed", json!({"content": o.content, "structured_content": o.structured}), Value::Null)
        };
        lines.push(json!({"type": "item.completed", "item": done}));
    }
    lines.push(
        json!({"type": "item.completed", "item": {"id": format!("item_{}", outcomes.len()), "type": "agent_message", "text": done_text(outcomes)}}),
    );
    lines.push(json!({"type": "turn.completed", "usage": {"input_tokens": 120, "cached_input_tokens": 0, "cache_write_input_tokens": 0, "output_tokens": 7, "reasoning_output_tokens": 0}}));
    lines
}

fn done_text(outcomes: &[CallOutcome]) -> String {
    let failed = outcomes.iter().filter(|o| o.is_error).count();
    format!("Called {} MCP tool(s), failed: {failed}.", outcomes.len())
}

// ---- talking to the MCP server -----------------------------------------------------------------

struct Session {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next_id: u64,
}

impl Session {
    fn start(server: &McpServer) -> Result<Self, String> {
        let mut command = Command::new(&server.command);
        if let Some(names) = &server.inherit {
            command.env_clear().envs(names.iter().filter_map(|n| Some((n, std::env::var_os(n)?))));
        }
        let mut child = command
            .args(&server.args)
            .envs(&server.env)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(|e| format!("MCP server {} ({}): {e}", server.name, server.command))?;
        let (Some(stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
            let _ = child.kill();
            return Err("MCP server without pipes".into());
        };
        Ok(Self { child, stdin, stdout: BufReader::new(stdout), next_id: 1 })
    }

    fn send(&mut self, message: &Value) -> Result<(), String> {
        writeln!(self.stdin, "{message}").and_then(|()| self.stdin.flush()).map_err(|e| format!("MCP server: writing: {e}"))
    }

    /// Send a request and wait for its response (skipping notifications and other ids).
    fn request(&mut self, method: &str, params: Value) -> Result<Value, String> {
        let id = self.next_id;
        self.next_id += 1;
        self.send(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))?;
        let mut line = String::new();
        loop {
            line.clear();
            let n = self.stdout.read_line(&mut line).map_err(|e| format!("MCP server: reading: {e}"))?;
            if n == 0 {
                return Err(format!("MCP server closed its output before answering {method}"));
            }
            let Ok(reply) = serde_json::from_str::<Value>(line.trim()) else { continue };
            if reply.get("id").and_then(Value::as_u64) == Some(id) {
                return Ok(reply);
            }
        }
    }

    fn finish(mut self) {
        drop(self.stdin);
        for _ in 0..50 {
            if matches!(self.child.try_wait(), Ok(Some(_))) {
                return;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// `initialize`, then every call of `server`'s.
pub fn call_server(server: &McpServer, calls: &[&McpCall]) -> Result<Vec<CallOutcome>, String> {
    let mut session = Session::start(server)?;
    let init = session.request(
        "initialize",
        json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "fake-agent", "version": env!("CARGO_PKG_VERSION")}}),
    );
    let init = match init {
        Ok(reply) if reply.get("result").is_some() => reply,
        Ok(reply) => {
            session.finish();
            return Err(format!("MCP initialize failed: {reply}"));
        }
        Err(e) => {
            session.finish();
            return Err(e);
        }
    };
    log_debug(&format!("MCP {}: {}", server.name, init["result"]["serverInfo"]));
    if let Err(e) = session.send(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"})) {
        session.finish();
        return Err(e);
    }
    let mut outcomes = Vec::new();
    // `$APP` in arguments: the task's first app (from `apps_list`), `$TASK_DIR` its folder (from
    // `workspace_info`), so one list of calls fits the agent of every task.
    let mut known: BTreeMap<&str, String> = BTreeMap::new();
    for call in calls {
        let mut arguments = call.arguments.clone();
        for (word, tool, pick) in [("$APP", "apps_list", "/apps/0/app"), ("$TASK_DIR", "workspace_info", "/task_folder")] {
            if !has_placeholder(&arguments, word) {
                continue;
            }
            if !known.contains_key(word) {
                let value = session
                    .request("tools/call", json!({"name": tool, "arguments": {}}))
                    .ok()
                    .and_then(|r| r["result"]["content"][0]["text"].as_str().map(str::to_owned))
                    .and_then(|t| serde_json::from_str::<Value>(&t).ok())
                    .and_then(|v| v.pointer(pick).and_then(Value::as_str).map(str::to_owned))
                    .unwrap_or_default();
                known.insert(word, value);
            }
            replace_placeholder(&mut arguments, word, known.get(word).map_or("", String::as_str));
        }
        let reply = match session.request("tools/call", json!({"name": call.tool, "arguments": arguments})) {
            Ok(reply) => reply,
            Err(e) => {
                session.finish();
                return Err(e);
            }
        };
        let (content, structured, is_error) = match (reply.get("result"), reply.get("error")) {
            (Some(r), _) => (
                r.get("content").cloned().unwrap_or_else(|| json!([])),
                r.get("structuredContent").cloned().unwrap_or(Value::Null),
                r.get("isError").and_then(Value::as_bool).unwrap_or(false),
            ),
            (None, Some(e)) => {
                let message = e.get("message").and_then(Value::as_str).unwrap_or("error");
                (json!([{"type": "text", "text": message}]), Value::Null, true)
            }
            (None, None) => (json!([{"type": "text", "text": "empty reply"}]), Value::Null, true),
        };
        outcomes.push(CallOutcome {
            server: server.name.clone(),
            tool: call.tool.clone(),
            arguments: call.arguments.clone(),
            content,
            structured,
            is_error,
        });
    }
    session.finish();
    Ok(outcomes)
}

fn log_debug(text: &str) {
    if std::env::var_os("FAKE_AGENT_DEBUG").is_some() {
        eprintln!("fake-agent: {text}");
    }
}

/// Every call, in the order given, each to its server.
pub fn run_calls(servers: &[McpServer], calls: &[McpCall]) -> Result<Vec<CallOutcome>, String> {
    let first = servers.first().ok_or("FAKE_MCP_CALLS: the agent's configuration has no MCP servers (--mcp-config / -c mcp_servers…)")?;
    let mut outcomes = Vec::new();
    // Consecutive calls to the same server share one session.
    let mut i = 0;
    while let Some(call) = calls.get(i) {
        let name = call.server.as_deref().unwrap_or(&first.name);
        let server = servers.iter().find(|s| s.name == name).ok_or_else(|| format!("MCP server {name} is not in the configuration"))?;
        let group: Vec<&McpCall> =
            calls.get(i..).unwrap_or_default().iter().take_while(|c| c.server.as_deref().unwrap_or(&first.name) == name).collect();
        i += group.len();
        outcomes.extend(call_server(server, &group)?);
    }
    Ok(outcomes)
}

// ---- the binary --------------------------------------------------------------------------------

/// `FAKE_FIXTURE_DIR`: the first `NN.jsonl` no run took yet; this run takes it (`.taken-NN`).
fn next_fixture(dir: &Path) -> Result<PathBuf, String> {
    for n in 1..=99u32 {
        let path = dir.join(format!("{n:02}.jsonl"));
        if !path.is_file() {
            break;
        }
        match std::fs::OpenOptions::new().write(true).create_new(true).open(dir.join(format!(".taken-{n:02}"))) {
            Ok(_) => return Ok(path),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
            Err(e) => return Err(format!("FAKE_FIXTURE_DIR {}: {e}", dir.display())),
        }
    }
    Err(format!("FAKE_FIXTURE_DIR {}: no fixture left for this run", dir.display()))
}

/// "Generate" the files of `FAKE_WRITE_FILES` (`{"<path>": "<source>"}`) from the folder `cwd`,
/// for run `run`: see the module's documentation.
fn write_files(spec: &str, cwd: &Path, run: &str) -> Result<(), String> {
    let files: BTreeMap<String, String> =
        serde_json::from_str(spec).map_err(|e| format!("FAKE_WRITE_FILES: not a JSON object of path and source: {e}"))?;
    for (to, source) in files {
        // An absolute path replaces `cwd`.
        let to = cwd.join(to.replace("{run}", run));
        let failed = |e: std::io::Error| format!("FAKE_WRITE_FILES {}: {e}", to.display());
        if let Some(parent) = to.parent() {
            std::fs::create_dir_all(parent).map_err(failed)?;
        }
        match source.strip_prefix("text:") {
            Some(text) => std::fs::write(&to, text).map_err(failed)?,
            None => {
                let from = if Path::new(&source).is_absolute() { PathBuf::from(&source) } else { crate::media::media_fixture(&source) };
                // Read and written, not `fs::copy`: on macOS a copy keeps the source's time, and a
                // file the agent just made is new (a message's results are the files changed since
                // its task started).
                let bytes = std::fs::read(&from).map_err(|e| format!("FAKE_WRITE_FILES {} from {}: {e}", to.display(), from.display()))?;
                std::fs::write(&to, bytes).map_err(failed)?;
            }
        }
    }
    Ok(())
}

/// Wait until `file` exists, looking every 10 ms, for at most `max`.
fn wait_for_file(file: &Path, max: Duration) -> Result<(), String> {
    let started = std::time::Instant::now();
    while !file.exists() {
        if started.elapsed() >= max {
            return Err(format!("FAKE_WAIT_FILE {}: not there after {} s", file.display(), max.as_secs()));
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    Ok(())
}

/// Run a task as `agent` with `args`.
pub fn main(agent: &str, args: &[String]) -> ExitCode {
    // `FAKE_FIXTURE_CLAUDE` before `FAKE_FIXTURE`, and so on: one agent can be told apart.
    let env = |name: &str| {
        let get = |n: &str| std::env::var(n).ok().filter(|v| !v.is_empty());
        get(&format!("{name}_{}", agent.to_ascii_uppercase())).or_else(|| get(name))
    };
    let mut stdin = Vec::new();
    let _ = std::io::stdin().read_to_end(&mut stdin);
    let stdin = String::from_utf8_lossy(&stdin).into_owned();
    let cwd = std::env::current_dir().map(|p| p.display().to_string()).unwrap_or_default();

    // No prompt: no run. The answer of the real CLI (what `doctor` checks the arguments with).
    if stdin.trim().is_empty()
        && let Some((out, err, code)) = empty_prompt(agent, args, env("FAKE_EMPTY_PROMPT").as_deref())
    {
        print!("{out}");
        eprint!("{err}");
        return ExitCode::from(code);
    }

    if let Some(out) = env("FAKE_ARGS_OUT") {
        let api_vars: serde_json::Map<String, Value> =
            API_VARS.iter().map(|v| ((*v).to_owned(), Value::Bool(std::env::var_os(v).is_some()))).collect();
        // The deadlines for MCP tool calls it was started with (Claude Code reads them there).
        let tool_env: serde_json::Map<String, Value> =
            TOOL_ENV_VARS.iter().filter_map(|v| std::env::var(v).ok().map(|value| ((*v).to_owned(), Value::String(value)))).collect();
        // `task`: whose agent CraftCrew said this is (`CRAFTCREW_TASK`).
        let line = json!({"agent": agent, "argv": args, "cwd": cwd, "stdin": stdin, "api_vars": api_vars, "images": images_got(agent, args, &stdin), "tool_env": tool_env, "task": env(craftcrew_proto::ipc::TASK_VAR)});
        if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(&out) {
            let _ = file.write_all(format!("{line}\n").as_bytes());
        }
    }

    let delay = env("FAKE_DELAY_MS").and_then(|v| v.parse::<u64>().ok()).map(Duration::from_millis);
    // The run that makes one picture for the hub's `generate_image`: see `crate::fake_image`.
    if agent == "codex" && crate::fake_image::is_image_run(args) {
        return crate::fake_image::main(env("FAKE_IMAGE").as_deref(), delay);
    }
    let mut exit: u8 = env("FAKE_EXIT").and_then(|v| v.parse().ok()).unwrap_or(0);
    // The number of the `FAKE_FIXTURE_DIR` fixture this run took, for `{run}` in `FAKE_WAIT_FILE`.
    let mut run_number = "00".to_owned();
    let lines: Vec<String> = match env("FAKE_MCP_CALLS") {
        Some(calls) => {
            let outcomes = parse_calls(&calls).and_then(|calls| {
                let servers = mcp_servers(agent, args)?;
                run_calls(&servers, &calls).map(|o| (servers, o))
            });
            match outcomes {
                Ok((servers, outcomes)) => {
                    // `agy`'s stream has no fixture for tool steps yet: its calls are made, and
                    // its answer is the plain one (the hub records each call itself).
                    if agent == "gemini" {
                        GEMINI_OK.lines().map(str::to_owned).collect()
                    } else {
                        let stream = if agent == "codex" { codex_stream(&outcomes) } else { claude_stream(&cwd, &servers, &outcomes) };
                        stream.iter().map(Value::to_string).collect()
                    }
                }
                Err(e) => {
                    eprintln!("fake-agent: {e}");
                    return ExitCode::from(1);
                }
            }
        }
        None => {
            let fixture = match env("FAKE_FIXTURE_DIR").map(|dir| next_fixture(Path::new(&dir))) {
                Some(Ok(path)) => {
                    if let Some(number) = path.file_stem().and_then(|n| n.to_str()) {
                        number.clone_into(&mut run_number);
                    }
                    Some(path.display().to_string())
                }
                Some(Err(e)) => {
                    eprintln!("fake-agent: {e}");
                    return ExitCode::from(2);
                }
                None => env("FAKE_FIXTURE"),
            };
            let text = match fixture {
                Some(path) => match std::fs::read_to_string(&path) {
                    Ok(text) => text,
                    Err(e) => {
                        eprintln!("fake-agent: FAKE_FIXTURE {path}: {e}");
                        exit = 2;
                        String::new()
                    }
                },
                None if agent == "codex" => CODEX_SUCCESS.to_owned(),
                None if agent == "gemini" => GEMINI_OK.to_owned(),
                None => CLAUDE_SUCCESS.to_owned(),
            };
            // `<cwd>` in a fixture is the folder the agent runs in, so a fixture can name a file
            // of the task's own folder as the real CLIs do (by its whole path).
            let here = serde_json::to_string(&cwd).map(|s| s.trim_matches('"').to_owned()).unwrap_or_default();
            text.lines().map(|l| l.replace("<cwd>", &here)).collect()
        }
    };

    let mut stdout = std::io::stdout().lock();
    let mut print = |line: &str| {
        if let Some(d) = delay {
            std::thread::sleep(d);
        }
        writeln!(stdout, "{line}").and_then(|()| stdout.flush()).is_ok()
    };
    // What it says before it waits (`FAKE_WAIT_AFTER`).
    let first = env("FAKE_WAIT_AFTER").and_then(|v| v.parse::<usize>().ok()).unwrap_or(0).min(lines.len());
    let (before, rest) = lines.split_at(first);
    // The reader may have gone (a cancelled run): stop quietly.
    if !before.iter().all(|line| print(line)) {
        return ExitCode::from(exit);
    }
    if let Some(file) = env("FAKE_WAIT_FILE")
        && let Err(e) = wait_for_file(Path::new(&file.replace("{run}", &run_number)), WAIT_FILE_MAX)
    {
        eprintln!("fake-agent: {e}");
        return ExitCode::from(3);
    }
    if let Some(idle) = env("FAKE_IDLE_MS").and_then(|v| v.parse::<u64>().ok()) {
        std::thread::sleep(Duration::from_millis(idle));
    }
    if let Some(files) = env("FAKE_WRITE_FILES")
        && let Err(e) = write_files(&files, Path::new(&cwd), &run_number)
    {
        eprintln!("fake-agent: {e}");
        return ExitCode::from(4);
    }
    if !rest.iter().all(|line| print(line)) {
        return ExitCode::from(exit);
    }
    if let Some(text) = env("FAKE_STDERR") {
        eprintln!("{text}");
    }
    ExitCode::from(exit)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(s: &[&str]) -> Vec<String> {
        s.iter().map(|a| (*a).to_owned()).collect()
    }

    #[test]
    fn a_run_writes_the_files_it_generated() {
        let dir = tempfile::tempdir().unwrap();
        let own = dir.path().join("own.bin");
        std::fs::write(&own, [1, 2, 3]).unwrap();
        let elsewhere = dir.path().join("elsewhere/out.wav");
        let spec = json!({"poster.png": "image.png", "work/run-{run}/notes.txt": "text:two\nlines", "copy.bin": own, elsewhere.to_str().unwrap(): "tone.wav"});
        let task = dir.path().join("task");
        std::fs::create_dir(&task).unwrap();
        write_files(&spec.to_string(), &task, "03").unwrap();
        assert_eq!(std::fs::read(task.join("poster.png")).unwrap(), std::fs::read(crate::media::media_fixture("image.png")).unwrap());
        assert_eq!(std::fs::read_to_string(task.join("work/run-03/notes.txt")).unwrap(), "two\nlines");
        assert_eq!(std::fs::read(task.join("copy.bin")).unwrap(), [1, 2, 3]);
        assert_eq!(crate::media::MediaKind::of_file(&elsewhere), Some(crate::media::MediaKind::Wav), "an absolute path is used as it is");

        let err = write_files(r#"{"a.png": "no-such-fixture.png"}"#, &task, "01").unwrap_err();
        assert!(err.starts_with("FAKE_WRITE_FILES ") && err.contains("no-such-fixture.png"), "{err}");
        assert!(write_files("[1]", &task, "01").unwrap_err().starts_with("FAKE_WRITE_FILES: not a JSON object"));
    }

    #[test]
    fn a_run_waits_for_its_file() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("go");
        let err = wait_for_file(&file, Duration::from_millis(30)).unwrap_err();
        assert!(err.starts_with("FAKE_WAIT_FILE ") && err.ends_with("not there after 0 s"), "{err}");
        let made = file.clone();
        let maker = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(50));
            std::fs::write(made, "").unwrap();
        });
        wait_for_file(&file, Duration::from_secs(20)).unwrap();
        maker.join().unwrap();
    }

    #[test]
    fn every_run_takes_the_next_fixture() {
        let dir = tempfile::tempdir().unwrap();
        for n in ["01", "02"] {
            std::fs::write(dir.path().join(format!("{n}.jsonl")), n).unwrap();
        }
        assert_eq!(next_fixture(dir.path()).unwrap(), dir.path().join("01.jsonl"));
        assert_eq!(next_fixture(dir.path()).unwrap(), dir.path().join("02.jsonl"));
        assert!(next_fixture(dir.path()).unwrap_err().contains("no fixture left"));
    }

    #[test]
    fn what_starts_a_task() {
        assert!(is_run("claude", &strings(&["-p", "--output-format", "stream-json"])));
        assert!(!is_run("claude", &strings(&["auth", "status", "--json"])));
        assert!(is_run("codex", &strings(&["-c", "forced_login_method=\"chatgpt\"", "exec", "--json", "-"])));
        assert!(!is_run("codex", &strings(&["-c", "forced_login_method=\"chatgpt\"", "login", "status"])));
        assert!(is_run("gemini", &strings(&["--input-format", "stream-json", "--output-format", "stream-json"])));
        assert!(is_run("gemini", &strings(&["-p", "hi", "--output-format", "stream-json"])));
        assert!(!is_run("gemini", &strings(&["--version"])));
    }

    #[test]
    fn claude_mcp_config_inline_and_from_a_file() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("mcp.json");
        std::fs::write(&file, r#"{"mcpServers":{"craftcrew":{"command":"/bin/craftcrew","args":["mcp","--task","abc123"],"env":{"X":"1"}}}}"#)
            .unwrap();
        let servers = mcp_servers("claude", &strings(&["-p", "--mcp-config", file.to_str().unwrap(), "--strict-mcp-config"])).unwrap();
        assert_eq!(
            servers,
            [McpServer {
                name: "craftcrew".into(),
                command: "/bin/craftcrew".into(),
                args: strings(&["mcp", "--task", "abc123"]),
                env: BTreeMap::from([("X".into(), "1".into())]),
                inherit: None,
            }]
        );
        let inline = mcp_servers("claude", &strings(&["--mcp-config", r#"{"mcpServers":{"a":{"command":"x"}}}"#])).unwrap();
        assert_eq!(inline[0].name, "a");
        assert!(mcp_servers("claude", &strings(&["-p"])).unwrap().is_empty());
    }

    #[test]
    fn codex_mcp_servers_from_config_overrides() {
        let args = strings(&[
            "-c",
            "forced_login_method=\"chatgpt\"",
            "exec",
            "-c",
            "mcp_servers.craftcrew.command=\"/bin/craftcrew\"",
            "-c",
            r#"mcp_servers.craftcrew.args=["mcp", "--task", "abc123"]"#,
            "-c",
            r#"mcp_servers.craftcrew.env={X = "1"}"#,
            "-c",
            r#"mcp_servers.craftcrew.env_vars=["CRAFTCREW_HOME"]"#,
            "-c",
            r#"mcp_servers.another={command = "y", args = []}"#,
            "--json",
        ]);
        let servers = mcp_servers("codex", &args).unwrap();
        assert_eq!(servers.len(), 2);
        assert_eq!(
            servers[1],
            McpServer {
                name: "craftcrew".into(),
                command: "/bin/craftcrew".into(),
                args: strings(&["mcp", "--task", "abc123"]),
                env: BTreeMap::from([("X".into(), "1".into())]),
                inherit: Some(CODEX_MCP_ENV.iter().map(|v| (*v).to_owned()).chain(["CRAFTCREW_HOME".to_owned()]).collect()),
            }
        );
        assert_eq!(servers[0].command, "y");
        assert_eq!(servers[0].inherit.as_ref().map(Vec::len), Some(CODEX_MCP_ENV.len()));
    }

    #[test]
    fn calls_list() {
        let calls = parse_calls(r#"[{"tool":"app_inspect","arguments":{"app":"vectorcraft"}},{"name":"x","server":"s"}]"#).unwrap();
        assert_eq!(calls[0], McpCall { server: None, tool: "app_inspect".into(), arguments: json!({"app": "vectorcraft"}) });
        assert_eq!((calls[1].server.as_deref(), calls[1].arguments.clone()), (Some("s"), json!({})));
        assert!(parse_calls("{}").is_err());
        assert!(parse_calls(r#"[{"arguments":{}}]"#).is_err());
    }

    #[test]
    fn streams_carry_the_results() {
        let ok = CallOutcome {
            server: "craftcrew".into(),
            tool: "app_inspect".into(),
            arguments: json!({"app": "vectorcraft"}),
            content: json!([{"type": "text", "text": "{}"}]),
            structured: Value::Null,
            is_error: false,
        };
        let bad = CallOutcome { is_error: true, content: json!([{"type": "text", "text": "does not work"}]), ..ok.clone() };
        let claude = claude_stream("/tmp", &[], &[ok.clone(), bad.clone()]);
        assert_eq!(claude[1]["message"]["content"][0]["name"], "mcp__craftcrew__app_inspect");
        assert_eq!(claude[2]["message"]["content"][0]["tool_use_id"], "toolu_fake1");
        assert_eq!(claude[4]["message"]["content"][0]["is_error"], true);
        assert_eq!(claude.last().unwrap()["num_turns"], 3);
        let codex = codex_stream(&[ok, bad]);
        assert_eq!(codex[3]["item"]["status"], "completed");
        assert_eq!(codex[5]["item"]["error"]["message"], "does not work");
        assert_eq!(codex.last().unwrap()["type"], "turn.completed");
    }
}
