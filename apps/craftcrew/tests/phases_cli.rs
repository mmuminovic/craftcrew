//! Work in phases from the terminal: `craftcrew session send --plan-first [--auto-accept]
//! [--auto-next] [--wait]`, `session phases [--json]`, `session decide … [--comment] [--wait]`,
//! `session next [--wait]`, `session auto` and `session cancel-project`, against the daemon with
//! `fake-agent` answering each run with the next fixture.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use common::{claude_run, plan_answer, plan_phase, report_answer, sandbox_answering};
use craftcrew_proto::ipc::ProjectInfo;
use craftcrew_proto::{PhaseState, ProjectState};
use serde_json::json;

fn stderr(out: &std::process::Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// The session id in `session send`'s first line ("session <ID> \"…\" · message 1 · …").
fn session_of(stdout: &str) -> String {
    stdout.lines().find_map(|l| l.strip_prefix("session ")).and_then(|l| l.split_whitespace().next()).unwrap().to_owned()
}

#[test]
fn work_in_phases_from_the_terminal() {
    let phases = json!([plan_phase("logo", &["vectorcraft"]), plan_phase("poster", &["photocraft"])]);
    let s = sandbox_answering(&[
        claude_run("plan-1", &plan_answer(phases), true),
        claude_run("w-1", &report_answer("The logo is drawn.", &["The dark version"], &["vectorcraft/v1/logo.svg"]), true),
        claude_run("w-1", &report_answer("The logo, thicker.", &[], &[]), true),
        claude_run("w-2", &report_answer("The poster.", &[], &[]), true),
        claude_run("plan-2", &plan_answer(json!([plan_phase("banner", &["photocraft"])])), true),
    ]);
    // The auto modes go with Plan first only.
    let out = s.craftcrew(&["session", "send", "--auto-accept", "--app", "vectorcraft", "A fox logo"]);
    assert!(!out.status.success());
    assert!(stderr(&out).contains("--auto-accept, --auto-next and --wait go with --plan-first"), "{}", stderr(&out));

    // The plan: followed, then shown with what to do next. The command ends with 6: the work
    // stopped for the user.
    let out =
        s.waits(&["session", "send", "--plan-first", "--single", "--apps", "vectorcraft,photocraft", "--agent", "claude", "A fox logo and a poster"]);
    let id = session_of(&out);
    assert!(out.contains("Work in phases · the plan waits for your decision · plan v1 · auto-accept off, auto-next off"), "{out}");
    assert!(
        out.contains("Plan: A fox logo and a poster") && out.contains("1. The logo (logo)") && out.contains("Missing:\n- The real logo"),
        "{out}"
    );
    assert!(out.contains("  1. logo           pending\n  2. poster         pending"), "{out}");
    assert!(out.contains(&format!("Next: `craftcrew session decide {id} plan approve|improve|decline")), "{out}");
    // As JSON: the daemon's ProjectInfo as it is.
    let p: ProjectInfo = serde_json::from_str(&s.ok(&["session", "phases", &id, "--json"])).unwrap();
    assert_eq!((p.state, p.phases.len(), p.session.as_str()), (ProjectState::PlanReview, 2, id.as_str()));

    // Approve the plan and wait: phase 1's report, with full paths.
    let out = s.waits(&["session", "decide", &id, "plan", "approve", "--wait"]);
    assert!(out.starts_with("the plan: approve\n"), "{out}");
    assert!(out.contains("Work in phases · phase 1 waits for your decision"), "{out}");
    assert!(out.contains("Phase 1 (logo) v1 — waits for your decision:\nThe logo is drawn."), "{out}");
    assert!(out.contains("Not done:\n- The dark version"), "{out}");
    assert!(out.contains(&format!("{id}/vectorcraft/v1/logo.svg")) && out.contains(&format!("{id}/work/previews/phase-01/a.png")), "{out}");
    assert!(out.contains(&format!("{id}/phases/01-logo/report-v1.md")), "{out}");
    assert!(out.contains(&format!("Next: `craftcrew session decide {id} 1 approve|improve|decline")), "{out}");

    // Improve needs a comment; with one it runs again.
    let out = s.craftcrew(&["session", "decide", &id, "1", "improve"]);
    assert!(!out.status.success() && stderr(&out).contains("improve needs --comment"), "{}", stderr(&out));
    let out = s.craftcrew(&["session", "decide", &id, "first", "approve"]);
    assert!(!out.status.success() && stderr(&out).contains("is not a target"), "{}", stderr(&out));
    let out = s.waits(&["session", "decide", &id, "1", "improve", "--comment", "Thicker lines", "--wait"]);
    assert!(out.contains("Phase 1 (logo) v2 — waits for your decision:\nThe logo, thicker."), "{out}");
    // A daemon's refusal is an error.
    let out = s.craftcrew(&["session", "next", &id]);
    assert!(!out.status.success() && stderr(&out).contains("decide on phase 1 first"), "{}", stderr(&out));

    // Approved; without Auto-next phase 2 waits for `session next`.
    let out = s.ok(&["session", "decide", &id, "1", "approve"]);
    assert!(out.contains(&format!("Next: `craftcrew session next {id}`")), "{out}");
    let out = s.ok(&["session", "auto", &id, "--next", "on"]);
    assert!(out.contains("auto-accept off, auto-next on"), "{out}");
    let out = s.craftcrew(&["session", "auto", &id]);
    assert!(!out.status.success() && stderr(&out).contains("--accept on|off and/or --next on|off"));
    let out = s.waits(&["session", "next", &id, "--wait"]);
    assert!(out.contains("phase 2 started") && out.contains("Phase 2 (poster) v1 — waits for your decision:\nThe poster."), "{out}");
    let out = s.ok(&["session", "decide", &id, "2", "approve"]);
    assert!(out.contains("Work in phases · done"), "{out}");
    let p: ProjectInfo = serde_json::from_str(&s.ok(&["session", "phases", &id, "--json"])).unwrap();
    assert!(p.phases.iter().all(|ph| ph.state == PhaseState::Approved), "{p:?}");

    // Another one, detached, then cancelled.
    let out = s.ok(&["session", "send", "--id", &id, "--plan-first", "--detach", "--app", "photocraft", "A banner"]);
    assert!(out.contains("task "), "{out}");
    let out = s.ok(&["session", "cancel-project", &id]);
    assert!(out.contains("the work in phases is cancelled"), "{out}");
    let out = s.craftcrew(&["session", "cancel-project", &id]);
    assert!(!out.status.success() && stderr(&out).contains("has no work in phases going"), "{}", stderr(&out));
}

#[test]
fn both_auto_modes_wait_to_the_end() {
    let phases = json!([plan_phase("logo", &["vectorcraft"]), plan_phase("poster", &["photocraft"])]);
    let s = sandbox_answering(&[
        claude_run("plan-1", &plan_answer(phases), true),
        // (A report that names a file that is not there would stop the automatic run.)
        claude_run("w-1", &common::plain_report("The logo."), true),
        claude_run("w-2", &common::plain_report("The poster."), true),
    ]);
    let out =
        s.ok(&["session", "send", "--plan-first", "--auto-accept", "--auto-next", "--wait", "--single", "--apps", "vectorcraft,photocraft", "Both"]);
    let id = session_of(&out);
    assert!(out.contains("Work in phases · done · plan v1 · auto-accept on, auto-next on"), "{out}");
    assert!(out.contains("  1. logo           approved automatically (v1)\n  2. poster         approved automatically (v1)"), "{out}");
    assert!(out.contains(&format!("2 phases, 2 approved automatically — review them: `craftcrew session decide {id} <N>")), "{out}");
}
