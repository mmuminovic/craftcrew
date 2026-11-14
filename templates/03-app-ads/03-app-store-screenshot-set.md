---
name: App Store and Google Play screenshot set (6 screens)
category: App ads
description: New app or store-page redesign; the first 3 screenshots show in search and do the selling. Builds the iPhone 6.9-inch, iPad 13-inch, Play phone and 1024x500 feature graphic sets.
skills: app-store-assets, typography, brand-kit
plan_first: false
---
Use the app-store-assets skill (with typography). In FigCraft, build a complete store set for {{APP}}.

=== MATERIAL ({{MATERIAL_FOLDER}}) ===

- `screenshots/` real screens (iPhone {{MODEL}}, clean status bar), one for each benefit; iPad screens if the app runs on iPad
- `brand/` app-icon, logo, fonts {{HEADLINE_FONT}} / {{BODY_FONT}}, colors {{COLORS}}

If there is no screen for a benefit, tell me; don't draw UI.

=== STORY (6 screenshots, in the order a new user cares about) ===

- 01 main promise: "{{HEADLINE_1}}" (≤ 6 words, a benefit, not a feature name) + {{SCREEN_1}}
- 02 "{{HEADLINE_2}}" + {{SCREEN_2}}
- 03 "{{HEADLINE_3}}" + {{SCREEN_3}}
- 04 "{{HEADLINE_4}}" + {{SCREEN_4}}
- 05 "{{HEADLINE_5}}" + {{SCREEN_5}}
- 06 trust: privacy / free / no ads, only what is true ({{TRUST_FACT}}); a rating only if it is real and sourced.

=== LOOK ===

The same layout on each: headline at the top (≥ 60 px from the edges), device below (a rounded rectangle with the real screen, corners as on the device). Solid background color (no transparency): alternate {{COLOR_1}} and {{COLOR_2}}, or one continuous panorama gradient across all 6. One accent word per headline.

=== FORMATS ===

- iPhone 6.9": 1320x2868 (first)
- iPad 13": 2064x2752 (recomposed, not stretched)
- Google Play phone: 1080x1920
- Play feature graphic 1024x500: icon, name, one sentence, nothing important within 10% of the edges

=== DELIVERY ===

Headlines (15 candidates, 6 chosen) → stop. iPhone set → stop. Other formats: appstore_iphone-6.9_01.png … _06.png, appstore_ipad-13_01.png …, play_phone_01.png …, play_feature-graphic.png, FigCraft file.

Check: exact sizes, PNG without transparency; view everything scaled down (as in search): do the headlines read; no fallback font.

## Going further

- Localize the headlines (bs, en, de) as separate sets: `appstore_iphone-6.9_de_01.png`.
- Knob: a panorama (one design that flows across all 6) looks premium, but the first screenshot must also work on its own.
- Also ask for 3 variants of the first screenshot to test on the store page (skill `ad-variants`).
