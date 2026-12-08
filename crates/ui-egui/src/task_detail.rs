//! The open task: what the daemon said about it (`tasks.get`, `tasks.events`, `approvals.list`),
//! kept current by pushes, and what is in its folder (files, screenshots).

use std::path::Path;

use craftcrew_proto::ipc::{ApprovalInfo, ApprovalRequest, TaskInfo};
use craftcrew_proto::{AgentEvent, CraftApp};
use serde_json::Value;

pub use crate::files::FileEntry;
use crate::state::{StreamLine, stream_lines};

/// A run of the stream in one app (or before any: `None`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    pub app: Option<CraftApp>,
    pub lines: Vec<StreamLine>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TaskDetail {
    pub info: TaskInfo,
    /// Oldest first.
    pub events: Vec<AgentEvent>,
    /// The ones still waiting.
    pub approvals: Vec<ApprovalInfo>,
    /// What the task made (its message's manifest), or what is in its folder (screenshots
    /// apart); read by the link ([`crate::link::DaemonLink::scan_task`]), never here.
    pub files: Vec<FileEntry>,
    /// How many more files the folder has than are listed.
    pub files_more: usize,
    /// The pictures in `screenshots/` (every format a thumbnail can be made of), in order.
    pub shots: Vec<String>,
    /// The folder changed since it was read: it is to be read again.
    pub stale: bool,
    /// A reading of the folder is on its way.
    pub scanning: bool,
    /// The prompt of "Continue".
    pub continue_text: String,
    /// How the last thing asked for this task ended: `(ok, text)`.
    pub message: Option<(bool, String)>,
}

impl TaskDetail {
    /// The task as the daemon gave it; its folder is still to be read ([`Self::stale`]).
    pub fn new(info: TaskInfo, events: Vec<AgentEvent>, approvals: Vec<ApprovalInfo>) -> Self {
        // An hour of a followed job is hundreds of progress reports: one line of each run.
        let mut events = events;
        crate::progress::collapse(&mut events);
        Self {
            info,
            events,
            approvals,
            files: Vec::new(),
            files_more: 0,
            shots: Vec::new(),
            stale: true,
            scanning: false,
            continue_text: String::new(),
            message: None,
        }
    }

    pub fn id(&self) -> &str {
        &self.info.summary.id
    }

    /// The folder as the link read it.
    pub fn scanned(&mut self, found: crate::files::Scan) {
        self.files = found.files;
        self.files_more = found.more;
        self.shots = found.shots;
        self.scanning = false;
    }

    /// A pushed event: kept, and the folder is read again when it changed.
    pub fn push_event(&mut self, event: AgentEvent) {
        let changed = matches!(event, AgentEvent::Screenshot { .. } | AgentEvent::FileWritten { .. } | AgentEvent::Done { .. });
        crate::progress::push(&mut self.events, event);
        if changed {
            self.stale = true;
        }
    }

    /// A pushed approval of this task.
    pub fn push_approval(&mut self, a: ApprovalRequest) {
        if self.approvals.iter().any(|x| x.id == a.id) {
            return;
        }
        self.approvals.push(ApprovalInfo {
            id: a.id,
            task_id: a.task_id,
            subject: a.subject,
            action: a.action,
            params: a.params,
            reason: a.reason,
            created_at: a.created_at,
            decision: None,
            decided_at: None,
        });
    }

    /// The stream, cut where the app changes.
    pub fn groups(&self) -> Vec<Group> {
        group_events(&self.events, &self.info.summary.apps)
    }
}

/// Which app an event is about, when it says.
pub fn event_app(event: &AgentEvent) -> Option<CraftApp> {
    match event {
        AgentEvent::Screenshot { app, .. } => Some(*app),
        // An approval of a hub tool without an app is about no app.
        AgentEvent::ApprovalNeeded { subject, .. } => subject.app(),
        AgentEvent::ToolCall { name, input } => input
            .get("app")
            .and_then(Value::as_str)
            .and_then(|a| a.parse().ok())
            .or_else(|| name.split_once("__").and_then(|(app, _)| app.parse().ok())),
        _ => None,
    }
}

/// The stream lines of `events`, a group for each run in one app. Text goes with the app the
/// agent last worked in; before any, with the task's only app (if it has one).
pub fn group_events(events: &[AgentEvent], task_apps: &[CraftApp]) -> Vec<Group> {
    let mut current = match task_apps {
        [only] => Some(*only),
        _ => None,
    };
    let mut groups: Vec<Group> = Vec::new();
    for event in events {
        if let Some(app) = event_app(event) {
            current = Some(app);
        }
        let mut lines = stream_lines(event);
        // A followed job (an export, a render): its last report, as one step.
        if let AgentEvent::Progress { text, .. } = event {
            lines.push(StreamLine::Tool(craftcrew_proto::text::progress_line(text)));
        }
        if let AgentEvent::Screenshot { path, .. } = event {
            lines
                .push(StreamLine::Tool(format!("screenshot: {}", Path::new(path).file_name().map_or(path.as_str(), |n| n.to_str().unwrap_or(path)))));
        }
        if lines.is_empty() {
            continue;
        }
        match groups.last_mut() {
            Some(g) if g.app == current => g.lines.extend(lines),
            _ => groups.push(Group { app: current, lines }),
        }
    }
    groups
}

/// "2.4 MB".
pub fn size_text(bytes: u64) -> String {
    let b = bytes as f64;
    if b >= 1_000_000.0 {
        format!("{:.1} MB", b / 1_000_000.0)
    } else if b >= 1_000.0 {
        format!("{:.0} kB", b / 1_000.0)
    } else {
        format!("{bytes} B")
    }
}

/// "2 min 05 s" for milliseconds.
pub fn duration_text(ms: i64) -> String {
    let s = ms.max(0) / 1000;
    match s {
        0..60 => format!("{s} s"),
        60..3600 => format!("{} min {:02} s", s / 60, s % 60),
        _ => format!("{} h {:02} min", s / 3600, (s % 3600) / 60),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use serde_json::json;

    use super::*;

    fn call(app: &str, command: &str) -> AgentEvent {
        AgentEvent::ToolCall { name: "app_execute".into(), input: json!({"app": app, "command": command}) }
    }

    fn say(text: &str) -> AgentEvent {
        AgentEvent::Text { text: text.into() }
    }

    #[test]
    fn the_stream_is_cut_where_the_app_changes() {
        let events = vec![
            say("Starting."),
            call("vectorcraft", "file.new"),
            say("The logo is ready."),
            AgentEvent::ToolCall { name: "photocraft__command_run".into(), input: json!({"id": "levels"}) },
            AgentEvent::Usage {
                input_tokens: None,
                output_tokens: None,
                turns: None,
                cache_read_tokens: None,
                cache_write_tokens: None,
                context_tokens: None,
            },
            call("vectorcraft", "file.export.svg"),
        ];
        let groups = group_events(&events, &[CraftApp::VectorCraft, CraftApp::PhotoCraft]);
        let apps: Vec<Option<CraftApp>> = groups.iter().map(|g| g.app).collect();
        assert_eq!(apps, [None, Some(CraftApp::VectorCraft), Some(CraftApp::PhotoCraft), Some(CraftApp::VectorCraft)]);
        assert_eq!(groups[1].lines, [StreamLine::Tool("→ vectorcraft engine.execute file.new".into()), StreamLine::Say("The logo is ready.".into())]);
        // With one app, everything is in it from the start.
        let one = group_events(&events[..3], &[CraftApp::VectorCraft]);
        assert_eq!(one.len(), 1);
        assert_eq!(one[0].lines.len(), 3);
    }

    #[test]
    fn sizes_and_durations_in_words() {
        assert_eq!((size_text(512), size_text(2_400), size_text(2_400_000)), ("512 B".into(), "2 kB".into(), "2.4 MB".into()));
        assert_eq!(
            (duration_text(12_400), duration_text(125_000), duration_text(7_500_000)),
            ("12 s".into(), "2 min 05 s".into(), "2 h 05 min".into())
        );
    }
}
