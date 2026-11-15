---
name: Listicle ad with real content
category: Static social ads
description: An ad that reads like useful content: 3 or 4 real reasons, tips or mistakes on one 4:5 image, the number in the headline matching the items exactly, with the product as the last or natural item, plus the ad copy. Built in FigCraft.
skills: ad-creative, graphic-design, typography
plan_first: false
---
Make a listicle ad for `{{BRAND}}` in FigCraft: a numbered list on `{{TOPIC}}` with `{{ITEM_COUNT}}` items that are useful on their own, and `{{PRODUCT}}` as the last or the natural item, not every item. The number in the headline is exactly the number of items on the image. Use the skills ad-creative, graphic-design and typography.

## Inputs

- `{{BRAND}}` — the brand (required).
- `{{PRODUCT}}` — what is advertised (required).
- `{{TOPIC}}` — what the list is about: reasons, tips or mistakes, for whom (required).
- `{{ITEM_COUNT}}` — 3 or 4 (default: the number of strong items in `content.txt`, at most 4).
- `{{CTA}}` (optional; default: from the goal); `{{URL}}` (from the material only).
- `{{LANGUAGE}}` (default: the language of the user's words).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{SLUG}}` — the short name every file starts with.
- Material in `{{MATERIAL_FOLDER}}`:
  - `content.txt` — the items (each a 3–7 word title and one sentence), and where the knowledge comes from: the brand's experience, an expert, a regulation (required).
  - `product/` — the real product, small; `brand/` — the logo, `brand.json`, the fonts.

## Deliverables

1. `brief.md` — the list, the source of each item, and the item where the product appears.
2. `{{SLUG}}_listicle_1080x1350.png`; the FigCraft file.
3. `ad-copy.md` — primary text and headline with character counts; any item beyond four goes here.
4. `review.md` — the checks with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for each choice, MISSING for each gap. Fewer than three sourced items: stop and list what is needed.
2. Order the items: the most recognizable first, the product as the last or natural one.
3. Build the 4:5 frame (layout below).
4. Write `ad-copy.md`.
5. Review against **Checks**, fix, export, write `review.md`.

## Layout

**1080×1350**, margins 80 px:
- Headline at the top, 88–110 px, the count as a numeral.
- Items stacked, left-aligned: the item number at 56 px in `{{ACCENT_COLOR}}` (here numbers are right: it is a list), the title at 44 px bold, the sentence at 32–36 px.
- 48–64 px between items; at most four items on the image.
- The product small, bottom right, with the logo.
- No icon per item unless it adds meaning.

## Ad copy

- Primary text: a hook that promises the list's benefit, the first item as a taste, then the CTA.
- Headline at most 40 characters.

## Craft rules

- Every item useful to someone who never buys: that is what gets the ad saved.
- A list of mistakes often stops the scroll better than a list of tips: readers recognize themselves.
- Every item accurate and traced to its source; health, finance and legal advice only as the material states it.
- More than four items do not get read on one image: the rest goes into the copy.

## Checks

- The number in the headline equals the items on the image.
- Every item traced to `content.txt` and its source.
- A 375 px wide export: the headline and the first two items read without zooming.
- Character counts within the limits; the missing-fonts check empty; exact pixel size.
