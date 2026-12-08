---
schema_version: 1
iteration: 1
intent: initial
summary: "update_project now stores brief_json, so the answer to the planner and the material attached with it reach every phase"
created_at: 2026-12-08T12:00:00Z
criteria_met: [1, 2, 3]
follow_ups:
  - "A stale Project read before the phases lock can still overwrite a newer brief if two answers arrive at once; the per-session send lock of unit 02 closes that window"
---

## What was done

SES-01: `answer_questions` appended the user's reply to `brief.request` and the attached files to
`brief.folders`, but `update_project` did not write `brief_json`, so the change was lost and every
phase ran with the first request only and without the material.

- `update_project` (`crates/core/src/repo/projects.rs`) writes `brief_json` with the other
  changeable fields. I chose this over a separate `set_project_brief`: `answer_questions` already
  stores the project once with its new plan task, so the brief and the task id change in one
  statement and no caller can forget the second call. Every caller passes a `Project` read from the
  database, so the brief it holds is the stored one unless it changed it on purpose.
- No change was needed in `crates/daemon/src/phases.rs`: the code there was already right once the
  repo stores the field.

## Files

- `crates/core/src/repo/projects.rs` — `brief_json` in the `UPDATE`; the repo test reads a changed
  brief back and checks the other fields stayed.
- `apps/craftcrew/tests/phases.rs` — new test
  `the_answer_to_the_planner_and_its_material_reach_the_phases`: the planner asks, the answer has
  text and a folder, the plan is approved; the prompt of phase 1 has the first request, "The user
  then said (to the plan's questions):" with the answer, and names the folder; the phase's task has
  the folder in `folders`.

## How it was verified

In the worktree `/Users/muhamedmuminovic/Desktop/mms/craftcrew-wt/sessions`, with
`CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`:

- The new integration test with the repo fix stashed: FAILED at the assertion on "The user then
  said" (the bug reproduced). With the fix: passes.
- `cargo test -p craftcrew --test phases`: 15 passed, 0 failed.
- `cargo test -p craftcrew-core`: 143 + 5 passed. `cargo test -p craftcrew-daemon`: 29 + 8 passed.
- `cargo fmt --all -- --check`: clean. `cargo clippy -p craftcrew-core -p craftcrew --all-targets -- -D warnings`: clean.
- `cargo xtask layers`: OK, 14 crates. `cargo xtask no-api`: OK.
- Commit `dd0885f` on `crew/sessions`.

## Not done

Nothing of this unit. `cargo xtask ci` in full was not run (the manager runs it after the merge).
