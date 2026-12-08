---
name: Brochure cover (A4 front and back)
category: Posters & print
description: Cover for a catalogue, proposal or service brochure, where the cover decides whether it gets opened: front and back as one print spread in DesignCraft, with a spine when it is perfect-bound (width from the printer), plus front and back PNGs for web and email. Real photos or a type-led cover.
skills: graphic-design, typography, brand-kit, pdf-delivery
plan_first: false
---
Make the covers of the brochure `{{BROCHURE_TITLE}}` by `{{BRAND}}` in DesignCraft: the front and the back (summary and contact) as one print spread, with a spine when it is perfect-bound, plus PNGs of the front and the back for web and email. Use graphic-design and typography for the layout, brand-kit for the brand and pdf-delivery for the print PDF.

## Inputs

- `{{BROCHURE_TITLE}}` — the title as it must be printed (required); `{{BRAND}}` (required).
- `{{SUBTITLE}}`, `{{EDITION}}` — subtitle and year or season (optional; from `info.txt`).
- `{{SUMMARY}}` — the back cover text, 40–60 words (optional; default: written from the material, no facts it does not state).
- `{{PAGE_COUNT}}` — pages including the covers (required); `{{BINDING}}` — saddle-stitched or perfect-bound (required).
- `{{SPINE_WIDTH}}` — the spine width in mm from the printer, for perfect binding (required then; see Print spec).
- `{{PHONE}}`, `{{ADDRESS}}`, `{{URL}}` — only from `info.txt`.
- `{{QR_FILE}}` — the user's own QR code for `{{URL}}` as SVG or PDF (optional; without it the code is generated in DesignCraft).
- `{{BOLD_MOVE}}` — one striking idea, such as the title running across the fold onto the back (optional; default: your choice, ASSUMPTION).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{LANGUAGE}}` — of the text (default: the language of the user's words).
- `{{PRINTER_SPEC}}` — the printer's spec: bleed, spine, finishes, colour profile (optional; it wins over every default below). `{{BLEED}}` — default 3 mm. `{{COLOR_PROFILE}}` — the output profile the printer names (optional).
- `{{SLUG}}` — the short name every file starts with (default: from the title).
- Material in `{{MATERIAL_FOLDER}}`: `info.txt` — title, subtitle, edition, page count, binding, contact (required); `brand/` — logo, `brand.json`, fonts; `photos/` — real photos of the product, building, team or projects (optional; without them the cover is type-led).

## Deliverables

1. `brief.md` — the filled brief, the spread's width calculation, ASSUMPTION for each choice, MISSING for each gap.
2. `{{SLUG}}_covers.designcraft` and `_covers_print.pdf` (the spread with bleed, crop and fold marks).
3. `{{SLUG}}_front.png` and `_back.png` for web and email.
4. `review.md` — preflight and the checks below with their results.
5. `handoff.md` — the spine width and paper to confirm, finishes (varnish, foil) if wanted, the printer's proof.

## Work plan

1. Read the material. Write `brief.md`. For perfect binding without `{{SPINE_WIDTH}}`, write the estimate (below) as ASSUMPTION and put the printer's figure first in `handoff.md`. For saddle stitching, check that `{{PAGE_COUNT}}` is a multiple of 4.
2. Set up the spread in DesignCraft: back on the left, spine (if any), front on the right.
3. Design the front, then the back and the spine.
4. Review against **Checks**, fix, export, write `review.md` and `handoff.md`.

## Print spec

- Saddle-stitched: spread 420×297 mm (two A4 pages), no spine.
- Perfect-bound: spread 420 mm + `{{SPINE_WIDTH}}` wide, 297 mm tall. The printer's figure is the right one, since it depends on their paper and glue. Only as an estimate: inner pages ÷ 2 × the thickness of one sheet, because every sheet carries two pages.
- Bleed `{{BLEED}}`; safe margin 10 mm from the trim and from each fold.
- Images at 300 ppi at the size placed. Finishes such as varnish or foil as a separate layer only when the printer offers them.
- Print PDF from DesignCraft with bleed, crop and fold marks, fonts embedded, PDF/X-4 unless the printer asks for another standard. Do not promise a CMYK file: `handoff.md` names `{{COLOR_PROFILE}}` as the printer's conversion.

## Front cover

- One image, full page or the top two thirds, or a type-led cover; the title at 48–72 pt in `{{HEADLINE_FONT}}`, in the image's calm zone; the subtitle 16–20 pt; the edition 11–12 pt; the logo small, top left or bottom.
- One bold move, `{{BOLD_MOVE}}`.

## Back cover and spine

- `{{SUMMARY}}` at 10–11 pt; the contact block; the QR code at least 25×25 mm (read in the hand, about 0.25 m), with a four-module quiet zone; the logo; the rest calm space or the front image continued.
- Spine: title and logo, text rotated to read top to bottom (or as the market's convention is, ASSUMPTION), at least 2 mm from each spine fold.

## Craft rules

- The QR code is generated, never drawn by hand and never left as a placeholder: without `{{QR_FILE}}`, DesignCraft's `object.qrCode` (`type: "url"`, `content`: `{{URL}}` exactly, `rect`: its place and size) makes it as vector art in a dark swatch, and its reply's `content` is what the code holds.
- Buildings, projects, products and people only from real photos: a generated building or project is not the user's work.
- The cover is also the thumbnail of the PDF in an email: the title must survive at thumbnail size.
- Contact details only from `info.txt`.

## Checks

- The spread's width equals 420 mm plus the spine (perfect-bound) or 420 mm (saddle-stitched), plus bleed; the fold and spine marks where the calculation puts them.
- Nothing important within 10 mm of a fold or 2 mm of a spine fold.
- The thumbnail test: render the front cover 200 px tall; the title still reads.
- Contact details compared with `info.txt` character by character.
- `preflight.run` and `font.list` clean; in PdfCraft the page size of the spread includes the bleed, every font embedded.
- The QR code, when the back cover has one: a generated one holds `{{URL}}` character by character (the `content` that `object.qrCode` answered); it is at least 25×25 mm with its quiet zone.
