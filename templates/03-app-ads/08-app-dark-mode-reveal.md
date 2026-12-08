---
name: Dark mode reveal (10 s, 9:16 + 1:1)
category: App ads
description: A 10 s video for an app that gets a dark mode or wants to feature it: a circular light-to-dark wipe across matching screens is the hook on its own. Built in EffectCraft with a SoundCraft click and bed, in 9:16 and 1:1.
skills: promo-video, music-for-video, social-formats
plan_first: false
---
Build a 10 s video in EffectCraft in which `{{PRODUCT}}` switches from light to dark before the viewer's eyes: a circular wipe from the toggle turns the screen and the background dark together, two more screens follow with wipes in alternating directions, and the outro stays dark. Use the promo-video skill for the edit, music-for-video for the sound and social-formats for the formats.

## Inputs

- `{{PRODUCT}}` — the app (required).
- `{{HOOK}}` — the opening line (optional; default: written from when people use dark mode).
- `{{BENEFIT}}` — the headline over the dark screens (optional; default: written from the material).
- `{{CTA}}` — the outro's line (optional; default: a plain update or download line).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`, with a light and a dark background color.
- `{{LANGUAGE}}` — of the text (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the app).
- Material in `{{MATERIAL_FOLDER}}`:
  - `light/` — three screens in light mode, screenshots or recordings (required).
  - `dark/` — the same three screens in dark mode, pixel for pixel the same layout: the same demo data and scroll position (required).
  - `brand/` — the app icon and the fonts.

## Deliverables

1. `brief.md` — the filled brief and the shot list.
2. `{{SLUG}}_dark-mode_10s_1080x1920.mp4` and `{{SLUG}}_dark-mode_10s_1080x1080.mp4`.
3. A poster PNG per format, from the middle of the first wipe.
4. The EffectCraft project; the sound WAV and the SoundCraft session.
5. `review.md` — the checks below with their results, and the source and license of every downloaded sound.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If a light screen has no matching dark one, stop here and list what is needed.
2. Line up each light and dark pair exactly (the same position and scale); check by toggling between them.
3. Build the 9:16 composition on the structure below, then the 1:1 as its own.
4. Sound on a 120 BPM grid: a toggle click (from a free-to-use sound library if the synth cannot make it) on the first frame of each wipe, a low hum as the dark falls.
5. Render, review against **Checks**, fix; write `review.md`.

## Structure

| Time | Frames | Part | What happens |
|---|---|---|---|
| 0.0–2.0 s | f0–59 | Light | The first screen in light mode in the phone, on the light background; `{{HOOK}}`. At 1.5 s a touch circle taps the toggle. |
| 2.0–3.0 s | f60–89 | Reveal | A circular wipe from the toggle across the whole frame, 12 frames (f60–71), ease-in-out: the background, the screen and the text turn dark together. |
| 3.0–8.0 s | f90–239 | Two more screens | The second screen (f90–164) and the third (f165–239), each with a wipe that runs dark → light → dark in the opposite direction; `{{BENEFIT}}`. |
| 8.0–10.0 s | f240–299 | Outro | Dark: the app icon, `{{CTA}}`. |

The parts add up to 10.0 s (2.0 + 1.0 + 5.0 + 2.0) and 300 frames; every cut falls on a beat of 120 BPM (15 frames).

## Craft rules

- The light and dark screens line up exactly: nothing jumps during a wipe.
- Text readable on both backgrounds: the text color inverts with the wipe.
- Only the app's real screens and demo data.
- Text in `{{HEADLINE_FONT}}` inside the safe band x 180–900, y 250–1420 in 9:16 (skill social-formats).
- Each format is composed on its own: in 1:1 the phone smaller, the text beside or above it.

## Checks

- Exactly 300 frames per format; the first wipe f60–71.
- Frames from the middle of every wipe, zoomed in: no element doubled or shifted between the light and dark halves.
- Text contrast checked on the light and the dark background.
- The click on the first frame of each wipe; no fallback font; text legible at phone size (a frame rendered 360 px wide).
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
