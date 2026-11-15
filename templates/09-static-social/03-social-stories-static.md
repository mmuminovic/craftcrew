---
name: Stories 9:16 static ad
category: Static social ads
description: A full-screen 1080×1920 static ad for Instagram and Facebook Stories, seen for a second or two, with every word, face and product inside the safe zones, plus a safe-zone check image. Built in FigCraft from the real product or app screen.
skills: ad-creative, graphic-design, social-formats, typography
plan_first: false
---
Make a 1080×1920 static Stories ad for `{{PRODUCT}}` by `{{BRAND}}` in FigCraft. It is seen full screen on a phone for a second or two: it must feel like a story, not a shrunken poster, and nothing that matters may sit under the platform's own interface. Use the skills ad-creative, graphic-design, social-formats and typography.

## Inputs

- `{{PRODUCT}}` — what is advertised (required).
- `{{BRAND}}` — the brand (required).
- `{{BENEFIT}}` or `{{OFFER}}` — what the story says; an offer only as the material states it (one of them required).
- `{{CTA}}` — the words that point to the platform's link sticker or button (optional; default: written from the goal).
- `{{AUDIENCE}}` (optional); `{{TONE}}` (optional; default: from the brand).
- `{{LANGUAGE}}` — of the text (default: the language of the user's words).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{SLUG}}` — the short name every file starts with.
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — the real product, cut-out PNG or photo; or `screenshots/` — the real app screen (required: one of them).
  - `brand/` — the logo, `brand.json`, the fonts.
  - `proof/` — the facts or offer terms the story states, with their source.

## Deliverables

1. `brief.md` — the filled brief and the zone measurements.
2. `{{SLUG}}_instagram-story_1080x1920.png`; the FigCraft file.
3. `{{SLUG}}_instagram-story_safezone-check_1080x1920.png` — the same design with the platform zones on a preview-only layer.
4. `review.md` — the checks with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for each choice, MISSING for each gap. If there is no real product photo or screen, stop and list what is needed.
2. With ad-creative in quick mode, pick the one message and a 3–6 word headline; note the alternatives in `brief.md`.
3. In FigCraft, make the 1080×1920 frame and a locked guide layer with the zones below.
4. Build the design (layout below). A photo that needs cropping or a cut-out is prepared in PhotoCraft first.
5. Review against **Checks**, fix, export the story and the safe-zone check (guide layer shown), write `review.md`.

## Safe zones

From social-formats › reference (Instagram / Facebook Stories); if the user gives a newer spec, theirs wins.

- Top 250 px (profile name, progress bar) and bottom 340 px (reply field, link sticker): background only.
- When the same file may also run in Reels or on other platforms, keep text, faces, product and CTA inside the common band x 180–900, y 250–1420; below y 1420 only the background continues.

## Layout

- Headline at the top of the band (y 300–700): 3–6 words, 120–150 px, either centered or left-aligned for the whole story.
- Product or screen in the middle, large: the real cut-out with a contact shadow, or the screen in a plain phone frame with legible UI.
- The CTA as text, 48 px, with a small arrow toward the platform's link sticker, in `{{ACCENT_COLOR}}`, ending above y 1420.
- Logo small, top left, inside the band.
- Background: a brand color or a calm photo that runs full bleed under the zones.

## Craft rules

- One message, read in a second: headline, product, CTA, in that order.
- Simple background and big text look native in Stories; a dense poster does not.
- The product is the real photo or cut-out; text, logo and product are placed in the app, never generated.
- Offer and claims only as stated in `proof/`.

## Checks

- The safe-zone check image: nothing important under the top 250 px or the bottom 340 px (or outside the common band when it runs elsewhere).
- A 375 px wide export looked at for one second: product and headline seen, CTA readable.
- Contrast of every text on its background; the missing-fonts check empty.
- The export is exactly 1080×1920.
