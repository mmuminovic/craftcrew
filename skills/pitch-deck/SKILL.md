---
name: pitch-deck
description: Make a presentation in DeckCraft - a pitch or sales deck, a quarterly or KPI review, a case study or a webinar deck - with one message per slide, the brand's theme and fonts, real charts and pictures, speaker notes, checked slide by slide and handed over as .pptx, .pdf (slides and, if asked, notes or handouts) and a PNG per slide. Use it when the user asks for a deck, slides, a presentation, a pitch, a keynote or a sales or investor presentation.
---

# Pitch deck

A deck is read in a meeting or alone in an inbox: each slide has to work with nobody talking
over it. One message per slide, stated in the title.

## Steps

1. **The brief.** Who sees it (investors, a buyer, the team), where (presented, sent as a PDF),
   the one decision it asks for, the time it has. The brand from `brand.json` (skill
   `brand-kit`); facts, numbers and quotes only from the user's material (skill `ad-creative`,
   `proof.md`). Missing numbers stay as marked placeholders, never invented. What makes a deck
   much better (shared rules: skill `craftcrew-basics` › Material, references and quick
   questions): the real numbers, the logo, the brand template (`.pptx` or `.potx`), product
   screenshots or photos, a deck of theirs they like. When this message may ask and these are
   missing, ask in the quick quiz (`files` for the template, numbers and pictures; a `choice` for
   the audience or the length when the message leaves it open). Pictures for a mood or a section
   may come from free stock (`fetch_file` with source and license); charts never do.
2. **The storyline** in `deck.md` in the task or session folder, before any slide: the kind of deck
   from [reference.md](reference.md), then one line per slide — its title written as the
   message ("Churn fell 40% after onboarding v2", not "Churn"), what proves it (a chart, a
   picture, three points), the speaker note. Cut any slide that does not move the decision.
3. **Set up DeckCraft** (`app_commands` with `"file design slide"` for the parameters):
   `file.new` with `size` in points (16:9 is `[960, 540]`), then `file.properties` with the title.
   Brand colours with `design.colors {colors: {accent1…accent6, dk1, lt1}}` and fonts with
   `design.fonts {major, minor}`; a brand template the user gives is applied with
   `design.browseTheme {path}`. Fonts: skill `typography` (DeckCraft has no list of installed
   fonts: use a bundled family or the brand's own, and check `missingFonts` after `file.open`).
4. **Build the slides** with `slide.new {layout, title, body}` (layouts: title, titleAndContent,
   sectionHeader, twoContent, comparison, titleOnly, blank, pictureWithCaption). Pictures with
   `insert.picture {path, rect}` — logos as SVG from VectorCraft, photos and mockups from PhotoCraft
   or FigCraft exported into the task folder first. Numbers as real charts: `insert.chart {type,
   categories, series}` with the values from the user's data (read with GridCraft if it is a
   spreadsheet: GridCraft cannot export a chart picture), then `chart.options {title, legend,
   dataLabels}`. Tables with `insert.table`; a process or roadmap with `insert.smartArt`.
   Speaker notes with `slide.notes {text, index}`.
5. **Look** at every slide: `file.render {slide, scale: 1}` or `app_screenshot`. Fix what fails the
   checklist, then look again. Transitions only if presented, and the same one on every slide
   (`transition.set` + `transition.applyAll`).
6. **Hand over** (always with a path; without one DeckCraft opens a Save panel that blocks it):
   `file.saveAs` → `<project>_deck_v1.deckcraft`; `file.export` → `<project>_deck_v1.pptx`, and
   `<project>_deck_v1.pdf` (`layout: "slides"`; with notes `layout: "notes"`, a handout
   `layout: "handouts", perPage: 3`); PNGs of every slide with `{format: "png", all: true}` when
   they go to social media or a doc. Never save to `.pdf` with `file.save`: that moves the deck's
   own path. A final PDF that combines the deck with other documents goes through skill
   `pdf-delivery`. A deck that should play by itself as a video with a voice:
   [reference.md](reference.md) › The deck as a narrated video.

## Phases

When the session works in phases, the plan takes its phases from this table: each one stops with what the user reviews and waits for their answer. Leave out a phase the job does not need.

| Phase | Deliverable | The user reviews | Done when |
|---|---|---|---|
| `brief` | the audience, the decision asked for, the time, the numbers there are and the placeholders; no work in the apps | the brief and the missing numbers | the one decision is named |
| `storyline` | `deck.md`: one line per slide (the title as the message, the proof, the note) | the titles alone, read in order | the titles tell the story; every slide moves the decision |
| `slides` | the deck in DeckCraft: theme, fonts, slides, real charts, notes | a PNG per slide (`file.render`) | every slide passes the checklist |
| `finals` | `.deckcraft`, `.pptx` and `.pdf` (and PNGs when asked) | the PDF | the files open again and read; placeholders listed |

## Checklist

- [ ] Every title states a message; the titles alone tell the story.
- [ ] One idea per slide; at most ~6 lines or ~40 words of body text; nothing below 18 pt
      (24 pt and up when presented).
- [ ] Every number traced to the user's material; placeholders marked `[TBD]` and listed.
- [ ] Charts are real charts with labelled axes or data labels, not pictures of charts.
- [ ] Brand colours and fonts everywhere; `missingFonts` empty; logos sharp (SVG).
- [ ] The ask (the decision, the next step) on the last slide, with a contact.
- [ ] `.deckcraft`, `.pptx` and `.pdf` in the folder, opened once more to check they read.

## At the end

The storyline (slide number and its message), the files with their paths, the placeholders the
user still has to fill, and anything that did not work.
