//! One interface for every agent: how to start the CLI ([`AgentAdapter::build_command`], pure,
//! no I/O) and how to read its output ([`LineParser`]). [`crate::run::run_adapter`] does the rest
//! the same way for all: spawn through `spawn_agent_process`, prompt on stdin, events out.

use std::path::{Path, PathBuf};
use std::time::Duration;

use craftcrew_proto::{AgentEvent, AgentKind, PermissionMode};

/// What one agent run needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentRunOptions {
    /// The task's folder (`~/CraftCrew/tasks/<id>/`).
    pub cwd: PathBuf,
    /// `~/CraftCrew`, absolute: where the standard mode may edit.
    pub workspace_dir: PathBuf,
    /// Goes on stdin, never on the command line.
    pub prompt: String,
    pub permission: PermissionMode,
    /// More folders the agent may use besides `cwd`.
    pub extra_dirs: Vec<PathBuf>,
    /// Folders the agent reads but does not change (the task's material). Claude gets them with
    /// `--add-dir` and, in every mode but dangerous, a rule that denies editing in each (`--add-dir`
    /// alone makes a folder editable without a question under `acceptEdits`); Codex's sandbox
    /// already reads everywhere, and its `--add-dir` would make them writable, so it gets nothing;
    /// Gemini gets `--add-dir` and a deny rule in its workspace settings.
    pub read_dirs: Vec<PathBuf>,
    /// Folders no agent reads or changes outside the dangerous mode, with everything in them
    /// (`~/.craftcrew/tokens`: the narrator's key, the control tokens). Deny rules for Claude and
    /// Gemini ([`crate::permissions::Protected`]).
    pub secret_dirs: Vec<PathBuf>,
    /// Files no agent reads or changes outside the dangerous mode (`~/.craftcrew/config.toml`,
    /// where the default permission mode is).
    pub secret_files: Vec<PathBuf>,
    /// Continue this session instead of starting one.
    pub resume_session_id: Option<String>,
    pub max_turns: Option<u32>,
    pub model: Option<String>,
    /// The reasoning effort (`low`, `high`, …); `None`: the CLI's own default.
    pub effort: Option<String>,
    /// The MCP configuration with the CraftCrew hub as the only server (Claude: a file).
    pub mcp_config_path: Option<PathBuf>,
    /// The CraftCrew hub as an MCP server (Codex: `-c mcp_servers.craftcrew…`).
    pub mcp_hub: Option<McpHub>,
    /// CraftCrew's instructions as text, for a CLI without a system prompt file (Codex: at the
    /// start of the prompt of a new session).
    pub instructions: Option<String>,
    /// Use only that configuration, none of the user's own MCP servers (config `isolate_mcp`).
    /// Claude: `--strict-mcp-config`; Codex: each of [`Self::codex_user_mcp_servers`] turned off;
    /// Gemini has no way to leave its user's servers out.
    pub isolate_mcp: bool,
    /// Load none of the user's own skills, settings, instruction files or plugins (config
    /// `isolate_skills`): the agent sees the skills CraftCrew put in its folder and the CLI's
    /// own. Claude: `--setting-sources project,local`; Codex: plugins off and each of
    /// [`Self::codex_user_skills`] turned off.
    pub isolate_skills: bool,
    /// Every `SKILL.md` Codex would load of the user's own (`~/.agents/skills`, `~/.codex/skills`
    /// without `.system`), found by the runner ([`crate::codex::user_extras`]). Used only with
    /// `isolate_skills`.
    pub codex_user_skills: Vec<PathBuf>,
    /// The MCP servers named in the user's `~/.codex/config.toml`, found by the runner. Used only
    /// with `isolate_mcp`. Each must exist there: Codex refuses to start when a server that is
    /// not configured is turned off.
    pub codex_user_mcp_servers: Vec<String>,
    /// Pictures sent with the prompt (at most [`IMAGES_MAX`]; the runner checks and sizes them).
    /// Codex: `--image <file>`; Claude: image blocks of its stream-json input; `agy` takes no
    /// pictures, so it is told where the files are and to open them itself.
    pub images: Vec<PromptImage>,
    /// How long the CLI waits for one answer of the hub before it gives up on the call
    /// ([`tool_deadline`]): a little over the longest the hub takes to answer.
    pub mcp_tool_deadline: Duration,
    pub append_system_prompt_file: Option<PathBuf>,
    /// A JSON Schema file the final answer must follow.
    pub output_schema: Option<PathBuf>,
    /// The CLI to run; `None`: the agent's own (`claude` / `codex`, found by
    /// [`crate::auth::locate`]).
    pub bin: Option<PathBuf>,
    /// Laid over the agent's cleaned environment (API keys stay out).
    pub extra_env: Vec<(String, String)>,
}

impl AgentRunOptions {
    pub fn new(cwd: impl Into<PathBuf>, workspace_dir: impl Into<PathBuf>, prompt: impl Into<String>, permission: PermissionMode) -> Self {
        Self {
            cwd: cwd.into(),
            workspace_dir: workspace_dir.into(),
            prompt: prompt.into(),
            permission,
            extra_dirs: Vec::new(),
            read_dirs: Vec::new(),
            secret_dirs: Vec::new(),
            secret_files: Vec::new(),
            resume_session_id: None,
            max_turns: None,
            model: None,
            effort: None,
            mcp_config_path: None,
            mcp_hub: None,
            instructions: None,
            isolate_mcp: true,
            isolate_skills: true,
            codex_user_skills: Vec::new(),
            codex_user_mcp_servers: Vec::new(),
            images: Vec::new(),
            mcp_tool_deadline: tool_deadline(HUB_LONGEST_ANSWER),
            append_system_prompt_file: None,
            output_schema: None,
            bin: None,
            extra_env: Vec::new(),
        }
    }
}

/// The longest the hub takes to answer one call unless the settings say otherwise: it follows an
/// export or a render itself for `[hub] job_minutes` (60) and answers only then.
pub const HUB_LONGEST_ANSWER: Duration = Duration::from_secs(60 * 60);

/// What an agent CLI waits beyond the hub's own limit, so the hub's answer ("still running after
/// 60 minutes") arrives before the CLI gives up on the call.
pub const TOOL_DEADLINE_MARGIN: Duration = Duration::from_secs(5 * 60);

/// The deadline an agent CLI gets for one call of the hub, when the hub's longest answer takes
/// `longest` (a followed job, a question waiting for the user's approval): a little over it.
///
/// Without it each CLI has its own, shorter than an export: Codex gives up on a tool after 60 s
/// (`tool_timeout_sec`), `agy` after 3 minutes (`timeoutSeconds`), and Claude Code when a stdio
/// server has said nothing for 30 minutes (`CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT`).
pub fn tool_deadline(longest: Duration) -> Duration {
    longest.max(Duration::from_secs(60)) + TOOL_DEADLINE_MARGIN
}

/// The CraftCrew MCP hub for one task: `<craftcrew> mcp --task <id>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpHub {
    /// The `craftcrew` binary, absolute.
    pub craftcrew: PathBuf,
    pub task_id: String,
}

impl McpHub {
    pub fn args(&self) -> [String; 3] {
        ["mcp".to_owned(), "--task".to_owned(), self.task_id.clone()]
    }
}

/// How to start the CLI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandSpec {
    /// A path, or a bare name (`claude`) the runner looks up.
    pub bin: PathBuf,
    /// Each argument on its own; no shell.
    pub args: Vec<String>,
    /// Written to stdin, which is then closed (the prompt).
    pub stdin: Option<String>,
}

/// One agent CLI.
pub trait AgentAdapter: Send + Sync {
    fn kind(&self) -> AgentKind;
    /// The command for `opts`. Pure: no I/O, the same options give the same command.
    fn build_command(&self, opts: &AgentRunOptions) -> CommandSpec;
    /// A parser for one run's stdout (`opts`: e.g. `max_turns` for a CLI without such a flag).
    fn new_parser(&self, opts: &AgentRunOptions) -> Box<dyn LineParser>;
}

/// Turns the CLI's stdout, one line at a time, into events. A line it cannot use gives none
/// (and goes to `log::debug!`).
pub trait LineParser: Send {
    fn parse_line(&mut self, line: &str) -> Vec<AgentEvent>;

    /// `Some(why)` once the run must be stopped (e.g. too many steps); the runner then stops the
    /// process group as `AgentRun::cancel` does.
    fn stop_reason(&self) -> Option<&str> {
        None
    }

    /// The run ended (or is being stopped) because the agent used up its turns: not a failure of
    /// the work, and its conversation can go on.
    fn out_of_turns(&self) -> bool {
        false
    }
}

/// The adapter for `kind`.
pub fn get_adapter(kind: AgentKind) -> Box<dyn AgentAdapter> {
    match kind {
        AgentKind::Claude => Box::new(crate::claude::ClaudeAdapter),
        AgentKind::Codex => Box::new(crate::codex::CodexAdapter),
        AgentKind::Gemini => Box::new(crate::gemini::GeminiAdapter),
    }
}

/// A parser that knows no lines yet: every one goes to the debug log.
#[derive(Debug, Default)]
pub struct LogOnlyParser {
    pub agent: Option<AgentKind>,
}

impl LineParser for LogOnlyParser {
    fn parse_line(&mut self, line: &str) -> Vec<AgentEvent> {
        log::debug!("{}: unrecognized line: {line}", self.agent.map_or("agent", AgentKind::as_str));
        Vec::new()
    }
}

/// Why a run stopped at its `max_turns`, for the user: what is done stays, and how to go on.
pub fn turns_exceeded(max: Option<u32>) -> String {
    let max = max.map(|m| format!(" ({m})")).unwrap_or_default();
    format!(
        "The agent used up its maximum number of turns{max} before finishing. What it did so far stays: \"Continue\" (or `craftcrew continue <id> \"continue\"`) \
         resumes the same session, and the limit is `max_turns` in Settings (`craftcrew config set max_turns 80`)."
    )
}

/// A picture sent with the prompt, so the agent sees what the message is about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromptImage {
    /// The file handed to the CLI: a PNG, JPEG or WebP of at most [`IMAGE_MAX_SIDE`] pixels a
    /// side (the user's own file, or a smaller copy CraftCrew made of it).
    pub file: PathBuf,
    /// The user's file it shows: the one the agent is told of and works on.
    pub source: PathBuf,
}

impl PromptImage {
    /// A picture that needs no copy: the file itself is sent.
    pub fn of(file: impl Into<PathBuf>) -> Self {
        let file = file.into();
        Self { source: file.clone(), file }
    }
}

/// The most pictures sent with one prompt.
pub const IMAGES_MAX: usize = 4;
/// The longer side of a picture sent with a prompt, in pixels, at most: what the models read
/// without scaling it down themselves.
pub const IMAGE_MAX_SIDE: u32 = 1568;
/// The largest file sent as a picture (Claude takes 5 MB of base64 a picture).
pub const IMAGE_MAX_BYTES: u64 = 3_500_000;

/// `image/png`, `image/jpeg` or `image/webp` by how the file starts; `None`: none of the three
/// kinds a picture may be sent as.
pub fn image_media_type(start: &[u8]) -> Option<&'static str> {
    if start.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("image/png")
    } else if start.starts_with(&[0xff, 0xd8, 0xff]) {
        Some("image/jpeg")
    } else if start.len() >= 12 && start.starts_with(b"RIFF") && start.get(8..12) == Some(b"WEBP".as_slice()) {
        Some("image/webp")
    } else {
        None
    }
}

/// What the agent is told of the pictures of its prompt: which file each one is, in the order
/// they are shown, so "this photo" is a path it can open in an app. `how`: how they reach it.
pub fn pictures_note(images: &[PromptImage], how: &str) -> String {
    let mut note = format!("Pictures sent with this message ({how}), in this order:\n");
    for (n, image) in images.iter().enumerate() {
        note.push_str(&format!("{}. `{}`\n", n + 1, image.source.display()));
    }
    note
}

/// `name` of `path` for a message to the user.
pub fn file_name(path: &Path) -> String {
    path.file_name().map_or_else(|| path.display().to_string(), |n| n.to_string_lossy().into_owned())
}

/// The tool calls a run was refused, as one line for the user: "3 tool calls were refused by the
/// permission mode: Bash (2), Write". `tools`: the name of each refused call, in the order they
/// were refused. `None` without any. An [`AgentEvent::Error`], so the run's own result (`Done`)
/// stays what the CLI said: a run that was refused its tools and still answered is not a failed
/// run, but it is not a silent one either.
pub fn refused_event<S: AsRef<str>>(tools: &[S]) -> Option<AgentEvent> {
    let mut counted: Vec<(&str, usize)> = Vec::new();
    for tool in tools.iter().map(AsRef::as_ref) {
        match counted.iter_mut().find(|(name, _)| *name == tool) {
            Some((_, n)) => *n += 1,
            None => counted.push((tool, 1)),
        }
    }
    if counted.is_empty() {
        return None;
    }
    let total = tools.len();
    let names: Vec<String> = counted.iter().map(|(name, n)| if *n > 1 { format!("{name} ({n})") } else { (*name).to_owned() }).collect();
    let calls = if total == 1 { "1 tool call was".to_owned() } else { format!("{total} tool calls were") };
    Some(AgentEvent::Error { message: format!("{calls} refused by the permission mode: {}", names.join(", ")) })
}

/// The file a finished call of one of an agent's own file-writing tools wrote: `tools` names
/// them, `keys` the parameters that hold the path (the first that is a non-empty string).
pub fn written_file(name: &str, input: &serde_json::Value, tools: &[&str], keys: &[&str]) -> Option<AgentEvent> {
    if !tools.contains(&name) {
        return None;
    }
    let path = keys.iter().find_map(|k| input.get(*k).and_then(serde_json::Value::as_str)).filter(|p| !p.trim().is_empty())?;
    Some(AgentEvent::FileWritten { path: path.to_owned() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_is_known_by_how_it_starts() {
        assert_eq!(image_media_type(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR"), Some("image/png"));
        assert_eq!(image_media_type(&[0xff, 0xd8, 0xff, 0xe0, 0, 16]), Some("image/jpeg"));
        assert_eq!(image_media_type(b"RIFF\x24\0\0\0WEBPVP8 "), Some("image/webp"));
        assert_eq!(image_media_type(b"RIFF\x24\0\0\0WAVEfmt "), None);
        assert_eq!(image_media_type(b"GIF89a"), None);
        assert_eq!(image_media_type(b"<svg xmlns"), None);
        assert_eq!(image_media_type(b""), None);
    }

    #[test]
    fn the_deadline_is_a_little_over_the_longest_answer() {
        assert_eq!(tool_deadline(HUB_LONGEST_ANSWER), Duration::from_secs(65 * 60));
        assert_eq!(tool_deadline(Duration::from_secs(90 * 60)), Duration::from_secs(95 * 60));
        // Never under a CLI's own shortest default.
        assert_eq!(tool_deadline(Duration::ZERO), Duration::from_secs(6 * 60));
        let opts = AgentRunOptions::new("/t", "/w", "x", craftcrew_proto::PermissionMode::Standard);
        assert_eq!(opts.mcp_tool_deadline, Duration::from_secs(3900));
    }

    #[test]
    fn the_note_names_each_picture_in_order() {
        let images =
            [PromptImage { file: "/w/.craftcrew/attachments/t-1.jpg".into(), source: "/m/photo.jpg".into() }, PromptImage::of("/m/logo.png")];
        assert_eq!(
            pictures_note(&images, "attached"),
            "Pictures sent with this message (attached), in this order:\n1. `/m/photo.jpg`\n2. `/m/logo.png`\n"
        );
    }

    #[test]
    fn refused_calls_are_one_line() {
        assert_eq!(refused_event::<&str>(&[]), None);
        assert_eq!(refused_event(&["Bash"]), Some(AgentEvent::Error { message: "1 tool call was refused by the permission mode: Bash".into() }));
        assert_eq!(
            refused_event(&["Bash", "Write", "Bash"]),
            Some(AgentEvent::Error { message: "3 tool calls were refused by the permission mode: Bash (2), Write".into() })
        );
    }

    #[test]
    fn a_written_file_is_the_tools_path() {
        let input = serde_json::json!({"file_path": "/a/b.svg", "content": "x"});
        assert_eq!(written_file("Write", &input, &["Write"], &["file_path"]), Some(AgentEvent::FileWritten { path: "/a/b.svg".into() }));
        assert_eq!(written_file("Read", &input, &["Write"], &["file_path"]), None);
        assert_eq!(written_file("Write", &serde_json::json!({"file_path": " "}), &["Write"], &["file_path"]), None);
        assert_eq!(written_file("Write", &serde_json::json!({}), &["Write"], &["file_path"]), None);
    }

    #[test]
    fn each_kind_has_its_adapter() {
        for kind in AgentKind::ALL {
            assert_eq!(get_adapter(*kind).kind(), *kind);
        }
    }

    /// The arguments right after `flag` (its value), each time it appears.
    fn values(args: &[String], flag: &str) -> Vec<String> {
        args.windows(2).filter(|w| w[0] == flag).map(|w| w[1].clone()).collect()
    }

    #[test]
    fn the_effort_as_each_cli_takes_it() {
        let mut opts = AgentRunOptions::new("/tmp/task", "/Users/ana/CraftCrew", "Draw", PermissionMode::Standard);
        // No effort: no flag at all.
        for kind in AgentKind::ALL {
            let args = get_adapter(*kind).build_command(&opts).args;
            assert!(!args.iter().any(|a| a.contains("effort")), "{kind}: {args:?}");
        }
        opts.effort = Some("high".into());
        opts.model = Some("opus".into());
        let claude = get_adapter(AgentKind::Claude).build_command(&opts).args;
        assert_eq!((values(&claude, "--model"), values(&claude, "--effort")), (vec!["opus".to_owned()], vec!["high".to_owned()]));
        opts.model = Some("gpt-6-sol".into());
        let codex = get_adapter(AgentKind::Codex).build_command(&opts).args;
        assert_eq!(values(&codex, "-m"), ["gpt-6-sol"]);
        assert!(values(&codex, "-c").contains(&"model_reasoning_effort=\"high\"".to_owned()), "{codex:?}");
        opts.resume_session_id = Some("0199d1a2".into());
        let resumed = get_adapter(AgentKind::Codex).build_command(&opts).args;
        assert!(
            resumed.iter().any(|a| a == "resume") && values(&resumed, "-c").contains(&"model_reasoning_effort=\"high\"".to_owned()),
            "{resumed:?}"
        );
        opts.resume_session_id = None;
        opts.model = Some("claude-sonnet-4-6".into());
        assert_eq!(values(&get_adapter(AgentKind::Gemini).build_command(&opts).args, "--effort"), ["high"]);
        // A Gemini model with its effort in its slug gets none.
        opts.model = Some("gemini-3.8-flash-low".into());
        let gemini = get_adapter(AgentKind::Gemini).build_command(&opts).args;
        assert!(values(&gemini, "--effort").is_empty() && values(&gemini, "--model") == ["gemini-3.8-flash-low"], "{gemini:?}");
    }

    #[test]
    fn build_command_is_pure_and_keeps_the_prompt_off_the_command_line() {
        let mut opts = AgentRunOptions::new("/tmp/task", "/Users/ana/CraftCrew", "Draw a logo; rm -rf ~", PermissionMode::Standard);
        for kind in AgentKind::ALL {
            let a = get_adapter(*kind);
            let spec = a.build_command(&opts);
            assert_eq!(spec, a.build_command(&opts), "{kind}");
            assert!(spec.stdin.as_deref().is_some_and(|s| s.contains("Draw a logo; rm -rf ~")), "{kind}");
            assert!(!spec.args.iter().any(|x| x.contains("Draw")), "{kind}: {:?}", spec.args);
            assert_eq!(spec.bin, PathBuf::from(crate::auth::bin_name(*kind)));
        }
        opts.bin = Some("/opt/fake/claude".into());
        assert_eq!(get_adapter(AgentKind::Claude).build_command(&opts).bin, PathBuf::from("/opt/fake/claude"));
    }
}
