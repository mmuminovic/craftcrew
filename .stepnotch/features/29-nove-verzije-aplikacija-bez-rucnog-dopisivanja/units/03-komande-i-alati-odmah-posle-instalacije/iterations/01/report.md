---
schema_version: 1
iteration: 1
intent: initial
summary: After a successful install/update/rollback/build the new version's commands and MCP tools are read headless from its <app>-cli (source = "cli"), replaced by engine.commands at the first connection; a restart gets a channel check recorded in InstallDone and the audit
created_at: 2026-10-24T16:00:00+02:00
criteria_met: [1, 2, 3, 4, 5, 6, 7, 8, 9]
follow_ups:
  - "Criterion 10: `cargo xtask check-windows` passes. I did not run the full `cargo xtask ci` (project rule: stepnotch's check runs it). What passed: `cargo fmt --all`; `cargo clippy -D warnings --all-targets` on core, craft, daemon, mcp, testkit, proto, ui-egui and craftcrew; tests for core (lib), daemon, mcp, testkit, craft `capabilities`, ui-egui `updates_screen`, and craftcrew `install`, `commands`, `both`, `hub`, `mcp_control`, `approvals`."
  - "Windows: `probe_env` also points APPDATA/LOCALAPPDATA into the scratch folder, but apps that use the Known Folder API ignore those variables. The `*_CONFIG_DIR` / `FILMCRAFT_DATA_DIR` variables cover all apps except FigCraft, whose profile on Windows is not redirected. Not verified on Windows."
  - "`catalog.rs` gives FigCraft the profile variable `FIGCRAFT_CONFIG_DIR`, which FigCraft does not read. I left it unchanged as the brief asked; the probe relies on HOME for FigCraft and says so in a comment."
  - "`headless_args` stays in `daemon::official`, because the probe lives in the daemon (see below). Nothing is duplicated."
---

## Decisions
- **Where the probe lives:** `crates/daemon/src/probe.rs`, not `crates/craft`. The probe needs the MCP client
  (`craftcrew-mcp`), and craft and mcp are both L1 crates (ARCHITECTURE › layers). The pure parts are in craft:
  `capabilities::headless_list` (the table of how each app's list is read), `headless_commands`, and `parse`.
- **MCP client:** I reused `craftcrew_mcp::StdioClient` (initialize, then `notifications/initialized`, then `tools/list`, then `tools/call`).
  To make sure the process always ends, `StdioClient` now has a `Drop` that closes stdin, waits up to 2 s and kills
  the process. This also covers a failed `initialize`, which used to leave the process running. `close()` now just drops the client.
- **How each app's list is read** (I checked this on the installed 24 Oct 2026 CLIs, run headless with `HOME` and the profile
  variables in a scratch folder; see the table in `capabilities.rs` and `docs/APPS.md`):
  - MCP tool `command_list`: VectorCraft, PhotoCraft, LightCraft, FilmCraft.
  - MCP tool `list_commands`: DesignCraft (`{"commands": […]}`), EffectCraft, SoundCraft. SoundCraft's `commands` prints
    only a text table, and DesignCraft's `commands --json` takes `--json` as a filter and prints `[]`.
  - FigCraft: `figcraft-cli commands --json`, because its `list_commands` tool answers in prose. Its `menu` is one
    `"A/B"` string, which `parse` and `headless_commands` now split into a list.
- **Timeout:** each step (start + `initialize`, `tools/list`, the list) gets 20 s, so the whole probe takes at most a minute. The FigCraft
  CLI run also gets 20 s, then it is killed. Stderr is inherited, which puts it in the daemon log.
- **Lock:** the probe and the channel check run inside `install::apply`, under `apps_lock`. An install takes a few seconds longer, and no
  other app start or install can run in between. This is noted in the module doc.
- **Order in `apply`:** after `execute` succeeds, `afterwards()` runs: update the `apps` row, run the headless probe, then the channel check if the
  app was restarted (`ui.inspect` through `with_client_quietly`, with PhotoCraft's `auth` done by the client). If the check is OK,
  `after_start` reads the full `engine.commands`. Only then are `updates` and `audit` written, so `details.done.channel_check` is
  recorded. A failed check becomes `channel_check: "<error>"` plus a warning.

## What changed
- `015_capabilities_source.sql`: `source TEXT NOT NULL DEFAULT 'app'`. `Capabilities.source: CommandsSource { App, Cli }`.
  Rows written without the column read as `app` (tested).
- `commands.rs`: `on_connect` and `after_start` re-read the list when nothing is stored or only a `cli` list is (`needs_list`).
  `store` always writes `App` and keeps the stored tools.
- `probe::after_install`: needs the CLI from the app's own release (`official::cli`). If any row exists it does nothing. Otherwise
  it calls `fetch_headless`, stores the result with `source = Cli` and the tools via `official::classified`, and deletes the scratch folder.
  A failure becomes a warning: "the command list of <App> <v> was not read: …; it is read when the app first runs with its
  channel", plus `log::warn`.
- Scratch folder: `~/.craftcrew/cache/headless-probe/<app>-<v>/`, with `files/` (automation roots), `home/` (HOME, XDG, AppData)
  and `profile/<app>` (every catalog profile variable).
- `InstallDone.channel_check: Option<String>` (`#[serde(default)]`). The CLI prints "Its control channel answers (ui.inspect).",
  and the Updates screen adds "<App> runs again and its control channel answers.". Probe and check failures appear among the warnings.
- testkit: `fixtures/craft/<app>/headless-commands.json` holds the first 3 entries plus one save from each real headless answer, in the exact
  shape (README updated). In fake-craft, headless `mcp` now names its list tool like the real CLI and answers with that fixture (FigCraft:
  prose), and there is a new `fake-craft commands [--json] [--app]`. The fake release `<app>-cli` script hands `mcp` and `commands` to fake-craft
  and logs the arguments, `HOME` and the profile variable to `calls.log`. `make_fake_release_with_broken_cli` makes a release whose CLI fails.
- Docs: `docs/APPS.md` § How CraftCrew knows what each version can do (the after-install step, the per-app table, the `source` column, the
  replacement rule, the channel check) and § How CraftCrew forwards the official MCP (tools known without starting the app).

## Tests
- `capabilities::headless_lists_of_every_app`: each app's fixture through `headless_commands` and `parse`, covering DesignCraft's wrapper,
  FigCraft's string or null `menu`, EffectCraft without `params`, the classification, and errors for `[]`, prose and a missing `commands`.
- `probe::the_probe_keeps_to_its_scratch_folder`: HOME and all 7 profile variables point under the scratch folder.
- `apps/craftcrew/tests/install.rs` `install_update_and_roll_back`:
  - The install stores a `cli` row with the CLI's list and classified tools. `calls.log` shows `mcp --headless --automation-read-root
    <scratch>/files …`, with HOME and VECTORCRAFT_CONFIG_DIR in the scratch folder, and the folder is gone afterwards.
  - The update while the app runs re-reads the list (`app`, tools kept), the CLI shows the channel line, and the CLI was read once.
  - The rollback replaces the `cli` row of 0.9.0 without running the probe again.
  - The audit holds `channel_check` "ok" / "ok" / null.
- `a_cli_that_cannot_be_read_headless_is_only_a_warning`: the install succeeds with the warning, no row is stored, the scratch folder is gone, and
  the first start then reads the app's list.
- `apps/craftcrew/tests/commands.rs` `a_list_read_from_the_cli_is_replaced_at_the_first_connection`: on a new connection
  (`on_connect`) the `cli` row becomes `app` and the tools stay.
- `crates/ui-egui/tests/updates_screen.rs`: the channel-check sentence and a probe warning are shown.
- None of these run real apps or real CLIs. I ran the real CLIs by hand only to confirm the output shapes, with HOME and the profile
  variables in a scratch folder, as the brief allows.
