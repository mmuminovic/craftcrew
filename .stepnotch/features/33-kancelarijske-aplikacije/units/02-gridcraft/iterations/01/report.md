---
schema_version: 1
iteration: 1
intent: initial
summary: GridCraft is the tenth app — auth-first token from GRIDCRAFT_CONTROL_TOKEN, port 7985, MethodIfClean quit, adapter without image export, risky macros/printing, fixtures, docs
created_at: '2026-11-07T18:30:00.000Z'
criteria_met: [1, 2, 3, 4, 5, 6, 7]
follow_ups:
  - "GridCraft's headless `mcp` has no roots or file sandbox, so headless sessions (\"Both\") are not confined by the app; CraftCrew's policy is what checks the paths. Written in docs/APPS.md."
  - "`gridcraft-cli mcp --connect` retries a failed call once: a slow command may run twice (docs/APPS.md › GridCraft › Notes). CraftCrew itself never sends a change twice on its own channel."
  - "No command exports a chart or a range as an image; skills (feature 36) have to make charts in DeckCraft/WordCraft from the numbers."
---

- `CraftApp::GridCraft` (group Documents); catalog: `GridCraft.app`, `ai.storyteller.gridcraft`, `gridcraft-cli`,
  `GRIDCRAFT_CONTROL_PORT`, port **7985** (documented 7979 = VectorCraft), `TokenStyle::AuthFirstEnv` with
  `GRIDCRAFT_CONTROL_TOKEN` (never a `--control-token-file`, which it would open as a workbook), no roots,
  placeholder profile (`HOME` isolates it), MCP `--connect 127.0.0.1:<port>`, `Quit::MethodIfClean`.
- Adapter: `file.new`; `file.open`; export pdf (`file.exportPdf {sheets: "all"}`), csv, html, and tsv/json/xlsx
  through `file.saveAs`; no png/jpeg/svg; import `insert.picture` (PNG, JPEG) or `data.getData` (CSV, TSV, JSON);
  save as `.xlsx`. 9 rows in the adapters test.
- Risky (GRIDCRAFT): `app.quit`, `file.close`/`window.close` (force), every save/export/print, macros and scripts
  (`macro.run`, `macro.debug`, `control.press`, `automate.runScript`, `automate.trustScripts`), `ui.printSubmit`,
  `app.checkForUpdates`; `kind()` tests. Headless list: tool `list_commands` (385). `headless_args`: plain `mcp`
  (it takes no roots).
- fake-craft: `Profile::token_env` — GridCraft always wants `auth` first and takes the token from
  `GRIDCRAFT_CONTROL_TOKEN`; `FakeCraftConfig::new(GridCraft)` gives it one through the environment.
- Fixtures (20 real commands of 0.17.0, both shapes), release fixture `v0.17.0`, `docs/APPS.md` `## GridCraft` with
  sources and rows in every table, fonts (no list; its PDF uses only the base-14 fonts), README/GUIDE/ARCHITECTURE.
- The per-app quit test in `catalog.rs` now lists `(app, quit)` pairs, so a new app adds one line.
- Helper scripts used for this and the next apps live outside the repo (fixtures from `.stepnotch/research`, release
  fixture from the real API, APPS.md rows); everything they produced is in this diff.
- `cargo xtask ci`: all checks passed.
