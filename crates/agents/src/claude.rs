//! Claude Code: `claude -p --output-format stream-json`.
//!
//! The skeleton the runner needs: the base command and the permission flags. The other options
//! (MCP hub, resume, model, turns, …) and parsing `stream-json` come with the Claude adapter.

use std::path::PathBuf;

use orkestar_proto::AgentKind;

use crate::adapter::{AgentAdapter, AgentRunOptions, CommandSpec, LineParser, LogOnlyParser};
use crate::permissions::{PermissionArgsOpts, permission_args};

#[derive(Debug, Clone, Copy, Default)]
pub struct ClaudeAdapter;

impl AgentAdapter for ClaudeAdapter {
    fn kind(&self) -> AgentKind {
        AgentKind::Claude
    }

    fn build_command(&self, opts: &AgentRunOptions) -> CommandSpec {
        let mut args: Vec<String> = ["-p", "--output-format", "stream-json", "--verbose"].iter().map(|a| (*a).to_owned()).collect();
        let is_resume = opts.resume_session_id.is_some();
        args.extend(permission_args(AgentKind::Claude, opts.permission, &PermissionArgsOpts { workspace_dir: &opts.workspace_dir, is_resume }));
        CommandSpec { bin: opts.bin.clone().unwrap_or_else(|| PathBuf::from("claude")), args, stdin: Some(opts.prompt.clone()) }
    }

    fn new_parser(&self) -> Box<dyn LineParser> {
        Box::new(LogOnlyParser { agent: Some(AgentKind::Claude) })
    }
}
