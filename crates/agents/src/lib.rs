//! `craftcrew-agents`: CraftCrew's side of the agent CLIs, `claude`, `codex` and `agy` (Gemini).
//!
//! CraftCrew runs agents only through the user's monthly subscription (docs/ARCHITECTURE.md ›
//! hard rules, rule 2). The CLIs silently switch to paid API billing when they find an API
//! key in their environment, so:
//!
//! - [`env::build_agent_env`] builds an agent's environment without any variable that would
//!   change how it is billed (API keys, auth tokens, base URLs, Bedrock / Vertex switches).
//! - [`spawn::spawn_agent_process`] is the only way an agent process is started: no shell, a
//!   cleared environment rebuilt from [`env::build_agent_env`], its own process group, pipes.
//!   A `codex` binary always gets [`spawn::CODEX_FORCE_CHATGPT_ARGS`].
//! - [`auth`] asks each CLI how it is signed in; [`auth::assert_subscription`] lets an agent
//!   start only on the subscription.
//! - [`limits`] recognizes a reached usage limit in an agent's output and remembers until when
//!   the agent must wait ([`limits::LimitTracker`]).
//! - [`permissions::permission_args`] turns a permission mode into the CLI's own flags.
//! - [`models`] reads which models and efforts each CLI offers.
//! - [`capabilities`] says which CLI can make a picture from a prompt on the subscription.
//! - [`install`] installs a CLI with its maker's installer and puts it on the user's `PATH`.
//! - [`adapter::AgentAdapter`] (one per agent, [`adapter::get_adapter`]) says how to start the
//!   CLI and read its output; [`run::run_adapter`] runs it and turns its output into events.

pub mod adapter;
pub mod auth;
pub mod capabilities;
pub mod claude;
pub mod codex;
pub mod drift;
pub mod env;
pub mod gemini;
pub mod install;
pub mod limits;
pub mod models;
pub mod permissions;
pub mod run;
pub mod spawn;

pub use adapter::{AgentAdapter, AgentRunOptions, CommandSpec, LineParser, McpHub, get_adapter};
pub use auth::{assert_subscription, check_claude_auth, check_codex_auth};
pub use env::build_agent_env;
pub use limits::{LimitInfo, LimitTracker, detect_limit};
pub use permissions::{PermissionArgsOpts, permission_args};
pub use run::{AgentResult, AgentRun, CancelTimings, Canceller, RunError, run_adapter};
pub use spawn::{AgentProcess, AgentStdin, CODEX_FORCE_CHATGPT_ARGS, SpawnError, SpawnOptions, spawn_agent_process};
