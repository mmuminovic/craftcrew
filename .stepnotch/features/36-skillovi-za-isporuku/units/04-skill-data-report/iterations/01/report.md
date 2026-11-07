---
schema_version: 1
iteration: 1
intent: initial
summary: New skill data-report — GridCraft import, cleaning, checked formulas, number formats, the right chart, print set-up, xlsx + csv + pdf; charts for decks/documents made in DeckCraft/WordCraft
created_at: '2026-11-08T02:05:00.000Z'
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "The print-area/print-titles commands are left to `app_commands \"pageLayout\"` (their exact ids were not checked in the 0.17 list beyond `pageLayout.orientation`)."
---

- `skills/data-report/SKILL.md`: the questions and the data (gaps marked, never guessed) → import (`data.getData`,
  `file.open`, `sheet.rename`) → clean (`formulas.convertToNumber`, `insert.table`) → formulas on a Summary sheet,
  checked (`formulas.evaluate`, `formulas.errorChecking`, a control total) → formats (`home.numberFormat`,
  `home.formatCells`, `home.conditionalFormat`, `view.freezeTopRow`) → a chart per question (`insert.chart`,
  `chart.set`), and the limit said plainly: no chart or sheet images, so for decks/documents the numbers are read
  (`sheet.read`) and charted in DeckCraft/WordCraft → print set-up → hand-over with paths (`.xlsx`, `.csv` with raw
  values, `.pdf`), and the PDF font limit (base-14 only) with the branded alternative. Checklist and summary.
- `skills/data-report/reference.md`: which chart for which question, number formats, checks before hand-over, and
  GridCraft's limits.
- `BUILTIN` and `COMPANIONS` (`typography`); `cargo test -p craftcrew-core skills` passes.
