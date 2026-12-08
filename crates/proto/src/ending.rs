//! Why a task's run ended when it did not simply finish (`tasks.end_reason`,
//! `TaskSummary.end_reason`): the window and the CLI say what happened and what goes on, and the
//! daemon decides by it whether a part of a session's message goes on by itself.
//!
//! It is the reason of the task's **last run**. A task that goes on by itself after running out
//! of turns, or after the daemon stopped under it, is back in the queue with the reason still on
//! it (`queued`, `out_of_turns`); one that ended well has none.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::ParseError;

named_enum! {
    /// Why a task's last run ended without finishing.
    pub enum EndReason ("end reason") {
        /// The agent used up its turns (`max_turns`, `sessions.max_turns`): what it did stays, and
        /// its conversation can go on.
        OutOfTurns = "out_of_turns",
        /// The subscription's usage limit: the task waits (`limited`) and goes on when it resets.
        Limit = "limit",
        /// The daemon stopped while the task was running.
        Interrupted = "interrupted",
        /// The user stopped it (or its message, or everything).
        Cancelled = "cancelled",
        /// Anything else that failed: the agent's own error, a plan that was not valid, a CLI
        /// that could not start.
        Error = "error",
        /// It ran longer than `sessions.max_minutes` and was stopped.
        TimedOut = "timed_out",
    }
}

impl EndReason {
    /// The reason of a task that ended in `state` when nobody said more: `done` has none.
    pub const fn of_state(state: crate::TaskState) -> Option<Self> {
        match state {
            crate::TaskState::Failed => Some(Self::Error),
            crate::TaskState::Cancelled => Some(Self::Cancelled),
            crate::TaskState::Limited => Some(Self::Limit),
            _ => None,
        }
    }

    /// The agent's conversation is whole and can go on where it stopped.
    pub const fn can_go_on(self) -> bool {
        matches!(self, Self::OutOfTurns | Self::Limit | Self::Interrupted)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TaskState;

    #[test]
    fn the_names_and_the_default_of_a_state() {
        assert_eq!(EndReason::NAMES, ["out_of_turns", "limit", "interrupted", "cancelled", "error", "timed_out"]);
        assert_eq!("out_of_turns".parse::<EndReason>().unwrap(), EndReason::OutOfTurns);
        assert_eq!(serde_json::to_string(&EndReason::TimedOut).unwrap(), "\"timed_out\"");
        assert!("crashed".parse::<EndReason>().is_err());
        let of: Vec<Option<EndReason>> = TaskState::ALL.iter().map(|s| EndReason::of_state(*s)).collect();
        // queued, running, waiting_approval, done, failed, limited, cancelled.
        assert_eq!(of, [None, None, None, None, Some(EndReason::Error), Some(EndReason::Limit), Some(EndReason::Cancelled)]);
        assert!(EndReason::OutOfTurns.can_go_on() && EndReason::Interrupted.can_go_on() && !EndReason::Error.can_go_on());
    }
}
