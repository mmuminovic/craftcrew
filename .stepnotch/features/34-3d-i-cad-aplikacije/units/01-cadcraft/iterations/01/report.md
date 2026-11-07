---
schema_version: 1
iteration: 1
intent: initial
summary: CADCraft is the thirteenth app — the token it writes to ~/.cache (AppFile, refusal keeps the id), port 7983, ui.quit, metric drawings, AutoLISP as code, fixtures, docs
created_at: '2026-11-07T21:00:00.000Z'
criteria_met: [1, 2, 3, 4, 5, 6, 7]
follow_ups:
  - "CADCraft has no automation roots, not even headless, so its headless sessions are not confined by the app; CraftCrew's policy checks the paths."
  - "Not checked in a running CADCraft (not installed): the 59 UI commands, the close prompt of `ui.quit`, what `plottermanager`/`stylesmanager` delete."
---

- `CraftApp::CADCraft` (group 3D & CAD; the display name keeps "CAD" in capitals, the id is `cadcraft`).
- Catalog: `CADCraft.app`, `ai.storyteller.cadcraft`, `cadcraft-cli`, `CADCRAFT_CONTROL_PORT`, port **7983**
  (documented 7979 = VectorCraft), `TokenStyle::AppFile` (field `token`, `$XDG_RUNTIME_DIR` else `~/.cache`,
  `cadcraft-control-{port}.token`), profile `CADCRAFT_CONFIG_DIR`, MCP `--connect 127.0.0.1:<port>`,
  `Quit::Command("ui.quit")` (the method drops unsaved work), `closes_idle` (10 min).
- Adapter: `new {metric: true}` (imperial otherwise); `open` (DXF, DWG, SVG); export pdf (`exportpdf {paper: "A4",
  fit: true}`), svg/png/dxf/dwg (`export`); no jpeg; import `import` (DXF, DWG) or `imageattach` (images); save as
  `.dxf`. 8 adapter rows.
- Risky (CADCRAFT): `app.quit`, `close`/`closeall`, `drawingrecovery`, every save/export/plot/publish, AutoLISP and
  scripts (`lisp`, `appload`, `script`, `cmdline.script`, `reinit`), `ui.updates.check`, settings; `kind()` tests.
  Headless list `list_commands` (457). `headless_args`: plain `mcp` (no roots exist).
- fake-craft: CADCraft makes its own token in `$XDG_RUNTIME_DIR` (the spawn points it at its temp dir) and refuses a
  wrong one keeping the `id` — the control client's "token refused" path for such refusals is exercised by the
  adapters test through the catalog.
- Fixtures (20 real commands of 0.18.0), release `v0.18.0`, `docs/APPS.md` `## CADCraft` and rows in every table,
  fonts (no list; a missing font is accepted silently, check `trueType`), README/GUIDE/ARCHITECTURE.
- The prompt-bar test now walks `CraftApp::ALL[2..]` instead of a hand-written list.
- `cargo xtask ci`: all checks passed.
