---
name: Double-sided A5 flyer
category: Posters & print
description: Flyer handed out, left on a counter or slipped into a parcel: the front grabs attention with one message, the back carries the reasons, prices, contact and a QR to a tracked link. Built in DesignCraft as a two-page A5 print PDF with bleed, plus front and back PNGs for online; real photos or a type-led front.
skills: ad-creative, graphic-design, typography, brand-kit
plan_first: false
---
Make a double-sided A5 flyer for `{{BRAND}}` in DesignCraft: the front attracts and carries one message, the back gives everything people need to act. Use ad-creative for the message and the reasons, graphic-design and typography for the layout, brand-kit for the brand.

## Inputs

- `{{BRAND}}` (required); `{{PRODUCT}}` — what is advertised (required).
- `{{KEY_MESSAGE}}` — the front's one message (required); `{{HEADLINE}}` — 3–7 words (optional; default: written from it).
- `{{OFFER}}` and `{{DEADLINE}}` — only when `info.txt` states a real offer and its end date.
- `{{REASONS}}` — three reasons to act, each true by the material (optional; default: from `info.txt`).
- `{{PRICE_LIST}}`, `{{ADDRESS}}`, `{{OPENING_HOURS}}`, `{{PHONE}}`, `{{URL}}` — only from `info.txt`.
- `{{QR_FILE}}` — the user's own QR code for the tracked link as SVG or PDF (optional; without it the code is generated in DesignCraft).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{LANGUAGE}}` — of the text (default: the language of the user's words).
- `{{PRINTER_SPEC}}` — the printer's spec, including the paper (optional; it wins over every default below). `{{BLEED}}` — default 3 mm. `{{COLOR_PROFILE}}` — the output profile the printer names (optional).
- `{{SLUG}}` — the short name every file starts with (default: from the brand).
- Material in `{{MATERIAL_FOLDER}}`:
  - `info.txt` — offer, reasons, prices, address, hours, phone, web address, social accounts, each as it must be printed (required).
  - `brand/` — the logo, `brand.json`, the fonts.
  - `photos/` — real photos of the product, the premises or the team (optional; without them the front is type-led).

## Deliverables

1. `brief.md` — the filled brief, ASSUMPTION for each choice, MISSING for each gap.
2. `{{SLUG}}_flyer_A5.designcraft` and `_flyer_A5_print.pdf` (two pages, bleed and crop marks).
3. `{{SLUG}}_flyer_front.png` and `_flyer_back.png` for online use.
4. `review.md` — preflight and the checks below with their results.
5. `handoff.md` — the tracked link the QR code holds, the paper to confirm, a printed proof to read at arm's length and to scan.

## Work plan

1. Read the material. Write `brief.md`. If `info.txt` is missing or lacks the contact details, stop before building and list what is needed.
2. Write the tracked link: `{{URL}}` with `utm_source=flyer` (and `utm_campaign` from `{{SLUG}}`), written out in `brief.md`.
3. Build the front, then the back, in one A5 document in DesignCraft on the layouts below.
4. Review against **Checks**, fix, export the PDF and PNGs, write `review.md` and `handoff.md`.

## Print spec

- A5 148×210 mm portrait, two pages, bleed `{{BLEED}}`; everything important 5 mm inside the trim, text 8 mm.
- Images at 300 ppi at the size placed.
- Print PDF from DesignCraft with bleed and crop marks, fonts embedded, PDF/X-4 unless `{{PRINTER_SPEC}}` asks for another standard. Do not promise a CMYK file: `handoff.md` names `{{COLOR_PROFILE}}` as the printer's conversion.

## Front

- Key visual (a real photo, or type-led) about 60 % of the page.
- `{{HEADLINE}}` at 36–48 pt, `{{HEADLINE_FONT}}` bold; a subheadline at 14–16 pt.
- `{{OFFER}}` when there is one, 24–30 pt, with its deadline.
- The logo small.

## Back

- Three reasons: a title at 14 pt bold and 1–2 lines at 10–11 pt each; icons in one style drawn in VectorCraft, or none; never emoji.
- `{{PRICE_LIST}}` in a simple table, 10–12 pt, tabular figures.
- Contact block: address, hours, phone, web address; the QR code at least 25×25 mm (scanned from hand height, about 0.25 m), with a four-module quiet zone, dark on light.
- Smallest text 8 pt (legal notes only).

## Craft rules

- The QR code is generated, never drawn by hand and never left as a placeholder: without `{{QR_FILE}}`, DesignCraft's `object.qrCode` (`type: "url"`, `content`: the tracked link exactly, `rect`: its place and size) makes it as vector art in a dark swatch, and its reply's `content` is what the code holds.
- One message on the front; the back answers "why", "how much" and "where".
- A flyer that goes home needs a reason to be kept: a price list, a schedule or a real offer.
- Photos only real ones of this business; a generic photo is never shown as the user's product or premises.
- Every fact from `info.txt`; a missing one is left out and listed as MISSING.

## Checks

- The arm's-length test: render each page about 1200 px tall (at roughly one arcminute per pixel, what normal eyesight resolves from 0.6 m); the headline reads at once, the 10 pt body without strain.
- A 100 % crop of the 8 pt and 10 pt text at 300 ppi: sharp, not too light against its background.
- Every price, phone number, address and opening hour compared with `info.txt` character by character.
- The QR code: a generated one holds the tracked link character by character (the `content` that `object.qrCode` answered); for `{{QR_FILE}}`, the link decoded from a render equals the tracked link, otherwise `review.md` says "not decoded".
- `preflight.run` and `font.list` clean; in PdfCraft two pages, each with the bleed, every font embedded.
