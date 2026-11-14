---
schema_version: 1
iteration: 1
intent: initial
summary: Work in phases in the daemon — plan first with no app, a check with one retry, phases.* IPC methods, each phase a message of its own with a report, Approve (lock), Improve, Decline (to _declined/), the journal
created_at: 2026-11-14T15:38:58Z
criteria_met: [1, 2, 3, 4, 5, 6, 7, 8]
follow_ups:
  - "Criterion 9 is left out: its tests and the GUIDE are done, but `cargo xtask ci` as one command failed twice on apps/craftcrew/tests/recipes.rs › an_approval_holds_the_run_and_a_missing_app_is_skipped. That test also fails on a clean HEAD worktree, so it was failing before this unit. The CI's parts pass separately: fmt and clippy -D warnings, `cargo test --workspace --no-fail-fast` (everything green on that run, the recipe test included), layers, no-api. raw_to_pdf_through_three_apps failed once under load and passes on its own."
  - "The integration tests are in apps/craftcrew/tests/phases.rs, not crates/daemon/tests. The daemon needs the `craftcrew` binary as the MCP bridge, and the existing fake-agent session and crew tests are there too (tests/crew.rs)."
  - "Out of scope, for the next unit: Auto-accept and Auto-next are only stored and shown (`auto_accept`, `auto_next`). Auto-accept already stops the plan from asking and adds an 'Auto-accept' note to the planner's instructions. Re-running dependent phases and the `stale` state are also not done (the state exists in proto and the migration)."
  - "The planner works with permission `read`, so it cannot write files (Claude plan mode). CraftCrew saves its answer as plan.md. If the answer is only the block (a retry), plan.md is the plan rendered for people plus the block."
  - "Small UI change: sessions_screen.rs `fresh_line` shows 'New agent conversation for this phase' for the new fresh_reason `phase`; without it the line would wrongly say the context had grown too big."
---

## What was done

### Storage (core)
- **Migration** `017_phased_work.sql` adds two tables:
  - `projects`: the columns from the brief, plus `plan_version`, `plan_tries`, `brief_json` and `error`;
  - `phases`: primary key `(project_id, n)`, with CHECK constraints on the states.
- **Repository** in `repo/projects.rs`: `insert_project`, `get_project`, `latest_project`, `project_of_plan_task`, `update_project`, `set_phases`, `list_phases`, `phase_of_task`, `update_phase`, plus `DbError::ProjectNotFound` and a test.
- **Proto**:
  - in `lib.rs`: `ProjectState` (with `is_open`), `PhaseState` and `PhaseDecision`;
  - in `ipc.rs`: `ProjectInfo` and `PhaseInfo` (the report is a `craftcrew_proto::phases::PhaseReport`);
  - `SessionSummary.project: Option<Box<ProjectInfo>>`. It is boxed because of clippy's `large_enum_variant`. `SessionInfo` gets it through `flatten`.
- **Config**: `[sessions] phase_fresh = true`, in the default text, the list of keys and the GUIDE table.
- **`layout`**:
  - `versions_of(folder, n)`;
  - `decline(folder, n)` moves a message's versions to `_declined/<app>/v<K>/`; they stay in the map;
  - `tidy` keeps an entry whose version is in `_declined/`, and `version()` counts the folders in `_declined/`, so numbers never collide. A test covers this.
- **`journal`**:
  - `entry_labeled`: `## Phase 02 voice (v1) · …`, `## Plan (v1) · …`; crew steps get `Step x of phase 02 …`;
  - `decision_entry`: `· approved by the user`, with the comment and the files.
- **Prompts**: `planner.md` (the phase rules, `## Phases` from the skills, the `craftcrew-plan` block) and `phase.md` (the plan, this phase, the reports of the approved phases it builds on, the locked files, the "only this phase" rule and the `craftcrew-phase` report). In `runner.rs`: `PLANNER_PROMPT`, `PHASE_PROMPT` and `planner_instructions`.

### Daemon
- **`sessions.send`**:
  - `plan_first`, `auto_accept` and `auto_next` (serde default);
  - with `plan_first` it makes a project and the plan task: `apps = []`, permission `read`, a new conversation;
  - while a project is open, a plain message is refused with a clear message (e.g. "the session is working in phases; approve, improve or decline phase N, or cancel the project");
  - when the planner asked questions, the next message is its answer, in the plan's conversation.
- **The `phases.rs` module**: `start`, `advance` (called from `runner::finish`, `cancel_one` and `recover`), `role`, `journal_label`, `merge_note`, `decide`, `start_next`, `cancel` and `get`.
  - **How a task is recognised**: while the project plans, every task of the session belongs to the plan; while it runs, to a phase. Plain messages are refused meanwhile. The project's state is written before the task exists, so the runner gives it the right instructions. `phases_lock` keeps each step of the flow in order.
  - **Plan**:
    - `parse_plan` and `validate_plan` against the message's apps;
    - an invalid plan gets one retry ("The plan was not valid: … Answer with the corrected block only.", in the same conversation); a second failure sets the project `failed` with the reason;
    - a valid one moves to `plan_review`, writes `plan.md` and stores the phases;
    - Improve makes a new version (the old one stays as `phases/plan-v<K>.md`); Decline moves `plan.md` to `_declined/plan-v<K>.md`.
  - **Phases**:
    - each one is a new message through `insert_message`, prompted from `phase.md`, in a fresh conversation (`FRESH_PHASE`, `sessions.phase_fresh`);
    - an Improve continues the previous run's conversation; an Improve after a Decline starts over;
    - a `single` session uses the agent's lane; `per_app` with one app uses that app's lane, and with several apps the coordinator. The crew's answer gets an instruction to end with the report block, and the phase prompt tells the coordinator the block goes only in that answer.
  - **End of a phase**:
    - the report is read with `parse_report`; with no block, `not_done: ["The agent did not report"]`;
    - the locked files are checked (`Locked file changed: <path>` in `notes`) and the report is written to `phases/NN-<id>/report-v<K>.md`;
    - the phase goes to `review`, or `failed` when the task failed or was cancelled; the project waits in `phase_review`.
  - **Approve** stores the SHA-256 (from `craftcrew_craft::install::sha256`) of the run's version folders and of the report's `files` (only paths inside the session folder) in `locked_json`. With the last phase approved the project is `done`.
  - **Every decision** is in `crew.md`.
- **IPC**: `phases.get`, `phases.decide {session, target: "plan"|<n>, decision, comment}` (Improve requires a comment), `phases.start_next` and `phases.cancel`. They are registered in `methods.rs` and added to the methods list in `crates/daemon/tests/daemon.rs`.
- **`runner::execute`**: the planner gets `planner_instructions`, the skills, no narrator, and questions only without Auto-accept. A phase gets no questions.

### Tests
- **Unit**: `phases.rs` (the prompt, locking and lock changes, the report file, targets), `layout`, `journal`, `projects`.
- **Integration** (`apps/craftcrew/tests/phases.rs`, fake-agent with one fixture per run, temporary `CRAFTCREW_HOME` and `CRAFTCREW_WORKSPACE`), six tests:
  1. Plan → approve → phase 1 → lock → a locked file changes → phase 2 reports it → done. Also covers: plain messages refused at every step, the hub showing no app tools for the plan, the phase prompts, the journal, and fresh conversations for phases.
  2. An invalid plan → corrected → plan.md rendered from the block → plan declined → `_declined/plan-v1.md`.
  3. Invalid twice → `failed` with the reason.
  4. An app lane: improve (resumes the conversation), decline (`_declined/vectorcraft/v2`), improve after decline (fresh, `vectorcraft/v3`, no collision), a failed phase, an answer with no report, `tasks.cancel` of a phase, `phases.cancel`.
  5. A phase for several apps done by a crew (coordinator, steps, the answer with the report).
  6. The planner's questions answered by the next message, plan improve (v2) and Auto-accept (no questions).
- **GUIDE**: 6.7 Sessions now has a "Working in phases" section (without the auto modes), and the config table has `sessions.phase_fresh`.
