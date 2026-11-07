---
schema_version: 1
iteration: 1
intent: initial
summary: "New skill technical-drawing — CADCraft plans, parts and dielines in mm at 1:1, layers and line weights, checked text styles, dimensions, a sheet with a title block, PDF + DXF (DWG/SVG)"
created_at: '2026-11-08T03:20:00.000Z'
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Command ids (`new {metric}`, `units`, `layer.new`, `rectang`, `pline`, `offset`, `hatch`, `style`, `dimstyle`, `dimlinear`, `layout`, `pagesetup`, `mview`, `table`, `exportpdf`, `saveas`, `export`) are from CADCraft 0.18's list; not run in a real CADCraft."
---

- `skills/technical-drawing/SKILL.md`: brief and every size from the user → `new {metric: true}` + `units` (mm) → layers
  first (`layer.new`) → drawing at 1:1 (`rectang`, `pline` closed, `offset`, `hatch`, `block`/`insert`, or the user's
  DXF/DWG/SVG) → text styles checked for `trueType: true`, dimension style and dimensions → a sheet (`layout`,
  `pagesetup`, `mview`, a title block) and a look (`ui.render` through `app_call`, `app_screenshot`) → hand-over with
  versions (`saveas` .dxf/.dwg, `exportpdf` with line weights, `export` svg) and the scale stated. AutoLISP and scripts
  only when the user gives them.
- `skills/technical-drawing/reference.md`: an ISO-128-style layer table, the dieline layers (CUT, CREASE, PERF, BLEED,
  SAFE, ART) and how to hand a dieline to the printer, sheets and scales, text heights, the title block, export options.
- `BUILTIN` and `COMPANIONS` (`typography`); `cargo test -p craftcrew-core skills` passes.
