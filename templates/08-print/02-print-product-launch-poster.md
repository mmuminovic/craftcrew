---
name: Product launch poster (A2, A3, story)
category: Posters & print
description: Poster for a new product in a shop, at a fair or in a partner's window, with the real product composited into a hero scene. The first message writes the scene prompt for the user's own AI image tool and lays out the A2 and A3 print PDFs and a 1080×1920 screen version in DesignCraft around a marked placeholder; the real product photo is required.
skills: product-scenes, product-photo, ad-creative, graphic-design, typography, social-formats
plan_first: false
generator: true
---
Make a launch poster for `{{PRODUCT}}` by `{{BRAND}}`: an A2 poster and an A3 version laid out in DesignCraft, and a 1080×1920 version for stories and in-store screens. The key visual is a hero scene the user generates in their own AI image tool from your prompt, with the real product photo put back over the generated stand-in in PhotoCraft, so the product is never redrawn. Use product-scenes (hero mode) for the prompt and the composite, product-photo if the source photo needs work, ad-creative for the headline, graphic-design and typography for the layout, social-formats for the screen version.

## Inputs

- `{{PRODUCT}}` — the product as it is called on the pack (required); `{{BRAND}}` (required).
- `{{KEY_MESSAGE}}` — what is new, one idea (required; from the material or the user's words).
- `{{HEADLINE}}` — 3–6 words (optional; default: written from the key message).
- `{{LAUNCH_DATE}}`, `{{PRICE}}`, `{{WHERE_TO_BUY}}`, `{{URL}}` — only from `info.txt`; each missing one is left off the poster.
- `{{AUDIENCE}}`, `{{TONE}}` (optional; default: from the brand).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{LANGUAGE}}` — of the text (default: the language of the user's words).
- `{{PRINTER_SPEC}}` — the printer's spec; it wins over every default below (optional). `{{BLEED}}` — default 3 mm. `{{COLOR_PROFILE}}` — the output profile the printer names (optional).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — real photos of the product, three-quarter and front, at least 4000 px on the long side (required).
  - `brand/` — the logo, `brand.json`, the fonts.
  - `info.txt` — what is new, launch price, availability date, where to buy, web address, each as it must be printed.

## Deliverables

1. `brief.md` — the filled brief, ASSUMPTION for each choice, MISSING for each gap.
2. `prompts.md` — the hero scene prompt, written by the product-scenes rules, with the real photo as the reference image.
3. `{{SLUG}}_launch_A2.designcraft`, `{{SLUG}}_launch_A2_print.pdf` and `{{SLUG}}_launch_A3_print.pdf` (bleed and crop marks), laid out with a marked placeholder until the take is composited.
4. `{{SLUG}}_launch_story_1080x1920.png` and a trimmed A2 preview PNG.
5. `review.md` — preflight and the checks below with their results.
6. `handoff.md` — the prompt to run, how many takes, where to save them (`assets/takes/`), and that the next message composites the chosen take and re-exports the PDFs; the printer's proof.

## Work plan

1. Read the material. Write `brief.md`. If there is no real product photo, stop before building and list it: never a generated, stock or look-alike product.
2. Read the product from the photo (form, material, label, the angles you have) and write `prompts.md` for one hero frame whose camera angle matches a real photo.
3. Cut out the real product in PhotoCraft (product-photo when it needs cleaning); this cut-out is what the poster shows.
4. Lay out A2 in DesignCraft on the layout below, with the placeholder at the scene's exact crop; recompose A3 and the 1080×1920 version.
5. Review against **Checks**, fix, export proofs labelled as such, write `review.md` and `handoff.md`.
6. If takes are already in `assets/takes/` (a later message): judge them, composite the real product over the stand-in (product-scenes), place the master and export the finals.

## Print spec

- A2 420×594 mm portrait, bleed `{{BLEED}}`, safe margin 12 mm; A3 297×420 mm, recomposed.
- The product's sharpness comes from the real photo: at least 300 ppi at the size it is placed (its placed height in mm ÷ 25.4 × 300 px).
- A generated scene is rarely that large: upscale it to at least 150 ppi effective at full size (A2 with 3 mm bleed: 2516×3543 px), and look at the edges at 100 %.
- Print PDFs from DesignCraft with bleed and crop marks, fonts embedded, PDF/X-4 unless `{{PRINTER_SPEC}}` asks for another standard. Do not promise a CMYK file: `handoff.md` names `{{COLOR_PROFILE}}` as the printer's conversion and the brand colours to judge on the proof.

## Layout

- The product in the lower two thirds on the right third; larger than life when it is small.
- Top third: `{{HEADLINE}}` at 140–180 pt on A2, `{{HEADLINE_FONT}}` bold, left-aligned; one sentence below it at 36–44 pt.
- Bottom: "New" or the launch date at 24–30 pt in `{{ACCENT_COLOR}}`; `{{PRICE}}` at 60–80 pt when it is shown; the logo bottom right; `{{URL}}` at 20–24 pt.
- The scene's calm zone (the top third) is described in the prompt as part of the scene, so the headline sits on an even tone.

## Craft rules

- The product is the photo: shape, colour, label and printing come from the real cut-out, never from the generator. The prompt does not describe the product; the reference carries it.
- No text in the generated scene; every word is set in DesignCraft in the brand's fonts.
- No invented badges ("#1", "award-winning"), ratings or claims; facts only from `info.txt`.
- One idea: the headline, the scene and the product say the same new thing.
- The screen version is composed for 9:16 with the safe zones from social-formats, not cropped from A2.

## Checks

- The product on the poster next to the original photo at 100 %: label sharp, colour the same, nothing redrawn.
- `preflight.run` and `font.list` clean; in PdfCraft the page size includes the bleed and every font is embedded.
- Effective ppi of every placed image measured and written in `review.md`.
- The distance test: render the A2 poster about 680 px tall (at roughly one arcminute per pixel, what normal eyesight resolves from 3 m); the headline and the product read.
- Price, date and address compared with `info.txt` character by character.
- Text contrast at least 4.5:1 on the render.
