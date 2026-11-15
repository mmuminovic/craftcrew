---
name: LinkedIn single-image B2B ad
category: Static social ads
description: A LinkedIn feed ad for a B2B product or service that reads like a useful post: a teaching graphic at 4:5 and 1:1 and a big-number version at 1200×627 from one real, sourced number, with the intro text and headline. Built in FigCraft and VectorCraft.
skills: ad-creative, graphic-design, typography, social-formats
plan_first: false
---
Make a LinkedIn single-image ad for `{{PRODUCT}}` by `{{BRAND}}`, aimed at `{{AUDIENCE}}`. It must read like a useful post, not a banner: one true thing explained (the teaching graphic) or one real number (the big number). Build the diagram in VectorCraft or FigCraft and the layouts in FigCraft. Use the skills ad-creative, graphic-design, typography and social-formats.

## Inputs

- `{{PRODUCT}}` — the product or service (required).
- `{{BRAND}}` — the company (required).
- `{{AUDIENCE}}` — the decision maker, as a role and a situation, not a demographic (required).
- `{{INSIGHT}}` — a truth the audience recognizes from its own work (optional; default: drawn from `proof/` and said as an ASSUMPTION).
- `{{NUMBER}}` — one measured result, with `{{NUMBER_SOURCE}}`: what it measures, the sample and the period (optional; without it, no big-number version).
- `{{CTA}}` — the action (optional; default: from the goal); `{{URL}}` — from the material only.
- `{{LANGUAGE}}` (default: the language of the user's words); `{{MARKET}}` (optional); `{{TONE}}` (optional; default: expert and concrete).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{SLUG}}` — the short name every file starts with.
- Material in `{{MATERIAL_FOLDER}}`:
  - `proof/` — case studies, client results used with permission, measured numbers with their source.
  - `screenshots/` — real product screens (for software); `team/` — real photos of the team (optional).
  - `brand/` — the logo, `brand.json`, the fonts.

## Deliverables

1. `brief.md`, `proof.md` and `concepts.md` (the insight, the angle, the diagram's content).
2. `{{SLUG}}_linkedin-teaching_1080x1350.png` and `{{SLUG}}_linkedin-teaching_1080x1080.png`.
3. `{{SLUG}}_linkedin-number_1200x627.png` — only with a sourced number.
4. `ad-copy.md` — intro text and headline per version, with character counts; the FigCraft file.
5. `review.md` — the checks with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for each choice, MISSING for each gap. No sourced number: the big-number version is MISSING and not made.
2. Write `proof.md` and `concepts.md` with ad-creative: the insight, the angle, and the diagram's content as a list of true statements.
3. Draw the diagram in the brand's line style (VectorCraft or FigCraft).
4. Build layout A at 4:5, then 1:1 as its own frame; build layout B at 1200×627 when there is a number.
5. Write `ad-copy.md`.
6. Review against **Checks**, fix, export, write `review.md`.

## Layouts

**A — Teaching graphic, 1080×1350** (and 1080×1080 recomposed):
- Headline at the top, 90–110 px, margins 80 px.
- One simple diagram in the middle: three steps, a before and after, or a cycle; at most about 25 words in it.
- Logo small at the bottom, as an anchor.

**B — Big number, 1200×627:**
- Text on the left, x 64–600: the number at 180–260 px; under it, at 32–40 px, what it measures, for whom and over what period.
- On the right, x 660–1200: a real product screen or a real team photo.
- Margins at least 64 px; no text under 22 px.

## Ad copy

- Intro text above the image: the first 150 characters carry it; open with the insight or the number, not the company name. LinkedIn readers read on: it may run as a short post.
- Headline under the image: at most 70 characters.
- No buzzwords; expert, concrete.

## Craft rules

- Everything in the diagram is accurate; a step that is not true or not the product's is cut.
- A number never travels without what it measures, the sample and the period.
- Real people only from `team/` or the material, with their consent; no stock people at laptops.
- A client name or result only with the permission recorded in `proof.md`.

## Checks

- Every number in the image and the copy has a source in `proof.md` (what, period, sample).
- A 375 px wide export of A: the diagram reads without zooming.
- No text under 22 px on the 1200×627 (measure the smallest text layer).
- Character counts within the limits; the missing-fonts check empty; exact pixel sizes.
