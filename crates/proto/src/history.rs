//! `history.prune`: what CraftCrew keeps of its own past and what goes when the user says how
//! long to keep it (`[history]` in the settings, `craftcrew history prune`).

use serde::{Deserialize, Serialize};

/// `history.prune {older_than_days, dry_run}`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PruneRequest {
    /// What is older than this many days goes; at least 1.
    pub older_than_days: u32,
    /// Only count: nothing is removed.
    #[serde(default)]
    pub dry_run: bool,
}

/// What a cleanup removed, or with `dry_run` what it would remove. The audit, every task's
/// row (its prompt, answer and error) and the events of each session's last message are never
/// in it.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PruneReport {
    pub dry_run: bool,
    /// Events from before this moment go (unix ms); `None`: events stay.
    pub events_before: Option<i64>,
    /// App commands, prompt files and old command lists from before this moment go; `None`: they stay.
    pub tasks_before: Option<i64>,
    /// Events: what agents reported step by step.
    pub events: u64,
    /// The size of their content.
    pub event_bytes: u64,
    /// Tasks that are one command sent to an app (`craftcrew app call`, a screenshot).
    pub app_commands: u64,
    /// Files in `~/.craftcrew/prompts/` of tasks that ended.
    pub prompt_files: u64,
    pub prompt_bytes: u64,
    /// Stored command lists of app versions, beyond the newest few of each app.
    pub capabilities: u64,
    /// Tasks whose old events stay: the ones of each session's last message, and tasks that
    /// have not ended.
    pub kept_tasks: u64,
    /// The database file before, and after when something was removed.
    pub db_bytes_before: u64,
    pub db_bytes_after: Option<u64>,
}

impl PruneReport {
    /// Nothing is old enough to go.
    pub fn is_empty(&self) -> bool {
        self.events == 0 && self.app_commands == 0 && self.prompt_files == 0 && self.capabilities == 0
    }
}
