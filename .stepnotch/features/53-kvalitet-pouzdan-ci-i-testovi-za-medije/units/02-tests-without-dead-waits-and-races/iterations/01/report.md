---
schema_version: 1
iteration: 1
intent: initial
summary: The test sandbox waits 1.5 s instead of 30 s for an app to quit, the phases tests wait for a file instead of racing a fixed agent delay, and the agents tests pass with SIGINT ignored; a real cancel race in the daemon was found and is reported, not fixed.
created_at: 2026-12-08T00:47:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Daemon bug found (not fixed, crates/daemon/src/runner.rs is not this unit's file): a `tasks.cancel` that arrives while the scheduler is starting the task is undone and the agent runs anyway. Details under Not done."
  - "The new log line for an ignored SIGINT is not asserted by a test (the test processes install no logger)."
---

## What was done

1. **No 30-second waits.** `Sandbox::env` (`apps/craftcrew/tests/common/mod.rs`) sets
   `CRAFTCREW_STOP_TIMEOUT_MS` to `STOP_TIMEOUT_MS` ("1500"). The test about the timeout
   (`apps_lifecycle.rs:76`) still gives the daemon its own value, as before; it needed no change.
2. **`FAKE_WAIT_FILE` in `fake-agent`.** A run prints nothing until the file exists (it looks
   every 10 ms, gives up after 120 s with exit 3). `{run}` in the path is the two-digit number of
   the `FAKE_FIXTURE_DIR` fixture the run took (`00` without one), so each run can have its own
   file. Like every `FAKE_*`, it can be given for one agent (`FAKE_WAIT_FILE_CLAUDE`).
3. **Phases tests without a race.** `phases_daemon` gives every run its file up front;
   `hold(&s, n)` takes run n's file away before the run starts and `release(&s, n)` puts it back.
   `improve_decline_and_a_failed_phase_in_an_app_lane` holds runs 2 and 3 until the file each
   answer needs is written, and run 6 for good (it is cancelled while it works).
   `an_automatic_run_stops_on_a_failure_…` holds run 6 until the locked file was changed. Both
   went from a 250 / 150 ms delay per line to 20 ms.
4. **SIGINT.** `craftcrew_testkit::sigint_ignored()` (a probe: an `sh` that sends itself SIGINT
   lives on only when the signal is ignored). `cancel_stops_the_whole_group` expects signal 15
   instead of 2 when it is. `too_many_steps_stop_the_process` (Codex) runs through the new
   `craftcrew_agents::run::run_adapter_with(adapter, opts, stop: CancelTimings)` with SIGTERM
   50 ms after SIGINT and 300 ms between the fake's lines, so the stop always lands before the
   next line. `run_adapter` is unchanged for callers (it calls `run_adapter_with` with the default
   timings).
5. **Log line.** `stop_group` logs `group <pid>: still running <ms> ms after Interrupt (ignored or
   slow); sending Terminate` (and the same before SIGKILL).

## Files

- `apps/craftcrew/tests/common/mod.rs`, `apps/craftcrew/tests/phases.rs`
- `crates/testkit/src/fake_agent_run.rs`, `crates/testkit/src/lib.rs`
- `crates/agents/src/run.rs` (only `stop_group`'s log line and the injected timings),
  `crates/agents/tests/run.rs`, `crates/agents/tests/codex.rs`

Commit `04ada28` on `crew/quality`. New public names: `craftcrew_testkit::sigint_ignored`,
`craftcrew_testkit::fake_agent_run::WAIT_FILE_MAX`, `craftcrew_agents::run::run_adapter_with`
(not re-exported from the crate root: `lib.rs` was left alone).

## How it was verified

- `cargo test -p craftcrew --no-fail-fast` with `CRAFTCREW_STOP_TIMEOUT_MS` **unset** in the shell
  (so the sandbox's own value is what counts), at load average 40: 197 passed, 0 failed;
  `transfer` 7.15 s, `run` 4.79 s, `official_mcp` 4.20 s (baseline 33.8 / 32.8 / 31.6 s),
  `apps_lifecycle` 8.45 s.
- `(trap '' INT; cargo test -p craftcrew-agents)`: all 9 test binaries `ok`, 0 failed.
- `cargo test -p craftcrew-agents` in the foreground: 122 passed, 0 failed.
- The two signal tests 15 times each way:
  `both tests x15: default SIGINT ok=15, ignored SIGINT ok=15`.
- The two changed phases tests 30 times while a cold `cargo build --workspace --all-targets` ran
  in another folder (it was still running at the end; load average 33–49):
  `phases (2 changed tests) x30: ok=30 bad=0 in 149 s`. Before the last fix (see Not done) the
  same loop gave 28 of 30.
- `cargo test -p craftcrew-testkit`: 66 passed, 0 failed (with the new `a_run_waits_for_its_file`).
- `cargo fmt --all -- --check`: ok. `cargo clippy -p craftcrew-testkit -p craftcrew-agents
  -p craftcrew --all-targets -- -D warnings`: ok. `cargo xtask layers`, `cargo xtask no-api`: ok.

## Not done

- **A daemon bug behind the old `phases.rs:391` failure, found and not fixed.** With the agent
  held by its wait file, the test hung 2 times in 30 (`cancelled: ProjectInfo { state: Running,
  …iteration: 5 }` after 60 s). Cause, by reading `crates/daemon/src/runner.rs`: `schedule` reads
  the queued tasks, then for each does `set_state(Running)` and only then inserts it in
  `runner.running` (lines 395–396). `cancel_one` (lines 820–847) looks in `runner.running`; when
  the task is not there yet it writes `Cancelled` itself. If that falls between the scheduler's
  read and its `set_state`, the scheduler overwrites `Cancelled` with `Running`, starts the
  agent, and nobody cancels it: the user's cancel is lost and the agent runs to the end (that is
  what the old test saw as `left: Review, right: Failed`). Suggested fix for the owner of
  `runner.rs`: in `schedule`, take the `running` lock, read the task's state again, and only then
  set `Running` and insert; in `cancel_one`, write `Cancelled` while still holding that lock.
  The test now cancels only once run 6 has really started (its line is in `args.jsonl`), which is
  what its comment says it tests; that is why it passes 30 of 30. The window itself is still open.
- The log line is not asserted by a test.
- The crew tests (700 ms per line) still use fixed delays; the unit names only `phases.rs`.
