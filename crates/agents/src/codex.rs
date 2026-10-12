//! Codex: `codex exec --json -` (the prompt on stdin), `codex exec resume <id> --json -`.
//!
//! The skeleton the runner needs: the base command and the permission flags (after `exec` /
//! `exec resume <id>`). The other options and parsing `--json` come with the Codex adapter.
//! `forced_login_method="chatgpt"` is added by `spawn_agent_process` itself.

use std::path::PathBuf;

use orkestar_proto::AgentKind;

use crate::adapter::{AgentAdapter, AgentRunOptions, CommandSpec, LineParser, LogOnlyParser};
use crate::permissions::{PermissionArgsOpts, permission_args};

#[derive(Debug, Clone, Copy, Default)]
pub struct CodexAdapter;

impl AgentAdapter for CodexAdapter {
    fn kind(&self) -> AgentKind {
        AgentKind::Codex
    }

    fn build_command(&self, opts: &AgentRunOptions) -> CommandSpec {
        let mut args = vec!["exec".to_owned()];
        if let Some(id) = &opts.resume_session_id {
            args.extend(["resume".to_owned(), id.clone()]);
        }
        let is_resume = opts.resume_session_id.is_some();
        args.extend(permission_args(AgentKind::Codex, opts.permission, &PermissionArgsOpts { workspace_dir: &opts.workspace_dir, is_resume }));
        args.extend(["--json".to_owned(), "-".to_owned()]);
        CommandSpec { bin: opts.bin.clone().unwrap_or_else(|| PathBuf::from("codex")), args, stdin: Some(opts.prompt.clone()) }
    }

    fn new_parser(&self) -> Box<dyn LineParser> {
        Box::new(LogOnlyParser { agent: Some(AgentKind::Codex) })
    }
}
