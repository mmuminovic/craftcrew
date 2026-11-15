---
name: Founder message ad (real story, real photo)
category: Static social ads
description: A cold-audience ad for a small brand where the person behind the product is the reason to trust it: a true founder story in their own words with a real portrait, in 4:5 and 9:16 with the copy. Never stock or generated. Built in FigCraft.
skills: ad-creative, graphic-design, typography, social-formats
plan_first: false
---
Make a founder message ad for `{{BRAND}}` in FigCraft: `{{FOUNDER_NAME}}` tells the one real moment that started `{{PRODUCT}}`, in their own words, next to a real portrait. If the story is not the founder's own, there is no ad. Use the skills ad-creative, graphic-design, typography and social-formats.

## Inputs

- `{{BRAND}}` — the brand (required).
- `{{PRODUCT}}` — what the founder made (required).
- `{{FOUNDER_NAME}}` — the founder's name and role as they want them shown (required).
- `{{CTA}}` (optional; default: a simple invitation in the founder's voice); `{{URL}}` (from the material only).
- `{{LANGUAGE}}` — the founder's own language for the story (default: the language of `story.txt`).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{SLUG}}` — the short name every file starts with.
- Material in `{{MATERIAL_FOLDER}}`:
  - `founder/` — a real photo of the founder, natural light, ideally where they work (required).
  - `story.txt` — the story in the founder's own words: one concrete moment, with details (required).
  - `signature.png` — a real, scanned signature (optional).
  - `brand/` — the logo, `brand.json`, the fonts.

## Deliverables

1. `brief.md` — the moment chosen from the story and the lines taken from it.
2. `{{SLUG}}_founder_1080x1350.png` and `{{SLUG}}_founder_1080x1920.png`; the FigCraft file.
3. `ad-copy.md` — primary text and headline with character counts.
4. `handoff.md` — for the founder to confirm: every line is their truth, read through before it runs.
5. `review.md` — the checks with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for each choice, MISSING for each gap. No real photo of the founder or no story in their words: stop and list what is needed.
2. Shorten the story to 3–5 lines; cut, never add: every line traces to `story.txt`.
3. Prepare the portrait in PhotoCraft (crop, exposure only).
4. Build the 4:5 layout (below), then the 9:16.
5. Write `ad-copy.md` and `handoff.md`. Review against **Checks**, fix, export, write `review.md`.

## Layout

**1080×1350**, margins 80 px; choose by the photo:
- the portrait on the left half (x 0–540) with the message on the right; or
- a round portrait at the top (360 px across) with the message below.

The message: 3–5 short lines at 40–48 px, plain text on a calm light background, opening on the moment itself. Below: the name and role at 32 px, optionally the real signature. The logo small at the bottom. No glamour product shot, no CTA button.

**1080×1920:** the portrait and the message inside y 250–1420.

## Ad copy

- Primary text: the story continued in the first person, at most 300 characters, one concrete detail, and a simple invitation at the end.
- Headline at most 40 characters.

## Craft rules

- Detail over description: a number, a place, a moment from `story.txt`, not "a long journey".
- The photo is real and recent; a generated or stock face would destroy the point of the ad.
- The founder's voice, not the brand's: no marketing words they would not use.
- Nothing smaller than 32 px on the image.

## Checks

- Every line on the image and in the copy traced to `story.txt`.
- The photo is from `founder/`, unaltered beyond crop and exposure.
- A 375 px wide export: the message reads; in 9:16 nothing important outside y 250–1420.
- Character counts within the limits; the missing-fonts check empty; exact pixel sizes.
