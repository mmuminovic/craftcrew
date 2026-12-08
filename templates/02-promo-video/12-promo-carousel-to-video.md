---
name: Carousel to video (12–20 s, 4:5 feed + 9:16)
category: Promo video
description: Turns a carousel (the user's, or one made first with the carousel skill) into a 12–20 s video for the feed and for Reels, animated layer by layer in EffectCraft with moving transitions, never a slideshow; music from SoundCraft.
skills: carousel, promo-video, music-for-video, social-formats, typography
plan_first: false
---
Turn the carousel for `{{BRAND}}` into a 12–20 s video in EffectCraft: every slide broken into its layers and animated, every transition a movement, the first slide in motion from frame 1, in 4:5 for the feed and re-laid out in 9:16 for Reels, over music made in SoundCraft. If there is no carousel yet, make it first in FigCraft with the carousel skill on `{{TOPIC}}`. Use the promo-video skill with music-for-video, social-formats and typography.

## Inputs

- `{{BRAND}}` — the brand (required).
- `{{TOPIC}}` — the carousel's subject (required only when there is no carousel yet).
- `{{CTA}}` and `{{URL}}` — the last slide's call to action and address (default: as on the carousel).
- `{{TONE}}` — three words (optional; default: from the brand).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or the carousel's file.
- `{{LANGUAGE}}` — of the text (default: the carousel's).
- `{{SLUG}}` — the short name every file starts with (default: from the topic).
- Material in `{{MATERIAL_FOLDER}}`:
  - `carousel/` — the slides as PNGs at 1080×1350 and the FigCraft source file, so the layers can move separately.
  - `brand/` — the logo and the fonts.

## Deliverables

1. `brief.md` — the filled brief, the hook candidates (slides) with scores, the slide order with each slide's frames and its transition, the length.
2. `{{SLUG}}_instagram-feed_<length>s_1080x1350.mp4` and `{{SLUG}}_instagram-reel_<length>s_1080x1920.mp4`, `<length>` the length in whole seconds.
3. When the carousel was made here: its PNGs and FigCraft file.
4. A half-size preview of the 4:5 cut, a poster PNG per file, the music as WAV, the saved EffectCraft project and SoundCraft session.
5. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. No carousel and no `{{TOPIC}}`: stop here and list what is needed.
2. No carousel yet: make it in FigCraft with the carousel skill, then continue from it.
3. Separate every slide into layers (headline, image, icon, number): from the FigCraft file, or, with PNGs only, rebuild the text in EffectCraft in the brand's fonts and cut the images out in PhotoCraft.
4. Score every slide as a hook as the promo-video skill does; if a later slide hooks better, it goes first. Set each slide's length (below) and check that the sum is 12–20 s.
5. Build the 4:5 composition in EffectCraft; make the music in SoundCraft on the grid; place it.
6. Render the preview, review against **Checks**, fix. Re-lay out the 9:16 composition for the height, render both, write `review.md`.

## Format

- 1080×1350 and 1080×1920, 30 fps; the length is the sum of the slides, 360–600 frames (12–20 s).
- 120 BPM = 15 frames per beat; every slide length is a whole number of beats.

## Timing

- Each slide 45–75 frames (1.5–2.5 s, 3–5 beats); the payoff slide 90 frames (3.0 s, 6 beats); the last slide (CTA) at least 60 frames.
- With n slides, the length is between 45 × (n − 1) + 90 and 75 × (n − 1) + 90 frames: six slides give 315–465 frames, so six slides at 1.5 s fall short of 12 s and need longer holds. Outside 360–600, change the holds within their range or drop the weakest slide.
- A "2/6" counter in a corner as a re-hook.

## Sound

- A whoosh on every transition, a pop on numbers, the peak on the last slide; no tail past the last frame.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## Craft rules

- Never a slideshow: each layer has its own entrance (headline, then image, then number), and the transition between slides is a movement (a push with motion blur, a match cut on a shared shape, a zoom-through an element), never a fade.
- Something moves in every frame (a slow drift on the image layer) while the text holds still to be read.
- The first slide is already moving on f0 and its headline is readable by f15.
- The 9:16 is re-laid out for the height, not a cropped 4:5; text inside the safe band of the skill social-formats.
- The carousel's words are kept as written; facts only as the carousel or the material states them.

## Checks

- The length is the sum in `brief.md`, 360–600 frames, the same in both exports.
- Every slide boundary on a beat (frame numbers divisible by 15).
- The slideshow test on six frames across the video: each looks different, none is a static slide.
- No fallback font; text readable at phone size; nothing outside the safe band in 9:16.
- Measured loudness and true peak.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: format, file, frames, slides, poster, loudness.
