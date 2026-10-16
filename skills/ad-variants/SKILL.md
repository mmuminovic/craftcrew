---
name: ad-variants
description: Make A/B test variants of an ad from one master, each changing one thing (headline, CTA, color, visual or layout), named consistently and listed in variants.csv with the hypothesis behind each. Use it when the user asks for ad variants, A/B or split tests, several versions of a creative, or options to test.
---

# Ad variants

A test only teaches something when each variant differs from the control in **one** thing.

## Plan

1. **The control.** The master ad (the user's, or one you make first with the skills `brand-kit`
   and `social-formats`). It is variant `a`.
2. **What to test**, one variable per variant, most likely to matter first:
   1. the **headline / hook** (the promise, the angle: benefit, pain, social proof, curiosity);
   2. the **visual** (product shot vs. person using it vs. UI screen);
   3. the **CTA** (wording: "Download free" vs. "Try it today"; not color alone);
   4. the **layout** (text top vs. bottom, big number vs. headline);
   5. the **color** of the background or CTA (within the brand palette).
   Usually 3–5 variants. Write each one's hypothesis: "A pain-led headline gets more clicks from
   people who already have the problem."
3. **Same everything else:** size, logo, brand colors and fonts, image quality, copy length within
   a few words.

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
- [ ] Every variant on-brand, readable at phone size, inside the safe zones.
- [ ] Every variant in every requested size.
- [ ] `variants.csv` lists every file.

## At the end

The variants in a short table (variant, what changes, hypothesis) and which one you would test
first against the control, and why.
