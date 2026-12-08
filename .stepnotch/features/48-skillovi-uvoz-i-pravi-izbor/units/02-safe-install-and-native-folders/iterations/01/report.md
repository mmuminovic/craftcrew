---
schema_version: 1
iteration: 1
intent: initial
summary: "Skill copies are put in place by rename and skipped when unchanged (hash in the marker), installs of one daemon take turns, and Codex gets its skills in .agents/skills with one line in its prompt instead of the list"
created_at: 2026-12-08T01:30:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Two tasks of one session that chose different skills still remove each other's copies (a skill 'no longer chosen' by the second is taken from under the first). Unit 04 makes the default choice depend on the task's apps, so this gets more likely; the fix is to remove only what no running task of the folder uses"
  - "Codex loading <folder>/.agents/skills is taken from the probe in the audit of unit 10 (codex 0.171, `codex debug prompt-input`); I did not run codex. Worth one look in `cargo xtask smoke`"
  - "Texts that still say only `.claude/skills`: the comment in the default config (crates/core/src/config.rs:512, apps/craftcrew/src/lib.rs:725) and the Settings › Skills hint (crates/ui-egui/src/settings_screen.rs:227)"
  - "`.claude/skills` is no longer written for a Codex task; copies there from before stay until the next Claude task of the folder"
---

## What was done

- `skills::install_in` (`crates/core/src/skills.rs`) no longer removes a skill's folder to write it again:
  - a skill that is not there is put together in `<.claude|.agents>/.craftcrew-skills-staging/` (`STAGING`, beside the skills
    folder, same disk) and moved in with one rename, so it appears whole;
  - the marker `.craftcrew-managed` is written first and gets `hash: <16 hex>` (FNV-1a over paths and texts) as its last
    line; a copy whose hash matches and whose files are all there with their sizes is not touched;
  - a copy that changed gets only the files that differ, each written beside and renamed over; files the skill no longer has
    are removed afterwards; while that runs the marker has no hash, so a copy that stopped midway is finished the next time
    and never taken for the user's;
  - a copy no longer chosen is renamed into the staging folder, then deleted; leftovers there older than an hour are swept;
  - a link in the skills folder is the user's (never followed, never removed), whatever it points to;
  - installs of one process take turns (`INSTALLING`, a mutex): without it two tasks starting together with different
    versions of a skill undid each other's files. Agents reading the folder never wait.
- Codex (`crates/daemon/src/runner.rs`): its skills go to `<folder>/.agents/skills/<name>/` like Gemini's, and its
  instructions get one line under `## Skills` (`skills::pointer_text_in`: how many, where) instead of name, description and
  path of each. Claude is unchanged (`.claude/skills`), Gemini is unchanged (`.agents/skills` plus its list). Each task now
  installs into one folder, the one its agent reads; before, every task also wrote `.claude/skills`.
- `crates/agents/src/codex.rs` was not touched.
- Docs: `docs/ARCHITECTURE.md` › Skills ("How agents get them", new "Copies in a shared folder"), `docs/GUIDE.md` (four
  places), `skills/README.md`.

## Files

- `crates/core/src/skills.rs` — `install_in`, `Staging`, `install_one`, `content_hash`, `is_intact`, `make_room`,
  `remove_others`, `pointer_text_in`, `STAGING`; six new tests
- `crates/daemon/src/runner.rs` — the folder per agent, the pointer for Codex
- `apps/craftcrew/tests/skills.rs` — Codex assertions rewritten
- `crates/core/src/prompts/agent.md`, `crates/core/src/prompts/coordinator.md` — one line each: "Skills in `.claude/skills`"
  now also names `.agents/skills` for Codex and Gemini (outside the unit's file list; without it Codex was told of a folder
  it no longer gets)
- `docs/ARCHITECTURE.md`, `docs/GUIDE.md`, `skills/README.md`

Public API of `craftcrew_core::skills`: added `pointer_text_in` and `STAGING`; `install`, `install_in`, `index_text`,
`index_text_in` keep their signatures.

## How it was verified

In the worktree, `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`:

- Criterion 1: `two_installs_at_once_never_leave_a_reader_without_a_file` — two threads install 80 times each into one
  folder, alternating two versions of three skills, while a third thread reads every `SKILL.md` and marker in a loop and
  accepts only one of the two whole texts. Passes. Its first version hung (the reader waited for installers of which one had
  panicked); with the lock line commented out the test fails with `left: ["one", "three"]`, i.e. a skill was lost when two
  installs with different versions overlapped. That is what the mutex is for.
- Criterion 2: `an_unchanged_skill_keeps_its_files` — mtimes set an hour back stay through two more installs; then a changed
  file is rewritten while the unchanged `SKILL.md` keeps its time; a removed file goes; file/folder swaps work. Also
  `a_copy_that_stopped_midway_is_finished_the_next_time`, `a_link_in_the_skills_folder_is_the_users`.
- Criterion 3: `cargo test -p craftcrew --test skills` → 4 passed. `skills_reach_the_session_folder_and_both_agents` checks
  for a Codex task: `.agents/skills/poster-rules/.craftcrew-managed` and `graphic-design/.craftcrew-managed` exist, the
  `## Skills` section of its stdin is one line naming the folder, no description or `SKILL.md` path of any skill is in the
  prompt, the user's `by-hand` and the user's own `typography` in `.agents/skills` are untouched, the staging folder is empty
  and `craftcrew show` lists none of it.
- `cargo fmt --all -- --check` clean; `cargo clippy -p craftcrew-core -p craftcrew-daemon -p craftcrew --all-targets -- -D
  warnings` clean.
- `cargo test -p craftcrew-core` → 151 + 5 passed; `cargo test -p craftcrew-daemon` → 29 + 8 passed.
- `cargo test -p craftcrew --test <t>` for both (5), gemini (6), run (7), runner (8), crew (10), templates (2), sessions (7),
  daemon (8), recipes (11), transfer (6), tasks_cmd (6), agents_models (3), doctor (4): all passed.
- `cargo xtask layers` and `cargo xtask no-api` → OK.

## Not done

- Not checked with the real `codex` (no prompt may be sent, and I did not run `codex debug prompt-input` either): that it
  lists `.agents/skills` rests on the other audit's probe.
- Two daemons installing into one folder at the same moment are not serialized (the lock is per process); renames keep a
  reader safe, a lost skill is logged.
- The remaining `craftcrew` integration tests (approvals, phases, hub, …) and the UI crate were not run for this unit.
- `cargo xtask check-windows` not run. `std::fs::rename` over an existing file works on Windows, but a file an agent holds
  open there may refuse it; the skill is then logged and keeps its old text.
