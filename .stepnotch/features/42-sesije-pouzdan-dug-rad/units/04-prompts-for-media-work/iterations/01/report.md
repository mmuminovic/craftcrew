---
schema_version: 1
iteration: 1
intent: initial
summary: "The four prompts say how long work is done, how much fits in a step and a phase, where each file goes and what a preview is; tests assert the new sections and that the examples parse"
created_at: 2026-12-08T18:10:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "agent.md names the hub tool `app_wait` (apps-core, wave 1), which is not on this branch: the sentence is true only once crew/apps-core is merged. If that tool's name or arguments change, `## Long work` in crates/core/src/prompts/agent.md must follow."
  - "The skills still tell agents to pass `wait: true` (skills/promo-video, ugc-video, ai-commercial, broll-cutaways): they now contradict the instructions. They belong to the skills' areas; I did not touch them."
  - "Nothing makes the poster frame: the prompts ask the phase's agent to save one (`preview.mp4` and `preview-poster.png`). `media.poster` (video, wave 1) could make it for clips that come without one."
  - "The prompts say a step or phase that runs out of turns fails. That is how it is today; if a later unit makes it resumable, the two budget paragraphs need one sentence changed."
  - "One more commit on this branch after this unit's (7d9b72e): approvals.decide now puts the task back to `running` itself before it answers. It closes a race the full test run showed in `mcp_control::a_task_handed_over_and_followed` (see How it was verified)."
---

## What was done

**`agent.md`** — a new section `## Long work`, with the turn limit moved into it:
- CraftCrew's hub follows exports and renders: never `wait: true` on an app's command; a job that still runs is waited for with `app_wait`; no asking again and again, no starting the same job twice.
- Check the file when the job has ended (there, not empty, what was asked for; a frame and the length for a clip or a sound).
- Many files in few calls (one command, batch tool or script for a series; look at a few, not at all).
- Save before the turns run out (save after each part that works; with few turns left, start nothing new and write what is left).
- Under `## Files`: a result that is only text is a file too (in a session, in `work/`); the journal, the plan and the phase reports are CraftCrew's and are never written by the agent.

**`coordinator.md`** — "A step has a budget": one sitting of one agent, at most `{max_turns}` turns, what a turn is spent on, what happens when they run out, what fits (one document or deliverable; a series only with a batch command), and how to split what does not fit (two steps of one app, the second with `needs`). Text and drafts go in `work/`; no step writes the journal or the reports.

**`planner.md`** — "A phase has a budget", the same rule for phases (more phases, not a bigger one). The phase `id` names the phase and CraftCrew's report folder, not a place for results. `deliverable` says where things go (the app's version folder, `work/`, `assets/`). `preview` is a picture, a clip, a sound or the document, and a clip comes with a poster frame. The example's rough-cut phase names `preview-poster.png` beside `preview.mp4`, and the script is `work/script.md`.

**`phase.md`** — a rule on where each file goes (version folder, `work/`, `assets/`; `plan.md` and `phases/` are CraftCrew's). Previews may be a short clip or a sound; a clip comes with its poster frame, both listed, the clip first. The report's paragraph and its example now agree with the planner (`preview.mp4` and `preview-poster.png`); "a preview is a picture (PNG)" is gone.

**`crates/proto/src/phases.rs`** — doc comments only: what a preview is (`PhaseSpec.preview`, `PhaseReport.previews`, the module text), and the report example's paths moved to the real layout.

**Filling `{max_turns}`** — the coordinator and the planner had no such placeholder before. `crates/daemon/src/runner.rs` fills it for every kind of instructions with the task's own limit (one line). A crew's steps get the coordinator's `max_turns` and the phases get the plan message's, so the number is the one each step or phase will have.

**Docs** — `docs/ARCHITECTURE.md`: three sentences at the places that describe `prompts/agent.md`, `prompts/coordinator.md` and `prompts/planner.md`.

Where the brief and the code differ: the brief lists only the prompt files, `proto/src/phases.rs` and tests in `core/src/runner.rs`. Filling the new placeholder needed the one line in the daemon's `runner.rs`. The core `runner.rs` logic (the apps' notes) is untouched: only tests were added there.

## Files

- `crates/core/src/prompts/{agent,coordinator,planner,phase}.md`
- `crates/proto/src/phases.rs` (comments)
- `crates/core/src/runner.rs` (tests only)
- `crates/daemon/src/runner.rs` (one line), `crates/daemon/src/crew.rs` (one test)
- `apps/craftcrew/tests/{crew,phases}.rs` (one assertion each)
- `docs/ARCHITECTURE.md`
- Separate commit 7d9b72e: `crates/daemon/src/approvals.rs`, `apps/craftcrew/tests/approvals.rs`

## How it was verified

In `/Users/muhamedmuminovic/Desktop/mms/craftcrew-wt/sessions`, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`.

- Criterion 1 (examples still parse): the two tests that parse the questions and the talk examples are unchanged and pass. New: `runner::tests::the_plan_and_the_report_examples_parse_and_agree_on_the_preview` parses the planner's example (`parse_plan` and `validate_plan`) and the phase report's example (`parse_report`); `crew::tests::the_coordinators_example_is_a_plan` parses the coordinator's. Before this unit no test parsed these three.
- Criterion 2 (planner and phase agree on the preview): the same test checks both prompts say "a picture, a clip … a sound", both name the poster frame, the planner's previews are `script.md` and `preview.mp4`, the report's are the clip and its poster, and the old PNG-only sentence is gone.
- Criterion 3 (Long work and the step budget): `runner::tests::the_prompts_teach_long_work_and_the_budget` checks the section and its four rules in the filled agent instructions, and the budget paragraph in `COORDINATOR_PROMPT` and `PLANNER_PROMPT`. Through the daemon: `crew::a_plan_whose_steps_need_each_other` and `phases::a_plan_then_its_phases_one_by_one` now assert the coordinator's and the planner's instructions have "at most 40 turns" and no `{max_turns}` left.
- `cargo test -p craftcrew-proto -p craftcrew-core -p craftcrew-daemon`: 45, 156 + 5, 30 + 8 passed, 0 failed.
- `cargo test -p craftcrew`, in foreground groups: every test binary passed, with one exception on the first run: `mcp_control::a_task_handed_over_and_followed` failed once (it passed 3 times in a row when rerun alone).
- That failure, looked into: six copies at once, 30 runs, 3 failed, each with the task still `waiting_approval` right after `decide_approval` had answered. The call that waited set the state back only when it woke, so a client that decided and asked at once could be told the task still waits. The race was there before this round. Fix (commit 7d9b72e): `approvals::decide` moves the task from waiting to running itself, guarded, unless another approval of the task still waits. After it: six at once, 60 runs, 0 failed; `approvals::allowed_the_call_goes_on` asserts the state right after the decision. Then rerun and passed: approvals, mcp_control, crew, phases, sessions, phases_cli, folders, gemini, hub, install, official_mcp, permissions, recipes, reviews, self_update, session_narrator, tasks_cmd, transfer, tts, updates, headless_app, runner, and `cargo test -p craftcrew-daemon`.
- `cargo fmt --all -- --check`: clean. `cargo clippy -p craftcrew-proto -p craftcrew-core -p craftcrew-daemon -p craftcrew --all-targets -- -D warnings`: clean (run before the approvals fix for all four; after it for daemon and craftcrew). `cargo xtask layers`: OK. `cargo xtask no-api`: OK.
- Commits on `crew/sessions`: 6ba2295 (this unit), 7d9b72e (the approvals fix).

## Not done

- No agent was run with the new prompts (that spends the subscription): whether they change what agents do is not measured here. The tests check that the text is there and that the examples parse.
- Commit 6ba2295 was made by a command that also ran the last test group, so it went in before I had read that group's one failure. The failure is the race above, in code this unit did not change; nothing in 6ba2295 needed changing.
- `craftcrew-ui-egui` and `craftcrew-app` were not built or tested (nothing they use changed); `cargo xtask ci` in full was not run.
