---
name: Coming-soon teaser, silhouette only (10 s)
category: Spec ad
description: A 10 s one-take teaser for the weeks before a launch, when the product must not be seen yet: light reveals only an edge, a detail and the silhouette, and the spot ends on the launch date. Built in EffectCraft and SoundCraft, in four aspect ratios.
skills: spec-ad, music-for-video, typography, social-formats
plan_first: false
---
Build a 10 s one-take teaser for `{{PRODUCT}}` by `{{BRAND}}` in EffectCraft, with its sound in SoundCraft: the product is never seen whole; light travels along an edge, slides across one detail and outlines the silhouette, and the end card gives the launch date. Use the spec-ad skill, with music-for-video, typography and social-formats.

## Inputs

- `{{PRODUCT}}` — the product being launched (required; it may stay unnamed on screen).
- `{{BRAND}}` — the brand (required).
- `{{LAUNCH_DATE}}` — the launch date, written as the brand writes it (required; from the material).
- `{{QUESTION}}` — the teaser's opening line, a short question (optional; default: written from the launch; leave it out for more mystery).
- `{{DETAIL}}` — the one detail the light slides across (optional; default: chosen from the model or the photos).
- `{{CTA}}` and `{{URL}}` — a sign-up or reminder line and its address (`{{URL}}` only from the material).
- `{{TONE}}` — three words (optional; default: dark, quiet, expectant).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; the accent is the color of the light.
- `{{LANGUAGE}}` — of the on-screen text (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — the product cut out (PNG with transparency) or a GLB model, used only in darkness and backlight (required).
  - `brand/` — the logo and the fonts.

## Deliverables

1. `brief.md` — the filled brief, the station table with frame numbers and the cue sheet.
2. `{{SLUG}}_teaser_10s_1920x1080.mp4` and the same teaser composed for `_1080x1920`, `_1080x1080` and `_1080x1350`.
3. `{{SLUG}}_teaser_10s_preview_960x540.mp4` — the half-size preview you reviewed.
4. A poster PNG per format, from the silhouette (f200).
5. The mix as WAV; the saved EffectCraft project and SoundCraft session.
6. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If the product cut-out or model or the launch date is missing, stop here and list what is needed.
2. Lay out the stations on the beat grid (below) and derive every frame number from the beats.
3. Build the 16:9 master in EffectCraft: the darkness, the light line, the backlit product, the text.
4. The sound in SoundCraft on the same grid, with a marker on every station.
5. Render the preview, review it against **Checks**, fix what fails.
6. Compose the other three formats each on its own, render all four and the posters, write `review.md`.

## Format

- 1920×1080 master, 30 fps, exactly 300 frames (10.0 s), 180° shutter, a 3D camera with depth of field.
- 90 BPM = 20 frames per beat, 15 beats.

## Stations

| # | Station | Beats | Frames | Seconds | What happens |
|---|---|---|---|---|---|
| 1 | Darkness | 4 | f0–79 | 0.0–2.67 | Almost black; a single thin line of light travels, the camera gliding alongside it from f0. `{{QUESTION}}` on f20. |
| 2 | Detail | 5 | f80–179 | 2.67–6.0 | Light slides across `{{DETAIL}}`, shallow focus; a soft smudge of light far away. |
| 3 | Silhouette ★ | 3 | f180–239 | 6.0–8.0 | The product in backlight, its outline only; the impact on f180. The hero frame. |
| 4 | Date | 3 | f240–299 | 8.0–10.0 | `{{LAUNCH_DATE}}` with a small logo, `{{CTA}}` and `{{URL}}`; the camera comes to rest on f299 only. |

The beats add up to 15 (4 + 5 + 3 + 3) and the frames to 300.

## Sound

- The same 90 BPM grid with a marker at every station.
- A low drone from f0; a heartbeat on every beat from f80; a riser f120–179 that stops on f180; the impact on f180; silence from f270 apart from the impact's tail.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## Craft rules

- The product is never clearly visible: never more than an edge, a detail in shallow focus or a backlit outline; no front light on it.
- One light color (`{{ACCENT_COLOR}}`) for the whole teaser, so a series of teasers looks like one.
- Less text is more mystery: at most the question, the date, the CTA and the address.
- The date exactly as in the material, written the way `{{LANGUAGE}}` writes dates.
- Each format is composed, not cropped: in 9:16 the silhouette in the upper half and the date larger, nothing in the bottom 20 %.

## Checks

- In no frame is the product clearly visible: look at every 10th frame of every format, brightened.
- The date compared with the material.
- The camera's velocity, measured frame by frame: never 0 before f299.
- The riser ends on f180; silence from f270.
- Text legible at phone size (a frame rendered 360 px wide).
- Measured loudness and true peak of the mix.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: format, length, file, poster, loudness.
