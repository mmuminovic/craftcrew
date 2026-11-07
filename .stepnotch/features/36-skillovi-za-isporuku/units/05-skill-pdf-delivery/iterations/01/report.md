---
schema_version: 1
iteration: 1
intent: initial
summary: "New skill pdf-delivery — the final PDF in headless PdfCraft (combine in order, bookmarks, labels, info, links, font and page checks, PDF/A and accessibility on request, an email copy, versions)"
created_at: '2026-11-08T02:30:00.000Z'
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Tool names are from `pdfcraft-cli mcp` 0.19's `tools/list` (`.stepnotch/research/pdfcraft/tools.json`); the skill tells the agent to read each tool's parameters first. Not run end to end through CraftCrew with the real CLI."
---

- `skills/pdf-delivery/SKILL.md`: collect the parts in the task folder (PdfCraft works headless there; its tools come
  as `pdfcraft__<tool>`, `transfer` does not reach it) → plan the order in `pdf.md` → combine (`doc_combine`,
  `page_insert_file`, `page_move`/`rotate`/`delete`) → navigation (`bookmark_add`/`bookmark_from_structure`,
  `page_number`, `doc_header_footer`, `links_from_urls`, `doc_set_info`) → the text limit (only Helvetica/Times/Courier
  and Western European letters: fix text in the source) → checks (`doc_info` fonts embedded, `page_render` /
  `render_preview` every page, `pdfa_verify`, `page_set_box`, `accessibility_check`) → save as a new version, an email
  copy (`doc_reduce`/`doc_optimize`), a password only on request, redaction/sanitizing only on request on a copy.
- `skills/pdf-delivery/reference.md`: print and screen checklists, names, and a table of the tools used.
- `BUILTIN` in `crates/core/src/skills.rs` (no typography companion: it sets no type); `cargo test -p craftcrew-core
  skills` passes.
