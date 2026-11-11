//! Codex: `codex exec --json`, the prompt on stdin (`-`).
//!
//! ```text
//! codex -c forced_login_method="chatgpt" exec --json --skip-git-repo-check -C <task folder>
//!       --add-dir ~/CraftCrew/exchange [--add-dir …] <mode flags>
//!       -c mcp_servers.craftcrew.command="<craftcrew>" -c mcp_servers.craftcrew.args=["mcp","--task","<id>"]
//!       -c mcp_servers.craftcrew.env_vars=["CRAFTCREW_HOME","CRAFTCREW_WORKSPACE"]
//!       [-m <model>] [-c model_reasoning_effort="<effort>"] [--output-schema <file>] -
//! codex -c forced_login_method="chatgpt" exec resume <thread_id> --json --skip-git-repo-check
//!       <-c sandbox_mode=… | dangerous flag> <the same -c mcp_servers…> [-m <model>]
//!       [-c model_reasoning_effort="<effort>"] [--output-schema <file>] -
//! ```
//!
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
//!   user's table, not put in its place. A user's own server can be turned off with `-c
//!   mcp_servers.<name>.enabled=false` (checked with `mcp list`: `disabled`), or the whole user
//!   config left out with `--ignore-user-config`; neither is done here (see `isolate_mcp`).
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
use std::path::PathBuf;

use craftcrew_proto::{AgentEvent, AgentKind, CraftApp};
use serde_json::Value;

use crate::adapter::{AgentAdapter, AgentRunOptions, CommandSpec, LineParser};
use crate::claude::{EXCHANGE_DIR, SCREENSHOT_TOOL, summarize};
use crate::limits::detect_limit;
use crate::permissions::{PermissionArgsOpts, permission_args};
use crate::spawn::CODEX_FORCE_CHATGPT_ARGS;

/// Codex's live web search, for `exec` and `exec resume` alike (codex-cli 0.163.0).
pub const WEB_SEARCH: &str = "web_search=\"live\"";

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
        args.extend(permission_args(AgentKind::Codex, opts.permission, &PermissionArgsOpts { workspace_dir: &opts.workspace_dir, is_resume }));
        // Live web search (references, templates, stock pictures; files are saved with the hub's
        // `fetch_file`). A setting rather than `--search`, which `exec resume` does not take.
        args.extend(["-c".to_owned(), WEB_SEARCH.to_owned()]);
        if let Some(hub) = &opts.mcp_hub {
            args.extend(["-c".to_owned(), format!("mcp_servers.craftcrew.command={}", toml_string(&hub.craftcrew.display().to_string()))]);
            let list: Vec<String> = hub.args().iter().map(|a| toml_string(a)).collect();
            args.extend(["-c".to_owned(), format!("mcp_servers.craftcrew.args=[{}]", list.join(","))]);
            let vars: Vec<String> = HUB_ENV_VARS.iter().map(|v| toml_string(v)).collect();
            args.extend(["-c".to_owned(), format!("mcp_servers.craftcrew.env_vars=[{}]", vars.join(","))]);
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

/// A TOML basic string: a JSON string is one (`"`, `\\`, `\n`, `\uXXXX` escapes).
fn toml_string(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_else(|_| format!("\"{}\"", s.replace(['"', '\\'], "")))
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
                "-m",
                "gpt-5.5-codex",
                "-",
            ])
        );
        assert_eq!(spec.stdin.as_deref(), Some("Draw a logo"), "the session keeps the instructions");
        o.permission = PermissionMode::Dangerous;
        assert!(CodexAdapter.build_command(&o).args.contains(&"--dangerously-bypass-approvals-and-sandbox".to_owned()));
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
