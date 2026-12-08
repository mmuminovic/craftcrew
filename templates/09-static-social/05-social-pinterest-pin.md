---
name: Pinterest pin (keyword-led, 2:3)
category: Static social ads
description: Two 1000×1500 inspiration pins for a product people plan around, with the search keyword in the title on the image and in the pin copy. It uses a real lifestyle photo; without one, it writes a scene prompt for your own AI image tool and delivers the pins' layout ready for the take.
skills: product-scenes, graphic-design, ad-creative, typography
plan_first: false
generator: true
---
Make two 1000×1500 Pinterest pins for `{{PRODUCT}}` by `{{BRAND}}`. Pinterest works as a search engine: the title on the image and the pin copy use what people really type (`{{KEYWORDS}}`), and the picture is inspiration for `{{IDEA}}`, not an ad. The scene comes from a real photo or from a prompt for the user's AI image tool; the text is set in FigCraft. Use the skills product-scenes, graphic-design, ad-creative and typography.

## Inputs

- `{{PRODUCT}}` — what is pinned (required).
- `{{BRAND}}` — the brand (required).
- `{{IDEA}}` — the plan or search the pin answers, in the searcher's words (required).
- `{{KEYWORDS}}` — 2–5 search phrases the user has from Pinterest's own search suggestions or their analytics (optional; default: phrases derived from the idea, marked ASSUMPTION).
- `{{URL}}` — the destination page (required; from the material only).
- `{{LANGUAGE}}` (default: the language of the user's words); `{{MARKET}}` (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{SLUG}}` — the short name every file starts with.
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — real photos of the product (front, three-quarter, top-down) (required).
  - `lifestyle/` — real photos of the product in a real space (optional; they replace the generated scene).
  - `page.txt` — what the destination page offers, so the title promises only that.
  - `brand/` — the logo, `brand.json`, the fonts.

## Deliverables

1. `brief.md` — the filled brief, the keywords and the two titles.
2. `{{SLUG}}_pinterest_1000x1500_01.png` and `{{SLUG}}_pinterest_1000x1500_02.png` (a different title on each); the FigCraft file.
3. `pin-copy.md` — the pin title and description for each, with character counts, and the destination.
4. Only when the scene must be generated: `prompts.md`, `handoff.md`, and layout proofs `{{SLUG}}_pinterest_layout_1000x1500_01.png` and `_02.png` with the real cut-out in place.
5. `review.md` — the checks with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for each choice, MISSING for each gap. No real product photo or no destination: stop and list what is needed.
2. Choose the keyword for each pin and write the two titles; check each against `page.txt`.
3. The picture. A real lifestyle photo: prepare it in PhotoCraft (crop to 2:3, exposure only). Otherwise make the cut-out (product-scenes, step 3) and write the scene prompt (below) into `prompts.md`, and `handoff.md`.
4. Set the text in FigCraft (layout below), one frame per pin.
5. Write `pin-copy.md`.
6. Review against **Checks**, fix, export the pins (or the layout proofs), write `review.md`.

## Layout

- 1000×1500, margins 64 px.
- The top quarter (y 0–375) is calm (a wall, sky, an even surface) or a solid brand-color band, for the title.
- Title with the keyword, 4–8 words, 90–130 px, `{{HEADLINE_FONT}}`.
- Optional subtitle 40–52 px, only when it says exactly what the page offers.
- Logo or the domain of `{{URL}}`, small (26–30 px), bottom center.

## Pin copy

- Pin title: at most 100 characters, the keyword at the start.
- Description: at most 500 characters, natural sentences with 2–3 keywords, no lists of hashtags.

## Scene prompt

Only without a real lifestyle photo. Write it in `prompts.md` with product-scenes (Lifestyle or Flat lay mode, the fixed blocks from craft.md); the real cut-out is Image 1.

- Vertical 2:3; the idea shown in a real, lived-in space, rich but tidy.
- The product the sharpest, brightest object, at an angle you have a real photo of.
- The top quarter calm and even, for the title.
- No text, logo or label drawn by the generator; no people's faces. 2–4 takes per pin, named `pin01_<n>.png` and `pin02_<n>.png`, into `assets/takes/` in the session's folder.

`handoff.md` says which prompt, with which image attached, how many takes, where they go, and that compositing the real product into the chosen take and the final export are the next job; and that publishing and choosing the board are the user's.

## Craft rules

- The title promises exactly what the destination page delivers.
- Inspiration first: the idea in a real space; the product belongs in it, it is not on a pedestal.
- The product in the finish is the real photo or cut-out, never the generator's stand-in.
- Keywords read as natural language, never stuffed.

## Checks

- At 236 px wide (an export at that width): the title reads and the product is recognizable.
- Each title and subtitle checked against `page.txt`.
- Character counts of the pin titles and descriptions within the limits.
- The missing-fonts check empty; both exports exactly 1000×1500.
