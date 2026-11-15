---
name: App Store and Google Play screenshot set (6 screens)
category: App ads
description: A complete store screenshot set for a new app or a store-page redesign, built in FigCraft from real screens: six benefit-led screenshots for iPhone 6.9-inch, iPad 13-inch when the app runs on iPad, and Play phone, plus the 1024x500 Play feature graphic.
skills: app-store-assets, typography, brand-kit
plan_first: false
---
Build a complete store screenshot set for `{{PRODUCT}}` in FigCraft from its real screens: six screenshots that tell one story in the order a new user cares about, the first three doing the selling because they show in search, in every size the stores need, and the Play feature graphic. Use the app-store-assets skill (its sizes and build steps), with typography and brand-kit.

## Inputs

- `{{PRODUCT}}` — the app, as it is called in the store (required).
- `{{AUDIENCE}}` — who searches for it (optional; default: from the app's material).
- `{{KEY_MESSAGE}}` — the main promise, for the first screenshot (optional; default: from the material).
- `{{TRUST_FACT}}` — what the last screenshot says (privacy, free, no ads, a rating), only what is true and sourced (optional; default: from `proof.txt`, or left out).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{LANGUAGE}}` — of the headlines, matching the store page (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the app).
- Material in `{{MATERIAL_FOLDER}}`:
  - `screenshots/` — real iPhone screens with a clean status bar and demo data, one for each benefit; iPad screens when the app runs on iPad; Android screens when the app looks different there (required: iPhone).
  - `brand/` — the app icon, the logo and the fonts.
  - `proof.txt` — ratings, awards or numbers the set may state, each with its source (optional).

## Deliverables

1. `brief.md` — the filled brief: fifteen headline candidates, the six chosen with the screen each goes on, and the story order.
2. `{{SLUG}}_appstore_iphone-6.9_01.png` to `_06.png` — 1320×2868.
3. `{{SLUG}}_appstore_ipad-13_01.png` to `_06.png` — 2064×2752, when the app runs on iPad.
4. `{{SLUG}}_play_phone_01.png` to `_06.png` — 1080×1920.
5. `{{SLUG}}_play_feature-graphic.png` — 1024×500.
6. The FigCraft file.
7. `review.md` — the checks below with their results; `handoff.md` — upload the sets in App Store Connect and Play Console, in this order.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If there is no real screen for a benefit, leave that benefit out and say so; if there are fewer than three real screens, stop here and list what is needed: never draw UI.
2. Write fifteen headlines (each a benefit, at most six words, not a feature's name), choose six and the order: the main promise, the top features, trust last.
3. Build the iPhone set first in FigCraft: one frame per screenshot at its exact size, the same layout in each.
4. Make the iPad and Play phone sets as copies, re-laid out for each size (never stretched), then the feature graphic.
5. Export every frame as PNG with a solid background; review each against **Checks** at full size and scaled down; fix; write `review.md` and `handoff.md`.

## Story

| # | Job | Headline | Screen |
|---|---|---|---|
| 01 | The main promise | `{{KEY_MESSAGE}}`, at most six words | the screen that shows it best |
| 02–05 | One benefit each, most wanted first | at most six words, a benefit | the screen that proves it |
| 06 | Trust | `{{TRUST_FACT}}` | a calm screen, or the icon on the brand color |

The first three must work on their own: in search results they are all a user sees.

## Layout

- The headline at the top, at least 60 px from every edge, in `{{HEADLINE_FONT}}`, one accent word in `{{ACCENT_COLOR}}`; an optional line under it in `{{BODY_FONT}}`.
- The device below it: a rounded rectangle with the real screen inside, its corners rounded like the device's.
- A solid background on every frame: alternate two brand colors, or one panorama that flows across all six while each still works alone.
- The feature graphic: the icon, the app's name and one sentence; nothing important within 10 % of the edges; no small text.

## Craft rules

- Only real app UI, placed whole; demo data only; no other company's devices or logos without permission.
- A benefit per screenshot, said in the user's words; never a feature list.
- Ratings, awards and numbers only from `proof.txt`, with their source in `brief.md`.
- The same layout, fonts and colors on every screenshot; a larger size gets the same design re-laid out, never another font.
- The headlines in the language of the store page; the screens in the same language.

## Checks

- Every file at its exact pixel size, PNG, with no transparency (read each export's size and alpha).
- Each screenshot scaled to 300 px tall: the headline still reads.
- The first three screenshots, side by side, tell the main promise without the other three.
- Every screen matches a file in `screenshots/`; every fact found in `proof.txt`.
- No fallback font (FigCraft's missing-fonts check and a zoomed screenshot of each headline).
- Nothing important within 10 % of the feature graphic's edges.
