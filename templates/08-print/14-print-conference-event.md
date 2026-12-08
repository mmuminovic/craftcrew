---
name: Conference / professional event system
category: Posters & print
description: Conference, meetup, panel or training: an A2 poster, an A4 programme from a CSV, a speaker card for each confirmed speaker and a LinkedIn announcement, all in one visual system built from the theme. Planned in three phases (system, print, social) so the user approves the system before everything else is built.
skills: graphic-design, typography, brand-kit, social-formats
plan_first: true
---
Make the print and social system for the conference `{{EVENT_NAME}}` by `{{ORGANIZER}}`, on `{{EVENT_DATE}}` in `{{VENUE}}`, around the theme `{{THEME}}`: one graphic motif drawn in VectorCraft, an A2 poster and an A4 programme in DesignCraft, speaker cards from one FigCraft component and a LinkedIn announcement. Use graphic-design and typography for the layouts, brand-kit for the brand and social-formats for the cards.

## Inputs

- `{{EVENT_NAME}}`, `{{ORGANIZER}}` — as written by the organizer (required).
- `{{EVENT_DATE}}`, `{{VENUE}}`, `{{CITY}}` — when and where (required; from `info.txt`).
- `{{THEME}}` — the conference theme (required); `{{MOTIF}}` — the graphic idea drawn from it (optional; default: proposed in phase 1).
- `{{ADMISSION}}`, `{{URL}}`, `{{DEADLINE}}` — fee or free, registration and its deadline (only from `info.txt`).
- `{{QR_FILE}}` — the user's own QR code for `{{URL}}` as SVG or PDF (optional; without it the code is generated in DesignCraft).
- `{{PHOTO_TREATMENT}}` — one treatment for every speaker photo, such as black and white or a duotone in the brand colour (optional; default: chosen in phase 1).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{LANGUAGE}}` — of the text (default: the language of the user's words).
- `{{PRINTER_SPEC}}` — the printer's spec (optional; it wins over every default below). `{{BLEED}}` — default 3 mm. `{{COLOR_PROFILE}}` — the output profile the printer names (optional).
- `{{SLUG}}` — the short name every file starts with (default: from the event name).
- Material in `{{MATERIAL_FOLDER}}`:
  - `speakers/` — a real photo of each confirmed speaker with their permission, and their name, title, organisation and talk title as they write them (required).
  - `program.csv` — time, session title, speaker, room (required for the programme).
  - `info.txt` — fee, registration, deadline, partners who confirmed (required).
  - `partners/` — logos of confirmed partners only; `brand/` — logo, `brand.json`, fonts.

## Deliverables

1. `brief.md` — the filled brief, ASSUMPTION for each choice, MISSING for each gap.
2. `{{SLUG}}_motif.vectorcraft` and its SVG.
3. `{{SLUG}}_poster_A2.designcraft` and `_poster_A2_print.pdf`; `{{SLUG}}_program_A4.designcraft` and `_program_A4_print.pdf` (bleed and crop marks).
4. `{{SLUG}}_speaker_<speaker-slug>_1080x1350.png` for every speaker, from one FigCraft component.
5. `{{SLUG}}_linkedin_1200x627.png`.
6. `review.md` — preflight and the checks with their results; `handoff.md` — the phone scan of the QR code from the proof, the printer's proof, what to re-export when a session changes.

## Phases

1. **System** — delivers `brief.md`, the motif in VectorCraft, the type and colour choices and the A2 poster as a full layout with real speaker photos in the chosen treatment; review: the motif, the hierarchy, the photo treatment, the facts.
2. **Print** — delivers the final A2 print PDF and the A4 programme built from `program.csv`, with preflight in `review.md`; review: every name, time, room and partner.
3. **Social and hand-off** — delivers the speaker cards from one component, the LinkedIn image, `review.md` and `handoff.md`; review: each speaker's name, title and crop.

## Formats and hierarchy

- A2 poster 420×594 mm, bleed `{{BLEED}}`, safe margin 12 mm: name 140–180 pt; date and city 70–90 pt; theme 36–44 pt; 3–6 speaker photos, the same size, the same crop from the shoulders, the same treatment; name 20–24 pt bold, title 14–16 pt; registration and the QR code, its side at least the scanning distance ÷ 10 (from 0.5 m: 50 mm), four-module quiet zone; partners in one row, all the same height.
- A4 programme 210×297 mm, bleed `{{BLEED}}`: a table of time, session, speaker and room, 10–11 pt, tabular figures for times; built from `program.csv`, so a change is a re-import.
- Speaker cards 1080×1350 (FigCraft component): photo, name at 72 px, talk title at 44 px, date and logo; safe zones from social-formats.
- LinkedIn 1200×627 for the announcement.
- Print PDFs from DesignCraft with bleed and crop marks, fonts embedded, PDF/X-4 unless the printer asks for another standard. Do not promise a CMYK file: `handoff.md` names `{{COLOR_PROFILE}}` as the printer's conversion.

## Craft rules

- The QR code is generated, never drawn by hand and never left as a placeholder: without `{{QR_FILE}}`, DesignCraft's `object.qrCode` (`type: "url"`, `content`: `{{URL}}` exactly, `rect`: its place and size) makes it as vector art in a dark swatch, and its reply's `content` is what the code holds.
- One motif, derived from the theme, on every piece; no stock photos of people at laptops.
- Confirmed speakers and partners only; each name spelled the way its owner spells it.
- Speaker photos all in one treatment and one crop, so no speaker looks more important by accident.
- Facts (fee, deadline, times, rooms) only from the material.

## Checks

- Every name, title, organisation, time and room compared with `speakers/` and `program.csv`; the programme's row count equals the CSV's.
- Speaker photos measured: the same size and the same head height on the poster and the cards.
- The distance test: render the A2 poster about 680 px tall (at roughly one arcminute per pixel, what normal eyesight resolves from 3 m); the name and the date read.
- The QR code: a generated one holds `{{URL}}` character by character (the `content` that `object.qrCode` answered); for `{{QR_FILE}}`, the link decoded from a render equals `{{URL}}`, otherwise `review.md` says "not decoded".
- `preflight.run` and `font.list` clean; in PdfCraft the page sizes include the bleed and every font is embedded.
