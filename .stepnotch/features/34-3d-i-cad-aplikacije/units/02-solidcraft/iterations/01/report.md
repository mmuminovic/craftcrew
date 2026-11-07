---
schema_version: 1
iteration: 1
intent: initial
summary: SolidCraft (community app, tangency-labs) is the fourteenth app — owner, its own bundle id and former ids, the CLI in the bundle, token in every request, headless with --headless --allow-path, Printables upload as risky
created_at: '2026-11-07T22:00:00.000Z'
criteria_met: [1, 2, 3, 4, 5, 6, 7]
follow_ups:
  - "`CatalogEntry::cli_in_bundle` (scan.cli prefers `Contents/MacOS/solidcraft-cli`) and `catalog::former_bundle_ids` (discover accepts the old ids) have no dedicated test yet; both are small branches."
  - "SolidCraft is installed on this Mac (0.30.1) but was not launched; the installed bundle was only read (Info.plist) and its bundled CLI ran headless by the research step."
  - "If CraftCrew ever checks the signing team, SolidCraft is signed by G5QA5U5X2S, not ArtCraft's DJ6XS33FX8 (CraftCrew does not check teams today)."
---

- `CraftApp::SolidCraft` (3D & CAD). Catalog: `owner: "tangency-labs"` (releases and source from
  `github.com/tangency-labs/solidcraft`; `{owner}` from unit 32/1), bundle id `io.tangencylabs.solidcraft`
  (`former_bundle_ids`: `ai.storyteller.solidcraft`, `ai.storyteller.solvecraft`, accepted by discover),
  `cli_in_bundle: true` (new field on every entry; `ScanConfig::cli` uses `Contents/MacOS/solidcraft-cli` at the
  app's version first), port **7989**, `TokenStyle::EveryRequest` with `SOLIDCRAFT_CONTROL_TOKEN`, profile
  `SOLIDCRAFT_SETTINGS_DIR`, `launch_env` `SOLIDCRAFT_UPDATE_CHECK=0` and `SOLIDCRAFT_MANAGED_BY=CraftCrew`, MCP
  `--connect 127.0.0.1:<port>`, `Quit::Method` (it asks). `headless_args`: `mcp --headless --allow-path <root>`
  (without `--headless` it would bridge to a running SolidCraft by itself).
- Adapter: `file.new {name}` (replaces the active design), `doc.open`, export stl/step/3mf/obj (`file.export`), import
  by extension `file.insert_step` / `file.insert_mesh` / `sketch.insert_svg`, save as `.sc`. 8 rows.
- Risky (SOLIDCRAFT): quit with force, `ui.documents`/`file.new`/`doc.recover` (discard), recovery and crash-report
  deletion, every save/export, **`file.open_in_easyprint` (uploads to Printables), `file.send_to_slicer`,
  `ui.agent_chat`** (outside), settings; `kind()` tests. Headless list `list_commands` (570).
- fake-craft: `request_token_env(app)` (FilmCraft and SolidCraft); SolidCraft always wants its token in every
  request; the fake MCP bridge and the raw test client send it.
- The releases test builds the expected download URL from each app's owner.
- Fixtures (20 real commands of 0.30.1), release fixture from `tangency-labs/solidcraft` `v0.30.1`, `docs/APPS.md`
  `## SolidCraft` (community app, side effects: the `/opt/homebrew/bin` symlink, AI client configs without
  `--control`) and rows in every table, fonts, README/GUIDE/ARCHITECTURE.
- `cargo xtask ci`: all checks passed.
