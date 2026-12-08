---
schema_version: 1
iteration: 1
intent: initial
summary: The window keeps a daemon of its own build and replaces only another build; closing it stops the daemon only when nothing works (shutdown if_idle); a task the daemon stopped under ends as interrupted and names craftcrew resume, a new command
created_at: 2026-12-08T02:05:00Z
criteria_met: [1, 2, 3, 4]
follow_ups: ["The window leaves a working daemon running without asking; a dialog (Stop the work / Leave it running) belongs to the UI crate and can use `shutdown {if_idle: true}`, whose answer lists the tasks.", "The window has no Resume button for an interrupted task (`tasks.resume` is still called only by the CLI); what a resume means for crew steps and phases is the sessions agent's task in wave 2.", "`shutdown {if_idle}` does not count a long synchronous request (an install or update in progress on another connection) as work.", "A daemon that stayed because work was going on is not stopped when that work ends; it stays as a daemon started from the CLI does."]
---

# A daemon that outlives the window while work goes on

Commit `83b40c8` on `crew/platform`.

## What was done

- **`shutdown {if_idle}`** (`ShutdownParams`, `ShutdownReply` in `craftcrew_proto::ipc`): with `if_idle: true` and
  work going on, the daemon stays and answers `{stopping: false, running: [TaskSummary…], recipes: [ids]}` (agent
  tasks that are queued, running or waiting for an approval; recipe runs in those states;
  `craftcrew_daemon::runner::working`), and logs "staying, still working: 1 task (…)". Without params, as before, it
  stops and answers `{stopping: true}`.
- **The window** (`apps/craftcrew-app`): on opening it runs `craftcrew-app daemon --stop --other-build` instead of
  `--stop`, so a daemon of its own build (the build id of unit 02) and its tasks stay, and only another build is
  replaced; on closing it runs `daemon --stop --if-idle`, so a working daemon stays and finishes. It does not ask:
  the brief allows "asks, or leaves it", and a dialog is UI work outside this unit's files.
- **CLI**: `craftcrew daemon --stop --if-idle` ("daemon left running (pid N), still working: 1 task (id)" plus how
  to stop the work or the daemon) and `craftcrew daemon --stop --other-build` ("daemon is this build (pid N): left
  running"); both in `--help`. `craftcrew resume <ID> [--detach]` calls `tasks.resume` and follows the task like
  `continue` does.
- **Interrupted tasks**: the text is now "interrupted: the CraftCrew daemon stopped while the task was running. The
  agent's session is saved: `craftcrew resume <id>` goes on with it." A finding while testing: on a regular stop the
  daemon's own shutdown path stopped the agents and their tasks ended as **cancelled** (as if the user had cancelled
  them), so the "interrupted" text only ever appeared after a crash. `run_task` now ends a task whose agent was
  stopped by the daemon's shutdown (and not by a cancel) as failed/interrupted, with the same text as `recover`.
- Docs: `docs/ARCHITECTURE.md` (the daemon's life beside the window), `docs/GUIDE.md` (one sentence), the header
  comments of `daemon_start.rs` and `main.rs`.

## Files

- `crates/proto/src/ipc.rs` — `ShutdownParams`, `ShutdownReply` (+ `working()`), a test.
- `crates/daemon/src/methods.rs` — `shutdown`; `crates/daemon/src/runner.rs` — `working`, `interrupted`, the shutdown path in `run_task`, comments.
- `apps/craftcrew-app/src/daemon_start.rs` (`stop_other_build`, `stop_if_idle`; `stop` removed), `apps/craftcrew-app/src/main.rs`.
- `apps/craftcrew/src/lib.rs` (`daemon --if-idle`, `--other-build`, `resume`), `apps/craftcrew/src/tasks_cmd.rs` (`resume`).
- `apps/craftcrew/tests/daemon_life.rs` (new), `docs/ARCHITECTURE.md`, `docs/GUIDE.md`.

## How it was verified

`export CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`, in the worktree:

- `cargo fmt --all -- --check` — clean.
- `cargo clippy -p craftcrew-proto -p craftcrew-daemon -p craftcrew -p craftcrew-app --all-targets -- -D warnings` — clean.
- `cargo test -p craftcrew-proto -p craftcrew-daemon -p craftcrew -p craftcrew-app` — 46 test binaries ok, 300 passed, 0 failed.
- `cargo xtask layers` — OK; `cargo xtask no-api` — OK.
- By hand, with the window's own program in a scratch home (`CRAFTCREW_HOME`, `CRAFTCREW_WORKSPACE` under the
  scratchpad, no window opened): `craftcrew-app daemon` → started; `craftcrew-app daemon --stop --other-build` →
  "daemon is this build (pid …): left running"; the same with `CRAFTCREW_BUILD_ID=x` → "daemon stopped";
  `craftcrew-app daemon --stop --if-idle` with nothing working → "daemon stopped".

Tests by criterion (`apps/craftcrew/tests/daemon_life.rs`):

1. `a_task_from_a_terminal_goes_on_while_the_window_opens_and_closes`: `craftcrew run … --detach` with a slow fake
   agent; the window's start path (`daemon --stop --other-build`) leaves the daemon (same pid), its way out
   (`daemon --stop --if-idle`) lists the task and leaves the daemon, the task ends `done` on the same daemon, and
   then `--stop --if-idle` stops it.
2. `a_daemon_of_another_build_is_replaced`: a daemon started with another build id is stopped by the start path and
   the next start gives a new pid with this build's id; that one then stays.
3. `craftcrew_resume_puts_an_interrupted_task_back_into_the_queue`: a running task on a daemon of another build; the
   start path replaces the daemon; the task is failed with the exact "interrupted … `craftcrew resume <id>`" text;
   `craftcrew resume <prefix> --detach` queues it, it ends `done` with the same agent session (`--resume` in the
   fake agent's calls); resuming a done task is refused.

## Not done

- The window was not opened: the test and the hand check run the commands the window runs, not the window itself
  (opening it without `--demo` is not allowed in this round, and `--demo` never touches a daemon).
- No dialog before closing (see follow-ups); the daemon is left running instead, as the brief allows.
- What `tasks.resume` does for crew steps and phases is unchanged (out of scope).
