//! Claude Code: `claude -p --output-format stream-json --verbose`, the prompt on stdin.
//!
//! ```text
//! claude -p --output-format stream-json --verbose [--resume <session>]
//!        <mode flags> --mcp-config <task>.mcp.json --strict-mcp-config
//!        [--append-system-prompt-file <file>] --add-dir ~/CraftCrew/exchange [--add-dir …]
//!        [--max-turns <n>] [--model <model>] [--effort <effort>]
//! ```
//!
//! - The only MCP server is the CraftCrew hub (`craftcrew mcp --task <id>`, [`write_mcp_config`]);
//!   `--strict-mcp-config` keeps the user's other servers out (`isolate_mcp`).
//! - `--setting-sources project,local` keeps the user's own `~/.claude` out (`isolate_skills`):
//!   their skills, settings, CLAUDE.md and plugins. The agent still gets the skills CraftCrew
//!   copied to `<working folder>/.claude/skills` (project) and the CLI's built-in ones (checked
//!   with Claude Code 2.1.325: the `system/init` skills drop from 231 to the 19 built-ins plus
//!   the folder's own).
//! - A resumed session keeps its system prompt, so `--append-system-prompt-file` goes only with
//!   a new one.
//! - `--max-turns` and `--append-system-prompt-file` are hidden from `--help` but accepted by
//!   Claude Code 2.1.296 (the option table has `--max-turns <turns>` with `.hideHelp()`;
//!   `claude -p --max-turns 2` with no prompt says "Input must be provided…", while
//!   `--max-turnz` is an unknown option), so turns are limited by the CLI itself.
//! - **Pictures** (`AgentRunOptions::images`): the prompt is then one message of `--input-format
//!   stream-json` on stdin ([`user_message`]): `{"type":"user","message":{"role":"user",
//!   "content":[{"type":"text","text":"Picture 1: `<file>`"},{"type":"image","source":{"type":
//!   "base64","media_type":"image/jpeg","data":"…"}},…,{"type":"text","text":"<prompt>"}]}}`.
//!   Stdin ends after it, and Claude Code ends the run when the turn is done. Checked on Claude
//!   Code 2.1.339 without sending anything: with an empty stdin the same flags exit with 0 and
//!   print nothing, and a line that is not JSON gives "Error parsing streaming input line". The
//!   message's shape is the Agent SDK's streaming input; a run with a picture was not recorded.
//!   Without pictures the prompt stays plain text, as before.
//! - Without `model` / `effort`, the CLI's own default (`claude --help`: `--effort <level>`, "low,
//!   medium, high, xhigh, max").
//!
//! The parser turns `stream-json` into events: `system/init` → `SessionStarted`; `assistant`
//! text → `Text`, `tool_use` → `ToolCall`; `user` `tool_result` → `ToolResult` (and
//! `Screenshot` for the hub's `app_screenshot`, `FileWritten` for a finished call of one of
//! [`WRITE_TOOLS`]); `rate_limit_event` `rejected` → `LimitReached`; `result` → `Usage` + `Done`,
//! and before them one `Error` naming the tools in its `permission_denials`
//! ([`crate::adapter::refused_event`]): with `--permission-prompts none` a refused tool does not
//! fail the run, so without it nothing would say why the agent did less than asked. Anything
//! else is ignored. A usage limit in a failed result is also found by the runner (`detect_limit`).
//!
//! Usage: the totals and the cache come from `result`; the context is the input of the last
//! `assistant` request (`message.usage`: uncached + written to + read from the cache). Claude Code
//! writes one `assistant` line per content block, each with the same `message.id` and usage, so
//! the last one is kept, never a sum.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use craftcrew_proto::{AgentEvent, AgentKind, CraftApp};
use serde_json::{Value, json};

use crate::adapter::{AgentAdapter, AgentRunOptions, CommandSpec, LineParser, PromptImage};
use crate::permissions::{PermissionArgsOpts, permission_args};

/// The exchange folder every agent may use besides its task folder: `~/CraftCrew/exchange`.
pub const EXCHANGE_DIR: &str = "exchange";

/// The CraftCrew hub's tool that takes a screenshot (`mcp__craftcrew__app_screenshot`).
pub const SCREENSHOT_TOOL: &str = "app_screenshot";

/// Claude Code's own tools that write a file, and the parameters that name it. A finished call
/// gives [`AgentEvent::FileWritten`], as the hub's tools do for what an app wrote. A file a shell
/// command wrote is not known here: the session's results find it by its time.
pub const WRITE_TOOLS: &[&str] = &["Write", "Edit", "MultiEdit", "NotebookEdit"];
const WRITE_PATH_KEYS: &[&str] = &["file_path", "notebook_path"];

/// A tool result's summary is at most this many characters.
pub const SUMMARY_CHARS: usize = 300;

#[derive(Debug, Clone, Copy, Default)]
pub struct ClaudeAdapter;

impl AgentAdapter for ClaudeAdapter {
    fn kind(&self) -> AgentKind {
        AgentKind::Claude
    }

    fn build_command(&self, opts: &AgentRunOptions) -> CommandSpec {
        let mut args: Vec<String> = ["-p", "--output-format", "stream-json", "--verbose"].iter().map(|a| (*a).to_owned()).collect();
        let mut push = |flag: &str, value: String| {
            args.push(flag.to_owned());
            args.push(value);
        };
        if let Some(session) = &opts.resume_session_id {
            push("--resume", session.clone());
        }
        let is_resume = opts.resume_session_id.is_some();
        if let Some(config) = &opts.mcp_config_path {
            push("--mcp-config", config.display().to_string());
        }
        if !is_resume && let Some(file) = &opts.append_system_prompt_file {
            push("--append-system-prompt-file", file.display().to_string());
        }
        for dir in std::iter::once(opts.workspace_dir.join(EXCHANGE_DIR)).chain(opts.extra_dirs.iter().cloned()).chain(opts.read_dirs.iter().cloned())
        {
            push("--add-dir", dir.display().to_string());
        }
        if let Some(turns) = opts.max_turns {
            push("--max-turns", turns.to_string());
        }
        if let Some(model) = &opts.model {
            push("--model", model.clone());
        }
        if let Some(effort) = &opts.effort {
            push("--effort", effort.clone());
        }
        if opts.isolate_mcp {
            args.push("--strict-mcp-config".to_owned());
        }
        if opts.isolate_skills {
            args.extend(["--setting-sources".to_owned(), "project,local".to_owned()]);
        }
        // Pictures go in the prompt itself, which then is one message of the stream-json input
        // (stdin ends after it, and with it the run). Without pictures: the prompt as text.
        let stdin = if opts.images.is_empty() {
            opts.prompt.clone()
        } else {
            args.extend(["--input-format".to_owned(), "stream-json".to_owned()]);
            user_message(&opts.prompt, &opts.images)
        };
        // Last: `--allowedTools` takes every word after it.
        args.extend(permission_args(AgentKind::Claude, opts.permission, &PermissionArgsOpts::of(opts, is_resume)));
        CommandSpec { bin: opts.bin.clone().unwrap_or_else(|| PathBuf::from("claude")), args, stdin: Some(stdin) }
    }

    fn new_parser(&self, _opts: &AgentRunOptions) -> Box<dyn LineParser> {
        Box::new(ClaudeParser::default())
    }
}

/// The MCP configuration with the CraftCrew hub as the only server: `craftcrew mcp --task <id>`.
/// `tool_deadline` is the server's `timeout` (milliseconds): the wall-clock limit of one call,
/// and the least Claude Code waits for a server that says nothing (30 minutes for a stdio server
/// otherwise), so a followed export is not given up on.
pub fn mcp_config(craftcrew: &Path, task_id: &str, tool_deadline: Duration) -> Value {
    let timeout = u64::try_from(tool_deadline.as_millis()).unwrap_or(u64::MAX);
    json!({"mcpServers": {"craftcrew": {"command": craftcrew.display().to_string(), "args": ["mcp", "--task", task_id], "timeout": timeout}}})
}

/// Write [`mcp_config`] to `<prompts_dir>/<task>.mcp.json` (only the user may read it) and
/// return its path, for [`AgentRunOptions::mcp_config_path`].
pub fn write_mcp_config(prompts_dir: &Path, task_id: &str, craftcrew: &Path, tool_deadline: Duration) -> std::io::Result<PathBuf> {
    use std::io::Write as _;
    std::fs::create_dir_all(prompts_dir)?;
    let path = prompts_dir.join(format!("{task_id}.mcp.json"));
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    // On Windows the folders under %USERPROFILE% are the user's own already.
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        options.mode(0o600);
    }
    let mut file = options.open(&path)?;
    file.write_all(format!("{:#}\n", mcp_config(craftcrew, task_id, tool_deadline)).as_bytes())?;
    Ok(path)
}

/// The prompt with its pictures as one line of `--input-format stream-json`:
/// `{"type":"user","message":{"role":"user","content":[…]}}`, each picture after a line that
/// says which file it is (`Picture 1: <path>`), then the prompt. The files are read here; one
/// that cannot be read, or is not a PNG, JPEG or WebP after all, is named as not shown.
pub fn user_message(prompt: &str, images: &[PromptImage]) -> String {
    use base64::Engine as _;
    let mut content = Vec::new();
    for (n, image) in images.iter().enumerate() {
        let label = format!("Picture {}: `{}`", n + 1, image.source.display());
        let read = std::fs::read(&image.file).map_err(|e| e.to_string()).and_then(|bytes| match crate::adapter::image_media_type(&bytes) {
            Some(media_type) => Ok((media_type, bytes)),
            None => Err("not a PNG, JPEG or WebP picture".to_owned()),
        });
        match read {
            Ok((media_type, bytes)) => {
                let data = base64::engine::general_purpose::STANDARD.encode(bytes);
                content.push(json!({"type": "text", "text": label}));
                content.push(json!({"type": "image", "source": {"type": "base64", "media_type": media_type, "data": data}}));
            }
            Err(e) => {
                log::warn!("claude: picture {}: {e}", image.file.display());
                content.push(json!({"type": "text", "text": format!("{label} (could not be shown: {e}; open the file yourself)")}));
            }
        }
    }
    content.push(json!({"type": "text", "text": prompt}));
    format!("{}\n", json!({"type": "user", "message": {"role": "user", "content": content}}))
}

/// `claude -p --output-format stream-json` → events.
#[derive(Debug, Default)]
pub struct ClaudeParser {
    /// `tool_use` id → (tool name, its input), for naming results and finding screenshots.
    tools: HashMap<String, (String, Value)>,
    /// The input of the last request the agent itself made (not a subagent's).
    context_tokens: Option<u64>,
    /// The CLI ended the run at `--max-turns` (`result` with `error_max_turns`).
    out_of_turns: bool,
}

impl LineParser for ClaudeParser {
    fn parse_line(&mut self, line: &str) -> Vec<AgentEvent> {
        let Ok(v) = serde_json::from_str::<Value>(line) else {
            log::debug!("claude: not JSON: {line}");
            return Vec::new();
        };
        let text = |v: &Value| v.as_str().map(str::to_owned);
        match v["type"].as_str() {
            Some("system") if v["subtype"] == "init" => {
                text(&v["session_id"]).map(|session_id| AgentEvent::SessionStarted { session_id }).into_iter().collect()
            }
            Some("assistant") => self.assistant(&v),
            Some("user") => self.tool_results(&v),
            Some("rate_limit_event") if v["rate_limit_info"]["status"] == "rejected" => {
                let info = &v["rate_limit_info"];
                vec![AgentEvent::LimitReached { resets_at_ms: info["resetsAt"].as_i64().map(|s| s.saturating_mul(1000)), raw: info.to_string() }]
            }
            Some("result") => {
                self.out_of_turns = v["subtype"] == "error_max_turns";
                result(&v, self.context_tokens)
            }
            _ => Vec::new(),
        }
    }

    fn out_of_turns(&self) -> bool {
        self.out_of_turns
    }
}

impl ClaudeParser {
    fn assistant(&mut self, v: &Value) -> Vec<AgentEvent> {
        // An API error Claude Code shows as its own message; the result repeats it.
        if v["message"]["model"] == "<synthetic>" || v["isApiErrorMessage"] == true {
            return Vec::new();
        }
        if v["parent_tool_use_id"].is_null() {
            let usage = &v["message"]["usage"];
            let read: Vec<u64> =
                ["input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens"].iter().filter_map(|k| usage[*k].as_u64()).collect();
            if !read.is_empty() {
                self.context_tokens = Some(read.iter().sum());
            }
        }
        let Some(content) = v["message"]["content"].as_array() else { return Vec::new() };
        let mut events = Vec::new();
        for item in content {
            match item["type"].as_str() {
                Some("text") => {
                    if let Some(text) = item["text"].as_str().filter(|t| !t.trim().is_empty()) {
                        events.push(AgentEvent::Text { text: text.to_owned() });
                    }
                }
                Some("tool_use") => {
                    let name = item["name"].as_str().unwrap_or_default().to_owned();
                    let input = item["input"].clone();
                    if let Some(id) = item["id"].as_str() {
                        self.tools.insert(id.to_owned(), (name.clone(), input.clone()));
                    }
                    events.push(AgentEvent::ToolCall { name, input });
                }
                _ => {}
            }
        }
        events
    }

    fn tool_results(&mut self, v: &Value) -> Vec<AgentEvent> {
        let Some(content) = v["message"]["content"].as_array() else { return Vec::new() };
        let mut events = Vec::new();
        for item in content.iter().filter(|i| i["type"] == "tool_result") {
            let tool = item["tool_use_id"].as_str().and_then(|id| self.tools.remove(id));
            let ok = item["is_error"] != true;
            let full = result_text(&item["content"]);
            let done = tool.as_ref().filter(|_| ok);
            let shot = done.and_then(|(name, input)| screenshot(name, input, &full));
            let written = done.and_then(|(name, input)| crate::adapter::written_file(name, input, WRITE_TOOLS, WRITE_PATH_KEYS));
            events.push(AgentEvent::ToolResult { name: tool.map(|(name, _)| name), ok, summary: summarize(&full) });
            events.extend(shot);
            events.extend(written);
        }
        events
    }
}

/// The screenshot a successful `app_screenshot` produced (`{"path": …}`), for the app it was
/// asked of.
fn screenshot(name: &str, input: &Value, result: &str) -> Option<AgentEvent> {
    if !name.ends_with(&format!("__{SCREENSHOT_TOOL}")) {
        return None;
    }
    let app: CraftApp = input["app"].as_str()?.parse().ok()?;
    let parsed: Value = serde_json::from_str(result).ok()?;
    let path = parsed["path"].as_str()?.to_owned();
    Some(AgentEvent::Screenshot { app, path })
}

/// The text of a tool result: a string, or the text items of a list (`[image]` for an image).
fn result_text(content: &Value) -> String {
    match content {
        Value::String(s) => s.clone(),
        Value::Array(items) => items
            .iter()
            .map(|i| match i["type"].as_str() {
                Some("text") => i["text"].as_str().unwrap_or_default().to_owned(),
                Some("image") => "[image]".to_owned(),
                _ => String::new(),
            })
            .filter(|t| !t.is_empty())
            .collect::<Vec<_>>()
            .join(" "),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

/// At most [`SUMMARY_CHARS`] characters (cut on a character, with `…`), on one line.
pub fn summarize(text: &str) -> String {
    let one_line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if one_line.chars().count() <= SUMMARY_CHARS {
        return one_line;
    }
    let mut cut: String = one_line.chars().take(SUMMARY_CHARS - 1).collect();
    cut.push('…');
    cut
}

/// `result` → `Usage` + `Done`, with the context of the last request.
fn result(v: &Value, context_tokens: Option<u64>) -> Vec<AgentEvent> {
    let usage = &v["usage"];
    let tokens = |keys: &[&str]| -> Option<u64> {
        let found: Vec<u64> = keys.iter().filter_map(|k| usage[*k].as_u64()).collect();
        (!found.is_empty()).then(|| found.iter().sum())
    };
    let ok = v["subtype"] == "success" && v["is_error"] != true;
    // The turn limit: said for the user, with what to do next. Its number is in the CLI's message,
    // "Reached maximum number of turns (40)".
    let over_turns = (v["subtype"] == "error_max_turns").then(|| {
        let said = v["errors"].as_array().and_then(|e| e.iter().find_map(Value::as_str)).or(v["result"].as_str()).unwrap_or_default();
        let max = said.rsplit_once('(').and_then(|(_, n)| n.trim_end_matches(')').trim().parse().ok());
        crate::adapter::turns_exceeded(max)
    });
    let final_text = over_turns.or_else(|| v["result"].as_str().map(str::to_owned)).or_else(|| {
        let errors: Vec<&str> = v["errors"].as_array()?.iter().filter_map(Value::as_str).collect();
        (!errors.is_empty()).then(|| errors.join("; "))
    });
    // The tools the permission mode refused (`permission_denials: [{tool_name, tool_use_id,
    // tool_input}]`): said once, before the result, which stays what the CLI made of the run.
    let refused: Vec<&str> =
        v["permission_denials"].as_array().map(|d| d.iter().map(|d| d["tool_name"].as_str().unwrap_or("a tool")).collect()).unwrap_or_default();
    let mut events: Vec<AgentEvent> = crate::adapter::refused_event(&refused).into_iter().collect();
    events.extend([
        AgentEvent::Usage {
            // Everything read, cached or not.
            input_tokens: tokens(&["input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens"]),
            output_tokens: tokens(&["output_tokens"]),
            turns: v["num_turns"].as_u64().and_then(|n| u32::try_from(n).ok()),
            cache_read_tokens: usage["cache_read_input_tokens"].as_u64(),
            cache_write_tokens: usage["cache_creation_input_tokens"].as_u64(),
            context_tokens,
        },
        AgentEvent::Done { ok, final_text },
    ]);
    events
}

#[cfg(test)]
mod tests {
    use craftcrew_proto::PermissionMode;

    use super::*;

    fn opts() -> AgentRunOptions {
        let mut o = AgentRunOptions::new("/Users/ana/CraftCrew/tasks/abc123", "/Users/ana/CraftCrew", "Draw a logo", PermissionMode::Standard);
        o.mcp_config_path = Some("/Users/ana/.craftcrew/prompts/abc123.mcp.json".into());
        o.append_system_prompt_file = Some("/Users/ana/.craftcrew/prompts/abc123.system.md".into());
        o.max_turns = Some(40);
        o
    }

    fn strings(s: &[&str]) -> Vec<String> {
        s.iter().map(|a| (*a).to_owned()).collect()
    }

    #[test]
    fn a_new_session() {
        let spec = ClaudeAdapter.build_command(&opts());
        assert_eq!(spec.bin, PathBuf::from("claude"));
        assert_eq!(spec.stdin.as_deref(), Some("Draw a logo"));
        assert_eq!(
            spec.args,
            strings(&[
                "-p",
                "--output-format",
                "stream-json",
                "--verbose",
                "--mcp-config",
                "/Users/ana/.craftcrew/prompts/abc123.mcp.json",
                "--append-system-prompt-file",
                "/Users/ana/.craftcrew/prompts/abc123.system.md",
                "--add-dir",
                "/Users/ana/CraftCrew/exchange",
                "--max-turns",
                "40",
                "--strict-mcp-config",
                "--setting-sources",
                "project,local",
                "--permission-mode",
                "acceptEdits",
                "--permission-prompts",
                "none",
                "--disallowedTools",
                "Bash",
                "--allowedTools",
                "Read",
                "Glob",
                "Grep",
                "Skill",
                "WebSearch",
                "WebFetch",
                "Edit(//Users/ana/CraftCrew/**)",
                "Write(//Users/ana/CraftCrew/**)",
                "mcp__craftcrew",
            ])
        );
    }

    #[test]
    fn material_is_added_for_reading() {
        let mut o = opts();
        o.read_dirs = vec!["/Users/ana/Pictures/Concert".into()];
        let args = ClaudeAdapter.build_command(&o).args;
        let added: Vec<&str> = args.windows(2).filter(|w| w[0] == "--add-dir").map(|w| w[1].as_str()).collect();
        assert_eq!(added, ["/Users/ana/CraftCrew/exchange", "/Users/ana/Pictures/Concert"]);
        // `--add-dir` makes the folder editable without a question under `acceptEdits`: a deny
        // rule keeps the originals as they are, and the workspace stays the only place to edit.
        let words = |flag: &str| -> Vec<&str> {
            args.iter().skip_while(|a| *a != flag).skip(1).take_while(|a| !a.starts_with("--")).map(String::as_str).collect()
        };
        assert_eq!(words("--disallowedTools"), ["Bash", "Edit(//Users/ana/Pictures/Concert/**)", "Write(//Users/ana/Pictures/Concert/**)"]);
        assert!(
            words("--allowedTools").contains(&"Edit(//Users/ana/CraftCrew/**)") && !words("--allowedTools").iter().any(|a| a.contains("Pictures"))
        );
        assert_eq!(args.last().map(String::as_str), Some("mcp__craftcrew"), "the allow list stays last");
        // The same on a resumed session, and for the secrets; nothing of it in the dangerous mode.
        o.resume_session_id = Some("s1".into());
        o.secret_dirs = vec!["/Users/ana/.craftcrew/tokens".into()];
        o.secret_files = vec!["/Users/ana/.craftcrew/config.toml".into()];
        let resumed = ClaudeAdapter.build_command(&o).args;
        for rule in [
            "Write(//Users/ana/Pictures/Concert/**)",
            "Read(//Users/ana/.craftcrew/tokens/**)",
            "Edit(//Users/ana/.craftcrew/tokens/**)",
            "Read(//Users/ana/.craftcrew/config.toml)",
            "Write(//Users/ana/.craftcrew/config.toml)",
        ] {
            assert!(resumed.contains(&rule.to_owned()), "{rule}: {resumed:?}");
        }
        o.permission = PermissionMode::Dangerous;
        let dangerous = ClaudeAdapter.build_command(&o).args;
        assert_eq!(dangerous.last().map(String::as_str), Some("--dangerously-skip-permissions"));
        assert!(!dangerous.iter().any(|a| a.contains("disallowed") || a.contains('(')), "no rule at all: {dangerous:?}");
        assert!(dangerous.windows(2).any(|w| w[0] == "--add-dir" && w[1] == "/Users/ana/Pictures/Concert"), "the material is still added");
    }

    #[test]
    fn resuming_keeps_the_system_prompt_out() {
        let mut o = opts();
        o.resume_session_id = Some("5f0c2a8e".into());
        o.model = Some("claude-sonnet-5-5".into());
        o.extra_dirs = vec!["/Volumes/Project".into()];
        o.permission = PermissionMode::Dangerous;
        o.isolate_mcp = false;
        o.isolate_skills = false;
        let args = ClaudeAdapter.build_command(&o).args;
        assert_eq!(args.get(4..6), Some(&strings(&["--resume", "5f0c2a8e"])[..]));
        assert!(!args.iter().any(|a| a == "--append-system-prompt-file"), "{args:?}");
        assert!(!args.iter().any(|a| a == "--strict-mcp-config"), "{args:?}");
        assert!(!args.iter().any(|a| a == "--setting-sources"), "{args:?}");
        let pairs: Vec<(&str, &str)> = args.windows(2).filter_map(|w| Some((w.first()?.as_str(), w.get(1)?.as_str()))).collect();
        assert!(pairs.contains(&("--add-dir", "/Users/ana/CraftCrew/exchange")));
        assert!(pairs.contains(&("--add-dir", "/Volumes/Project")));
        assert!(pairs.contains(&("--model", "claude-sonnet-5-5")));
        assert_eq!(args.last().map(String::as_str), Some("--dangerously-skip-permissions"));
    }

    #[test]
    fn no_model_means_the_clis_own() {
        assert!(!ClaudeAdapter.build_command(&opts()).args.iter().any(|a| a == "--model"));
    }

    #[test]
    fn the_hub_is_the_only_server() {
        let dir = tempfile::tempdir().unwrap();
        let path = write_mcp_config(
            &dir.path().join("prompts"),
            "abc123",
            Path::new("/Applications/CraftCrew.app/Contents/MacOS/craftcrew"),
            Duration::from_secs(3900),
        )
        .unwrap();
        assert_eq!(path, dir.path().join("prompts/abc123.mcp.json"));
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(
            v,
            json!({"mcpServers": {"craftcrew": {
                "command": "/Applications/CraftCrew.app/Contents/MacOS/craftcrew", "args": ["mcp", "--task", "abc123"], "timeout": 3_900_000,
            }}})
        );
        use std::os::unix::fs::PermissionsExt as _;
        assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
    }

    #[test]
    fn summaries_are_cut_on_a_character() {
        let long = "ž".repeat(400);
        let s = summarize(&long);
        assert_eq!(s.chars().count(), SUMMARY_CHARS);
        assert!(s.ends_with('…'));
        assert_eq!(summarize("  two\n lines  "), "two lines");
    }

    #[test]
    fn unknown_and_broken_lines_give_nothing() {
        let mut p = ClaudeParser::default();
        assert!(p.parse_line("not json").is_empty());
        assert!(p.parse_line(r#"{"type":"system","subtype":"thinking_tokens"}"#).is_empty());
        assert!(p.parse_line(r#"{"type":"stream_event","event":{}}"#).is_empty());
        assert!(p.parse_line(r#"{"type":"rate_limit_event","rate_limit_info":{"status":"allowed_warning"}}"#).is_empty());
    }
}
