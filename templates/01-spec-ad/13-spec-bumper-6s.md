---
name: 6 s bumper from one world (16:9, 9:16, 1:1, 4:5)
category: Spec ad
description: An exact 6 s one-take bumper for a YouTube bumper slot, non-skippable pre-roll or Stories: its own small station table (hook, reveal, end card), not the first 6 s of a longer spot. Built in EffectCraft and SoundCraft, in four aspect ratios.
skills: spec-ad, music-for-video, typography, social-formats
plan_first: false
---
Build a one-take bumper of exactly 6.0 s for `{{PRODUCT}}` by `{{BRAND}}` in EffectCraft, with its sound in SoundCraft: a hook in motion from the first frame, the product's reveal, and an end card with the logo for two full seconds. When the session folder already holds a longer spot for this product, reuse its world, fonts and music motif with a new station table. Use the spec-ad skill, with music-for-video, typography and social-formats.

## Inputs

- `{{PRODUCT}}` — the product as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{KEY_MESSAGE}}` — the one idea of the bumper (optional; default: the product's main benefit from the material).
- `{{HOOK}}` — at most three words (optional; default: written from the key message).
- `{{CTA}}` — the end card's call to action, at most three words (optional; default: written from the material).
- `{{TONE}}` — three words (optional; default: from the brand).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`, or from the longer spot.
- `{{LANGUAGE}}` — of the on-screen text (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — the product cut out (PNG with transparency) or a GLB model (required).
  - `brand/` — the logo and the fonts.
  - A longer spot's EffectCraft project and SoundCraft session, if one exists.

## Deliverables

1. `brief.md` — the filled brief, the station table with frame numbers and the cue sheet.
2. `{{SLUG}}_spec-ad_6s_1920x1080.mp4` and the same bumper composed for `_1080x1920`, `_1080x1080` and `_1080x1350`.
3. `{{SLUG}}_spec-ad_6s_preview_960x540.mp4` — the half-size preview you reviewed.
4. A poster PNG per format, from the reveal (f60).
5. The mix as WAV; the saved EffectCraft project and SoundCraft session.
6. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If the product cut-out or model is missing, stop here and list what is needed.
2. Lay out the stations on the beat grid (below) and derive every frame number from the beats.
3. Build the 16:9 master in EffectCraft, reusing the longer spot's world and fonts when there is one.
4. The sound in SoundCraft on the same grid: the longer spot's motif shortened to fit, never chopped, or a short new one.
5. Render the preview, review it against **Checks**, fix what fails.
6. Compose the other three formats each on its own, render all four and the posters, write `review.md`.

## Format

- 1920×1080 master, 30 fps, exactly 180 frames (6.0 s), 180° shutter, a 3D camera with depth of field.
- 120 BPM = 15 frames per beat, 12 beats.

## Stations

| # | Station | Beats | Frames | Seconds | What happens |
|---|---|---|---|---|---|
| 1 | Hook | 3 | f0–44 | 0.0–1.5 | The camera in motion from f0; `{{HOOK}}` on f0. A push into depth f30–60, velocity peak near f45. |
| 2 | Reveal ★ | 5 | f45–119 | 1.5–4.0 | The product lands on f45, a light sweep f60–90; the product name on f60. The hero frame. |
| 3 | End card | 4 | f120–179 | 4.0–6.0 | The logo on f120, on screen for the full 2.0 s; `{{CTA}}` on f135; the camera comes to rest on f179 only. |

The beats add up to 12 (3 + 5 + 4) and the frames to 180.

## Sound

- The same 120 BPM grid; a hit on f0; a whoosh on the measured velocity peak of the push (at most 2 frames off); the impact on f45; the last chord rings out to f179.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## Craft rules

- One idea, one reveal: no proof station, no second message.
- The product, with its brand on it, visible before 2 s; the logo on screen for 2.0 s at the end.
- At most nine words on screen in total (hook, name, CTA); every line readable for 0.3 s per word plus 0.5 s.
- The product and the logo are real assets placed in the app, never generated.
- Each format is composed, not cropped: in 9:16 the product in the upper third, nothing in the bottom 20 %.

## Checks

- Exactly 180 frames in every format (read the frame count of each render).
- The product on screen by f45 and the logo from f120 to f179.
- The camera's velocity, measured frame by frame: never 0 before f179; the whoosh within 2 frames of the measured peak.
- Text legible at phone size (a frame rendered 360 px wide).
- Measured loudness and true peak of the mix.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: format, length, frames, file, poster, loudness.
