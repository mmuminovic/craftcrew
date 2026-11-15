---
name: Instagram carousel — product step by step
category: Static social ads
description: A 6–8 slide Instagram Walkthrough carousel at 1080×1350 that shows how the product or app is used: a hook slide that works alone, one step per slide from real screens or photos, a result slide and one CTA at the end, with the caption. Built in FigCraft from one slide component.
skills: carousel, ad-creative, graphic-design, typography
plan_first: false
---
Make an Instagram carousel for `{{PRODUCT}}` by `{{BRAND}}` with the carousel skill's Walkthrough structure: how it is used, step by step, 6–8 slides at 1080×1350, one idea per slide, real screens or photos, and one CTA at the end. Build it in FigCraft from one component for the inside slides. Use the skills carousel, ad-creative, graphic-design and typography.

## Inputs

- `{{PRODUCT}}` — the product or app shown (required).
- `{{BRAND}}` — the brand (required).
- `{{GOAL}}` — what the viewer should do at the end: download, buy, save the post (optional; default: from the brief).
- `{{CTA}}` — the last slide's call to action (optional; default: written from the goal); `{{URL}}` (from the material only).
- `{{AUDIENCE}}` (optional); `{{LANGUAGE}}` (default: the language of the user's words).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{SLUG}}` — the short name every file starts with.
- Material in `{{MATERIAL_FOLDER}}`:
  - `screenshots/` — real screens of each step, ideally captured in one continuous flow; or `product/` — real photos of each step (required).
  - `result/` — a real screen or photo of what the user has at the end (optional; else the last step's screen).
  - `brand/` — the logo, `brand.json`, the fonts.

## Deliverables

1. `brief.md` and `carousel.md` — five scored slide-1 hooks with the chosen one, and the slide list: number, idea, text (a title of up to about 8 words and at most about 25 words more), image.
2. `{{SLUG}}_instagram-carousel_01_1080x1350.png` to the last slide, numbered in order; the FigCraft file with the slide component.
3. `{{SLUG}}_instagram-carousel_row.png` — all slides side by side.
4. `caption.md` — the caption with its character count.
5. `review.md` — the checks with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for each choice, MISSING for each gap. A step with no real screen or photo is cut; fewer than three steps left: stop and list what is needed.
2. Write `carousel.md` with the carousel skill: five slide-1 hooks of different types (a number, a counter-claim, a result, a curiosity gap, a concrete pain), scored; choose one; then the slide list.
3. Crop each screen or photo to the step in PhotoCraft or FigCraft.
4. Build slide 1, then the inside-slide component, then every slide as an instance (slides below).
5. Write `caption.md`. Review against **Checks**, fix, export the slides and the row, write `review.md`.

## Slides

1. **Hook:** a headline at 120–150 px that works alone in the feed; a small arrow at the right edge as the swipe cue.
2. **Steps, 3 to 5 slides,** one component: the step title at the top, 72–88 px; the real screen or photo at about 60 % of the slide in the middle; one sentence at 36–40 px; progress dots at the bottom, always in the same place.
3. **Result:** what the user has at the end, from `result/` or the last step's real screen.
4. **CTA:** `{{CTA}}`, the logo, and a reason to save the post when it is organic.

1 + 3 to 5 + 1 + 1 = 6 to 8 slides. Margins 80 px; nothing under 32 px.

## Caption

- The first line is a new hook, not a copy of slide 1; the first 125 characters work alone.
- Then context, the CTA, and 3–5 hashtags.

## Craft rules

- One idea per slide; a slide that repeats another is cut.
- The second-to-last slide re-hooks into the CTA (the payoff of slide 1).
- One CTA, on the last slide only.
- The steps are the product's real flow in its current version; personal data in screens blurred or replaced.

## Checks

- Slide 1 exported alone at 375 px wide: it stops the scroll without the rest.
- The row image: the same layout on every inside slide; titles, dots and margins do not jump.
- The number of steps promised on slide 1 delivered exactly.
- Nothing under 32 px (the smallest text layer measured); the missing-fonts check empty.
- Every slide exactly 1080×1350; the caption's count within the limit.
