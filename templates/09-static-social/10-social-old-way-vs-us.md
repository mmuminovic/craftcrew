---
name: Old way vs. us (no competitor named)
category: Static social ads
description: A comparison ad for an audience that already uses another way of doing the job: two columns of verifiable differences, the old way against the product, with no competitor named or shown; 4:5 and 1:1 with the ad copy. Built in FigCraft.
skills: ad-creative, graphic-design, typography
plan_first: false
---
Make an Us vs. them ad for `{{PRODUCT}}` by `{{BRAND}}` at 1080×1350 and 1080×1080 in FigCraft. The left column is the way the audience does it today (`{{OLD_WAY}}`), the right column is the product; each row is one verifiable difference. No competing company or product is named, and no one else's logo or packaging is shown. Use the skills ad-creative, graphic-design and typography.

## Inputs

- `{{PRODUCT}}` — what is advertised (required).
- `{{BRAND}}` — the brand (required).
- `{{OLD_WAY}}` — the generic way the job is done today, never a named product or company (required).
- `{{AUDIENCE}}` (optional); `{{CTA}}` (optional; default: from the goal); `{{URL}}` (from the material only).
- `{{LANGUAGE}}` (default: the language of the user's words).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{SLUG}}` — the short name every file starts with.
- Material in `{{MATERIAL_FOLDER}}`:
  - `facts.txt` — 3–5 real differences, each with its source (a specification, a measurement, a price list) (required).
  - `product/` — the real product cut-out or screen.
  - `brand/` — the logo, `brand.json`, the fonts.

## Deliverables

1. `brief.md` and `proof.md` (each difference with its source).
2. `{{SLUG}}_us-vs-old_1080x1350.png` and `{{SLUG}}_us-vs-old_1080x1080.png`; the FigCraft file.
3. `ad-copy.md` — primary text and headline with character counts.
4. `review.md` — the checks with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for each choice, MISSING for each gap. Fewer than three sourced differences: stop and list what is needed.
2. Write `proof.md`: each difference as a pair of 3–6 word lines (old way, product), with its source. Drop any row the old way wins or ties.
3. Build the 4:5 frame (layout below), then the 1:1 with the three strongest rows.
4. Write `ad-copy.md`.
5. Review against **Checks**, fix, export, write `review.md`.

## Layout

**1080×1350**, margins 80 px:
- Headline y 80–300: 4–7 words, 90–110 px.
- Column heads y 330–430: left x 80–520 "`{{OLD_WAY}}`" in grey; right x 560–1000 the logo and `{{BRAND}}` in the brand color.
- Rows from y 450: 3–5 rows, each 130 px tall (five rows end at y 1100); 36–44 px text, a cross in grey on the left, a check in `{{ACCENT_COLOR}}` on the right, icons from one set, never emoji.
- Each row's two cells share one baseline across the columns.
- Footer y 1150–1270: the small product and the CTA.

**1080×1080**, the three strongest rows: headline y 80–240, column heads y 260–340, rows y 360–870 (170 px each), footer y 900–1000.

## Ad copy

- Primary text: one sentence on how it is usually done, without mocking the reader, then the difference that matters most, then the CTA.
- Headline at most 40 characters.

## Craft rules

- Every difference is a fact with a number or a measure, never "better" or "easier" alone.
- The left column looks like no specific competing product: generic shapes, no packaging, no lookalike colors.
- Be fair: a row the old way wins is left out, never twisted.
- The difference the customer feels (time, money, effort) goes first.

## Checks

- Every row traced to a source in `proof.md`.
- No company, product or logo other than `{{BRAND}}` named or shown.
- A 375 px wide export: the rows read in pairs.
- The rows line up across the columns (a zoomed screenshot with the layout grid on).
- Character counts within the limits; the missing-fonts check empty.
