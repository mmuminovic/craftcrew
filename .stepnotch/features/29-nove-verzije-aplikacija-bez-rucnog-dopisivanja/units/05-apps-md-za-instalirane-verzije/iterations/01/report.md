---
schema_version: 1
iteration: 1
intent: initial
summary: docs/APPS.md refreshed for the installed versions (VC 0.16.0, PC 0.15.1, LC 0.13.0, DC 0.12.0, EC 0.16.0, FC 0.12.0, FigCraft 0.10.0, SC 0.12.1); a "Since …" part per app, outdated claims marked in place, version table, releases and FreeBSD aarch64
created_at: 2026-10-24T23:00:00+02:00
criteria_met: [1, 2, 3, 4, 5, 6]
follow_ups:
  - "Criterion 7: `documented_commands_are_in_the_document` (and the other documented-command tests) pass. I did not run `cargo xtask ci` (project rule: stepnotch's check runs it). Only docs/APPS.md changed."
  - "Policy follow-ups (not changed here, as the brief says). PhotoCraft 0.15: `ui.dialog.confirm {dialog: \"discard\", choice: \"dontSave\"}` closes without saving (a RiskyWhen(Discard) rule); confirming a `__replaceSaved` save dialog writes over a file; `ui.gpu.simulateLoss {destroy: true}` closes the app (Quit); `channel.options {channel: \"mask\"}` and the `edit.keyboardShortcuts` set operations change the profile."
  - "VectorCraft 0.16: the `plugin.install` note in capabilities.rs ('installs a plug-in for this session') is wrong now (it is permanent, and `plugin.remove` deletes the module, #2695). `links.editOriginal` of a non-placed file and `attributes.openUrl` are refused over the channel. Candidates for the list: `color.removeProfile`, and `action.batch {destination: \"saveAndClose\"}` (saves over a folder of files). The other new preset/workspace deletes are already caught by the name rules (STORED)."
  - "VectorCraft 0.11+ also closes idle connections (5 min, no message). The client from unit 01 sees the EOF before sending and reconnects, so `catalog.rs` needs no change; the docs say so."
  - "FigCraft: `plugin.wasm` (FIGCRAFT in capabilities.rs, § Risky actions) is not a command of 0.6.0 or 0.10.0; remove it from both together (the documented-commands test ties them). Missing from the list: `widget.insert` and `plugin.event` (code), `collab.removePerson` (outside), `pref.autoSave` and `pref.publishServer` (profile), `variable.export`/`codeConnect.export`/`component.playground` with `path` (overwrite). `catalog.rs` `automation_roots: false` is outdated for FigCraft 0.7+, which has `--automation-read-root/--automation-write-root` (flags only). `profile_env: \"FIGCRAFT_CONFIG_DIR\"` is not read by the app (confirmed at v0.10.0; HOME isolates it)."
  - "SoundCraft 0.12.1: the method `app.quit` does not ask and drops unsaved changes (verified in code). The 'not verified' notes in catalog.rs and capabilities.rs can say so. `session.save_template` refuses an existing file without `replace: true`, so it could take the same OnPurpose rule as `session.save*`; `file.print_score` and `file.send_to_sibelius` write files; `track.load_preset` and `mix.insert_state` can reach hosted plug-in code."
  - "LightCraft 0.13: not in the list: `slideshow.export`, `slideshow.templates.export`, `print.exportPdf`, `mask.exportEffects`, `preset.export`, `curve.exportPresets`, `keyword.export` (write with `path`), `merge.hdrBatch`, `library.retrySidecars`, `slideshow.templates.delete`, `photo.openOriginalInExternal`; the new `app.export {destinationMode: \"sameAsOriginal\"}`. All 38 documented entries still exist with their conditions."
  - "DesignCraft 0.12: `window.importShortcuts`, `app.language` (profile) and `file.recovery.open` (removes what it read) are not in the list. DesignCraft still clones the control socket (the Windows inheritance bug LightCraft fixed in #1991); that it is affected is an inference."
  - "EffectCraft 0.16: `comp.savePreset`/`comp.deletePreset` write prefs.json (profile), and `mcp`'s roots don't count that as a write. FilmCraft 0.12: `labels.exportPreset {path}`, `labels.deletePreset`; the UI command `app.quit` is not in `engine.commands`, so its classification comes from `documented` through the by-name fallback (still risky). The `--bridge` client sends any failed call once more, edits included."
  - "Line references inside the old body (the parts describing the first-written HEADs) were not renumbered to the tags. They stay correct for the local checkouts they name; the new claims use `@v<version>` paths."
---

## How the refresh was done
- **Sources, without touching the local repos:**
  - `docs/control-protocol.md`, `docs/mcp.md` and `docs/agents.md` at the documented tag and at the installed tag, from `raw.githubusercontent.com`;
  - the release notes of every release in between, from `api.github.com/repos/storytold/<app>/releases` (8 requests, read-only);
  - the asset lists of the installed releases;
  - the installed `<app>-cli` (`--help`, `commands`, headless `mcp` `tools/list`, with HOME and the profile variables in a scratch folder; VectorCraft with `--headless`);
  - the bundles' `Info.plist` read with `plutil`;
  - `git status --porcelain` of the six local repos: still empty, HEADs unchanged.
- **Research:** five parallel agents (VectorCraft; PhotoCraft; LightCraft+DesignCraft; EffectCraft+FilmCraft; FigCraft+SoundCraft). Each diffed the docs, read the notes, checked code at the tag and the documented risky commands, and wrote a sourced result file. I wrote all the text in `docs/APPS.md` from those files.

## What changed in docs/APPS.md
- **§ How to read the sources:**
  - new convention: `<app>/<path>@v<version>:<line>` is the file at the tag on GitHub, and `#1234` is a PR;
  - the version table now has: first written from (HEAD, version then), refreshed against (tag, commit, publish time, release link), installed 2026-10-24 (all eight, from Info.plist). (Criterion 1.)
- **Each app's section gets a "### Since <old> (refreshed for <new>, 2026-10-24)" part** after its intro. It is grouped as Control channel / Connection limits / Document commands / Risky actions / `<app>-cli mcp` / Releases / Notes, and every bullet has a source (a path at the tag, a PR, a release URL, or "checked with <app>-cli <v> --help, 2026-10-24").
- **Claims that no longer hold are kept and marked in place** ("**Changed in 0.x:** …"), not deleted. (Criterion 6.) For example:
  - VectorCraft: `--control=PORT`, repeated root flags, idle close, `plugin.install` for the session, the MCP retry, the release workflow, the external-app list;
  - PhotoCraft: the unsaved-changes prompt and the single-instance lock;
  - LightCraft: the deadline, the MCP retry, the workflow, `pcraft`;
  - DesignCraft: Recovery at quit, `pcraft`;
  - EffectCraft: bad port, unknown arguments, the bridge retry;
  - FilmCraft: Cmd-Q, the bridge;
  - FigCraft: unknown options, automation roots, `plugin.wasm`;
  - SoundCraft: the `app.quit` "not verified".
- **Cross-app sections:**
  - **Summary table:** roots for FigCraft 0.7+ and DesignCraft `mcp` 0.9+.
  - **§ Connection limits:** VectorCraft 0.11+ idle close, LightCraft dropping requests not started, a new SoundCraft row, FigCraft confirmed.
  - **§ Common protocol:** a paragraph on what changed for the installed versions.
  - **§ Risky actions (PhotoCraft row):** the `discard` dialog `dontSave`, confirming `__replaceSaved`, `ui.gpu.simulateLoss {destroy}`.
  - **§ Risky actions (other rows):** FigCraft `plugin.wasm` marked; SoundCraft `app.quit` checked.
  - **§ Where the code differs:** point 2 (VectorCraft and LightCraft idle close), point 4 (FigCraft and DesignCraft confinement), point 6 (deadlines that now drop requests not started), and the MCP retry item under it.
  - **§ How CraftCrew launches and quits apps:** the SoundCraft row of the clean-quit table (the method `app.quit` checked for 0.12.1).
  - **§ How CraftCrew checks official releases:** "all six" became eight, plus a table of the installed releases (tag, time, file count), the packages CraftCrew uses all present, and **no FreeBSD aarch64** since the releases of 2026-10-21/22 (the notes' text quoted, craft-common-actions#39, the last releases that had it). Each app's `### Releases` starts with the same check. (Criterion 5.)
  - **§ Verification:** how the refresh read its sources.
- **Criterion 2 (LightCraft):** the idle close is in § Connection limits, point 2 of § Where the code differs, LightCraft › Since 0.6.0 (Control channel, Notes) and LightCraft › Connection limits. Sources: `IDLE_TIMEOUT` at `lightcraft/apps/lightcraft/src/control_server.rs@v0.13.0:67`, `lightcraft/docs/control-protocol.md@v0.13.0:20-28`, #2027.
- **Criterion 3 (PhotoCraft):** #8680 (data-set folder checks, PSD/PSB linked smart objects as pixels, re-rendering linked files, refusing `__export`/`__replaceSaved`/`__diskChanged` through `ui.dialog.set`/`open`), `document.pixel`/`sampleColor` returning four numbers 0..1, `app.save {quality, jpegFormat}`, and `__replaceSaved`. All with sources.
- **Criterion 4:**
  - VectorCraft: repeated root flags (#3631 for #3546, 0.15.0; the brief said 0.16), `run --commands FILE|-` (#3630 for #3147).
  - FilmCraft: Cmd-Q asks (#2006), and the method and the command `app.quit` are unchanged (`filmcraft/crates/ui-egui/src/control.rs@v0.12.0:463-468`, `panels/keyboard.rs@v0.12.0:132`, `:216-219`).
  - SoundCraft: `mix.send` refuses an unknown bus (#829).
  - DesignCraft: the guide and column-guide commands.

## Corrections to the brief's known differences
- FreeBSD aarch64 was dropped from the releases of 2026-10-21 on (VectorCraft 0.14.0, LightCraft 0.10.0, EffectCraft 0.13.0, FilmCraft 0.10.0, FigCraft 0.9.0, SoundCraft 0.11.0, DesignCraft 0.11.0), and from PhotoCraft 0.13.0 (2026-10-22). Not only from the 22/23 Oct releases.
- VectorCraft repeatable root flags came in 0.15.0, not 0.16. VectorCraft's `docs/mcp.md` was not only additions: "Synchronous calls" was replaced by long calls, cancellation and progress.
- DesignCraft's shortcut import is the UI command `window.importShortcuts`, not `shortcuts.import`.
