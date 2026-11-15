---
name: Shelf wobbler and shelf talker
category: Posters & print
description: Make a product stand out on a store shelf (new, on offer, recommended) for a shopper deciding in 2 seconds from 1 m: a die-cut 100 mm wobbler with its cut path in VectorCraft and a 297×60 mm shelf talker in DesignCraft with the real product cut-out, print PDFs and a mockup on the user's shelf photo.
skills: graphic-design, typography, brand-kit, product-photo
plan_first: false
---
Make a wobbler and a shelf talker for `{{PRODUCT}}` by `{{BRAND}}` for the shelves of `{{RETAILER}}`. The shopper stands 1 m from the shelf and decides in two seconds, so each piece carries one message. Draw the wobbler and its cut path in VectorCraft, set the shelf talker in DesignCraft, and cut out the real product in PhotoCraft. Use graphic-design and typography for the layout, brand-kit for the brand and product-photo for the cut-out.

## Inputs

- `{{PRODUCT}}`, `{{BRAND}}` (required); `{{RETAILER}}` — the store or chain (optional).
- `{{KEY_MESSAGE}}` — one message: "new", the offer price, or one benefit of at most 4 words (required).
- `{{PRICE}}` and `{{CURRENCY}}` — the price and how it is written in `{{MARKET}}` (only from `info.txt`).
- `{{OLD_PRICE}}` — a former price only when `info.txt` gives it with the period it was charged; the rules for showing one differ by market and the user confirms them.
- `{{DEADLINE}}` — when the offer ends (from `info.txt`).
- `{{MARKET}}` — where it is sold (optional; it decides the price format).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; a heavy weight with tabular figures.
- `{{LANGUAGE}}` — of the text (default: the language of the user's words).
- `{{RETAILER_SPEC}}` — the retailer's rules: rail height, sizes, material (optional; it wins over the defaults below). `{{PRINTER_SPEC}}` — the printer's spec, including the cut-path naming (optional). `{{COLOR_PROFILE}}` — the output profile they name (optional).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — a real photo or a cut-out PNG with transparency (required).
  - `brand/` — the logo as SVG, `brand.json`, the fonts.
  - `info.txt` — the message, prices, the former price and its period, the deadline (required).
  - `shelf/` — a photo of the real shelf, straight on (optional; used for the mockup).

## Deliverables

1. `brief.md` — the filled brief, ASSUMPTION for each choice, MISSING for each gap.
2. `{{SLUG}}_wobbler.vectorcraft` and `_wobbler_print.pdf` (with the cut path on its own layer).
3. `{{SLUG}}_shelftalker_297x60.designcraft` and `_shelftalker_print.pdf`.
4. `{{SLUG}}_shelf_mockup.png` — both pieces on the shelf photo, or on a plain shelf drawn in the apps when there is none.
5. `review.md` — the checks below with their results; `handoff.md` — the former-price rules to confirm, the material and rail size to confirm, a printed sample to place on the shelf.

## Work plan

1. Read the material. Write `brief.md`. If there is no real product photo or no price for a price message, stop before building and list what is needed.
2. Cut out the product in PhotoCraft (product-photo) at 300 ppi at the size it is placed.
3. Draw the wobbler and its cut path in VectorCraft; set the shelf talker in DesignCraft.
4. Place both on the shelf photo in PhotoCraft at true scale (from the rail height or a known product size).
5. Review against **Checks**, fix, export, write `review.md` and `handoff.md`.

## Wobbler

- A 100 mm diameter disc with a 40×20 mm tab that fixes it to the rail; the shape and the cut path drawn in VectorCraft, the cut path on its own layer, named as the printer asks (often a spot colour called `CutContour`).
- Bleed 2 mm around the disc, safe margin 5 mm.
- One message at 36–48 pt in the black weight; a small product cut-out or the logo; the back the same or colour only.

## Shelf talker

- 297×60 mm (or the rail size in `{{RETAILER_SPEC}}`), bleed 3 mm, safe margin 4 mm.
- Left: the real product cut-out; centre: the message at 28–36 pt; right: `{{PRICE}}` at 40–52 pt in `{{CURRENCY}}` format, tabular figures; `{{OLD_PRICE}}` struck through at 18–22 pt only when it is given.
- Print PDFs with bleed, fonts embedded or outlined. Do not promise a CMYK file: `handoff.md` names `{{COLOR_PROFILE}}` as the printer's conversion.

## Craft rules

- One message per piece; the price, when shown, is the largest figure.
- The product is the real cut-out; never a generated or redrawn pack.
- The colour must stand out against the neighbouring packs: judge it on the shelf photo when there is one.
- Prices, former price and deadline only from `info.txt`.

## Checks

- The 1 m test: render the wobbler about 345 px across and the shelf talker about 1020 px wide (at roughly one arcminute per pixel, what normal eyesight resolves from 1 m); the message and the price read at a glance.
- The cut path is one closed curve with no stray nodes, on its own layer, on the edge of the disc and tab with the 2 mm bleed outside it.
- Every price and the deadline compared with `info.txt`; the former price shown only with its stated period.
- Sizes measured in the PDFs: 100 mm disc plus tab, 297×60 mm plus bleed.
