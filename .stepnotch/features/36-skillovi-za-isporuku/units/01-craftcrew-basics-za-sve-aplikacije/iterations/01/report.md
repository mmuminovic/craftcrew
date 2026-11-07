---
schema_version: 1
iteration: 1
intent: initial
summary: craftcrew-basics knows all 16 apps — a which-app-for-what table, rules for paths and headless apps, and a reference of formats and the ways between apps
created_at: '2026-11-08T01:00:00.000Z'
criteria_met: [1, 2, 3, 4]
follow_ups: []
---

- `skills/craftcrew-basics/SKILL.md`: the `description` names all 16 apps and says the skill also tells which app makes
  which deliverable; a new "Which app for what" table (deliverable → app → native file → hand-over formats), PdfCraft
  marked as working without a window on files in the task folder.
- Rules added under Files: always give a path to save/export/open (no path opens a blocking file dialog), and a
  headless app sees only the task folder (`transfer` does not reach it).
- New `skills/craftcrew-basics/reference.md`: what each app opens/places and exports and how it handles text and fonts
  (from `docs/APPS.md`), and the usual ways between apps (logo, numbers → chart in DeckCraft/WordCraft because GridCraft
  exports no chart images, deck/document → PdfCraft, print layout, the 3D product chain SolidCraft → TextureCraft with a
  MaterialCraft `.mcmat` → PhotoCraft, drawings, video).
- `crates/core/src/skills.rs` `BUILTIN` carries the reference. Targeted tests: `cargo test -p craftcrew-core skills`,
  `cargo test -p craftcrew --test skills` pass; the full `cargo xtask ci` is StepNotch's check.
