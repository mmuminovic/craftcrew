---
name: Concert poster
category: Posters & print
description: Concert, gig, festival or club night poster: the real artist photo in one strong treatment (or a type-led poster), the artist's name as a typographic mark, weekday and date, prices and where to buy. Built in PhotoCraft, VectorCraft and DesignCraft as 500×700 mm and A3 print PDFs and two social formats.
skills: graphic-design, typography, brand-kit, social-formats
plan_first: false
---
Make a concert poster for `{{ARTIST}}` at `{{VENUE}}` on `{{EVENT_DATE}}`: the artist's real photo treated in PhotoCraft so it looks like their world, their name as a typographic mark drawn in VectorCraft, and the details set in DesignCraft at 500×700 mm, with A3, 1080×1350 and 1080×1920 versions. The look comes from the sound, `{{GENRE_AND_SOUND}}`. Use graphic-design and typography for the layout, brand-kit for the organizer's brand and social-formats for the digital versions.

## Inputs

- `{{ARTIST}}` — spelled exactly as the artist spells it (required).
- `{{EVENT_DATE}}`, `{{DOORS_TIME}}`, `{{START_TIME}}`, `{{VENUE}}` — from `info.txt` (required).
- `{{SUPPORT_ACT}}` — only if confirmed in `info.txt`.
- `{{TICKET_PRICES}}`, `{{TICKET_OUTLETS}}`, `{{URL}}` — prices (presale, on the day) and where to buy, only from `info.txt`.
- `{{AGE_LIMIT}}` — if any (from `info.txt`).
- `{{GENRE_AND_SOUND}}` — the music in a few words (required; it sets the treatment and the type).
- `{{ORGANIZER}}` — the promoter or venue whose logo goes at the bottom (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}` — taken from the artist's photo and the organizer's brand; `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` (optional).
- `{{LANGUAGE}}` — of the text (default: the language of the user's words).
- `{{PRINTER_SPEC}}` — the printer's spec (optional; it wins over every default below). `{{BLEED}}` — default 5 mm for 500×700 and 3 mm for A3. `{{COLOR_PROFILE}}` — the output profile the printer names (optional).
- `{{SLUG}}` — the short name every file starts with (default: from the artist and the date).
- Material in `{{MATERIAL_FOLDER}}`:
  - `artist/` — real promo photos, used with the permission of the photographer and the artist (optional; without them the poster is type-led).
  - `info.txt` — artist, support, date, doors and start, venue, prices, outlets, age limit (required).
  - `brand/` — the organizer's logo, fonts; `sponsors/` — logos of confirmed sponsors only.

## Deliverables

1. `brief.md` — the filled brief, ASSUMPTION for each choice, MISSING for each gap.
2. The treated photo as a PhotoCraft master (`.psd`) and a flattened copy; `{{SLUG}}_name-mark.vectorcraft` and SVG.
3. `{{SLUG}}_concert_500x700.designcraft`, `_500x700_print.pdf` and `_A3_print.pdf` (bleed and crop marks).
4. `{{SLUG}}_concert_1080x1350.png` and `_1080x1920.png` (the story: name, date and "Tickets" with `{{URL}}`).
5. A "sold out" or "last tickets" layer, prepared but hidden and not exported.
6. `review.md` — preflight and the checks below with their results; `handoff.md` — when to switch to the prepared layer, the printer's proof.

## Work plan

1. Read the material. Write `brief.md`. If the date, venue or ticket details are missing, stop before building and list what is needed.
2. Treat the photo in PhotoCraft in one strong treatment that fits `{{GENRE_AND_SOUND}}` (duotone, high contrast, grain); without a photo, plan a type-led poster.
3. Draw the name mark in VectorCraft.
4. Lay out 500×700 in DesignCraft on the hierarchy below; recompose A3 and the two digital versions.
5. Review against **Checks**, fix, export, write `review.md` and `handoff.md`.

## Print spec

- 500×700 mm, bleed `{{BLEED}}`, safe margin 20 mm; A3 297×420 mm, safe margin 10 mm.
- The photo at least 150 ppi effective at full size (500×700 mm with 5 mm bleed is 3012×4193 px).
- Print PDFs from DesignCraft with bleed and crop marks, fonts embedded, PDF/X-4 unless the printer asks for another standard. Do not promise a CMYK file: `handoff.md` names `{{COLOR_PROFILE}}` as the printer's conversion.

## Hierarchy (500×700)

1. `{{ARTIST}}` as the mark, 240–320 pt equivalent; it may cross the photo as long as it reads.
2. Weekday and date: 90–120 pt.
3. Venue: 48–60 pt. 4. `{{SUPPORT_ACT}}`: 36–44 pt.
5. Doors and start, prices, where to buy, age limit: 24–30 pt.
6. The organizer's logo and confirmed sponsors in one row at the bottom, all the same height.

## Craft rules

- The real photo in one strong treatment beats any generated scene; no generated performer, crowd or stage presented as this concert.
- People remember the weekday: it is always written with the date.
- The "sold out" version is used only when it is true; it stays a hidden layer until then.
- No other company's logo apart from confirmed sponsors' own files; no instrument brands.

## Checks

- The artist's name compared with `info.txt` letter by letter; the weekday computed from the date; every price and time from `info.txt`.
- The distance test: render the poster about 480 px tall (at roughly one arcminute per pixel, what normal eyesight resolves from 5 m); the name and the date read.
- Text over the photo: contrast at least 4.5:1 measured where it is weakest.
- `preflight.run` and `font.list` clean; in PdfCraft the page sizes include the bleed and every font is embedded; the hidden layer absent from the export.
