---
name: Roll-up banner (850×2000 mm)
category: Posters & print
description: Roll-up for a fair, conference, opening or point of sale, beside a table or at an entrance: logo above heads, message at eye level, QR at chest height, nothing important in the cassette zone. Built in DesignCraft from real photos, with a print PDF, a preview and a scale mockup next to a person's silhouette.
skills: graphic-design, typography, brand-kit
plan_first: false
---
Make a roll-up banner for `{{BRAND}}` for `{{SETTING}}`, seen from 2–5 m by someone walking past: in three seconds it says who this is and what they offer, and up close it gives the detail. Build it in DesignCraft by height zones from the floor. Use graphic-design and typography for the layout and brand-kit for the brand.

## Inputs

- `{{BRAND}}` (required); `{{SETTING}}` — where it stands: a fair stand, a conference, a shop, an entrance (required).
- `{{KEY_MESSAGE}}` — what is offered, in one sentence (required).
- `{{OFFER_POINTS}}` — up to three short things offered (optional; from `info.txt`).
- `{{URL}}`, `{{PHONE}}`, `{{STAND_NUMBER}}` — only from `info.txt`.
- `{{QR_FILE}}` — the user's own QR code for `{{URL}}` as SVG or PDF (optional; without it the code is generated in DesignCraft).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{LANGUAGE}}` — of the text (default: the language of the user's words).
- `{{PRINTER_SPEC}}` — the printer's spec: size, how much goes into the cassette and under the top rail, bleed (optional; it wins over every default below). `{{COLOR_PROFILE}}` — the output profile the printer names (optional).
- `{{SLUG}}` — the short name every file starts with (default: from the brand).
- Material in `{{MATERIAL_FOLDER}}`: `brand/` — the logo as SVG (required), `brand.json`, the fonts; `photos/` — real photos of the product, service or team (optional); `info.txt` — the message, the points, contact and stand number.

## Deliverables

1. `brief.md` — the filled brief, ASSUMPTION for each choice, MISSING for each gap.
2. `{{SLUG}}_rollup_zones.png` — the zone sketch at 1:10.
3. `{{SLUG}}_rollup_850x2000.designcraft` and `_print.pdf` (bleed per the printer; the cassette zone marked on a non-printing layer).
4. `{{SLUG}}_rollup_preview.png` and `_rollup_mockup.png` — the banner next to a 175 cm silhouette (preview only).
5. `review.md` — preflight and the checks below with their results.
6. `handoff.md` — the cassette and rail measurements to confirm, the printer's proof, the phone scan of the QR code from the proof.

## Work plan

1. Read the material. Write `brief.md`. If there is no logo file, stop before building and list it.
2. Draw the zone sketch from the table below, adjusted to the printer's cassette and rail figures.
3. Build the banner in DesignCraft at 1:2 with images at 300 ppi, or at full size with images at 150 ppi.
4. Draw the mockup with a simple 175 cm silhouette; review against **Checks**, fix, export, write `review.md` and `handoff.md`.

## Print spec

- 850×2000 mm unless `{{PRINTER_SPEC}}` says otherwise. The bottom 100–150 mm goes into the cassette or sits behind the table: background only. The top 30 mm is under the rail.
- Side safe margin 30 mm; bleed per the printer.
- Print PDF from DesignCraft with bleed, fonts embedded, PDF/X-4 unless the printer asks for another standard. Do not promise a CMYK file: `handoff.md` names `{{COLOR_PROFILE}}` as the printer's conversion.

## Zones by height (from the floor)

| Height | What goes there |
|---|---|
| 1700–1950 mm | The logo, large (at least 60 % of the width), seen above heads. |
| 1200–1700 mm | `{{KEY_MESSAGE}}` at eye level, cap height 60–90 mm, at most 2–3 lines. |
| 800–1200 mm | A real photo and/or `{{OFFER_POINTS}}` (letter height 30–40 mm); the QR code at chest height, its side at least the scanning distance ÷ 10 (from 1 m: 100 mm), four-module quiet zone, dark on light. |
| 300–800 mm | `{{URL}}`, `{{STAND_NUMBER}}`, or background. |
| below 300 mm | Background only: tables and legs hide it. |

## Craft rules

- The QR code is generated, never drawn by hand and never left as a placeholder: without `{{QR_FILE}}`, DesignCraft's `object.qrCode` (`type: "url"`, `content`: `{{URL}}` exactly, `rect`: its place and size) makes it as vector art in a dark swatch, and its reply's `content` is what the code holds.
- One strong background colour; no small text, no paragraphs.
- The logo at the top is how people find the stand: it is the largest element after the message.
- Photos only real ones; a scene's background blends into the banner colour without a hard edge.
- Facts and contact details only from `info.txt`.

## Checks

- On the mockup: the message at the silhouette's eye level, the logo above its head, nothing important below 300 mm or under the rail.
- The distance test: render the banner about 1380 px tall (at roughly one arcminute per pixel, what normal eyesight resolves from 5 m); the logo and the message read.
- The QR code: a generated one holds `{{URL}}` character by character (the `content` that `object.qrCode` answered); for `{{QR_FILE}}`, the link decoded from a render equals `{{URL}}`, otherwise `review.md` says "not decoded".
- Contact details and stand number compared with `info.txt`.
- `preflight.run` and `font.list` clean; in PdfCraft the page size matches the printer's figure with bleed, every font embedded.
