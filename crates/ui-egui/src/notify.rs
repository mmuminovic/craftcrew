//! What the window tells the user through macOS notifications (`ui.notifications` in
//! `config.toml`, off until turned on): a task done, failed, waiting for an approval, stopped by a
//! subscription limit, a new official release, an update that brought commands to review. Only the app's and the task's names (the start of
//! the prompt) go into them, never what is in a document. The desktop app shows them
//! (`notify-rust`); here they are only decided, so tests can read them.

use std::collections::BTreeSet;

use craftcrew_proto::ipc::{Push, TaskSummary, UpdateState};
use craftcrew_proto::{CraftApp, TaskState};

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

/// The releases (and the versions with commands to review) already told of (`app version`), so
/// each is told once.
#[derive(Debug, Default)]
pub struct Told {
    releases: BTreeSet<(CraftApp, String)>,
    reviews: BTreeSet<(CraftApp, String)>,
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
                TaskState::Done => vec![notice("Task done", task_line(t))],
                TaskState::Failed => vec![notice("Task failed", task_line(t))],
                TaskState::Limited => vec![notice(
                    "Plan limit",
                    format!("{} hit its limit; the task waits for the limit to reset: {}", t.agent.map_or("Agent", agent_name), task_line(t)),
                )],
                _ => Vec::new(),
            }
        }
        LinkEvent::Push(Push::Approval(a)) => {
            let task = state.tasks.iter().find(|t| t.id == a.task_id).map(task_line).unwrap_or_else(|| format!("task {}", a.task_id));
            vec![notice("Waiting for approval", format!("{} wants: {}. {task}", a.subject.label(), a.action))]
        }
        LinkEvent::Updates(list) => {
            let releases = list.iter().filter(|u| u.state == UpdateState::UpdateAvailable).filter_map(|u| {
                let latest = u.latest.as_ref()?.version.clone();
                told.releases.insert((u.app, latest.clone())).then(|| {
                    notice(
                        "New official release",
                        format!(
                            "{} {latest} (installed {}); update it on the Updates screen.",
                            u.app.display_name(),
                            u.installed.as_deref().unwrap_or("—")
                        ),
                    )
                })
            });
            let mut told_now: Vec<Notice> = releases.collect();
            for n in list.iter().filter_map(|u| u.whats_new.as_ref()) {
                if n.unreviewed.is_empty() || !told.reviews.insert((n.app, n.version.clone())) {
                    continue;
                }
                let count = if n.unreviewed.len() == 1 { "1 new command".to_owned() } else { format!("{} new commands", n.unreviewed.len()) };
                told_now.push(notice(
                    "New commands to review",
                    format!(
                        "{} {} brought {count} an agent asks about until you review them on the Updates screen.",
                        n.app.display_name(),
                        n.version
                    ),
                ));
            }
            told_now
        }
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use craftcrew_proto::ipc::{AppUpdate, ApprovalRequest, Release};
    use craftcrew_proto::{AgentKind, PermissionMode, TaskKind};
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
            title: "Draw a logo\nwith details".into(),
            created_at: 0,
            started_at: None,
            finished_at: None,
            session: None,
            fresh_reason: None,
            crew_role: None,
            crew_step: None,
            intent: None,
            phase: None,
            template: None,
            end_reason: None,
        }
    }

    #[test]
    fn what_is_told() {
        let mut told = Told::default();
        let state = UiState { tasks: vec![task(TaskState::Running)], ..UiState::default() };
        let done = notices(&state, &LinkEvent::Push(Push::Task(task(TaskState::Done))), &mut told);
        assert_eq!(done, [Notice { title: "Task done".into(), body: "Draw a logo (VectorCraft · Claude)".into() }]);
        assert_eq!(notices(&state, &LinkEvent::Push(Push::Task(task(TaskState::Failed))), &mut told)[0].title, "Task failed");
        assert!(notices(&state, &LinkEvent::Push(Push::Task(task(TaskState::Limited))), &mut told)[0].body.starts_with("Claude hit its limit"));
        // The same state again, or a state worth nothing: silence.
        assert!(notices(&state, &LinkEvent::Push(Push::Task(task(TaskState::Running))), &mut told).is_empty());
        assert!(notices(&state, &LinkEvent::Push(Push::Task(task(TaskState::Cancelled))), &mut told).is_empty());

        let approval = ApprovalRequest {
            id: 7,
            task_id: "t1".into(),
            subject: CraftApp::VectorCraft.into(),
            action: "file.close".into(),
            params: json!({"document": "secret-contract.svg"}),
            reason: Some("Closes secret-contract.svg".into()),
            created_at: 0,
        };
        let asked = notices(&state, &LinkEvent::Push(Push::Approval(approval.clone())), &mut told);
        assert_eq!(asked[0].body, "VectorCraft wants: file.close. Draw a logo (VectorCraft · Claude)");
        assert!(!asked[0].body.contains("secret"), "nothing of the document");
        // A hub tool that works without an app is named as people know it.
        let media = ApprovalRequest { subject: craftcrew_proto::subject::Subject::tool("media_run"), action: "cut.overwrite".into(), ..approval };
        let asked = notices(&state, &LinkEvent::Push(Push::Approval(media)), &mut told);
        assert_eq!(asked[0].body, "Media tools wants: cut.overwrite. Draw a logo (VectorCraft · Claude)");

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
                portable: None,
                platform: None,
                msi: None,
            }),
            state: UpdateState::UpdateAvailable,
            checked_at: None,
            error: None,
            cached: true,
            previous: None,
            source: craftcrew_proto::AppSource::Release,
            commit: None,
            build_log: None,
            whats_new: None,
        };
        let first = notices(&state, &LinkEvent::Updates(vec![update.clone()]), &mut told);
        assert_eq!(first[0].body, "VectorCraft 0.10.0 (installed 0.9.0); update it on the Updates screen.");
        assert!(notices(&state, &LinkEvent::Updates(vec![update.clone()]), &mut told).is_empty(), "once");

        // An update that brought commands to review: told once per version.
        let news: craftcrew_proto::ipc::WhatsNew = serde_json::from_value(json!({
            "app": "photocraft", "version": "0.15.1", "updated_at": 1,
            "summary": {"previous": "0.12.0", "added": ["a.delete", "b.load"], "removed": [], "changed": [], "suspicious": ["a.delete", "b.load"], "removed_documented": []},
            "unreviewed": [{"id": "a.delete", "label": null, "version": "0.15.1", "word": "delete"}, {"id": "b.load", "label": null, "version": "0.15.1", "word": "load"}]
        }))
        .unwrap();
        let photo = AppUpdate { app: CraftApp::PhotoCraft, state: UpdateState::UpToDate, whats_new: Some(news), ..update };
        let told_now = notices(&state, &LinkEvent::Updates(vec![photo.clone()]), &mut told);
        assert_eq!(
            told_now,
            [Notice {
                title: "New commands to review".into(),
                body: "PhotoCraft 0.15.1 brought 2 new commands an agent asks about until you review them on the Updates screen.".into()
            }]
        );
        assert!(notices(&state, &LinkEvent::Updates(vec![photo]), &mut told).is_empty(), "once");
    }
}
