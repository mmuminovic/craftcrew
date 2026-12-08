---
schema_version: 1
iteration: 1
intent: initial
summary: "The one-picture zoom is replaced by a viewer (crates/ui-egui/src/viewer.rs): name, pixels and size, arrows through the pictures, fit / 100% / wheel zoom / drag, Compare side by side or under a slider, version groups with Compare last two, and Reveal, Transfer, Use as material and Change this."
created_at: 2026-12-08T03:20:00Z
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - "UI agent (41/06): open pictures with viewer::open(state, paths, index); UiState.zoom and tasks_screen::zoom are gone, so a line that still sets state.zoom must become that call when the branches meet."
  - "The Files panel and the task's file list do not show version groups yet: viewer::group_versions(paths) and viewer::version_row(ui, state, thumbs, group) are ready for them (those lists are the UI agent's in this wave)."
  - "A phase's previews are written to the same path on every run, so an earlier run's preview cannot be compared; versions in <app>/v<K>/ can."
---
## What was done

- New module `crates/ui-egui/src/viewer.rs`, drawn once from `CraftCrewApp::ui` over whichever screen opened it (a modal over the whole window):
  - header: the name (with its folder when two pictures have one name), "2 of 5", pixels and size on disk (read from the file's head on a thread of its own, never on the UI thread), Close;
  - arrows (keys and round buttons at the sides, around the ends), Esc closes; the keyboard leaves the composer when the viewer opens, and a focused field keeps its own arrows;
  - "Fit" / "100%" (keys 0 and 1), the wheel and pinch zoom at the pointer (5% to 1600%), a drag moves, a double click goes between fit and 100%; 100% is one picture pixel per screen pixel on any display scale; a larger texture (4096 px wide instead of 1800) is asked for only once the picture is shown larger than the usual one holds; transparent pictures lie on a checkerboard;
  - "Compare": a second picture side by side (moved and zoomed together) or under a slider that is dragged; by default the version before the shown one, else the picture before it; any other one from the "with …" menu; the earlier picture is always on the left; each has its name, version and size in a caption; stepping keeps the comparison for a picture that has versions and ends it otherwise;
  - actions: Show in the file manager, "Transfer to…" (the Transfer screen with the file), "Use as material" (joins `prompt.folders`; the button then reads "In the material" and takes it out), "Change this…" (material + "Change <name>: " in the composer, Sessions screen, the composer gets the keyboard); icons only under 1130 points of width;
  - versions: `group_versions(paths)` groups `name-v1.png` / `name_v2.png` / `name v3.png` and the same name in `v1/`, `v2/` folders (the nearest such folder above the file; a picture without a number beside numbered ones is "original"); in the strip a group is one tile with its count, with a chip per version and "Compare last two"; `version_row` is the same as one row for a list of files.
- Public API: `viewer::open(state, paths, index)`, `open_path(state, path)` (the others are the screenshots of the same message or task, else the pictures of the same folder), `open_versions(state, group)`, `group_versions`, `version_of`, `version_row`, `use_as_material`, `change_this`, `show`; state `UiState.viewer: Option<ViewerState>` in place of `UiState.zoom`.
- The three screens: the Tasks screen's screenshots, a message's screenshots and a phase's previews now open the viewer with their whole list (`sessions_screen::shot` returns whether it was clicked); `tasks_screen::zoom` and its two calls are removed.
- Control channel: `ui.view {paths, index?, compare?: side|slider}` opens the viewer on files (an empty list closes it) and `ui.state` has `viewer`; this is how the screenshots below were taken.
- Docs: `docs/GUIDE.md` › 4 › "Looking at pictures"; `docs/ARCHITECTURE.md` (control channel).

Decisions on open points:
- The viewer is called from `lib.rs` after the shell instead of from the Tasks and Sessions screens: it then works on every screen and cannot stay open unseen after a screen change. The two old calls are deleted, not replaced.
- "Use as material" keeps the viewer open (the next picture can join too) and shows its state on the button instead of a notice, which the viewer would cover.
- The arrows go through every picture in list order, older versions included; the strip shows versions as one tile.
- A picture the window cannot draw (SVG, HEIC) still opens when it is the one clicked: its name, size and the actions are there, with "This picture cannot be shown here".
- No new icon in `icons.rs` (a shared list with a counted `ALL`): the two chevrons of the side buttons and the slider's handle are painted in `viewer.rs`.

## Files

- `crates/ui-egui/src/viewer.rs` (new), `crates/ui-egui/tests/viewer.rs` (new)
- `crates/ui-egui/src/state.rs` (`zoom` → `viewer`, `viewer` in `to_json`), `lib.rs`, `control.rs` (`ui.view`)
- `crates/ui-egui/src/tasks_screen.rs`, `sessions_screen.rs`, `phases_view.rs` (only where the old zoom was opened or drawn)
- `crates/ui-egui/tests/task_screen.rs`, `tests/phases.rs` (the two assertions on `state.zoom`)
- `docs/GUIDE.md`, `docs/ARCHITECTURE.md`

Commit `cf1cbb7` on `crew/image`.

## How it was verified

- `cargo fmt --all -- --check`: clean. `cargo clippy -p craftcrew-ui-egui -p craftcrew-app --all-targets -- -D warnings`: clean.
- `cargo test -p craftcrew-ui-egui`: all pass (62 unit tests, 8 of them new: 7 in `viewer`, 1 in `control`; 23 test files, among them the new `tests/viewer.rs` with 6 tests). `cargo test -p craftcrew-app`: 11 pass. Neither known flaky test failed in this run.
- `cargo xtask layers`: OK, 14 crates. `cargo xtask no-api`: OK.
- Criterion 1: `tests/viewer.rs::the_arrows_go_through_the_pictures_and_esc_closes` (keys, side buttons, strip tile, wheel zoom, drag, 0/1, Esc, Close) and `compare_shows_both_pictures_by_name` (both names as labels side by side and under the slider, the slider follows a drag, another picture from the menu).
- Criterion 2: `tests/viewer.rs::use_as_material_and_change_this_fill_the_prompt` (a real file, no demo) and the unit test `material_and_change_this_fill_the_prompt`.
- Criterion 3: unit tests `versions_are_read_from_the_name_and_from_the_folder` and `versions_of_one_picture_are_one_group_oldest_first`; kittest `versions_are_one_tile_that_opens_the_comparison_of_the_last_two` and `a_row_of_versions_in_a_list_opens_the_comparison`.
- Criterion 4: the app run with `--demo --control 7992`, `CRAFTCREW_HOME` and `CRAFTCREW_WORKSPACE` in `/tmp/cc-img-v`, at 1280 × 800, on five PNG files made for this (a poster, three versions of a logo in `vectorcraft/v1..v3/`, a 2400 × 1600 photo); screenshots read after each change:
  - `/private/tmp/claude-501/s/181451958278/scratchpad/image/viewer/viewer.png` (one picture, the strip with the group of 3 and its chips)
  - `/private/tmp/claude-501/s/181451958278/scratchpad/image/viewer/viewer-compare-side.png` and `/private/tmp/claude-501/s/181451958278/scratchpad/image/viewer/viewer-compare-slider.png` (the comparison, both layouts)
  - `/private/tmp/claude-501/s/181451958278/scratchpad/image/viewer/viewer-zoomed.png` (after `ui.wheel`), `/private/tmp/claude-501/s/181451958278/scratchpad/image/viewer/viewer-menu.png` (the "with" menu; Esc closed the menu and left the viewer open), `/private/tmp/claude-501/s/181451958278/scratchpad/image/viewer/viewer-narrow-failed.png` (1024 × 700, an SVG), `/private/tmp/claude-501/s/181451958278/scratchpad/image/viewer/viewer-demo.png` (the demo's in-memory pictures).
  The screenshots are in the session's scratch folder, not in the repository. Both runs of the app were stopped by me (`pkill` of that one command line).

## Not done

- Version groups are not shown in the session's Files panel or the task's file list: those lists are being rebuilt by the UI agent in this wave, so only the grouping and the row widget are delivered (see follow-ups). In the window the groups are visible in the viewer's strip.
- "An earlier run of the same phase" is compared only when its files are versions (`<app>/v<K>/` or `-v<K>`); previews that a later run overwrote are gone.
- Video is out of scope (the unit says so): a clip in a list of paths is left out of the viewer.
- No screenshot was taken at a display scale of 2; the placement at 2 pixels a point is covered by a unit test only.
