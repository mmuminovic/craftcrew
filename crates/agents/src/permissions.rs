//! A permission mode as the agent CLI's own flags (docs/ARCHITECTURE.md › permission modes).
//!
//! | Mode | Claude Code | Codex (`exec`) | Codex (`exec resume`) | Gemini (`agy`) |
//! |---|---|---|---|---|
//! | `read` | `--permission-mode plan --allowedTools Skill WebSearch WebFetch` | `--sandbox read-only` | `-c sandbox_mode="read-only"` | `--mode plan --sandbox` |
//! | `standard` | `--permission-mode acceptEdits --permission-prompts none --disallowedTools Bash --allowedTools Read Glob Grep Skill WebSearch WebFetch Edit(//<ws>/**) Write(//<ws>/**) mcp__craftcrew` | `--sandbox workspace-write` | `-c sandbox_mode="workspace-write"` | `--mode accept-edits --sandbox` |
//! | `auto` | `--permission-mode auto --allowedTools Skill WebSearch WebFetch` | `--approve-for-me` (workspace-write sandbox; refuses `--sandbox` beside it) | `-c sandbox_mode="workspace-write" -c approvals_reviewer="auto_review"` | `--mode auto` |
//! | `dangerous` | `--dangerously-skip-permissions` | `--dangerously-bypass-approvals-and-sandbox` | `--dangerously-bypass-approvals-and-sandbox` | `--dangerously-skip-permissions` |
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

use std::path::Path;

use craftcrew_proto::{AgentKind, PermissionMode};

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

#[derive(Debug, Clone, Copy)]
pub struct PermissionArgsOpts<'a> {
    /// `~/CraftCrew`, absolute: the only place the standard mode may edit.
    pub workspace_dir: &'a Path,
    /// Continuing a session (`codex exec resume`) rather than starting one.
    pub is_resume: bool,
}

/// The arguments that put `agent` in `mode`.
pub fn permission_args(agent: AgentKind, mode: PermissionMode, opts: &PermissionArgsOpts<'_>) -> Vec<String> {
    match agent {
        AgentKind::Claude => claude_args(mode, opts.workspace_dir),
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

fn claude_args(mode: PermissionMode, workspace: &Path) -> Vec<String> {
    let strs = |s: &[&str]| s.iter().map(|a| (*a).to_owned()).collect::<Vec<_>>();
    match mode {
        PermissionMode::Read => [strs(&["--permission-mode", "plan", "--allowedTools", CLAUDE_SKILL_TOOL]), strs(CLAUDE_WEB_TOOLS)].concat(),
        PermissionMode::Auto => [strs(&["--permission-mode", "auto", "--allowedTools", CLAUDE_SKILL_TOOL]), strs(CLAUDE_WEB_TOOLS)].concat(),
        PermissionMode::Dangerous => strs(&["--dangerously-skip-permissions"]),
        PermissionMode::Standard => {
            let mut args = strs(&["--permission-mode", "acceptEdits", "--permission-prompts", "none", "--disallowedTools", "Bash", "--allowedTools"]);
            args.extend(strs(CLAUDE_STANDARD_TOOLS));
            args.extend(workspace_rules(workspace));
            args.push(CRAFTCREW_MCP_TOOLS.to_owned());
            args
        }
    }
}

/// `Edit(//<workspace>/**)` and `Write(//<workspace>/**)`: `//` starts an absolute path in a
/// Claude rule. A workspace that is not absolute gets no rule at all (nothing may be edited)
/// rather than one Claude would read relative to the task's folder.
fn workspace_rules(workspace: &Path) -> Vec<String> {
    if !workspace.is_absolute() {
        log::warn!("the workspace {} is not an absolute path; an agent in standard mode may not change anything", workspace.display());
        return Vec::new();
    }
    let path = workspace.display().to_string();
    let path = path.trim_end_matches('/');
    ["Edit", "Write"].iter().map(|tool| format!("{tool}(/{path}/**)")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const WS: &str = "/Users/ana/CraftCrew";

    fn args(agent: AgentKind, mode: PermissionMode, is_resume: bool) -> Vec<String> {
        permission_args(agent, mode, &PermissionArgsOpts { workspace_dir: Path::new(WS), is_resume })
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
        let opts = PermissionArgsOpts { workspace_dir: Path::new("/Users/ana/CraftCrew/"), is_resume: false };
        assert_eq!(permission_args(AgentKind::Claude, PermissionMode::Standard, &opts), a);
    }

    #[test]
    fn a_relative_workspace_allows_no_edits() {
        let opts = PermissionArgsOpts { workspace_dir: Path::new("CraftCrew"), is_resume: false };
        let a = permission_args(AgentKind::Claude, PermissionMode::Standard, &opts);
        assert!(!a.iter().any(|x| x.starts_with("Edit") || x.starts_with("Write")), "{a:?}");
        assert!(a.contains(&"mcp__craftcrew".to_owned()));
    }
}
