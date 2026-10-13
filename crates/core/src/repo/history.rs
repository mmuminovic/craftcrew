//! The history of tasks: a page of the ones matching filters (and how many match in all), and
//! the numbers since a moment.

use std::collections::BTreeMap;

use craftcrew_proto::ipc::TaskStats;
use craftcrew_proto::{AgentKind, CraftApp, PermissionMode, TaskState};
use rusqlite::{Connection, params, params_from_iter};

use super::tasks::{COLUMNS, Task, from_row};
use crate::db::DbError;

/// Most rows one page may hold.
pub const MAX_PAGE: u32 = 200;

/// Which tasks: every filter that is set must hold.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TaskQuery {
    pub app: Option<CraftApp>,
    pub agent: Option<AgentKind>,
    pub state: Option<TaskState>,
    pub permission: Option<PermissionMode>,
    /// Created at or after (unix ms).
    pub since: Option<i64>,
    /// Created before (unix ms).
    pub until: Option<i64>,
    /// In the prompt (any case of ASCII letters).
    pub text: Option<String>,
    pub offset: u32,
    /// 0: [`MAX_PAGE`].
    pub limit: u32,
}

/// `text` for `LIKE … ESCAPE '\'`: its own `%`, `_` and `\` mean themselves.
fn like(text: &str) -> String {
    let escaped: String = text.chars().flat_map(|c| if matches!(c, '%' | '_' | '\\') { vec!['\\', c] } else { vec![c] }).collect();
    format!("%{escaped}%")
}

/// The matching tasks, newest first, one page of them, and how many match in all.
pub fn search_tasks(conn: &Connection, q: &TaskQuery) -> Result<(u64, Vec<Task>), DbError> {
    let mut filter = String::from(" WHERE 1 = 1");
    let mut args: Vec<rusqlite::types::Value> = Vec::new();
    if let Some(app) = q.app {
        filter.push_str(" AND apps_json LIKE ?");
        args.push(format!("%\"{}\"%", app.as_str()).into());
    }
    if let Some(agent) = q.agent {
        filter.push_str(" AND agent = ?");
        args.push(agent.as_str().to_owned().into());
    }
    if let Some(state) = q.state {
        filter.push_str(" AND state = ?");
        args.push(state.as_str().to_owned().into());
    }
    if let Some(permission) = q.permission {
        filter.push_str(" AND permission = ?");
        args.push(permission.as_str().to_owned().into());
    }
    if let Some(since) = q.since {
        filter.push_str(" AND created_at >= ?");
        args.push(since.into());
    }
    if let Some(until) = q.until {
        filter.push_str(" AND created_at < ?");
        args.push(until.into());
    }
    if let Some(text) = q.text.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
        filter.push_str(" AND prompt LIKE ? ESCAPE '\\'");
        args.push(like(text).into());
    }
    let total: i64 = conn.prepare(&format!("SELECT COUNT(*) FROM tasks{filter}"))?.query_row(params_from_iter(args.iter()), |r| r.get(0))?;
    let limit = if q.limit == 0 { MAX_PAGE } else { q.limit.min(MAX_PAGE) };
    let sql = format!("SELECT {COLUMNS} FROM tasks{filter} ORDER BY created_at DESC, rowid DESC LIMIT ? OFFSET ?");
    args.push(i64::from(limit).into());
    args.push(i64::from(q.offset).into());
    let tasks = conn.prepare(&sql)?.query_map(params_from_iter(args), from_row)?.collect::<Result<_, _>>()?;
    Ok((u64::try_from(total).unwrap_or_default(), tasks))
}

/// The counts, most first (a tie keeps the key order).
fn most_first<K: Ord>(m: BTreeMap<K, u32>) -> Vec<(K, u32)> {
    let mut v: Vec<(K, u32)> = m.into_iter().collect();
    v.sort_by_key(|a| std::cmp::Reverse(a.1));
    v
}

/// The numbers of the tasks created since `since`, and the subscription limits hit since then.
pub fn task_stats(conn: &Connection, since: i64) -> Result<TaskStats, DbError> {
    let tasks: Vec<Task> = conn
        .prepare(&format!("SELECT {COLUMNS} FROM tasks WHERE created_at >= ?1"))?
        .query_map(params![since], from_row)?
        .collect::<Result<_, _>>()?;
    let mut stats = TaskStats { since, ..TaskStats::default() };
    let (mut by_agent, mut by_app): (BTreeMap<AgentKind, u32>, BTreeMap<CraftApp, u32>) = (BTreeMap::new(), BTreeMap::new());
    for t in &tasks {
        stats.total += 1;
        match t.state {
            TaskState::Done => stats.done += 1,
            TaskState::Failed => stats.failed += 1,
            TaskState::Cancelled => stats.cancelled += 1,
            _ => stats.active += 1,
        }
        if let Some(agent) = t.agent {
            *by_agent.entry(agent).or_default() += 1;
        }
        for app in &t.apps {
            *by_app.entry(*app).or_default() += 1;
        }
    }
    stats.by_agent = most_first(by_agent);
    stats.by_app = most_first(by_app);
    let hits: i64 = conn.prepare("SELECT COUNT(*) FROM events WHERE type = 'limit_reached' AND ts >= ?1")?.query_row(params![since], |r| r.get(0))?;
    stats.limit_hits = u32::try_from(hits).unwrap_or(u32::MAX);
    Ok(stats)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use serde_json::json;

    use super::*;
    use crate::repo::testing::temp_db;
    use crate::repo::{NewTask, insert_event, insert_task, set_task_state};

    fn task(c: &Connection, prompt: &str, app: CraftApp, agent: AgentKind, permission: PermissionMode) -> String {
        let new = NewTask {
            batch_id: None,
            kind: craftcrew_proto::TaskKind::Agent,
            mode: None,
            apps: vec![app],
            agent: Some(agent),
            permission,
            permission_source: None,
            prompt: prompt.into(),
            workdir: None,
            parent_task_id: None,
        };
        insert_task(c, &new).unwrap().id
    }

    #[test]
    fn filters_text_and_pages() {
        let (_tmp, db) = temp_db();
        db.with(|c| {
            let a = task(c, "Draw a logo 100%", CraftApp::VectorCraft, AgentKind::Claude, PermissionMode::Standard);
            let b = task(c, "Boost the contrast", CraftApp::PhotoCraft, AgentKind::Codex, PermissionMode::Dangerous);
            let _ = task(c, "Draw a poster", CraftApp::VectorCraft, AgentKind::Codex, PermissionMode::Read);
            set_task_state(c, &a, TaskState::Done)?;
            set_task_state(c, &b, TaskState::Failed)?;
            let ids = |q: TaskQuery| search_tasks(c, &q).map(|(n, t)| (n, t.into_iter().map(|t| t.prompt).collect::<Vec<_>>()));
            assert_eq!(ids(TaskQuery::default())?.0, 3);
            assert_eq!(ids(TaskQuery { app: Some(CraftApp::VectorCraft), ..Default::default() })?.1, ["Draw a poster", "Draw a logo 100%"]);
            assert_eq!(
                ids(TaskQuery { agent: Some(AgentKind::Codex), state: Some(TaskState::Failed), ..Default::default() })?.1,
                ["Boost the contrast"]
            );
            assert_eq!(ids(TaskQuery { permission: Some(PermissionMode::Dangerous), ..Default::default() })?.1, ["Boost the contrast"]);
            assert_eq!(ids(TaskQuery { text: Some("draw".into()), ..Default::default() })?.1.len(), 2, "any case");
            assert_eq!(ids(TaskQuery { text: Some("100%".into()), ..Default::default() })?.1, ["Draw a logo 100%"]);
            assert_eq!(ids(TaskQuery { text: Some("_".into()), ..Default::default() })?.0, 0, "`_` is itself");
            // Pages: newest first, the total stays.
            let (total, page) = ids(TaskQuery { limit: 2, offset: 2, ..Default::default() })?;
            assert_eq!((total, page), (3, vec!["Draw a logo 100%".to_owned()]));
            assert_eq!(ids(TaskQuery { since: Some(i64::MAX), ..Default::default() })?.0, 0);
            assert_eq!(ids(TaskQuery { until: Some(0), ..Default::default() })?.0, 0);
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn stats_by_agent_app_and_limits() {
        let (_tmp, db) = temp_db();
        db.with(|c| {
            let a = task(c, "a", CraftApp::VectorCraft, AgentKind::Claude, PermissionMode::Standard);
            let b = task(c, "b", CraftApp::VectorCraft, AgentKind::Claude, PermissionMode::Standard);
            let d = task(c, "d", CraftApp::PhotoCraft, AgentKind::Codex, PermissionMode::Standard);
            set_task_state(c, &a, TaskState::Done)?;
            set_task_state(c, &b, TaskState::Done)?;
            set_task_state(c, &d, TaskState::Failed)?;
            insert_event(c, &d, "limit_reached", &json!({"type": "limit_reached", "resets_at_ms": null, "raw": "limit"}))?;
            let s = task_stats(c, 0)?;
            assert_eq!((s.total, s.done, s.failed, s.active, s.limit_hits), (3, 2, 1, 0, 1));
            assert_eq!(s.by_agent, [(AgentKind::Claude, 2), (AgentKind::Codex, 1)]);
            assert_eq!(s.by_app, [(CraftApp::VectorCraft, 2), (CraftApp::PhotoCraft, 1)]);
            assert_eq!(s.success_percent(), Some(67));
            assert_eq!(task_stats(c, i64::MAX)?, TaskStats { since: i64::MAX, ..TaskStats::default() });
            Ok(())
        })
        .unwrap();
    }
}
