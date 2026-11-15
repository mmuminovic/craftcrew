---
name: Testimonial ad (real quote only)
category: Static social ads
description: A testimonial ad from one real, verbatim customer quote used with permission and checked letter by letter against its source; a quote layout and a quote card in the brand's own design, in 4:5, 1:1 and 9:16 with the ad copy. No permitted quote, no ad. Built in FigCraft.
skills: ad-creative, graphic-design, typography, social-formats
plan_first: false
---
Make a customer testimonial ad for `{{PRODUCT}}` by `{{BRAND}}` in FigCraft from one real quote: verbatim, from a customer who gave permission to use it in an ad. Without such a quote there is no ad. Use the skills ad-creative, graphic-design, typography and social-formats.

## Inputs

- `{{PRODUCT}}` — what is advertised (required).
- `{{BRAND}}` — the brand (required).
- `{{CUSTOMER_NAME}}` — how the customer agreed to be named: full name, first name and initial, or a role or place only (required; from `proof/quotes.md`).
- `{{CTA}}` (optional; default: from the goal); `{{URL}}` (from the material only).
- `{{LANGUAGE}}` — the quote stays in the language it was written in; the rest of the ad follows the user's words.
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{SLUG}}` — the short name every file starts with.
- Material in `{{MATERIAL_FOLDER}}`:
  - `proof/quotes.md` — the quote verbatim; who said it; where and when (a public review, a message, a survey); the permission: yes or no, and how it was given (required).
  - `proof/screens/` — a screenshot of the original, for checking (required).
  - `customer/` — a real photo of the customer, only with their permission (optional; without it, no face).
  - `proof/rating.txt` — a rating and the number of reviews, with the date and source (optional).
  - `product/` — the real product; `brand/` — the logo, `brand.json`, the fonts.

## Deliverables

1. `brief.md` and `proof.md` (the quote, its source, the permission, any rating with its date).
2. `{{SLUG}}_testimonial_1080x1350.png`, `{{SLUG}}_testimonial_1080x1080.png`, `{{SLUG}}_testimonial_story_1080x1920.png`; the quote-card version `{{SLUG}}_testimonial-card_1080x1350.png`; the FigCraft file.
3. `ad-copy.md` — primary text and headline with character counts.
4. `review.md` — the letter-by-letter comparison and the checks.
5. `handoff.md` — only when no permitted quote exists: what is needed and how to get it.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for each choice, MISSING for each gap. No quote with recorded permission, or no screenshot of the original: stop, build nothing, and write `handoff.md` with what is needed and how to get it (one question to recent customers, a post-purchase survey, asking a reviewer for permission).
2. Write `proof.md`. Shorten the quote with "…" only where the meaning does not change; never change, correct or add a word.
3. Build the quote layout at 4:5 (below), then 1:1 and 9:16 as their own frames, then the quote card.
4. Write `ad-copy.md`.
5. Review against **Checks**, fix, export, write `review.md`.

## Layout

**Quote layout, 1080×1350**, margins 80 px:
- The quote is the focus: 64–84 px (a serif suits it), at most 25 words, with a large quotation mark in `{{ACCENT_COLOR}}` as a graphic element.
- Below: `{{CUSTOMER_NAME}}` at 36 px bold, and context at 28–32 px only when the material states it (when they bought, how long they have used it).
- The customer's permitted photo, or the real product, smaller than the quote.
- The logo at the bottom.
- 1:1 re-laid out; 9:16 with the quote, name and logo inside y 250–1420.

**Quote card, 1080×1350:** the same quote on a card in the brand's own design, with the source named in plain text (where and when). Never a recreation of a review platform's interface, logo or star graphic.

## Ad copy

- Primary text: why this customer's words matter, briefly, then the CTA; the hook in the first 125 characters. It does not add claims the quote does not make.
- Headline at most 40 characters.

## Craft rules

- Real, verbatim, permitted; nothing else.
- No generated customer face, no invented name, no stars that are not this customer's real rating.
- An overall rating only from `proof/rating.txt`: current, with the number of reviews and its source.
- Health, finance and legal statements only as the customer said them, with no promise of results added.

## Checks

- The quote in every export compared letter by letter with the screenshot in `proof/screens/`; the result written in `review.md`.
- The permission recorded in `proof.md`. Anything unconfirmed: the ad is not exported.
- A 375 px wide export: the quote reads.
- In 9:16, nothing important outside y 250–1420.
- Character counts within the limits; the missing-fonts check empty.
