//! Which permission mode a task runs in, and the record every dangerous run leaves.
//!
//! The mode is chosen, strongest first: explicitly for the task (`--permissions`,
//! `--dangerously-skip-permissions` / `--yolo`, the prompt bar) > the recipe step's own >
//! `[apps.<app>].default_permission` > the global `default_permission`. "Dangerously skip
//! permissions" can be chosen at every level; it is never locked, only marked
//! ([`danger_banner`]) and written to the audit log ([`record_dangerous_run`]).

use orkestar_proto::{CraftApp, PermissionMode, PermissionSource};
use rusqlite::Connection;
use serde_json::json;

use crate::config::Config;
use crate::db::DbError;
use crate::repo::{Task, insert_audit};

/// The audit action of a run in dangerous mode.
pub const DANGEROUS_RUN: &str = "dangerous_run";

/// The mode for a task on `apps`, and where it came from.
///
/// Without a choice for the task or the recipe step, each app's own default applies (the global
/// one for an app without its own). When the task's apps differ, the strictest wins (`read` <
/// `standard` < `auto` < `dangerous`): an app set to "dangerous" never makes an agent dangerous
/// in another app.
pub fn resolve_permission(
    explicit: Option<PermissionMode>,
    recipe_step: Option<PermissionMode>,
    apps: &[CraftApp],
    config: &Config,
) -> (PermissionMode, PermissionSource) {
    if let Some(mode) = explicit {
        return (mode, PermissionSource::Explicit);
    }
    if let Some(mode) = recipe_step {
        return (mode, PermissionSource::RecipeStep);
    }
    let global = (config.default_permission, PermissionSource::Global);
    // Each app's own mode (its default, else the global one); on a tie the global one is named.
    apps.iter()
        .map(|app| config.apps.get(app).and_then(|a| a.default_permission).map_or(global, |mode| (mode, PermissionSource::AppDefault)))
        .min_by_key(|(mode, source)| (*mode, *source == PermissionSource::AppDefault))
        .unwrap_or(global)
}

/// Append a `dangerous_run` record for `task` (task, agent, apps, where the mode came from) when
/// it runs in dangerous mode; `None` otherwise. Call it every time such a task starts.
pub fn record_dangerous_run(conn: &Connection, task: &Task) -> Result<Option<i64>, DbError> {
    if !task.permission.is_dangerous() {
        return Ok(None);
    }
    let details = json!({
        "kind": task.kind,
        "agent": task.agent,
        "apps": task.apps,
        "source": task.permission_source,
    });
    insert_audit(conn, DANGEROUS_RUN, Some(&task.id), &details).map(Some)
}

/// The red line shown while tasks run in dangerous mode: `None` when none does.
pub fn danger_banner(tasks: &[Task]) -> Option<String> {
    danger_line(tasks.iter().filter(|t| t.permission.is_dangerous() && !t.state.is_terminal()).count())
}

/// The red line for `n` tasks running in dangerous mode; `None` for none.
pub fn danger_line(n: usize) -> Option<String> {
    (n > 0).then(|| format!("⚠ {}: agent radi u aplikacijama bez ikakvog pitanja ({})", PermissionMode::Dangerous.label_sr(), tasks_count(n)))
}

/// `1 zadatak`, `3 zadatka`, `5 zadataka`, `21 zadatak`.
fn tasks_count(n: usize) -> String {
    let form = match (n % 10, n % 100) {
        (_, 11..=14) => "zadataka",
        (1, _) => "zadatak",
        (2..=4, _) => "zadatka",
        _ => "zadataka",
    };
    format!("{n} {form}")
}

#[cfg(test)]
mod tests {
    use orkestar_proto::{AgentKind, TaskKind, TaskState};

    use super::*;
    use crate::config::AppConfig;
    use crate::repo::testing::temp_db;
    use crate::repo::{NewTask, insert_task, list_audit, set_task_state};

    use CraftApp::{LightCraft, PhotoCraft, VectorCraft};
    use PermissionMode::{Auto, Dangerous, Read, Standard};
    use PermissionSource::{AppDefault, Explicit, Global, RecipeStep};

    fn config(global: PermissionMode, apps: &[(CraftApp, PermissionMode)]) -> Config {
        let mut c = Config { default_permission: global, ..Config::default() };
        for (app, mode) in apps {
            c.apps.insert(*app, AppConfig { default_permission: Some(*mode), ..AppConfig::default() });
        }
        c
    }

    #[test]
    fn explicit_beats_recipe_step_beats_app_beats_global() {
        let c = config(Standard, &[(VectorCraft, Dangerous)]);
        let vc = [VectorCraft];
        assert_eq!(resolve_permission(Some(Read), Some(Auto), &vc, &c), (Read, Explicit));
        assert_eq!(resolve_permission(None, Some(Auto), &vc, &c), (Auto, RecipeStep));
        assert_eq!(resolve_permission(None, None, &vc, &c), (Dangerous, AppDefault));
        assert_eq!(resolve_permission(None, None, &[PhotoCraft], &c), (Standard, Global));
        assert_eq!(resolve_permission(None, None, &[], &c), (Standard, Global));
        // Dangerous can be chosen at every level.
        assert_eq!(resolve_permission(Some(Dangerous), None, &[PhotoCraft], &config(Read, &[])), (Dangerous, Explicit));
        assert_eq!(resolve_permission(None, Some(Dangerous), &[], &c), (Dangerous, RecipeStep));
        assert_eq!(resolve_permission(None, None, &[], &config(Dangerous, &[])), (Dangerous, Global));
    }

    #[test]
    fn different_app_defaults_take_the_strictest() {
        let c = config(Standard, &[(VectorCraft, Dangerous), (PhotoCraft, Auto)]);
        assert_eq!(resolve_permission(None, None, &[VectorCraft, PhotoCraft], &c), (Auto, AppDefault));
        // An app without its own default has the global one.
        assert_eq!(resolve_permission(None, None, &[VectorCraft, LightCraft], &c), (Standard, Global));
        let read_global = config(Read, &[(VectorCraft, Read)]);
        assert_eq!(resolve_permission(None, None, &[VectorCraft, LightCraft], &read_global), (Read, Global), "a tie names the global one");
    }

    fn task(permission: PermissionMode, source: PermissionSource) -> NewTask {
        NewTask {
            batch_id: None,
            kind: TaskKind::Agent,
            mode: None,
            apps: vec![VectorCraft, PhotoCraft],
            agent: Some(AgentKind::Codex),
            permission,
            permission_source: Some(source.as_str().to_owned()),
            prompt: "Nacrtaj logo".into(),
            workdir: None,
            parent_task_id: None,
        }
    }

    #[test]
    fn every_dangerous_run_is_recorded() {
        let (_tmp, db) = temp_db();
        db.with(|c| {
            let safe = insert_task(c, &task(Standard, Global))?;
            assert_eq!(record_dangerous_run(c, &safe)?, None);
            let yolo = insert_task(c, &task(Dangerous, Explicit))?;
            assert!(record_dangerous_run(c, &yolo)?.is_some());
            // A second run of the same task (resumed) is a second record.
            assert!(record_dangerous_run(c, &yolo)?.is_some());
            let records = list_audit(c, Some(DANGEROUS_RUN), None)?;
            assert_eq!(records.len(), 2);
            assert_eq!(records[0].task_id.as_deref(), Some(yolo.id.as_str()));
            assert_eq!(records[0].details, json!({"kind": "agent", "agent": "codex", "apps": ["vectorcraft", "photocraft"], "source": "explicit"}));
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn the_banner_counts_running_dangerous_tasks() {
        let (_tmp, db) = temp_db();
        db.with(|c| {
            let mut tasks = Vec::new();
            for mode in [Dangerous, Dangerous, Standard] {
                tasks.push(insert_task(c, &task(mode, Explicit))?);
            }
            let banner = danger_banner(&tasks);
            assert_eq!(banner.as_deref(), Some("⚠ Dangerously skip permissions: agent radi u aplikacijama bez ikakvog pitanja (2 zadatka)"));
            set_task_state(c, &tasks[0].id, TaskState::Done)?;
            tasks[0].state = TaskState::Done;
            assert_eq!(
                danger_banner(&tasks).as_deref(),
                Some("⚠ Dangerously skip permissions: agent radi u aplikacijama bez ikakvog pitanja (1 zadatak)")
            );
            tasks[1].state = TaskState::Cancelled;
            assert_eq!(danger_banner(&tasks), None);
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn serbian_counts() {
        assert_eq!(
            [1, 2, 4, 5, 11, 12, 21, 22, 25, 111].map(tasks_count),
            [
                "1 zadatak",
                "2 zadatka",
                "4 zadatka",
                "5 zadataka",
                "11 zadataka",
                "12 zadataka",
                "21 zadatak",
                "22 zadatka",
                "25 zadataka",
                "111 zadataka"
            ]
        );
    }
}
