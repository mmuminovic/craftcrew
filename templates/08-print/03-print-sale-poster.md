---
name: Sale / discount poster (A1, A3, A4)
category: Posters & print
description: In-store sale or clearance poster that must read from across the shop, with the real discount number as the hero. Built in DesignCraft as A1, A3 and A4 print PDFs plus an Instagram post; typographic, no generated image.
skills: graphic-design, typography, ad-creative, social-formats
plan_first: false
---
Make a sale poster for `{{BRAND}}`: `{{OFFER}}` on `{{SALE_ITEMS}}` from `{{START_DATE}}` to `{{DEADLINE}}`, exactly as `offer.txt` states it. The number is the image: an A1 poster, A3 and A4 versions for shelves and the till, all built in DesignCraft, and a 1080×1350 post in FigCraft. Use typography and graphic-design for the layout, ad-creative for the wording and social-formats for the post.

## Inputs

- `{{BRAND}}` — the shop or brand (required).
- `{{OFFER}}` — the exact discount as `offer.txt` words it, including "up to" when it says so (required; never rounded up).
- `{{SALE_ITEMS}}` — what it applies to, in 2–4 words (required); `{{EXCLUSIONS}}` — the terms and exclusions (from `offer.txt`).
- `{{START_DATE}}`, `{{DEADLINE}}` — the sale period (required; from `offer.txt`).
- `{{OCCASION}}` — the season or event the sale belongs to, if any (optional; its name only as the user writes it).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; the headline font needs a strong black or bold weight with tabular figures.
- `{{LANGUAGE}}` — of the text (default: the language of the user's words).
- `{{PRINTER_SPEC}}` — the printer's spec; it wins over every default below (optional). `{{BLEED}}` — default 3 mm. `{{COLOR_PROFILE}}` — the output profile the printer names (optional).
- `{{SLUG}}` — the short name every file starts with (default: from the brand and the sale).
- Material in `{{MATERIAL_FOLDER}}`:
  - `offer.txt` — the exact discount, what it covers, exclusions, dates, and "while stocks last" when that applies (required).
  - `brand/` — the logo, `brand.json`, the fonts.
  - `photos/` — real photos of the products on sale (optional).

## Deliverables

1. `brief.md` — the filled brief, ASSUMPTION for each choice, MISSING for each gap.
2. `{{SLUG}}_sale_A1.designcraft` with `_A1_print.pdf`, `_A3_print.pdf`, `_A4_print.pdf` (bleed and crop marks).
3. `{{SLUG}}_sale_instagram_1080x1350.png` and a trimmed A1 preview PNG.
4. `review.md` — preflight and the checks below with their results.
5. `handoff.md` — the printer's proof, and the date the poster must come down.

## Work plan

1. Read `offer.txt`. Write `brief.md`. If `offer.txt` is missing or has no exact discount or dates, stop before building and list what is needed.
2. Set the number first: the A1 hierarchy below in DesignCraft, in the brand's display font.
3. Build A3 and A4 in the same hierarchy (the figures keep about 40 % of the height), and the post in FigCraft.
4. Review against **Checks**, fix, export, write `review.md` and `handoff.md`.

## Print spec

- A1 594×841 mm portrait, bleed `{{BLEED}}`, safe margin 15 mm; A3 297×420 and A4 210×297 mm, safe margin 10 mm.
- Print PDFs from DesignCraft with bleed and crop marks, fonts embedded, PDF/X-4 unless `{{PRINTER_SPEC}}` asks for another standard.
- The background is one flat brand colour. Do not promise a CMYK file: `handoff.md` names `{{COLOR_PROFILE}}` as the printer's conversion and asks for a proof of that colour, since saturated colours change most in print.

## Hierarchy (A1)

1. `{{OFFER}}`: the figures about 330 mm tall (40 % of the poster height; measure the figure height, since the point size depends on the font), black weight, tabular figures; the % sign about 60 % of the figures' height, top-aligned.
2. `{{SALE_ITEMS}}`: 120–160 pt.
3. The period, `{{START_DATE}}` – `{{DEADLINE}}`: 80–100 pt.
4. `{{EXCLUSIONS}}`: 28–32 pt at the bottom, readable, never hidden.
5. The logo bottom right.

## Craft rules

- The offer is exact: "up to X %" stays "up to X %"; the dates and the terms are those of `offer.txt`.
- One strong colour owns the background; text on it at a contrast of at least 4.5:1.
- No starbursts, no "!!!", at most two type families.
- The A3 and A4 versions are the same system, so the sale is recognised by its colour and number.
- Product photos only real ones; none at all is better than a generic product.

## Checks

- The distance test: render the A1 poster about 190 px tall (at roughly one arcminute per pixel, what normal eyesight resolves from 15 m); the number and what it applies to read.
- A greyscale render: the number still stands out.
- Every figure, date and term compared with `offer.txt` character by character.
- `preflight.run` and `font.list` clean; in PdfCraft every page size includes the bleed and every font is embedded.
- Contrast measured on the render for every text.
