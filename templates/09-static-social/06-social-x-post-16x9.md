---
name: X post / ad image 16:9
category: Static social ads
description: A 1600×900 image for an X post or ad that proves what the short post claims (a real screen or the real product), a recomposed 1080×1350, and three versions of the post with character counts. Built in FigCraft.
skills: ad-creative, graphic-design, social-formats, typography
plan_first: false
---
Make a 1600×900 image for an X post by `{{BRAND}}` about `{{NEWS}}`, and three versions of the post. On X the post carries the message and the image is the proof: the image shows what the text claims, from a real screen or the real product. Build it in FigCraft. Use the skills ad-creative, graphic-design, social-formats and typography.

## Inputs

- `{{BRAND}}` — the account's brand (required).
- `{{NEWS}}` — what the post announces or claims: a feature, a result, an offer, an insight (required).
- `{{PRODUCT}}` — what it is about (optional when the news names it).
- `{{KEY_MESSAGE}}` — the user's draft of the post (optional; the versions start from it).
- `{{URL}}` — the link (from the material only; optional).
- `{{LANGUAGE}}` (default: the language of the user's words); `{{TONE}}` (optional; default: conversational).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{SLUG}}` — the short name every file starts with.
- Material in `{{MATERIAL_FOLDER}}`:
  - `screenshots/` — the real screen that proves the news, or `product/` — the real product (required: one of them).
  - `proof/` — numbers and facts the post states, with their source.
  - `brand/` — the logo, `brand.json`, the fonts.

## Deliverables

1. `brief.md` and `proof.md`.
2. `{{SLUG}}_x-post_1600x900.png` and `{{SLUG}}_x-post_1080x1350.png` (recomposed for mobile); the FigCraft file.
3. `x-copy.md` — three versions of the post with character counts, the recommended one, and the card headline if it runs as an ad.
4. `review.md` — the checks with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for each choice, MISSING for each gap. No real screen or product: stop and list what is needed.
2. Write the three post versions first (below), so the image does not repeat the text; recommend one.
3. Crop the proof: the screen zoomed in on what matters (PhotoCraft or FigCraft), or the real cut-out.
4. Build the 1600×900 frame (layout below), then the 1080×1350 as its own frame, re-laid out.
5. Review against **Checks**, fix, export, write `review.md`.

## Layout

- 1600×900, margins 96 px.
- Left half: a headline of 3–6 words, 90–120 px, `{{HEADLINE_FONT}}` bold, and one line at 40–48 px.
- Right half: the proof — the real screenshot zoomed in, with one thin marker in `{{ACCENT_COLOR}}`, or the real product cut-out.
- Background: one brand color or a dark one; the logo small, bottom left.
- 1080×1350: headline at the top, the proof below it, larger; the logo at the bottom.
- Keep the headline and the proof clear of the outer edges: previews may crop the image.

## Post copy

- At most 280 characters; a link counts as 23. The first sentence carries everything.
- Conversational; at most two hashtags; the link at the end.
- Three versions with different openings: a claim, a customer's question, a number (a number only from `proof.md`).
- Card headline, when it runs as an ad with a website card: at most 70 characters.

## Craft rules

- The image proves; the post tells. Neither repeats the other.
- A real screen with real (anonymized) data beats a polished mockup; personal data is blurred or replaced before export.
- Every claim in the post is visible in the image or sourced in `proof.md`.

## Checks

- Each claim in each version is in the image or in `proof.md`.
- A 375 px wide export of each image: headline and proof readable.
- Character counts of the three versions and the card headline within the limits.
- No personal data readable in the screenshot (zoomed screenshot of the proof).
- The missing-fonts check empty; exact pixel sizes.
