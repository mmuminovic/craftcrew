---
schema_version: 1
iteration: 1
intent: initial
summary: social-formats, ad-variants, app-store-assets, product-photo and campaign-pack get a Fonts step (typography + brand.json names per app, checked in the working app), a fallback-font check after export, two checklist items and fonts per file in the summary; campaign-pack fixes one set of fonts for the whole campaign; size numbers now point to the typography reference
created_at: 2026-10-24T21:45:00+02:00
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - "The skill `graphic-design` (out of scope) still has its own type scale (headline 96–150 px, body ≥ 36 px, smallest 28 px on 1080). It matches the `typography` reference, which says it uses 'the same scale as skill graphic-design', but the numbers are in both. A later unit could make one of them point to the other."
  - "The old app-store-assets headline size (≈ 90–110 px on 1320-wide frames) didn't match the `typography` reference (120–180 px for App Store 1320 × 2868). It now points to the reference, so headlines get bigger."
  - "Only `cargo test -p craftcrew-core skills` ran (8 passed); the full `cargo xtask ci` is left to stepnotch's check."
---

## What I did
Each of the five `skills/<name>/SKILL.md` files got:
- **A Fonts step** before the first text, worded as the brief asked: follow `typography`; fonts from `brand.json` (`fonts.<role>.apps.<app>`), else a pair from its reference; check the font in this app with the list command from `docs/APPS.md` › Fonts (`typography`, reference › Per app). Each skill adds its own line:
  - `social-formats`: the same fonts and styles in every format; a smaller format gets smaller sizes, never another font.
  - `ad-variants`: the same font in every variant, unless the font is what the variant tests (then `variants.csv` says `font` and both names).
  - `app-store-assets`: headlines in `fonts.heading`, the line under them in `fonts.body`, figures and ratings in tabular figures when the font has them (`text.fonts {family, features: true}` → `tnum`).
  - `product-photo`: only when a crop gets text; in PhotoCraft the style comes from `type.fonts {family}`; no text on the web shop or marketplace crops.
  - `campaign-pack`: fonts chosen once for the whole campaign (`brand.json`, else a `typography` pair written into it), the same for each role in every format, platform and app; a piece in other fonts is fixed in its project before export (criterion 4).
- **A font check in the look step:** the app's missing-fonts check (FigCraft and VectorCraft `text.missingFonts {}`, PhotoCraft the `warnings` of `type.*` and of saving), then a zoomed `app_screenshot` of the text (`typography`, step 7). A fallback font is an error, fixed before handing over. In `ad-variants` it would also be a second difference from `a`; in `campaign-pack`, a font different from the rest of the campaign is an error too.
- **Checklist:** "No fallback font: every text is in the planned font (checked in the app and on the export)." and "Type hierarchy readable at phone size (sizes from `typography`, reference › Hierarchy for images)." `campaign-pack` had no checklist; it now has one with these two items and "the same fonts for the same role in every format, platform and app".
- **At the end:** the fonts per file (family and style per role) and every font replaced, and why.
- **Sizes in one place:** removed `social-formats`' "nothing under 32 px on 1080-wide verticals" and `app-store-assets`' "≈ 90–110 px on 1320-wide frames"; both point to the `typography` reference (› Hierarchy for images).
- Each skill grew 6–14 lines (`campaign-pack` the most, for its new checklist). `cargo test -p craftcrew-core skills`: 8 passed.
