---
schema_version: 1
iteration: 1
intent: initial
summary: Added `craftcrew app <APP> commands --headless` (the probe on demand), probed SolidCraft 0.30.1 (570 commands, 21 tools) and TextureCraft 0.4.0 (172 commands, 22 tools) without launching either, wrote manual SMOKE steps for the eight new apps and PdfCraft, added a headless step to `cargo xtask smoke`, and updated APPS.md › Verification; ci and check-windows pass
created_at: 2026-11-07T19:14:18Z
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - "The manual steps in docs/SMOKE.md › The newer apps (by hand, not run yet) have not been run. They need the user to install the apps (into a scratch install_dir, or /Applications if they decide so) and to launch them."
  - "The new headless step in `cargo xtask smoke` has not been run as part of a full smoke run, because the smoke spends subscription. `craftcrew app <app> commands --headless`, which it calls, was run by hand on this Mac."
  - "fake-craft's headless `mcp` does not accept SolidCraft's `--allow-path` argument, so the new integration test uses TextureCraft. The real solidcraft-cli was probed by hand."
---

## What was done

### 1. Headless probe through CraftCrew (criterion 3)
- **New option.** `craftcrew app <APP> commands --headless` is backed by `app.commands {headless: true}` and `commands::commands_headless`. It runs CraftCrew's own probe (`crates/daemon/src/probe.rs`) for the installed version on demand.
  - The probe was already part of `install`, `update` and `install-cli`.
  - An app installed outside CraftCrew that never ran with the channel, like SolidCraft here, had no way to get its list without being launched. Now it does.
- **Rules.**
  - The list is stored unless the app's own list is already stored: that one also has the window's commands, so it is kept.
  - Only the installed version can be read.
  - It cannot be combined with `--refresh`.
- **Refactor.** `probe::read` (read, don't store) was split out of `probe::read_and_store`. The log line `read N commands and M official tools headless from <app>-cli` moved into `read`, so every probe logs its counts.
- **Test.** `apps/craftcrew/tests/commands.rs::a_list_read_headless_on_demand_never_opens_the_app` uses fake-craft as `texturecraft-cli`. It checks:
  - the "not installed" hint;
  - the stored `cli` source and tools;
  - the scratch `HOME` and roots in the CLI's arguments, and that the scratch folder is deleted;
  - that an `app` list is kept;
  - that the version check and the `--refresh` conflict work;
  - that the window is never asked or started.
- **Run on this Mac.** Before the run, `CRAFTCREW_HOME` and `CRAFTCREW_WORKSPACE` pointed to `/tmp/ccprobe.*`; the scratch-folder path in the scratchpad was too long for the daemon's socket. Neither app was running before, and neither was launched.
  - **SolidCraft 0.30.1** (`/Applications/SolidCraft.app/Contents/MacOS/solidcraft-cli`): **570 commands** (read 29, modify 515, risky 26) and **21 official tools**.
  - **TextureCraft 0.4.0:** `craftcrew install-cli texturecraft --yes` downloaded `texturecraft-cli-0.4.0-macos-universal.zip` (16.9 MB, SHA256 matched `SHA256SUMS.txt`) into the scratch `CRAFTCREW_HOME`. The automatic probe after install, and `--headless` again, both read **172 commands** (read 14, modify 138, risky 20) and **22 official tools**.
  - Both match the counts already in docs/APPS.md.
- **Side effects checked afterwards:** none found.
  - No `solidcraft-cli` link in `/opt/homebrew/bin` or `/usr/local/bin`.
  - No `~/Documents/TextureCraft` and no `~/Library/Application Support/SolidCraft`.
  - No `solidcraft-mcp-*` folder left in `$TMPDIR`, no processes, no `launchctl` variable.
  - The daemon was stopped, and the scratch folder was deleted.

### 2. `cargo xtask smoke` (criterion 2)
- **What existed.** The smoke has an app list: `APPS = vectorcraft, photocraft`, which it launches.
- **What was added.**
  - `HEADLESS_APPS` with the eight new apps.
  - A step after `doctor`, "the newer apps' command lists, headless (no window)". For each installed app with a CLI it runs `craftcrew app <app> commands --headless --json`. An app that is not installed or has no CLI is only noted, and the step does not stop the chain.
  - The module doc and the `xtask` help text were updated.
- **Not run.** The smoke spends subscription and launches VectorCraft and PhotoCraft.

### 3. docs/SMOKE.md (criterion 1)
- **A dated record of today's headless check:** commands, daemon log, a table with commands and tools per app, and the side-effect checks.
- **"The newer apps (by hand, not run yet)".**
  - A common scratch setup: `HOME`, the profile variables, `install_dir`/`app_dirs` in the scratch folder, and VectorCraft as the other side of the transfers.
  - Six steps per app: install from the release, launch with the channel, token, `app_commands`, one transfer without AI, a quit that asks.
  - A table with each app's port, token behaviour, transfer command and quit behaviour. The transfer pairs were checked against `crates/craft/src/adapters.rs`, so CraftCrew supports them without AI.
  - Notes per app (SolidCraft's CLI symlink, no port variable for TextureCraft and MaterialCraft, DeckCraft's argument form, CADCraft's token file on restart).
  - A separate PdfCraft headless-only checklist: start refused, list read headless, transfer refused, no window process.
  - Cleanup steps.
- **Not run.** None of these steps were run.

### 4. Checks (criterion 4)
- `cargo xtask ci`: passes (fmt, clippy, tests, layers, no-api).
- `cargo xtask check-windows`: passes (the `x86_64-pc-windows-gnu` target is installed).

### 5. docs/APPS.md (criterion 5)
- **§ Verification** has a new entry for the eight new apps (2026-11-07):
  - The repos were read only from shallow clones at their release tags, with no cargo.
  - The local `~/Desktop/experiments` checkouts are no longer on this machine.
  - Only the official CLIs ran, headless, with a scratch `HOME`.
  - No app was launched, and nothing was installed into `/Applications`.
  - The CraftCrew probe results are recorded.
  - What is still to check, with a pointer to SMOKE.md.
- **§ How CraftCrew knows what each version can do** now describes `--headless`.

### Branch
- `new-artcraft-apps` has 23 commits over `main`, covering features 32–36. It is pushed and up to date with `origin/new-artcraft-apps`. StepNotch commits this unit.

## Files
- `crates/daemon/src/probe.rs`, `crates/daemon/src/commands.rs`, `crates/daemon/src/methods.rs`
- `apps/craftcrew/src/lib.rs`, `apps/craftcrew/tests/commands.rs`
- `xtask/src/smoke.rs`, `xtask/src/main.rs`
- `docs/SMOKE.md`, `docs/APPS.md`
