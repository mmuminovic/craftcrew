---
name: Menu board (printed A1 and digital screen)
category: Posters & print
description: Menu for a cafe, restaurant, bakery or food truck, on the wall above the counter or on a screen, where a customer finds a category in 5 seconds and chooses in 15. Built in DesignCraft from the menu CSV and real dish photos as an A1 landscape print PDF and horizontal and vertical screen PNGs.
skills: graphic-design, typography, brand-kit, product-photo
plan_first: false
---
Make a menu board for `{{BRAND}}`, a `{{VENUE_TYPE}}`: a printed A1 landscape board above the counter and digital versions for a horizontal and a vertical screen, all built in DesignCraft from `menu.csv`. A customer finds a category in 5 seconds and chooses in 15. Use graphic-design and typography for the layout, brand-kit for the brand and product-photo for the dish photos.

## Inputs

- `{{BRAND}}` (required); `{{VENUE_TYPE}}` — cafe, restaurant, bakery, food truck (required).
- `{{CURRENCY}}` — how prices are written in `{{MARKET}}`: symbol or code and its position (default: as written in `menu.csv`).
- `{{MARKET}}` — where the venue is (optional; it decides the price format and the allergen labelling the user must confirm).
- `{{URL}}`, `{{WIFI}}` — only from the material.
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; the body font with tabular figures.
- `{{LANGUAGE}}` — of the menu (default: the language of `menu.csv`).
- `{{FRAME_COVER}}` — how many mm a frame covers on each side (optional; default: none).
- `{{PRINTER_SPEC}}` — the printer's spec, including the board material (optional; it wins over every default below). `{{BLEED}}` — default 3 mm. `{{COLOR_PROFILE}}` — the output profile the printer names (optional).
- `{{SLUG}}` — the short name every file starts with (default: from the brand).
- Material in `{{MATERIAL_FOLDER}}`:
  - `menu.csv` — category, name, description (at most 8 words), price, allergen codes, and "new" or "recommended" only where it is true (required).
  - `dishes/` — real photos of the venue's own dishes and drinks, the 3–5 that matter most (optional; no photo is better than one of someone else's food).
  - `brand/` — the logo, `brand.json`, the fonts.

## Deliverables

1. `brief.md` — the filled brief, ASSUMPTION for each choice, MISSING for each gap.
2. The dish cut-outs, retouched in PhotoCraft, as PNG with transparency.
3. `{{SLUG}}_menu_A1.designcraft` and `_menu_A1_print.pdf` (bleed and crop marks).
4. `{{SLUG}}_menu_screen_1920x1080.png` and `_menu_screen_1080x1920.png`.
5. `review.md` — preflight and the checks below with their results, including the item count.
6. `handoff.md` — how to change a price next time (which style and frame hold the prices), the allergen labelling to confirm for the market, the printer's proof.

## Work plan

1. Read `menu.csv`. Write `brief.md`. If there is no `menu.csv` or prices are missing, stop before building and list what is needed.
2. Order the categories the way people order (drinks, then food), not by kitchen station.
3. Cut out and match the dish photos (product-photo): the same light, the same shadow.
4. Build the A1 board in DesignCraft with paragraph styles for name, description and price, then the two screen versions.
5. Review against **Checks**, fix, export, write `review.md` and `handoff.md`.

## Print spec

- A1 841×594 mm landscape, bleed `{{BLEED}}`, safe margin 15 mm plus `{{FRAME_COVER}}`.
- Images at 300 ppi at the size placed; a matte paper or board so it does not glare under the venue's lights (confirm in `handoff.md`).
- Print PDF from DesignCraft with bleed and crop marks, fonts embedded, PDF/X-4 unless `{{PRINTER_SPEC}}` asks for another standard. Do not promise a CMYK file: `handoff.md` names `{{COLOR_PROFILE}}` as the printer's conversion.
- Screens: 1920×1080 and 1080×1920 PNG, each composed for its shape.

## Layout (A1)

- Three columns by category; category titles 80–100 pt.
- Items: name 40–48 pt bold, description 24–28 pt, price 40–48 pt right-aligned in `{{CURRENCY}}` format, tabular figures; no dot leaders when they add noise.
- 3–5 real dish cut-outs next to the items they belong to.
- Allergens as codes (letters, or icons in one style) with a legend at 18–20 pt at the bottom.
- The logo, `{{URL}}` and `{{WIFI}}` at the bottom, small.

## Craft rules

- Real photos of this venue's dishes only; a background is a plain colour or a texture made in the apps, never someone else's food.
- No "best seller" or "recommended" unless `menu.csv` marks it.
- Prices exactly as `menu.csv` gives them; the price style is one paragraph style, so an update is one edit.
- Allergen information only from `menu.csv`; the legend lists every code used.

## Checks

- The item count on the board equals the row count of `menu.csv`; every name and price compared row by row.
- The distance test: render the A1 board about 970 px wide (at roughly one arcminute per pixel, what normal eyesight resolves from 3 m); the categories and the prices read.
- Every allergen code used appears in the legend.
- `preflight.run` and `font.list` clean; in PdfCraft the page size includes the bleed and every font is embedded.
- The screen PNGs at their exact pixel sizes.
