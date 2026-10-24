---
schema_version: 1
iteration: 1
intent: initial
summary: promo-video gets a Fonts step checked in both EffectCraft and FilmCraft, text-over-footage rules (weight, panel/outline/shadow, no flicker) pointing to typography, styled captions after captions.import (captions.setStyle, burnCaptions), a zoomed fallback-font check and fonts per role in the summary; voice-over captions use the same captions font and style; music-for-video has no text and is unchanged
created_at: 2026-10-24T22:05:00+02:00
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - "The brief names FilmCraft `text.captions.style.font/size/color/background` and EffectCraft `text.sourceText.style`. Neither exists in the installed versions. I checked with `~/.craftcrew/bin/filmcraft/0.12.0/filmcraft-cli commands caption` and `describe captions.setStyle`, and with `effectcraft-cli` 0.16.0 `commands`, run headless with HOME in a temp folder; no app was launched. FilmCraft 0.12 styles a caption track with `captions.setStyle {track, font, size, color, background, backgroundColor, align, anchor, margin, lineSpacing, outline, outlineColor}`, as `docs/APPS.md` › Fonts says. `file.exportMedia` takes `burnCaptions`. EffectCraft sets text with `layer.newText`/`layer.setText {font, style, size, fill, stroke, strokeWidth, …}`. The skills use these names."
  - "Neither `typography` nor the apps say what `captions.setStyle` `size` means (pixels or points) or how `margin` maps to the platforms' bottom safe areas. The skill says 'scaled to the format' and 'a margin that clears the bottom safe area'. Worth a look in a running FilmCraft (`docs/SMOKE.md` › Fonts)."
  - "FilmCraft `graphics.fonts.used` may not cover caption tracks: caption fonts are checked on a zoomed frame of the render. That isn't verified in the app."
  - "Only `cargo test -p craftcrew-core skills` ran (8 passed); the full `cargo xtask ci` is left to stepnotch's check."
---

## What I did
- **`skills/promo-video/SKILL.md`**
  - **5. Fonts** (new, before Build), criterion 1:
    - follow `typography`;
    - video roles are headline, supporting line, CTA and captions, with at most two families;
    - fonts come from `brand.json` (`fonts.heading`, `body`, `captions`), else from a `typography` pair written into `script.md`;
    - each role is checked in **both** EffectCraft (`text.fonts {query}`, family and listed style) and FilmCraft (`fonts.list`, family; captions draw SemiBold), using the name each app accepts (`fonts.<role>.apps.<app>`);
    - if a font is missing in one app, the fallback is used in both.
  - **6. Text on screen**, criterion 2:
    - words, time on screen and sizes come from the `typography` reference › Hierarchy for video; the old "~7 words / ~1.5 s" numbers were removed because they are in `typography`;
    - Regular or heavier over footage, with a panel, outline or shadow (EffectCraft: a shape layer, `stroke`/`strokeWidth`, or a shadow effect), pointing to `typography` › Text over footage;
    - text enters and leaves the same way every time and doesn't flicker.
  - **7. Captions:** the `captions` font, one style for the whole video, 1–2 lines, above the bottom safe area, pointing to `typography` › Captions.
  - **Build › FilmCraft**, criterion 3:
    - right after `captions.import`, `captions.setStyle` with `font`, `size`, `color`, a `background`/`backgroundColor` band or an `outline`/`outlineColor`, `anchor: "bottom"` and `margin`;
    - the same style in every sequence;
    - `file.exportMedia` with `burnCaptions: true`.
  - **Check**, criterion 5:
    - no fallback font: EffectCraft `file.findMissing {what: "fonts"}`, FilmCraft `graphics.fonts.used`, and zoomed frames from the render with text and with captions (`typography` step 7);
    - text over footage on a panel, outline or shadow;
    - captions the same in every cut and format.
  - **At the end:** fonts per role (family and style), and any fallback used and in which app.
- **`skills/voice-over/SKILL.md`**, criterion 4:
  - FilmCraft captions are styled with `captions.setStyle` as in `promo-video`, with the `captions` font (`fonts.captions.apps.filmcraft`, or `typography`'s choice), the same for the whole cut, and `burnCaptions: true`;
  - EffectCraft caption text layers all use the same `captions` font and style;
  - the checklist and the summary name the captions' font.
- **`skills/music-for-video`:** checked; it has no text on screen, so it is unchanged.
- `cargo test -p craftcrew-core skills`: 8 passed.
