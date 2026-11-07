---
schema_version: 1
iteration: 1
intent: initial
summary: New skill pitch-deck — DeckCraft decks from a storyline, brand theme and fonts, real charts, notes, checked per slide, handed over as deckcraft + pptx + pdf (+ PNGs)
created_at: '2026-11-08T01:20:00.000Z'
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "The steps use DeckCraft 0.16 command ids from `.stepnotch/research/deckcraft/commands.json` (`slide.new`, `insert.chart`, `chart.options`, `slide.notes`, `design.colors`, `design.fonts`, `design.browseTheme`, `file.render`, `file.export`); not run in a real DeckCraft (not installed)."
---

- `skills/pitch-deck/SKILL.md`: brief → storyline in `deck.md` (titles as messages, proof, notes) → DeckCraft set-up
  (16:9 `[960, 540]` pt, `design.colors`/`design.fonts` or the brand's template with `design.browseTheme`) → slides
  (`slide.new` layouts, pictures exported from VectorCraft/PhotoCraft/FigCraft, real charts with `insert.chart` from the
  user's data — GridCraft has no chart images, `slide.notes`) → a look at every slide (`file.render` / `app_screenshot`)
  → hand-over with paths (`.deckcraft`, `.pptx`, `.pdf` slides/notes/handouts, PNG per slide; never `file.save` to
  `.pdf`; combining with other PDFs through `pdf-delivery`). Checklist and summary.
- `skills/pitch-deck/reference.md`: five kinds of decks with their slide order and length, sizes, type sizes for
  presented vs read decks, DeckCraft's font mapping, and the `file.export` options.
- `BUILTIN` and `COMPANIONS` (with `typography`) in `crates/core/src/skills.rs`; `cargo test -p craftcrew-core skills`
  passes.
