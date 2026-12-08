---
name: app-store-assets
description: For App Store and Google Play screenshots, the Play feature graphic, an app preview video or launch assets for an iOS or Android app - the sizes, a consistent set with device frames and benefit headlines, made in FigCraft and exported without transparency.
---

# App store assets

The sizes are in [reference.md](reference.md) (as of 2026-10). App Store Connect and Play Console
say what they accept today: if the user gives other sizes, theirs win; say which ones you used.

## Plan the set

1. **The story.** 5–8 screens, each one benefit, in the order a new user cares: the main promise
   first, then the top features, then trust (ratings, privacy, "free"). One short headline per
   screen (≤ 6 words, a benefit, not a feature name), optionally a line under it. Write them with
   the skill `copywriting`: in the store's language, specific, free of generated-sounding phrases.
2. **The screens.** Real app screens from the material (screenshots or screen recordings in the
   folders the user gave). Never invent UI the app does not have; if a screen is missing, say so.
   No screens in the material and this message may ask: ask in the quick quiz as a `files`
   question (`why`: "store screenshots must show the real app"), with the store listing link as
   a `text` question (shared rules: skill `craftcrew-basics` › Material, references and quick
   questions). Without them, the screenshots already on the app's store page or website may be
   downloaded with `fetch_file` when it is the user's own app; a device frame or a background
   from free stock is fine, the UI never is.
3. **Brand.** Colors, fonts and logo from `brand.json` (skill `brand-kit`).
4. **Fonts**, before any text. Follow the skill `typography`: fonts from
   `brand.json` (the name in `fonts.<role>.apps.<app>`), else a pair from its reference; check
   the font in this app with the list command from `docs/APPS.md` › Fonts (`typography`, reference
   › Per app). Headlines in
   `fonts.heading`, the line under them in `fonts.body`; ratings, prices and other figures in
   tabular figures when the font has them (FigCraft `text.fonts {family, features: true}` lists
   `tnum`).

## Build in FigCraft

Check every command and its parameters with `app_commands` for the installed version first.

1. One frame per screenshot at the store's exact size (`frame.create` with `width`, `height`,
   `name`), side by side, the same layout in each: headline at the top, the device below it.
2. Device frame: a rounded rectangle (or a device frame the user gave) with the app screen placed
   inside (`file.import` or `file.placeImage` with `path`), screen corners rounded like the device.
3. Headline in the heading font, sized from the `typography` reference (› Hierarchy for images,
   App Store row; other sizes in proportion), high contrast on the background; keep text away from
   the edges (≥ 60 px).
4. Make the iPhone set first, then the other sizes as copies of the frames, re-laid out (not
   stretched): iPad, Android phone. Then the Play feature graphic (1024 × 500): logo, app name,
   one line, no small text, nothing important near the edges.
5. Export the set in one call: name each frame as its file (› Names), give the frames their export
   setting once (`export.add` with `ids` and `setting`: `format: "png"`, `size: "1x"`,
   `colorProfile: "srgb"`), then `file.exportLayers` with `dir` writes them all; one frame alone:
   `file.export` with `ids`, `format: "png"` and `path`. Store screenshots must have no
   transparency: every frame has a solid background fill.
6. Look at each one with `app_screenshot`, and once zoomed out: in the store they are shown small.
   Then the fonts: `text.missingFonts {}` must list nothing, and a zoomed `app_screenshot` of a
   headline shows the planned letter shapes (`typography`, step 7). A fallback font is an error:
   fix it before handing over.

## The listing's text

When the user asks for the listing itself, or for "launch assets" without saying which: the name,
subtitle or short description, keywords, description, What's New and the line on every
screenshot, each counted against Apple's and Google's limits, with what gets a listing rejected,
are in [listing.md](listing.md). Deliver them as `listing.md` in the session's folder, and take
the screenshot headlines of step 1 from its table (one message per screenshot).

## App preview (optional)

15–30 s, real app footage, portrait at the reference's size, captions burned in, no device frame,
no price or "best" claims. Use the skill `promo-video` for the edit (FilmCraft or EffectCraft).

## Names

`<platform>_<device>_<nn>.png`, e.g. `appstore_iphone-6.9_01.png`, `play_phone_03.png`,
`play_feature-graphic.png`, `appstore_preview_iphone.mp4`. Localized sets get the language:
`appstore_iphone-6.9_de_01.png`.

## Checklist

- [ ] Exact pixel sizes; PNG or JPG; no transparency (`image_info` on the folder: `width`,
      `height`, `format` and `alpha: false` for every screenshot).
- [ ] Same layout, fonts and colors on every screen; the order tells one story.
- [ ] Headlines readable when the screenshot is shown small.
- [ ] No fallback font: every text is in the planned font (checked in the app and on the export).
- [ ] Type hierarchy readable at phone size (sizes from `typography`, reference › Hierarchy for
      images).
- [ ] Only real app UI; no other brands' devices or logos without permission.
- [ ] Feature graphic: no important content within 10% of the edges.
- [ ] Listing text, when made: every field counted within its limit and free of what the stores
      reject (listing.md › Checks).

## At the end

A table: file, size, headline, fonts (family, style per role); what material was missing, and
any font you replaced with another.
