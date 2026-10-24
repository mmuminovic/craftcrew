---
schema_version: 1
iteration: 1
intent: initial
summary: New built-in skill `typography` (SKILL.md + reference.md) — roles, fonts with/without a brand, a check in every app, hierarchy, text over footage, captions, a check after export; added to BUILTIN
created_at: 2026-10-25T00:20:00+02:00
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - "SF Pro (named as an example in the brief) is left out on purpose: VectorCraft's `text.fontList {family: \"SF Pro\"}` errors (the macOS UI font isn't offered by name; docs/APPS.md › Fonts). The reference says so."
  - "The macOS fonts in the pairs were checked against VectorCraft 0.16.0's `text.fontList` on this Mac (headless `vectorcraft-cli run`, 2026-10-24): all present except `Avenir Next Rounded`, which I replaced with Avenir Next. Fonts only FigCraft bundles (Playfair Display, Lato, Poppins, Nunito Sans, Merriweather, Open Sans, Montserrat, Roboto) are marked 'FigCraft; else if installed or given by the user'. Other computers (e.g. a Linux server) will have a different list; the skill always lists fonts per app first."
  - "Image sizes reuse the type scale of skill `graphic-design` (so the two don't disagree) and add App Store 1320 × 2868; the video sizes and timings are a starting point (as the draft notes said), to be tuned with `social-formats`/`promo-video` in the later units."
  - "Only targeted tests run: `cargo test -p craftcrew-core skills` (7 passed) and `cargo test -p craftcrew --test skills` (2 passed). The full `cargo xtask ci` is left to stepnotch's check."
---

## What I did
- **`skills/typography/SKILL.md`** (64 lines): the frontmatter, with a description that says what the skill does and when to use it (358 chars). The steps:
  1. roles;
  2. fonts from `brand.json` (skill `brand-kit`), or a pair for the tone, said to be an assumption;
  3. a check in every app, using that app's own font list and exact names; add a font only where the app can and the user gave the file, otherwise the closest available one, said so;
  4. hierarchy per format;
  5. text over a picture or footage;
  6. captions;
  7. a check after export: the app's missing-fonts check, then `app_screenshot` or the exported file zoomed in on the text, comparing letter shapes (a, g, R, Q, figures) and spotting Inter or Source Sans 3 fallbacks, with the same font in every app of the campaign.

  The checklist from the brief follows, and **At the end** asks for a table "file → fonts (family, style, size per role) → app", plus what was assumed, replaced, or had no font choice (criterion 5).
- **`skills/typography/reference.md`:**
  - **Pairs by tone:** six tones, three pairs each, likely installed fonts first. Each pair says what it is good for and what to avoid.
  - **Image hierarchy:** 1080×1080, 1080×1350, 1080×1920, 1200×628 and App Store 1320×2868, with line height, line length and letter spacing for all caps.
  - **Video hierarchy:** 1080×1920, 1920×1080 and 1080×1080; about 7 words, 1.5 s + 0.3 s per word, in and out, weight over footage.
  - **Text over footage:** a panel at 60–80 %, a 2–4 px outline or soft shadow, contrast 4.5:1.
  - **Captions:** 1–2 lines of 32–42 characters above the bottom safe area (`social-formats`), the same style everywhere, karaoke highlighting only on request, burn-in vs sidecar.
  - **Per app:** a table copied from `docs/APPS.md` › Fonts (list, add, missing check, replace, set), plus the fallbacks to recognize.
  - **Licenses:** only installed fonts or fonts the user gave.
- **`crates/core/src/skills.rs`:** `typography` added to `BUILTIN` (both files through `include_str!`).
- **Checks:** no programs (ffmpeg, ImageMagick, fontconfig) and no downloads are mentioned. The only tool names are `app_commands` and `app_screenshot` (plus the official `list_fonts`), which the skills test accepts.
