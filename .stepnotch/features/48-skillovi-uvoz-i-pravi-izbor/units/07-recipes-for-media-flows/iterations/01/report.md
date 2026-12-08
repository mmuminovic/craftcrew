---
schema_version: 1
iteration: 1
intent: initial
summary: "Recipes can run the media tools themselves: a tool step (media_run or image_info) without an app or an agent, once for each file of a folder, with a condition, typed variables and an agent step's own skills, template, model, effort and material; three recipes for media flows are built from them."
created_at: 2026-12-08T03:18:28Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "A tool step cannot wait for an approval (there is no agent to answer it): a media call the policy would ask about is refused and the step fails with the hub's reason. Approvals for tool steps are not built."
  - "The three recipes use the real tool pack's argument names (caption, loudness, look, scenes, cut, export) as its reference gives them; the tests run against the stand-in server, which has probe, check, look, cut and export. captions-and-loudness and video-to-shorts were dry-run and checked, not run against the real pack (that needs FFmpeg, a speech-to-text program and, for video-to-shorts, the subscription)."
  - "A tool step's calls run one after another in the daemon (not as a media_job in the background), so a long folder holds the step, not the daemon; the run can be cancelled between files, not inside one call."
  - "An agent step still needs an app: video-to-shorts uses FilmCraft in read-only mode for the choice, so without FilmCraft that step and the ones after it are skipped."
  - "No live screenshot of the Recipes screen could be taken (ui.screenshot answered: no frame was presented, screen locked or window covered); the typed variables are covered by an egui_kittest test that checks where they are drawn."
  - "media-studio has moved on since this branch's last merge (the image agent's images_batch touched crates/recipes too): the merge is done after this report, see the final answer."
  - "The disk reached 117 MB free during the checks and every daemon test failed with a disk I/O error of the database; 1.9 GB of outdated build outputs were removed from this worktree's own target folder only, and the tests were rerun."
---

## What was done

- **Tool step** (`kind = "tool"`): `tool = "media_run"` with `run` (the media tool) and `arguments`, or `tool = "image_info"` with `arguments = { paths = [...] }`. One task per step (`AppCommand`, no apps, no agent) in the run's mode; the instances of its `foreach` are called one after another through that task's hub, so mode, folders and audit are the ones an agent's call gets and one media server serves them all. It reads its own folder, the workspace, the run's `file`/`folder` variables and the step's `folders`; it writes only in its own folder, so the user's files are never changed. An argument that is one template and fills to nothing is left out; one that fills to a number is sent as a number. A call that fails does not stop the others: the step fails with `<file>: <reason>` for each.
- **Loop over files:** `foreach = { files = "<folder>/<pattern>" }` (`craftcrew_recipes::files`: `*`, `?`, `{a,b}` in the file's name, letter case ignored, hidden files left out, not into subfolders, `clip 2` before `clip 10`). `{{item}}` is the whole path, with `{{item.name}}`, `{{item.stem}}`, `{{index}}`. A `foreach` text that reads what a step passed on (`{{steps.x.files}}`, `{{steps.x.output}}`) is cut into lines only, so `My clip 1.mp4` stays one value; lists the recipe or a variable writes are cut at commas and spaces as before.
- **Condition:** `when = "{{…}} == 'text'"` or `!=` on any step. When it does not hold the step is skipped ("`when` does not hold (…)") and the steps that need it are skipped with it; the run is still done.
- **Typed variables:** `type = "file" | "folder" | "choice" | "text"`, `choices` for a choice. A path must be whole and there (checked before the run and in the dry run; the CLI makes a relative one whole), a choice must be one of its values. `recipes.list` gives `kind` and `choices` with each variable.
- **Agent step:** `skills` (given as a session's choice is), `template` (the task's template: its note and skills come with it), `model`, `effort`, `folders`. A skill or template that does not exist is said before the run starts.
- **New templates:** `{{steps.<id>.folder}}`, `{{item.name}}`, `{{item.stem}}`, `{{index}}`.
- **Recipes:** `captions-and-loudness` and `folder-to-contact-sheet` (tool steps only), `video-to-shorts` (scenes → one agent step in FilmCraft, read-only, which answers with the ranges → cut → export for the platform → captions only when asked for).
- **CLI:** `recipe show` prints the variables' types, `only when:`, `tool: …` and what an agent step chooses; `recipe run --dry-run` prints `tool: media_run cut {…}` for each file, "no app, no AI", and whether a condition holds.
- **Window:** the Recipes screen takes a variable's kind from the recipe first (a `file` or `folder` gets "Browse…" whatever it is called; the UI agent's guess from the name stays for recipes that say nothing), draws a `choice` as its values side by side with the default picked, and names tool steps ("tool", "no app, no AI"). The sample state has a recipe with typed variables.
- Docs: `docs/ARCHITECTURE.md` › Recipes (format), `docs/GUIDE.md` › 8 (the three recipes, "Work on files without AI" with an example), the crate doc of `craftcrew-recipes`, `recipes/schema.json` regenerated.

Decisions (no questions asked):
- The shape of a tool step is `tool` / `run` / `arguments`: `run` is the media tool so the hub's tool name and the pack's tool name do not share one field.
- One task per tool step with its calls in sequence, not one task per file: the results are in one folder (`{{steps.x.folder}}`), one media server is started, and the history has one row for "captions for 40 clips".
- Results always go to the step's own folder; a recipe never writes beside the user's files.
- `when` compares two texts and nothing more (no and/or, no numbers): enough for "only if asked" and "only if the step said something".
- A small pattern matcher of my own instead of a new crate.
- Line splitting only for what a step passed on; a list written in the recipe keeps commas and spaces, so no existing recipe changes.
- An agent step's `skills` are looked up through the run (`recipes::step_skills`) and `template` uses the existing `tasks.template` column: no migration.
- A step that failed with `on_fail = "continue"` still passes its folder and files on, so a folder where one clip has no speech still gets its loudness step.
- `craftcrew deps` (not `deps list`, which does not exist) is what the recipes' failure messages name.
- No `skill_run` and no script in a skill (the manager's decision).

## Files

- `crates/recipes/src/`: `model.rs` (`VarKind`, `STEP_TOOLS`, `StepKind::Tool`, `Foreach::Files`, new step fields), `files.rs` (new), `template.rs`, `resolve.rs` (`path_vars`, `when_holds`, `Instance::call`/`call_text`), `validate.rs`, `catalog.rs`, `lib.rs`; `crates/recipes/tests/media_flows.rs` (new)
- `recipes/captions-and-loudness.toml`, `recipes/folder-to-contact-sheet.toml`, `recipes/video-to-shorts.toml` (new), `recipes/schema.json`
- `crates/daemon/src/recipes.rs` (`tool`, `check_choices`, `step_skills`, `when`, typed variables, preview), `crates/daemon/src/runner.rs` (`submit_for`; `selected_skills` reads a step's skills), `crates/core/src/runner.rs` (`StepOrigin`, `enqueue_for_step`)
- `crates/proto/src/ipc.rs` (`RecipeVarInfo.kind`, `.choices`)
- `apps/craftcrew/src/recipe_cmd.rs`; `apps/craftcrew/tests/recipe_media.rs` (new), `apps/craftcrew/tests/recipes.rs` (the list of names)
- `crates/ui-egui/src/recipes_screen.rs`, `recipe_run.rs`, `demo.rs`; `crates/ui-egui/tests/recipe_vars.rs` (new), `tests/consistency.rs`
- `docs/ARCHITECTURE.md`, `docs/GUIDE.md`
- Commit `28a4dd0` on `crew/skills-engine`.

## How it was verified

- Criterion 1: `apps/craftcrew/tests/recipe_media.rs::a_recipe_over_a_folder_runs_once_for_each_file`: a folder "Summer clips" with `My clip 1.mp4`, `My clip 2.mp4` and a text file; the stand-in media server's log has one `cut` for each video with its whole path, the next step gets the two results line by line (two exports, not six), the user's folder is unchanged. Also `crates/recipes/tests/media_flows.rs::a_loop_over_files_runs_once_for_each_file`.
- Criterion 2: `a_condition_that_does_not_hold_skips_the_step_and_what_needs_it`: `look` is skipped with "`when` does not hold (\"no\" == \"yes\")", `sizes` with "step `look` was skipped", the run is done and no `look` reached the server; with `sheet=yes` all four steps are done.
- Criterion 3: the dry run prints `tool: media_run cut {…}` for each file (same test) and for the three new recipes (`the_media_recipes_are_listed_and_dry_run`); the three are listed with no errors, pass the catalog test of the recipes crate, and `folder-to-contact-sheet` runs to its end against the stand-in server.
- Also tested: read-only mode writes nothing and a failed call names its file; an agent step's skills, template, model, effort and folders reach its task and its working folder; wrong choice, missing folder, unknown skill or template are said before the start.
- Criterion 4: `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test` for `craftcrew-recipes` (13 + 12 + 6), `craftcrew-proto`, `craftcrew-core` (279), `craftcrew-daemon`, `craftcrew-ui-egui` (all 26 targets), `craftcrew` (lib and all 50 test targets, in four runs), `craftcrew-app`, `xtask`; `cargo xtask layers`; `cargo xtask no-api`. All passed. `install` (6 tests) and `recipes::list_show_and_dry_run` failed once each: the first because the disk was full (rerun after space was freed: passed), the second because its expected list of recipe names lacked the three new ones (updated). No flaky test failed.

## Not done

- No run against the real tool pack or with a real agent (tests do not use the subscription or FFmpeg here); the argument names of `caption`, `loudness` and `scenes` are from the pack's reference, not from a run.
- No live screenshot of the window (see follow-ups).
- Approvals for tool steps; background jobs (`media_job`) for tool steps.
