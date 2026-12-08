---
schema_version: 1
iteration: 1
intent: initial
summary: "The window works by keyboard (command key with 1-8, comma, N, K, period; arrows and Enter in the search results; the composer takes the keyboard for a new or opened session), the words that differ by platform come from one helper, and the control channel has ui.key, ui.text and a screenshot that gives up from the server thread after 8 s."
created_at: 2026-12-08T01:40:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "The Stop button on a running message still stops at once; only the shortcut asks first (as the brief says). If one confirmation for both is wanted, the button can open the same dialog."
  - "ui.state now has a `dialog` field (restart, install, stop_all, stop_message, self_update or null)."
  - "On Linux the file manager is called 'the file manager' and the launcher 'the desktop's menu'; nobody has looked at these words on a real Windows or Linux window."
---

## What was done

Shortcuts (`crates/ui-egui/src/shell.rs`, `shortcuts`), all with egui's command modifier (the Command key on a Mac, Ctrl elsewhere):

- 1 to 8 open the screens in the sidebar's order (`SCREEN_KEYS`: Sessions, Tasks, Recipes, Transfer, Apps, Updates, Settings, Audit); comma opens Settings. Each sidebar item shows its shortcut on hover (`screen_keys`).
- N (new session) and opening a session (from the list or from the search) give the composer the keyboard: `UiState.focus_composer`, taken by the composer's field (`prompt_bar::FIELD`).
- In the search (K): the arrows move through the results and wrap, Enter opens the one they are on, a line under the results says so; the selected result is highlighted and marked for accessibility. Escape now closes the results: it did not before (egui takes the keyboard from the field at the start of the frame, so the old check `field.has_focus()` was never true).
- Period stops the message the open session works on, after a question: new `Dialog::StopMessage { task, title }` ("Stop this message?", "Keep working" / "Stop the message"), `UiState::ask_stop_message`, `SessionView::running`. The Stop button's hover text names the shortcut.

Platform words: new `crates/ui-egui/src/platform.rs` (`Os`, `keys`, `keys_named`, `SEND_KEYS`, `enter_caps`, `file_manager`, `in_file_manager`, `launchers`). Every shortcut cap and every mention of Finder or the Dock in the screens now comes from it (Explorer and the Start menu on Windows, "the file manager" and "the desktop's menu" elsewhere). A unit test reads the sources of `crates/ui-egui/src` and `apps/craftcrew-app/src` and fails if a line of code outside the helper has the Command glyph or "Finder".

Control channel:

- `ui.key {key, modifiers?}` (`crates/ui-egui/src/control.rs`): a key pressed and released, named as egui names it; modifiers `command`, `ctrl`, `shift`, `alt`, as a list or joined with `+`.
- `ui.text {text}`: typed into whatever has the keyboard; control characters are dropped (Enter is a key).
- `ui.screenshot`: the server thread (`apps/craftcrew-app/src/control_server.rs`, `SCREENSHOT_TIMEOUT`, `reply_timeout`, `await_reply`) answers with "no frame was presented in 8 s (...)" when the window does not answer; other requests keep 60 s. The window's own deadline went from 8 s to 7 s so that, when it does run, its answer comes first.
- `docs/ARCHITECTURE.md`: the window's control methods (with `ui.key`, `ui.text`, `ui.notify` from unit 03 and the screenshot timeout) and the list of shortcuts, added after the existing UI bullet.

Differences from the brief: none in behaviour. `SEND_KEYS` stays a constant in `prompt_bar` (many tests use it) and takes its value from the helper.

## Files

- `crates/ui-egui/src/platform.rs` (new), `crates/ui-egui/src/shell.rs`, `crates/ui-egui/src/state.rs`, `crates/ui-egui/src/prompt_bar.rs`, `crates/ui-egui/src/kit.rs`, `crates/ui-egui/src/control.rs`, `crates/ui-egui/src/lib.rs`
- `crates/ui-egui/src/apps_screen.rs` (the dialog), `crates/ui-egui/src/sessions_screen.rs`, `crates/ui-egui/src/tasks_screen.rs`, `crates/ui-egui/src/updates_screen.rs`, `crates/ui-egui/src/settings_screen.rs`, `crates/ui-egui/src/phases_view.rs` (words from the helper)
- `apps/craftcrew-app/src/control_server.rs`
- `crates/ui-egui/tests/keyboard.rs` (new); `tests/task_screen.rs`, `tests/updates_screen.rs`, `tests/sessions_screen.rs`, `tests/settings_screen.rs`, `tests/folders.rs` (labels through the helper)
- `docs/ARCHITECTURE.md`

## How it was verified

In the worktree, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`, commit `62341ce`:

- `cargo fmt --all -- --check`: clean. `cargo clippy -p craftcrew-ui-egui -p craftcrew-app --all-targets -- -D warnings`: clean.
- `cargo test -p craftcrew-ui-egui`: 116 passed, 0 failed. `cargo test -p craftcrew-app`: 11 passed.
- `cargo xtask layers`: OK. `cargo xtask no-api`: OK. `cargo xtask check-windows`: the workspace builds for Windows (so the Windows words compile; not run there).
- Criterion 1, `tests/keyboard.rs`: `the_command_key_with_a_number_opens_each_screen` (all eight and the comma; a number without the modifier does nothing), `a_new_session_and_an_opened_one_give_the_composer_the_keyboard` (focus checked in egui's memory, typed text lands in the prompt, Escape closes the search), `the_arrows_and_enter_choose_a_search_result` (selection moves and wraps, the selected result is marked, Enter opens that session with the composer focused), `command_period_asks_before_it_stops_the_running_message` (nothing asked without a running message or on another screen; "Keep working" stops nothing; "Stop the message" sends the cancel).
- Criterion 2: `keys_and_text_of_the_control_channel_reach_what_has_the_keyboard` sends `ui.key` and `ui.text` through `control::handle`, feeds the input they made to the window as eframe does, and sees the text in the search field and then in the composer; the unit test in `control.rs` checks the events and the refusals.
- Criterion 3: `control_server::tests::a_screenshot_of_a_window_that_draws_no_frame_fails_in_eight_seconds` goes over a real loopback connection to `serve` with a window that never answers: the error line comes after 8 s (asserted between 8 and 11 s).
- Looked at in the demo app (`--demo --control 7991`, temporary home and workspace) driven only by the new methods: `ui.key` K with command, `ui.text` "promo", `ui.key` ArrowDown shows the second result selected; `ui.text` "jazz", Enter, then Period with command shows "Stop this message?" over the running session.

## Not done

- Search in message text and in files is out of scope (the hint's wording is unit 05).
- The platform words were not seen on Windows or Linux, only compiled and unit-tested.
