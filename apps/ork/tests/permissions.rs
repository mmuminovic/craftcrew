// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Pravila).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use common::Sandbox;
use orkestar_core::db::Db;
use orkestar_core::permissions::record_dangerous_run;
use orkestar_core::repo::{NewTask, insert_audit, insert_task};
use orkestar_proto::ipc::{AuditRecord, ResolvedPermission};
use orkestar_proto::{AgentKind, CraftApp, PermissionMode, PermissionSource, TaskKind};
use serde_json::json;

fn resolve(s: &Sandbox, args: &[&str]) -> ResolvedPermission {
    let mut all = vec!["permissions", "--json"];
    all.extend_from_slice(args);
    serde_json::from_str(&s.ok(&all)).unwrap()
}

#[test]
fn dangerous_can_be_chosen_everywhere() {
    let s = Sandbox::new();
    // Global default.
    let r = resolve(&s, &["--app", "vectorcraft"]);
    assert_eq!((r.mode, r.source), (PermissionMode::Standard, PermissionSource::Global));
    assert_eq!(s.ok(&["config", "set", "default_permission", "dangerous"]), "default_permission = dangerous\n");
    assert_eq!((resolve(&s, &[]).mode, resolve(&s, &[]).source), (PermissionMode::Dangerous, PermissionSource::Global));
    s.ok(&["config", "set", "default_permission", "standard"]);

    // Per app.
    assert_eq!(s.ok(&["config", "set", "apps.vectorcraft.default_permission", "dangerous"]), "apps.vectorcraft.default_permission = dangerous\n");
    assert!(s.config().contains("[apps.vectorcraft]\n"), "{}", s.config());
    let r = resolve(&s, &["--app", "vectorcraft", "--app", "photocraft"]);
    // The agent works in both apps: the strictest of their defaults; each app keeps its own in the hub.
    assert_eq!((r.mode, r.source), (PermissionMode::Standard, PermissionSource::Global));
    assert_eq!(
        r.apps.iter().map(|a| (a.app, a.mode, a.source)).collect::<Vec<_>>(),
        [
            (CraftApp::VectorCraft, PermissionMode::Dangerous, PermissionSource::AppDefault),
            (CraftApp::PhotoCraft, PermissionMode::Standard, PermissionSource::Global),
        ]
    );
    let r = resolve(&s, &["--app", "vectorcraft"]);
    assert_eq!((r.mode, r.source), (PermissionMode::Dangerous, PermissionSource::AppDefault));

    // For one task, over everything else.
    for flag in [&["--dangerously-skip-permissions"][..], &["--yolo"], &["--permissions", "dangerous"]] {
        let mut args = vec!["--app", "photocraft"];
        args.extend_from_slice(flag);
        let r = resolve(&s, &args);
        assert_eq!((r.mode, r.source), (PermissionMode::Dangerous, PermissionSource::Explicit), "{flag:?}");
        assert_eq!(r.apps[0].mode, PermissionMode::Dangerous);
    }
    let r = resolve(&s, &["--app", "vectorcraft", "--read-only"]);
    assert_eq!((r.mode, r.apps[0].mode), (PermissionMode::Read, PermissionMode::Read));

    let text = s.ok(&["permissions", "--app", "vectorcraft"]);
    assert!(text.starts_with("Režim: Dangerously skip permissions (dangerous) — podrazumevano za aplikaciju\n"), "{text}");
    assert!(text.contains("⚠ Dangerously skip permissions: agent radi u aplikacijama bez ikakvog pitanja"), "{text}");
}

#[test]
fn contradicting_flags_are_refused() {
    let s = Sandbox::new();
    for args in [&["permissions", "--yolo", "--read-only"][..], &["permissions", "--permissions", "auto", "--dangerously-skip-permissions"]] {
        let out = s.ork(args);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {out:?}");
        assert!(String::from_utf8_lossy(&out.stderr).contains("cannot be used with"), "{out:?}");
    }
    let help = s.ok(&["permissions", "--help"]);
    assert!(help.contains("--dangerously-skip-permissions") && help.contains("[alias: --yolo]"), "{help}");
}

#[test]
fn the_audit_shows_dangerous_runs() {
    let s = Sandbox::new();
    assert_eq!(s.ok(&["audit"]), "Audit je prazan.\n");
    assert_eq!(s.ok(&["audit", "--dangerous"]), "Nema pokretanja u režimu Dangerously skip permissions.\n");

    // What the runner does when a task starts (`ork run` comes later).
    let db = Db::open(s.home().join("orkestar.db")).unwrap();
    let task_id = db
        .with(|c| {
            insert_audit(c, "install", None, &json!({"app": "photocraft", "from": null, "to": "0.7.0", "result": "ok"}))?;
            let task = insert_task(
                c,
                &NewTask {
                    batch_id: None,
                    kind: TaskKind::Agent,
                    mode: None,
                    apps: vec![CraftApp::VectorCraft, CraftApp::PhotoCraft],
                    agent: Some(AgentKind::Claude),
                    permission: PermissionMode::Dangerous,
                    permission_source: Some("explicit".into()),
                    prompt: "Nacrtaj logo".into(),
                    workdir: None,
                    parent_task_id: None,
                },
            )?;
            record_dangerous_run(c, &task)?;
            Ok(task.id)
        })
        .unwrap();

    let all = s.ok(&["audit"]);
    let lines: Vec<&str> = all.lines().collect();
    assert_eq!(lines.len(), 3, "{all}");
    assert!(lines[0].starts_with("vreme (UTC)") && lines[0].contains("radnja") && lines[0].ends_with("šta"), "{all}");
    let words: Vec<&str> = lines[1].split_whitespace().collect();
    assert_eq!(words.get(2..5), Some(&["dangerous_run", task_id.as_str(), "claude"][..]), "{all}");
    assert!(lines[1].ends_with("claude · vectorcraft, photocraft · izabrano za zadatak"), "{all}");
    assert!(lines[2].contains("install") && lines[2].ends_with("photocraft — → 0.7.0 (ok)"), "{all}");

    let dangerous = s.ok(&["audit", "--dangerous"]);
    assert_eq!(dangerous.lines().count(), 2, "{dangerous}");
    assert!(!dangerous.contains("install"));

    let records: Vec<AuditRecord> = serde_json::from_str(&s.ok(&["audit", "--dangerous", "--json"])).unwrap();
    assert_eq!(records.len(), 1);
    assert_eq!((records[0].action.as_str(), records[0].task_id.as_deref()), ("dangerous_run", Some(task_id.as_str())));
    assert_eq!(records[0].details, json!({"kind": "agent", "agent": "claude", "apps": ["vectorcraft", "photocraft"], "source": "explicit"}));
    assert_eq!(s.ok(&["audit", "--limit", "1"]).lines().count(), 2);
}
