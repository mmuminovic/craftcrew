---
name: Shop window vinyl (cut and printed film)
category: Posters & print
description: Window decoration for a season, a new collection, an opening or a sale, applied to the glass: a cut-vinyl message in VectorCraft that reads from the sidewalk, an optional printed band in the lower third from real photos, and a mockup on a photo of the actual window in PhotoCraft, with the files the sign maker needs.
skills: graphic-design, typography, brand-kit, product-photo
plan_first: false
---
Make a window decoration for `{{BRAND}}` for `{{OCCASION}}` on a `{{GLASS_WIDTH}}`×`{{GLASS_HEIGHT}}` mm pane. It works from two viewpoints, the sidewalk at 3–5 m (the message) and up close (the detail), and the inside of the shop stays visible through the upper glass. Draw the cut vinyl in VectorCraft, the optional printed band in DesignCraft or PhotoCraft from real photos, and the mockup on the photo of the window in PhotoCraft. Use graphic-design and typography for the layout, brand-kit for the brand and product-photo for the product cut-outs.

## Inputs

- `{{BRAND}}` (required); `{{OCCASION}}` — the season, launch, opening or sale the window is for (required; named as the user names it).
- `{{GLASS_WIDTH}}`, `{{GLASS_HEIGHT}}` — the visible glass in mm, measured (required).
- `{{KEY_MESSAGE}}` — the message, at most 5 words (required).
- `{{OFFER}}` and `{{DEADLINE}}` — only when the material states a real offer and its end.
- `{{OPENING_HOURS}}` — for the door, from the material (optional).
- `{{MOUNTING}}` — applied from outside or inside (required; inside usually means mirrored files).
- `{{VINYL_COLOR}}` — the cut vinyl's colour (default: from the brand; one colour).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}` — from `brand/` or `brand.json`.
- `{{LANGUAGE}}` — of the text (default: the language of the user's words).
- `{{PRINTER_SPEC}}` — the sign maker's spec: film, strip width, cut-path naming, bleed (optional; it wins over every default below). `{{COLOR_PROFILE}}` — the output profile they name for the printed part (optional).
- `{{SLUG}}` — the short name every file starts with (default: from the brand and the occasion).
- Material in `{{MATERIAL_FOLDER}}`:
  - `window/` — a photo of the window from outside, straight on, in daylight, with a known dimension in shot (required for the mockup).
  - `brand/` — the logo as SVG (required for cut vinyl), `brand.json`, the fonts.
  - `product/` — real product photos, when the printed band shows products (optional).
  - `occasion/` — the occasion's own imagery or motifs from the user, when it needs any (optional).

## Deliverables

1. `brief.md` — the filled brief, ASSUMPTION for each choice, MISSING for each gap.
2. `{{SLUG}}_window_cut.vectorcraft` and `_window_cut.pdf` — vectors and the cut path only.
3. `{{SLUG}}_window_print.pdf` — the printed band, when there is one (bleed per the spec).
4. `{{SLUG}}_window_mockup.png` — the design on the window photo.
5. `mounting.md` — what is mirrored, which side is up, measurements from the floor and the frame, strip order.
6. `review.md` — the checks below with their results; `handoff.md` — what the sign maker must confirm (mirroring, strip width, cut-path naming) and the opening hours sticker for the door if it is a separate piece.

## Work plan

1. Read the material. Write `brief.md`. If the glass size, the window photo or the vector logo is missing, stop before building and list what is needed.
2. Draw the cut-vinyl layer in VectorCraft at full size, the design area the glass minus 10 mm on every side.
3. Build the printed band, if any, from real photos (product-photo for the cut-outs).
4. Place the design on the window photo in PhotoCraft in perspective, scaled from the known dimension.
5. Review against **Checks**, fix, export, mirror when `{{MOUNTING}}` and the spec say so, write `mounting.md`, `review.md` and `handoff.md`.

## Two layers

1. Cut vinyl (VectorCraft): the message and the logo as vector outlines in `{{VINYL_COLOR}}`, no detail thinner than 5 mm (it cannot be cut or weeded), letters at least 80 mm tall. The cut path on its own layer, named as the spec asks (often a spot colour called `CutContour`); if the document cannot hold a spot colour, `handoff.md` says so.
2. Printed band (optional): products or a scene from real photos in the lower third of the glass, up to about 1000 mm from the floor, so the upper glass stays clear; 150 ppi at full size.

## Print spec

- The design area is the measured glass minus 10 mm on every side.
- Glass wider than about 1500 mm is applied in strips: the strip width from the spec; nothing important across a seam.
- Print PDF for the printed band with bleed per the spec, fonts outlined or embedded (keep an editable copy). Do not promise a CMYK file: `handoff.md` names `{{COLOR_PROFILE}}` as the printer's conversion.

## Craft rules

- The upper glass stays transparent: a shop you can see into invites people in.
- Motifs of the occasion come from the user's material or the brand's own style; no sacred or traditional symbol you drew yourself, and no other company's characters.
- One vinyl colour for the cut layer; the printed band carries the colour.
- Offer and deadline only when the material states them; opening hours on the door as their own small piece.

## Checks

- The sidewalk test: render the mockup so the glass is `{{GLASS_WIDTH}}` ÷ 1.45 px wide (at roughly one arcminute per pixel, what normal eyesight resolves from 5 m); the message reads and the shop is visible through the upper glass.
- The thinnest cut detail measured: at least 5 mm; every cut path a closed curve.
- When mounted inside and the spec asks for it: the export is mirrored, and the mockup (seen from outside) reads correctly.
- Every word, offer and hour compared with the material.
