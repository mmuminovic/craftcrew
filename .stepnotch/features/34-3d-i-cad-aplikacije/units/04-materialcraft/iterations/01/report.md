---
schema_version: 1
iteration: 1
intent: initial
summary: MaterialCraft is the sixteenth app — command.run dialect, no port env, auth-first token from the environment, --bridge with a bare port, maps and .mcmat export, fixtures, docs
created_at: '2026-11-07T23:40:00.000Z'
criteria_met: [1, 2, 3, 4, 5, 6, 7]
follow_ups:
  - "Bridged `materialcraft-cli mcp` has no file tools at all; CraftCrew's transfers use the raw channel (as built). Headless tools take paths relative to the roots only."
  - "Not checked in a running MaterialCraft (not installed)."
---

- `CraftApp::MaterialCraft` (3D & CAD). Catalog: `MaterialCraft.app`, `ai.storyteller.materialcraft`,
  `materialcraft-cli`, `port_env: None`, port **7988** (README 7878 = PhotoCraft), `TokenStyle::AuthFirstEnv` with
  `MATERIALCRAFT_CONTROL_TOKEN`, `Dialect::CommandRun`, MCP `--bridge <port>` with `McpAddr::Port` (a host makes it
  fail), `Quit::Menu("ui.quit")`, `closes_idle` (600 s). `headless_args`: `mcp` with roots.
- Adapter: `file.newPackage` + `file.new {template: "pbr"}`, `file.open`, export png/jpg/tga/exr maps
  (`file.export {dir}`) or a portable `.mcmat` (`file.exportMaterial`, which TextureCraft loads), import
  `file.importBitmap` (images and SVG), save as `.sbs`. 7 rows.
- Risky (MATERIALCRAFT): `ui.quit`, `file.newPackage`/`file.open` (replace without asking), every save/export,
  `file.sendToTextureCraft` (writes outside the task folder), presets; `kind()` tests. Headless list
  `command_list` (86).
- fake-craft: MaterialCraft speaks `command.run` and wants `auth` with `MATERIALCRAFT_CONTROL_TOKEN`.
- Fixtures (20 real commands of 0.2.0), release `v0.2.0`, `docs/APPS.md` `## MaterialCraft` and rows in every table,
  fonts (no fonts: a built-in stroke font in the `text` node), README/GUIDE/ARCHITECTURE.
- With this unit CraftCrew has all 16 apps of the plan. `cargo xtask ci`: all checks passed.
