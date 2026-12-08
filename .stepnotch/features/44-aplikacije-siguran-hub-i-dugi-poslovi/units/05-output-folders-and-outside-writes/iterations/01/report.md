---
schema_version: 1
iteration: 1
intent: initial
summary: "The hub makes the folder of a write inside the workspace before the call goes out; a new file among the home folder's dot-files, in LaunchAgents, in CraftCrew's own folder, in /Applications or a system folder is risky; quit and close shortcuts and input over the unsaved-changes prompt are risky."
created_at: 2026-12-08
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "A click by coordinates and a plain key press now cost one more `ui.inspect` in Standard and Auto (to see whether the prompt about unsaved work is open). The prompt is recognized by name (`saveChanges`, `unsavedChanges`, `discard`, `quitPrompt`, …) from what `docs/APPS.md` says of VectorCraft, PhotoCraft, LightCraft and FilmCraft; the other apps' `ui.inspect` shapes were not seen, so there a prompt may go unrecognized (the input is then an edit, as before)."
  - "The risk shown for a sensitive place is `Risk::Profile` (\"changes settings for good\") with the place in the reason; a risk of its own (and its wording in the approval card) would be clearer, but that is a change in `craftcrew-proto` and the UI."
  - "Path keys are still read at the top level of a command's parameters only (APP-11's second half: one level down); not in this brief."
  - "`cargo xtask check-windows` was not run for the whole workspace here; only `craftcrew-core` and `craftcrew-craft` were checked for the Windows target (see below)."
---
## What was done

1. **Folders that are not there yet** (`crates/core/src/{policy,hub}.rs`): `Policy::folders_needed(app, call, class)` gives, for a call in its one form (and for each step of a batch), the folder of every file it writes and every folder it writes into, when that is inside the workspace. `Hub::allowed` makes them (`make_folders`) once the policy allowed the call or the user approved it, so it holds for `app_execute`, `app_call`, the official tools and a transfer's steps. A refused call makes nothing; a target outside the workspace makes nothing and is sent as before; a command that only reads a path (`file.open`) makes nothing.
2. **Sensitive places** (`crates/core/src/policy.rs`): `Policy::sensitive(path)` and `Write::Sensitive` in the path check. A write target (new or existing) among the home folder's dot-files, in `~/Library/LaunchAgents` / `LaunchDaemons` (Windows: the Startup folder), in CraftCrew's own folder (`Policy::with_guarded`, which the daemon sets to `CRAFTCREW_HOME`), in `/Applications` or a system folder (`/System`, `/Library`, `/usr`, `/bin`, `/sbin`, `/etc`, `/opt`, `/boot`, `/lib`, `/lib64`, `/dev`, `/proc`, `/sys`, `/var/root`, `/var/db`; on Windows `%SystemRoot%`, `%ProgramFiles%`, `%ProgramFiles(x86)%`, `%ProgramData%`) is risky: Standard asks with the place in the reason, Auto refuses, Read refuses as before, Dangerous is unchanged. The path is checked as written and as it resolves, so a link into such a place counts. `~/Pictures`, a material folder, a temporary folder and a dot-folder inside the workspace stay a plain change. `Policy::new` takes the home folder from the environment; `with_home` sets it (tests).
3. **Real input** (`crates/craft/src/capabilities.rs`, `crates/core/src/{policy,hub}.rs`):
   - `key_risk(params)`: Cmd+Q, Ctrl+Q, Alt+F4 are `Risk::Quit`; Cmd+W, Ctrl+W, Ctrl+F4 (with Shift or Alt too) are `Risk::Discard`. The keys are read in every form the apps and their official tools take (`{key, modifiers: […]}`, `{key, cmd, ctrl, …}`, `{key, mods: {…}}`, `"Cmd+Q"`), for `ui.key` and the tools `key`, `ui_key`, `press_key`.
   - `click_risk(params)`: a click (or `ui.dialog.confirm` / `ui.dialog.set`) that names the button that drops unsaved work is `Risk::Discard` in any app.
   - `unsaved_dialog(inspect)` and `Hub::input_guard`: before a click by coordinates or another key press, in Standard and Auto, the hub reads `ui.inspect`; while the prompt about unsaved work is open the input is decided by `Policy::input_over_dialog` (Standard asks, Auto refuses). Escape goes through; Dangerous checks nothing.
4. **Daemon** (`crates/daemon/src/hub.rs`): the hub's policy guards CraftCrew's own folder (`Hub::with_guarded(d.paths.home())`).
5. **Docs**: `docs/ARCHITECTURE.md` § Permission modes (three bullets: where a new file goes, real input, folders that are not there yet); `docs/APPS.md` § How the permission policy looks at parameters (the paths bullets and "Real input" in place of "Click by coordinates … is an edit").

## Deviations from the brief

- The risk kind for a sensitive place is the existing `Risk::Profile`, not a new one.
- The click on the unsaved-changes prompt is recognized two ways: by the button's name in the call, and for a click by coordinates by reading the app's state first (one more `ui.inspect`); the brief does not say how.
- More places than the brief lists: `~/Library/LaunchDaemons`, the Windows Startup folder and the Windows system folders.

## Files

`crates/core/src/policy.rs`, `crates/core/src/hub.rs`, `crates/core/tests/policy.rs`, `crates/craft/src/capabilities.rs`, `crates/daemon/src/hub.rs`, `apps/craftcrew/tests/hub.rs`, `docs/ARCHITECTURE.md`, `docs/APPS.md`. Commit `4d1c109`.

## How it was verified

All in the worktree, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`.

- `cargo fmt --all -- --check`: clean. `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test -p craftcrew --test hub`: 7 passed, with `an_export_into_a_new_folder_of_the_task_and_a_quit_shortcut`: through the daemon and fake-craft an export into `<task>/a/b/c.png` writes the file; an export into a missing folder outside the workspace gets the app's own error and no folder is made; a new file in an existing folder outside goes through; Cmd+Q in Standard waits for approval and no `ui.key` reaches the app; Enter is sent after one `ui.inspect`.
- `cargo test -p craftcrew-core --test policy`: 8 passed, with `a_new_file_in_a_sensitive_place_is_risky` (13 sensitive places and 5 plain ones, three commands each, in all four modes, plus a screenshot to the path and a link into `~/.ssh`) and `quit_and_close_keys_and_the_button_that_drops_changes` (17 rows in all four modes, the reason's text, input over the prompt in all four modes).
- `cargo test -p craftcrew-core` (lib): 160 passed, with `the_folder_of_a_write_in_the_workspace_is_made_first` and `real_input_over_the_prompt_about_unsaved_work`.
- `cargo test -p craftcrew-craft -p craftcrew-core -p craftcrew-daemon`: exit 0, 332 tests passed (with `quit_and_close_shortcuts_in_every_spelling` and `the_prompt_about_unsaved_work_and_its_buttons` in capabilities).
- `cargo test -p craftcrew` (all CLI tests, with the four real-time `long_jobs` tests): exit 0, 205 tests passed. That run was before the last edit (an unused builder `Hub::with_home` removed from `hub.rs`); after it `cargo test -p craftcrew-craft -p craftcrew-core -p craftcrew-daemon` (332 passed) and `cargo test -p craftcrew --test hub --test approvals --test official_mcp` (7, 6 and 5 passed) were run again, not the whole CLI suite.
- `cargo xtask layers`: OK. `cargo xtask no-api`: OK.
- `cargo clippy -p craftcrew-core -p craftcrew-craft --target x86_64-pc-windows-gnu -- -D warnings`: clean (the Windows branches of the system folders compile). Only checked, nothing ran on Windows.

## Not done

- Nothing was checked against the real apps (how each one's `ui.inspect` names its prompt, which key names its `ui.key` takes).
- The window does not show the new reasons differently (UI is another area).
