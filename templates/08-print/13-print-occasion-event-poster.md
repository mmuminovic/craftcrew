---
name: Religious or cultural occasion event poster
category: Posters & print
description: Poster for a community event tied to a religious or cultural occasion (a shared meal, a programme, a celebration, a talk or a charity drive): dignified and clear, dates and times only from the official source the user gives, sacred text or script only from a verified file. Built in DesignCraft as A3 and 500×700 mm print PDFs and two social formats.
skills: graphic-design, typography, brand-kit, social-formats, pdf-delivery
plan_first: false
---
Make a poster for `{{EVENT_NAME}}`, a `{{EVENT_TYPE}}` held by `{{ORGANIZER}}` for `{{OCCASION}}`, on `{{EVENT_DATE}}` at `{{VENUE}}`: dignified, warm and clear, in the community's own terms, with no kitsch. Lay it out in DesignCraft as an A3 poster and a 500×700 mm notice-board version, with 1080×1350 and 1080×1920 versions in FigCraft. Use graphic-design and typography for the layout, brand-kit for the organizer's brand, social-formats for the digital versions and pdf-delivery for the print PDFs.

## Inputs

- `{{EVENT_NAME}}`, `{{EVENT_TYPE}}`, `{{ORGANIZER}}` — as the organizer writes them (required).
- `{{OCCASION}}` — the religious or cultural occasion, named and spelled as the organizer's material names it (required).
- `{{EVENT_DATE}}`, `{{START_TIME}}`, `{{VENUE}}` — when and where (required; from `info.txt`).
- `{{CALENDAR_DATE}}` — the date in the community's own calendar, when it uses one (optional; only from the official source).
- `{{OFFICIAL_SOURCE}}` — the calendar or timetable the community uses for the occasion's dates and any times tied to it (required when the poster states such a date or time; given by the user).
- `{{AUDIENCE}}` — who is welcome (optional; from `info.txt`).
- `{{URL}}`, `{{PHONE}}` — registration or donation, only from the material.
- `{{TONE}}` — three words (optional; default: dignified, warm, clear).
- `{{SCRIPT_FONT}}` — a licensed font for a second script, when the poster carries one (optional; from `brand/`).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; without a brand, a restrained palette chosen with the community's own visual conventions as the material shows them (ASSUMPTION).
- `{{LANGUAGE}}` — of the text (default: the language of the user's words); a second language or script only from the material.
- `{{PRINTER_SPEC}}` — the printer's spec, including finishes such as metallic ink or foil (optional; it wins over every default below). `{{BLEED}}` — default 3 mm for A3 and 5 mm for 500×700. `{{COLOR_PROFILE}}` — the output profile the printer names (optional).
- `{{SLUG}}` — the short name every file starts with (default: from the event name).
- Material in `{{MATERIAL_FOLDER}}`:
  - `info.txt` — name, type, date (and the community calendar date, if any), time, venue, registration or donation, who is welcome, the official source of dates and times (required).
  - `brand/` — the organizer's logo, `brand.json`, the fonts.
  - `sacred/` — any sacred or traditional text, calligraphy or symbol, as a real file from its maker or a source with permission, with its reference and a note of who checked it (optional; nothing of this kind without it).
  - `photos/` — the organizer's own photos of the venue, used with permission (optional).

## Deliverables

1. `brief.md` — the filled brief, the sources of every date and time, ASSUMPTION for each choice, MISSING for each gap.
2. `{{SLUG}}_poster_A3.designcraft`, `_poster_A3_print.pdf` and `_poster_500x700_print.pdf` (bleed and crop marks).
3. `{{SLUG}}_instagram_1080x1350.png` and `_story_1080x1920.png`.
4. `review.md` — preflight and the checks below with their results.
5. `handoff.md` — the list for the organizer to confirm before printing: every date, the community calendar date, every time and its source, every sacred line and its reference, the spelling of the occasion's terms; the printer's proof.

## Work plan

1. Read the material. Write `brief.md`. If a date or a time tied to the occasion has no `{{OFFICIAL_SOURCE}}`, or a sacred text has no verified file, stop before building and list what is needed.
2. Note the community's own terms and conventions for this occasion from the material (names, spellings, what is and is not depicted); where the material is silent, choose the most restrained option and mark it ASSUMPTION.
3. Lay out A3 in DesignCraft on the hierarchy below; set any second script in `{{SCRIPT_FONT}}` in its own direction.
4. Recompose the 500×700 and the two digital versions, each for its own frame.
5. Review against **Checks**, fix, export, write `review.md` and `handoff.md`.

## Print spec

- A3 297×420 mm portrait, safe margin 10 mm; 500×700 mm, safe margin 20 mm; bleed `{{BLEED}}`.
- Images at 300 ppi at the size placed.
- A metallic or foil accent only as a separate layer when the printer offers it; otherwise a flat colour.
- Print PDFs from DesignCraft with bleed and crop marks, fonts embedded, PDF/X-4 unless the printer asks for another standard. Do not promise a CMYK file: `handoff.md` names `{{COLOR_PROFILE}}` as the printer's conversion.

## Hierarchy (A3)

1. `{{EVENT_NAME}}`: 90–120 pt.
2. Date and time: 48–60 pt; `{{CALENDAR_DATE}}` smaller, 28–32 pt.
3. Venue: 28–32 pt. 4. A one-sentence invitation: 20–24 pt.
5. A sacred line, if the material provides one: above the title, moderate size, with its translation and reference at 12–14 pt.
6. Registration or donation and the organizer's logo at the bottom.

An ornament, if any: one motif from the material or a plain geometric band drawn in VectorCraft, thin, never over text.

## Craft rules

- Dates and times only from `{{OFFICIAL_SOURCE}}`; a time tied to the occasion is for that day and that place.
- Sacred text, script, calligraphy and symbols are never generated, drawn or retyped from memory: only from the verified file in `sacred/`, placed unchanged, with its reference.
- Text in a second script is set in a font that supports it, in its own direction, and compared with the source file glyph by glyph.
- Use the community's own terms and spellings; never worship as a prop; no depiction of figures or places the community's conventions exclude; no specific real place of worship except the organizer's own, from their own photo with permission.
- No generated people; no imagery of other communities' occasions.

## Checks

- Every date, weekday and time compared with `info.txt` and `{{OFFICIAL_SOURCE}}`; the weekday computed from the date.
- `font.list` with nothing missing, `{{SCRIPT_FONT}}` in particular: zoom into every line in a second script and compare it with the source file (joins, marks, direction); a fallback font draws boxes or wrong shapes.
- The distance test: render the A3 poster about 480 px tall (at roughly one arcminute per pixel, what normal eyesight resolves from 3 m); the name and the date read.
- `preflight.run` clean; in PdfCraft the page sizes include the bleed and every font is embedded.
- The digital versions checked against their safe zones (social-formats).
