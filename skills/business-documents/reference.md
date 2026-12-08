# Business documents: structures, page set-up and WordCraft's commands

## Structures

| document | sections, in order | length |
|---|---|---|
| **Proposal / offer** | cover · summary (the problem, the proposal, the price, the date) · the situation · what we will do (scope, deliverables) · how and when (phases, timeline table) · team · price (table, what is in and out) · terms · next step and signature | 4–12 pages |
| **Creative or project brief** | background · objective (one measurable line) · audience · the single message · mandatories (brand, legal) · deliverables (format, size, count) · timeline · budget · approvals; every line answers one of the eleven questions below | 1–2 pages |
| **Creator brief** | the two most important messages · audience in one line · content type and freedom · hook ideas (text on screen, what is seen, what is said) · references · mechanism (optional) · a simple outline · assets · variants to deliver (2–3 hooks, 2–3 endings, an organic and an ad CTA) — skill `campaign-plan`, creators.md | 1–2 pages |
| **Weekly marketing update** | wins · what was done · next week's priorities · blockers (who or what is needed) · numbers (ROAS and CPA week over week, leads, email, organic) | 1 page or an email |
| **Sales one-pager / FAQ** | the objections from sales calls and their answers · proof (results, testimonials) · a comparison with the alternatives · what the champion forwards to their boss | 1–2 pages |
| **Case study** | the client and the result in one line · challenge · approach · results (numbers first, a chart) · quote · what's next | 1–3 pages |
| **One-pager** | headline · three benefits or results · proof (numbers, logos, a quote) · offer · contact | 1 page |
| **Report** | title page · contents · summary · findings (one section each, with a chart or a table) · recommendations · appendix (method, data) | 5–30 pages |
| **Letter** | sender · date · recipient · subject · body (3–5 paragraphs) · closing and signature | 1 page |

## The creative brief: eleven answers

A brief is where the decisions are written down, so that every later choice can be traced to a
line of it. It is done when each of these has a concrete answer.

| # | Question | A usable answer | Not an answer |
|---|---|---|---|
| 1 | **The goal**: what should change for the business? | something that can be counted: sign-ups, orders, booked calls, people who understand the product | "engagement", "awareness" with no number |
| 2 | **The audience**: who is it for? | one kind of person, their situation and the doubt they have | "everyone", an age range |
| 3 | **The single message**: what must they remember? | one sentence | three messages (rank them; the brief carries the first) |
| 4 | **The tone**: how should it feel? | three to five words and a "but not": "playful, but not childish" | "modern", "cool" alone |
| 5 | **The mandatories**: what must be in it? | the logo and its rules, the colors and fonts, legal lines, the end card | "the usual" |
| 6 | **The deliverables**: exactly what is handed over? | a count with sizes and lengths: one 30 s film, three 6 s cuts, one still | "a video", "some posts" |
| 7 | **The placements**: where will it run? | the named places: Reels, pre-roll, the site's hero, a trade-show screen | "social" |
| 8 | **The references**: what is it like, and unlike? | two to four examples with what to take from each, and one to avoid | a link with no comment; twenty links |
| 9 | **The timeline**: when is it needed? | the date it goes live and who gives the last yes | "soon" |
| 10 | **The budget**: what may it cost? | a number or a range, as the user gives it | left out |
| 11 | **The measure of success**: how will it be judged a month later? | the number from line 1 and its target | "we'll see" |

Filling it from what the user gave:

- **Concrete**: write it down.
- **Vague** ("modern", "premium"): offer two readings that would look different and write the one
  chosen (the skill `revision-notes` has pairs to start from).
- **Blank, and it only changes details** (a reference, the tone): write the likeliest answer and
  mark it `[TBD: assumed]`.
- **Blank, and it decides what is made** (the single message, the deliverables, the placements,
  the date): ask when the message may ask; otherwise mark it `[TBD]` on the first page and say
  that the brief is not final without it. Never invent a budget or a date.
- **Contradictory** (three messages, two audiences): have them ranked; do not blend them.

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
