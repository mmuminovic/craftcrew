---
schema_version: 1
iteration: 1
intent: initial
summary: "Cancelling now always reaches the forced end unless the process group goes away first: a soft signal that cannot be delivered goes straight to it, and Windows can tell whether the process is still there; the order is unit-tested with an injected group control and the workspace still builds for Windows."
created_at: 2026-12-08T14:20:00Z
criteria_met: [1, 2, 3]
follow_ups:
  - "Nothing here has run on a real Windows: taskkill's exit code 128 for 'not found', the 'can only be terminated forcefully' failure for a console program and tasklist's CSV line are taken from their documented behaviour and covered only by pure-function tests."
  - "On Windows the group is the process tree of the agent's pid: once the agent itself has exited, children that outlive it can no longer be found by `taskkill /T`. A job object would fix that but needs the Windows API (no `unsafe` allowed here), so it needs a crate that wraps it safely."
  - "`crates/daemon/src/narration.rs:771` (`stop_preview`) sends a soft Terminate only and reads `is_ok()`: on Windows the preview player will not stop. Same bug class, another area's file."
  - "`install.rs::run_installer` still kills only the installer's own process on a timeout, not its tree (AGT-15)."
---
## What was done
- `crates/agents/src/run.rs`: the escalation is now `escalate(&mut dyn GroupControl, timings) -> Stopped`. `GroupControl` is the injected side (`signal`, `exists`, `pause`); `OsGroup(pid)` is the real one and `stop_group` runs it on the `agent-stop` thread as before. Order: Interrupt, wait `term_after`, Terminate, wait `kill_after`, Kill. A soft signal that was delivered gets its time and the next one follows if the group is still there. A soft signal that could not be delivered while the group is still there goes straight to Kill without waiting. A `NotFound` answer, or a refusal from a group that no longer exists, ends the escalation (nothing more is sent to a pid that may be reused). A forced end that fails is logged and reported as `Stopped::Failed`.
- The two causes of AGT-06 are gone: (1) any signal error was read as "the group is gone" (`return`), which on Windows is the normal answer of `taskkill` without `/F` for a console program; (2) `group_exists` was always `false` on Windows, so even a delivered soft signal ended the escalation at once.
- `crates/agents/src/spawn.rs`: `signal_process_group` now distinguishes "gone" (`ErrorKind::NotFound`: Unix `ESRCH`, Windows `taskkill` exit 128) from "could not be delivered" (any other error, with taskkill's stderr). `group_exists` on Windows asks `tasklist /FI "PID eq <pid>" /FO CSV /NH`; if `tasklist` cannot run it answers `true`, so the escalation goes on to force rather than give up. The Windows pieces are pure functions (`taskkill_args`, `taskkill_result`, `tasklist_has`) compiled for tests on every platform.
- Unix behaviour is unchanged for the cases that existed: SIGINT, SIGTERM, SIGKILL with the same waits (the integration tests with real processes pass as before).
- `docs/ARCHITECTURE.md`: the platform table's "Stopping an agent" row says what Windows does and that it never ran there.

## Files
- crates/agents/src/run.rs
- crates/agents/src/spawn.rs
- docs/ARCHITECTURE.md (one table row)

## How it was verified
- `cargo test -p craftcrew-agents`: all pass (lib 91, tests/run 10 with the real-process cancel tests `cancel_stops_the_whole_group` and `cancel_ends_with_sigkill_when_signals_are_ignored`, and the rest).
- New unit tests of the order, with a scripted group and no real waiting: `a_soft_signal_that_fails_goes_straight_to_the_forced_end` (sent: Interrupt, Kill; no wait), `a_group_that_stays_is_ended_by_force_after_both_waits` (Interrupt, 5 s, Terminate, 10 s, Kill), `a_group_that_goes_gets_no_further_signal`, `a_forced_end_that_fails_is_reported`; in spawn: `windows_answers_are_read_as_gone_failed_or_there`, `a_group_that_is_gone_is_not_found` (a real reaped group on macOS gives `NotFound`).
- `cargo fmt --all -- --check`: clean. `cargo clippy -p craftcrew-agents --all-targets -- -D warnings`: clean.
- `cargo xtask check-windows`: "check-windows: the workspace builds for Windows (checked, not run)" (target `x86_64-pc-windows-gnu` was already installed).
- `cargo xtask layers` and `cargo xtask no-api` were run for the previous unit on the same tree and no dependency changed here; they are run again with unit 4.

## Not done
- Running on Windows (out of scope): see the first follow-up for what is assumed.
- Children that outlive the agent on Windows (second follow-up).
