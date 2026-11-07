---
schema_version: 1
iteration: 1
intent: initial
summary: "New skill product-3d — SolidCraft model, MaterialCraft material, TextureCraft labels and paint, renders, PhotoCraft finish; PNG shots, GLB/USDZ, STEP/STL when made"
created_at: '2026-11-08T02:55:00.000Z'
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Command ids are from the 0.30.1 / 0.2.0 / 0.4.0 command lists (`sketch.*`, `solid.revolve`/`extrude`/`fillet`/`shell`/`emboss`, `render.*`, `file.exportMaterial`, `material.load`, `layer.add.decal`, `resource.text`, `file.exportMesh`); the chain was not run end to end in the real apps."
---

- `skills/product-3d/SKILL.md`: brief with real measures and the brand → model in SolidCraft (sketch → revolve/extrude →
  fillet/shell, embossed text; or the user's STEP/STL with `doc.open`; check the size; export OBJ/STL/3MF/STEP) →
  material in MaterialCraft (`file.newPackage` + `file.new {template: "pbr"}`, nodes, `file.exportMaterial` → `.mcmat`) →
  TextureCraft (`file.new {mesh}`, `material.load`, `layer.add.fill`, `resource.import` + `layer.add.decal`,
  `resource.text`) → renders (TextureCraft viewport or SolidCraft's `render.*` with `overwrite: false`) → PhotoCraft
  finish → hand-over (PNG per shot, GLB/USDZ, sources). Forbids `file.open_in_easyprint`, `file.send_to_slicer` and
  the agent chat unless asked. Checklist (measures, logo, light, material, sizes, versions) and summary.
- `skills/product-3d/reference.md`: shots and cameras, shop/social sizes, three-light set-up, PBR starting values for
  common materials, the chain of formats between the apps, and the relative-path rule of headless sessions.
- `BUILTIN` and `COMPANIONS` (`typography`); `cargo test -p craftcrew-core skills` passes.
