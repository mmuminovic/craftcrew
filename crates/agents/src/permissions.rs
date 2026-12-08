//! A permission mode as the agent CLI's own flags (docs/ARCHITECTURE.md › permission modes).
//!
//! | Mode | Claude Code | Codex (`exec`) | Codex (`exec resume`) | Gemini (`agy`) |
//! |---|---|---|---|---|
//! | `read` | `--permission-mode plan [--disallowedTools <deny>] --allowedTools Skill WebSearch WebFetch` | `--sandbox read-only` | `-c sandbox_mode="read-only"` | `--mode plan --sandbox` |
//! | `standard` | `--permission-mode acceptEdits --permission-prompts none --disallowedTools Bash [<deny>] --allowedTools Read Glob Grep Skill WebSearch WebFetch Edit(//<ws>/**) Write(//<ws>/**) mcp__craftcrew` | `--sandbox workspace-write` | `-c sandbox_mode="workspace-write"` | `--mode accept-edits --sandbox` |
//! | `auto` | `--permission-mode auto [--disallowedTools <deny>] --allowedTools Skill WebSearch WebFetch` | `--approve-for-me` (workspace-write sandbox; refuses `--sandbox` beside it) | `-c sandbox_mode="workspace-write" -c approvals_reviewer="auto_review"` | `--mode auto` |
//! | `dangerous` | `--dangerously-skip-permissions` | `--dangerously-bypass-approvals-and-sandbox` | `--dangerously-bypass-approvals-and-sandbox` | `--dangerously-skip-permissions` |
//!
//! `<deny>` is what the run is kept away from ([`Protected`]), as Claude's rules, where a deny
//! wins over every allow and over the mode:
//!
//! - the task's material (`read_dirs`): `Edit(//<dir>/**) Write(//<dir>/**)`. Claude gets those
//!   folders with `--add-dir`, and "auto-approval applies only to paths inside your working
//!   directory or `additionalDirectories`" (its permission docs), so without the rule
//!   `acceptEdits` would change the user's originals without a question. A material folder the
//!   agent works inside (its own folder or the exchange folder is in it) gets no rule
//!   ([`write_denied`]): it would stop the task itself.
//! - CraftCrew's secrets: `Read`, `Edit` and `Write` for `//<home>/.craftcrew/tokens/**` (the
//!   narrator's key, the control tokens) and for `//<home>/.craftcrew/config.toml` (where the
//!   default permission mode is). Claude applies `Read` rules to `Grep` and `Glob` too.
//!
//! The dangerous mode gets none of them, for any agent: it is the user's "no limits". Gemini gets
//! the same as rules in its workspace settings ([`crate::gemini::workspace_settings_for`]). Codex
//! has no such rules: its sandbox writes only in its working folder and `--add-dir`s (the material
//! is never one), and reads everywhere, the tokens included.
//!
//! `agy` (flags checked with `agy --help` of agy 1.4.3, which offers `--mode accept-edits|auto|plan`;
//! no task has run on the real CLI yet): `--mode plan` investigates with read-only tools,
//! `accept-edits` writes files without asking, `auto` is its own automatic mode, `--sandbox` keeps
//! its commands in the OS sandbox and `--dangerously-skip-permissions` approves every tool. A
//! headless `agy` denies a tool that would ask
//! (`run_command` asks by default), so the `craftcrew` MCP server is allowed by the task's settings
//! ([`crate::gemini::workspace_settings`]), never by a flag.
//!
//! Agents in CraftCrew drive the apps through MCP tools rather than code, so the standard mode
//! gives Claude no shell: only reading, editing inside `~/CraftCrew` and the `craftcrew` MCP server.
//! Leaving `Bash` out of `--allowedTools` is not enough: Claude Code runs a read-only command
//! (`ls`, `file`, …) without asking in any mode (seen in `cargo xtask smoke`), so it is denied
//! outright with `--disallowedTools Bash`.
//!
//! `Skill` lets Claude use the skills CraftCrew puts in the task's folder (`.claude/skills`,
//! `craftcrew_core::skills`) without a question nobody could answer; a skill only adds
//! instructions, so it is allowed in every mode.
//!
//! Every argument stands alone (one tool rule per argument). `--allowedTools` takes all the
//! words that follow it, so the prompt goes on stdin, never after these arguments. Codex's go
//! right after `exec` / `exec resume`. `codex exec resume` has no `--sandbox` or
//! `--approve-for-me`, so the same choices go as `-c` settings; `approvals_reviewer =
//! "auto_review"` is what `--approve-for-me` sets (codex-cli 0.162.1 calls the flag AUTO_REVIEW
//! and accepts `user`, `auto_review`, `guardian_subagent` for the key).
//!
//! Checked against the installed Claude Code 2.1.296 and codex-cli 0.162.1 (`--help`, see
//! `tests/permissions.rs`). If a plan does not offer `--permission-mode auto`, Claude says so and
//! the adapter passes that error on.

use std::path::{Path, PathBuf};

use craftcrew_proto::{AgentKind, PermissionMode};

use crate::adapter::AgentRunOptions;

/// Claude's tool that loads a skill (`.claude/skills/<name>/SKILL.md`).
pub const CLAUDE_SKILL_TOOL: &str = "Skill";

/// Claude's tools that search the web and read a page: an agent looks for a reference, a template
/// or a stock picture (saved with the hub's `fetch_file`, never by Claude itself). Read only, so
/// allowed in every mode.
pub const CLAUDE_WEB_TOOLS: &[&str] = &["WebSearch", "WebFetch"];

/// The tools Claude may use in the standard mode besides editing in the workspace.
pub const CLAUDE_STANDARD_TOOLS: &[&str] = &["Read", "Glob", "Grep", CLAUDE_SKILL_TOOL, "WebSearch", "WebFetch"];

/// The CraftCrew MCP server's tools, as Claude names them.
pub const CRAFTCREW_MCP_TOOLS: &str = "mcp__craftcrew";

/// What an agent is kept away from in every mode but dangerous.
#[derive(Debug, Clone, Copy, Default)]
pub struct Protected<'a> {
    /// The task's material: read, never written.
    pub read_only: &'a [PathBuf],
    /// Neither read nor written, with everything in them: `~/.craftcrew/tokens`.
    pub secret_dirs: &'a [PathBuf],
    /// Neither read nor written: `~/.craftcrew/config.toml`.
    pub secret_files: &'a [PathBuf],
}

impl<'a> Protected<'a> {
    /// What `opts` names.
    pub fn of(opts: &'a AgentRunOptions) -> Self {
        Self { read_only: &opts.read_dirs, secret_dirs: &opts.secret_dirs, secret_files: &opts.secret_files }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PermissionArgsOpts<'a> {
    /// `~/CraftCrew`, absolute: the only place the standard mode may edit.
    pub workspace_dir: &'a Path,
    /// Continuing a session (`codex exec resume`) rather than starting one.
    pub is_resume: bool,
    /// The folder the agent works in (the task's or session's); `None`: not known.
    pub cwd: Option<&'a Path>,
    /// What gets a deny rule outside the dangerous mode (Claude; Gemini's are in its settings).
    pub protected: Protected<'a>,
}

impl<'a> PermissionArgsOpts<'a> {
    /// Nothing protected: only the mode's own flags.
    pub fn new(workspace_dir: &'a Path, is_resume: bool) -> Self {
        Self { workspace_dir, is_resume, cwd: None, protected: Protected::default() }
    }

    /// For the run `opts` describes.
    pub fn of(opts: &'a AgentRunOptions, is_resume: bool) -> Self {
        Self { workspace_dir: &opts.workspace_dir, is_resume, cwd: Some(&opts.cwd), protected: Protected::of(opts) }
    }
}

/// The material folders that get a "never write here" rule: all of `read_only` but those one of
/// the `working` folders (the agent's own, the exchange folder) is in, or is. A rule for such a
/// folder would deny the task's own files, and a deny cannot be narrowed by an allow.
pub fn write_denied<'a>(read_only: &'a [PathBuf], working: &[&Path]) -> Vec<&'a Path> {
    let mut denied = Vec::new();
    for dir in read_only {
        if working.iter().any(|w| w.starts_with(dir)) {
            log::warn!("the material folder {} holds the folder the agent works in, so it cannot be kept read-only", dir.display());
        } else {
            denied.push(dir.as_path());
        }
    }
    denied
}

/// The arguments that put `agent` in `mode`.
pub fn permission_args(agent: AgentKind, mode: PermissionMode, opts: &PermissionArgsOpts<'_>) -> Vec<String> {
    match agent {
        AgentKind::Claude => claude_args(mode, opts),
        AgentKind::Codex if mode == PermissionMode::Dangerous => vec!["--dangerously-bypass-approvals-and-sandbox".into()],
        AgentKind::Codex if opts.is_resume => {
            let mut args = vec!["-c".into(), format!("sandbox_mode=\"{}\"", codex_sandbox(mode))];
            if mode == PermissionMode::Auto {
                args.extend(["-c".into(), "approvals_reviewer=\"auto_review\"".into()]);
            }
            args
        }
        // `--approve-for-me` brings the workspace-write sandbox itself and refuses `--sandbox`
        // beside it ("cannot be used with", codex-cli 0.162.1).
        AgentKind::Codex if mode == PermissionMode::Auto => vec!["--approve-for-me".into()],
        AgentKind::Codex => vec!["--sandbox".into(), codex_sandbox(mode).into()],
        AgentKind::Gemini => gemini_args(mode),
    }
}

/// Codex's sandbox for every mode but `dangerous` (which has none).
fn codex_sandbox(mode: PermissionMode) -> &'static str {
    match mode {
        PermissionMode::Read => "read-only",
        PermissionMode::Standard | PermissionMode::Auto | PermissionMode::Dangerous => "workspace-write",
    }
}

/// `agy`'s flags; the same for a continued conversation.
fn gemini_args(mode: PermissionMode) -> Vec<String> {
    let flags: &[&str] = match mode {
        PermissionMode::Read => &["--mode", "plan", "--sandbox"],
        PermissionMode::Standard => &["--mode", "accept-edits", "--sandbox"],
        PermissionMode::Auto => &["--mode", "auto"],
        PermissionMode::Dangerous => &["--dangerously-skip-permissions"],
    };
    flags.iter().map(|a| (*a).to_owned()).collect()
}

fn claude_args(mode: PermissionMode, opts: &PermissionArgsOpts<'_>) -> Vec<String> {
    let strs = |s: &[&str]| s.iter().map(|a| (*a).to_owned()).collect::<Vec<_>>();
    // `--disallowedTools` with `first` and the deny rules, or nothing when there is neither.
    let disallowed = |first: &[&str]| {
        let rules = [strs(first), claude_deny_rules(opts)].concat();
        if rules.is_empty() { rules } else { [strs(&["--disallowedTools"]), rules].concat() }
    };
    match mode {
        PermissionMode::Read => {
            [strs(&["--permission-mode", "plan"]), disallowed(&[]), strs(&["--allowedTools", CLAUDE_SKILL_TOOL]), strs(CLAUDE_WEB_TOOLS)].concat()
        }
        PermissionMode::Auto => {
            [strs(&["--permission-mode", "auto"]), disallowed(&[]), strs(&["--allowedTools", CLAUDE_SKILL_TOOL]), strs(CLAUDE_WEB_TOOLS)].concat()
        }
        // No limits, so no deny rule either.
        PermissionMode::Dangerous => strs(&["--dangerously-skip-permissions"]),
        PermissionMode::Standard => {
            let mut args = strs(&["--permission-mode", "acceptEdits", "--permission-prompts", "none"]);
            args.extend(disallowed(&["Bash"]));
            args.push("--allowedTools".to_owned());
            args.extend(strs(CLAUDE_STANDARD_TOOLS));
            args.extend(workspace_rules(opts.workspace_dir));
            args.push(CRAFTCREW_MCP_TOOLS.to_owned());
            args
        }
    }
}

/// Claude's tools that change a file, and with `Read` all that a secret is kept from. Claude
/// applies an `Edit` rule to every built-in tool that edits files and a `Read` rule to `Grep` and
/// `Glob` as well.
const CLAUDE_WRITE_TOOLS: &[&str] = &["Edit", "Write"];
const CLAUDE_FILE_TOOLS: &[&str] = &["Read", "Edit", "Write"];

/// The deny rules for what `opts` protects (see the module): the material may not be edited, the
/// secrets neither read nor edited.
fn claude_deny_rules(opts: &PermissionArgsOpts<'_>) -> Vec<String> {
    let exchange = opts.workspace_dir.join(crate::claude::EXCHANGE_DIR);
    let working: Vec<&Path> = opts.cwd.into_iter().chain([exchange.as_path()]).collect();
    let mut rules = Vec::new();
    for dir in write_denied(opts.protected.read_only, &working) {
        rules.extend(claude_rules(CLAUDE_WRITE_TOOLS, dir, true));
    }
    for dir in opts.protected.secret_dirs {
        rules.extend(claude_rules(CLAUDE_FILE_TOOLS, dir, true));
    }
    for file in opts.protected.secret_files {
        rules.extend(claude_rules(CLAUDE_FILE_TOOLS, file, false));
    }
    rules
}

/// `<Tool>(//<path>/**)` for each of `tools` (`tree`: everything under the folder `path`), or
/// `<Tool>(//<path>)` for one file: `//` starts an absolute path in a Claude rule. A path that is
/// not absolute gives no rule rather than one Claude would read relative to the task's folder.
fn claude_rules(tools: &[&str], path: &Path, tree: bool) -> Vec<String> {
    if !path.is_absolute() {
        log::warn!("{} is not an absolute path: no permission rule is made for it", path.display());
        return Vec::new();
    }
    let path = path.display().to_string();
    let path = path.trim_end_matches('/');
    let under = if tree { "/**" } else { "" };
    tools.iter().map(|tool| format!("{tool}(/{path}{under})")).collect()
}

/// `Edit(//<workspace>/**)` and `Write(//<workspace>/**)`. A workspace that is not absolute gets
/// no rule at all (nothing may be edited).
fn workspace_rules(workspace: &Path) -> Vec<String> {
    if !workspace.is_absolute() {
        log::warn!("the workspace {} is not an absolute path; an agent in standard mode may not change anything", workspace.display());
    }
    claude_rules(CLAUDE_WRITE_TOOLS, workspace, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    const WS: &str = "/Users/ana/CraftCrew";

    fn args(agent: AgentKind, mode: PermissionMode, is_resume: bool) -> Vec<String> {
        permission_args(agent, mode, &PermissionArgsOpts::new(Path::new(WS), is_resume))
    }

    /// Every mode × agent × (new session, resume).
    #[test]
    fn the_whole_table() {
        use AgentKind::{Claude, Codex, Gemini};
        use PermissionMode::{Auto, Dangerous, Read, Standard};
        let standard_claude: &[&str] = &[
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
        ];
        let table: &[(AgentKind, PermissionMode, bool, &[&str])] = &[
            (Claude, Read, false, &["--permission-mode", "plan", "--allowedTools", "Skill", "WebSearch", "WebFetch"]),
            (Claude, Read, true, &["--permission-mode", "plan", "--allowedTools", "Skill", "WebSearch", "WebFetch"]),
            (Claude, Standard, false, standard_claude),
            (Claude, Standard, true, standard_claude),
            (Claude, Auto, false, &["--permission-mode", "auto", "--allowedTools", "Skill", "WebSearch", "WebFetch"]),
            (Claude, Auto, true, &["--permission-mode", "auto", "--allowedTools", "Skill", "WebSearch", "WebFetch"]),
            (Claude, Dangerous, false, &["--dangerously-skip-permissions"]),
            (Claude, Dangerous, true, &["--dangerously-skip-permissions"]),
            (Codex, Read, false, &["--sandbox", "read-only"]),
            (Codex, Read, true, &["-c", "sandbox_mode=\"read-only\""]),
            (Codex, Standard, false, &["--sandbox", "workspace-write"]),
            (Codex, Standard, true, &["-c", "sandbox_mode=\"workspace-write\""]),
            (Codex, Auto, false, &["--approve-for-me"]),
            (Codex, Auto, true, &["-c", "sandbox_mode=\"workspace-write\"", "-c", "approvals_reviewer=\"auto_review\""]),
            (Codex, Dangerous, false, &["--dangerously-bypass-approvals-and-sandbox"]),
            (Codex, Dangerous, true, &["--dangerously-bypass-approvals-and-sandbox"]),
            (Gemini, Read, false, &["--mode", "plan", "--sandbox"]),
            (Gemini, Read, true, &["--mode", "plan", "--sandbox"]),
            (Gemini, Standard, false, &["--mode", "accept-edits", "--sandbox"]),
            (Gemini, Standard, true, &["--mode", "accept-edits", "--sandbox"]),
            (Gemini, Auto, false, &["--mode", "auto"]),
            (Gemini, Auto, true, &["--mode", "auto"]),
            (Gemini, Dangerous, false, &["--dangerously-skip-permissions"]),
            (Gemini, Dangerous, true, &["--dangerously-skip-permissions"]),
        ];
        assert_eq!(table.len(), PermissionMode::ALL.len() * AgentKind::ALL.len() * 2);
        for (agent, mode, resume, expected) in table {
            assert_eq!(args(*agent, *mode, *resume), *expected, "{agent} {mode} resume={resume}");
        }
    }

    #[test]
    fn dangerous_is_the_clis_own_dangerous_flag() {
        for resume in [false, true] {
            assert_eq!(args(AgentKind::Claude, PermissionMode::Dangerous, resume), ["--dangerously-skip-permissions"]);
            assert_eq!(args(AgentKind::Codex, PermissionMode::Dangerous, resume), ["--dangerously-bypass-approvals-and-sandbox"]);
            assert_eq!(args(AgentKind::Gemini, PermissionMode::Dangerous, resume), ["--dangerously-skip-permissions"]);
        }
    }

    #[test]
    fn standard_claude_has_no_shell_and_edits_only_the_workspace() {
        let a = args(AgentKind::Claude, PermissionMode::Standard, false);
        let tools: Vec<&str> = a.iter().skip_while(|x| *x != "--allowedTools").skip(1).map(String::as_str).collect();
        assert_eq!(
            tools,
            [
                "Read",
                "Glob",
                "Grep",
                "Skill",
                "WebSearch",
                "WebFetch",
                "Edit(//Users/ana/CraftCrew/**)",
                "Write(//Users/ana/CraftCrew/**)",
                "mcp__craftcrew"
            ]
        );
        assert_eq!(a.iter().filter(|x| x.contains("Bash")).collect::<Vec<_>>(), ["Bash"]);
        assert_eq!(a.iter().skip_while(|x| *x != "--disallowedTools").nth(1).map(String::as_str), Some("Bash"));
        // A trailing slash makes no difference.
        let opts = PermissionArgsOpts::new(Path::new("/Users/ana/CraftCrew/"), false);
        assert_eq!(permission_args(AgentKind::Claude, PermissionMode::Standard, &opts), a);
    }

    const MATERIAL: &str = "/Users/ana/Pictures/Concert";
    const TOKENS: &str = "/Users/ana/.craftcrew/tokens";
    const CONFIG: &str = "/Users/ana/.craftcrew/config.toml";

    /// What Claude gets for the three rules: the material, the tokens, the config file.
    const CLAUDE_DENY: &[&str] = &[
        "Edit(//Users/ana/Pictures/Concert/**)",
        "Write(//Users/ana/Pictures/Concert/**)",
        "Read(//Users/ana/.craftcrew/tokens/**)",
        "Edit(//Users/ana/.craftcrew/tokens/**)",
        "Write(//Users/ana/.craftcrew/tokens/**)",
        "Read(//Users/ana/.craftcrew/config.toml)",
        "Edit(//Users/ana/.craftcrew/config.toml)",
        "Write(//Users/ana/.craftcrew/config.toml)",
    ];

    fn protected_args(agent: AgentKind, mode: PermissionMode, is_resume: bool) -> Vec<String> {
        let (material, tokens, config) = ([PathBuf::from(MATERIAL)], [PathBuf::from(TOKENS)], [PathBuf::from(CONFIG)]);
        let opts = PermissionArgsOpts {
            workspace_dir: Path::new(WS),
            is_resume,
            cwd: Some(Path::new("/Users/ana/CraftCrew/tasks/abc123")),
            protected: Protected { read_only: &material, secret_dirs: &tokens, secret_files: &config },
        };
        permission_args(agent, mode, &opts)
    }

    /// The words after `flag` up to the next option.
    fn after<'a>(args: &'a [String], flag: &str) -> Vec<&'a str> {
        args.iter().skip_while(|a| *a != flag).skip(1).take_while(|a| !a.starts_with("--")).map(String::as_str).collect()
    }

    #[test]
    fn claude_may_not_edit_the_material_nor_reach_the_secrets() {
        use PermissionMode::{Auto, Read, Standard};
        for resume in [false, true] {
            let read = protected_args(AgentKind::Claude, Read, resume);
            assert_eq!(after(&read, "--disallowedTools"), CLAUDE_DENY);
            assert_eq!(read.get(..3).unwrap(), ["--permission-mode", "plan", "--disallowedTools"]);
            assert_eq!(after(&read, "--allowedTools"), ["Skill", "WebSearch", "WebFetch"]);
            let auto = protected_args(AgentKind::Claude, Auto, resume);
            assert_eq!(after(&auto, "--disallowedTools"), CLAUDE_DENY);
            assert_eq!(after(&auto, "--allowedTools"), ["Skill", "WebSearch", "WebFetch"]);
            // Standard: after `Bash`, and the allow list is what it was (it stays last).
            let standard = protected_args(AgentKind::Claude, Standard, resume);
            assert_eq!(after(&standard, "--disallowedTools"), [&["Bash"], CLAUDE_DENY].concat());
            assert_eq!(after(&standard, "--allowedTools"), after(&args(AgentKind::Claude, Standard, resume), "--allowedTools"));
            assert_eq!(standard.last().map(String::as_str), Some("mcp__craftcrew"));
        }
    }

    /// Each of the three rules on its own, and none without something to protect.
    #[test]
    fn each_rule_on_its_own() {
        let none: [PathBuf; 0] = [];
        let rules = |read_only: &[PathBuf], secret_dirs: &[PathBuf], secret_files: &[PathBuf]| {
            let opts = PermissionArgsOpts {
                workspace_dir: Path::new(WS),
                is_resume: false,
                cwd: Some(Path::new("/Users/ana/CraftCrew/sessions/s1")),
                protected: Protected { read_only, secret_dirs, secret_files },
            };
            let a = permission_args(AgentKind::Claude, PermissionMode::Auto, &opts);
            after(&a, "--disallowedTools").into_iter().map(str::to_owned).collect::<Vec<_>>()
        };
        assert_eq!(rules(&[MATERIAL.into()], &none, &none), CLAUDE_DENY.get(..2).unwrap());
        assert_eq!(rules(&none, &[TOKENS.into()], &none), CLAUDE_DENY.get(2..5).unwrap());
        assert_eq!(rules(&none, &none, &[CONFIG.into()]), CLAUDE_DENY.get(5..).unwrap());
        assert!(rules(&none, &none, &none).is_empty());
        assert!(!args(AgentKind::Claude, PermissionMode::Auto, false).contains(&"--disallowedTools".to_owned()), "no empty flag");
        // A path that is not absolute makes no rule; a trailing slash changes nothing.
        assert!(rules(&["Pictures".into()], &["tokens".into()], &["config.toml".into()]).is_empty());
        assert_eq!(rules(&[format!("{MATERIAL}/").into()], &none, &none), CLAUDE_DENY.get(..2).unwrap());
    }

    /// Material that holds the folder the agent works in (or the exchange folder) cannot be
    /// denied: every file of the task would be refused.
    #[test]
    fn material_around_the_agents_own_folder_gets_no_rule() {
        let working = [Path::new("/Users/ana/CraftCrew/sessions/s1"), Path::new("/Users/ana/CraftCrew/exchange")];
        let dirs: Vec<PathBuf> = [
            "/Users/ana",
            "/Users/ana/CraftCrew",
            "/Users/ana/CraftCrew/sessions/s1",
            "/Users/ana/CraftCrew/exchange",
            "/Users/ana/CraftCrew/sessions/s2",
            "/Users/ana/CraftCrew/sessions/s1/vectorcraft/v1",
            "/Users/ana/CraftCrew/sessions/s10",
            MATERIAL,
        ]
        .iter()
        .map(PathBuf::from)
        .collect();
        let denied: Vec<&str> = write_denied(&dirs, &working).into_iter().filter_map(Path::to_str).collect();
        assert_eq!(
            denied,
            ["/Users/ana/CraftCrew/sessions/s2", "/Users/ana/CraftCrew/sessions/s1/vectorcraft/v1", "/Users/ana/CraftCrew/sessions/s10", MATERIAL]
        );
    }

    /// "Dangerously skip permissions" stays complete: no agent gets a deny rule, whatever the run
    /// would otherwise protect.
    #[test]
    fn dangerous_has_no_deny_rule_for_any_agent() {
        for agent in AgentKind::ALL {
            for resume in [false, true] {
                let with = protected_args(*agent, PermissionMode::Dangerous, resume);
                assert_eq!(with, args(*agent, PermissionMode::Dangerous, resume), "{agent} resume={resume}");
                assert_eq!(with.len(), 1, "{agent}: only the CLI's own dangerous flag: {with:?}");
                assert!(!with.iter().any(|a| a.contains("disallowed") || a.contains("deny") || a.contains(".craftcrew")), "{with:?}");
            }
        }
        // Codex has no rules in any mode: what is protected changes none of its flags.
        for mode in PermissionMode::ALL {
            assert_eq!(protected_args(AgentKind::Codex, *mode, false), args(AgentKind::Codex, *mode, false), "{mode}");
            assert_eq!(
                protected_args(AgentKind::Gemini, *mode, false),
                args(AgentKind::Gemini, *mode, false),
                "{mode}: Gemini's are in its settings"
            );
        }
    }

    #[test]
    fn a_relative_workspace_allows_no_edits() {
        let opts = PermissionArgsOpts::new(Path::new("CraftCrew"), false);
        let a = permission_args(AgentKind::Claude, PermissionMode::Standard, &opts);
        assert!(!a.iter().any(|x| x.starts_with("Edit") || x.starts_with("Write")), "{a:?}");
        assert!(a.contains(&"mcp__craftcrew".to_owned()));
    }
}
