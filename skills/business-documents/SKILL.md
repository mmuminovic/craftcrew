---
name: business-documents
description: Write and lay out a business document in WordCraft - a proposal or quote, a creative or project brief, a case study, a one-pager, a report, a letter - with a clear structure, styles instead of hand formatting, a contents list, headers and page numbers, pictures and tables, checked page by page and handed over as .docx and .pdf. Use it when the user asks for a proposal, an offer, a brief, a report, a case study, a one-pager, a letter or any Word document; for a document that is more design than text (a brochure, a magazine page) use DesignCraft instead.
---

# Business documents

A business document is read to make a decision. The reader should find the answer on page one
and the details where the headings say they are.

## Steps

1. **The brief.** Which document ([reference.md](reference.md)), for whom, the decision or action
   it asks for, the length, the language and paper (A4 or Letter). Brand from `brand.json`
   (skill `brand-kit`); every fact, price and date from the user's material, never invented —
   unknowns stay as marked `[TBD]` placeholders.
2. **The outline** in `document.md` in the task or session folder: headings (level 1–3) with one
   line each on what the section says. The summary or the offer comes first. The text itself
   follows the skill `copywriting`: the reader, what they believe now and the one action, then
   its editing sweeps and its self-check of generated patterns.
3. **Set up WordCraft** (`app_commands` with `"file layout styles"` for the parameters):
   `file.new {template: "blank"}` (or `file.open` the user's template), `layout.size {name: "A4"}`,
   `layout.margins`, `file.properties {title, author, subject}`.
4. **Styles first** (skill `typography` for the fonts; `font.list {all: true}` shows what is
   installed): `styles.modify` on Normal, Heading 1–3, Title and Caption with `chr {font, size,
   color}` and `para {spaceBefore, spaceAfter, lineSpacing: {rule: "multiple", value: 1.15},
   keepNext}` (`keepNext: true` on headings keeps them with their text). Then text goes in with
   `text.insert` and gets its level with `para.style {style: "Heading 1"}` — never bold-and-big by
   hand. After setting fonts, `font.missing` must be empty.
5. **The parts:** `insert.coverPage {title, subtitle, author}` for a proposal or report;
   `references.toc {levels: 3}` after the headings exist (and `references.updateToc` at the end);
   `insert.header` / `insert.footer` and `insert.pageNumber {position: "bottom", format: "x of y"}`;
   tables with `insert.table {rows, cols, style}`; pictures with `insert.picture {path, width}`
   (PNG or JPEG exported into the task folder first — WordCraft takes no SVG) and
   `references.caption` under them; charts with `insert.chart` from the user's numbers;
   `insert.pageBreak` before big sections.
6. **Check:** `review.spelling`; look at each page with `file.exportPng {path, page, scale: 1}`
   or `app_screenshot` — no widow headings at a page end, no table split across a page without
   its header row, nothing overflowing the margins. Fix and look again.
7. **Hand over** (always with a path: without one WordCraft opens the Save As dialog):
   `file.saveAs` → `<project>_<document>_v1.docx`, `file.exportPdf` → `<project>_<document>_v1.pdf`,
   and, if a preview is wanted, `file.exportPng {page: 1}`. Never write over a file: the next version
   is `_v2`. A PDF that must be combined with other files or protected goes through skill
   `pdf-delivery`.

## Phases

When the session works in phases, the plan takes its phases from this table: each one stops with what the user reviews and waits for their answer. Leave out a phase the job does not need.

| Phase | Deliverable | The user reviews | Done when |
|---|---|---|---|
| `brief` | the document, the reader, the decision, the length and paper, the facts there are and the `[TBD]`s; no work in the apps | the brief and the open facts | the decision is named; every unknown listed |
| `outline` | `document.md`: the headings with one line each | the outline | the summary or the offer comes first |
| `draft` | the document in WordCraft: styles, cover, contents, tables, pictures, page numbers | a PNG per page (`file.exportPng`) | no widow headings, nothing past the margins, `font.missing` empty |
| `finals` | `.docx` and `.pdf` (and a PNG preview when asked) | the PDF | the checklist passes |

## Checklist

- [ ] The first page says what the document is, for whom, and the main answer or offer.
- [ ] Headings come from styles (the contents list shows them); levels never skip.
- [ ] Body 10–12 pt, line spacing 1.15–1.4, margins at least 20 mm; at most two families.
- [ ] Every number, price and date traced to the user's material; `[TBD]` placeholders listed.
- [ ] Tables have a header row; pictures have captions; page numbers on every page but the cover.
- [ ] `font.missing` is empty and the PDF opens with the same look as the window.
- [ ] `.docx` and `.pdf` in the folder.

## At the end

The document's outline (its headings), the files with their paths, the placeholders still to
fill, and anything that did not work.
