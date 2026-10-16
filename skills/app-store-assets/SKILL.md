---
name: app-store-assets
description: App Store and Google Play screenshots, the Play feature graphic and an app preview video - sizes, a consistent set with device frames and benefit headlines, made in FigCraft and exported without transparency. Use it when the user asks for store screenshots, store listing graphics, an app preview or launch assets for an iOS or Android app.
---

# App store assets

The sizes are in [reference.md](reference.md) (as of 2026-10). App Store Connect and Play Console
say what they accept today: if the user gives other sizes, theirs win; say which ones you used.

## Plan the set

1. **The story.** 5–8 screens, each one benefit, in the order a new user cares: the main promise
   first, then the top features, then trust (ratings, privacy, "free"). One short headline per
   screen (≤ 6 words, a benefit, not a feature name), optionally a line under it.
2. **The screens.** Real app screens from the material (screenshots or screen recordings in the
   folders the user gave). Never invent UI the app does not have; if a screen is missing, say so.
3. **Brand.** Colors, fonts and logo from `brand.json` (skill `brand-kit`).

## Build in FigCraft

Check every command and its parameters with `app_commands` for the installed version first.

1. One frame per screenshot at the store's exact size (`frame.create` with `width`, `height`,
   `name`), side by side, the same layout in each: headline at the top, the device below it.
2. Device frame: a rounded rectangle (or a device frame the user gave) with the app screen placed
   inside (`file.import` or `file.placeImage` with `path`), screen corners rounded like the device.
3. Headline in the brand's heading font, large (≈ 90–110 px on 1320-wide frames), high contrast on
   the background; keep text away from the edges (≥ 60 px).
4. Make the iPhone set first, then the other sizes as copies of the frames, re-laid out (not
   stretched): iPad, Android phone. Then the Play feature graphic (1024 × 500): logo, app name,
   one line, no small text, nothing important near the edges.
5. Export each frame: `file.export` with `ids`, `format: "png"` and `path`. Store screenshots must
   have no transparency: every frame has a solid background fill.
6. Look at each one with `app_screenshot`, and once zoomed out: in the store they are shown small.

## App preview (optional)

15–30 s, real app footage, portrait at the reference's size, captions burned in, no device frame,
no price or "best" claims. Use the skill `promo-video` for the edit (FilmCraft or EffectCraft).

## Names

`<platform>_<device>_<nn>.png`, e.g. `appstore_iphone-6.9_01.png`, `play_phone_03.png`,
`play_feature-graphic.png`, `appstore_preview_iphone.mp4`. Localized sets get the language:
`appstore_iphone-6.9_de_01.png`.

## Checklist

- [ ] Exact pixel sizes; PNG or JPG; no transparency.
- [ ] Same layout, fonts and colors on every screen; the order tells one story.
- [ ] Headlines readable when the screenshot is shown small.
- [ ] Only real app UI; no other brands' devices or logos without permission.
- [ ] Feature graphic: no important content within 10% of the edges.

## At the end

A table: file, size, headline; and what material was missing.
