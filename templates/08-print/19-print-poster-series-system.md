---
name: Poster series (three posters, one system)
category: Posters & print
description: A campaign across several sites or in sequence (three messages, products, or dates of a programme) where the posters must read as a family: one master grid, font and image treatment in DesignCraft, each poster standing on its own. Planned in three phases (concepts, system, series); images are real photos or scenes the user generates in their own AI image tool from the prompts written in phase 2.
skills: ad-creative, graphic-design, typography, brand-kit, social-formats, product-scenes
plan_first: true
generator: true
---
Make a series of three posters for the campaign `{{CAMPAIGN}}` by `{{BRAND}}`: one system (grid, fonts, logo position, image treatment, one bold move) on a DesignCraft master page, and three posters that each have their own message and image. Together they tell one story; each also works alone. Images are real photos from the material or scenes the user generates in their own AI image tool from your prompts, with a real product put back over the stand-in (product-scenes). Use ad-creative for the angles and headlines, graphic-design and typography for the system, brand-kit for the brand and social-formats for the post versions.

## Inputs

- `{{CAMPAIGN}}`, `{{BRAND}}` (required).
- `{{KEY_MESSAGE}}` — the campaign's one idea (required); `{{AUDIENCE}}` — who it is for (required).
- `{{MESSAGES}}` — the three messages, when the user has them (optional; default: three angles proposed in phase 1).
- `{{SEQUENCE}}` — whether the posters are read in order (optional; default: no, so no "1/3").
- `{{TREATMENT}}` — the one image treatment for the series, such as a duotone in two brand colours (optional; default: chosen in phase 2).
- `{{URL}}` — only from the material.
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; three background colours from the palette, one per poster.
- `{{LANGUAGE}}` — of the text (default: the language of the user's words).
- `{{PRINTER_SPEC}}` — the printer's spec (optional; it wins over every default below). `{{BLEED}}` — default 5 mm. `{{COLOR_PROFILE}}` — the output profile the printer names (optional).
- `{{SLUG}}` — the short name every file starts with (default: from the campaign).
- Material in `{{MATERIAL_FOLDER}}`: `brand/` — logo, `brand.json`, fonts; `photos/` — real photos of products, places or people with consent (optional); `product/` — a real product photo when products appear (required then); `brief.txt` — the campaign's goal, audience and messages (optional).

## Deliverables

1. `brief.md` and `concepts.md` — the filled brief and three angles (for example pain, outcome, identity) with a headline and an image idea per poster.
2. `prompts.md` — when images are generated: one prompt per poster with the same frame, camera height, light and calm area, only the subject changing.
3. `{{SLUG}}_series.designcraft` — the master page and three poster pages.
4. `{{SLUG}}_P1_print.pdf`, `_P2_print.pdf`, `_P3_print.pdf` (bleed and crop marks) and `{{SLUG}}_P1_1080x1350.png` to `_P3_1080x1350.png`.
5. `{{SLUG}}_contact-sheet.png` — the three side by side.
6. `review.md` — preflight and the checks below with their results; `handoff.md` — the prompts to run, how many takes, where to save them (`assets/takes/`), what the next message does with them, the printer's proof.

## Phases

1. **Concepts** — delivers `brief.md` and `concepts.md` with three angles, headlines and image ideas; review: the three messages and whether they tell one story.
2. **System** — delivers the master page and poster 1 built on it (with a real photo or a marked placeholder), and `prompts.md` for all three images; review: grid, type, treatment and the bold move.
3. **Series** — delivers posters 2 and 3 on the master, the print PDFs, the post versions, the contact sheet, `review.md` and `handoff.md`, with takes from `assets/takes/` placed if they exist and marked placeholders otherwise; review: the family on the contact sheet and every fact.

## System

- Grid: 6 columns, 25 mm margins; the headline always in the top third, left-aligned.
- Headline 160–220 pt, the same font and weight on every poster; subheadline 40–48 pt.
- The image always in the bottom 55 %, the same crop and the same `{{TREATMENT}}`.
- One background colour per poster from the palette: the only thing that changes apart from the message and the image.
- The logo and `{{URL}}` always in the same place, bottom right; "1/3" only when `{{SEQUENCE}}` says the posters are read in order.

## Print spec

- 500×700 mm, bleed `{{BLEED}}`, safe margin 25 mm; images at least 150 ppi effective at full size (with 5 mm bleed: 3012×4193 px), upscaled before they are placed when needed.
- Print PDFs from DesignCraft with bleed and crop marks, fonts embedded, PDF/X-4 unless the printer asks for another standard. Do not promise a CMYK file: `handoff.md` names `{{COLOR_PROFILE}}` as the printer's conversion.

## Image prompts

One prompt per poster in `prompts.md`, with a shared block pasted unchanged into all three: frame (vertical 4:5 for the post crop, or the poster's ratio), camera height and lens look, light direction and colour temperature, the calm upper 45 % for the headline, the palette suited to `{{TREATMENT}}`, and "Avoid: any text, letters, numbers, logos or labels; people unless real people with consent are the material; clutter". Only the subject line changes: one object or scene that stands for that poster's message. With a product, follow product-scenes: the real photo is the reference, the prompt does not describe the product.

## Craft rules

- The system makes the series, not a repeated image: keep the grid, the type and the treatment; change only the message, the image and the background colour.
- Each poster has one message and stands alone.
- Generated people are fictional and never shown as customers; products are always the real photo.
- Facts and claims only from the material.

## Checks

- The contact sheet: headlines at the same height, the logo in the same position on every page (measured, 0 mm difference), the same treatment.
- The distance test per poster: render it about 480 px tall (at roughly one arcminute per pixel, what normal eyesight resolves from 5 m); its message reads without the other two. If one needs the others to be understood, rework it.
- `preflight.run` and `font.list` clean; in PdfCraft each page size includes the bleed and every font is embedded; effective ppi of every image in `review.md`.
