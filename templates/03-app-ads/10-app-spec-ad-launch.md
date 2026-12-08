---
name: One-take spec-ad app launch, real recordings (15 s)
category: App ads
description: A 15 s one-take launch spot for a new app or a major version that should look like a TV spot: a phone with real screen recordings floats through a 2.5D world built from the app's own colors, cards and icons, and the camera follows it without a cut. Built in EffectCraft and SoundCraft, in four aspect ratios.
skills: spec-ad, music-for-video, typography, social-formats
plan_first: false
---
Build a 15 s one-take spec ad for the launch of `{{PRODUCT}}` in EffectCraft, with its music in SoundCraft: the world is built from the app's own design (its colors, card shapes and icons as planes in depth), the phone with a real recording is in every station, and its screen changes as the camera travels. Use the spec-ad skill, with music-for-video, typography and social-formats.

## Inputs

- `{{PRODUCT}}` — the app or the version being launched (required).
- `{{BRAND}}` — the company (optional; default: the app's name).
- `{{AUDIENCE}}` — who the spot is for (optional; default: from the material).
- `{{KEY_MESSAGE}}` — the one thing the spot says (optional; default: from the material).
- `{{HOOK}}` — two to five words that open the spot (optional; default: written from the key message).
- `{{BENEFIT_1}}`, `{{BENEFIT_2}}`, `{{BENEFIT_3}}` — one per recording, at most five words each (optional; default: written from the recordings).
- `{{CTA}}` — the end card's call to action, with the stores the app is in only as the material states them (optional; default: a plain download line).
- `{{TONE}}` — three words (optional; default: from the brand); `{{AVOID}}` (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; a dark brand color for the phone frame.
- `{{MUSIC_STYLE}}` — the score (optional; default: energetic and clean, 120 BPM).
- `{{LANGUAGE}}` — of the on-screen text (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the app).
- Material in `{{MATERIAL_FOLDER}}`:
  - `video/` — three screen recordings of the strongest features, a clean status bar, demo data (required).
  - `ui/` — the app's icons and cards exported as separate PNG or SVG files, for the layers of the world (optional; without them the world is built from the brand's colors and simple card shapes).
  - `brand/` — the app icon (PNG with transparency), the fonts, and the official store badges if the end card should carry them.
  - `proof.txt` — facts the spot may state, each with its source.

## Deliverables

1. `brief.md` — the filled brief, the station table with frame numbers and the cue sheet.
2. `{{SLUG}}_spec-ad_15s_1920x1080.mp4` and the same spot composed for `_1080x1920`, `_1080x1080` and `_1080x1350`.
3. `{{SLUG}}_spec-ad_15s_preview_960x540.mp4` — the half-size preview you reviewed.
4. A poster PNG per format, from the hero frame (f195).
5. The mix as WAV and its stems; the saved EffectCraft project and SoundCraft session.
6. `review.md` — the checks below with their results.

## Work plan

1. Watch the recordings. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If there are not three recordings or no app icon, stop here and list what is needed: never draw UI the app does not have.
2. Mark each recording's in and out points; lay out the stations on the beat grid (below) and derive every frame number from the beats.
3. Build the 16:9 master in EffectCraft: the world from `ui/` or from brand shapes, the phone (a rounded rectangle in the dark brand color with the recording inside), the camera path, the text.
4. Score it in SoundCraft on the same grid, with a marker on every station.
5. Render the preview, review it against **Checks**, fix what fails.
6. Compose the other three formats each on its own, render all four and the posters, write `review.md`.

## Format

- 1920×1080 master, 30 fps, exactly 450 frames (15.0 s), 180° shutter, a 3D camera with depth of field, focus on the phone's plane.
- 120 BPM = 15 frames per beat, 30 beats.

## Stations

| # | Station | Beats | Frames | Seconds | What happens |
|---|---|---|---|---|---|
| 1 | Hook | 4 | f0–59 | 0.0–2.0 | The app's icons float at three depths; the camera passes through them from f0. `{{HOOK}}`. T1: a push into depth through the icons, f45–75, velocity peak near f60. |
| 2 | Feature 1 | 8 | f60–179 | 2.0–6.0 | The phone with the first recording, cards around it; `{{BENEFIT_1}}`. T2: a lateral whip, 2,600 px, f165–195, velocity peak near f180, a 2° roll; the phone travels with the camera and its screen changes mid-whip, hidden by the motion blur. |
| 3 | Feature 2 ★ | 8 | f180–299 | 6.0–10.0 | The second recording; the phone turns 15° toward the camera; the impact on f195; `{{BENEFIT_2}}`. The hero frame. |
| 4 | Feature 3 | 5 | f300–374 | 10.0–12.5 | The third recording; the camera rises (a tilt); `{{BENEFIT_3}}`. |
| 5 | End card | 5 | f375–449 | 12.5–15.0 | A pull back; the large icon on f390, `{{CTA}}` and the store badges from `brand/` on f405; the camera comes to rest on f449 only. |

The beats add up to 30 (4 + 8 + 8 + 5 + 5) and the frames to 450.

## Sound

- The same 120 BPM grid with a marker at every station; `{{MUSIC_STYLE}}`.
- A whoosh on the measured velocity peaks of T1 and T2 (at most 2 frames off); a drop-out of half a beat before the impact (f188–194); the impact on f195; a tick on every card that appears; the last chord rings out to f449.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## Craft rules

- The phone shows only real recordings, sharp in every station; never invented UI.
- The world comes from the app's own design language, so it looks like the inside of the app.
- Store names and badges only for stores the app is in, as the official files from `brand/`; facts only from `proof.txt`.
- Headlines in `{{HEADLINE_FONT}}`, body in `{{BODY_FONT}}`, one accent word per station.
- Each format is composed, not cropped: in 9:16 the phone larger, the text above it, nothing in the bottom 20 %.

## Checks

- The camera's velocity, measured frame by frame: never 0 before f449.
- Frames saved at every arrival, departure and velocity peak, looked at side by side; the screen change in T2 hidden in the blur.
- The phone's screen sharp in every station (frames zoomed in); every screen matches a recording.
- The whooshes within 2 frames of the measured peaks; the impact on f195.
- Text legible at phone size (a frame rendered 360 px wide); no fallback font.
- Measured loudness and true peak of the mix; every fact found in `proof.txt`.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: format, length, file, poster, measured peaks, whoosh offsets, loudness.
