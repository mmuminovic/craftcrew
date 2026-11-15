---
name: Offer / discount ad (big number and native note)
category: Static social ads
description: An ad for a real, time-limited offer in two directions, a big-number offer and a native hand-written-style note over a real product photo, each in 4:5, 9:16 and 1:1, plus a last-day version and the ad copy, with the terms visible. Built in FigCraft and PhotoCraft.
skills: ad-creative, graphic-design, typography, social-formats
plan_first: false
---
Make an offer ad for `{{BRAND}}`: `{{OFFER}}` until `{{DEADLINE}}`, in two directions built in FigCraft (photos prepared in PhotoCraft). The offer is real, the terms are clear and every price, date and code is exactly as `offer.txt` states it. Use the skills ad-creative, graphic-design, typography and social-formats.

## Inputs

- `{{BRAND}}` — the brand (required).
- `{{OFFER}}` — the discount or offer and what it applies to, as `offer.txt` states it (required).
- `{{DEADLINE}}` — when the offer ends: date, hour and time zone (required).
- `{{PRODUCT}}` — the product or range on offer (required).
- `{{OCCASION}}` — the occasion the sale is tied to, if any (optional; see Craft rules).
- `{{CTA}}` (optional; default: written from the offer and the deadline); `{{URL}}` — the landing page where the offer is live (required; from the material only).
- `{{LANGUAGE}}` (default: the language of the user's words); `{{MARKET}}` — sets the currency and date format (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; for direction B, a handwriting-style font the brand owns or has licensed.
- `{{SLUG}}` — the short name every file starts with.
- Material in `{{MATERIAL_FOLDER}}`:
  - `offer.txt` — the discount, what it applies to, exclusions, start and end, the code if any, the new price, and the earlier price with the dates it was charged (required).
  - `product/` — real photos of the products on offer, cut-outs and one plain photo for direction B (required).
  - `brand/` — the logo, `brand.json`, the fonts.

## Deliverables

1. `brief.md` and `proof.md` (every number, date and code with its line in `offer.txt`).
2. `{{SLUG}}_offer-A_1080x1350.png`, `_offer-A_1080x1920.png`, `_offer-A_1080x1080.png`, and the same three for `offer-B`.
3. `{{SLUG}}_offer-lastday_1080x1350.png` and `_1080x1920.png` — the last-day version.
4. `ad-copy.md` — primary text, headline and description with character counts; the FigCraft file.
5. `handoff.md` — when each file runs, and that the last-day version runs only on the real last day.
6. `review.md` — the checks with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for each choice, MISSING for each gap. Missing terms, deadline or product photos: stop and list what is needed.
2. Write `proof.md`: each number, date and code with its source line. Decide "up to" wording when the discount does not apply to everything.
3. Build direction A at 4:5 (below), then 9:16 and 1:1 as their own frames.
4. Prepare the product photo for direction B in PhotoCraft (exposure only), build B in FigCraft in the same three formats.
5. Make the last-day version of the stronger direction (the deadline line becomes "last day" in `{{LANGUAGE}}` with the closing hour).
6. Write `ad-copy.md` and `handoff.md`. Review against **Checks**, fix, export, write `review.md`.

## Directions

**A — Big offer:** the discount at 300–400 px in a black weight on a solid `{{ACCENT_COLOR}}`; below it what it applies to at 56–64 px and the deadline at 44 px; the real product cut-out bottom right; the logo.

**B — Note:** a plain note shape (paper color, a slight rotation, a soft shadow) drawn in FigCraft over the real product photo, with the offer, the deadline and the code set in the handwriting-style font, so it looks like a person wrote it. The note is designed, never a generated image with text.

## Layout

- Margins 80 px. Terms and exclusions at 28–32 px, visible, never hidden.
- CTA 44–48 px on a button in `{{ACCENT_COLOR}}`.
- 9:16: every text, the product and the CTA inside y 250–1420; 1:1 re-laid out, not cropped.

## Ad copy

- Primary text: the offer and the deadline in the first sentence, then the code if there is one, then the terms briefly.
- Headline at most 40 characters; description at most 30.

## Craft rules

- A struck-through earlier price only when `offer.txt` shows the product really sold at that price before the offer.
- No false urgency: the deadline is the real end, and stock warnings only when the material states them.
- An occasion: confirm its dates from an official source the user gives, use the community's own name and terms for it, use no sacred text, script or symbol unless it comes from a verified source the user gives, and never use worship as a prop.
- The offer in the ad is the offer on `{{URL}}`.

## Checks

- Every number, date, code and price compared with `offer.txt`; the day of the week checked against the date.
- "Up to" used wherever the discount does not apply to everything.
- Terms readable on a 375 px wide export.
- In 9:16, nothing important outside y 250–1420.
- Character counts within the limits; the missing-fonts check empty; exact pixel sizes.
