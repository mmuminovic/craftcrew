//! History that does not grow for good: `craftcrew history prune` (and its dry run), the daily
//! cleanup when `[history]` says how long to keep things, the task list filtered and limited in
//! the daemon, and every task's approvals as one list.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::time::{Duration, Instant};

use common::Sandbox;
use craftcrew_core::db::{Db, now_ms};
use craftcrew_core::repo::{self, NewApproval, NewTask};
use craftcrew_ipc::Client;
use craftcrew_proto::history::PruneReport;
use craftcrew_proto::ipc::{ApprovalInfo, AuditRecord, TaskSummary};
use craftcrew_proto::{AgentKind, ApprovalDecision, CraftApp, PermissionMode, TaskKind, TaskState};
use serde_json::json;

const DAY_MS: i64 = 86_400_000;

fn db(s: &Sandbox) -> Db {
    Db::open(s.home().join("craftcrew.db")).unwrap()
}

fn new_task(kind: TaskKind, app: CraftApp) -> NewTask {
    NewTask {
        batch_id: None,
        kind,
        mode: None,
        apps: vec![app],
        agent: (kind == TaskKind::Agent).then_some(AgentKind::Claude),
        permission: PermissionMode::Standard,
        permission_source: None,
        prompt: "Draw a poster".into(),
        workdir: None,
        parent_task_id: None,
    }
}

/// An ended task made `days` days ago with `events` events of that age.
fn old_task(db: &Db, kind: TaskKind, days: i64, events: usize) -> String {
    let at = now_ms() - days * DAY_MS;
    db.transaction(|tx| {
        let t = repo::insert_task(tx, &new_task(kind, CraftApp::VectorCraft))?;
        repo::set_task_state(tx, &t.id, TaskState::Done)?;
        tx.execute("UPDATE tasks SET created_at = ?2, finished_at = ?2, final_text = 'Done.' WHERE id = ?1", (t.id.as_str(), at))?;
        for n in 0..events {
            let id = repo::insert_event(tx, &t.id, "text", &json!({"n": n, "text": "x".repeat(500)}))?;
            tx.execute("UPDATE events SET ts = ?2 WHERE id = ?1", (id, at))?;
        }
        Ok(t.id)
    })
    .unwrap()
}

fn events(db: &Db, task: &str) -> u64 {
    db.with(|c| repo::count_events(c, task)).unwrap()
}

fn client(s: &Sandbox) -> Client {
    let c = Client::connect(&s.socket()).unwrap().with_timeout(Duration::from_secs(60));
    c.hello("craftcrew-test").unwrap();
    c
}

#[test]
fn a_dry_run_says_what_would_go_and_prune_removes_it() {
    let s = Sandbox::new();
    s.ok(&["tasks"]);
    let db = db(&s);
    let old = old_task(&db, TaskKind::Agent, 40, 300);
    let fresh = old_task(&db, TaskKind::Agent, 2, 25);
    let commands: Vec<String> = (0..12).map(|_| old_task(&db, TaskKind::AppCommand, 40, 2)).collect();
    // A session with two old messages: the last keeps its steps.
    let session = db.with(|c| repo::insert_session(c, "Poster", &s.workspace().join("sessions"))).unwrap();
    let (first, last) = (old_task(&db, TaskKind::Agent, 50, 60), old_task(&db, TaskKind::Agent, 45, 70));
    db.transaction(|tx| {
        repo::set_task_crew_session(tx, &first, &session.id)?;
        repo::set_task_crew_session(tx, &last, &session.id)?;
        for n in 0..5 {
            repo::insert_audit(tx, "dangerous_run", Some(&old), &json!({"n": n}))?;
        }
        Ok(())
    })
    .unwrap();
    // Prompt files of the old task (old) and of the fresh one.
    let prompts = s.home().join("prompts");
    std::fs::create_dir_all(&prompts).unwrap();
    let long_ago = std::time::UNIX_EPOCH + Duration::from_millis(u64::try_from(now_ms() - 40 * DAY_MS).unwrap());
    for id in [&old, &fresh] {
        let path = prompts.join(format!("{id}.system.md"));
        std::fs::write(&path, "x".repeat(2000)).unwrap();
        if id == &old {
            std::fs::File::options().write(true).open(&path).unwrap().set_modified(long_ago).unwrap();
        }
    }
    let audit_before: Vec<AuditRecord> = client(&s).call("audit.list", &json!({})).unwrap();

    // The dry run prints what would go; nothing goes.
    let text = s.ok(&["history", "prune", "--older-than", "30", "--dry-run"]);
    assert!(text.starts_with("Older than 30 days (before "), "{text}");
    assert!(text.contains("), this would be removed:\n"), "{text}");
    assert!(text.contains("  384  steps of tasks (events), "), "300 + 60 + 12 × 2: {text}");
    assert!(text.contains("   12  app commands (tasks of one command, with their steps)\n"), "{text}");
    assert!(text.contains("    1  prompt files of ended tasks, 2.0 KB\n"), "{text}");
    assert!(text.contains("the steps of 1 task (a session's last message, or one that has not ended)"), "{text}");
    assert!(text.contains("Nothing was removed: this was a dry run."), "{text}");
    assert_eq!((events(&db, &old), events(&db, &first), events(&db, &commands[0])), (300, 60, 2));
    assert!(prompts.join(format!("{old}.system.md")).is_file());
    let dry: PruneReport = serde_json::from_str(&s.ok(&["history", "prune", "--older-than", "30", "--dry-run", "--json"])).unwrap();
    assert_eq!((dry.dry_run, dry.events, dry.app_commands, dry.prompt_files, dry.kept_tasks, dry.db_bytes_after), (true, 384, 12, 1, 1, None));
    // A longer time: less is old.
    let longer: PruneReport = serde_json::from_str(&s.ok(&["history", "prune", "--older-than", "48", "--dry-run", "--json"])).unwrap();
    assert_eq!((longer.events, longer.app_commands), (60, 0));

    // The real one: the database is smaller, and what must stay is there.
    let text = s.ok(&["history", "prune", "--older-than", "30"]);
    assert!(text.starts_with("Removed what was older than 30 days (before "), "{text}");
    assert!(text.contains("  384  steps of tasks (events)\n") && text.contains("The database went from "), "{text}");
    assert_eq!((events(&db, &old), events(&db, &first)), (0, 0));
    assert_eq!((events(&db, &last), events(&db, &fresh)), (70, 25), "a session's last message and what is new keep their steps");
    for id in &commands {
        assert!(db.with(|c| repo::get_task(c, id)).unwrap().is_none());
    }
    assert_eq!(db.with(|c| repo::get_task(c, &old)).unwrap().unwrap().final_text.as_deref(), Some("Done."));
    assert!(!prompts.join(format!("{old}.system.md")).exists() && prompts.join(format!("{fresh}.system.md")).is_file());
    let audit_after: Vec<AuditRecord> = client(&s).call("audit.list", &json!({})).unwrap();
    assert_eq!(audit_after.len(), audit_before.len());
    assert_eq!(audit_after.iter().filter(|a| a.action == "dangerous_run").count(), 5);
    // The task is still shown, with its answer.
    assert!(s.ok(&["show", &old]).contains("Done."));
    // Once more: nothing is left.
    let again = s.ok(&["history", "prune", "--older-than", "30"]);
    assert!(again.starts_with("Nothing is older than 30 days (before "), "{again}");

    // The number of days is needed and at least 1: a usage error, exit code 2.
    for args in [&["history", "prune"][..], &["history", "prune", "--older-than", "0"], &["history", "prune", "--older-than", "soon"]] {
        let out = s.craftcrew(args);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {out:?}");
    }
    assert!(String::from_utf8_lossy(&s.craftcrew(&["history"]).stderr).contains("prune"));
}

#[test]
fn the_daemon_cleans_up_by_itself_only_when_the_settings_say_so() {
    let s = Sandbox::new();
    s.ok(&["tasks"]);
    let db = db(&s);
    let old = old_task(&db, TaskKind::Agent, 40, 50);
    let marker = s.home().join("cache/history-pruned");
    // The default keeps everything: a daemon that starts with old rows leaves them.
    s.ok(&["daemon", "--stop"]);
    s.ok(&["tasks"]);
    std::thread::sleep(Duration::from_millis(1500));
    assert_eq!(events(&db, &old), 50);
    assert!(!marker.exists());

    // With a number of days it cleans up when it starts, and notes when.
    s.ok(&["config", "set", "history.keep_events_days", "30"]);
    s.ok(&["daemon", "--stop"]);
    s.ok(&["tasks"]);
    let started = Instant::now();
    while events(&db, &old) > 0 {
        assert!(started.elapsed() < Duration::from_secs(20), "the daily cleanup did not run");
        std::thread::sleep(Duration::from_millis(50));
    }
    let noted: i64 = std::fs::read_to_string(&marker).unwrap().trim().parse().unwrap();
    assert!((now_ms() - noted).abs() < 60_000);
    let log = std::fs::read_to_string(s.home().join("logs/daemon.log")).unwrap();
    assert!(log.contains("history: removed 50 events, 0 app commands"), "{log}");

    // Once a day: a restart an hour later does not do it again.
    let later = old_task(&db, TaskKind::Agent, 40, 7);
    s.ok(&["daemon", "--stop"]);
    s.ok(&["tasks"]);
    std::thread::sleep(Duration::from_millis(1500));
    assert_eq!(events(&db, &later), 7);
    // A day later it does.
    std::fs::write(&marker, (now_ms() - DAY_MS - 1000).to_string()).unwrap();
    s.ok(&["daemon", "--stop"]);
    s.ok(&["tasks"]);
    let started = Instant::now();
    while events(&db, &later) > 0 {
        assert!(started.elapsed() < Duration::from_secs(20), "the cleanup of the next day did not run");
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn the_task_list_is_filtered_in_the_daemon_and_approvals_are_one_list() {
    let s = Sandbox::new();
    s.ok(&["tasks"]);
    let db = db(&s);
    let (photos, vector) = db
        .transaction(|tx| {
            let mut photos = Vec::new();
            for n in 0..4_i64 {
                let t = repo::insert_task(tx, &NewTask { batch_id: Some("shoot1".into()), ..new_task(TaskKind::Agent, CraftApp::PhotoCraft) })?;
                repo::set_task_state(tx, &t.id, TaskState::Done)?;
                tx.execute("UPDATE tasks SET created_at = ?2 WHERE id = ?1", (t.id.as_str(), n))?;
                photos.push(t.id);
            }
            let mut vector = String::new();
            for n in 0..150_i64 {
                let t = repo::insert_task(tx, &NewTask { batch_id: Some("logos9".into()), ..new_task(TaskKind::Agent, CraftApp::VectorCraft) })?;
                repo::set_task_state(tx, &t.id, TaskState::Done)?;
                tx.execute("UPDATE tasks SET created_at = ?2 WHERE id = ?1", (t.id.as_str(), 1000 + n))?;
                vector = t.id;
            }
            Ok((photos, vector))
        })
        .unwrap();
    let c = client(&s);
    let ids = |params: serde_json::Value| -> Vec<String> {
        c.call::<_, Vec<TaskSummary>>("tasks.list", &params).unwrap().into_iter().map(|t| t.id).collect()
    };
    // The app's tasks are found though 150 newer ones are of another app, newest first.
    assert_eq!(ids(json!({"app": "photocraft", "limit": 3})), [photos[3].as_str(), photos[2].as_str(), photos[1].as_str()]);
    assert_eq!(ids(json!({"app": "photocraft"})).len(), 4);
    assert_eq!(ids(json!({"batch": "shoot"})).len(), 4);
    assert_eq!(ids(json!({"batch": "logos9", "limit": 2})).len(), 2);
    assert_eq!(ids(json!({"state": "done", "app": "vectorcraft", "limit": 1})), [vector.as_str()]);
    assert_eq!(ids(json!({"state": "failed"})).len(), 0);
    // Without a limit: a hundred, as before.
    assert_eq!(ids(json!({})).len(), 100);
    // The CLI asks the same.
    let listed: Vec<TaskSummary> = serde_json::from_str(&s.ok(&["tasks", "--app", "photocraft", "--json"])).unwrap();
    assert_eq!(listed.len(), 4);

    // Approvals of every task, answered or not, oldest first.
    let approval = |task: &str, action: &str| NewApproval {
        task_id: task.to_owned(),
        subject: craftcrew_proto::subject::Subject::App(CraftApp::VectorCraft),
        action: action.into(),
        params: json!({}),
        reason: None,
    };
    let made: Vec<i64> = db
        .transaction(|tx| {
            let a = repo::insert_approval(tx, &approval(&vector, "app.quit"))?.id;
            let b = repo::insert_approval(tx, &approval(&photos[0], "file.close"))?.id;
            let c = repo::insert_approval(tx, &approval(&vector, "file.export"))?.id;
            repo::decide_approval(tx, b, ApprovalDecision::Denied)?;
            Ok(vec![a, b, c])
        })
        .unwrap();
    let all: Vec<ApprovalInfo> = c.call("approvals.list", &json!({"all": true})).unwrap();
    assert_eq!(all.iter().map(|a| a.id).collect::<Vec<_>>(), made);
    assert_eq!(all[1].decision, Some(ApprovalDecision::Denied));
    let waiting: Vec<ApprovalInfo> = c.call("approvals.list", &json!({})).unwrap();
    assert_eq!(waiting.iter().map(|a| a.id).collect::<Vec<_>>(), [made[0], made[2]]);
    let text = s.ok(&["approvals", "--all"]);
    assert!(text.contains("app.quit") && text.contains("file.close") && text.contains("file.export"), "{text}");
}
