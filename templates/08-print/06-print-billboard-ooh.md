---
name: Billboard (OOH): a 3-second read
category: Posters & print
description: Roadside billboard a driver sees for 2–3 seconds from far away: one message, at most 7 words, at most three elements. Built at 1:10 scale in VectorCraft for a 504×238 cm board, with the real product cut out on a flat field in PhotoCraft; three layouts compared, print PDF and previews.
skills: ad-creative, graphic-design, typography, brand-kit, product-photo
plan_first: false
---
Make a billboard for `{{BRAND}}` with one message a driver reads in three seconds: at most 7 words in total, headline and brand included, no address, no sentences, no small print. Build it at 1:10 scale in VectorCraft, with the real product cut out and set on a flat field in PhotoCraft when it is shown. Use ad-creative for the message, graphic-design and typography for the layout, brand-kit for the brand and product-photo for the cut-out.

## Inputs

- `{{BRAND}}` — the brand (required).
- `{{KEY_MESSAGE}}` — the one message (required; one idea, no "and").
- `{{HEADLINE}}` — the words on the board (optional; default: written from the key message, at most 7 words with the brand).
- `{{REMEMBER}}` — what people should remember: the brand name, or one short name they can search for, not both (optional; default: the brand name).
- `{{SITE_NOTES}}` — the site: direction of travel, speed, a bend, what is behind the board (optional; it changes the layout and the background colour).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}` — from `brand/` or `brand.json`; the font open and heavy enough to read at distance.
- `{{LANGUAGE}}` — of the words (default: the language of the user's words).
- `{{PRINTER_SPEC}}` — the printer's or media owner's spec: scale, bleed, panel layout and seams (optional; it wins over every default below). `{{COLOR_PROFILE}}` — the output profile they name (optional).
- `{{SLUG}}` — the short name every file starts with (default: from the brand).
- Material in `{{MATERIAL_FOLDER}}`:
  - `brand/` — the logo as SVG (required), `brand.json`, the fonts.
  - `product/` — a real product photo, when the product is on the board.
  - `site/` — a photo of the site (optional).

## Deliverables

1. `brief.md` — the filled brief, ASSUMPTION for each choice, MISSING for each gap.
2. `{{SLUG}}_billboard_sketch_1.png` to `_3.png` — three layouts, 1000 px wide, and in `brief.md` why the chosen one wins.
3. `{{SLUG}}_billboard_504x238_1-10.vectorcraft` and `_print.pdf` (1:10, bleed per the spec).
4. `{{SLUG}}_billboard_preview_2520x1190.png` and `_distance_175px.png` (the distance test).
5. `review.md` — the checks below with their results.
6. `handoff.md` — the panel seams to confirm with the media owner, the printer's proof.

## Work plan

1. Write `brief.md`. If the product is to be shown and there is no real photo, stop before building and list it.
2. Write the headline (count the words) and sketch three layouts: image-led, headline-led, and one built on `{{SITE_NOTES}}`.
3. Choose by the distance test; cut out the product in PhotoCraft and set it on the flat field with a short contact shadow.
4. Build the board at 1:10 in VectorCraft on the layout below.
5. Review against **Checks**, fix, export, write `review.md` and `handoff.md`.

## Print spec

- 504×238 cm, built at 1:10 (artboard 504×238 mm); images at 300 ppi at that scale (30 ppi at full size). The media owner's scale, bleed and file format win: `{{PRINTER_SPEC}}`.
- A board is pasted from several sheets: when the seams are known, no letter crosses one.
- Safe margin 10 % on every side (the frame and the lights cover the edges).
- Print PDF with bleed per the spec, fonts embedded or outlined (keep an editable copy). Do not promise a CMYK file: `handoff.md` names `{{COLOR_PROFILE}}` as the printer's conversion.

## Layout

- One element dominates: the image or the headline, never both at the same weight.
- Headline: cap height at least 40 cm at full size (40 mm at 1:10), at most two lines, never over the product.
- Product: at least a third of the area, a clear silhouette on a contrasting flat field that reads at dusk too.
- Logo: at least 15 % of the board's height, bottom right, the last place the eye lands.
- At most three elements; strong contrast; no thin weights; no gradient behind text.

## Craft rules

- One thought. If it needs explaining, it is not a billboard.
- A name people can search for works better than a web address with slashes.
- The product is the real cut-out, never generated or redrawn.
- No claims, numbers or prices unless the material states them; none is usually best on a billboard.

## Checks

- Word count of everything on the board, brand included: 7 or fewer.
- The distance test: render the board about 175 px wide (at roughly one arcminute per pixel, what normal eyesight resolves from 100 m); write down what reads. If it is not the message and the brand, remove an element.
- A greyscale render: the message still stands out.
- Headline cap height measured at 1:10 (at least 40 mm).
- Nothing important outside the 10 % margin or across a known seam.
