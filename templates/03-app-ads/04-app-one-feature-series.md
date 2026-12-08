---
name: One feature in 15 s, weekly series template (9:16)
category: App ads
description: A reusable "one feature in 15 s" video template for an app and its first episode, built in EffectCraft with a 15 s music motif from SoundCraft: the same frame, phone and sound every week, new content each episode, for organic posts and Stories.
skills: promo-video, music-for-video, social-formats
plan_first: false
---
Build a "one feature in 15 s" series template for `{{PRODUCT}}` in EffectCraft and its first episode, about `{{FEATURE}}`: a problem from everyday life, the feature as the answer, three steps in the app, the result and the outro. The phone, fonts, colors, motion and music stay the same in every episode; only the recording, the problem, the steps and the result line change. Use the promo-video skill for the edit, music-for-video for the motif and social-formats for the safe zones.

## Inputs

- `{{PRODUCT}}` — the app (required).
- `{{FEATURE}}` — this episode's feature, as the app names it (required).
- `{{EPISODE}}` — the episode number (optional; default: 1).
- `{{PROBLEM}}` — a moment from everyday life that the feature solves, at most three words (it has 1.5 s on screen) (optional; default: written from the feature).
- `{{RESULT}}` — one word or a short phrase for the result shot (optional; default: written from the feature).
- `{{CTA}}` — the outro's call to action (optional; default: a plain line to try the feature).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{MUSIC_STYLE}}` — the series' motif (optional; default: a bright, short 120 BPM motif).
- `{{LANGUAGE}}` — of the text (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the app).
- Material in `{{MATERIAL_FOLDER}}`:
  - `video/` — a screen recording of the feature used from start to result, a clean status bar, demo data (required).
  - `screenshots/` — stills of the same screens, for any step the recording misses (optional).
  - `brand/` — the app icon and the fonts.

## Deliverables

1. `brief.md` — the filled brief, the shot list with the recording's in and out points for each part.
2. `{{SLUG}}_feature-{{EPISODE}}_15s_1080x1920.mp4` and its poster PNG.
3. The EffectCraft project as the series template, its layers named `PROBLEM`, `ANSWER`, `RECORDING`, `STEP_1`, `STEP_2`, `STEP_3`, `RESULT`, `OUTRO`.
4. `{{SLUG}}_feature-series_motif_15s_120bpm.wav` — the series' music, and the SoundCraft session.
5. `episode-notes.md` — what to swap for the next episode, layer by layer, and the timings that stay.
6. `review.md` — the checks below with their results.

## Work plan

1. Watch the recording. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If there is no recording of the feature, stop here and list what is needed.
2. Split the feature into exactly three steps the viewer can follow; mark their in and out points.
3. Build the template in EffectCraft on the structure below, every layer named as in **Deliverables**, so the next episode is a swap, not a rebuild.
4. Compose the motif in SoundCraft (skill music-for-video): exactly 15 s at 120 BPM, a tick on each step, ending on the outro.
5. Render, check against **Checks**, fix; write `episode-notes.md` and `review.md`.

## Structure

| Time | Frames | Part | What happens |
|---|---|---|---|
| 0.0–1.5 s | f0–44 | Problem | `{{PROBLEM}}`, large, over a blurred screen, on f0. |
| 1.5–3.0 s | f45–89 | Answer | The phone whips in, a tap on the feature; the headline `{{FEATURE}}`. |
| 3.0–10.5 s | f90–314 | How | Three steps of 2.5 s each (f90, f165, f240), a counter "1/3", "2/3", "3/3", a punch-in on the spot being tapped, a touch circle in `{{ACCENT_COLOR}}`. |
| 10.5–13.0 s | f315–389 | Result | The result shot held, with `{{RESULT}}`. |
| 13.0–15.0 s | f390–449 | Outro | The app icon, `{{CTA}}`. |

The parts add up to 15.0 s (1.5 + 1.5 + 7.5 + 2.5 + 2.0) and 450 frames; every cut falls on a beat of 120 BPM (15 frames).

## Craft rules

- The series look is fixed: phone, fonts, colors, the counter, the touch circle, the motion and the motif are identical in every episode; recognition is the point.
- The steps follow the real flow in the app, in its order; nothing skipped that a user would need.
- Text in `{{HEADLINE_FONT}}` inside the safe band x 180–900, y 250–1420 (skill social-formats); every line readable for 0.3 s per word plus 0.5 s.
- Every shot moves: a still gets a slow push; the result shot holds on purpose.
- Only the app's real UI and demo data.

## Checks

- Exactly 450 frames; the cuts on f45, f90, f165, f240, f315 and f390.
- The slideshow test: frames at 0.0, 0.5, 1.0, 1.5, 2.0 and 3.0 s side by side each differ from the one before.
- The three steps compared with the recording: the same order as in the app.
- Every text inside the safe band and legible at phone size (a frame rendered 360 px wide); no fallback font.
- The project's layer names match `episode-notes.md`; the motif is exactly 15.0 s.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
