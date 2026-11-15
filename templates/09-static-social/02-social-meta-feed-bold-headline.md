---
name: Meta / Instagram feed 4:5, bold headline
category: Static social ads
description: A typographic feed ad where one sentence on a solid brand color is the whole ad, chosen from 15 headlines across four angles; 4:5 and 1:1 with the ad copy. The cheapest, fastest way to test a new angle; built entirely in FigCraft.
skills: ad-creative, graphic-design, typography
plan_first: false
---
Make a 1080×1350 feed ad for `{{BRAND}}` on the Bold headline layout from ad-creative (templates.md): one sentence carries the ad, set large on a solid brand color, with no photo. Write 15 headlines from at least four angles in the customers' own language, choose one, and build it in FigCraft at 4:5 and 1:1. Use the skills ad-creative, graphic-design and typography.

## Inputs

- `{{BRAND}}` — the brand (required).
- `{{PRODUCT}}` — what is advertised (optional when the ad sells the brand).
- `{{AUDIENCE}}` — the person the ad is for (optional; default: from the brand and the proof).
- `{{AWARENESS_STAGE}}` — unaware, problem-aware, solution-aware or product-aware (optional; default: judged from the brief and said in `brief.md`).
- `{{KEY_MESSAGE}}` — the angle to test, when the user has one (optional).
- `{{LANGUAGE}}` — of the headline and copy (default: the language of the user's words); `{{MARKET}}` (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; the headline font needs a strong bold weight.
- `{{SLUG}}` — the short name every file starts with (default: from the brand).
- Material in `{{MATERIAL_FOLDER}}`:
  - `proof/` — reviews, messages, comments, frequent questions (the language the headlines come from).
  - `brand/` — the logo, `brand.json`, the fonts.
  - `product/` — a real cut-out of the product (optional, shown small).

## Deliverables

1. `brief.md` — the filled brief and the awareness stage.
2. `concepts.md` — the strategy sentence, 15 headlines by angle, the best 8 ranked, the chosen one and why.
3. `{{SLUG}}_instagram-feed_bold_1080x1350.png` and `{{SLUG}}_instagram-feed_bold_1080x1080.png`; the FigCraft file.
4. `ad-copy.md` — primary text, headline, description, with character counts.
5. `review.md` — the checks with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for each choice, MISSING for each gap. If the logo is missing, stop and ask for it.
2. Write `concepts.md` with ad-creative: the strategy sentence, then 15 headlines from at least four angles (pain, outcome, counter-belief, identity, detail), rank the best 8 and choose one; record why.
3. Set the type with typography: fonts checked in FigCraft, the line breaks chosen by phrase.
4. Build the 4:5 frame (layout below), then the 1:1 as its own frame with smaller sizes.
5. Write `ad-copy.md`.
6. Review against **Checks**, fix, export, write `review.md`.

## Layout

- 1080×1350, margins 80 px.
- Headline at x 80, y 160: 120–150 px, 3–4 lines, left-aligned; it fills roughly half the frame height. Line breaks keep phrases together.
- One supporting line 32 px under the headline, 44–52 px, `{{BODY_FONT}}`.
- Background: one solid brand color, or a dark one with light text; contrast at least 4.5:1.
- Logo and, optionally, the small real cut-out on one baseline near y 1210, inside the bottom margin.
- 1:1 (1080×1080): the same block, headline 100–120 px, the baseline near y 940.
- No stock photography, no gradient, no words in another color for emphasis.

## Ad copy

- Primary text opens differently from the headline: a hook that works in the first 125 characters.
- Headline under the image at most 40 characters; description at most 30.

## Craft rules

- Concrete, in the customer's words, a sentence someone could disagree with.
- No "best", no superlatives without proof, no exclamation marks, no generic phrases (ad-creative › copy.md, Words that read as generated).
- One sentence is the ad: nothing else competes with it.
- A customer's sentence from a review may be the headline only when it is verbatim and the user has permission; then it is a testimonial and its source goes into `brief.md`.

## Checks

- Squint test: a blurred copy (PhotoCraft) shows only the headline and the logo.
- No single word alone on the last line; no line break splits a phrase.
- Competitor's logo test: with another brand's logo the sentence stops working.
- Contrast of text on background measured, at least 4.5:1.
- A 375 px wide export reads in one glance.
- Every character of the copy counted; the missing-fonts check empty.
