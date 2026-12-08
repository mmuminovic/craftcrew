---
name: Before / after split screen, the old way vs. the app (15 s)
category: App ads
description: A 15 s split-screen ad for an app that replaces a mess (notes, spreadsheets, several apps, forgotten deadlines): the old way and the app do the same task side by side, so the difference shows without words. Built in EffectCraft with SoundCraft sound, in 9:16 and 1:1.
skills: promo-video, music-for-video, social-formats
plan_first: false
---
Build a 15 s split-screen ad for `{{PRODUCT}}` in EffectCraft: one half shows the old way (`{{OLD_WAY}}`) struggling with a task, the other half shows the app finishing the same task in a few taps; then the old half folds away and the app takes the whole frame. Use the promo-video skill for the edit, music-for-video for the sound and social-formats for the formats.

## Inputs

- `{{PRODUCT}}` — the app (required).
- `{{OLD_WAY}}` — what the app replaces, described plainly (required).
- `{{TASK}}` — the one task both halves do (optional; default: chosen from the recording).
- `{{HOOK}}` — a short opening line (optional; default: written from the comparison).
- `{{KEY_MESSAGE}}` — the line once the app has the whole frame (optional; default: from the material).
- `{{CTA}}` — the outro's line (optional; default: a plain download line).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{LANGUAGE}}` — of the text (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the app).
- Material in `{{MATERIAL_FOLDER}}`:
  - `video/` — a screen recording of the app doing `{{TASK}}`, a clean status bar, demo data (required).
  - `before/` — real footage or photos of the old way (optional; without them the old way is built as a stylised illustration).
  - `timings.txt` — measured times for the task both ways, with how they were measured (optional; no timer on screen without it).
  - `brand/` — the app icon and the fonts.

## Deliverables

1. `brief.md` — the filled brief and the shot list for both halves, with in and out points.
2. `{{SLUG}}_before-after_15s_1080x1920.mp4` (top and bottom) and `{{SLUG}}_before-after_15s_1080x1080.mp4` (left and right).
3. A poster PNG per format, from the middle of the wipe.
4. The EffectCraft project; the mix WAV and the SoundCraft session.
5. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If there is no recording of the app doing the task, stop here and list what is needed.
2. The old way: footage or photos from `before/`, or a stylised illustration built in EffectCraft from shapes (notes, a generic grid, message bubbles with unreadable marks), clearly a drawing, never another app's UI.
3. Cut the app half into three rounds that match the old half's rounds; build both formats as their own compositions.
4. Sound in SoundCraft (skill music-for-video) on a 120 BPM grid.
5. Render, review against **Checks**, fix; write `review.md`.

## Structure

| Time | Frames | Part | What happens |
|---|---|---|---|
| 0.0–1.5 s | f0–44 | Hook | The split already moving; labels "Before" and "After" (or the old way's name and `{{PRODUCT}}`); `{{HOOK}}`. |
| 1.5–9.0 s | f45–269 | Three rounds | The same step of `{{TASK}}` in both halves, three rounds of 2.5 s (f45, f120, f195): the old half drags and stalls, the app half is done in a tap, with a punch-in on the result. |
| 9.0–12.0 s | f270–359 | The fold | The old half wipes away and the app takes the whole frame; `{{KEY_MESSAGE}}`. |
| 12.0–15.0 s | f360–449 | Outro | The app icon, `{{CTA}}`. |

The parts add up to 15.0 s (1.5 + 7.5 + 3.0 + 3.0) and 450 frames; every cut falls on a beat of 120 BPM (15 frames).

## Sound

- The old half: dissonant ticks; the app half: a clean pluck; on the wipe, a whoosh and a resolving chord; music and effects on their own stems.
- Mix to about −14 LUFS; the ad must work muted.

## Craft rules

- A fair comparison: the same task and the same amount of data in both halves; the app's half shows its real speed, never sped up beyond what the recording shows unless the old half is sped up the same.
- A timer only from `timings.txt`, with the measured times.
- No other company's app, logo or product in the old half; generic shapes and objects only.
- Text in `{{HEADLINE_FONT}}` inside the safe band x 180–900, y 250–1420 in 9:16 (skill social-formats); in 1:1 a label at the top of each half.
- Each format is composed on its own: 9:16 splits top and bottom, 1:1 splits left and right.

## Checks

- Exactly 450 frames per format; the rounds start on f45, f120 and f195 in both halves.
- Both halves of each round show the same step (frames from each round side by side).
- No third-party UI or logo in any frame; any timer matches `timings.txt`.
- Text inside the safe band and legible at phone size (a frame rendered 360 px wide); no fallback font.
- Muted, the difference is clear from the frames alone (frames at 2, 5, 8 and 11 s).
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
