---
name: Problem / solution ad
category: Static social ads
description: A feed ad for a warm or problem-aware audience: the problem at the top in the customer's own words, the relief below with the real product and one sentence; 4:5 and 9:16 with the ad copy. Built in FigCraft.
skills: ad-creative, graphic-design, typography, social-formats
plan_first: false
---
Make a Problem / solution ad for `{{PRODUCT}}` by `{{BRAND}}` at 1080×1350 and 1080×1920 in FigCraft. The top states the problem as a customer would say it, taken from the material; the bottom is the solution: the real product and one sentence. Use the skills ad-creative, graphic-design, typography and social-formats.

## Inputs

- `{{PRODUCT}}` — what is advertised (required).
- `{{BRAND}}` — the brand (required).
- `{{PROBLEM}}` — the working version of the problem (optional; the final one comes from `proof/`).
- `{{BENEFIT}}` — the solution in one sentence (optional; default: from the material).
- `{{AUDIENCE}}` (optional); `{{CTA}}` (optional; default: from the goal); `{{URL}}` (from the material only).
- `{{LANGUAGE}}` (default: the language of the user's words); `{{TONE}}` (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{SLUG}}` — the short name every file starts with.
- Material in `{{MATERIAL_FOLDER}}`:
  - `proof/` — messages, reviews, comments in which customers describe the problem, verbatim, with whether quoting is allowed.
  - `product/` — the real product cut-out, or `screenshots/` — the real screen (required: one of them).
  - `brand/` — the logo, `brand.json`, the fonts.

## Deliverables

1. `brief.md`, `proof.md` and `concepts.md` (three phrasings of the problem from `proof/`, the chosen one and why).
2. `{{SLUG}}_problem-solution_1080x1350.png` and `{{SLUG}}_problem-solution_1080x1920.png`; the FigCraft file.
3. `ad-copy.md` — primary text and headline with character counts.
4. `review.md` — the checks with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for each choice, MISSING for each gap. No real product or screen: stop and list what is needed.
2. Write `proof.md` and `concepts.md`: three phrasings of the problem from the customers' words, each with its source; choose one. A verbatim quote is used only when quoting is allowed; otherwise the line is a dramatization and has no quotation marks.
3. Build the 4:5 frame (layout below), then the 9:16 as its own frame.
4. Write `ad-copy.md`.
5. Review against **Checks**, fix, export, write `review.md`.

## Layout

**1080×1350:**
- Top 40 % (y 0–540): the problem. A muted background (a darker shade of the brand color or a warm grey), the line at 72–96 px, margins 80 px.
- Bottom 60 % (y 540–1350): the solution. The brand color, the product large, the solution sentence at 56–72 px, the logo.
- A clean border between the two: a straight edge or a change of color, no gradient.

**1080×1920:** the problem's background y 0–750 with its text inside y 250–750; the solution's background y 750–1920 with the product, sentence and logo inside y 750–1420 (social-formats › safe zones); below y 1420 the background only.

## Ad copy

- Primary text: open on a concrete moment of the problem (a time, a place), then the solution, then the CTA; the hook in the first 125 characters.
- Headline at most 40 characters.
- No "Tired of…?" and no "Say goodbye to…".

## Craft rules

- The problem is a concrete moment, not an abstract pain; in the customer's words.
- The problem zone stays calm and readable: if it turns heavy, keep the problem in the text and give the picture only to the solution.
- Quotation marks only around a real, permitted quote.
- The product is the real cut-out or screen.

## Checks

- The problem line traced to a source in `proof.md`.
- A 375 px wide export: problem then solution read in order within two seconds.
- In 9:16, nothing important above y 250 or below y 1420.
- Character counts within the limits; contrast of every text measured; the missing-fonts check empty.
