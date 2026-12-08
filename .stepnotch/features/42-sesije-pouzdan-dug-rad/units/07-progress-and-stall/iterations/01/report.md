---
schema_version: 1
iteration: 1
intent: initial
summary: "A session's message now says how far it is (parts done of total, what each open part does or waits for), a running part whose agent goes silent is marked as stalled with its last tool call, and an optional sessions.max_minutes stops a run as timed_out."
created_at: 2026-12-08T07:10:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "UI: show `SessionSummary.progress` / `MessageAnswer.progress` (`MessageProgress::lines()` gives the wording; `PartProgress.stalled`, `.waits`). Nothing in the window reads it yet."
  - "Settings screen: `sessions.stall_minutes` and `sessions.max_minutes` are settable with `craftcrew config set`; no control for them in the window."
  - "The stalled mark is kept in the runner, not in the database (no free migration number): a daemon restart forgets it, and the part runs anew anyway."
  - "`EndReason::TimedOut` is not in `EndReason::can_go_on`; `tasks.resume` goes on with it all the same (tested)."
---
## What was done

**Progress of a message** (`craftcrew_proto::progress`, a new module): `MessageProgress {done, total, parts}` and, for every part that has not ended, `PartProgress {task?, name, app?, agent?, state, tool?, in_call, idle_s?, stalled, waits?}`. `Waits` says why a part has not started: `app` (busy, and by which task), `limit` (the agent's usage limit, until when), `agent` (`concurrency.<agent>`), `queue` (`concurrency.global`), `steps` (the steps it needs). `MessageProgress::lines()` words it once for the window and the terminal.
- `MessageAnswer.progress` (always) and `SessionSummary.progress` (while the last message is open), so `sessions.answer`, `sessions.get`, `sessions.list` and `Push::Session` carry it. Both fields are optional on the wire.
- A crew counts its steps (`crew::progress`, from the plan and the message's tasks): the plan and the answer are parts that are told, not counted. A step of the plan that is not made yet is a part with no task, and says what it waits for: the steps it needs, or its app while another step works there.
- A task in the queue says what holds it by the scheduler's own rules (`core::runner::held_by`, `runner::why_waits`).
- `craftcrew session list` prints the lines under a session that works.

**Signs of life** (`crates/daemon/src/watch.rs`, new): the runner keeps a `Watch` per running task; every event of the task is a sign (`app_calls::record_event` → `Runner::sign`), the agent's own and the hub's for it, so `AgentEvent::Progress` of a followed job counts. The scheduler looks at the running parts of sessions on each round (`runner::watch`):
- silent for `sessions.stall_minutes` (20; 0: never): marked `stalled` — the log, one `Progress` event of the task ("Stalled: no sign of life from the agent for 21 min. Its last tool call: …"), a push of the task and the session. It is not stopped; its next event takes the mark off (and pushes again).
- while its last sign is a progress report, or it is in a call that only waits (`app_wait`, `media_job`), the limit is `hub.job_minutes` when that is more.
- `sessions.max_minutes` (0: no limit): a run that takes longer is stopped as a cancel stops it and ends `failed` with `end_reason = timed_out` and an error that says how to go on.
- the time a task waits for the user's approval counts in neither limit.

**Also:** a part that goes on by itself says so in its events (out of turns: "… it goes on by itself in the same conversation (1 of 2)"; after a restart: "CraftCrew stopped while this was working: it goes on from where it was"), as promised in the reports of units 5 and 6. `fake-agent` got `FAKE_IDLE_MS`.

## Decisions
- Both limits apply to parts of sessions only (a message, a step, a plan, a phase), as the settings' names say; a task outside a session and a recipe's step are not watched.
- A stalled part is told, never stopped: only `sessions.max_minutes` stops a run, and that is off by default.
- Timed out ends as `failed`, not `cancelled`: nobody cancelled it, a crew treats it as a failed step, and Continue goes on.
- The stall notice is an `AgentEvent::Progress` (no new event variant: every exhaustive match in the window and the CLI would have needed a change), stored so that it is not a sign of life itself.
- No migration: the mark is in memory (the numbers after 021 are other areas').
- `## Long work` in `prompts/agent.md` was read and left as apps-core wrote it: nothing here changes what an agent is told.
- Tests shorten the limits with `CRAFTCREW_STALL_MS` and `CRAFTCREW_MAX_RUN_MS` (the settings count in minutes), read once at the daemon's start.

## Files
- `crates/proto/src/progress.rs` (new), `crates/proto/src/{lib,ipc}.rs` (`MessageAnswer.progress`, `SessionSummary.progress`).
- `crates/core/src/config.rs` (`sessions.stall_minutes`, `sessions.max_minutes`, the template, the keys), `crates/core/src/runner.rs` (`held_by`).
- `crates/daemon/src/watch.rs` (new), `runner.rs` (`Running.watch`, `Runner::sign` / `activity`, `watch`, `watch_limits`, `why_waits`, `timed_out`, the two "goes on" events), `app_calls.rs` (`record_event` is a sign; `store_event`), `sessions.rs` (`progress`, `open_progress`, `part_progress`, `is_open`), `crew.rs` (`progress`), `lib.rs`.
- `crates/testkit/src/fake_agent_run.rs` (`FAKE_IDLE_MS`).
- `apps/craftcrew/src/session_cmd.rs` (`session list`), `crates/ui-egui/src/demo.rs` (the new field in two literals, `None`).
- Tests: `apps/craftcrew/tests/sessions.rs`, `apps/craftcrew/tests/crew.rs`. Docs: `docs/ARCHITECTURE.md`, `docs/GUIDE.md` (6.5 and the settings table).

## How it was verified
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo xtask layers`; `cargo xtask no-api`: pass.
- `cargo test -p craftcrew-proto -p craftcrew-core -p craftcrew-daemon -p craftcrew-testkit`: pass (proto 64, core 267, daemon 81). `cargo test -p craftcrew-ui-egui -p craftcrew-ipc`: pass (27 test binaries, exit 0).
- All 49 integration test binaries of `craftcrew`, in four slices: pass. The four new tests three more times in a row: pass.
- Criterion 1: `sessions::a_part_whose_agent_goes_silent_is_marked_as_stalled_with_its_last_tool_call` — a fake agent calls `app_execute` and is silent for 3 s with a 0.7 s limit: `sessions.answer`, the summary of `sessions.get` and a `Push::Session` say stalled with `mcp__craftcrew__app_execute`; the next line takes the mark off (a second push); the task has one "Stalled: …" event; the message ends as any other.
- Criterion 2: `crew::a_part_that_waits_says_which_app_or_which_steps_it_waits_for` — the second VectorCraft step of a plan waits for VectorCraft (by the first step's task), the poster for its two steps, another session's message in the queue for VectorCraft; `craftcrew session list` prints the lines.
- Criterion 3: `crew::a_crew_of_three_steps_counts_them_as_they_end` — `sessions.answer` gives 0/0 while planning, then 0/3, 1/3, 2/3, 3/3 (with the answer still to come), and the session's pushes told `(0,0), (0,3), (1,3), (2,3), (3,3)` in that order.
- `sessions.max_minutes`: `sessions::a_part_that_runs_too_long_is_stopped_as_timed_out_and_can_go_on` (failed, `timed_out`, the conversation kept, `tasks.resume` finishes it).
- The rules themselves (the job limit for followed work, the approval wait, marked once) are unit tests of `watch.rs` on a clock of their own; `held_by` in `core::runner`.

## Not done
- "A task that reports progress is not stalled" and the longer limit for followed work are covered by the unit tests of `watch.rs` only: no end-to-end test drives a real followed job past a stall limit (the limits are minutes; a fake job that long would make the test minutes long).
- The window does not show any of this (out of scope: UI agent).
- `cargo xtask check-windows` and the full `cargo xtask ci` were not run.
- Nothing was tried with a real `claude` / `codex` (tests use `fake-agent` only).
