---
name: Onboarding demo, first minute in the app (45 s)
category: App ads
description: A narrated 45 s walkthrough from opening an app to its first result, for new users who don't know where to start: for YouTube, the website, the welcome email and help pages, in 16:9 and 9:16 with captions and chapters. Built in EffectCraft and FilmCraft, with the narrator's voice and SoundCraft music.
skills: promo-video, voice-over, music-for-video, social-formats
plan_first: false
---
Build a 45 s onboarding demo for `{{PRODUCT}}`: the first result is shown first, then the steps from opening the app to that result, each with a headline, a touch circle and a punch-in, spoken by a calm narrator and captioned, and an outro that hands over to the viewer. Callouts and the phone in EffectCraft, the edit and captions in FilmCraft. Use the promo-video skill for the edit, voice-over for the narration, music-for-video for the bed and social-formats for the formats.

## Inputs

- `{{PRODUCT}}` — the app (required).
- `{{FIRST_RESULT}}` — what a new user has after the first minute (required; as the app shows it).
- `{{AUDIENCE}}` — who the new users are (optional; default: from the material).
- `{{CTA}}` — the outro's line (optional; default: a plain invitation to open the app and try it).
- `{{VOICE}}` — the kind of voice (optional; default: friendly and calm, chosen from the narrator's voices for `{{LANGUAGE}}`).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{MUSIC_STYLE}}` — the bed (optional; default: calm and light, 100 BPM).
- `{{LANGUAGE}}` — of the voice, the captions and the app's UI in the recording (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the app).
- Material in `{{MATERIAL_FOLDER}}`:
  - `video/` — one continuous screen recording from opening the app to `{{FIRST_RESULT}}`, with a fresh demo account, a clean status bar and the UI in `{{LANGUAGE}}` (required).
  - `screenshots/` — the onboarding screens as stills (optional).
  - `brand/` — the app icon and the fonts.

## Deliverables

1. `brief.md` — the filled brief and the step list: each step's in and out points in the recording, its headline and its length.
2. `vo-script.md` and the voice clips with their `.srt`.
3. `{{SLUG}}_onboarding_45s_1920x1080.mp4` and `{{SLUG}}_onboarding_45s_1080x1920.mp4`, captions burned in, and an `.srt` for each.
4. `chapters.txt` — YouTube chapters for the 16:9 version.
5. A poster PNG per format; the EffectCraft and FilmCraft projects; the music WAV and the SoundCraft session.
6. `review.md` — the checks below with their results.

## Work plan

1. Watch the recording. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If there is no continuous recording to the first result, stop here and list what is needed.
2. Split the path into five to seven steps of 5–8 s each, whose lengths add up to 35 s; speed up loading and typing 3–4×.
3. Write `vo-script.md`: one line per step, about 95 words in all, the button names exactly as the app shows them; record line by line with the voice-over skill.
4. Build the callouts and the phone in EffectCraft; edit in FilmCraft on the voice: each step on screen while it is spoken.
5. Compose the music bed in SoundCraft (skill music-for-video) once the cut is locked; place it 12–18 dB under the voice.
6. Captions from the clips' `.srt`, one style; burn them in on export. Lay out the 9:16 version on its own.
7. Write `chapters.txt`; render; review against **Checks**; fix; write `review.md`.

## Structure

| Time | Part | What happens |
|---|---|---|
| 0–3 s | Hook | The result first: the `{{FIRST_RESULT}}` shot, and a line promising it soon ("in a minute" only when the unedited recording reaches it within a minute). |
| 3–38 s | Steps | Five to seven steps from the recording, 5–8 s each, 35 s in all: a headline, a touch circle at the touch point, a punch-in on what changes. |
| 38–45 s | Outro | "Your turn": the app icon and `{{CTA}}`. |

The parts add up to 45 s (3 + 35 + 7).

## Formats

- 16:9 (1920×1080): the phone on the left, the step's number and headline on the right.
- 9:16 (1080×1920): the phone larger, the step above it, the captions above the bottom safe area (skill social-formats).

## Craft rules

- The voice paces the edit: about 2.3 words per second, slow and friendly, recorded before the music; the hook line is the first thing said.
- Button and screen names in the voice and the captions exactly as in the app.
- Each step is visible on screen while it is spoken; the voice never runs ahead of the picture.
- A fresh demo account: the viewer sees their own starting point, not a perfect account; no real person's data.
- Captions in one style for the whole video, one or two lines, never animated.
- YouTube chapters: the first at 0:00, at least three, each at least 10 s long (group steps to make them long enough).

## Checks

- Each format exactly 45.0 s; captions burned in and matching the voice.
- Every button name in `vo-script.md` and the captions compared with the recording.
- For every step, its voice line starts and ends inside the step's time on screen (the `.srt` against the step list).
- Text and captions legible at phone size (a 9:16 frame rendered 360 px wide); no fallback font in either app.
- The voice clearly above the music (the music 12–18 dB under it while it speaks); the mix around −14 LUFS.
- `chapters.txt` starts at 0:00 and every chapter is at least 10 s long.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
