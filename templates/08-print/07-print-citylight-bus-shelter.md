---
name: Citylight / bus shelter poster
category: Posters & print
description: Backlit poster at a bus stop or in a pedestrian zone, read by passers-by in 2–3 seconds and by people waiting for 20 seconds or more, day and night. The first message lays out the 1185×1750 mm print PDF in DesignCraft with two reading levels and writes the key art prompt for the user's own AI image tool, with the real product composited back in PhotoCraft.
skills: graphic-design, typography, brand-kit, product-scenes
plan_first: false
generator: true
---
Make a citylight poster for `{{BRAND}}` that works at a bus stop for two people: the one walking past, who gets a big headline in 2–3 seconds, and the one waiting, who reads the detail for 20 seconds or more. Lay it out in DesignCraft at the media owner's size. The image is a real photo from the material, or a scene the user generates in their own AI image tool from your prompt, with the real product put back over the generated stand-in in PhotoCraft (product-scenes). Use graphic-design and typography for the layout and brand-kit for the brand.

## Inputs

- `{{BRAND}}` (required); `{{PRODUCT}}` — when a product is shown.
- `{{HEADLINE}}` — at most 6 words, for passers-by (optional; default: written from `{{KEY_MESSAGE}}`).
- `{{KEY_MESSAGE}}` — the one idea (required).
- `{{WAITING_LINE}}` — one sentence of at most 15 words for people waiting (optional; default: written from the material, no facts the material does not state).
- `{{CTA}}`, `{{URL}}` — the action and the address (`{{URL}}` only from the material).
- `{{QR_FILE}}` — the user's own QR code for `{{URL}}` as SVG or PDF (optional; without it the code is generated in DesignCraft).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{LANGUAGE}}` — of the text (default: the language of the user's words).
- `{{PRINTER_SPEC}}` — the media owner's spec: print size, visible area, material (backlit film or paper), the case's height from the ground (optional; it wins over every default below). `{{BLEED}}` — default 3 mm. `{{COLOR_PROFILE}}` — the output profile they name (optional).
- `{{SLUG}}` — the short name every file starts with (default: from the brand).
- Material in `{{MATERIAL_FOLDER}}`: `brand/` (logo, `brand.json`, fonts); `product/` — a real product photo when the product is shown (required then); `photos/` — real photos that could carry the poster (optional).

## Deliverables

1. `brief.md` — the filled brief, ASSUMPTION for each choice, MISSING for each gap.
2. `prompts.md` — the key art prompt (below), only when no real photo carries the poster.
3. `{{SLUG}}_citylight_1185x1750.designcraft` and `_print.pdf` (bleed per the spec), with a marked placeholder until the take is composited.
4. `{{SLUG}}_citylight_day.png` and `_night.png` previews.
5. `review.md` — preflight and the checks below with their results.
6. `handoff.md` — the prompt to run, how many takes, where to save them (`assets/takes/`), what the next message does with them; the phone scan of the QR code from the proof; the printer's proof on the backlit material.

## Work plan

1. Read the material. Write `brief.md`. If the product is shown and there is no real photo of it, stop before building and list it.
2. Choose the image: a real photo, or write `prompts.md` for one evening scene that still reads in a lit case.
3. Lay out the poster in DesignCraft on the hierarchy below; the placeholder has the scene's exact crop.
4. Render the day and night previews; review against **Checks**, fix, export, write `review.md` and `handoff.md`.
5. If takes are already in `assets/takes/` (a later message): judge them, composite the real product (product-scenes), place the master and re-export.

## Print spec

- Print 1185×1750 mm unless `{{PRINTER_SPEC}}` says otherwise. The visible area is smaller than the print: use the media owner's figure; without it, keep everything important 60 mm inside the trim and mark it ASSUMPTION.
- Images at least 150 ppi effective at full size (1185×1750 mm is 6998×10335 px), or build at 1:2 with images at 300 ppi.
- Backlit: colours look brighter at night; avoid large pure-white areas (they glare); deep darks as the printer's rich black, asked for in `handoff.md`. The night preview is the render brightened on a near-black surround, to see which areas would glare; it is a judgement aid, not a colour proof.
- Print PDF from DesignCraft with bleed per the spec, fonts embedded. Do not promise a CMYK file: `handoff.md` names `{{COLOR_PROFILE}}` as the printer's conversion.

## Hierarchy

1. Image or product: about 55 % of the area, upper part.
2. `{{HEADLINE}}`: cap height 70–100 mm, at most two lines.
3. `{{WAITING_LINE}}`: letter height 28–36 mm.
4. `{{CTA}}` with `{{URL}}` or the QR code: the QR in the band 120–160 cm above the ground, where a hand holds a phone (from the case's height in the spec; without it, the middle third of the poster, marked ASSUMPTION); its side at least the scanning distance ÷ 10 (from 0.7 m: 70 mm), with a four-module quiet zone, dark on light. Logo bottom right.

## Key art prompt

Only when no real photo carries the poster. In `prompts.md`, by the product-scenes rules (the real photo is the reference; the prompt does not describe the product): a vertical frame at the poster's ratio; a scene at blue hour or evening, whose warm practical light makes the product the brightest object; the lower 40 % dark and even for the text, described as part of the scene; light, camera and palette in physical terms from the brand colours; "Avoid: any text, letters, readable signs or posters, logos; melted or doubled shapes; flat flash".

## Craft rules

- The QR code is generated, never drawn by hand and never left as a placeholder: without `{{QR_FILE}}`, DesignCraft's `object.qrCode` (`type: "url"`, `content`: `{{URL}}` exactly, `rect`: its place and size) makes it as vector art in a dark swatch, and its reply's `content` is what the code holds.
- Two reading levels, never more: the headline for passing, one sentence for waiting.
- The product is the real photo, never redrawn; no text in the generated scene.
- An evening scene suits a lit case: a warm point of light on the product glows out of the poster.
- Facts and claims only from the material.

## Checks

- The distance tests: render the poster about 600 px tall (at roughly one arcminute per pixel, what normal eyesight resolves from 10 m, across the street): the headline reads; then about 4000 px tall (1.5 m, waiting): the waiting line reads.
- Nothing important outside the visible area or the assumed margin.
- The QR code: a generated one holds `{{URL}}` character by character (the `content` that `object.qrCode` answered); for `{{QR_FILE}}`, the link decoded from a render equals `{{URL}}`, otherwise `review.md` says "not decoded". The scan from the proof goes into `handoff.md`.
- The product in the image compared with the original photo at 100 %.
- `preflight.run` and `font.list` clean; in PdfCraft the page size includes the bleed and every font is embedded.
