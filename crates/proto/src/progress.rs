//! How far a session's message is while it works (`MessageAnswer.progress`,
//! `SessionSummary.progress`): how many of its parts are done, and for each part that is not —
//! the tool call its agent is in, how long it has been silent, whether it looks stalled, and why
//! one that has not started waits.
//!
//! A part is one agent's run that the message is made of: the one task of a message one agent
//! does, or a step of a crew's plan (its plan and its answer are parts too, but only the steps
//! are counted: "2 of 3"). The daemon fills it in; the window and the terminal say it with
//! [`MessageProgress::lines`], so both read the same.

use serde::{Deserialize, Serialize};

use crate::{AgentKind, CraftApp, TaskState};

/// A message's progress.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MessageProgress {
    /// The parts that are done.
    pub done: u32,
    /// The parts there are: a crew's steps, or 1. `0`: a crew whose plan is not made yet.
    pub total: u32,
    /// The parts that have not ended, in the plan's order: those working and those waiting.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<PartProgress>,
}

/// One part of a message that has not ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartProgress {
    /// Its task; `None`: a step of the plan that was not started yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task: Option<String>,
    /// What it is of the message: "message", "plan", "step logo", "answer".
    pub name: String,
    /// The app it works in (a part for several apps: none).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app: Option<CraftApp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<AgentKind>,
    /// `queued` for a step that was not started yet.
    pub state: TaskState,
    /// The tool call its agent is in, or the last one it made.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool: Option<String>,
    /// `tool` has not answered yet.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub in_call: bool,
    /// Seconds since its agent last gave a sign of life (an event of its own, or of the hub
    /// working for it: a job it follows reports too). Only while it runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idle_s: Option<u64>,
    /// Silent for longer than `sessions.stall_minutes`: it may hang. It is not stopped; the mark
    /// goes away with its next sign.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub stalled: bool,
    /// Why it has not started.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waits: Option<Waits>,
}

/// Why a part of a message has not started yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "for", rename_all = "snake_case")]
pub enum Waits {
    /// The app is busy: one task (or one step of the crew) works in it at a time.
    App {
        app: CraftApp,
        /// The task that has it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        by: Option<String>,
    },
    /// The agent's subscription is at its limit; `until` (unix ms): when it resets, if known.
    Limit {
        agent: AgentKind,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        until: Option<i64>,
    },
    /// The agent already runs as many tasks as its setting allows (`concurrency.<agent>`).
    Agent { agent: AgentKind },
    /// As many tasks run as may at once (`concurrency.global`).
    Queue,
    /// Steps of the plan it needs have not ended.
    Steps { ids: Vec<String> },
}

const fn name_of(agent: AgentKind) -> &'static str {
    match agent {
        AgentKind::Claude => "Claude",
        AgentKind::Codex => "Codex",
        AgentKind::Gemini => "Gemini",
    }
}

impl Waits {
    /// "waits for PhotoCraft (busy with another task)".
    pub fn text(&self) -> String {
        match self {
            Self::App { app, .. } => format!("waits for {} (busy with another task)", app.display_name()),
            Self::Limit { agent, until: Some(_) } => format!("waits for {}'s usage limit to reset", name_of(*agent)),
            Self::Limit { agent, until: None } => format!("waits: {} is at its usage limit", name_of(*agent)),
            Self::Agent { agent } => format!("waits for {} (it runs as many tasks as it may at once)", name_of(*agent)),
            Self::Queue => "waits in the queue (as many tasks run as may at once)".to_owned(),
            Self::Steps { ids } => format!("waits for {}", ids.iter().map(|id| format!("step {id}")).collect::<Vec<_>>().join(", ")),
        }
    }
}

/// "45 s", "3 min", "2 h 5 min".
fn ago(seconds: u64) -> String {
    match seconds {
        0..120 => format!("{seconds} s"),
        120..7200 => format!("{} min", seconds / 60),
        _ => format!("{} h {} min", seconds / 3600, seconds % 3600 / 60),
    }
}

impl PartProgress {
    /// The part in a line: "step poster (PhotoCraft): stalled — no sign for 21 min, last tool
    /// call app_call".
    pub fn line(&self) -> String {
        let mut line = self.name.clone();
        if let Some(app) = self.app {
            line.push_str(&format!(" ({})", app.display_name()));
        }
        line.push_str(": ");
        let tool = self.tool.as_deref();
        if let Some(waits) = &self.waits {
            line.push_str(&waits.text());
        } else if self.stalled {
            line.push_str(&format!("stalled — no sign for {}", ago(self.idle_s.unwrap_or(0))));
            if let Some(tool) = tool {
                line.push_str(&format!(", last tool call {tool}"));
            }
        } else if self.state == TaskState::WaitingApproval {
            line.push_str("waits for your approval");
        } else if self.state == TaskState::Running {
            match (tool, self.in_call) {
                (Some(tool), true) => line.push_str(&format!("in {tool}")),
                (Some(tool), false) => line.push_str(&format!("working (last tool call {tool})")),
                (None, _) => line.push_str("working"),
            }
            if let Some(idle) = self.idle_s.filter(|s| *s >= 60) {
                line.push_str(&format!(", silent for {}", ago(idle)));
            }
        } else {
            line.push_str("about to start");
        }
        line
    }
}

impl MessageProgress {
    /// "2 of 3 done": a crew's steps; a message one agent does has no count to tell.
    pub fn count(&self) -> Option<String> {
        (self.total > 1).then(|| format!("{} of {} done", self.done, self.total))
    }

    /// One of its parts looks stalled.
    pub fn stalled(&self) -> bool {
        self.parts.iter().any(|p| p.stalled)
    }

    /// The progress in lines: the count (a crew), then each part that has not ended.
    pub fn lines(&self) -> Vec<String> {
        self.count().into_iter().chain(self.parts.iter().map(PartProgress::line)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(name: &str) -> PartProgress {
        PartProgress {
            task: Some("t1".into()),
            name: name.into(),
            app: Some(CraftApp::PhotoCraft),
            agent: Some(AgentKind::Claude),
            state: TaskState::Running,
            tool: None,
            in_call: false,
            idle_s: None,
            stalled: false,
            waits: None,
        }
    }

    #[test]
    fn a_part_in_a_line() {
        assert_eq!(part("message").line(), "message (PhotoCraft): working");
        let calling = PartProgress { tool: Some("app_call".into()), in_call: true, idle_s: Some(12), ..part("step poster") };
        assert_eq!(calling.line(), "step poster (PhotoCraft): in app_call");
        let quiet = PartProgress { in_call: false, idle_s: Some(190), ..calling.clone() };
        assert_eq!(quiet.line(), "step poster (PhotoCraft): working (last tool call app_call), silent for 3 min");
        let stalled = PartProgress { stalled: true, idle_s: Some(21 * 60), ..calling };
        assert_eq!(stalled.line(), "step poster (PhotoCraft): stalled — no sign for 21 min, last tool call app_call");
        let asks = PartProgress { state: TaskState::WaitingApproval, ..part("message") };
        assert_eq!(asks.line(), "message (PhotoCraft): waits for your approval");
        let waits = |waits: Waits| PartProgress { task: None, state: TaskState::Queued, waits: Some(waits), ..part("step poster") }.line();
        assert_eq!(
            waits(Waits::App { app: CraftApp::PhotoCraft, by: None }),
            "step poster (PhotoCraft): waits for PhotoCraft (busy with another task)"
        );
        assert_eq!(waits(Waits::Steps { ids: vec!["logo".into(), "photo".into()] }), "step poster (PhotoCraft): waits for step logo, step photo");
        assert_eq!(
            waits(Waits::Limit { agent: AgentKind::Claude, until: Some(1) }),
            "step poster (PhotoCraft): waits for Claude's usage limit to reset"
        );
        assert_eq!(PartProgress { state: TaskState::Queued, ..part("message") }.line(), "message (PhotoCraft): about to start");
    }

    #[test]
    fn the_count_and_the_wire() {
        let one = MessageProgress { done: 0, total: 1, parts: vec![part("message")] };
        assert_eq!((one.count(), one.lines()), (None, vec!["message (PhotoCraft): working".to_owned()]));
        let crew = MessageProgress {
            done: 2,
            total: 3,
            parts: vec![PartProgress { stalled: true, idle_s: Some(7300), tool: Some("Bash".into()), ..part("step poster") }],
        };
        assert!(crew.stalled() && !one.stalled());
        assert_eq!(crew.lines(), ["2 of 3 done", "step poster (PhotoCraft): stalled — no sign for 2 h 1 min, last tool call Bash"]);
        // What is not so is not sent; what an older daemon does not send reads as not so.
        let wire = serde_json::to_value(&one).unwrap();
        assert_eq!(
            wire,
            serde_json::json!({"done": 0, "total": 1, "parts": [{"task": "t1", "name": "message", "app": "photocraft", "agent": "claude", "state": "running"}]})
        );
        assert_eq!(serde_json::from_value::<MessageProgress>(wire).unwrap(), one);
        let waits = serde_json::to_value(Waits::App { app: CraftApp::VectorCraft, by: Some("t9".into()) }).unwrap();
        assert_eq!(waits, serde_json::json!({"for": "app", "app": "vectorcraft", "by": "t9"}));
        assert_eq!(serde_json::to_value(Waits::Queue).unwrap(), serde_json::json!({"for": "queue"}));
    }
}
