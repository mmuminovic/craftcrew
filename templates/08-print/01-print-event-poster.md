---
name: Event poster (500×700 mm, A3, Instagram)
category: Posters & print
description: Street and online poster for a workshop, fair, opening, talk or charity event, with the date as the second-strongest element. The first message lays out the 500×700 mm and A3 print PDFs and the Instagram post in DesignCraft and FigCraft, and writes a key art prompt for the user's own AI image tool when there is no real photo.
skills: graphic-design, typography, brand-kit, social-formats, pdf-delivery
plan_first: false
generator: true
---
Make a poster for the event `{{EVENT_NAME}}` by `{{ORGANIZER}}`: a 500×700 mm street poster and an A3 version laid out in DesignCraft, and a 1080×1350 Instagram post in FigCraft, all in one hierarchy where the name reads first and the date second. The key art is a real photo from the material, or, when there is none, a scene the user generates in their own AI image tool from the prompt you write. Use graphic-design and typography for the layout, brand-kit for the brand, social-formats for the post and pdf-delivery for the print PDFs.

## Inputs

- `{{EVENT_NAME}}` — the event's name as the organizer writes it (required).
- `{{ORGANIZER}}` — who runs it (required); `{{BRAND}}` — the organizer's brand, when it has one.
- `{{EVENT_DATE}}`, `{{START_TIME}}`, `{{VENUE}}` — when and where (required; from `info.txt` only).
- `{{ADMISSION}}` — the price or "free admission" (from `info.txt` only); `{{URL}}` — registration or tickets (only from the material).
- `{{KEY_MESSAGE}}` — one sentence on what people get out of coming (optional; default: from `info.txt`).
- `{{AUDIENCE}}` — who should come (optional); `{{TONE}}` — three words (optional; default: from the brand).
- `{{BOLD_MOVE}}` — the one striking layout idea, such as a huge date across the full width (optional; default: your choice, written as ASSUMPTION).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; never guessed when the brand has them.
- `{{LANGUAGE}}` — of the poster's text (default: the language of the user's words).
- `{{PRINTER_SPEC}}` — the printer's spec (trim, bleed, safe zone, colour profile, PDF standard); it wins over every default below (optional).
- `{{BLEED}}` — default 5 mm for 500×700 and 3 mm for A3; `{{COLOR_PROFILE}}` — the output profile the printer names (optional).
- `{{QR_FILE}}` — the user's own QR code for `{{URL}}` as SVG or PDF (optional; without it the code is generated in DesignCraft).
- `{{SLUG}}` — the short name every file starts with (default: from the event name).
- Material in `{{MATERIAL_FOLDER}}`:
  - `info.txt` — name, date, time, venue, admission, registration, organizer, partners, each as it must be printed (required).
  - `brand/` — the logo (SVG for dark and light backgrounds if both exist), `brand.json`, the fonts.
  - `partners/` — logos only of partners who agreed to appear.
  - `photos/` — real photos of the venue or a past edition (optional; preferred to a generated scene).

## Deliverables

1. `brief.md` — the filled brief: every field, ASSUMPTION for each choice, MISSING for each gap.
2. `prompts.md` — only when there is no usable real photo: two key art prompts (below).
3. `{{SLUG}}_poster_500x700.designcraft` and `{{SLUG}}_poster_500x700_print.pdf` (bleed and crop marks).
4. `{{SLUG}}_poster_A3.designcraft` and `{{SLUG}}_poster_A3_print.pdf`, recomposed, not scaled.
5. `{{SLUG}}_poster_500x700_preview.png` (trimmed, 2000 px tall) and `{{SLUG}}_instagram_1080x1350.png`.
6. `review.md` — preflight and the checks below with their results.
7. `handoff.md` — what only the user can do: generate the key art (which prompt, how many takes, where to save them), the phone scan of the QR code from the printed proof, the printer's proof.

## Work plan

1. Read the material. Write `brief.md`. If `info.txt` is missing or lacks the date, time or venue, stop before building and list what is needed.
2. Choose the key art: the strongest real photo in `photos/`; without one, write `prompts.md` and build the layout around a marked placeholder of the exact crop.
3. Set the 500×700 poster in DesignCraft on the hierarchy below, with the brand's fonts and colours.
4. Recompose the A3 version and the Instagram post (FigCraft), each composed for its own frame.
5. Review against **Checks**, fix, export the print PDFs and the PNGs, and write `review.md` and `handoff.md`.

## Print spec

- 500×700 mm portrait, bleed `{{BLEED}}`, safe margin 20 mm; A3 297×420 mm, safe margin 10 mm.
- Images at least 150 ppi effective at full size: 500×700 mm with 5 mm bleed is 3012×4193 px. A smaller take is upscaled before it is placed and checked at 100 %.
- Print PDFs from DesignCraft with bleed and crop marks, fonts embedded, PDF/X-4 unless `{{PRINTER_SPEC}}` asks for another standard.
- Colour: build in the brand colours. Do not promise a CMYK file: when `{{COLOR_PROFILE}}` is given, `handoff.md` names it as the printer's conversion and lists the colours to judge on the proof (saturated brand colours, large dark areas).
- Smallest type: 14 pt on 500×700, 9 pt on A3.

## Hierarchy (500×700)

1. `{{EVENT_NAME}}`: 180–240 pt, `{{HEADLINE_FONT}}` bold, at most two lines, in the upper half.
2. Date and time: 90–110 pt, the second-strongest element (people look for "when"); write the weekday with the date.
3. Venue: 48–60 pt. 4. `{{KEY_MESSAGE}}`: 36–42 pt, one sentence.
5. Admission and `{{URL}}`: 30–36 pt; the QR code bottom right, its side at least the scanning distance ÷ 10 (from 0.5 m: 50 mm), with a four-module quiet zone, dark on light.
6. The organizer's logo bottom left (about 12 % of the width); partners in one row, all the same height, at most 12 mm.

## Key art prompt

Only when there is no real photo. Write two directions in `prompts.md`, each in this order, with nothing from another job:
- Frame: vertical 2:3 (500×700 with bleed is close to 5:7; say the crop), photographic or illustrated per `{{TONE}}`.
- Scene: one subject that shows what happens at `{{EVENT_NAME}}`; no faces unless the user provides real people with consent.
- Composition: the subject in the lower 55 %, the upper 45 % calm and even in tone for the title, described as part of the scene.
- Light, camera and palette from `{{PRIMARY_COLOR}}` and `{{ACCENT_COLOR}}`, in physical terms; no names of photographers or brands.
- Avoid: any text, letters, numbers, logos or signs; warped hands; doubled shapes; flat flash.

## Craft rules

- The QR code is generated, never drawn by hand and never left as a placeholder: without `{{QR_FILE}}`, DesignCraft's `object.qrCode` (`type: "url"`, `content`: `{{URL}}` exactly, `rect`: its place and size) makes it as vector art in a dark swatch, and its reply's `content` is what the code holds.
- One focal point: the name; the date is the second thing seen. Palette 60/30/10 from the brand; one bold move, not three.
- A real photo of the venue or a past edition beats a generated scene: people are coming to a real place. A generated scene is atmosphere, never presented as the event itself.
- Every fact (date, weekday, time, address, price, partner) comes from `info.txt`; a missing one is left out and listed as MISSING.
- Partners appear only with their agreed logo files; no other company's logo.
- The A3 and the post are recomposed: the name and the date keep their order and their share of the frame.

## Checks

- DesignCraft `preflight.run` and `font.list` with nothing missing; in PdfCraft (`doc_info`) the page size includes the bleed and every font is embedded.
- The distance test: render the poster about 480 px tall (at roughly one arcminute per pixel, what normal eyesight resolves from 5 m); the name and the date read.
- Every piece of information compared with `info.txt` letter by letter; the weekday computed from the date.
- Contrast of every text against its background at least 4.5:1, measured on the render.
- The QR code: a generated one holds `{{URL}}` character by character (the `content` that `object.qrCode` answered); for `{{QR_FILE}}`, the link decoded from a render equals `{{URL}}`, otherwise `review.md` says "not decoded". The phone scan from the proof goes into `handoff.md`.
- `review.md` ends with a table: file, size, bleed, ppi of every image, fonts, result.
