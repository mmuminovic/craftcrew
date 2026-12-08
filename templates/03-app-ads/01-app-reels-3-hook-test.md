---
name: Reels/TikTok app ad, 3 hooks + 6 s bumper (15 s, 9:16)
category: App ads
description: A 15 s vertical ad for a mobile app, cut from its real screen recordings in EffectCraft: one shared body with three different first 3 seconds to test against each other, plus a separate 6 s bumper, with variants.csv for the test.
skills: promo-video, ad-variants, social-formats, music-for-video
plan_first: false
---
Build a 15 s vertical ad for the app `{{PRODUCT}}` in EffectCraft from its real screen recordings: three hook variants (A, B and C) of 0–3 s, each of a different hook type, feed into one shared body from 3.0 s to the end; a 6 s bumper is cut as its own composition. Use the promo-video skill for the hooks and the edit, ad-variants for the test, social-formats for the safe zones and music-for-video for the sound.

## Inputs

- `{{PRODUCT}}` — the app, as it is called in the store (required).
- `{{BRAND}}` — the company behind it (optional; default: the app's name).
- `{{AUDIENCE}}` — who the ad is for and the problem they have (optional; default: from the app's material).
- `{{KEY_MESSAGE}}` — the one thing the ad says (optional; default: from the material).
- `{{FEATURE_1}}`, `{{FEATURE_2}}`, `{{FEATURE_3}}`, `{{FEATURE_4}}` — the four features of the body, in order (optional; default: chosen from the recordings, strongest first).
- `{{CTA}}` — the end card's call to action (optional; default: a plain download line for the stores the app is in).
- `{{PLATFORM}}` — where it runs: Reels, TikTok or both (default: both; the shared safe band).
- `{{PRIMARY_COLOR}}` (the background), `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; a dark brand color for the phone frame and dark scenes.
- `{{MUSIC}}` — music and effects, or effects only (optional; default: music and effects, each on its own stem).
- `{{LANGUAGE}}` — of the on-screen text (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the app).
- Material in `{{MATERIAL_FOLDER}}`:
  - `video/` — screen recordings of the app's main flows at the device's native size, a clean status bar, demo data, no audio (required).
  - `screenshots/` — PNG stills of the same screens, used where a recording does not work (optional).
  - `brand/` — the app icon (PNG with transparency), the logo, the fonts (required: the icon).
  - `proof.txt` — facts the ad may state (ratings, user numbers, awards), each with its source (optional).

## Deliverables

1. `brief.md` — the filled brief; five hook candidates of different types with their scores and the three chosen; the first 3 s of A, B and C shot by shot; the body's scene list with each clip's in and out points.
2. `{{SLUG}}_reel_15s_hookA_1080x1920.mp4`, `_hookB_` and `_hookC_` (H.264, 30 fps).
3. `{{SLUG}}_reel_6s_bumper_1080x1920.mp4`.
4. A poster PNG per variant and for the bumper, from the hook's strongest frame.
5. The EffectCraft project; the music and the effects as WAV stems, when there is sound.
6. `variants.csv` — variant, file, hook type, hook line, hypothesis.
7. `review.md` — the checks below with their results, the fonts used, and every part of a recording you skipped and why; `handoff.md` — how to run the test (the three variants against each other in one ad set) and what to measure.

## Work plan

1. Watch every recording. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If there are no recordings or no app icon, stop here and list what is needed: never draw UI the app does not have.
2. Mark each clip's usable in and out points; skip system dialogs, errors, notifications, loading spinners, personal data and anything that looks broken.
3. Write five hooks of different types from the promo-video skill's hooks, score them, keep the three best of different types, and write their first 3 s shot by shot.
4. Import the material with full paths (stills as stills, not sequences). Build the body once; then one composition per hook that starts with it and continues into the same body.
5. After every two or three scenes, save a frame and check that the text and the phone are in place and that the key UI sits inside the safe band.
6. Build the bumper as its own composition.
7. Sound: a 120 BPM bed in SoundCraft (skill music-for-video) and the effects on their own stem, cut to the same beats; effects only when `{{MUSIC}}` says so.
8. Render, import each render back and check it against **Checks**, fix what fails; write `variants.csv`, `review.md` and `handoff.md`.

## Format

- 1080×1920, 30 fps; each variant exactly 450 frames (15.0 s), the bumper exactly 180 frames (6.0 s).
- Cuts on a 120 BPM grid: one beat = 0.5 s = 15 frames; every cut on a beat.
- Safe band for one file on both platforms (skill social-formats): headlines, the phone's key UI and the CTA inside x 180–900, y 250–1420. When `{{PLATFORM}}` is one platform, its own safe zones from the skill apply.

## Structure

| Time | Frames | Part | What happens |
|---|---|---|---|
| 0.0–3.0 s | f0–89 | Hook A, B or C | The variant's hook (below). |
| 3.0–5.5 s | f90–164 | `{{FEATURE_1}}` | Its recording, sped up where it drags; one headline. |
| 5.5–8.0 s | f165–239 | `{{FEATURE_2}}` | Its recording; one headline. |
| 8.0–10.5 s | f240–314 | `{{FEATURE_3}}` | Its recording, or its still out of the phone, scaling up into place; one headline. |
| 10.5–13.0 s | f315–389 | `{{FEATURE_4}}` | Its recording; one headline, the UI's own words exactly as on screen. |
| 13.0–15.0 s | f390–449 | Outro | The background in `{{ACCENT_COLOR}}`, the app icon, `{{PRODUCT}}`, `{{CTA}}`; the last 0.5 s holds still. |

The parts add up to 15.0 s (3.0 + 4 × 2.5 + 2.0) and 450 frames.

The three hooks, each of a different type, for example:
- **Question:** the phone already sliding in on f0, the question as the headline, a punch-in from 100 % to 125 % on the answer in the UI at 1.0 s, a subhead at 2.0 s.
- **POV:** the situation in the viewer's words ("POV: …") over the recording sped up; a dark screen gets a dark background and a light headline, dissolving to the body's background at 3.0 s.
- **Demo in hand:** the app doing the job in three quick steps, the headline building with each step.

Bumper, its own composition: 0.0–2.0 s the strongest hook compressed, 2.0–4.0 s a punch-in on the app's key moment with one line, 4.0–6.0 s the outro (icon, name, CTA).

## Craft rules

- The phone: the recording inside a rounded frame in the dark brand color, about 1150 px tall with its width from the recording's aspect ratio, a soft shadow; centered, its top edge near y 560. When the key part of a screen falls below y 1420, punch in on it (115–130 %).
- Headlines in `{{HEADLINE_FONT}}` Bold, about 78 px, at most two lines, inside y 250–520; subheads in `{{BODY_FONT}}` Medium, about 42 px, in `{{ACCENT_COLOR}}`. Text enters with a 6-frame slide-up and fade, ease-out; nothing flickers.
- Between scenes the phone moves with a fast slide and motion blur (8–10 frames).
- Every shot moves: a still gets a slow push from 100 % to 106 %.
- Only the app's real UI; demo data only; the status bar clean and never covered.
- Ratings, user numbers and awards only from `proof.txt`.
- The three variants differ only in 0–3 s: the body starts on f90 in every one of them.
- Each hypothesis in `variants.csv` names a metric (such as the share of viewers still watching at 3 s), the comparison and the direction.

## Checks

- Exactly 450 frames per variant and 180 for the bumper (frame count of each render).
- The body starts on the same frame (f90) in A, B and C: compare f90 of the three renders.
- Frames at 0.0, 0.5, 1.0, 1.5, 2.0 and 3.0 s of each variant side by side: each differs from the one before; frame 0 is not black, a logo or an empty background.
- Every headline, the key UI and the CTA inside the safe band (frames with text checked against it); text legible at phone size (a frame rendered 360 px wide).
- No fallback font (EffectCraft's missing-fonts check and a zoomed frame of each headline).
- No skipped part of a recording in the cut (in and out points compared with the list in `review.md`).
- Every fact found in `proof.txt`; `variants.csv` has a hypothesis per variant.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
