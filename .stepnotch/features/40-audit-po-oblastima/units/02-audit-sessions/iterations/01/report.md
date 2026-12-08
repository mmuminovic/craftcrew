---
schema_version: 1
iteration: 1
intent: initial
summary: "Sessions, crew, phases and the runner audited by reading: 24 findings (2 high), the state machines described with 10 places where state can stay stuck, 14 proposed tasks"
created_at: 2026-12-07T23:58:00Z
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - "Nothing was run (the brief forbids cargo): the races and crash windows in SES-04..07 and SES-18 are confirmed by reading only and need a test when they are fixed"
  - "SES-01 and SES-02 are the two to fix first; SES-12 (results manifest) is the base the gallery UI needs"
  - "Hub and adapter facts touched here (job timeouts, how each CLI ends at max_turns) belong to their own audits"
---

# Audit: sessions, crew, work in phases and the runner

## Summary

The area is carefully built: every task says what it is (`tasks.lane`, `tasks.phase`, `crew_role`), moves of a crew and of a
project are serialized by one lock each, and most "between two moves" windows are closed by `crew::reconcile` and
`phases::reconcile`. The weak side is everything that is **not** the happy path of one message: a part that runs out of turns,
a daemon restart, a limit that lasts days, two clients sending at once. Two things are wrong today and cost the user work.
First, what the user answers to the planner's questions, and the files they attach with the answer, never reach the phases
(SES-01: `update_project` does not store `brief_json`). Second, `max_turns = 40` ends a crew step as failed, the steps that
need it are skipped and the answer is written over half-done work; on this machine that is 86 of 88 failed steps and 76 of
255 crew answers (SES-02). Task state is written without guards, so cancel, the scheduler and approvals can overwrite each
other, and `sessions.send` checks "busy" and inserts without a lock. For media work the area lacks four things: typed
metadata of what a message made (the gallery has nothing to read), progress and stall detection for long runs, any way to
run variants or independent parts at once in one session, and a policy for a limit hit in the middle of a job.
Nothing in the repo was changed except this report.

## What works well

- **Every task carries its role** (`PhasePart {project, kind, n, run}`, `crew_role`, `lane`, `intent`), so the daemon never
  guesses from a prompt (`phases.rs:223-242`, `sessions.rs:242-249`). Keep this rule for anything new (variants, batches).
- **Instructions versus note**: what holds for a conversation is in the instructions, what holds for one message goes under
  its prompt (`core/runner.rs:539-589`, `daemon/runner.rs:604-631`). The right design; SES-10 lists the few leftovers.
- **State before files**: a plan or a report that cannot be written does not leave the project "working"
  (`phases.rs:743-747`, `942-955`); `run_phase` puts the phase back when its task cannot be made (`phases.rs:1569-1579`).
- **Auto-accept is conservative**: it stops on a failure, a quiz, a missing report, a reported file that is not there, a
  changed locked file, a crew step that did not finish (`phases.rs:900-947`), with tests for each (`tests/phases.rs:838`).
- **A limited task goes on by itself** and the other agents work meanwhile (`core/runner.rs:209`, `tests/runner.rs:201`).
- **Decisions on approvals are first-wins** (`UPDATE … WHERE decision IS NULL`, `repo/approvals.rs:78-85`): the pattern task
  states should use too.
- **Nothing is deleted**: declined runs move to `_declined/`, earlier plans go aside, the journal is append-only.
- The prompts are short and concrete, and the quiz and proposal blocks they teach are parsed in tests
  (`core/runner.rs:848`, `933`).

## States and transitions

Stored in `~/.craftcrew/craftcrew.db` (`tasks`, `sessions`, `projects`, `phases`, `approvals`, `events`), in the session folder
(`crew.md`, `plan.md`, `phases/NN-<id>/report-v<K>.md`, `.craftcrew/versions/<app>.json`) and in memory (`Runner.running` with
the cancel flags, `LimitTracker`, rebuilt from the last `limit_reached` event at start: `daemon/runner.rs:315-323`).

| Machine | States and who moves them |
| --- | --- |
| **Task** (`tasks.state`) | `queued` → `running` (scheduler, `daemon/runner.rs:395`) ⇄ `waiting_approval` (`approvals.rs:90`, back at `110`) → `done` / `failed` / `cancelled` / `limited` (`finish`, `runner.rs:423`). `limited` → `running` when the limit passed (same scheduler, prompt `RESUME_PROMPT`). `queued`/`limited` → `cancelled` at once (`cancel_one`, `839-846`); a running one is flagged and ends `cancelled`. `failed`/`cancelled`/`limited` → `queued` (`tasks.resume`, `862-875`). `running`/`waiting_approval` → `failed` "interrupted" at start (`recover`, `287-309`). A skipped crew step is inserted already `cancelled` (`crew.rs:471-501`). A `done` plan of a crew can become `failed` (`crew.rs:276-286`) or `cancelled` (`crew.rs:635-644`). |
| **Session message** (derived, not stored) | Open while one of its tasks is not terminal or is `limited` (`sessions::busy`, `sessions.rs:441-444`), or a crew's plan is `done` with no ended answer (`crew::is_open`, `crew.rs:192-200`). One at a time: `sessions.send` refuses the next (`sessions.rs:486-493`). |
| **Crew message** (tasks sharing `batch_id`; `crew::advance` under `crew_lock`) | coordinator → not valid: one retry → not valid again: `failed` (`check_plan`, `crew.rs:218-238`) · asks or talks: ends there (`asks`, `206-209`) · valid: steps, each queued when its needs are `done`, skipped when a need ended otherwise (`338-341`), one per app at a time (`347`), one at a time for Gemini (`352`) → when every step ended, the answer (`merge`, `393-416`) → closed when the answer ended. |
| **Project** (`projects.state`; all moves under `phases_lock`) | `planning` → `plan_review` (valid plan) · stays `planning` with `asking` (planner asked, `phases.rs:214-220`) · `failed` (task failed, or not valid twice) · `cancelled` (plan task cancelled, `707-711`). `plan_review` → `running` (approve: phase 1) · `planning` (improve, version+1) · `declined`. `running` → `phase_review` when the phase's message ended (`phase_ended`, `885-973`). `phase_review` → `running` (improve, run again, `start_next`, Auto-next) · `done` (every phase approved, `1028-1032`). `done` → `running` (improve an approved phase). Any open state → `cancelled` (`phases.cancel`, `1483-1517`). |
| **Phase** (`phases.state`) | `pending` → `running` → `review` or `failed`. `review` → `approved` (files locked by hash) · `running` (improve, iteration+1) · `declined`. `failed` → `running` (run again) · `declined`. `approved` → `running` (improve; dependents become `stale`, `reopen` `1068-1086`) · `declined`. `stale` → `approved` (keep) · `running` (rebuild). `declined` → `running` (start over). |

### Where state can stay stuck

1. **Phase `running` with no task.** `run_phase` stores `running` (`phases.rs:1554-1560`) before the task exists and its id is
   stored (`1564-1565`). A crash between leaves `task_id` empty: `reconcile` → `phase_ended` returns at `888`. Decide and
   `start_next` then answer "phase N is still working"; only `phases.cancel` gets out (SES-07).
2. **Task `running` in the database with no process.** `run_task` that cannot read its task drops the map entry and returns
   (`daemon/runner.rs:445-451`); an approval's waiter restores `running` after a check that is not atomic (`approvals.rs:106-111`).
   The session stays busy until `tasks.cancel` or a restart (SES-06).
3. **A hung CLI.** No wall-clock limit and no stall detection (`agents/run.rs` has only the cancel timings; the config has only
   `approval_timeout_s`). The task stays `running`, its app window is taken, its session is busy (SES-08).
4. **A limit that lasts days.** A `limited` part keeps the session busy until the reset; with no reset time it retries every
   30 minutes (`agents/limits.rs:36`). The job cannot move to another agent (SES-14).
5. **A step waiting for an app another session holds.** It is `queued` with no reason told (`core/runner.rs:212`); the whole
   crew message waits behind it.
6. **A part that ran out of turns.** The message ends, half done; resuming the part changes nothing (SES-02, SES-03).
7. **A cancelled or failed project.** It cannot be reopened (`phases.rs:1199-1201`); a new plan starts from nothing (SES-20).
8. **Approvals of a task the restart ended.** Nobody decides them; they are listed as waiting for good (SES-17).
9. **A planner that asked and got no answer.** `planning` + `asking`: every plain message is taken as the answer. By design;
   the way out is `phases.cancel`.
10. **An automatic run that stopped.** `phase_review` with `stopped_reason`. By design; it waits for the user.

## Findings

Evidence is `file:line` in this repo (paths under `crates/` unless they start with `apps/`). "Real use" numbers come from this
machine's database, read with `sqlite3 "file:$HOME/.craftcrew/craftcrew.db?mode=ro&immutable=1"` (output below).

| ID | Severity | Type | Where | What is wrong | Suggested fix | Size |
| --- | --- | --- | --- | --- | --- | --- |
| SES-01 | high | bug | `daemon/src/phases.rs:583-587`, `core/src/repo/projects.rs:131-136` | `answer_questions` adds the user's reply to `brief.request` and the attached files to `brief.folders`, sets `p.brief_json`, then calls `update_project`, whose `UPDATE` has no `brief_json` column (only the `INSERT` at `projects.rs:100` writes it). So every phase gets the request without the answers and without the files the planner asked for. The docs promise the opposite (`ARCHITECTURE.md` › Work in phases: "`Brief.request`, with their answers to the planner"). The only test of this path cancels before a phase runs (`apps/craftcrew/tests/phases.rs:627-662`). | Store `brief_json` in `update_project` (or a `set_project_brief`); test that phase 1's prompt has the answer and its task has the folders. | S |
| SES-02 | high | bug | `agents/src/adapter.rs:148-152`, `daemon/src/crew.rs:338-341`, `core/src/config.rs:65` | A part that reaches `max_turns` (40) ends `failed`. In a crew every step that needs it is skipped and the answer is written anyway. Real use: 86 of 88 failed steps failed this way, 87 steps were skipped, 76 of 255 answers were written over a step that did not finish; 94 of 99 failed agent tasks are this. All 1309 agent tasks ran with the default: `sessions.send` takes `max_turns` (`sessions.rs:81`) but the window sends it only with a retry (`ui-egui/src/sessions_screen.rs:165`) and only `craftcrew run` has `--max-turns`. The error is only text, so nothing can tell "out of turns" from a crash. | A typed end reason on the task; a session part that ran out of turns goes on by itself (as a limited one does) up to N times before it fails; a higher default for session work; tell the coordinator how big a step may be. | M |
| SES-03 | medium | bug | `daemon/src/runner.rs:293`, `862-875`, `765-769`; `crew.rs:296`; `phases.rs:642-646`, `421-427` | Resume and Continue are not wired into crews and phases, though the errors recommend them. `tasks.resume` of a step reruns the agent, but `advance_batch` returns once an answer exists; of a phase task, `advance` acts only on `(Phase, Running)`, so the finished work gets no report and the phase stays `failed`. "Continue" on a phase task becomes a read-only talk task ("Change nothing now", `phases.rs:536-539`; "continue" is not a yes for `proposal::from_go`). After a restart an interrupted step is failed, its dependents skipped and the answer written (`runner.rs:292-313`): the rest of the message is lost though the agent's session is saved. | `recover` requeues interrupted session parts that have an agent session (once); `tasks.resume` of a part reopens its message (skipped steps and the answer are superseded; the phase goes back to `running`); errors of session parts name the action that works. | M |
| SES-04 | medium | bug | `daemon/src/runner.rs:878-887`, `683-687`, `423-438`; `phases.rs:707-711` | A graceful daemon stop (shutdown, self-update) cancels the agents, so their threads end `Cancelled` and call `finish`: the journal says "cancelled", a crew skips and queues its answer for the next start, and a plan being written makes the whole project `cancelled` for good. The header says the opposite ("the tasks are marked at the next start", `runner.rs:877`). | While the server is stopping, a task thread does not call `finish`: the task stays `running` for `recover` ("interrupted", resumable). | S |
| SES-05 | medium | bug | `daemon/src/sessions.rs:486-493`, `813-852`; `ipc/src/server.rs:129`; `daemon/src/runner.rs:862-875` | `sessions.send` checks that the session is free and inserts the task with no lock between; the server runs one thread per connection, so the window and `craftcrew session send` / MCP `session_send` at the same moment both pass: two messages (or two projects, the check at `sessions.rs:566` is outside `phases_lock` too) work in one folder and one app window. `tasks.resume` requeues an old message of a session without checking that the session is free. | One `sessions_lock` (per session) around check and insert in `send`, `phases::start` and `tasks.resume`; a test with two sends at once. | S |
| SES-06 | medium | bug | `core/src/repo/tasks.rs:238-246`, `318-324`; `daemon/src/runner.rs:383-396`, `839-846`; `approvals.rs:106-111`; `crew.rs:629-652` | `set_task_state` and `finish_task` update whatever the state is. (a) The scheduler reads the queue, then sets `running`; a cancel in between has already stored `cancelled` and the task runs anyway. (b) An approval's waiter checks `waiting_approval`, then sets `running`; a task that ended in between is `running` again with no process. (c) `cancel_message` reads the batch under the lock and cancels outside it; a coordinator that finishes in between is "already ended" and its plan goes on. | `claim_task` (`UPDATE … WHERE state IN ('queued','limited')`, start only when a row changed); a guarded `finish_task` and approval restore; cancelling a message marks it cancelled first. | S |
| SES-07 | medium | bug | `daemon/src/phases.rs:1554-1565`, `888`, `674` | A crash between "phase is running" and "its task id is stored" leaves a first run with no task (stuck, see the list above), and a later run with the **previous** run's `task_id`: `reconcile` → `phase_ended` then writes the old answer as `report-v<K+1>.md` and puts the phase in review. | `reconcile`: a running phase whose task is missing, or whose task's `PhasePart.run` is not the row's iteration, goes back to what it was, with a `stopped_reason`. Store the task id in the same transaction where possible. | S |
| SES-08 | medium | gap | `agents/src/run.rs` (no timeout), `core/src/config.rs:35`, `daemon/src/runner.rs:666-683` | An agent run has no time limit and nobody notices one that stopped producing events. Real use: 121 tasks ran over 10 minutes, 9 over 30, the longest 9460 s. `TaskSummary` has no "last activity", so the window cannot tell work from a hang. | Keep `last_event_at` per running task; `sessions.stall_minutes`: after it, push "stalled" with the last tool call, and offer cancel or resume; optional hard limit per message. | M |
| SES-09 | medium | perf | `daemon/src/phases.rs:983-1006`, `938`, `1764-1791`; `lib.rs:140` | Every approval rehashes all locked files of all other approved phases and hashes up to 2000 files of the run; every phase end hashes all locked files again (`changed_locks`). All of it runs under the one `phases_lock` of the daemon and on the IPC thread of `phases.decide`. With renders of hundreds of MB this is seconds to minutes per click, and it stops other sessions' phase moves. | Keep size and mtime beside each hash and rehash only what changed; hash outside the lock; a lock per project. | M |
| SES-10 | medium | bug | `core/src/runner.rs:660`, `prompts/coordinator.md:8,18,45`, `daemon/src/crew.rs:592-597`, `daemon/src/runner.rs:550-555`; `agents/src/claude.rs:76`, `codex.rs:106-107`, `gemini.rs:111-112` | Instructions are sent only when a conversation starts, yet three things in them are one message's: the app notes are those of the first task's apps (a one-agent session that starts without PhotoCraft never learns "use `app.open` / `app.save`"); the coordinator's `{apps}`, `{app_ids}` and `{results}` are the first message's (later notes give display names, not ids); `## Narrator` keeps the first voice after `sessions.set_narrator`. | Session instructions carry every app's note; the note of each message names the app ids and the narrator. | S |
| SES-11 | medium | gap | `core/src/journal.rs:35-42`, `79`, `123-134`, `204-240`; `daemon/src/sessions.rs:1044`; `crew.rs:526-530`, `614-621` | The journal is what a fresh conversation knows, and it loses results in media work. `**Files:**` is every file changed by mtime anywhere in the folder since the task started, sorted by name and cut at 30: a frame sequence in `assets/` or `work/previews/` pushes the result in `<app>/v<K>/` behind "… and N more"; steps running at once list each other's files; the coordinator sees the first 60 files by name. Agents get 6000 characters of it (one entry can be about 3400). `append` writes a second entry for a task that runs twice (29 tasks here ran twice). | Build the entry from the results manifest (SES-12): results first, then counts per folder; `tail` keeps only the newest entry of a task. | M |
| SES-12 | medium | gap | `proto/src/lib.rs:630-632`, `core/src/hub.rs:488,510`, `proto/src/phases.rs:103-112` | Nothing records what a message made as data. There is the journal's text, a phase report's `files` / `previews` (strings, phases only), and `FileWritten {path}` from transfer, narrate and fetch only (not from an app's export). No kind (image, video, audio, document), no "final or working file", no size, duration, poster frame, version or phase. A gallery would have to guess from file names. | A results manifest per message, written by the daemon when the message ends, and `sessions.results`. | M |
| SES-13 | medium | gap | `daemon/src/sessions.rs:534,552`; `core/src/runner.rs:196-198,212`; `daemon/src/crew.rs:347,352`; `phases.rs:278-287`; `proto/src/phases.rs:265-273` | Little can run at once. A one-agent message with no app named holds every installed app's window, so no other session can work meanwhile. Two steps of one app run one after the other; a Gemini crew runs one step at a time. Phases run strictly one at a time, and `needs: []` means "the phase before", so independent phases cannot be written. Headless sessions, the only way to two documents of one app, exist for `craftcrew run --agent both` and recipes, never for a session. There is no "make N variants". | Take an app's window when the hub first uses it; variants as headless parts of a message; phases that may run side by side. | L |
| SES-14 | medium | gap | `daemon/src/sessions.rs:441-444`, `agents/src/limits.rs:36`, `daemon/src/phases.rs:89`, `crew.rs:364` | A limit hit mid-job blocks the session until the reset (hours, or days for a weekly limit); a project and a crew are bound to one agent, so the work cannot go on with Codex or Antigravity. Only 1 `limit_reached` event here so far, so this is by reading. | `sessions.on_limit` = wait, ask or switch; "go on with another agent" for a part (fresh conversation, the journal carries the context). | M |
| SES-15 | medium | gap | `daemon/src/sessions.rs:785-799`, `phases.rs:1602-1612` | The fresh-start rule has holes: it is checked only between messages; never for `Lane::Exact` (Improve and Run again of a phase, a crew's retry and answer); never for Codex, which reports no context size. An Improve loop on one phase, or a Codex lane, grows without a bound. Real use: 301 tasks ended above the 150 000 limit, the largest at 460 269. | A size estimate for agents without one (turns, input tokens); the limit applies to an Improve run whose previous run did not ask; such a run starts afresh with the report and the files. | M |
| SES-16 | low | bug | `daemon/src/runner.rs:853-859`, `crew.rs:393-416` | `tasks.cancel_all` stops at the first task that ended meanwhile (`map(cancel).collect::<Result<_>>()` is lazy), and it cancels a crew's steps one by one: when the last one ends, the answer is queued and runs after "cancel all". | Cancel by message (through its coordinator) first; collect errors and go on. | S |
| SES-17 | low | bug | `daemon/src/runner.rs:289-304`, `838`; `sessions.rs:326-334` | `recover` fails tasks that were waiting for approval but never decides their approvals: they stay in `approvals.list` and under the message in `sessions.get`. `finish` does not close a task's approvals either (only cancel does). | Deny the waiting approvals of a task when it ends, and at `recover`. | S |
| SES-18 | low | bug | `daemon/src/runner.rs:556`, `core/src/skills.rs:522-538` | Every task start removes and rewrites each skill folder in `<session>/.claude/skills`, the folder the other steps of the message are working in at that moment. | Rewrite only when the content changed (a hash in the marker), or write beside and rename. | S |
| SES-19 | low | debt | `daemon/src/runner.rs:575-583` | `~/.craftcrew/prompts/` gets two files per task and is never cleaned: 2436 files, 20 MB here; the database is 131 MB with 129 392 events and no retention. | Remove a task's prompt files when it ends (keep the last N for debugging); a retention setting for events. | S |
| SES-20 | low | gap | `daemon/src/phases.rs:1199-1201`, `310-322` | A cancelled or failed project cannot be reopened. A new Plan first moves `plan.md` and `phases/` aside and loses approvals and locks. | `phases.reopen` for a project that has a plan: back to `phase_review`. | S |
| SES-21 | medium | ux | `prompts/phase.md:43`, `prompts/planner.md:44-45,65`, `proto/src/phases.rs:109` | The prompts contradict each other on video previews: "a preview is a picture (PNG) or the document", while the planner's own example has `"preview": "preview.mp4"` and the type says "Pictures (or clips)". | A preview is a picture, a clip, an audio file or the document; a clip comes with a poster frame. | S |
| SES-22 | low | ux | `prompts/planner.md:35,60-65`, `prompts/phase.md:36-37`, `core/src/layout.rs:189` | The planner is told a phase's `id` "names the phase's folder" (that folder holds only reports) and its examples name bare files (`script.md`, `preview.mp4`), while agents are told never to save at the top of the folder. Where a no-app phase saves `script.md` is left to chance. | Say it: results in the version folder, text deliverables in `work/`, reports are CraftCrew's. | S |
| SES-23 | medium | ux | `prompts/agent.md:54-56`, `prompts/coordinator.md:25` | Nothing tells a coordinator how much fits in one step, or an agent how to do long work: wait for a render, what to do when a job times out, how to handle many files in few calls. Steps are routinely too big (SES-02). | A step budget in `coordinator.md` and `planner.md`; a "Long work" section in `agent.md`. | S |
| SES-24 | low | docs | `docs/ARCHITECTURE.md` › Sessions; `core/src/journal.rs:39,42`; `daemon/src/runner.rs:545-548,702,877`; `core/src/runner.rs:35-40` | The docs say the journal keeps 300 and 1200 characters (the code: 600 and 1600) and that a coordinator gets "no skills" (it gets them, and `coordinator.md:29` tells it to read them). Two doc comments sit on the wrong item. | Correct with the tasks that touch them. | S |

### Evidence from real use

```text
$ sqlite3 "file:$HOME/.craftcrew/craftcrew.db?mode=ro&immutable=1" "<query>"
agent tasks | 1309      agent failed | 99      agent failed on turns | 94
steps | 668      steps failed by max turns | 86      steps failed other | 2      steps skipped | 87
merge after a step that did not finish | 76      merges | 255
max_turns | default | 1309          (no agent task ever had its own)
tasks >10min | 121    tasks >30min | 9    longest done task 9460 s    most turns in one task 432
done with ctx>150k | 301 (max 460269)    fresh | context 242, phase 17, user 3
tasks with >1 session_started | 29      limit_reached events | 1      pending approvals | 0
projects | 4 (done 3, phase_review 1), none whose brief has "then said"; no plan task asked a quiz
$ ls ~/.craftcrew/prompts | wc -l   → 2436        $ du -sh ~/.craftcrew/prompts   → 20M
```

### Tests: what they cover and what they do not

`apps/craftcrew/tests/sessions.rs` (7), `crew.rs` (10), `phases.rs` (14), `phases_cli.rs` (2) cover the happy paths well:
lanes and resuming, the note, the sorted folder, the journal, fresh start by context, plan and retry, quiz and talk,
templates, a failed step skipping its dependents, cancelling a coordinator, every decision, stale phases, both auto modes
and each reason an automatic run stops. Not covered:

- a restart: no test starts a daemon over a crew or a project in the middle (`crew::reconcile`, `phases::reconcile` and the
  session part of `recover` have none; `tests/runner.rs:242` covers one plain task, made by editing the database);
- a graceful stop with a task running; a limit in the middle of a crew or a phase; a part that runs out of turns;
- `tasks.resume` and `tasks.continue` of a step, a phase task or an old message;
- two `sessions.send` at once; cancel racing the scheduler; `tasks.cancel_all` with a crew open;
- the planner's answers and attached files reaching a phase (SES-01);
- Gemini or Codex in a crew or in phases (every fixture is Claude's; the one-step-at-a-time rule for Gemini has no test);
- a session's second message with other apps than its first (SES-10); a journal with more than 30 files.

## Gaps toward the goal

- **Video editing.** A video phase is long, makes many files and ends in a render. Today it meets a 40-turn cap that fails
  it, a preview that must be a PNG, a 10-minute job limit in the hub (`craft/src/control.rs:35`, `daemon/src/official.rs:32`;
  hub audit) and no progress the window could show. Nothing says "rendering, 40 %" or "no event for 12 minutes".
- **Image editing in bulk.** No batch: "resize these 200 photos" is one conversation with one turn budget. Recipes run fixed
  steps; a session cannot fan a prompt out over files with a count of done and failed.
- **AI creation with variants.** "Four versions of the key visual" cannot run side by side: one message at a time, one task
  per app window, no headless parts in a session, and nothing that marks files as variants of one request to pick from.
- **Three agents.** A session can send each message to another agent, but a project and a crew are bound to one, there is
  no failover on a limit, Codex and Antigravity get no fresh start by size, and Antigravity crews run one step at a time.
- **A gallery.** The window has only paths in text. It needs typed results per message: kind, app, version, phase, final
  or working file, poster frame, which request and which variant.
- **Recovery.** Long jobs meet restarts and updates. Today a restart loses the rest of a multi-app message and a graceful
  stop cancels a plan; resume exists for a plain task only.

## Proposed tasks

Ordered by value. Sizes: S up to half a day, M one to two days, L more.

**T1. Keep the planner's answers and attached material in the project** (SES-01) — S
- Why: the user answers the plan's questions and adds the product photo or logo; the phases never see either.
- What: write `brief_json` in `update_project` (or add `set_project_brief` and call it in `answer_questions`); nothing else changes.
- Files: `crates/core/src/repo/projects.rs`, `crates/daemon/src/phases.rs`, `apps/craftcrew/tests/phases.rs`.
- Acceptance: a test where the planner asks, the reply has text and a folder, the plan is approved: phase 1's prompt has
  "The user then said" with the reply, and its task's `folders` has the folder; a repo test reads back a changed brief.
- Depends on: nothing. Parallel with: everything.

**T2. Running out of turns is not a failure** (SES-02, SES-23) — M
- Why: the largest cause of lost work in real use; it will be worse for video.
- What: `tasks.end_reason` (`out_of_turns`, `limit`, `interrupted`, `cancelled`, `error`), set by the runner from the
  adapter's result. A session part (a lane message, a step, a phase run) that ends `out_of_turns` is requeued with
  `RESUME_PROMPT`, up to `sessions.auto_continue` times (default 2), then fails as today. `sessions.max_turns` (default 80)
  for session work; `sessions.send {max_turns}` from the window's Options. `coordinator.md` and `planner.md` say what fits
  in one step; `TaskSummary.end_reason` for the window.
- Files: `crates/agents/src/{adapter,run,claude,codex,gemini}.rs`, `crates/daemon/src/{runner,crew,phases}.rs`,
  `crates/core/src/{config,db}.rs`, `crates/core/src/repo/tasks.rs`, `crates/proto/src/ipc.rs`, `crates/core/src/prompts/*.md`,
  `crates/testkit` (a fixture that ends on max turns), `docs/ARCHITECTURE.md`, `docs/GUIDE.md`.
- Acceptance: a crew test where step 1 runs out of turns once and then finishes: step 2 runs (not skipped), the answer
  names both; with `auto_continue = 0` it behaves as today; the same for a phase run; the journal has one entry per part.
- Depends on: nothing (touches the same lines as T4: do T2 first). Parallel with: T1, T5, T7, T8.

**T3. Guarded task states and one sender per session** (SES-05, SES-06, SES-16) — S
- Why: unguarded writes let a cancelled task run, leave a task running with no process and let two messages start at once.
- What: `claim_task` and a guarded `finish_task` in the repo (return whether a row changed); the scheduler starts only what
  it claimed; the approval restore uses `WHERE state = 'waiting_approval'`; a per-session lock around check and insert in
  `sessions::send`, `phases::start` and `runner::resume` (which also refuses while the session is busy); `cancel_all`
  cancels crews through their coordinator and does not stop at an error.
- Files: `crates/core/src/repo/tasks.rs`, `crates/daemon/src/{runner,approvals,sessions,phases,crew,lib}.rs`, tests in
  `apps/craftcrew/tests/{sessions,runner,crew}.rs`.
- Acceptance: repo tests for each guarded move; two `sessions.send` from two clients at once: exactly one is accepted;
  `tasks.cancel_all` with a crew open leaves no queued answer; `tasks.resume` of an old message of a busy session is refused.
- Depends on: nothing. Parallel with: T1, T5, T7, T8.

**T4. A restart or a stop keeps the message** (SES-03, SES-04, SES-07, SES-17) — M
- Why: long media jobs will meet restarts and updates; today the rest of the message is lost and a plan is cancelled.
- What: while the server is stopping, a task thread leaves its task `running`. `recover`: a session part with an agent
  session is requeued once (`end_reason = interrupted`), others fail as today; waiting approvals of ended tasks are denied.
  `phases::reconcile` repairs a running phase whose task is missing or belongs to an earlier run. `tasks.resume` of a step
  or a phase task reopens its message (supersedes skipped steps and the answer; the phase back to `running`), or is refused
  with the action that works. The "Continue" hint of a session part names that action.
- Files: `crates/daemon/src/{runner,crew,phases,approvals}.rs`, `crates/agents/src/adapter.rs`, tests (a daemon stopped
  and started over a crew and over a phase), `docs/ARCHITECTURE.md` › Sessions, Work in phases.
- Acceptance: tests: stop the daemon while step 1 of 2 runs, start it: step 1 resumes its conversation, step 2 runs, one
  answer; the same for a phase and for a plan being written (the project is still `planning`); no approval is left waiting.
- Depends on: T2 (`end_reason`, the requeue path), T3 (guards). Parallel with: T5, T7, T8.

**T5. A results manifest for every message** (SES-12, SES-11) — M
- Why: the base for the gallery, for a journal that does not lose results, and for variants and batches later.
- What: when a message ends the daemon writes `.craftcrew/results/<n>.json` in the session folder and serves
  `sessions.results {id, message?}`: each file with path, kind (image, video, audio, document, project file, other, by
  extension), bytes, mtime, app, version, role (result in `<app>/v<K>`, asset, work, preview), task, phase and run. A phase
  report's `files` / `previews` mark what the agent called a result or a preview. Hub exports emit `FileWritten` (hub
  owner). The journal's `**Files:**` comes from it: results first, then counts per folder; `tail` keeps the newest entry
  per task; the coordinator's file list is the newest results, not the first 60 names.
- Files: `crates/core/src/{journal,layout}.rs`, new `crates/core/src/results.rs`, `crates/daemon/src/{sessions,crew,methods}.rs`,
  `crates/proto/src/ipc.rs`, tests, `docs/ARCHITECTURE.md`.
- Acceptance: a message that writes 300 frames to `assets/` and one `filmcraft/v1/cut.mp4`: the manifest has 301 entries
  with kinds, the journal entry names `cut.mp4` first and "300 files in assets/"; `sessions.results` returns them; two
  steps at once do not list each other's version folders.
- Depends on: nothing. Parallel with: T1–T4, T7, T8. The gallery UI depends on it.

**T6. Progress and stall detection** (SES-08) — M
- Why: a render or a long edit looks the same as a hang; the user cannot tell and the app window stays taken.
- What: `last_event_at` per running task in the runner; `MessageProgress` in `sessions.answer` and `Push::Session`: parts
  done and total (steps, phases), the current tool call, seconds since the last event, why a queued part waits (app busy,
  agent limited, concurrency). `sessions.stall_minutes` (default 20): the task gets a `stalled` flag and an event; optional
  `sessions.max_minutes` cancels and marks `end_reason = timed_out`. A hub tool `progress {text, done?, total?}` for
  agents to report long work (hub owner).
- Files: `crates/daemon/src/{runner,sessions,app_calls}.rs`, `crates/core/src/{runner,config}.rs`, `crates/proto/src/ipc.rs`,
  `crates/testkit` (uses `FAKE_IDLE_MS`), tests.
- Acceptance: a fake agent idle past the limit: the summary says stalled with the last tool; a queued step says which app
  it waits for; a crew of 3 steps reports 1/3, 2/3, 3/3.
- Depends on: T2 for `end_reason`. Parallel with: T5, T7, T8.

**T7. Per-message facts out of the instructions** (SES-10) — S
- Why: a resumed conversation keeps stale app notes, app ids and narrator.
- What: session instructions list every app's note (or the note carries the notes of the message's apps); the coordinator's
  note names app ids and version folders and `coordinator.md` stops naming one message's apps; the narrator goes into the
  note of each message.
- Files: `crates/core/src/runner.rs`, `crates/core/src/prompts/coordinator.md`, `crates/daemon/src/{runner,crew,narration}.rs`, tests.
- Acceptance: a one-agent session whose second message adds PhotoCraft: the second prompt has PhotoCraft's note; a
  coordinator's second message with another app names its id; a narrator changed between messages is in the next note.
- Depends on: nothing. Parallel with: everything except T8 (same prompt files: do them together or in order).

**T8. Prompts for media work** (SES-21, SES-22, SES-23) — S
- Why: the prompts were written for pictures and short jobs.
- What: previews may be a clip or audio, a clip with a poster frame; where text deliverables and previews go; a step and a
  phase budget; a "Long work" section in `agent.md` (start a render, wait, check the file, what to do on a job timeout, many
  files in few calls, save before the turns run out). Keep the parsing tests of the examples.
- Files: `crates/core/src/prompts/{agent,coordinator,planner,phase}.md`, `crates/proto/src/phases.rs` (doc), `crates/core/src/runner.rs` tests.
- Acceptance: the examples still parse; the planner's example and `phase.md` agree on previews; a test asserts the new sections.
- Depends on: nothing. Parallel with: all but T7.

**T9. Locks that do not rehash the project** (SES-09) — M
- Why: every approval and every phase end rehashes the whole project under the daemon's one phases lock.
- What: `locked_json` keeps `{sha, bytes, mtime}`; a file is rehashed only when size or mtime changed; hashing happens
  before the lock is taken; `phases_lock` becomes a lock per project. Old rows (a bare hash) still read.
- Files: `crates/daemon/src/{phases,lib}.rs`, tests.
- Acceptance: approving phase 3 with 2 GB locked hashes only the new files (counted in a test hook); a decision in one
  session does not wait for another session's approval.
- Depends on: nothing. Parallel with: all but T4 (same file).

**T10. Work side by side in a session** (SES-13) — L, in three parts
- Why: variants and independent parts are the normal shape of creative work.
- What: (a) M: a task takes an app's window when the hub first uses that app, not when it starts, so a message with no app
  named does not hold every app. (b) L: variants: `sessions.send {variants: N}` runs N headless parts of one message (each
  in `<app>/v<K>/variant-<i>/`), shown as one message with a pick; needs `<app>-cli`. (c) M: phases that do not need each
  other may run at once (`"needs": "none"` in the plan; several running rows).
- Files: `crates/core/src/runner.rs`, `crates/daemon/src/{runner,hub,sessions,crew,phases,official}.rs`, `crates/proto/src/{ipc,phases}.rs`.
- Acceptance per part: (a) two one-agent sessions with no app named work at once in different apps; (b) three variants
  finish in three folders and `sessions.results` groups them; (c) a plan with two independent phases runs both at once.
- Depends on: T3; (b) on T5. Parallel with: T6, T11.

**T11. What to do at a limit** (SES-14) — M
- Why: a weekly limit in the middle of a project blocks the session for days though two other agents are free.
- What: `sessions.on_limit` = `wait` (today), `ask` (the part waits with a card: wait, or go on with another agent), or
  `switch:<agent>`; "go on with another agent" restarts the part afresh with the journal, for a step, a phase and a message.
- Files: `crates/daemon/src/{runner,crew,phases,sessions}.rs`, `crates/core/src/config.rs`, `crates/proto/src/ipc.rs`, tests
  with the limit fixture of `tests/runner.rs:201`.
- Acceptance: a Claude step that hits the limit goes on with Codex and the answer says so; with `wait` nothing changes.
- Depends on: T2. Parallel with: T5, T6.

**T12. A batch message: one part per file** — L
- Why: bulk image and clip work does not fit in one conversation.
- What: `sessions.send {each: <folder or files>}`: the daemon makes one part per file (or per chunk) with the same prompt,
  within the concurrency limits, headless where the app allows; progress "37 of 200, 2 failed"; failed parts can be sent
  again; results in the manifest.
- Files: as T10 (b), plus `apps/craftcrew/src` for the CLI.
- Acceptance: 20 files with a fake agent: 20 parts, the limits hold, one failure is retried alone, the manifest has 20 results.
- Depends on: T5, T6, T10 (b). Parallel with: T11, T13.

**T13. A context budget for every conversation** (SES-15) — M
- Why: Improve loops and Codex lanes grow without a bound.
- What: an estimate for agents that report no context (turns and input tokens); the limit applies to Improve and Run again
  when the run before did not ask; such a run starts afresh with the report, the user's comment and the manifest.
- Files: `crates/daemon/src/{sessions,phases}.rs`, tests.
- Acceptance: a fourth Improve over the limit starts a fresh conversation whose prompt has the last report; a Codex lane
  past the estimate starts afresh.
- Depends on: T5. Parallel with: all.

**T14. Housekeeping** (SES-18, SES-19, SES-20, SES-24) — S
- Why: small things that grow or mislead.
- What: remove a task's prompt files when it ends (keep the last 50); rewrite skills only when changed; `phases.reopen`;
  correct the docs and the two misplaced comments.
- Files: `crates/daemon/src/{runner,phases,methods}.rs`, `crates/core/src/skills.rs`, `docs/ARCHITECTURE.md`.
- Acceptance: a test per item.
- Depends on: nothing. Parallel with: all.

## Not verified

- **Nothing was run.** The brief forbids `cargo`, so every finding is from reading the code; SES-04, SES-05, SES-06, SES-07
  and SES-18 are races or crash windows I did not reproduce. For SES-04 I did not measure which wins after a graceful stop:
  the task thread's `finish` ("cancelled") or the process exit ("interrupted" at the next start); the 1.2 s wait in
  `stop_all` favours the first.
- **How each CLI treats instructions on resume.** CraftCrew never sends them again (`claude.rs:76`), so SES-10 holds whatever
  Claude Code would do with a new system prompt file.
- **An approval decided after its task died** (SES-17): whether the hub then still runs the approved action. Hub audit.
- **The cost of hashing** (SES-09) is from the code's shape; I did not time it on real renders.
- **The window.** What it shows for limited, queued or stalled parts, and whether its Send can fire twice: UI audit.
- **Codex and Antigravity at `max_turns`**: CraftCrew stops them itself (`codex.rs:184`); I did not check that their sessions
  resume cleanly after that. Adapter audit.
- **The real-use numbers** are one machine's database (read-only, `immutable=1`); they may include test runs, and with 1
  limit event and no planner quiz they say nothing about SES-01 and SES-14 in practice.
- **`sessions.delete` with a crew between two moves or a project in review** (it checks only busy tasks, `sessions.rs:431`):
  I did not follow what the foreign keys do to the project and its phases.
