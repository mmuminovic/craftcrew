---
schema_version: 1
iteration: 1
intent: initial
summary: "A working message now has one line that says what its agent does, the steps and the time, with a bar for a followed job (780 reports stay one line) and the daemon's word on stalled or waiting parts; the sidebar's count lists what works and leads to the session; Settings has a Health card; the Stop button asks first."
created_at: 2026-12-08T12:30:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "No place in the window starts an `images.batch` or shows its result: a seventh card would not fit the start screen's grid, and a form of its own is a unit of its own."
  - "`viewer::group_versions` / `version_row` are not used in the Files panel yet (its rows are a virtual list of single files)."
  - "Settings › Media tools (`media_tools_view.rs`) is not in the tree: the place for its call is marked in `settings_screen::show`, and \"Install media tools\" still opens Settings as a whole."
  - "The session list's rows do not mark a stalled session; the folded sidebar shows the count as a dot only (the list opens from the unfolded sidebar)."
  - "The Cancel button of the Tasks screen still stops without asking (the decision named the message's Stop button)."
---
## What was done

**The line of a working message** (`crates/ui-egui/src/progress.rs`, new). Where a message said "Working…" it now has one line: a spinner, what the agent does now, and on the right "42% · 4 steps · 1 min 35 s".
- Without a followed job: the agent's last step in words, the steps so far, the elapsed time. Work in phases adds "phase 2 of 4"; a crew's line (`sessions_screen::crew_line`) names the step that works with its app and "2 of 3 steps done".
- With `AgentEvent::Progress`: the job's text, its percentage first, and a bar. The bar is an accessibility node with the role of a progress indicator and the fraction as its value.
- **Collapsed:** a view keeps one progress report per run of them (`progress::push` for an event that arrives, `progress::collapse` for a session or task as loaded, in `SessionsState::event`, `SessionView::new`, `TaskDetail`). An hour of an export (780 reports) is one line of the Activity and one step in the count. The Activity and the task's stream show it as "… <text>" (`text::progress_line`).
- **What the daemon tells** (`SessionSummary.progress`, read for the session's last message): under the line, the open parts in `MessageProgress`'s own words. A crew: every step that has not ended (what it does, what it waits for). One agent: only what is worth a line — stalled (a warning mark, with a hint that it is not stopped), silent for a minute or more, held by a busy app or a limit. The stall notice the daemon stores as a Progress event becomes the line's text.
- **A crew whose step works again after its answer** showed only the old answer. Now the line is back above it with "A step is working again, so a new answer follows. The answer so far:".

**What works now** (`running.rs`, new). The count beside Tasks in the sidebar is a button of its own (Tasks itself still opens the Tasks screen). Its popover "Working now" lists every task that runs or waits: title, state and what it does (its followed job, else its last line; stalled or what it waits for comes first), elapsed time, a thin bar when the job says how far it is. A row opens the task's session, or the task when it has none; "All tasks" opens the Tasks screen. `UiState.jobs` keeps each working task's job and forgets it when the task ends.

**Settings › Health** (`health.rs`, new; at the bottom of Settings). From `doctor`, with `Push::Settings` applied since: the settings file (unusable: a problem, with the number of waiting tasks and "Show config.toml"; unknown settings: a warning with the nearest name), Edge TTS, `afconvert`, `afplay` (missing on a Mac: "voice previews and the play button of a sound make no sound"), API key variables by name and where they were found, Antigravity's and Codex's own MCP servers and skills, and one line on the media tools from `deps`. "Check again" asks `doctor` anew. An unusable `config.toml` is also a notice on every screen.

**Also:** the Stop button of a running message sets `Dialog::StopMessage` (one confirmation, the same dialog as the shortcut). "this Mac" is `platform::this_computer()` ("this PC", "this computer" elsewhere) and the platform test now refuses the words in any other source file. Settings › Limits has "Mark as stalled after" (`sessions.stall_minutes`) and "Stop a run after" (`sessions.max_minutes`).

**Merge:** media-studio `2867432` merged into `crew/ui` (`9778850`). Conflicts in `methods.rs` (both sides kept), `sessions_screen.rs`, `phases_view.rs`, `tasks_screen.rs`: the old zoom is gone, `open_picture` and the Tasks files open the viewer (`viewer::open_path`), a phase's previews open it with their siblings; the files sheet stays closed while the viewer is open. `viewer.rs` (the image area's file) got two one-line changes so that it compiles with this branch's `SessionView.files` (a `Listing`) and `FileEntry` (no `dir` field).

## Decisions taken without asking
- The line says the last step in words, not "Working…", although the open Activity under it ends with the same line: the unit asks for the current step, and the line is what stays when the Activity is folded.
- The count's button is only in the unfolded sidebar; folded, it stays the dot.
- Health is its own card at the bottom of Settings, in a fixed order (a line is where it was the last time), with names that do not repeat the Narrator section's headings ("Free narration (Edge TTS)", "Playing sound (afplay)").
- A tool that did not answer (`DepState::Unknown`) is never called "not ready".
- `afplay` / `afconvert` missing is a warning only on a Mac; elsewhere a note that they are macOS programs.
- The daemon's progress is shown as it was pushed: the window does not poll `sessions.answer` for a fresher idle time.
- No images-batch card on the start screen (see follow-ups). The folder template of the Photo editing category stays reachable through "Edit a photo" › "All 6 templates".
- The demo got a followed export on a running task, the daemon's progress on its working message, and a Health state with one warning.

## Files
- New: `crates/ui-egui/src/progress.rs`, `running.rs`, `health.rs`; `crates/ui-egui/tests/progress.rs`.
- Changed: `crates/ui-egui/src/{lib,state,shell,sessions_screen,settings_screen,task_detail,tasks_screen,phases_view,platform,demo,viewer}.rs`, `crates/daemon/src/methods.rs` (merge only), `crates/ui-egui/tests/{sessions_screen,task_screen,narrator_settings}.rs`, `docs/GUIDE.md` (4 Screens › Settings, 6.5), `docs/ARCHITECTURE.md`.
- Commits on `crew/ui`: `12e7562`, `9778850` (merge), `9a49fb6`.

## How it was verified
- `cargo fmt --all -- --check`; `cargo clippy -p craftcrew-proto -p craftcrew-ui-egui -p craftcrew-app -p craftcrew-daemon --all-targets -- -D warnings`; `cargo xtask layers`; `cargo xtask no-api`: pass.
- `cargo test -p craftcrew-proto -p craftcrew-ui-egui -p craftcrew-app -p craftcrew-daemon`: 35 test binaries, 349 passed (before the last test was added); `cargo test -p craftcrew-ui-egui -p craftcrew-app` on the final tree: 30 binaries, 182 passed. `cargo test -p craftcrew --test media_play --test images --test media --test daemon`: pass. The three new tests three times in a row: pass.
- Criterion 1: `tests/progress.rs::a_working_message_says_how_far_it_is` (fake daemon, pushes): no bar and "2 steps · 1 min 1x s" first; one pushed Progress 42/100 gives a progress-indicator node with value 0.42 and "42% · 3 steps"; 780 more reports leave three events and move the value to 0.94; a text event takes the bar away; a pushed session with a stalled part shows "message (VectorCraft): stalled — no sign for 21 min, last tool call app_execute" and its next sign removes it; Cancel opens "Stop this message?", sends nothing until "Stop the message". Unit tests in `progress.rs`.
- Criterion 2: `the_sidebar_lists_what_works_and_leads_to_the_session`: the button "2 tasks working now: show them" lies inside the Tasks row; the popover lists the running task with its job and the queued one, not the finished one; a row opens session `s1`, the row without a session opens the task; when both end the count and the kept jobs go.
- Criterion 3: `health_says_what_is_wrong_on_this_computer`: with `afplay: false` the card says "afplay was not found: voice previews and the play button of a sound make no sound." under "Playing sound (afplay)" and "2 things need a look"; a pushed `Push::Settings` with an error adds the line and the notice, an empty one clears it; "Check again" asks `doctor` again. Unit tests in `health.rs`.
- The resumed step: `tests/sessions_screen.rs::an_agent_per_app_its_lanes_and_a_crews_message` (the line and "The answer so far" appear when a step runs again and go when it ends).
- Looked at in the demo (`--demo --control 7991`, a temporary home): the popover, the line with the bar and the daemon's part under it, the stop dialog, the Health card. Screenshots beside this report: `working-now.png`, `progress-line.png`, `health.png`.

## Not done
- The two new rows of Settings › Limits were not looked at in a screenshot (the test finds their labels; they use the same row as the settings beside them).
- The task detail of the Tasks screen shows a followed job as a line of its stream, without a bar.
- Stall detection in the window itself: none; it shows what the daemon marks.
- `cargo xtask check-windows`, the full `cargo xtask ci` and the whole `craftcrew` integration suite were not run after the merge.
- Nothing was tried with a real daemon, `claude` or `codex`: fake daemon and demo only.
