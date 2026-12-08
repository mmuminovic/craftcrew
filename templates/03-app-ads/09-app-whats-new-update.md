---
name: What's new in this version, update video (20 s)
category: App ads
description: A 20 s update video for a new release with two or three new features, for existing users (a post, a Story, the in-app What's New screen) and for people who dropped off, in 9:16, 1:1 and 16:9, with a still of each feature. Built in EffectCraft with SoundCraft music.
skills: promo-video, music-for-video, social-formats
plan_first: false
---
Build a 20 s "what's new" video for `{{PRODUCT}}` `{{VERSION}}` in EffectCraft: the biggest new feature already in action as the hook, then each new feature with a counter, a short headline and a punch-in on what changed, and an outro that asks people to update. Use the promo-video skill for the edit, music-for-video for the sound and social-formats for the formats.

## Inputs

- `{{PRODUCT}}` — the app (required).
- `{{VERSION}}` — the version number, exactly as in the release (required; from `changelog.txt`).
- `{{HOOK}}` — the opening line (optional; default: written from the biggest change; never the version number).
- `{{CTA}}` — the outro's line (optional; default: a plain line to update the app).
- `{{VOICE_OVER}}` — yes or no (optional; default: no).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{MUSIC_STYLE}}` — the sound (optional; default: upbeat, 120 BPM, a ding on each feature).
- `{{LANGUAGE}}` — of the text and the voice (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the app).
- Material in `{{MATERIAL_FOLDER}}`:
  - `changelog.txt` — the exact list of changes in this version (required).
  - `video/` — a screen recording of each new feature the video shows, a clean status bar, demo data (required).
  - `brand/` — the app icon and the fonts.

## Deliverables

1. `brief.md` — the filled brief, the features chosen from `changelog.txt` in order, and the shot list with in and out points.
2. `{{SLUG}}_whats-new_20s_1080x1920.mp4`, `_1080x1080` and `_1920x1080`.
3. `{{SLUG}}_whats-new_feature-01_1080x1080.png` and one per feature — a still of each new feature with its headline, for the in-app screen.
4. A poster PNG per format; the EffectCraft project; the music WAV and the SoundCraft session; `vo-script.md` and the clips when there is a voice.
5. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If `changelog.txt` or a recording of a feature is missing, stop here and list what is needed.
2. Choose the two or three biggest changes in `changelog.txt`, biggest first; mark in and out points.
3. Build the 9:16 composition on the structure below, then 1:1 and 16:9 each on its own.
4. With a voice: one line per feature, recorded with the voice-over skill before the music.
5. Music in SoundCraft (skill music-for-video) on the 120 BPM grid; render; export the stills; review against **Checks**; fix; write `review.md`.

## Structure

| Time | Frames | Part | What happens |
|---|---|---|---|
| 0.0–2.0 s | f0–59 | Hook | The biggest new feature already in action; `{{HOOK}}`; a small `{{VERSION}}` label in a corner. |
| 2.0–15.5 s | f60–464 | New features | Three features of 4.5 s each (f60, f195, f330), or two of 7.0 and 6.5 s (f60, f270): a counter ("1/3"), a headline of at most five words, the recording with a punch-in on the change; a fast phone slide between features. |
| 15.5–20.0 s | f465–599 | Outro | The app icon, `{{CTA}}`. |

The parts add up to 20.0 s (2.0 + 13.5 + 4.5) and 600 frames; every cut falls on a beat of 120 BPM (15 frames).

## Craft rules

- Only what `changelog.txt` lists, in its words; no "and much more" unless the list has more.
- Every feature shown is in the recording, working; demo data only.
- The version number exactly as released; never the opening.
- Text in `{{HEADLINE_FONT}}` inside the safe band x 180–900, y 250–1420 in 9:16 (skill social-formats).
- Each format is composed on its own, never cropped from another.

## Checks

- Exactly 600 frames per format; the features start on the planned frames.
- Every feature and headline found in `changelog.txt`; the version number compared with it.
- Text legible at phone size (a frame rendered 360 px wide); no fallback font.
- The stills at their size, one per feature shown.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
