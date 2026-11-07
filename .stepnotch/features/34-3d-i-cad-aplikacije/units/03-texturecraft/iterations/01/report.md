---
schema_version: 1
iteration: 1
intent: initial
summary: TextureCraft is the fifteenth app — the command.run dialect, no port env, auth-first token from the environment, Quit::Menu("ui.quit"), mesh/texture export, fixtures, docs
created_at: '2026-11-07T23:00:00.000Z'
criteria_met: [1, 2, 3, 4, 5, 6, 7]
follow_ups:
  - "TextureCraft is installed here (0.4.0) but was not launched; its channel and screenshots are from source and the headless CLI only."
  - "Headless `texturecraft-cli mcp` tools take paths relative to the roots (forward slashes) and refuse absolute ones; agents in \"Both\" sessions must know it (written in docs/APPS.md; the product-3d skill should repeat it)."
---

- `CraftApp::TextureCraft` (3D & CAD). Catalog: `TextureCraft.app`, `ai.storyteller.texturecraft`,
  `texturecraft-cli`, `port_env: None` (only `--control <port>`), port **7987** (documented 7878 = PhotoCraft),
  `TokenStyle::AuthFirstEnv` with `TEXTURECRAFT_CONTROL_TOKEN`, `Dialect::CommandRun`, MCP `--bridge <port>`
  (`McpAddr::Port`), `Quit::Menu("ui.quit")`, `closes_idle` (10 min). `headless_args`: `mcp` with roots.
- Adapter (through `command.run`): `project.new`, `file.open`, export glb/usdz/obj/usda/usdc (`file.exportMesh`) or
  png/tga/exr maps into a folder (`file.exportTextures {dir}`), import `resource.import`, save as `.tcraft`. 7 rows;
  the adapters test reads `command.run`'s `id` as the command run.
- Risky (TEXTURECRAFT): `ui.quit`, the commands that replace the project without asking (`file.close`, `file.open`,
  `file.new`, `project.new`, `project.sample`), every save/export, templates and presets, `export.preset.remove`,
  and `material.link.*` / `material.load` that run `materialcraft-cli` (code); `kind()` tests. Headless list
  `command_list` (172).
- fake-craft: `Profile::command_run` (TextureCraft speaks `command.run` by default) and `token_env`
  `TEXTURECRAFT_CONTROL_TOKEN`; the fixture test lists with `command.list` for such apps.
- Tests no longer depend on the CLI's first column width: `common::narrow` puts it back at 13 characters (the CLI
  makes it as wide as the longest app name, which TextureCraft changed).
- Fixtures (20 real commands of 0.4.0), release `v0.4.0`, `docs/APPS.md` `## TextureCraft` and rows in every table,
  fonts (`text.fonts`, `resource.text` → decal), README/GUIDE/ARCHITECTURE.
- `cargo xtask ci`: all checks passed.
