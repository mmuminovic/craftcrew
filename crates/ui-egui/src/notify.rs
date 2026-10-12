//! What the window tells the user through macOS notifications (`ui.notifications` in
//! `config.toml`, off until turned on): a task done, failed, waiting for an approval, stopped by a
//! subscription limit, a new official release. Only the app's and the task's names (the start of
//! the prompt) go into them, never what is in a document. The desktop app shows them
//! (`notify-rust`); here they are only decided, so tests can read them.

use std::collections::BTreeSet;

use orkestar_proto::ipc::{Push, TaskSummary, UpdateState};
use orkestar_proto::{CraftApp, TaskState};

use crate::state::{LinkEvent, UiState, agent_name};

/// Shows a notification (the desktop app's).
pub type Notifier = Box<dyn FnMut(&Notice)>;

/// One notification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    pub title: String,
    pub body: String,
}

/// How long the start of a prompt in a notification may be.
const TITLE_CHARS: usize = 60;

fn task_line(t: &TaskSummary) -> String {
    let title: String = t.title.lines().next().unwrap_or_default().chars().take(TITLE_CHARS).collect();
    let apps: Vec<&str> = t.apps.iter().map(|a| a.display_name()).collect();
    format!("{title} ({} · {})", apps.join(" + "), t.agent.map_or("—", agent_name))
}

/// The releases already told of (`app version`), so each is told once.
#[derive(Debug, Default)]
pub struct Told {
    releases: BTreeSet<(CraftApp, String)>,
}

/// What `event` is worth telling, given the state before it.
pub fn notices(state: &UiState, event: &LinkEvent, told: &mut Told) -> Vec<Notice> {
    let notice = |title: &str, body: String| Notice { title: title.to_owned(), body };
    match event {
        LinkEvent::Push(Push::Task(t)) => {
            let before = state.tasks.iter().find(|x| x.id == t.id).map(|x| x.state);
            if before == Some(t.state) {
                return Vec::new();
            }
            match t.state {
                TaskState::Done => vec![notice("Zadatak je završen", task_line(t))],
                TaskState::Failed => vec![notice("Zadatak nije uspeo", task_line(t))],
                TaskState::Limited => vec![notice(
                    "Limit pretplate",
                    format!("{} je dostigao limit; zadatak čeka da se limit resetuje: {}", t.agent.map_or("Agent", agent_name), task_line(t)),
                )],
                _ => Vec::new(),
            }
        }
        LinkEvent::Push(Push::Approval(a)) => {
            let task = state.tasks.iter().find(|t| t.id == a.task_id).map(task_line).unwrap_or_else(|| format!("zadatak {}", a.task_id));
            vec![notice("Čeka odobrenje", format!("{} želi: {}. {task}", a.app.display_name(), a.action))]
        }
        LinkEvent::Updates(list) => list
            .iter()
            .filter(|u| u.state == UpdateState::UpdateAvailable)
            .filter_map(|u| {
                let latest = u.latest.as_ref()?.version.clone();
                told.releases.insert((u.app, latest.clone())).then(|| {
                    notice(
                        "Novo zvanično izdanje",
                        format!(
                            "{} {latest} (instalirano {}); ažurira se na ekranu Ažuriranja.",
                            u.app.display_name(),
                            u.installed.as_deref().unwrap_or("—")
                        ),
                    )
                })
            })
            .collect(),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use orkestar_proto::ipc::{AppUpdate, ApprovalRequest, Release};
    use orkestar_proto::{AgentKind, PermissionMode, TaskKind};
    use serde_json::json;

    use super::*;

    fn task(state: TaskState) -> TaskSummary {
        TaskSummary {
            id: "t1".into(),
            kind: TaskKind::Agent,
            state,
            apps: vec![CraftApp::VectorCraft],
            agent: Some(AgentKind::Claude),
            permission: PermissionMode::Standard,
            title: "Nacrtaj logo\nsa detaljima".into(),
            created_at: 0,
            started_at: None,
            finished_at: None,
        }
    }

    #[test]
    fn what_is_told() {
        let mut told = Told::default();
        let state = UiState { tasks: vec![task(TaskState::Running)], ..UiState::default() };
        let done = notices(&state, &LinkEvent::Push(Push::Task(task(TaskState::Done))), &mut told);
        assert_eq!(done, [Notice { title: "Zadatak je završen".into(), body: "Nacrtaj logo (VectorCraft · Claude)".into() }]);
        assert_eq!(notices(&state, &LinkEvent::Push(Push::Task(task(TaskState::Failed))), &mut told)[0].title, "Zadatak nije uspeo");
        assert!(notices(&state, &LinkEvent::Push(Push::Task(task(TaskState::Limited))), &mut told)[0].body.starts_with("Claude je dostigao limit"));
        // The same state again, or a state worth nothing: silence.
        assert!(notices(&state, &LinkEvent::Push(Push::Task(task(TaskState::Running))), &mut told).is_empty());
        assert!(notices(&state, &LinkEvent::Push(Push::Task(task(TaskState::Cancelled))), &mut told).is_empty());

        let approval = ApprovalRequest {
            id: 7,
            task_id: "t1".into(),
            app: CraftApp::VectorCraft,
            action: "file.close".into(),
            params: json!({"document": "tajni-ugovor.svg"}),
            reason: Some("Zatvara tajni-ugovor.svg".into()),
            created_at: 0,
        };
        let asked = notices(&state, &LinkEvent::Push(Push::Approval(approval)), &mut told);
        assert_eq!(asked[0].body, "VectorCraft želi: file.close. Nacrtaj logo (VectorCraft · Claude)");
        assert!(!asked[0].body.contains("tajni"), "nothing of the document");

        let update = AppUpdate {
            app: CraftApp::VectorCraft,
            installed: Some("0.9.0".into()),
            latest: Some(Release {
                tag: "v0.10.0".into(),
                version: "0.10.0".into(),
                name: None,
                published_at: None,
                url: None,
                dmg: None,
                cli_zip: None,
                sums: None,
            }),
            state: UpdateState::UpdateAvailable,
            checked_at: None,
            error: None,
            cached: true,
            previous: None,
        };
        let first = notices(&state, &LinkEvent::Updates(vec![update.clone()]), &mut told);
        assert_eq!(first[0].body, "VectorCraft 0.10.0 (instalirano 0.9.0); ažurira se na ekranu Ažuriranja.");
        assert!(notices(&state, &LinkEvent::Updates(vec![update]), &mut told).is_empty(), "once");
    }
}
