---
schema_version: 1
iteration: 1
intent: initial
summary: "images_batch: the daemon runs the installed photocraft-cli or lightcraft-cli over a list of image files (convert, resize, develop, actions) into the task's folder, as a hub tool, `craftcrew images`, and the recipe step kind `images` with the recipes convert-folder and resize-folder."
created_at: 2026-12-08T02:51:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Run each operation once against the real photocraft-cli and lightcraft-cli on copies of real files: the argument forms come from the programs' help texts and command lists and were not run on files."
  - "When the ffmpeg-deps agent names its function for approvals of tools without an app, call it in Hub::images_batch for the `actions` operation in place of the direct backend.ask_approval."
  - "A place in the window to start a batch and to see its table (the Recipes screen already runs convert-folder and resize-folder)."
---

## What was done

- **The batch** (`crates/daemon/src/images.rs`, types in the new `crates/proto/src/images.rs`): one operation on many image
  files by the app's installed official command line program, with no agent and no app window.
  `convert` (`photocraft-cli convert`), `resize` (`photocraft-cli run --cmd file.automate.fitImage`, for `fill` `image.crop`
  from the middle), `develop` (`lightcraft-cli render` with `--preset` or `--settings`), `actions` (one
  `photocraft-cli batch --actions` over a folder of numbered links). `magick` and `sips` are not used.
- **Nothing starts before everything is known**: the parameters (`ImagesBatch::check`: a parameter of another operation, an
  unknown one, or two ways to say one size are errors), every input (it exists and is inside the workspace or the task's
  material folders after links and `..` are resolved), the settings or actions file, and the program
  (`official::cli`). Without the program: "`convert` is done by photocraft-cli, which is not installed. Install it with
  `craftcrew install-cli photocraft`; nothing was run."
- **Where it writes**: only `<results>/<out>/` of the task (the task folder, in a session the message's results folder).
  Names are `<stem>_<w>x<h>.<ext>`, the size read from the written file. A name is taken with `create_new` and filled by a
  rename, so nothing is replaced: a taken name gets `-2`, `-3`.
- **Failures**: an input that fails is a row with the program's reason and a line of `errors.txt`; the others go on.
- **While it runs**: a few files at a time, a `FileWritten` event per file, `AgentEvent::Progress {text, done, total}` at most
  once a second, cancelling stops the programs and keeps what was written, one audit record `images_batch`.
- **Three doors with the same parameters**: the hub tool `images_batch` (right after `image_info`); the IPC method
  `images.batch` behind `craftcrew images convert|resize|develop|actions <INPUT…>`; the recipe step `kind = "images"`
  (`command` = the operation, `params` = the rest) with the built-in recipes `convert-folder` and `resize-folder`, which have
  no agent step.
- **The manager's added decisions**: a task without apps now lists `image_info` and `images_batch` beside the media tools;
  the tool's parameters are fixed and written into `skills/photo-batch/SKILL.md` (a table per operation, the naming, the
  sample-then-folder calls); `photo-batch` has PhotoCraft beside LightCraft in `skills::APPS`.
- **After the merge of media-studio (425b11e)**: the writes are decided by `Policy::media` as a media tool that writes
  (`MediaEffect::Write`; `actions` is `MediaEffect::Risky` with `Risk::Code`), and progress is the real
  `AgentEvent::Progress` (the placeholder is gone).
- **The stand-in programs** (`crates/testkit/src/fake_craft/images.rs`): `fake-craft` started as `photocraft-cli` or
  `lightcraft-cli` with a file command reads PNG inputs, writes a PNG of the size the arguments give, logs its arguments,
  fails on what is not an image, and waits `FAKE_CLI_SLEEP_MS` when a test needs a slow one.
- Docs: `docs/ARCHITECTURE.md` (new section "Batch work on image files", the recipe step kind, `image_info` for a task
  without apps) and `docs/GUIDE.md` (the workflow "A folder of photos without AI", the two recipes, the step kind).

## Decisions made on open points

1. Every operation names its results `<stem>_<w>x<h>.<ext>` (plain `<stem>.<ext>` when the written file's header does not
   give a size); the folder under the results is `converted`, `resized`, `developed` or `actions` unless `out` names one.
2. The user's own batch and a recipe step are a task of kind `app_command` (the app whose program does it, no agent) that
   goes through the same `Hub::images_batch`, so the permission mode decides for the user exactly as for an agent: Read
   refuses, Standard and Auto write new files in the task's folder, Dangerous also reads outside the workspace. The results
   stay in the task's folder in every mode.
3. `actions` is risky, since an action list can run any PhotoCraft command: Standard asks (an approval for PhotoCraft, action
   `images_batch.actions`), Auto refuses, Dangerous allows. The approval goes through `backend.ask_approval` until the
   ffmpeg-deps function for tools without an app is named.
4. A batch where a file failed, or one that was stopped, ends `craftcrew images` with exit code 5; the task is `done` when
   at least one file was written and `failed` when none was.
5. `craftcrew images` has no `--task` or `--session` flag: each run is a new task. In a session the agent's tool writes into
   the message's results folder.
6. A folder given as input is not recursive (its own images, hidden names and links left out); at most 2000 files.
7. Without `enlarge` nothing is enlarged. A picture smaller than a `fill` frame keeps the frame's proportions at the size
   it has. One side given is Fit Image in a frame whose other side is 30 000 px.
8. The recipe step reuses `command` and `params` (no new step fields); an unknown key in `params` is an error when the
   recipe is read. A missing program fails the step; it is not skipped.
9. The program must be the one of the installed app's version (`official::cli` as it is; `official.rs` was not changed).
10. At most four programs at once (half the processors).

## Files

- New: `crates/proto/src/images.rs`, `crates/daemon/src/images.rs`, `crates/testkit/src/fake_craft/images.rs`,
  `apps/craftcrew/src/images_cmd.rs`, `apps/craftcrew/tests/images.rs`, `recipes/convert-folder.toml`,
  `recipes/resize-folder.toml`.
- Changed: `crates/proto/src/lib.rs`, `crates/core/src/hub.rs`, `crates/core/src/skills.rs`, `crates/daemon/src/hub.rs`,
  `crates/daemon/src/lib.rs`, `crates/daemon/src/methods.rs`, `crates/daemon/src/recipes.rs`,
  `crates/recipes/src/{model,validate,resolve,catalog}.rs`, `recipes/schema.json`, `crates/testkit/src/fake_craft/mod.rs`,
  `apps/craftcrew/src/lib.rs`, `apps/craftcrew/src/recipe_cmd.rs`, `crates/ui-egui/src/recipes_screen.rs` (one line: the
  label of the new step kind), `skills/photo-batch/SKILL.md`, `docs/ARCHITECTURE.md`, `docs/GUIDE.md`.
- Tests changed for the new tool, method and recipes: `crates/daemon/tests/daemon.rs`, `crates/recipes/tests/recipes.rs`,
  `apps/craftcrew/tests/{hub,recipes,crew,phases,sessions,media_engine}.rs`.
- Commits on `crew/image`: `b453eda`, the merge `425b11e` (it also holds the switch to `AgentEvent::Progress`), `cda81f1`.

## How it was verified

All in the worktree, in the foreground, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`.

- `cargo fmt --all -- --check`: clean.
- `cargo clippy -p <crate> --all-targets -- -D warnings` for `craftcrew-proto`, `craftcrew-testkit`, `craftcrew-recipes`,
  `craftcrew-core`, `craftcrew-daemon`, `craftcrew`, `craftcrew-ui-egui`, `craftcrew-app`, `xtask`: clean.
- `cargo test -p craftcrew-proto` (64 passed), `-p craftcrew-testkit`, `-p craftcrew-recipes` (the schema is current),
  `-p craftcrew-core` (264 passed), `-p craftcrew-daemon` (82 and 11 passed), `-p craftcrew-ui-egui`: all pass.
- `cargo test -p craftcrew --no-fail-fast` (the whole CLI suite): every target passed except `--test images`, where one
  test failed once. The cause was in the stand-in program: several of them appended to one log file with two writes each,
  and a line was torn. Fixed (one write per line); `cargo test -p craftcrew --test images` then passed six times in a row.
  The whole suite was not run again after that fix, which touched only the stand-in's log line.
- `cargo xtask layers`: "14 crates, no layer violations". `cargo xtask no-api`: "no API dependencies".
- Acceptance 1: `three_inputs_give_three_outputs_in_the_task_folder_and_a_table` (three files of the size asked in
  `<workspace>/tasks/<id>/resized/`, the table, the program's arguments, the originals as they were).
- Acceptance 2: `a_taken_name_gets_a_number_a_failed_input_does_not_stop_the_others_and_a_path_outside_is_refused`.
- Acceptance 3: `nothing_runs_without_the_program` (the install line, no task, no program started).
- Also: `develop_and_an_action_list_run_their_programs`, `an_agent_runs_a_batch_through_the_hub_also_without_apps`,
  `the_folder_recipes_run_without_an_agent`, `cancelling_the_task_stops_the_batch_and_keeps_what_was_written`.
- The help texts of `craftcrew images` and `craftcrew images resize` were read from the built binary, with
  `CRAFTCREW_HOME` and `CRAFTCREW_WORKSPACE` in a temporary folder.

## Not done

- The real `photocraft-cli` and `lightcraft-cli` were not run on files (only their help was read, earlier): whether
  `file.automate.fitImage` and `image.crop` take exactly these parameters in a headless `run` is known from the command
  lists, not from a run. The tests use the stand-in.
- `cargo test -p craftcrew-app` was not run (only clippy); the full `cargo xtask ci` is the manager's.
- The approval for `actions` uses `backend.ask_approval` directly; the ffmpeg-deps function was not named in time.
- No UI for starting a batch; the unit did not ask for one.
- `crates/daemon/src/official.rs` is named in the unit's details but needed no change.
