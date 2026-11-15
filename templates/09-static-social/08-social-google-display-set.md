---
name: Google display set from one master
category: Static social ads
description: A Google display set in phases: first a 300×250 master and the copy for review, then the static banners in eight standard sizes (each under 150 KB), then the responsive display images, logos and headlines. Built in FigCraft and PhotoCraft.
skills: ad-creative, graphic-design, social-formats, typography
plan_first: true
---
Make a Google display set for `{{PRODUCT}}` by `{{BRAND}}`: static banners in eight standard sizes, recomposed from one approved 300×250 master, and the assets for a responsive display ad. Lay out the banners in FigCraft, prepare the photos and the text-free images in PhotoCraft. Use the skills ad-creative, graphic-design, social-formats and typography.

## Inputs

- `{{PRODUCT}}` — what is advertised (required).
- `{{BRAND}}` — the brand and the business name shown by Google (required).
- `{{OFFER}}` or `{{KEY_MESSAGE}}` — what the banners say; an offer only as `offer.txt` states it (one required).
- `{{CTA}}` — the button text (optional; default: written from the goal).
- `{{URL}}` — the landing page (required; from the material only).
- `{{AUDIENCE}}` — including whether it is remarketing (optional).
- `{{LANGUAGE}}` (default: the language of the user's words); `{{MARKET}}` (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{SLUG}}` — the short name every file starts with.
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — the real product as a cut-out PNG, or `screenshots/` (required: one of them).
  - `brand/` — the logo in a square and a wide version, `brand.json`, the fonts.
  - `offer.txt` — the message or offer, its terms and dates, the landing page.

## Deliverables

1. `brief.md` and `ad-copy.md` (every line with its character count).
2. `{{SLUG}}_display_300x250.png` and the same name for 336x280, 728x90, 970x250, 300x600, 160x600, 320x50 and 320x100 (PNG for flat graphics, JPG for photos), each at most 150 KB.
3. `{{SLUG}}_display_responsive_1200x628.jpg`, `_responsive_1200x1200.jpg`, optionally `_responsive_960x1200.jpg`; `{{SLUG}}_display_logo_1200x1200.png` and `_logo_1200x300.png`.
4. `{{SLUG}}_display_contact-sheet.png` — every banner at actual size on one sheet; the FigCraft file.
5. `review.md` — every file with its pixel size and its size in KB, and the checks.

## Phases

1. **Master** — `brief.md` (every field, ASSUMPTION and MISSING; without the real product or logo, list what is needed and build nothing), the headline options and the 300×250 master in FigCraft; review: the master at actual size, the headline and the CTA.
2. **Static set** — the seven other sizes, each recomposed from the approved master, exported within 150 KB, and the contact sheet; review: the contact sheet, with 320×50 and 728×90 at actual size.
3. **Responsive assets and copy** — the text-free images, the two logos, `ad-copy.md` and `review.md`; review: the images at both crops and the copy with its counts.

## Static banners

One FigCraft frame per size, each re-laid out, never scaled. Each has the logo, a headline of at most six words, the product or picture, and a CTA button. A 1 px grey border when the background is white, so the banner separates from the page.

| Size | Layout | Headline | Note |
|---|---|---|---|
| 300×250, 336×280 | product left or top, text beside or below | 24–28 px | CTA button text 16–18 px |
| 728×90 | in a row: logo, headline, product, CTA | 22–26 px | at most four words |
| 970×250 | in a row, the product larger | 32–40 px | |
| 300×600, 160×600 | stacked: logo top, headline, product large, CTA at the bottom | 24–32 px (160 wide: 18–22 px) | |
| 320×100 | logo, 3–4 words, CTA | 18–22 px | the product only if it reads |
| 320×50 | logo, 3–4 words, CTA | 14–16 px | no product |

- No text under 11 px.
- Every file at most 150 KB: PNG for flat color; a photo banner as JPG, saved through PhotoCraft with a lower `quality` until it fits.

## Responsive assets

- Images 1200×628 and 1200×1200 (optionally 960×1200): the real product on a brand-colored or real background built in PhotoCraft, with no text and no logo in the image (Google adds the text), the product in the center with space around it (Google crops).
- Logos 1200×1200 and 1200×300, on a transparent or white background.
- Copy: 5 short headlines (at most 30 characters, each working alone and in any order), 1 long headline (at most 90), 5 descriptions (at most 90), the business name (at most 25).

## Craft rules

- One message across every size; small sizes keep only the logo, a few words and the CTA.
- For remarketing, the banner shows the product the person looked at, with the real price from the material.
- Offer, price and dates only from `offer.txt`; the offer in the banner is the offer on `{{URL}}`.
- Check the platform's current size and file-weight rules before handing over; if the user names a newer spec, theirs wins.

## Checks

- Every file at its exact pixel size and at most 150 KB (the size in KB written in `review.md`).
- 320×50 and 728×90 looked at at actual size: the headline and the CTA read.
- The short headlines read in any order and none depends on another.
- The responsive images cropped to 1.91:1 and 1:1 in FigCraft: the product survives both.
- Every character counted; the missing-fonts check empty.
