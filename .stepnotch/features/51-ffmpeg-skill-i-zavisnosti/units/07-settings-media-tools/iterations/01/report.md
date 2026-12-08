---
schema_version: 1
iteration: 1
intent: initial
summary: "Settings has a Media tools group (a row per dependency with its state, version, path and what it lacks; Install and Install all missing show the exact commands first and run only after Install now; the installer's step beside a spinner; a failure as selectable text with the log; Check again), and sessions.send says before the agent starts when the message's skill needs a media tool that is missing, with an Install action above the chat."
created_at: 2026-12-08T03:45:00Z
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - "transcribe, images_batch and generate_image still decide through Policy::media and ask in their own way (images_batch and generate_image carry the question on an app; generate_image refuses to ask in a task without an app). They can call Hub::tool_allowed(backend, tool, &effect, &params) instead; the subject Subject::tool(\"generate_image\") already has the label \"Image generation\"."
  - "The sample state (--demo) has no message that lacks a tool, so the Install line above a chat is only seen after a real sessions.send; it was looked at with two temporary lines in the sample state that are not committed."
  - "skills::REQUIRES lists only video-editing (ffmpeg, python, ffmpeg-skill). The speech rows (whisper, whisper-model) are in no line: the captions skill has its own way when they are missing. A skill that does its work with the media tools must get a line, or the test what_a_skill_needs_on_the_computer fails."
  - "deps.install is waited for up to two hours by the window; the daemon allows 60 minutes a step, so an install of several slow steps could outlast the window's wait (the daemon would still finish it; Check again shows the rows)."
  - "The screenshots were taken before the merge with media-studio; on the merged tree the group was only tested (kittest), not looked at again."
---

## What was done

**Settings › Media tools** (`crates/ui-egui/src/media_tools_view.rs`, new; the Settings screen only calls `media_tools_view::show`, placed above Skills at full width):

- A row per row of the dependency registry: title, a state chip (Installed, Missing, Too old, Incomplete, Could not be checked; an optional one that is missing reads "Not installed"), an "Optional" tag, what it is for, the version and the path found (the path chip reveals the file), "It lacks: …" for an incomplete one, the registry's sentence when it says more than that, and for a row CraftCrew cannot install the advice as selectable text.
- **Install** on a row that is not ok and has something to run ("Update" for one that is too old). Its hover says the exact command, the size, what it is, whether a terminal window or the administrator password comes into it, and "Nothing runs before you confirm."
- **Install all missing (N)**: every row that is not ok and can be installed (the same rows `craftcrew deps install --missing` takes, without the ones that are only advice).
- **The confirmation**, in the group itself: both buttons first send `deps.prepare` and show the answer: the steps, "CraftCrew will run exactly this:" with each command as selectable text, the size, notes for a terminal window and the administrator password, the plan's warnings, **Install now** and **Cancel**. Only Install now sends `deps.install`. A plan with nothing to run has no Install now; a plan that cannot be read is shown with Close.
- **While it runs**: a spinner with the current step from `Push::Dep` ("Installing FFmpeg (full build): Pouring … (step 2 of 3)"), a spinner on the rows being installed, the other buttons disabled.
- **The end** stays on each row: "Installed.", that a terminal window is open, or "Not installed: …" as selectable text with the log's path chip. The row is replaced by the one the daemon detected afterwards.
- **Check again** sends `deps.check` and clears what the last install said.
- The rows are asked for once, when the group is first shown on a connected window (`deps.list`). `deps.install` goes on a connection of its own that waits up to two hours (`DaemonLink::call_patiently`, new, in the style of `install_agents`).
- The sample state (`--demo`) has seven rows (FFmpeg incomplete, Python ok, the tool pack missing, whisper and its model not installed, the font and Homebrew ok), builds the plan from the rows' own recipes and installs nothing ("This is the sample state: nothing is installed from here.").

**A message that needs what is missing** (task 3):

- `skills::REQUIRES` beside `COMPANIONS` in `crates/core/src/skills.rs`, with `skills::requires(names)`. One line: `video-editing` needs `ffmpeg`, `python`, `ffmpeg-skill`.
- `deps::lacking_for(d, skills)` in the daemon: the rows that are `missing` or `too_old`, and the sentence.
- `sessions.send` (`send_locked`): the message's skills (or the session's) and its template's skills are looked at after the choice is checked and before the task is queued; the sentence goes into `warnings` and the rows into the new `SessionSent.missing_deps`. The message is still sent. A `talk` message is not warned about.
- The window: the warning is in the line above the chat as before, and under it `media_tools_view::session_note` shows "Not on this computer: …" with **Install**, in the session the message was sent in, while the rows are still missing; Install opens Settings with the confirmation for those rows and brings the group into view. The CLI prints the warning on stderr.

**Decisions**

- The group is a card of its own in its own module (its header is drawn there), so `settings_screen.rs` has one added line and `sessions_screen.rs` one.
- The confirmation is inside the group, not a modal window: everything stays in the module and the commands stay beside the rows they are about.
- A row that could not be checked is not called missing (no warning, but it has Install when it has a recipe).
- Only `video-editing` is in `REQUIRES`. After the merge sixteen more skills name `media_run`, each once, to measure their export with `probe`; their work is done in an app, so they are not in the table and the hub says what is missing when that call comes. The test now holds the table to the skills whose `SKILL.md` sends the agent to `media_tools`.
- The message is sent even when a tool is missing (the user may want the plan; the hub tells the agent the same when it calls a media tool).

**The merge with media-studio (commit 762a733)**, done after the unit's commit because media-studio had moved on with the other areas' wave two. Conflicts in `crates/core/src/hub.rs`, `crates/core/src/db.rs`, `crates/daemon/src/hub.rs`, `crates/ui-egui/src/tasks_screen.rs` and four CLI tests were resolved keeping both sides. Changes in other areas' code that the merge needed:

- `MediaEffect` → `ToolEffect` in the `transcribe`, `images_batch` and `generate_image` branches of the hub; their `ApprovalAsk { app }` → `subject: app.into()` (behaviour unchanged); the tests that read `approval.app` now read `approval.subject.app()` (`crates/core/src/hub.rs`, `crates/ui-egui/src/generation_view.rs`, `crates/ui-egui/tests/generation.rs`, `apps/craftcrew/tests/generate_image.rs`, `apps/craftcrew/tests/images.rs`).
- The tools of a task without apps are now `apps_list, workspace_info, transcribe, image_info, images_batch, media_tools, media_run, media_job` (six expectations).
- `Policy::tool` (mine, unit 05) says "… writes a file, and the Read only mode allows only reading" again, as `Policy::media` did before unit 05: the transcribe tests of the video area expect it and callers append their own sentence to it. The narration and `fetch_file` tests were changed to that wording; `fetch_file` keeps its refusal a whole sentence.
- Migrations 021 (sessions) and 022 (mine) are both listed.

## Files

- New: `crates/ui-egui/src/media_tools_view.rs`, `crates/ui-egui/tests/media_tools.rs`.
- UI wiring: `crates/ui-egui/src/lib.rs` (module, `Action::Deps` arm), `shell.rs` (`Action::Deps(DepsCall)`), `state.rs` (`UiState.media_tools`, `LinkEvent::Deps`, `Push::Dep` forwarded, `wanted` set from `SessionSent`), `link.rs` (`call_patiently`), `settings_screen.rs` (one call), `sessions_screen.rs` (one call), `demo.rs` (one field).
- Backend: `crates/core/src/skills.rs` (`REQUIRES`, `requires`, test), `crates/proto/src/ipc.rs` (`SessionSent.missing_deps`), `crates/daemon/src/deps.rs` (`lacking_for`), `crates/daemon/src/sessions.rs`.
- Tests: `apps/craftcrew/tests/deps.rs`, `crates/ui-egui/tests/sessions_screen.rs` (the literal's new field).
- Docs: `docs/ARCHITECTURE.md` § Media tools: the dependency registry ("Settings › Media tools", "A message that needs what is missing").
- Screenshots beside this report: `media-tools.png` (the group with the confirmation open), `media-tools-install-hover.png` (the rows, the hover of FFmpeg's Install), `session-note.png` (the Install line above a chat; from a build with two temporary lines in the sample state).

## How it was verified

- Kittest `crates/ui-egui/tests/media_tools.rs`, 4 tests, all pass:
  - `the_rows_say_what_is_missing_and_what_installing_would_run`: the rows with their states (Incomplete with what it lacks, Missing, Not installed, Installed), the count, one Install per installable row, Install all missing (4) → the confirmation with every command, nothing started; Cancel; one row's own confirmation; Install now in the sample state installs nothing and says so.
  - `installing_shows_the_step_and_the_end_stays_on_the_row`: installing with "starting…", then a step from `Push::Dep` with "step 2 of 3", buttons disabled; then one row installed (row as detected, "Installed.") and one failed (the error text and the log's name); the terminal note; a plan that cannot be read.
  - `an_install_goes_through_the_daemon_only_after_the_user_agreed`: against an in-process `craftcrew-ipc` server: `deps.list` once, Install → `deps.prepare {ids: ["ffmpeg"]}` and no `deps.install`; Install now → `deps.install`, the pushed step shown, the row installed; Check again → `deps.check`.
  - `a_session_whose_message_needs_a_missing_tool_offers_to_install_it`: the line only in the session the message was sent in and only for rows still missing; Install opens Settings with the confirmation, nothing started.
- Unit tests in the module (2): the installable rows, the hover text, the step line, the outcomes of an install.
- `apps/craftcrew/tests/deps.rs::a_message_whose_skill_needs_the_media_tools_says_what_is_missing_before_its_agent_starts` (stand-in programs, temporary home): `sessions.send` with `video-editing` and no ffmpeg answers with the warning and `missing_deps == [ffmpeg, python, ffmpeg-skill]` while the task is still `queued`; the same for a template that brings the skill; no warning for `typography`, for a `talk` message, or once the three are in place; `craftcrew session send … --skills video-editing --detach` prints it on stderr.
- `crates/core` `skills::tests::what_a_skill_needs_on_the_computer`.
- Looked at: the app as `craftcrew-app --demo --control 7994` with `CRAFTCREW_HOME` and `CRAFTCREW_WORKSPACE` in a temporary folder; `ui.set {screen: "Settings"}`, scrolled to the group, hovered Install, pressed Install all missing, `ui.screenshot`; the three PNGs were read. Only that process was stopped. Nothing was installed on this computer.
- Before the merge (commit f747bf0): `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --exclude craftcrew`: 1062 passed, 0 failed, 2 ignored; the CLI's tests in four parts: 271 passed, 0 failed; Windows clippy for proto, core, daemon, ui-egui, craftcrew and craftcrew-app; `cargo xtask layers`; `cargo xtask no-api`.
- After the merge (commit 762a733): fmt check; clippy for the workspace with all targets; `cargo test --workspace --exclude craftcrew`: 1152 passed, 0 failed, 3 ignored; the CLI's tests in six parts: 314 passed, 0 failed; Windows clippy for the workspace without `craftcrew-testkit` and `xtask`; `cargo xtask layers` ("14 crates, no layer violations"); `cargo xtask no-api`. `crates/ui-egui/Cargo.toml` still names only `craftcrew-proto` and `craftcrew-ipc` of the workspace.
- During the checks the disk filled up (117 MB free; a link step failed with "No space left on device"). I removed the superseded copies of this workspace's own build artifacts in my worktree's `target/debug/deps` (7.5 GB) and ran the checks again; nothing outside my worktree's `target` was removed.

## Not done

- No install was run for real, through the window or otherwise: the path from the button to the installer is covered by the fake daemon in the kittest and by the daemon's own tests of `deps.install` from the earlier unit.
- The Health card (the UI agent's, out of scope).
- The merged tree was not looked at in the window again (the screen was locked for part of the time; `ui.screenshot` needs a presented frame).
- `transcribe`, `images_batch` and `generate_image` were not moved onto `Hub::tool_allowed`; only their type names were brought along in the merge.
