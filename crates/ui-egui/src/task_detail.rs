//! The open task: what the daemon said about it (`tasks.get`, `tasks.events`, `approvals.list`),
//! kept current by pushes, and what is in its folder (files, screenshots).

use std::path::Path;

use craftcrew_proto::ipc::{ApprovalInfo, ApprovalRequest, TaskInfo};
use craftcrew_proto::{AgentEvent, CraftApp};
use serde_json::Value;

use crate::state::{StreamLine, stream_lines};

/// A file or folder in the task folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileEntry {
    pub name: String,
    pub path: String,
    pub size: u64,
    pub dir: bool,
}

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
    /// In the task folder, by name (screenshots apart).
    pub files: Vec<FileEntry>,
    /// The pictures in `screenshots/` (every format a thumbnail can be made of), in order.
    pub shots: Vec<String>,
    /// The prompt of "Continue".
    pub continue_text: String,
    /// How the last thing asked for this task ended: `(ok, text)`.
    pub message: Option<(bool, String)>,
}

impl TaskDetail {
    pub fn new(info: TaskInfo, events: Vec<AgentEvent>, approvals: Vec<ApprovalInfo>) -> Self {
        let mut detail = Self { info, events, approvals, files: Vec::new(), shots: Vec::new(), continue_text: String::new(), message: None };
        detail.rescan();
        detail
    }

    pub fn id(&self) -> &str {
        &self.info.summary.id
    }

    /// Read the task folder again.
    pub fn rescan(&mut self) {
        let dir = Path::new(&self.info.workdir);
        if !dir.is_dir() {
            return;
        }
        self.files = list_files(dir);
        self.shots = list_shots(&dir.join("screenshots"));
    }

    /// A pushed event: kept, and the folder read again when it changed.
    pub fn push_event(&mut self, event: AgentEvent) {
        let changed = matches!(event, AgentEvent::Screenshot { .. } | AgentEvent::FileWritten { .. } | AgentEvent::Done { .. });
        self.events.push(event);
        if changed {
            self.rescan();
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

pub(crate) fn list_files(dir: &Path) -> Vec<FileEntry> {
    let Ok(read) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut files: Vec<FileEntry> = read
        .filter_map(Result::ok)
        .filter_map(|e| {
            let name = e.file_name().to_str()?.to_owned();
            if name.starts_with('.') || name == "screenshots" {
                return None;
            }
            let meta = e.metadata().ok()?;
            Some(FileEntry { path: e.path().display().to_string(), name, size: meta.len(), dir: meta.is_dir() })
        })
        .collect();
    files.sort_by(|a, b| a.name.cmp(&b.name));
    files
}

fn list_shots(dir: &Path) -> Vec<String> {
    let Ok(read) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut shots: Vec<String> =
        read.filter_map(Result::ok).map(|e| e.path()).map(|p| p.display().to_string()).filter(|p| crate::thumbs::is_image(p)).collect();
    shots.sort();
    shots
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
    fn the_folder_and_texts() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("screenshots")).unwrap();
        std::fs::write(dir.path().join("screenshots/02-vectorcraft.png"), "x").unwrap();
        std::fs::write(dir.path().join("screenshots/01-vectorcraft.png"), "x").unwrap();
        std::fs::write(dir.path().join("screenshots/03-photocraft.JPG"), "x").unwrap();
        std::fs::write(dir.path().join("screenshots/04-photocraft.webp"), "x").unwrap();
        std::fs::write(dir.path().join("screenshots/notes.txt"), "x").unwrap();
        std::fs::write(dir.path().join("logo.svg"), "<svg/>").unwrap();
        std::fs::write(dir.path().join(".DS_Store"), "").unwrap();
        assert_eq!(list_files(dir.path()).iter().map(|f| (f.name.as_str(), f.size)).collect::<Vec<_>>(), [("logo.svg", 6)]);
        let shots = list_shots(&dir.path().join("screenshots"));
        assert!(shots[0].ends_with("01-vectorcraft.png") && shots[1].ends_with("02-vectorcraft.png"));
        assert!(
            shots[2].ends_with("03-photocraft.JPG") && shots[3].ends_with("04-photocraft.webp") && shots.len() == 4,
            "every picture format: {shots:?}"
        );
        assert_eq!((size_text(512), size_text(2_400), size_text(2_400_000)), ("512 B".into(), "2 kB".into(), "2.4 MB".into()));
        assert_eq!(
            (duration_text(12_400), duration_text(125_000), duration_text(7_500_000)),
            ("12 s".into(), "2 min 05 s".into(), "2 h 05 min".into())
        );
    }
}
