---
schema_version: 1
iteration: 1
intent: initial
summary: "New skill delivery-handoff (sorted delivery folder, names, contact sheet, README, last check) and creative-review criteria D1–D9 for decks, documents, spreadsheets, drawings and 3D"
created_at: '2026-11-08T03:45:00.000Z'
criteria_met: [1, 2, 3]
follow_ups:
  - "delivery-handoff is not in COMPANIONS: it sets no type itself (the contact sheet reuses pdf-delivery / pitch-deck, which bring typography)."
  - "Zipping the delivery folder is not possible with CraftCrew's tools (no program may be run); the skill says the folder is ready to zip."
  - "Copying files into the delivery folder uses the agent's own file tools inside the workspace, as brand-kit already does for logos; there is still no CraftCrew tool for copying files."
---

- New `skills/delivery-handoff/SKILL.md`: list what was asked (`delivery.md`) → collect the finals (`workspace_info`,
  `results_by_app`) and export what is only a project file → sort into `<project>_delivery_<date>/` with `01_source`,
  `02_print`, `03_digital`, `04_preview` → the name pattern → a contact-sheet PDF (PdfCraft `doc_combine` or a DeckCraft
  deck) → a README → the last check (every item, every file opens, nothing written over, reviewed). Checklist, summary.
- New `skills/delivery-handoff/reference.md`: the format for each use across all 16 apps, the name pattern, the README.
- `skills/creative-review`: the description covers decks, documents, spreadsheets, drawings and 3D renders; step 2 says
  how to look at them (DeckCraft `file.render`, WordCraft `file.exportPng`, PdfCraft `page_render`, screenshots); the
  reference has a second table D1–D9 (structure, facts, layout, typography with each app's font check, charts and
  tables, brand, accuracy of measures, material and light, hand-over) and how to average it. The 13 feed criteria stay.
- `BUILTIN`; `cargo test -p craftcrew-core skills` passes.
