---
name: Before / after ad
category: Static social ads
description: A before/after ad for a warm audience in 4:5 and 9:16 with the copy. A result of the product (skin, cleaning, weight, use) needs real photos with consent; a situation (order, tidiness, an app screen) may use two generated scenes, for which it writes prompts for your own AI image tool and delivers the layout ready for the takes.
skills: ad-creative, product-scenes, graphic-design, typography
plan_first: false
generator: true
---
Make a before/after ad for `{{PRODUCT}}` by `{{BRAND}}` showing `{{CHANGE}}`, at 1080×1350 and 1080×1920 in FigCraft. First decide which kind of change it is. A **result** of the product (on a body, a surface, a measurement): both photos are real, of the same person or place under the same conditions, with no retouching of the result and with the person's permission. A **situation** the product organizes (a messy and a tidy space, an old and a new screen): the halves may be generated scenes with the real product composited in. Use the skills ad-creative, product-scenes, graphic-design and typography.

## Inputs

- `{{PRODUCT}}` — what is advertised (required).
- `{{BRAND}}` — the brand (required).
- `{{CHANGE}}` — what changes between before and after (required).
- `{{CTA}}` (optional; default: from the goal); `{{URL}}` (from the material only).
- `{{LANGUAGE}}` (default: the language of the user's words); `{{MARKET}}` (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{SLUG}}` — the short name every file starts with.
- Material in `{{MATERIAL_FOLDER}}`:
  - `before_after/` — the real before and after photos, each with its date, and the permission of the person shown (required for a result).
  - `screenshots/` — for an app: the real old and new screens.
  - `proof/` — how long and how it was used, any study or measurement, with its source.
  - `product/` — the real product photo and cut-out; `brand/` — the logo, `brand.json`, the fonts.

## Deliverables

1. `brief.md` — the kind of change (result or situation), the labels, the time between.
2. `proof.md` — the source of each photo, the dates, the conditions, the permission.
3. `{{SLUG}}_before-after_1080x1350.png` and `{{SLUG}}_before-after_1080x1920.png`; the FigCraft file.
4. `ad-copy.md` — primary text and headline with character counts.
5. Only for a generated situation: `prompts.md`, `handoff.md`, and layout proofs `{{SLUG}}_before-after_layout_1080x1350.png` and `_layout_1080x1920.png`.
6. `review.md` — the checks with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for each choice, MISSING for each gap, and the kind of change. A result without real, dated, permitted photos of both states: stop and list what is needed; a result is never generated.
2. Write `proof.md`.
3. The halves. Real photos: match their crop and exposure in PhotoCraft, the same adjustment on both and nothing else. A situation without photos: make the product cut-out and write the two prompts (below) into `prompts.md`, and `handoff.md`.
4. Build the 4:5 layout (below), then the 9:16 as its own frame.
5. Write `ad-copy.md`. Review against **Checks**, fix, export (or the layout proofs), write `review.md`.

## Layout

**1080×1350**, one of:
- Top and bottom: before y 0–600, a 150 px band y 600–750 in the brand color with the product name, the time between (only when `proof.md` states it) and the small cut-out, after y 750–1350. 600 + 150 + 600 = 1350.
- Left and right: before x 0–536 and after x 544–1080 over y 0–1150 with an 8 px divider in the brand color (536 + 8 + 536 = 1080); a 200 px footer y 1150–1350 for the product name, the time between and the logo.

A label on each half in the same position: 2–4 words in the customer's language, 52–64 px, on a bar or a calm part of the image.

**1080×1920**, top and bottom inside the safe band: before y 250–760, band y 760–910, after y 910–1420 (510 + 150 + 510 = 1170); the backgrounds continue above and below.

## Scene prompts

Only for a generated situation. Two prompts in `prompts.md` with product-scenes (Infographic mode: halves identical except the one thing compared; its fixed blocks from craft.md): the same camera, lens, height, framing and light, written once and pasted into both; only the state of the space changes. The real cut-out is Image 1 in the after scene. No text or logo drawn. 2–4 takes per half, named `before_<n>.png` and `after_<n>.png`, into `assets/takes/` in the session's folder. `handoff.md` says which prompt, with which image attached, how many takes, where they go, whether the platform asks for an AI-generated label, and that compositing the real product and the final export are the next job.

## Ad copy

- Primary text: the real change and its conditions (how long, how it was used), then the CTA.
- Headline at most 40 characters.
- For regulated categories (health, body, cosmetics, finance): no claim the material does not make; "results vary" where it applies. Platforms review before/after ads in these categories strictly: say so in `review.md`.

## Craft rules

- Same angle, same light, same framing; only the change differs.
- Nothing in the after retouched beyond an exposure adjustment applied equally to both.
- A time between only when it is true and sourced.
- A generated scene shows a situation, never a product result and never a person.

## Checks

- The halves overlaid at 50 % opacity: angle, light and framing match; only the change differs.
- The adjustments on both halves identical (the layer list compared).
- Every date, time and condition traced to `proof.md`.
- In 9:16, nothing important outside y 250–1420; a 375 px wide export reads.
- Character counts within the limits; the missing-fonts check empty; exact pixel sizes.
