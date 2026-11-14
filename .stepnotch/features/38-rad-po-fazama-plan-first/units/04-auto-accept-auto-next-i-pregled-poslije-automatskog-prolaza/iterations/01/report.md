---
schema_version: 1
iteration: 1
intent: initial
summary: Auto-accept and Auto-next for work in phases (config, per message, phases.set_auto), automatic stops with stopped_reason, auto_approved phases and their count, a later Improve/Decline of an approved phase that re-runs only it and its dependents
created_at: 2026-11-14T16:41:47Z
criteria_met: [1, 2, 3, 4, 5, 6]
follow_ups:
  - "Criterion 7 is left out: the integration tests and the GUIDE are done, but `cargo xtask ci` as one command stopped on apps/craftcrew/tests/recipes.rs, which this unit does not touch. an_approval_holds_the_run_and_a_missing_app_is_skipped fails on a clean HEAD worktree too (checked in unit 03); the_recipes_screen_methods failed once under load and passes on its own. Every part of CI passes separately: fmt and clippy -D warnings (in the same `xtask ci` run), `cargo test --workspace --no-fail-fast` (exit 0, every test binary green), layers, no-api."
  - "Out of scope: the UI controls for the modes and the 'N phases approved automatically — review them' text (unit 'Desktop aplikacija'); CLI flags and MCP (unit 'CLI i MCP'). The daemon gives them `auto_accept`, `auto_next`, `stopped_reason`, `auto_approved_count`, `PhaseInfo.auto_approved` and `phases.set_auto`."
---

## What was done

### Storage and settings
- **Migration** `018_auto_phases.sql` adds `phases.auto_approved` (0/1) and `projects.stopped_reason`. `PhaseRow`, `Project` and the update functions carry them, and the repo test covers them.
- **Config**: `[sessions] auto_accept = false` and `auto_next = false`, with `Kind::Bool` keys, the default text and the GUIDE table. `sessions.send` takes them as defaults; `auto_accept` / `auto_next` in a message override them.
- **New method** `phases.set_auto {session, auto_accept?, auto_next?}`. It is registered and added to the methods list in daemon.rs. It applies from the next decision, so turning Auto-accept off stops at the next report.
- **IPC**: `ProjectInfo.stopped_reason`, `ProjectInfo.auto_approved_count` and `PhaseInfo.auto_approved`.

### The flow (`crates/daemon/src/phases.rs`)
- **Auto-accept**:
  - A valid plan is approved by itself (journal: "approved automatically (Auto-accept)") and phase 1 starts.
  - A phase that ends well is approved through the same `approve` function as a manual Approve (the same hash lock), with `auto_approved = true`.
  - The planner's note now says: "Do not ask questions; decide yourself and write your assumptions in plan.md". No quiz is offered.
- **Auto-next**: after any approval, manual or automatic, `after_approval` starts `next_runnable`. That is the first phase in plan order that is `pending` or `stale` and whose `needs` are all approved, and only while no phase runs or waits for a decision. Without Auto-next the project waits in `phase_review` with `next` set.
- **Automatic stops**: with Auto-accept on, these leave the phase unapproved and set `stopped_reason`, with the project in `phase_review`:
  - the phase failed or was cancelled ("phase N (id) failed: …");
  - its answer has a `craftcrew-questions` block ("asked questions: …");
  - a locked file changed ("found a locked file changed: <path>");
  - the report is missing or not valid ("has no valid report: …");
  - the plan is not valid even after its correction (the project fails; `stopped_reason` = `error`).

  The user's next decision or `start_next` clears the reason.
- **Approvals**: the auto modes never touch approvals. The test shows the phase task staying `waiting_approval` with `file.close` pending.
- **Later review of an approved phase k** (also when the project is `done`):
  - **Improve**: `reopen` unlocks k and everything in `dependents(plan, k)`. Those that already ran become `stale`; pending ones stay pending. k runs again as a new run (with the comment and the report before). Once k is approved again, the stale phases run in order under the current auto settings, each as a new run with a "## Again, on new results" prompt. Phases that don't depend on k stay approved and locked.
  - **Decline**: k's folders go to `_declined/`, k is `declined`, its dependents are stale and unlocked. The project waits in `phase_review`; nothing runs until k is improved. A stale phase cannot be approved or declined, only started (`start_next`) or improved.
  - **Approve** of an auto-approved phase confirms it (`auto_approved = false`, journal "confirmed"). A second Approve is refused ("approved already").
- **Done**: the project is `done` when every phase is approved, manually or automatically. `auto_approved_count` counts approved phases still marked `auto_approved`.
- **No double start**: all decisions go through `phases_lock` and check the state first, so two identical decisions at once start the next phase once. The test covers this with two parallel clients.
- **Journal**: `journal::decision_entry` now takes the whole decision ("approved by the user", "approved automatically (Auto-accept)") so automatic approvals are not attributed to the user.

### Tests (fake-agent, `apps/craftcrew/tests/phases.rs`)
Five new tests, 11 in this file in total, all green:
1. **Both modes**: plan plus 4 phases with no decision → `done`, `auto_approved_count` 4. Improving phase 2 after `done` re-runs 3 and 4 but not 1. Confirming phase 1 brings the count to 3, and a second confirm is refused. Declining phase 2 leaves 3 and 4 stale: nothing runs, `start_next` and plain messages are refused.
2. **Auto-next only**: it waits for the approval, then phase 2 starts by itself. The double decision from two clients starts phase 2 once.
3. **Auto-accept only, from the config**: phase 1 is approved by itself and the project waits for `start_next`. The planner prompt has no quiz section and has the Auto-accept note. `phases.set_auto {auto_next: true}` mid-run, then `start_next`, runs to the end.
4. **Stops**: a failure, a quiz, a missing report, then a good run with automatic approval and lock; a locked file changed during phase 2 stops the run with that reason; the user's Approve finishes the project.
5. **Approvals**: a risky `file.close` from a phase's agent (daemon restarted with `FAKE_MCP_CALLS`) stays `waiting_approval` under both auto modes.

Two earlier tests are adjusted to the new rules:
- declining an approved phase is now allowed (late review), so that check became "Approve twice is refused";
- the Auto-accept plan in `the_plan_may_ask_first_and_be_improved` now starts its phase by itself, so the test waits for the plan instead of `plan_review`.

### GUIDE
6.7 › Working in phases now says exactly:
- **Auto-accept**: the plan and every phase that ends well are approved by themselves (as Approve; locked by hashes the same way).
- **Auto-next**: after an approval (yours or automatic) the next phase starts by itself; without it, it waits for `phases.start_next`.
- Both: CraftCrew works from the plan to the last phase without stopping.

It also covers the settings, `phases.set_auto`, the automatic stops, that approvals are never answered automatically, and the later look. The config table has the two new keys.
