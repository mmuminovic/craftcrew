---
schema_version: 1
iteration: 1
intent: initial
summary: "An app whose CLI is from another release now says so: AppStatus.cli_matches, a warning with 'Install matching CLI' on the Apps card and in the Updates row, and the daemon's warning logged once instead of on every tool listing."
created_at: 2026-12-08
criteria_met: [1, 2, 3]
follow_ups: ["The new row and button were checked only in egui_kittest (labels, the request sent, sizes and positions): ui.screenshot on the demo answered 'no frame was presented (screen locked, window minimized or fully covered)', so nobody has looked at the pixels yet."]
---

## What was done

- `AppStatus.cli_matches: Option<bool>` (`crates/proto/src/ipc.rs`), filled in `crates/craft/src/scan.rs` by the new
  `craftcrew_proto::ipc::cli_matches(version, cli_version)`: `false` when the CLI CraftCrew would use has another version
  than the installed app, `true` when they are equal, missing when there is no app, no CLI, or a configured CLI whose
  version is not known ("unknown"). It is in `apps.list` and `craftcrew apps --json`; an older daemon that does not send
  it is read as "not known".
- Apps screen (`crates/ui-egui/src/apps_screen.rs`): a card with a mismatch shows a warning badge "CLI 0.20.1, app 0.22.0"
  (hover: the CLI is from another release, CraftCrew does not use it, agents get the app's commands without its official
  tools) and a small button "Install matching CLI". The button asks for the plan of `install_cli` (the release of the
  installed version); the More menu's item reads "Install matching <app>-cli" in that case. A headless-only app
  (PdfCraft) with such a CLI shows the state "CLI from another release" instead of "Ready (headless)".
- Updates screen (`crates/ui-egui/src/updates_screen.rs`): the MCP CLI cell of such a row is marked (warning mark with the
  same words, the CLI's name in the warning colour) and has a small button "Install matching".
- The daemon (`crates/daemon/src/official.rs`, `crates/daemon/src/lib.rs`): "…-cli X is not from the app's release Y" is
  logged once per app and pair of versions (`Daemon.stale_clis`), not on every call that lists the tools.
- Docs: `docs/APPS.md` (the rule, the field, the two buttons, the single log line), `docs/GUIDE.md` (troubleshooting row).

## Decisions

- "One-click" means one click to the install plan: the button opens the same plan dialog every install in CraftCrew
  goes through (files, SHA256, "Confirm install"), and installs after the confirmation. Installing without that
  dialog would be the only install in the product that skips it, so it was not done.
- `cli_matches` is a stored field, not a method computed in the window: the CLI and other clients see it in JSON.
- A configured `apps.<app>.cli_path` outside a version folder has the version "unknown": that is "not known" (no
  badge), not a mismatch. The daemon still refuses such a CLI as before; nothing changed there.
- The log line repeats after a daemon restart and when either version changes (the set is in memory).
- Nothing else on the two screens was changed. The demo data has no mismatch (its statuses are as before).

## Files

- `crates/proto/src/ipc.rs`, `crates/craft/src/scan.rs`, `crates/craft/src/manage.rs`, `crates/core/src/hub.rs`
  (the field in literals), `crates/daemon/src/lib.rs`, `crates/daemon/src/official.rs`, `crates/daemon/tests/daemon.rs`
- `crates/ui-egui/src/apps_screen.rs`, `crates/ui-egui/src/updates_screen.rs`, `crates/ui-egui/src/state.rs`,
  `crates/ui-egui/src/demo.rs` (the field in literals)
- Tests: `crates/ui-egui/tests/apps_screen.rs`, `crates/ui-egui/tests/updates_screen.rs`,
  `apps/craftcrew/tests/install.rs`, the unit test in `crates/proto/src/ipc.rs`
- `docs/APPS.md`, `docs/GUIDE.md`
- Commit `f0480cf` on `crew/apps-core`.

## How it was verified

- Criterion 1: `a_cli_from_another_release_is_said_and_the_matching_one_offered` (kittest, Apps): DesignCraft 0.22.0
  with CLI 0.20.1 shows "CLI 0.20.1, app 0.22.0" and one "Install matching CLI" button (FigCraft 0.19.0 with CLI
  0.19.0 and VectorCraft without a CLI show neither); the badge and the button do not overlap, are whole and sit under
  the card's name; a click sends `updates.prepare {app: designcraft, action: install_cli}` and nothing is applied
  before the confirmation; after a push with a matching CLI both are gone.
  `a_cli_from_another_release_is_marked_in_its_row` (kittest, Updates): the mark, the button and the same request.
- Criterion 2: `the_matching_cli_brings_the_official_tools_back` (`apps/craftcrew/tests/install.rs`, fake bundle 0.9.0,
  fake CLI 0.8.0 in a temporary home, a fake release behind `file://`): `apps --json` says `cli_matches: false`; the hub
  of a task lists no `vectorcraft__*` tool and `apps_list` says "not used: vectorcraft-cli 0.8.0 is not from the
  release of VectorCraft 0.9.0"; after four listings the log has the warning once; `install-cli vectorcraft --yes`;
  then `cli_matches: true`, `apps_list` says "… tools as vectorcraft__<tool>" and `vectorcraft__ui_inspect` is listed.
- `a_cli_matches_only_its_apps_version` (proto): the rule and an old daemon's status without the field.
- Criterion 3: `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`;
  `cargo test -p craftcrew-proto -p craftcrew-craft -p craftcrew-core -p craftcrew-daemon -p craftcrew-ui-egui`
  (680 passed) and, after the proto test was added, `cargo test -p craftcrew-proto a_cli_matches` and
  `cargo clippy -p craftcrew-proto --all-targets`; `cargo test -p craftcrew` (273 passed, 0 failed);
  `cargo xtask layers`; `cargo xtask no-api`. The full `cargo xtask ci` was not run (the manager runs it).
- Looking at the result: the demo app was started with a temporary `CRAFTCREW_HOME`/`CRAFTCREW_WORKSPACE` on control
  port 7995 (a stale CLI put into the demo data for that run only, then removed) and stopped again; `ui.screenshot`
  answered "no frame was presented" twice, also after `ui.focus`. No picture was read.

## Not done

- The pixels of the new row were not looked at (see above). Everything else in the unit is done.
- The disk filled up during this unit (117 MB free): I removed old build artefacts from this worktree's own
  `target/debug/deps` (6.2 GB, files of crate builds older than the three newest per crate). Nothing outside the
  worktree's `target` was touched.
