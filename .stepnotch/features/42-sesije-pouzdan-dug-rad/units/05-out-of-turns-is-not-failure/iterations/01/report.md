---
schema_version: 1
iteration: 1
intent: initial
summary: "A task says why its last run ended (tasks.end_reason); a message, step or phase of a session that runs out of turns goes on by itself up to sessions.auto_continue times before it fails"
created_at: 2026-12-08T20:30:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Nothing in the transcript says that a part went on by itself: the parser's own 'used up its maximum number of turns' text is followed by more work. I add a Progress event for it in unit 07, once AgentEvent::Progress (apps-core) is in my tree."
  - "`timed_out` is defined but nothing sets it yet (unit 07, sessions.max_minutes)."
  - "The daemon's auto-continue is tested with Claude only. For Codex and Gemini the adapter tests assert AgentResult.out_of_turns; the path after that is the same code."
  - "The window does not show end_reason yet, and the Settings screen has no fields for sessions.max_turns and sessions.auto_continue (they work through `craftcrew config set` and the generic settings list). UI area."
  - "Migration 021 must be in the list before any database sees 022 or later: migrations apply only above the stored version. Fresh databases and the tests are fine; a real database that ran a build with 022 but without 021 would skip it."
---

## What was done

**Why a run ended** (`craftcrew_proto::ending::EndReason`, new module): `out_of_turns`, `limit`, `interrupted`, `cancelled`, `error`, `timed_out`.
- Stored in `tasks.end_reason` (migration 021, which also adds `tasks.auto_continued`), read into `Task.end_reason` and sent as `TaskSummary.end_reason` (optional, left out when none).
- It is the reason of the task's last run. A task that ended well has none. A task back in the queue to go on by itself keeps it (`queued` with `out_of_turns`).
- `repo::finish_task` and `finish_task_from` write the state's own reason (`EndReason::of_state`: `error`, `cancelled`, `limit`, none for done), so callers that end a task without saying more (transfers, recipes, a cancel in the queue) need no change. `repo::finish_task_as` takes the reason for the cases the state does not tell: `out_of_turns`, `interrupted` (a task the daemon stopped under, both in `recover` and when the daemon stops).

**From the adapter**: `LineParser::out_of_turns()` (default false). Claude sets it on a `result` with `error_max_turns`; Codex and Gemini when their parser stops the run at its turns. `AgentResult.out_of_turns` carries it (not when the run was cancelled or hit the usage limit).

**Going on by itself** (`crates/daemon/src/runner.rs`, `go_on`):
- Only for a part of a session (`crew_session` set) that has a conversation to resume, while the daemon is not stopping, and while `auto_continued < sessions.auto_continue`.
- `repo::continue_task_later` puts it back to `queued` from `running` or `waiting_approval`, with the reason, the count plus one and what it used. It runs under the scheduler's claim lock, which `tasks.cancel` also takes, so a cancel in that moment wins and the task ends cancelled.
- Its next run resumes the same conversation with `RESUME_PROMPT` and no note (the existing path for a task whose agent already has its prompt).
- Nothing is journalled and neither `crew::advance` nor `phases::advance` runs: the part has not ended. So the steps that need it wait instead of being skipped, a phase stays in its run, and the journal gets one entry when the part really ends.
- After the last allowed run it fails as before, with `end_reason = out_of_turns`. For a part of a session the error says how often it went on and names `craftcrew resume <id>`, `sessions.max_turns` and `sessions.auto_continue`. Outside a session the adapter's text is unchanged.
- `tasks.resume` (the user's Continue) sets `auto_continued` back to 0.

**Settings**: `sessions.max_turns` (80) for every part of a session, the message's own `max_turns` first; outside sessions `max_turns` (40) as before. `sessions.auto_continue` (2, 0 to 20). Both are in the default `config.toml` text and in the key table. `sessions.send {max_turns}` already existed and still wins.

**Usage**: `tasks.usage_json` is now the sum over a task's runs (tokens and turns), with `context_tokens` of the last request; before, each run overwrote the one before, so a task that went on showed only its last run.

**Prompts and docs**: the budget paragraphs of `coordinator.md` and `planner.md` no longer say that a part out of turns simply fails. `docs/ARCHITECTURE.md` › Sessions has a new bullet; `docs/GUIDE.md` 6.5 and the settings table have the two settings.

Decisions:
- `TaskOutcome` keeps its fields. A new field would have touched 14 literals in other areas' files; the reason goes through `finish_task_as` instead.
- `TaskSummary` did get a field, as the brief says. Seven struct literals in `craftcrew-ui-egui` (five source files, two tests) and one in proto gained `end_reason: None`.
- The continuation uses `RESUME_PROMPT` unchanged, as the brief says.
- The count is per task and resets only on the user's resume, not on a limit or an interruption.

## Files

- New: `crates/proto/src/ending.rs`, `crates/core/src/migrations/021_end_reason.sql`.
- Agents: `crates/agents/src/{adapter,run,claude,codex,gemini}.rs`, `crates/agents/tests/{claude,codex,gemini}.rs`.
- Core: `crates/core/src/{config,db}.rs`, `crates/core/src/repo/{tasks,mod}.rs`, `crates/core/src/prompts/{coordinator,planner}.md`, test helpers in `crates/core/src/{journal,runner}.rs`.
- Daemon: `crates/daemon/src/runner.rs`.
- Proto: `crates/proto/src/{lib,ipc}.rs`.
- Testkit: `crates/testkit/src/lib.rs` (`claude_out_of_turns(session, said, max)`, for a `FAKE_FIXTURE_DIR` run).
- Outside my area, one line each: `crates/ui-egui/src/{demo,history_view,notify,state}.rs`, `crates/ui-egui/tests/{link,window}.rs`.
- Tests: `apps/craftcrew/tests/{crew,phases,sessions}.rs`. Docs: `docs/ARCHITECTURE.md`, `docs/GUIDE.md`.

## How it was verified

In `/Users/muhamedmuminovic/Desktop/mms/craftcrew-wt/sessions`, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`.

- Criterion 1: `crew::a_step_out_of_turns_goes_on_and_the_message_is_whole`. Five runs: the plan, the logo out of turns, the logo again (`--resume vector-1`, stdin is `RESUME_PROMPT`, `--max-turns 80`), the poster (its prompt has the logo's result), the answer (its prompt has both steps as done). All four tasks done, the logo's usage is 81 turns, the journal has one "Step logo" entry and no "did not finish".
- Criterion 2: `crew::with_auto_continue_off_a_step_out_of_turns_fails` (`sessions.auto_continue = 0`): the logo is failed with `end_reason = out_of_turns` and the new error text, the poster is cancelled "skipped: step logo failed", the answer is written, three runs in all.
- Criterion 3: `phases::a_phase_out_of_turns_goes_on_and_reports_once`: the phase is in review at run 1 with its report, three runs, one "Phase 01 brief (v1)" entry in the journal.
- Also: `sessions::a_message_out_of_turns_goes_on_twice_then_fails_and_can_be_resumed` (three runs, then failed with "let it go on by itself 2 times", usage 240 turns, one journal entry; `tasks.resume` gives it two more runs and it ends done with no reason left).
- Unit tests: `repo::tasks::why_a_run_ended_and_a_task_that_goes_on_by_itself`, `ending::the_names_and_the_default_of_a_state`, `runner::what_a_task_used_is_counted_over_its_runs`, `runner::out_of_turns_says_how_to_go_on`, and `result.out_of_turns` asserted in the three adapters' turn-limit tests. `db::the_columns_of_tasks` updated for the two new columns.
- `cargo test --no-fail-fast -p craftcrew-proto -p craftcrew-core -p craftcrew-agents -p craftcrew-daemon -p craftcrew-testkit`: all passed (core 218, proto 97, daemon 58 with 2 ignored as before).
- `cargo test -p craftcrew`: all 45 integration binaries in three foreground groups plus the unit tests, 0 failed.
- `cargo test -p craftcrew-ui-egui`: all 23 integration binaries and the 54 unit tests, 0 failed (no flaky failure this time).
- `cargo fmt --all -- --check`: clean. `cargo clippy --workspace --all-targets -- -D warnings`: clean. `cargo xtask layers`: OK. `cargo xtask no-api`: OK.
- Commit on `crew/sessions`: see `git log` (message "Say why a task's run ended and let a part of a session that ran out of turns go on by itself before it fails").

## Not done

- No real agent was run: whether a real Claude, Codex or Gemini conversation picks up well from `RESUME_PROMPT` after its turns ran out is not measured here.
- `cargo xtask ci` in full and `cargo xtask check-windows` were not run.
