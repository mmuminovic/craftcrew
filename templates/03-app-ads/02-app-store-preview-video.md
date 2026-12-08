---
name: App Store / Google Play preview video (15–30 s)
category: App ads
description: The muted autoplay preview video for an app's App Store page, cut from real app recordings under the store's rules (no device frame, no prices, no "best"), plus a Google Play promo version for the user to upload to YouTube. Built in EffectCraft or FilmCraft.
skills: app-store-assets, promo-video, typography
plan_first: false
---
Make an App Store preview video for `{{PRODUCT}}` from its real screen recordings, and a Google Play promo version of the same edit: the strongest benefit in action in the first 3 seconds, then four or five flows, each with one short benefit line, cut on the action. The whole frame is the app; the text carries it without sound. Use the app-store-assets skill (its app preview part and sizes) and promo-video for the edit, with typography.

## Inputs

- `{{PRODUCT}}` — the app, as it is called in the store (required).
- `{{AUDIENCE}}` — who opens the store page (optional; default: from the app's material).
- `{{BENEFIT_1}}` — the strongest benefit, at most six words, for the first 3 s (optional; default: written from the recordings).
- `{{BENEFIT_2}}`, `{{BENEFIT_3}}`, `{{BENEFIT_4}}`, `{{BENEFIT_5}}` — one per flow, at most six words each (the fifth only with a fifth flow) (optional; default: written from what each flow shows).
- `{{LENGTH}}` — 15 to 30 s (optional; default: what the flows need, at most 30 s).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{LANGUAGE}}` — of the text, matching the store page's language (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the app).
- Material in `{{MATERIAL_FOLDER}}`:
  - `video/` — iPhone screen recordings of the main flows, a clean status bar, demo data, no system dialogs (required).
  - `android/` — the same flows recorded on Android, for the Play version (optional; without it the Play version uses the iPhone recordings only if the app looks the same on both).
  - `brand/` — the app icon and the fonts.

## Deliverables

1. `brief.md` — the filled brief and the edit: each flow with its in and out points, its benefit line and its length; the lengths add up to `{{LENGTH}}`.
2. `{{SLUG}}_appstore_preview_iphone.mp4` — 886×1920, 30 fps, H.264, `{{LENGTH}}` s.
3. `{{SLUG}}_play_promo_1920x1080.mp4` — the Google Play promo version.
4. `{{SLUG}}_appstore_preview_iphone_poster.png` — the strongest frame, and its time.
5. The project file.
6. `review.md` — the checks below with their results; `handoff.md` — upload the preview in App Store Connect and set its poster frame at the time given; upload the promo to YouTube and add the link in Play Console.

## Work plan

1. Watch every recording. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If there are no recordings, stop here and list what is needed: the preview must show the real app.
2. Choose the flows and their order: the strongest benefit first, in action; mark in and out points; skip loading, typing and anything off-brand, or speed it up.
3. Edit the iPhone version at 886×1920 (promo-video skill): cuts on the action (a tap, then the next screen), one benefit line per flow at the top.
4. Make the Play version as its own composition at 1920×1080: the app screen centered on a brand-colored background, the line beside it; the Android recordings when they exist.
5. Render, review against **Checks**, fix, render again; pick the poster frame; write `review.md` and `handoff.md`.

## Structure

| Time | Part | What happens |
|---|---|---|
| 0–3 s | Hook | The app's strongest benefit already in action on the first frame; `{{BENEFIT_1}}` in a short bar at the top. Never the logo or the splash screen. |
| 3 s to the last 2 s | Flows | Four or five flows of 3–5 s each, with `{{BENEFIT_2}}`, `{{BENEFIT_3}}`, `{{BENEFIT_4}}` and `{{BENEFIT_5}}`, one line per flow; cut on the action, no effect transitions. |
| Last 2 s | End | The app icon and its name. No button that imitates UI. |

The lengths add up to `{{LENGTH}}`: for example 25 s = 3 + 5 × 4 + 2.

## Craft rules

- Only the app's real screens, in use; no device frame, no hands, no other company's logo.
- No prices, no "best" or "number one", no ratings or awards, no calls to download in the frame.
- The text carries everything muted: one line per flow, at most six words, in `{{HEADLINE_FONT}}`, large enough to read when the store shows the video small.
- The text in the language of the store page it goes to; the app's UI in the recordings in the same language.
- Each format is composed on its own: the Play version is not the iPhone video stretched or letterboxed.

## Checks

- The iPhone file is exactly 886×1920, 30 fps, H.264, between 15 and 30 s (read the render's properties).
- Every screen in the cut appears in a recording in `video/` or `android/`; no invented UI.
- No price, ranking, rating, device frame or hand in any frame (frames every second looked at).
- Each benefit line readable in a frame rendered 300 px wide.
- No fallback font (the missing-fonts check and a zoomed frame of each line).
- The poster frame is from the first seconds and shows the app in use.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
