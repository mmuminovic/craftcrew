---
schema_version: 1
iteration: 1
intent: initial
summary: "The one notice slot is a queue of notices with a tone (ok and info leave after 5 s, errors stay and keep the daemon's words under Details); error texts say what failed and what to do; the sessions, recipes, history and audit lists show a failed load with Retry instead of Loading."
created_at: 2026-12-08T01:03:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "The settings screen (config.all) and the session view (sessions.get) still only raise a notice when their load fails; they have no place of their own with Retry."
  - "New control method ui.notify {tone, text, details?} is documented in docs/ARCHITECTURE.md together with ui.key and ui.text in unit 04."
---

## What was done

- New module `crates/ui-egui/src/notices.rs`: `NoticeTone { Ok, Info, Error }`, `Notice { id, tone, text, details, at, times, expanded }` and the queue `Notices` (`ok`, `info`, `error`, `failed(method, error)`, `expire(now)`, `dismiss`, `clear`, `iter`, `get_mut`, `last`, `last_text`, `texts`, `len`, `is_empty`). Ok and info leave after `SHOWN_FOR` (5 s); errors stay until dismissed. The same notice again is counted ("×2"), not stacked. At most `MAX` (5) are kept; the oldest that is not an error goes first.
- Plain wording: `failure_text(method, error)` and `what_failed(method)` turn a failed request into "what did not work" plus what to do ("The daemon is not connected; CraftCrew reconnects by itself, then try again.", "The daemon did not answer in time; try again.", "The daemon is an older version than this window; restart CraftCrew so both are the same."), otherwise the daemon's own words after the plain sentence. The raw `method: error` is kept as `details`.
- `UiState.notice: Option<String>` is now `UiState.notices: Notices`. `LinkEvent::Failed` goes through `UiState::failed`, `LinkEvent::Notice` is an ok notice, `Connected` clears the queue. `to_json` keeps `"notice"` (the newest text) and adds `"notices"` (`[{tone, text, details}]`).
- Lists keep their error: `SessionsState.list_error`, `RecipesState.load_error`, `HistoryState.error`, `UiState.audit_error`. While a list has nothing to show, the failure is drawn in the list's own place by the new `kit::load_error(ui, text) -> bool` with a "Retry" button (it clears the error and asks again); when the list already has rows it keeps them and the failure is a notice. A successful load clears the error.
- `shell.rs`: the single toast is a stack of notices at the bottom right, one width, tone icon (check, info, alert), a red outline for errors, a "Details" / "Hide details" link showing the daemon's words in mono, and "Dismiss". The window wakes itself when the next notice is due to leave. On the Sessions screen the stack sits above the composer (`UiState.composer_top`), so a notice never covers Send; before this a notice there made `tests/prompt_bar.rs` fail, because it lay over the model popover.
- `lib.rs`: the direct setters are plain error notices ("The daemon is not connected.", "Could not open it: the system's file manager did not start." with the program and its error in Details, and the message after a self-update that could not reopen the app).
- `control.rs`: new method `ui.notify {tone: ok|info|error, text, details?}` puts a notice on screen, so the notices can be looked at over the control channel without making something fail.

Differences from the brief: the queue is its own module instead of living in `state.rs` (that file is already about 2,000 lines), and a notice has `id`, `details`, `times` and `expanded` beside `{tone, text, at}`. The audit screen got the same Retry treatment although the brief names only three lists.

## Files

- `crates/ui-egui/src/notices.rs` (new), `crates/ui-egui/src/lib.rs`, `crates/ui-egui/src/state.rs`, `crates/ui-egui/src/shell.rs`, `crates/ui-egui/src/kit.rs`, `crates/ui-egui/src/control.rs`
- `crates/ui-egui/src/sessions_screen.rs`, `crates/ui-egui/src/recipes_screen.rs`, `crates/ui-egui/src/history_view.rs`, `crates/ui-egui/src/audit_screen.rs`
- `crates/ui-egui/tests/notices.rs` (new), `crates/ui-egui/tests/link.rs`, `crates/ui-egui/tests/window.rs`, `crates/ui-egui/tests/safety.rs`, `crates/ui-egui/tests/apps_screen.rs`

## How it was verified

In the worktree, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`, commit `43d3020`:

- `cargo fmt --all -- --check`: clean.
- `cargo clippy -p craftcrew-ui-egui -p craftcrew-app --all-targets -- -D warnings`: clean.
- `cargo test -p craftcrew-ui-egui`: 109 passed, 0 failed (three runs). `cargo test -p craftcrew-app`: 10 passed.
- `cargo xtask layers`: OK, 14 crates. `cargo xtask no-api`: OK.
- New tests: `tests/notices.rs` `two_failures_are_two_notices_with_details_and_a_confirmation_leaves` (two errors and a confirmation on screen, no method name visible, Details shows the daemon's words, the confirmation leaves after its time, Dismiss removes one error, the notices are above Send on the Sessions screen); `a_failed_sessions_list_says_so_and_retry_asks_again` (a fake daemon whose `sessions.list` fails once: the error is in the list's place, no "Loading…", it is asked once, Retry asks a second time and the list comes); `the_recipes_and_the_history_retry_too`; `a_list_that_is_shown_keeps_its_rows_when_a_refresh_fails`. Unit tests in `notices.rs` (4) and the adapted `connection_and_notice` in `state.rs`. `tests/link.rs` now also checks that a second failure is a second notice.
- Looked at in the demo app (`--demo --control 7991`, temporary home and workspace, 1280x800): "Stop all" without a daemon gives the error notice above the composer; four notices sent with `ui.notify` stack with their tones, Details links and Dismiss buttons.

## Not done

- The inline error with "Retry" was checked through kittest, not in a screenshot: the demo has no daemon to fail a list.
- Settings (`config.all`) and an open session (`sessions.get`) have no in-place error with Retry; their failures are notices.
- Progress of long work is out of scope (task 09).
