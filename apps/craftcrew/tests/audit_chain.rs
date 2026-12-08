//! The audit end to end: a changed permission setting is in it with who changed it, records
//! from before the chain are still read, and `craftcrew audit --verify` names the place where
//! a record was removed around CraftCrew.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use common::Sandbox;
use craftcrew_core::db::Db;
use serde_json::{Value, json};

fn db(s: &Sandbox) -> Db {
    Db::open(s.home().join("craftcrew.db")).unwrap()
}

fn stderr(out: &std::process::Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn a_changed_permission_setting_is_in_the_audit_and_a_removed_record_shows() {
    let s = Sandbox::new();
    assert_eq!(s.ok(&["audit", "--verify"]), "The audit is empty.\n");
    // A record as CraftCrew wrote them before records were chained: no hash.
    db(&s)
        .with(|c| {
            c.execute(
                "INSERT INTO audit (ts, action, details_json) VALUES (1000, 'install', '{\"app\":\"photocraft\",\"from\":null,\"to\":\"0.7.0\",\"result\":\"ok\"}')",
                (),
            )?;
            Ok(())
        })
        .unwrap();
    assert_eq!(
        s.ok(&["audit", "--verify"]),
        "The audit has 1 record from before records were chained: nothing to check yet. The next record covers them.\n"
    );

    // Four changes of what agents may do without asking; another kind of setting is not one.
    s.ok(&["config", "set", "default_permission", "auto"]);
    s.ok(&["config", "set", "apps.photocraft.default_permission", "dangerous"]);
    s.ok(&["config", "set", "confirm_dangerous", "false"]);
    s.ok(&["config", "set", "default_permission", "dangerous"]);
    s.ok(&["config", "set", "approval_timeout_s", "30"]);
    let shown = s.ok(&["audit"]);
    let lines: Vec<&str> = shown.lines().collect();
    assert_eq!(lines.len(), 6, "{shown}");
    for (line, what) in [
        (1, "default_permission: auto → dangerous · by craftcrew"),
        (2, "confirm_dangerous: true → false · by craftcrew"),
        (3, "apps.photocraft.default_permission: not set → dangerous · by craftcrew"),
        (4, "default_permission: standard → auto · by craftcrew"),
    ] {
        assert!(lines[line].contains("permission_setting") && lines[line].ends_with(what), "{shown}");
    }
    // The old record is read as before.
    assert!(lines[5].contains("install") && lines[5].ends_with("photocraft — → 0.7.0 (ok)"), "{shown}");

    assert_eq!(
        s.ok(&["audit", "--verify"]),
        "The audit is whole: 4 records, each following the one before it; the first of them covers the 1 record from before records were chained.\n"
    );
    let whole: Value = serde_json::from_str(&s.ok(&["audit", "--verify", "--json"])).unwrap();
    assert_eq!(whole, json!({"rows": 5, "chained": 4, "broken": null}));

    // Someone removes the guards and then the record of the app set to Dangerous mode.
    db(&s)
        .with(|c| {
            let e = c.execute("DELETE FROM audit WHERE id = 3", ()).unwrap_err().to_string();
            assert!(e.contains("the audit is append-only: a row cannot be deleted"), "{e}");
            c.execute_batch("DROP TRIGGER audit_no_delete; DROP TRIGGER audit_no_update;")?;
            assert_eq!(c.execute("DELETE FROM audit WHERE id = 3", ())?, 1);
            Ok(())
        })
        .unwrap();
    let out = s.craftcrew(&["audit", "--verify"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(
        stderr(&out).contains(
            "the audit was changed around CraftCrew: row #4 does not follow row #2: a row between them was removed, or row #2 was replaced. \
             The records that are there can still be read (`craftcrew audit`)"
        ),
        "{out:?}"
    );
    assert!(out.stdout.is_empty(), "{out:?}");
    // For a script: one document that says where, and the same exit code.
    let out = s.craftcrew(&["audit", "--verify", "--json"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    let broken: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!((broken["rows"].as_u64(), broken["broken"]["row"].as_u64()), (Some(4), Some(4)), "{broken}");
    // What is left is still listed, the old record too.
    let left = s.ok(&["audit"]);
    assert_eq!(left.lines().count(), 5, "{left}");
    assert!(left.contains("install") && !left.contains("apps.photocraft.default_permission"), "{left}");

    // The newest records removed: the rest still follows, and the end is not where it was.
    db(&s).with(|c| Ok(c.execute("DELETE FROM audit WHERE id >= 4", ())?)).unwrap();
    let out = s.craftcrew(&["audit", "--verify"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(stderr(&out).contains("the audit ended with row #5 and now ends with row #2: its newest rows were removed"), "{out:?}");
    assert!(s.ok(&["audit", "--help"]).contains("--verify"));
    // `--verify` checks the whole audit, not a part of it.
    assert_eq!(s.craftcrew(&["audit", "--verify", "--dangerous"]).status.code(), Some(2));
}
