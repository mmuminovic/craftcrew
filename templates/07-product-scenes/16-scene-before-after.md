---
name: Before and after — two situations, one change
category: Product scenes
description: A before/after that shows one visible change the product makes (mess to order, empty to styled, worn to restored), built only from the user's own before and after photos of the same place: aligned, evened out and labelled in PhotoCraft and FigCraft, for the feed, a story and a two-slide carousel. Nothing is generated; it finishes in one message.
skills: product-photo, graphic-design, typography, social-formats
plan_first: false
---
Make a before/after for `{{PRODUCT}}` by `{{BRAND}}` that shows one change: `{{CHANGE}}`. Both halves are the user's real photos of the same place under the same conditions; you align them, even out what the camera did differently, and set the labels, in PhotoCraft, LightCraft and FigCraft. A before/after is proof, so nothing in it is generated and the result is never retouched. Use product-photo for developing and matching the photos, graphic-design and typography for the layout and labels, and social-formats for sizes and safe zones.

## Inputs

- `{{PRODUCT}}` — the product as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{CHANGE}}` — the one change, from what to what (required).
- `{{BEFORE_LABEL}}`, `{{AFTER_LABEL}}` — 2–4 words each, in the buyer's words (optional; default: written from the change).
- `{{CTA}}` — the call to action (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; never guessed when the brand has them. The divider is in `{{ACCENT_COLOR}}` by default.
- `{{LANGUAGE}}` — of the labels (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `before_after/` — a real before photo and a real after photo of the same place, taken from the same spot, ideally on a tripod (required).
  - `claim.txt` — the claim the change stands for, its source, and whether the brand may make it (required when the change is a result on skin, hair, health, body, cleaning power or savings).
  - `brand/` — the logo, `brand.json`, the fonts.

## Deliverables

1. `brief.md` — the filled brief.
2. `{{SLUG}}_beforeafter_master.psd` — both photos as aligned layers, the matching adjustments and the labels, layers kept.
3. `{{SLUG}}_beforeafter_instagram-feed_1080x1350_01.png` (the halves side by side or stacked), `{{SLUG}}_beforeafter_instagram-story_1080x1920_01.png` (stacked), `{{SLUG}}_beforeafter_carousel_1080x1350_01.png` (before) and `_02.png` (after).
4. `review.md` — the checks below with their results, and a note on what was adjusted on each photo.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice you made, MISSING for every gap. If either real photo is missing, or a result claim has no source in `claim.txt`, stop here and list what is needed: a before or an after is never generated, staged from another place or borrowed.
2. Develop both photos with product-photo in LightCraft with the same settings; correct only what the camera did differently (exposure, white balance), never the change itself.
3. In PhotoCraft, bring both photos into one document as layers; align the after to the before at half opacity or in Difference (move, scale, rotate, a small perspective correction on the whole layer); crop both to the area they share.
4. Lay out the sizes (**Layout**), set the labels and `{{CTA}}` in FigCraft, export.
5. Review against **Checks**, fix, write `review.md`.

## Layout

- Feed 1080 × 1350: two halves of 540 × 1350 side by side, or two of 1080 × 675 stacked; an 8 px divider centered on the seam, over the halves.
- Story 1080 × 1920: two halves of 1080 × 960 stacked; each label 250 px below the top edge of its half (y 250 and y 1210), so both sit in the safe band x 180–900, y 250–1420.
- Carousel: before on slide 01 with a question, after on slide 02 with the product.
- `{{BEFORE_LABEL}}` and `{{AFTER_LABEL}}` in `{{LANGUAGE}}`, in the same position on both halves, 56–64 px on 1080 wide, in `{{HEADLINE_FONT}}`; the product's name and `{{CTA}}` in `{{BODY_FONT}}`.

## Craft rules

- Everything identical except the one change: camera, angle, light, space, objects.
- The before is not made worse: a cooler or duller grade only when that is how it was.
- No number, percentage or time on the image that the user has not measured and sourced.
- Health, cosmetic, cleaning and savings results only as `claim.txt` states them, with its source; no promise of results.

## Checks

- Both halves at 50 % opacity over each other: everything except the change lines up (edges of furniture, the horizon, the light's direction). If anything else differs, the pair is not usable and `review.md` says why.
- The before and after files' adjustments listed; none touches the area of the change.
- Every claim on the image found in `claim.txt` with its source.
- Every final at its exact pixel size; the labels read at 360 px wide; the fonts check comes back empty.
