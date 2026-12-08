---
schema_version: 1
iteration: 1
intent: initial
summary: "Task states change through guarded statements, a session has one sender at a time, Stop all cancels a crew as a whole, and no approval waits for an ended task"
created_at: 2026-12-08T14:30:00Z
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - "Automatic moves of work in phases (phases::advance after a task ends: Auto-accept, Auto-next) and phases.cancel do not take the session lock, because the task that ends can be cancelled from inside phases.cancel; they are still serialized by the phases lock, but a message sent in the same instant as an automatic next phase reads the project before that lock. Unit 06 (restart) is the place to close it."
  - "The mark of a cancelled crew message is kept in memory (Daemon.crew_cancelled), not in the database: migration 021 was not needed for this unit. After a restart nothing of the message runs (recover fails what ran), so the mark is not needed then."
  - "A graceful daemon stop still ends running tasks as cancelled (SES-04): out of scope here, unit 06."
  - "repo::set_task_state is still unguarded: only tests, recipes, transfers and app calls (tasks made running at once) use it."
---

## What was done

**1. Guarded states in the repo** (`crates/core/src/repo/tasks.rs`). Each returns whether the row changed; no such task is still an error.
- `claim_task`: `queued` | `limited` → `running`. The scheduler starts only a task it claimed.
- `finish_task`: writes how a task ended only while it has not ended (`OPEN_STATES`: queued, running, waiting_approval, limited). A cancelled task is not done afterwards.
- `finish_task_from(from, …)`: the same from named states; used for the one legal end-to-end change, a crew's finished plan (`done`) cancelled or failed with its message.
- `move_task_state(from, to)`: used by approvals: `running` → `waiting_approval` and back only from `waiting_approval`.
- `requeue_task`: only a failed, cancelled or limited task.

**2. Runner** (`crates/daemon/src/runner.rs`).
- `Runner.claim`: one lock for the scheduler's claim (claim, then the entry in the running map) and for `cancel_one`'s "it does not run, end it here" branch. A task cancelled in the queue never starts; one that just started is stopped through its cancel flag, not only marked.
- `finish` stores nothing over a task that had ended, removes it from the map and refuses its waiting approvals.
- `run_task`: a task that cannot be read is failed, not left `running` with nothing that runs it.
- `cancel_all`: every crew message among the open tasks is cancelled once, through its coordinator; then the rest. An error is logged and the loop goes on. The answer has every task that was open, as it is now.
- `resume`: takes the session lock, refuses while another task of the session works, and uses the guarded requeue.

**3. One sender per session** (`Daemon::session_lock`, `crates/daemon/src/lib.rs`). Held from the busy check to the new task in `sessions::send` (this covers `phases::start` and `phases::message`, which are only called from it), `runner::resume`, `phases::decide` and `phases::start_next`. `phases::improve_with` (a yes sent as a message) calls the new `decide_locked`, because `send` already holds the lock.

**4. Crew** (`crates/daemon/src/crew.rs`). `cancel_message` marks the message cancelled first, under the crew lock (`Daemon.crew_cancelled`), and `advance_batch` takes no more moves for a marked message: a plan that ends well in the instant it is cancelled is cancelled with it, so no step and no answer starts. `tasks.resume` of one of its tasks takes the mark off.

**5. Approvals** (`crates/daemon/src/approvals.rs`). An ended task asks nobody (`ask` returns an error to the agent, no request is stored). `deny_for_ended` (was `deny_for_cancelled`) runs when a task is cancelled and when it ends in `finish`; `deny_unowned` runs in `runner::recover` for every waiting request whose task does not work any more. A request made in the instant its task ended is refused at once.

`docs/ARCHITECTURE.md` › Sessions has one new bullet on all of this.

Where the brief and the code differ: the brief names `sessions::send`, `phases::start` and `runner::resume` for the lock. `phases::start` has one caller, `send`, so it is covered there and takes no lock of its own (the lock is not reentrant). I added `phases.decide` and `phases.start_next`, which start runs in a session the same way.

## Files

- `crates/core/src/repo/tasks.rs`, `crates/core/src/repo/mod.rs`
- `crates/daemon/src/{runner,approvals,sessions,phases,crew,lib}.rs`
- `apps/craftcrew/tests/{sessions,crew,approvals}.rs`
- `docs/ARCHITECTURE.md`

## How it was verified

In `/Users/muhamedmuminovic/Desktop/mms/craftcrew-wt/sessions`, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`.

- Criterion 1, repo tests (`cargo test -p craftcrew-core repo::tasks`, 12 passed): `the_scheduler_claims_only_a_task_that_waits`, `how_a_task_ended_is_written_once`, `a_state_moves_only_from_the_one_named`, `only_an_ended_task_goes_back_in_the_queue`.
- Criterion 2, `sessions::of_two_messages_sent_at_once_only_one_is_taken`: 24 clients send to one session at the same moment, 12 rounds; exactly one is taken each round. With the lock switched off it failed in 3 of 3 runs (round 0 or 1); with it, it passed in every run. A first version with 8 senders and 3 rounds passed without the lock too, so it was made heavier. It takes about 10 s.
- Criterion 3, `crew::cancel_all_leaves_no_answer_of_a_crew_in_the_queue`: with the routing through the coordinator switched off it failed (a `merge` task appeared); with it, it passes: three cancelled tasks, nothing open, no answer asked for.
- Criterion 4, `approvals::no_approval_is_left_waiting_for_a_task_that_ended`: cancelled while it waits (refused, the task stays cancelled when the call comes back), an ended task asks again (error, no request stored), and a request left waiting when the daemon stopped (refused at the next start).
- Also new: `sessions::a_message_is_resumed_only_while_its_session_is_free`.
- `cargo test -p craftcrew`: all 38 test binaries passed (39 "test result: ok", 0 failed). The harness moved this run to the background after 180 s; no test failed for that.
- `cargo test -p craftcrew-core`: 147 + 5 passed on the second run. On the first run `repo::events::ten_thousand_events_in_one_transaction_under_a_second` failed: a timing test, under load from the other agents' builds; alone it passes. It is not touched by this unit.
- `cargo test -p craftcrew-daemon`: 29 + 8 passed.
- `cargo fmt --all -- --check`: clean. `cargo clippy -p craftcrew-core -p craftcrew-daemon -p craftcrew --all-targets -- -D warnings`: clean. `cargo xtask layers`: OK. `cargo xtask no-api`: OK.
- Commit `528dedc` on `crew/sessions`.

## Not done

- The window where a coordinator ends well in the same instant its message is cancelled is closed by the mark, but I could not make a test hit that instant on purpose; it is covered by reading only.
- `cargo xtask ci` in full and `cargo xtask check-windows` were not run.
