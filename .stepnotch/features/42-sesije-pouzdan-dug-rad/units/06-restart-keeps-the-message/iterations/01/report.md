---
schema_version: 1
iteration: 1
intent: initial
summary: "A daemon that stops writes no end for running tasks; the next start sends a part of a session on once in its conversation (step 1 of 2 goes on, step 2 runs, one answer; a plan leaves its project planning), repairs a phase marked as working with no task, and keeps a cancel that was asked for. tasks.resume of a step, a plan or a phase task takes its message back to work, or is refused with the action that does it. Commit bbd1671 on crew/sessions."
created_at: 2026-12-08T04:10:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "The window shows a crew's last answer task (`Crew.merge`, last wins): while a resumed step works it still shows the old answer. `sessions.answer.open` is true then; the ui area should read it."
  - "A part sent on after a restart leaves no line in its transcript yet; a Progress event for it comes with progress-and-stall."
  - "`craftcrew daemon --stop` no longer ends the work of a session for good: it goes on at the next start. Whoever wants it stopped cancels it (`tasks.cancel_all`). The platform area's help text for `daemon --stop` and `resume` still says every running task is interrupted."
  - "The in-memory mark of a cancelled crew message is still lost with the daemon; what replaces it after a restart is the database (cancelled plans, the cancel kept on each running task). One window stays: a coordinator that ends `done` in the same instant it is cancelled, with the daemon dying between those two writes."
---
## What was done

**1. A stop does not end tasks (manager's gap: a graceful stop does not cancel running tasks).** `runner::run_task`: when the daemon is stopping and nobody cancelled the task, the thread keeps what the task used (`repo::set_task_usage`) and returns without `finish`. No end is written, nothing is journalled, no crew and no phase moves; the task stays `running` for the next start. Before, the thread wrote `failed / interrupted` through `finish`, which skipped the steps that needed it and queued an answer over the failure.

**2. `runner::recover`.** For each task found `running` or `waiting_approval`:
- the user had asked to stop it: cancelled (see 5);
- a part of a session (`crew_session` set) whose agent has a conversation, or whose task has no event at all (the agent never started): `repo::requeue_interrupted` puts it back `queued` with `end_reason = interrupted`, with no journal entry and no `crew::advance` / `phases::advance`. Once: a part found working while `end_reason` is still `interrupted` is not sent on again;
- everything else fails as before (`failed`, "interrupted: …", `end_reason = interrupted`).
`requeue_task` (the user's Continue) now clears `end_reason`, so a task the user resumed may be sent on once again.

**3. What a run that goes on is told** (`runner::resume_prompt`). `RESUME_PROMPT` stays for a plain message and a step. A part whose answer CraftCrew reads is told how it ends: the planner its ```` ```craftcrew-plan ```` block, a coordinator a plan in a ```` ```json ```` block or its answer, a phase's own agent and a crew's answer that closes a phase the ```` ```craftcrew-phase ```` report.

**4. `phases::reconcile`.** A phase `running` whose run has no task (`phases::has_its_task`: the task it names is missing, or is a part of the run before, which is what `run_phase` leaves when the daemon stops between the mark and the new task) is marked `failed` with a report "The phase did not start: CraftCrew stopped before its run began. Nothing was done.", the project goes to `phase_review` with `stopped_reason`. Improve with no comment runs it again.

**5. A cancel survives a restart (manager's gap: the cancelled-crew mark).** `cancel_one` writes `end_reason = cancelled` on a running task at once (`repo::mark_cancelling`), before its agent has stopped. `recover` ends such a task as cancelled instead of sending it on. A cancelled message's finished plans were already cancelled in the database; with this, every part of it that was still running is too, so nothing of it starts after a restart.

**6. `tasks.resume` takes the message with it.**
- A crew's step (`crew::can_reopen`, `crew::reopen`): only of the session's latest message; a step of an earlier one is refused: "…the session has gone on since (message 2)… send a new message (`craftcrew session send --id <session> "…"`)". A plan that was made and then cancelled or failed with its message becomes `done` again in the same transaction as the requeue. Nothing is deleted (the daemon has no push for a deleted task): a skipped step counts as not made once the step it was skipped for works again or is done (`crew::step_task`), and an answer written before a step ended or was made is not the answer any more (`crew::answer_of`, by `created_at` / `finished_at`). So the skipped steps run and a new answer is written; `sessions.answer`, a phase's outcome and the window already read the latest answer.
- Work in phases (`phases::resumed`): the plan's task takes a `failed` or `cancelled` project back to `planning`; a task of a phase's latest run takes the phase (`failed`, or `review` after a crew answered over a failed step) and the project back to `running`, and its new end writes the report again. Refused, naming the action: a task of an earlier plan version, of a run the phase has left behind ("improve the phase to run it again (`craftcrew session decide <session> <n> improve`)"), of a phase decided since, or of a project a newer plan replaced.
- If the requeue fails after the phase was reopened, the phase's end is read again (`phases::advance_in_session`).

**7. The session's lock (manager's gap).** `phases::advance` (the automatic moves: the plan sent back, the next phase with Auto-accept) takes the session's lock before the phases lock, like a decision; `phases.cancel` takes it for the block that ends the project and gives it back before it stops the tasks (a task that ends then comes to `advance`, which takes it). `phases::advance_in_session` is for a caller that holds it.

**8. The cancel race named by quality** (`tasks.cancel` while `schedule` starts the task). Not changed: it was closed in wave 1. `schedule` claims the task (`claim_task`, guarded) and inserts it in `runner.running` under `runner.claim`; `cancel_one` holds the same lock while it flags a running task or writes `cancelled` for one that is not running. Either the cancel comes first (the claim fails, "no longer waiting, not started") or the claim does (the task is in `running`, the flag is set, and `execute` returns `Cancelled` before it starts the agent).

## Decisions
- A part of a session with no agent conversation yet is sent on too, when its task has no event (the agent never started): it starts with its prompt. One whose agent worked without a conversation fails as before, so nothing is done twice over.
- "Once" is per interruption in a row: out of turns in between, or the user's Continue, lets it be sent on again.
- A step of an earlier message is not resumed, since a new answer to it would become the session's last word.
- A phase never started is marked `failed` (one rule for a first run and for a run again), not put back to `pending`.
- The fake agent gained `FAKE_WAIT_AFTER` (lines it says before it waits for `FAKE_WAIT_FILE`), so a test stops the daemon under an agent that has said which session it is, without a race.

## Files
- `crates/core/src/repo/tasks.rs`, `crates/core/src/repo/mod.rs`: `requeue_interrupted`, `mark_cancelling`, `set_task_usage`; `requeue_task` clears `end_reason`.
- `crates/daemon/src/runner.rs`: `run_task`, `recover`, `goes_on_after_a_restart`, `resume_prompt`, `cancel_one`, `resume`, `go_on`.
- `crates/daemon/src/crew.rs`: `answer_of`, `step_task`, `skipped_for`, `can_reopen`, `reopen`.
- `crates/daemon/src/phases.rs`: `advance` / `advance_in_session`, `reconcile`, `has_its_task`, `never_started`, `resumed`, `cancel`.
- `crates/testkit/src/fake_agent_run.rs`: `FAKE_WAIT_AFTER`.
- `apps/craftcrew/tests/crew.rs`, `phases.rs`, `sessions.rs`; `docs/ARCHITECTURE.md`, `docs/GUIDE.md`.

## How it was verified
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo xtask layers`; `cargo xtask no-api`: all pass.
- `cargo test -p craftcrew-core -p craftcrew-testkit` and `cargo test -p craftcrew-daemon`: pass. New in core: `repo::tasks::tests::a_task_the_daemon_stopped_under_goes_on_once_and_a_cancel_is_kept`.
- All 45 integration test binaries of `craftcrew`, in three slices: pass. One failure on the way was the unit 5 test `a_phase_out_of_turns_goes_on_and_reports_once`, which asserted the old resume text for a phase; its assertion now expects the phase's text, and the binary passed after that.
- New tests, each also run four more times in a row without a failure:
  - criterion 1: `crew::a_daemon_that_stops_under_a_step_goes_on_with_the_message_at_its_next_start` (the database after the stop holds the plan `done` and the step `running`, nothing else; after the start: the same task done with `--resume vector-1`, the poster made with the logo's result, one answer, one journal entry for the step);
  - criterion 2: `phases::a_daemon_that_stops_under_a_plan_or_a_phase_goes_on_at_its_next_start` (the project is `planning` right after the start, then `plan_review`; the phase is `running` right after the second start, then `review` v1 with its report);
  - criterion 3: `phases::a_phase_marked_as_working_with_no_task_is_repaired_at_the_start` (a phase naming the run before's task, and one naming none);
  - resume: `crew::a_step_that_is_resumed_reopens_its_message`, `crew::a_step_of_an_earlier_message_is_not_resumed`, `phases::a_resumed_task_takes_its_plan_or_its_phase_back_to_work`;
  - the start's three cases through the database: `sessions::a_message_found_working_at_the_start_goes_on_once_and_a_cancel_is_kept`.

## Not done
- No test takes the session's lock from two threads to show the automatic phase moves waiting for it; the change is the lock order (session, then phases) and was checked by reading every caller of `phases::advance` and `runner::cancel`.
- `crew::step_task` and `crew::answer_of` have no unit test of their own (the daemon's unit tests cannot build a `Task`); they are covered through the reopened-message test, not for a chain of three skipped steps.
- A restart under a Codex or Gemini part was not run; the tests use the fake Claude.
- The ui-egui tests were not run for this unit (no public type changed).
