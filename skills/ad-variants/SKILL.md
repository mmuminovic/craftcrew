---
name: ad-variants
description: Make A/B test variants of an ad from one master, each changing one thing (headline, CTA, color, visual or layout), named consistently and listed in variants.csv with the hypothesis behind each. Use it when the user asks for ad variants, A/B or split tests, several versions of a creative, or options to test.
---

# Ad variants

A test only teaches something when each variant differs from the control in **one** thing.

## Plan

1. **The control.** The master ad (the user's, or one you make first with the skills `ad-creative`,
   `graphic-design` and `social-formats`). It is variant `a`.
2. **What to test**, one variable per variant, most likely to matter first:
   1. the **headline / hook** (the promise, the angle: benefit, pain, social proof, curiosity); for
      a video, the first 3 s: the same body with 2–3 hooks of different types from the
      hooks.md of the skill `promo-video`; the hook is the variable that moves results most;
   2. the **visual** (product shot vs. person using it vs. UI screen);
   3. the **CTA** (wording: "Download free" vs. "Try it today"; not color alone);
   4. the **layout** (text top vs. bottom, big number vs. headline);
   5. the **color** of the background or CTA (within the brand palette).
   Usually 3–5 variants. A new headline means a new *reason* (another angle from `ad-creative`),
   not the same promise in other words; every new headline and CTA passes the checks of the skill
   `copywriting`. Write each one's hypothesis so a result can prove it
   wrong: the metric, what it is compared with, and the direction: "Beats `a` on click-through
   among people who already have the problem", not "will resonate".
3. **Same everything else:** size, logo, brand colors and fonts, image quality, copy length within
   a few words.
4. **Fonts**, before any text. Follow the skill `typography`: fonts from
   `brand.json` (the name in `fonts.<role>.apps.<app>`), else a pair from its reference; check
   the font in this app with the list command from `docs/APPS.md` › Fonts (`typography`, reference
   › Per app). The font is the same in
   every variant, unless the font is the one thing a variant tests (then `variants.csv` says
   `font` and both names).
5. **How they will be tested** (say it in the summary): on Meta one concept is one ad set with
   3–10 ads, and each concept gets about 3–5 × the target cost per sale or lead before it is
   judged (skill `campaign-plan` › Paid media). Variants of one variable fine-tune a concept that
   works; a new concept needs genuinely different creative (another creator, angle or style).
6. **Cheap first. Test an untested angle with a simple static before spending on a polished
   version or a video; make the polished one for the angle that won.

## Build

Check every command and its parameters with `app_commands` for the installed version first.

- **FigCraft** (layouts, text, UI): make the master a component (find the commands with
  `app_commands`, filter `"component variant"`), place one instance per variant in its own frame and
  override only the tested part (text, image fill, color). One frame per variant and size; export
  each with `file.export` (`ids`, `format`, `path`).
- **PhotoCraft** (photo ads): one document, a layer group per variable; for each variant show
  the layers it needs and save a copy (`app.save` with `path`); or one document per variant from
  the master.
- **Several sizes** (feed, story): every variant in every size, re-laid out as in `social-formats`.
- **Check the fonts** of every exported variant: the app's missing-fonts check (FigCraft
  `text.missingFonts {}`, PhotoCraft the `warnings` of `type.*` and of saving), then a zoomed
  `app_screenshot` of the text (`typography`, step 7). A fallback font is an error, and it would
  also be a second difference from `a`: fix it before handing over.

## Names and manifest

- `<campaign>_<platform>-<placement>_<variant>_<w>x<h>.<ext>`, variants `a` (control), `b`, `c`…:
  `spring_instagram-feed_b_1080x1350.png`.
- `variants.csv` in the session's folder:

  ```csv
  variant,file,changes,value,hypothesis
  a,spring_instagram-feed_a_1080x1350.png,control,"Plan your day in 2 minutes",
  b,spring_instagram-feed_b_1080x1350.png,headline,"Never miss a prayer again","pain-led beats benefit-led for lapsed users"
  ```

## Checklist

- [ ] Each variant differs from `a` in exactly one thing (compare them side by side with
      `app_screenshot`).
- [ ] Every variant on-brand, readable at phone size, inside the safe zones, checked with the skill
      `graphic-design`.
- [ ] No fallback font: every text is in the planned font (checked in the app and on the export).
- [ ] Type hierarchy readable at phone size (sizes from `typography`, reference › Hierarchy for
      images).
- [ ] Every hypothesis names a metric, the comparison and the direction.
- [ ] Every variant in every requested size.
- [ ] `variants.csv` lists every file.

## At the end

The variants in a short table (variant, what changes, hypothesis, fonts: family and style per
role) and which one you would test first against the control, and why. Say any font you replaced
with another. Judge a variant only after about 1,000 impressions.

Parts adapted from marketingskills by Corey Haines (MIT; the license is in NOTICE.md next to
this file).
