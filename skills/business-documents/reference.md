# Business documents: structures, page set-up and WordCraft's commands

## Structures

| document | sections, in order | length |
|---|---|---|
| **Proposal / offer** | cover · summary (the problem, the proposal, the price, the date) · the situation · what we will do (scope, deliverables) · how and when (phases, timeline table) · team · price (table, what is in and out) · terms · next step and signature | 4–12 pages |
| **Creative or project brief** | background · objective (one measurable line) · audience · the single message · mandatories (brand, legal) · deliverables (format, size, count) · timeline · budget · approvals | 1–2 pages |
| **Creator brief** | the two most important messages · audience in one line · content type and freedom · hook ideas (text on screen, what is seen, what is said) · references · mechanism (optional) · a simple outline · assets · variants to deliver (2–3 hooks, 2–3 endings, an organic and an ad CTA) — skill `campaign-plan`, creators.md | 1–2 pages |
| **Weekly marketing update** | wins · what was done · next week's priorities · blockers (who or what is needed) · numbers (ROAS and CPA week over week, leads, email, organic) | 1 page or an email |
| **Sales one-pager / FAQ** | the objections from sales calls and their answers · proof (results, testimonials) · a comparison with the alternatives · what the champion forwards to their boss | 1–2 pages |
| **Case study** | the client and the result in one line · challenge · approach · results (numbers first, a chart) · quote · what's next | 1–3 pages |
| **One-pager** | headline · three benefits or results · proof (numbers, logos, a quote) · offer · contact | 1 page |
| **Report** | title page · contents · summary · findings (one section each, with a chart or a table) · recommendations · appendix (method, data) | 5–30 pages |
| **Letter** | sender · date · recipient · subject · body (3–5 paragraphs) · closing and signature | 1 page |

## Page set-up

| paper | size | margins | body |
|---|---|---|---|
| A4 | 210 × 297 mm (`layout.size {name: "A4"}`) | 20–25 mm | 10.5–11 pt |
| Letter | 8.5 × 11 in (`{name: "Letter"}`) | 0.75–1 in | 10.5–11 pt |

Headings: H1 18–24 pt, H2 14–16 pt, H3 12 pt bold; space before a heading about twice the space
after it. Captions 9 pt; footers 8–9 pt.

## WordCraft commands used here (check them with `app_commands` first)

- Set-up: `file.new {template}`, `file.newFromTemplate {path}`, `layout.size`, `layout.margins`,
  `layout.orientation`, `layout.columns`, `layout.differentFirstPage`, `file.properties`.
- Styles: `styles.list`, `styles.modify {style, chr, para}`, `styles.create`, `para.style`,
  `styles.apply`; fonts `font.list {all: true}`, `font.missing`, `format.font`.
- Parts: `insert.coverPage`, `references.toc` / `references.updateToc`, `insert.header`,
  `insert.footer`, `insert.pageNumber`, `layout.pageNumberFormat`, `insert.table`,
  `insert.picture`, `references.caption`, `insert.chart`, `insert.pageBreak`, `layout.break`,
  `references.footnote`.
- Text: `text.insert {text, paragraphs: true}`, `edit.replaceAll`, `document.inspect`.
- Check and hand over: `review.spelling`, `file.exportPng {path, page, scale}`, `file.saveAs`,
  `file.exportPdf`, `file.printPdf {pagesPerSheet}` for a booklet.

WordCraft exports DOCX, PDF, PNG of a page, ODT, RTF, HTML, MD and TXT — no EPUB, PPTX or SVG.
