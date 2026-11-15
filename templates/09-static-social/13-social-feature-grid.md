---
name: Feature grid — 4 or 6 real features in one frame
category: Static social ads
description: A grid ad for a warm audience comparing options: 4 or 6 real features, each a cropped real screen or detail photo with a 2–5 word label, in 4:5 and 1:1 with the ad copy. Built in FigCraft from one tile component.
skills: ad-creative, graphic-design, typography
plan_first: false
---
Make a feature grid ad for `{{PRODUCT}}` by `{{BRAND}}` in FigCraft: 4 or 6 real features in a grid, each a real image (a cropped app screen or a product detail) with a 2–5 word label in the customers' words. Use the skills ad-creative, graphic-design and typography.

## Inputs

- `{{PRODUCT}}` — the product or app (required).
- `{{BRAND}}` — the brand (required).
- `{{BENEFIT}}` — what the features add up to, for the headline (optional; default: from the material).
- `{{CTA}}` (optional; default: from the goal); `{{URL}}` (from the material only).
- `{{LANGUAGE}}` (default: the language of the user's words).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{SLUG}}` — the short name every file starts with.
- Material in `{{MATERIAL_FOLDER}}`:
  - `features.txt` — 4 or 6 features as customers call them, each in the current version of the product (required).
  - `screenshots/` or `product/` — a real screen or detail photo for each feature (required).
  - `brand/` — the logo, `brand.json`, the fonts.

## Deliverables

1. `brief.md` — the features, their images and the grid chosen.
2. `{{SLUG}}_feature-grid_1080x1350.png` and `{{SLUG}}_feature-grid_1080x1080.png`; the FigCraft file with the tile component.
3. `ad-copy.md` — primary text and headline with character counts.
4. `review.md` — the checks with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for each choice, MISSING for each gap. A feature without a real image is left out; fewer than four left: stop and list what is needed.
2. Crop each image in PhotoCraft or FigCraft to the one element that shows the feature (a button, a card, a result), all with the same treatment.
3. Make one tile component in FigCraft (image plus label), then build the 4:5 grid (layout below) and the 1:1.
4. Write `ad-copy.md`.
5. Review against **Checks**, fix, export, write `review.md`.

## Layout

**1080×1350**, margins 80 px (content width 920):
- Headline y 80–280: 3–6 words, 88–100 px, at most two lines.
- Grid y 320–1160 (840 px). Every cell is the tile plus its label: the image, 16 px of space, then a label of at most two lines at 36–40 px (an 88 px label box). The cell is 404 px tall; two rows with a 32 px gap make 840.
  - 4 features, 2 × 2: tiles 440 × 300, 40 px between the columns (440 + 40 + 440 = 920).
  - 6 features, 3 columns × 2 rows: tiles 280 × 300, 40 px between the columns (3 × 280 + 2 × 40 = 920).
- Footer y 1190–1270: the logo and `{{CTA}}`.

**1080×1080**, 2 × 2 only (with six features, the four customers ask about most): headline y 80–180 on one line; grid y 220–920 with tiles 440 × 230 and the same 16 px space, 88 px label box and 32 px row gap (2 × 334 + 32 = 700); footer y 940–1000.

## Ad copy

- Primary text: the feature used most and why, in one sentence; the others named briefly.
- Headline at most 40 characters.

## Craft rules

- Real images only: no icons in place of screens or details.
- Every tile the same size, the same crop logic and the same corner treatment (one radius or none).
- No 01/02/03 numbering: the features are not steps.
- Labels in the customers' words, at most five words.

## Checks

- UI text in every tile readable on a 375 px wide export; if not, crop tighter.
- Every tile the same size and aligned to the grid (a zoomed screenshot with the layout grid on).
- Every feature exists in the current version, as `features.txt` states.
- Character counts within the limits; the missing-fonts check empty; exact pixel sizes.
