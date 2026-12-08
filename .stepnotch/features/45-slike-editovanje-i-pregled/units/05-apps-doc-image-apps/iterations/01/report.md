---
schema_version: 1
iteration: 1
intent: initial
summary: docs/APPS.md has a second "Since" part for VectorCraft 0.24.1, PhotoCraft 0.23.1, LightCraft 0.21.1, DesignCraft 0.22.0 and FigCraft (0.18.1 described, 0.19.0 installed), written only from the stored command lists and the CLIs' help, and the first table shows the installed versions.
created_at: 2026-12-08T01:20:00Z
criteria_met: [1, 2, 3]
follow_ups:
  - "For the policy (apps-core): each part has a \"Risky actions\" paragraph with the new commands that run code, write files or delete; the lists in § Risky actions and in crates/craft were not changed. The strongest: VectorCraft script.run, ui.runScript, ui.runInstalledScript (run JavaScript against the open documents), prefs.import, plugin.setEnabled and the CLI flag --allow-plugin-grants; LightCraft app.export with conflict \"overwrite\" and lens.downloadDatabase (network); FigCraft font.download (network, installs fonts) and file.save {overwrite}; DesignCraft layout.alternate.delete and links.unembed {dir}."
  - "VectorCraft changed a default that CraftCrew relies on: document.export without ppi and scale now renders at the document's raster effects resolution (0.16.0: ppi 72, scale 1). A transfer or recipe that exports a PNG without a size gets another pixel size than before; whoever owns the adapters should decide whether to pass scale."
  - "PhotoCraft changed select.subject's default sampleAllLayers from true to false (the selected layer is sampled). The skills product-scenes and ai-commercial call it on the product's own layer, so they still do the right thing; nothing was changed."
  - "FigCraft 0.19.0 is installed, but CraftCrew has no command list and no CLI of it; its part describes 0.18.1. After the app has run once under CraftCrew, compare list 0.18.1 with 0.19.0 and add the difference."
  - "CraftCrew's stored comparison for LightCraft 0.21.1 lists app.export as removed, because 0.20.0 was read headless (with parameters) and 0.21.1 from the app (a menu command without them). The comparison of a headless with an app list gives false \"removed\" entries; that is in the capabilities code (apps-core)."
  - "§ Fonts still has its per-app headings at the October versions (VectorCraft 0.16.0 and so on); it is outside the five sections this unit may change."
---

## What was done

- A new part after the existing "Since …" part in each of the five sections of `docs/APPS.md`:
  "Since 0.16.0 (refreshed for 0.24.1 …)" for VectorCraft, "Since 0.15.1 (… 0.23.1 …)" for PhotoCraft, "Since 0.13.0
  (… 0.21.1 …)" for LightCraft, "Since 0.12.0 (… 0.22.0 …)" for DesignCraft and "Since 0.10.0 (… 0.18.1 …; 0.19.0 is
  installed)" for FigCraft. Each has: what is installed and how that was read; a paragraph naming its only sources and
  what they leave unchecked; **Command list** (counts, what was added by family, what changed for image work);
  **Document commands** (which of the commands the section names changed, and how); **Risky actions** (every command
  the section's list names still exists; changed texts; new commands that run code, write, delete or replace);
  **`<app>-cli`** (the differences of the two help texts and of the official MCP tool lists).
- The first table: the "installed" column of the five rows now reads, for example, "0.16.0; **0.24.1** on 2026-12-08";
  one new line under the table says the five apps were read again and from what. The old "Installed now: …" line of
  each of the five sections is marked with its date and points to the new part (nothing deleted).
- Nothing else in the document was touched: no other app's section, not § Risky actions, not § Fonts, not `AGENTS.md`.

## Files

- docs/APPS.md

## How it was verified

- Installed versions: `plutil -extract CFBundleShortVersionString raw /Applications/<App>.app/Contents/Info.plist` for
  the five apps: PhotoCraft 0.23.1, LightCraft 0.21.1, VectorCraft 0.24.1, DesignCraft 0.22.0, FigCraft 0.19.0. No app
  was launched.
- Command and tool lists: read from the table `capabilities` of `~/.craftcrew/craftcrew.db` with `sqlite3 -readonly`
  (app, version, source, date), copied into the scratch folder and compared by a script
  (`/private/tmp/claude-501/s/181451958278/scratchpad/image/apps5/diff.py`, `sect.py`): ids added and removed, changed
  parameter texts word by word, the ids each section's "Document commands" and "Risky actions" name. Pairs compared:
  PhotoCraft 0.15.1 → 0.23.1, VectorCraft 0.16.0 → 0.24.1, DesignCraft 0.12.0 → 0.22.0 (and 0.20.1), FigCraft 0.10.0 →
  0.18.1 (all read from the app), LightCraft 0.14.0 → 0.20.0 (headless) and → 0.21.1 (app); no list of LightCraft
  0.13.0 is stored, which the part says. Every count and quoted text in the parts was checked against that output; a
  few first drafts were wrong and corrected before the commit (the number of other families in VectorCraft, the
  number of `app.*` window commands in LightCraft, what `file.openAsSmartObject` does).
- Help: `<app>-cli --help` and `--version` of the stored CLIs under `~/.craftcrew/bin/<app>/<version>/` (base and
  newest; for PhotoCraft 0.23.1 and FigCraft 0.18.1 also `<subcommand> --help`), run with a temporary `HOME` and an
  empty environment; the temporary folder stayed empty, so nothing was written. No `mcp`, `run` or other working
  subcommand was started.
- `cargo test -p craftcrew-craft documented_commands`: 2 passed (`documented_commands_are_in_the_document` reads this
  file). `cargo fmt --all -- --check`: clean. `cargo xtask layers`: OK. `cargo xtask no-api`: OK. No crate was
  changed.

## Not done

- Nothing was read from the apps' repos or GitHub (the unit's sources are the lists and the help). So the window's
  launch flags, connection limits, token rules, release packages, and whether PhotoCraft's automation filter still
  refuses the commands its table marks as refused, stand as written for the October versions; each part says so.
- FigCraft's part is for 0.18.1, not for the installed 0.19.0; DesignCraft's CLI and tool list are those of 0.20.1.
