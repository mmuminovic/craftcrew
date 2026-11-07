---
schema_version: 1
iteration: 1
intent: initial
summary: WordCraft is the eleventh app — the key it writes into its profile (TokenStyle::AppFile, field `key`), port 7986, adapter, risky commands, fixtures, docs
created_at: '2026-11-07T19:30:00.000Z'
criteria_met: [1, 2, 3, 4, 5, 6, 7]
follow_ups:
  - "The key file's folder is written for macOS (`WORDCRAFT_PROFILE_DIR`, else `~/Library/Application Support/WordCraft`); Linux (`$XDG_CONFIG_HOME/wordcraft`) and Windows (`%APPDATA%\\WordCraft`) are not in the catalog yet."
  - "Not checked in a running WordCraft (not installed): the key flow, the quit refusal, whether the update check at start shows a window."
  - "Disk: the Mac ran out of space during this unit (target/debug had grown to 30 GB). I deleted my own downloads in the session scratchpad and `target/debug/incremental` (16 GB of cargo's incremental cache, rebuilt by cargo); no source or user files were touched."
---

- `CraftApp::WordCraft` (Documents). Catalog: `WordCraft.app`, `ai.storyteller.wordcraft`, `wordcraft-cli`, port **7986**
  (documented 7981 = DesignCraft's here), `TokenStyle::AppFile` with field `key`, folders
  `WORDCRAFT_PROFILE_DIR` then `~/Library/Application Support/WordCraft`, file `control-key.local-{port}`; profile
  `WORDCRAFT_PROFILE_DIR`; MCP `--connect 127.0.0.1:<port>` (the CLI reads the same key file); `Quit::MethodIfClean`
  (the method refuses while unsaved); `closes_idle` (30 s to the first authorised request).
- Adapter: `file.new {template: "blank"}`, `file.open`, export pdf (`file.exportPdf`), png (`file.exportPng {page: 1}`),
  docx/odt/rtf/html/md/txt (`file.saveAs`, a copy); import `insert.picture` (no SVG: refused with a hint) or
  `insert.textFromFile` for text documents; save as `.docx`. 9 adapter rows; the fake checks the key in every request.
- Risky (WORDCRAFT): quit with force, closes with force, every save/export/print, `file.rename` and `font.remove`
  (files), `font.add`/`file.options`/`file.setAuthor` (profile), `proof.installPack`, `ui.checkForUpdates`,
  `ui.printSubmit` (outside); `kind()` tests. Headless list `list_commands` (656); WordCraft's `location` (` › `)
  now becomes the menu path in `capabilities::headless_commands`. `headless_args`: `mcp` with roots.
- fake-craft: `Profile::own_token` (`OwnToken {field, dir_env, home_dir, name, keeps_id}`): WordCraft writes a new key to
  `<WORDCRAFT_PROFILE_DIR>/control-key.local-<port>` and wants it as `key`; `FakeCraftConfig` points the folder at its
  temp dir and reads the key back. The raw test client in `testkit/tests/fake_craft.rs` sends it in every request.
- Fixtures (20 real commands of 0.16.0), release `v0.16.0`, `docs/APPS.md` `## WordCraft` with sources and rows in
  every table, fonts (`font.list {all: true}`, `font.missing`), README/GUIDE/ARCHITECTURE.
- `names_round_trip` now compares `CraftApp::ALL` with `CraftApp::NAMES` (ids are checked by
  `display_names_match_ids`); the token test lists CraftCrew-made tokens and app-made ones separately.
- `cargo xtask ci`: all checks passed.
