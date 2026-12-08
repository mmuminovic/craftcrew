---
schema_version: 1
iteration: 1
intent: initial
summary: "AniCraft is a headless-only app in CraftCrew: listed with the CLI of its own bundle, worked in through anicraft-cli mcp (commands, scripts, the document, a rendered frame), with the app's own confirm: true treated as the risk."
created_at: 2026-12-08
criteria_met: [1, 2, 3]
follow_ups: ["The Apps screen with AniCraft's tile was not seen as pixels (ui.screenshot: no frame was presented, the screen is locked); it is covered by kittest only.", "Nothing was run against the real anicraft-cli (only --help was allowed): the manual steps are in docs/SMOKE.md under AniCraft.", "AniCraft 0.3 has a window channel (anicraft --control, anicraft-cli mcp --bridge): CraftCrew stays headless-only for it; using the window is a separate unit.", "cargo xtask smoke does not include AniCraft (its list of headless apps was left as it is)."]
---

## What was done

- `CraftApp::AniCraft` (`anicraft`, group Video & audio, `works_headless`), the last in the list so the order of the
  others does not change.
- Catalog entry: `AniCraft.app`, `ai.storyteller.anicraft`, `anicraft-cli` with `cli_in_bundle` (the CLI is
  `Contents/MacOS/anicraft-cli`, always the app's version), no channel (port 7992 only to be unique), quit through macOS.
- Headless session (`crates/daemon/src/official.rs`): `anicraft-cli mcp` with no document (a new, empty one); **the
  arguments follow the version** (`headless_args_at`): 0.2 has no roots, from 0.3 `mcp` does not start without
  `--automation-read-root` / `--automation-write-root`, so it gets the workspace to read and the task folder to
  write. `--plugins` is never passed and the session runs with an empty `ANICRAFT_PLUGINS`; its working folder is
  the task folder. The probe that reads the command list after an install uses the same arguments.
- The app's five tools under CraftCrew's own: `anicraft_run` is decided as the command it runs and is what
  `app_execute` uses; `anicraft_run_script` is decided step by step; `anicraft_commands` is the command list
  (`headless_list`, `app_commands`); `anicraft_document` is `app_inspect`; `anicraft_render` is `app_screenshot`
  (the picture it returns is saved into the task's `screenshots/`).
- Risky rules (`crates/craft/src/capabilities.rs` table, `crates/core/src/policy.rs` point 5): AniCraft refuses what
  would lose work or replace a file until the params say `confirm: true`. With the flag, a command of `file.`,
  `plugin.`, `publish.`, `prefs.` or `macro.` is risky wherever its path is (asked about in Standard, refused in
  Auto); `file.new`/`file.open`/`file.recover` without it are changes; plug-in commands are code; a command with an
  `ffmpeg` param is code (0.2 runs that program); `file.discard_recovery` and `plugin.remove` delete files. A step
  of `macro.run {steps: [{cmd, params}]}` is read like a batch step (`cmd`).
- No transfers without AI (`adapters.rs`: every action answers "AniCraft works without its window …").
- UI lists: the tile letters "An", a colour, the demo's Apps and Updates lists. The card is the headless one that
  PdfCraft has ("Ready (headless)", "Works without a window", no Start).
- Agents' note for AniCraft (`APP_NOTES` in `crates/core/src/runner.rs`): the tool names, 0-based frames, save and
  export to new names, never `confirm: true` to get past a refusal.
- Test kit: a fake `anicraft-cli` (the five tools with the real definitions, the real refusal rules for `confirm`,
  the 0.3 rule about roots), command fixtures with real entries, the real release `v0.3.0` as the release fixture.
- Docs: `docs/APPS.md` (a section "AniCraft", rows in the summary tables, the policy paragraph), `docs/ARCHITECTURE.md`,
  `docs/GUIDE.md`, `README.md` (the app lists), `docs/SMOKE.md` (manual steps, not run), `recipes/schema.json`
  (regenerated with `cargo xtask recipe-schema`).

## Decisions

- **Sources.** AniCraft's repository is not on this machine, so its public repository was read on GitHub at the
  tags `v0.2.1` and `v0.3.0` (`docs/mcp.md`, the CLI's and the engine's sources, the latest release's file list),
  with a plain `curl` and nothing about this project in the requests. That is where the facts that differ from the
  brief come from: the id key is `command` (not `id`), 0.3 requires the two roots, the list's fields are
  `{id, label, menu, shortcut, params, mutates}`. The real CLI ran only with `--help`; the app was not started.
- **The installed version is 0.2.1, the latest release 0.3.0**, and their `mcp` arguments differ. Both are
  supported; a version that cannot be read counts as the current release.
- **0.2 has no roots**: reads are not fenced there (as with the other apps without roots); writes are held by
  CraftCrew's path rules. From 0.3 the app itself fences both.
- **`confirm: true` on an edit of the session's own document** (`layer.delete`, `timeline.clear_keyframe`, …) is a
  change, not a risk: `edit.undo` brings it back and nothing on disk changes until a save. Asking the user about
  each would stop every animation task in Standard for no loss.
- **A confirmed replace is asked about even inside the task folder**, as SoundCraft's `replace: true` is: the agent
  is told to write to a new name instead.
- **No document on the command line**: a session starts empty and the agent opens a file with `file.open`.
- AniCraft is the last `CraftApp`, in the group "Video & audio".
- The window channel of 0.3 is not used; the unit says headless only.

## Files

- `crates/proto/src/lib.rs`
- `crates/craft/src/{catalog,capabilities,adapters}.rs`, `crates/craft/tests/adapters.rs`
- `crates/core/src/{policy,hub,runner}.rs`, `crates/core/tests/policy.rs`
- `crates/daemon/src/{official,hub,probe}.rs`
- `crates/testkit/src/fake_craft/{mod,mcp}.rs`, `crates/testkit/src/releases.rs`,
  `crates/testkit/fixtures/craft/anicraft/{commands,headless-commands}.json`,
  `crates/testkit/fixtures/releases/anicraft.json`, `crates/testkit/fixtures/craft/README.md`
- `crates/ui-egui/src/{apps_screen,kit,theme,demo}.rs`, `crates/ui-egui/tests/{apps_screen,consistency}.rs`
- `apps/craftcrew/tests/headless_app.rs`
- `docs/APPS.md`, `docs/ARCHITECTURE.md`, `docs/GUIDE.md`, `docs/SMOKE.md`, `README.md`, `recipes/schema.json`
- Commit `64fa111` on `crew/apps-core`.

## How it was verified

- Criterion 1: `anicraft_is_listed_and_a_task_draws_and_renders_a_frame` (`apps/craftcrew/tests/headless_app.rs`):
  with a fake `AniCraft.app` 0.2.1 that has `anicraft-cli` in its bundle, `craftcrew apps` has a line with AniCraft
  and 0.2.1, `apps --json` has 17 apps and AniCraft with `cli_version` 0.2.1 and `cli_matches: true`,
  `apps start anicraft` refuses, and `app anicraft commands --json` has the list read from the CLI.
- Criterion 2: the same test runs a task (fake agent) that draws (`app_execute` → `anicraft_run {command:
  "draw.rect"}`), scripts an export (`intro.gif` is in the task folder), and takes a screenshot: `anicraft_render`
  ran once and `screenshots/…anicraft….png` is a 275×200 PNG; the window was asked nothing; the session started as
  `…/AniCraft.app/Contents/MacOS/anicraft-cli mcp`. `anicraft_s_tools_through_the_hub` (a 0.3.0 bundle, whose fake
  CLI exits without the roots): the five tools are listed, `app_commands` filters, an export writes the GIF, the
  same export again is refused by the app, with `confirm: true` it is refused in Auto and nothing reaches the CLI,
  a path outside the task folder is refused by the write root, `anicraft_render {frame: 3, scale: 0.25}` returns a
  138×100 PNG, a frame past the end is an error, `transfer` is refused, and the log shows both roots.
- `anicraft_s_confirm_is_the_risk` (`crates/core/tests/policy.rs`): 30 calls in all four modes.
  `headless_arguments_per_app` (daemon): the arguments for 0.2.1, 0.3.0, later and unknown versions.
  `anicraft_s_card_is_a_headless_one` (kittest). `the_anicraft_note`. The catalog, adapters, classification,
  "documented commands are in the document", fixtures and recipe schema tests cover the new app with the others.
- Criterion 3: `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`;
  `cargo test --no-fail-fast -p craftcrew-proto -p craftcrew-craft -p craftcrew-testkit -p craftcrew-ui-egui
  -p craftcrew-recipes` (419 passed, 0 failed); `… -p craftcrew-core -p craftcrew-daemon -p craftcrew-mcp` (376 passed, 0 failed);
  `cargo test --no-fail-fast -p craftcrew` (the full run: 273 passed, 2 failed, both tests that hold the printed list of every app, `craftcrew_apps_lists_every_app` and `all_eight_installed_and_latest`; AniCraft's line was added to them and `--test apps --test updates --test headless_app` rerun: all pass; the whole CLI suite was not run a second time); `cargo xtask layers`; `cargo xtask no-api`.
  The full `cargo xtask ci` was not run (the manager runs it).

## Not done

- Nothing was checked with the real `anicraft-cli` beyond `--help` (the unit allows only that): the shapes come
  from the app's sources and the tests use the fake.
- `xtask smoke` and a recipe or skill for animation are not part of this unit.
- AniCraft's tile was not looked at in the running app: the demo was started with a temporary `CRAFTCREW_HOME` and
  `CRAFTCREW_WORKSPACE` on control port 7995 and stopped again, and `ui.screenshot` answered "no frame was
  presented (screen locked, window minimized or fully covered)". The card is covered only by kittest.
