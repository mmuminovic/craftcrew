---
schema_version: 1
iteration: 1
intent: initial
summary: "A task in Dangerous mode restarts an app that is open without its control channel without asking (regular quit, audit row app_restart, task event); the other modes ask as before; ask_before_restart_in_dangerous = true brings the question back. Hard rule 4 now names this exception: it was decided by the manager, not said by the user, and should be looked at in review."
created_at: 2026-12-08T03:39:21Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Hard rule 4 changed by the manager's decision (PLT-23), not by the user's own word: confirm it at review, or set the default of ask_before_restart_in_dangerous to true."
  - "The setting is at the top of config.toml (ask_before_restart_in_dangerous), not under [apps] as the brief says: [apps] holds one table per app."
  - "The new toggle in Settings was not looked at in the running window (the screenshot answered 'no frame was presented': the screen was locked); it is covered by the egui_kittest test only."
---

## What was done

- `Hub::ready` (`crates/core/src/hub.rs`, the restart branch only): when the app runs without its control channel and
  the task's mode for that app is Dangerous, the hub calls `HubBackend::restart_app` at once, without an approval
  request. It writes the audit row `app_restart {app, mode, asked: false, why, result, error}` through
  `HubBackend::audit` (the daemon adds the task id) and a `Progress` event: "<App> was open without CraftCrew's control
  channel: restarted it with the channel, without asking (Dangerously skip permissions). It quit the regular way."
- The quit is the regular one (`manage::restart` without `force`), as after an approval. An app that stays open (it asks
  the user about unsaved changes) is not killed: the tool fails with "... could not be restarted with it: <reason>. A
  task never quits an app by force ...", the audit row has `result: "failed"` and the event says nothing was forced.
- Read only, Standard and Auto are unchanged: they make the approval `apps.restart` and wait for it.
- Setting `ask_before_restart_in_dangerous` (default `false`): with `true` a Dangerous task asks like the others.
  `HubBackend::ask_before_restart_in_dangerous` (defaulted to `false`), implemented by the daemon's hub from its config.
  It is in the key table, in the default `config.toml` text with a comment, in Settings (a toggle under "Confirm
  dangerous runs"), and a change of it is a `permission_setting` audit row (a task's own agent cannot change it unless
  the task is Dangerous, as for the other permission settings from unit 10).
- The audit shows the new row: `craftcrew audit` ("vectorcraft was open without the control channel: restarted with it,
  without asking (dangerous mode)") and the Audit screen ("PhotoCraft restarted without asking", red, kind "App
  restart").
- Docs: ARCHITECTURE Hard rule 4 names the exception and why (rule 3), the permission table's Dangerous row, a new
  paragraph "An app open without the control channel" under Permission modes, the lines "Apps start when they are first
  used" and "An app opened from the Dock", the list of permission settings; the module doc of `hub.rs`. GUIDE: the
  permission table, the settings table, the troubleshooting row and the security paragraph.

Decisions (the user is not asked):
- Where the key lives: top level, beside `confirm_dangerous`. `[apps]` is a map of per-app tables (`[apps.<app>]`), so
  a plain key there would be read as an app name. ARCHITECTURE said `apps_lifecycle.ask_before_restart_in_dangerous`
  since unit 10; it and `origin::is_permission_setting` now name the top-level key.
- Read only asks too (it did before): the restart is not a command of the app, and only Dangerous means "ask nothing".
- The old CLI test `an_app_without_its_channel_is_not_restarted_behind_the_users_back` asserted the previous behaviour
  in Dangerous mode (the PLT-23 defect itself). It now checks Standard and Auto (asked, timed out, nothing quit) and,
  for Dangerous, that a regular quit is tried once, nothing is asked, nothing is forced and the audit says "failed".

## Files

- `crates/core/src/hub.rs` — the Dangerous branch in `Hub::ready`, `APP_RESTART`, the defaulted backend method, module
  doc, test backend `OpenedFromTheDock` and two tests.
- `crates/core/src/config.rs` — `Config.ask_before_restart_in_dangerous`, key table, default text, tests.
- `crates/daemon/src/hub.rs`, `crates/daemon/src/methods.rs` (doc of `restart_app`), `crates/daemon/src/origin.rs`.
- `apps/craftcrew/src/lib.rs` — the audit line for `app_restart`.
- `crates/ui-egui/src/settings_screen.rs`, `crates/ui-egui/src/audit_screen.rs`, `crates/ui-egui/tests/settings_screen.rs`.
- `apps/craftcrew/tests/approvals.rs` — `a_dangerous_task_restarts_the_app_without_asking_unless_the_setting_says_ask`.
- `apps/craftcrew/tests/hub.rs` — the rewritten test above.
- `docs/ARCHITECTURE.md`, `docs/GUIDE.md`.

## How it was verified

Commit 41e59b0 on `crew/platform`, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`:
- `cargo fmt --all -- --check`: clean. `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test -p craftcrew-core -p craftcrew-daemon -p craftcrew-ui-egui -p craftcrew-app -p craftcrew-recipes -p craftcrew --no-fail-fast`:
  896 passed, 1 failed: the old CLI test named above, which expected a Dangerous task to wait for an approval. After
  rewriting it: `cargo test -p craftcrew --test hub --test approvals`: 9 and 9 passed; `cargo test -p craftcrew-core --lib`:
  286 passed (a message in `hub.rs` was reworded after the big run; the other crates were not run again after that).
- Hub tests (fake backend, no app): `dangerous_mode_restarts_an_app_without_asking_and_the_others_ask` (Dangerous: no
  approval, one restart, the audit row and the event as written; Standard, Auto and Read: one `apps.restart` approval,
  restart only after a yes, denied and timed out leave the app alone) and
  `dangerous_mode_asks_before_a_restart_when_the_setting_says_so_and_never_forces_a_quit`.
- End to end with the fake app and the fake osascript only (temporary `CRAFTCREW_HOME`/`CRAFTCREW_WORKSPACE`): a
  Dangerous task's `app_inspect` on a fake VectorCraft started without its channel succeeds with no approval request,
  the app was quit regularly, the audit row and the task event are there; after `config set
  ask_before_restart_in_dangerous true` the same task waits for `apps.restart` and goes on after `approve`.
- `cargo xtask layers`: OK, 14 crates. `cargo xtask no-api`: OK.

## Not done

- Not tried with a real app in `/Applications` (the rules forbid quitting them): how a real app behaves when it asks
  about unsaved changes during the regular quit is known only from the existing `manage` code and its tests.
- The Settings toggle was not seen in the live window: the demo app ran (`--demo --control 7923`, temporary home), but
  `ui.screenshot` answered "no frame was presented (screen locked, window minimized or fully covered)"; I stopped the
  process I started. The `settings_screen` test clicks the toggle and checks the `config.set` it sends.
- The other paths that meet an app without its channel outside a task's hub (`apps.call`, transfer options, reading an
  app's commands) still only say so and name `craftcrew apps restart`: they are not a task in a mode, so nothing changed.
