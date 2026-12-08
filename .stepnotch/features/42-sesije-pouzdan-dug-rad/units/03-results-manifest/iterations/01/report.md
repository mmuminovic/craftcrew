---
schema_version: 1
iteration: 1
intent: initial
summary: "Each message of a session has a results manifest (.craftcrew/results/<n>.json), served by sessions.results; the journal's Files line and what a crew is told are made of it"
created_at: 2026-12-08T16:30:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "In the shared folders (assets/, work/) two steps working at once cannot be told apart by time: a file is the step's that ends first, and stays its own unless changed later. Only the apps' version folders are exact. The hub's FileWritten events could make it exact for files written through the hub."
  - "Messages from before this unit have no manifest; sessions.results returns none for them (no backfill: the time windows of old tasks are not reliable)."
  - "No CLI command and no MCP tool reads the manifest yet (the brief names only the IPC method); the UI is wave 2."
  - "A manifest is written for every message, also one that made nothing (talk): its files list is empty."
---

## What was done

**Types** (`crates/proto/src/results.rs`, new; every struct `#[serde(default)]`, unknown `kind` and `role` values read as `other`):
- `ResultFile {path, kind, bytes, mtime, app, version, role, named, task, phase, run}`.
- `FileKind`: `image | video | audio | document | project | other`, by extension (`FileKind::of`); the ArtCraft apps' own documents (`.vectorcraft`, `.ecproj`, `.psd`, …) are `project`.
- `FileRole`: `result | preview | asset | work | other`.
- `ResultsManifest {schema, session, message, tasks, updated_at, files}`.
- `SessionResults {session, manifests}`: the answer of `sessions.results`.

**Core** (`crates/core/src/results.rs`, new):
- `scan(folder, since, until)`: the walk that was `journal::changed_files_between`, now with size, time and place for each file.
- `record(folder, Made)`: called when a task ends. It reads the message's manifest, drops files that are gone, adds the task's files, applies what the phase report names, writes the manifest whole and renames it into place, and returns the task's own files.
- Whose a file is: changed since the task started; in an app's folder only when the task works in that app; a file another task of the message recorded and nobody changed since stays that task's.
- `summary` / `files_line`: results by name first (at most 30), then the rest by folder, named where a folder has up to four files and counted otherwise. Nothing is dropped without being counted.
- `overview(folder, max)`: for the coordinator, the newest results by name, the rest by folder.
- `read`, `read_all`, `present` (only files still on disk, with their size and time now).
- `layout::place(path)` says app, version and role from the path; `layout::state_dir`.

**Journal** (`crates/core/src/journal.rs`): `entry` takes the manifest's files; `**Files:**` is `results::files_line`. `tail` tells a task once, as it ended last (a task stopped by a limit and gone on, or resumed, had two entries); decisions on a task all stay. `changed_files` and `changed_files_between` are gone (moved to `results::scan`).

**Daemon**:
- `sessions::journal` records the manifest (`record_results`, under the new `Daemon::results_lock`, because a crew's steps end at once and share one manifest). For a phase's run it parses the report from the answer and passes its `files` and `previews`.
- `sessions.results {id, message?}` (`sessions::results`, registered in `methods.rs`): `message` is the message's number or the id of one of its tasks; left out, every message that has a manifest, oldest first.
- Crew: a step and the answer are shown each needed step's own files from the manifest (`result_of`), and the coordinator's `## Files in the session folder` is `results::overview` instead of the first 60 names by alphabet.

**Docs**: `docs/ARCHITECTURE.md` › Sessions: a new bullet on the manifest and `sessions.results`; the journal bullet corrected (it said 300 and 1200 characters; the code has 600 and 1600) and its `**Files:**` rule rewritten; the tail rule.

Decisions where the brief left room:
- `sessions.results` returns `SessionResults {session, manifests}` (a list) in both cases, so the answer has one shape. With `message` it holds one manifest, or none when the message has none.
- `message` accepts a task id too, because the window knows task ids, not message numbers.
- Extra to the brief's fields: `named` (the report named the file), `schema` (1), and the role `other` for files outside the three folders (`exchange/`, the top, a declined version).
- The role from the report wins over the place: a file in `work/` named in `previews` is `preview`.

## Files

- New: `crates/proto/src/results.rs`, `crates/core/src/results.rs`.
- Changed: `crates/proto/src/lib.rs`, `crates/core/src/{lib,journal,layout,runner}.rs` (`runner.rs`: one test line, the journal's new argument), `crates/daemon/src/{sessions,crew,methods,lib}.rs`, `docs/ARCHITECTURE.md`.
- Tests: `apps/craftcrew/tests/{sessions,crew,phases}.rs`, `crates/daemon/tests/daemon.rs` (the list of methods: one line, `sessions.results`).

## How it was verified

In `/Users/muhamedmuminovic/Desktop/mms/craftcrew-wt/sessions`, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`.

- Criterion 1: `sessions::what_a_message_made_is_in_its_results_manifest` (through the daemon: 300 frames in `assets/` and `filmcraft/v1/cut.mp4` written while the agent works; the manifest has 301 files, the cut is `video` / `result` / FilmCraft v1, the frames `image` / `asset`; the journal has "**Files:** `filmcraft/v1/cut.mp4`, 300 files in `assets/`"). The same in core: `results::tests::three_hundred_frames_and_one_cut`.
- Criterion 2: the same test calls `sessions.results` by number, by task id and for the whole session, after a file was deleted, for a message with no manifest and for an unknown task.
- Criterion 3: `crew::steps_working_at_once_do_not_list_each_others_version_folders` (both steps running, both files written then; each step's journal entry and each file's task are its own; the answer's prompt has each step's own files) and core `steps_working_at_once_keep_to_their_own_folders`.
- Also new: `phases::a_phases_report_names_its_results_and_previews_in_the_manifest` (3 runs, all passed, after I fixed a race in the test itself: it wrote the files before the phase's task had started), core tests for the report's names, the long list, the overview, the scan, `layout::the_place_of_a_file_says_what_it_is_for`, `journal::the_tail_tells_a_task_once_as_it_ended_last`, proto tests for the kinds and for reading a manifest of another version.
- `cargo test -p craftcrew-proto -p craftcrew-core -p craftcrew-daemon`: 45, 154 + 5, 29 + 8 passed, 0 failed.
- `cargo test -p craftcrew`, in three foreground groups: all 38 test binaries passed, 0 failed.
- `cargo fmt --all -- --check`: clean. `cargo clippy -p craftcrew-proto -p craftcrew-core -p craftcrew-daemon -p craftcrew --all-targets -- -D warnings`: clean. `cargo xtask layers`: OK. `cargo xtask no-api`: OK.
- Commit `84f00ab` on `crew/sessions`.

## Not done

- `craftcrew-ui-egui` and `craftcrew-app` were not built or tested here: `craftcrew-proto` only gained a module, nothing they use changed.
- `cargo xtask ci` in full was not run.
