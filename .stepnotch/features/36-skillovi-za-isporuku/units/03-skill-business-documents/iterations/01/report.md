---
schema_version: 1
iteration: 1
intent: initial
summary: New skill business-documents — proposals, briefs, case studies, one-pagers, reports and letters in WordCraft with styles, contents, headers, page numbers, checked per page, handed over as docx + pdf
created_at: '2026-11-08T01:45:00.000Z'
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Command ids and the `styles.modify` para fields (`spaceBefore`, `lineSpacing {rule, value}`, `keepNext`) are from WordCraft 0.16's command list and `docs/mcp.md`; not run in a real WordCraft (not installed)."
---

- `skills/business-documents/SKILL.md`: brief → outline in `document.md` → WordCraft set-up (`layout.size`,
  `layout.margins`, `file.properties`) → styles first (`styles.modify` on Normal/Headings/Title/Caption, `para.style`,
  `font.list {all: true}`, `font.missing` empty) → parts (`insert.coverPage`, `references.toc`/`updateToc`,
  header/footer/`insert.pageNumber`, `insert.table`, `insert.picture` (PNG/JPEG — no SVG), `references.caption`,
  `insert.chart`, page breaks) → check (`review.spelling`, a PNG per page) → hand-over with paths (`.docx`, `.pdf`,
  versions `_v2`, combining/protecting through `pdf-delivery`); when the document is more design than text it points to
  DesignCraft. Checklist and summary.
- `skills/business-documents/reference.md`: structures of six documents, page set-up for A4/Letter and type sizes,
  and the WordCraft commands used.
- `BUILTIN` and `COMPANIONS` (`typography`); `cargo test -p craftcrew-core skills` passes.
