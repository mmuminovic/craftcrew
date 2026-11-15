---
name: Stat callout (one real number)
category: Static social ads
description: An ad where one measured number is the main element, with what it measures and its source on the image; 4:5, 1:1 and a 1200×627 version with the ad copy. No source, no ad. Built in FigCraft.
skills: ad-creative, graphic-design, typography
plan_first: false
---
Make a Big number ad for `{{BRAND}}` in FigCraft: the number `{{NUMBER}}` is the ad, with the sentence that says what it measures and a source line on the image. The number is real and sourced; without a source there is no ad. Use the skills ad-creative, graphic-design and typography.

## Inputs

- `{{BRAND}}` — the brand (required).
- `{{PRODUCT}}` — what the number is about (optional).
- `{{NUMBER}}` — the measured number with its unit, exactly as the source gives it (required).
- `{{NUMBER_SOURCE}}` — what it measures, the sample, the period, and who measured it (required).
- `{{CTA}}` (optional; default: from the goal); `{{URL}}` (from the material only).
- `{{LANGUAGE}}` (default: the language of the user's words); number and unit formats follow `{{MARKET}}` (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; a headline font with tabular figures and a strong weight.
- `{{SLUG}}` — the short name every file starts with.
- Material in `{{MATERIAL_FOLDER}}`:
  - `proof/` — the source of the number: a report, analytics export, study or price list (required).
  - `product/` — the real product, small (optional); `brand/` — the logo, `brand.json`, the fonts.

## Deliverables

1. `brief.md` and `proof.md` (the number, the source, what it measures, sample, period).
2. `{{SLUG}}_big-number_1080x1350.png`, `{{SLUG}}_big-number_1080x1080.png`, `{{SLUG}}_big-number_1200x627.png`; the FigCraft file.
3. `ad-copy.md` — primary text and headline with character counts.
4. `review.md` — the checks with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for each choice, MISSING for each gap. No source in `proof/` for the number: stop and list what is needed.
2. Write `proof.md`, then the context sentence (at most 12 words: what, for whom, over what period) and the short source line.
3. Build the 4:5 frame (layout below), then the 1:1 and the 1200×627 as their own frames.
4. Write `ad-copy.md`.
5. Review against **Checks**, fix, export, write `review.md`.

## Layout

**1080×1350**, margins 80 px:
- The number at 260–400 px, about 40 % of the frame, from x 80, y 200, tabular figures; the unit at 50–60 % of the number's height.
- 32 px under it: the context sentence, 44–52 px, at most 12 words.
- The source line at 28 px near the bottom: "Source:" and the short name of the source.
- A solid brand-color background; the logo and the optional product on one baseline at the bottom.

**1080×1080:** the same stack, the number at 240–320 px. **1200×627:** the number and the sentence on the left (x 64–640), the product or a real screen on the right; no text under 22 px.

## Ad copy

- Primary text: the number explained in one sentence and how it was obtained, briefly, then the CTA.
- Headline at most 40 characters.
- The number exactly as measured: never rounded up or softened into "almost".

## Craft rules

- A number the customer can picture (time, money, count) beats an abstract percentage; choose its framing from what the source supports.
- The number never goes out without what it measures.
- Health, finance and legal numbers only as the material states them, with the source, and no promise of results.

## Checks

- The number on the image identical to the source (digits, unit, decimal).
- The context sentence says what it measures, for whom and when.
- A 375 px wide export: the number and the sentence read in one glance.
- Character counts within the limits; the missing-fonts check empty; exact pixel sizes.
