---
schema_version: 1
iteration: 1
intent: initial
summary: DeckCraft is the ninth app — catalog (port 7984), adapter, risky commands, fixtures, docs/APPS.md chapter; app lists in code and tests no longer hard-coded
created_at: '2026-11-07T17:40:00.000Z'
criteria_met: [1, 2, 3, 4, 5, 6, 7]
follow_ups:
  - "The UI letters (`Dk`) and colour (#fdba74, a lighter orange than VectorCraft's) are provisional; the UI unit (feature 35) reviews all 16 together."
  - "Not checked in a running DeckCraft (not installed here): the window's 52 extra UI commands, macOS's quit dialog, AutoRecover after `app.quit`."
---

**DeckCraft** (`CraftApp::DeckCraft`, group Documents):
- Catalog: `DeckCraft.app`, `ai.storyteller.deckcraft`, `DeckCraft`, `deckcraft-cli`, `DECKCRAFT_CONTROL_PORT`, port
  **7984** (documented 7979 = VectorCraft; README 7990 = CraftCrew's own), no token, no channel roots, placeholder
  `DECKCRAFT_CONFIG_DIR` (as FigCraft; `HOME` isolates it), MCP `--connect 127.0.0.1:<port>`, `Quit::Os` (the
  method drops unsaved changes), `closes_idle` (10 min).
- Adapter: new `file.new {size: [w/2, h/2] pt}` + `file.properties {title}`; open `file.open`; export `file.export
  {path, format}` for pdf, pptx, png/jpeg (`all: true`: one image per slide), gif, deckcraft; import by extension:
  `insert.picture`, `insert.video`, `insert.audio`, `slide.reuse` (another deck); save as `file.saveAs` (`.deckcraft`,
  never `.pdf`, which would move the deck's path). 10 rows in `crates/craft/tests/adapters.rs`.
- Risky (`capabilities.rs` DECKCRAFT, from `docs/APPS.md` › DeckCraft › Risky actions): `app.quit`, `file.close`,
  `file.revert`, `file.recovery.discard`, every save/export, preferences, `app.print` / `app.checkUpdates` /
  `show.start` (outside), `font.add`. Headless list: tool `list_commands` (331 commands in 0.16.0, read by the
  research agent with `deckcraft-cli` 0.16.0 headless). `headless_args`: `mcp` with roots on the task folder.
- Fixtures: `fixtures/craft/deckcraft/commands.json` + `headless-commands.json` (20 real commands from the 0.16.0
  list), README table; release fixture from the real `v0.16.0`; default version 0.16.0; fake MCP `list_commands`.
- `docs/APPS.md`: `## DeckCraft` (package, channel, document commands, risky actions, `deckcraft-cli mcp`, releases,
  notes) with `deckcraft/<path>@v0.16.0:<line>` sources; rows in the versions, summary, packages, connection limits,
  risky, clean quit and fonts tables; `### DeckCraft 0.16.0` and a line in Font facts for skills. README, GUIDE,
  ARCHITECTURE list DeckCraft.

**So the next apps touch fewer places**: CraftCrew MCP `APPS` = `CraftApp::NAMES`; the recipe schema's app
description and the recipe test's message come from `CraftApp::NAMES`; the hub's and `craftcrew mcp`'s instructions,
`craftcrew --help` and the config template no longer list every app; tests count with `CraftApp::ALL.len()` (updates
table lines, doctor's curl count, UI "Not installed"/"Install" counts and the connected state).
`recipes/schema.json` regenerated. `cargo xtask ci`: all checks passed.
