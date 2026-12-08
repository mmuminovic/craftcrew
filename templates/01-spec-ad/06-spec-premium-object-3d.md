---
name: Premium object with a 3D model (30 s, one-take)
category: Spec ad
description: A 30 s one-take spot for a product whose form is the story (a vehicle, an e-bike, a watch, furniture): details in the dark first, the whole form at 15 s, then its specifications. Built from a real 3D model in EffectCraft, with music in SoundCraft, in four aspect ratios.
skills: spec-ad, product-3d, music-for-video, typography, social-formats
plan_first: false
---
Build a 30 s one-take spec ad for `{{PRODUCT}}` by `{{BRAND}}` in EffectCraft from its 3D model, with its music in SoundCraft: light finds the object's edges and details in the dark, a pull back reveals the whole form at 15 s, and three specifications follow. Use the spec-ad skill, with product-3d for the model, music-for-video, typography and social-formats.

## Inputs

- `{{PRODUCT}}` — the object, as the brand calls it (required).
- `{{BRAND}}` — the brand (required).
- `{{AUDIENCE}}` — who the spot is for (optional; default: from the brand).
- `{{KEY_MESSAGE}}` — the one thing the spot says (optional; default: from the material).
- `{{HOOK}}` — two to four words that open the spot (optional; default: written from the key message).
- `{{DETAIL_1}}`, `{{DETAIL_2}}` — the two details the spot dwells on, in order (optional; default: chosen from the model and the photos).
- `{{MATERIAL_FINISH}}` — the material shown in the light sweep of the second detail (optional; default: from `photos/`).
- `{{CTA}}` and `{{URL}}` — the end card's call to action and address (`{{URL}}` only from the material).
- `{{TONE}}` — three words (optional; default: from the brand); `{{AVOID}}` (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{MUSIC_STYLE}}` — the score (optional; default: energetic electronic).
- `{{LANGUAGE}}` — of the on-screen text (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `3d/` — the object as GLB, or as STEP or STL to be converted with the product-3d skill (required).
  - `photos/` — reference photos of the real object for colors and materials (required to judge the model).
  - `brand/` — the logo and the fonts.
  - `specs.txt` — the exact specifications, each with its source and unit.

## Deliverables

1. `brief.md` — the filled brief, the station table with frame numbers, the cue sheet, and three renders of the model (front, three-quarter, detail) set next to the reference photos.
2. `{{SLUG}}_spec-ad_30s_1920x1080.mp4` and the same spot composed for `_1080x1920`, `_1080x1080` and `_1080x1350`.
3. `{{SLUG}}_spec-ad_30s_preview_960x540.mp4` — the half-size preview you reviewed.
4. A poster PNG per format, from the hero frame (f450).
5. The mix as WAV and its stems; the GLB used; the saved EffectCraft project and SoundCraft session.
6. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If there is no model file, stop here and list what is needed: never model the object from guesses for a spot.
2. With a STEP or STL file, convert it to GLB with the product-3d skill, with materials matched to `photos/`. Render the model from three angles and compare it to the photos; fix proportions and materials until they match.
3. Lay out the stations on the beat grid (below) and derive every frame number from the beats.
4. Build the 16:9 master in EffectCraft with the model (Advanced 3D), the lights, the camera path and the text.
5. Score it in SoundCraft on the same grid, with a marker on every station.
6. Render the preview, review it against **Checks**, fix what fails.
7. Compose the other three formats each on its own, render all four and the posters, write `review.md`.

## Format

- 1920×1080 master, 30 fps, exactly 900 frames (30.0 s), 180° shutter, Advanced 3D with the model lit in the scene, a camera with depth of field.
- 120 BPM = 15 frames per beat, 60 beats.

## Stations

| # | Station | Beats | Frames | Seconds | What happens |
|---|---|---|---|---|---|
| 1 | Hook | 6 | f0–89 | 0.0–3.0 | Darkness; a single line of light slides along an edge of the form. `{{HOOK}}`. |
| 2 | Silhouette | 8 | f90–209 | 3.0–7.0 | Only the rim of the form in backlight; the camera moves laterally (speed). |
| 3 | Detail 1 | 8 | f210–329 | 7.0–11.0 | `{{DETAIL_1}}` close up, shallow focus. |
| 4 | Detail 2 | 8 | f330–449 | 11.0–15.0 | `{{DETAIL_2}}`, `{{MATERIAL_FINISH}}` in a light sweep. |
| 5 | Full form ★ | 12 | f450–629 | 15.0–21.0 | A pull back reveals the whole object on f450 with the impact; the model turns 20° slowly across the station. The hero frame. |
| 6 | Specifications | 10 | f630–779 | 21.0–26.0 | Three figures from `specs.txt`, one every two beats (f630, f660, f690), counting up to their value in tabular figures, with their units. |
| 7 | End card | 8 | f780–899 | 26.0–30.0 | The logo on f795, `{{CTA}}` and `{{URL}}` on f825; the camera comes to rest on f899 only. |

The beats add up to 60 (6 + 8 + 8 + 8 + 12 + 10 + 8) and the frames to 900.

Camera: between stations 1 to 4, lateral whips of 120–160 px per frame with light streaks as their content, never empty space; roll up to 3° on a whip, back to 0 on arrival. The 4→5 transition is a pull back (the bigger picture).

## Sound

- The same 120 BPM grid with a marker at every station; `{{MUSIC_STYLE}}`.
- A whoosh on every measured velocity peak (at most 2 frames off); a sub-bass rumble under station 2; half a beat of silence before the reveal (f443–449); the impact and the full arrangement on f450; a tick on each figure; a final hit on f795 and a tail to f899.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## Craft rules

- Hold back the whole form until f450: before it, never more than an edge, a rim or a detail.
- Motion blur on the whips gives one smooth streak, never stepped copies; raise the sample count where it steps.
- The model's proportions, colors and materials match `photos/`; the logo on the object is the real one.
- Every figure exactly as in `specs.txt`, with its unit; no figure without a source.
- Headlines in `{{HEADLINE_FONT}}`, figures in tabular figures, body in `{{BODY_FONT}}`.
- Each format is composed, not cropped: in 9:16 the object in the upper third, the specifications stacked one under another, nothing in the bottom 20 %.

## Checks

- The model renders next to `photos/`: proportions and colors match.
- The camera's velocity, measured frame by frame: never 0 before f899.
- The fastest whip's frame in the final, zoomed in: one smooth streak.
- Nothing of the whole form visible before f450 (frames every 10 frames up to f449).
- The whooshes within 2 frames of the measured peaks; silence on f443–449; the impact on f450.
- Every figure matches `specs.txt`; text legible at phone size (a frame rendered 360 px wide).
- Measured loudness and true peak of the mix.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: format, length, file, poster, measured peaks, whoosh offsets, loudness.
