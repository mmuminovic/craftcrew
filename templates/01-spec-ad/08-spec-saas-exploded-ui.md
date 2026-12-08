---
name: SaaS dashboard "exploded UI" (30 s, B2B)
category: Spec ad
description: A 30 s one-take B2B spot for software, analytics or team tools: the real UI panels float apart in depth, the camera flies between them and they assemble into the real dashboard. Built in EffectCraft and SoundCraft, for YouTube, LinkedIn feed and Stories, with captions.
skills: spec-ad, music-for-video, voice-over, typography, social-formats
plan_first: false
---
Build a 30 s one-take spec ad for `{{PRODUCT}}` by `{{BRAND}}` in EffectCraft, with its music in SoundCraft: the camera flies through the clutter of the old way, the product's real UI panels fly in from the depth and assemble into its dashboard, and the camera then visits two panels up close. Use the spec-ad skill, with music-for-video, voice-over (only when there is a voice), typography and social-formats.

## Inputs

- `{{PRODUCT}}` — the software, as it is called (required).
- `{{BRAND}}` — the company (optional; default: the product's name).
- `{{AUDIENCE}}` — the role and kind of company the spot is for (required).
- `{{KEY_MESSAGE}}` — the one thing the spot says (optional; default: from the material).
- `{{HOOK}}` — the pain in one short line (optional; default: written for the audience).
- `{{PROBLEM}}` — the chaos station's line, at most five words (optional).
- `{{SOLUTION}}` — the assembly station's line, at most five words (optional; default: written from the key message).
- `{{PANEL_1}}`, `{{PANEL_2}}` — the two panels the camera visits, with `{{BENEFIT_1}}` and `{{BENEFIT_2}}` (optional; default: chosen from `ui/`).
- `{{CTA}}` and `{{URL}}` — the end card's call to action and address (`{{URL}}` only from the material).
- `{{TONE}}` — three words (optional; default: confident, clear, calm); `{{AVOID}}` (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{VOICE_OVER}}` — yes or no (optional; default: no; the on-screen text carries the spot).
- `{{MUSIC_STYLE}}` — the score (optional; default: upbeat and clean).
- `{{LANGUAGE}}` — of the on-screen text and the voice (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `ui/` — a high-resolution screenshot of the dashboard and the same screen as separate panels (charts, tables, cards, sidebar), PNG, with demo data only (required).
  - `brand/` — the logo and the fonts.
  - `proof.txt` — facts the spot may state, each with its source.

## Deliverables

1. `brief.md` — the filled brief, the station table with frame numbers and the cue sheet.
2. `vo-script.md` and the voice clips, when there is a voice.
3. `{{SLUG}}_spec-ad_30s_1920x1080.mp4` (YouTube) and the same spot composed for `_1080x1080` and `_1080x1350` (LinkedIn feed) and `_1080x1920` (Stories), each with burned-in text; an `.srt` per format when there is a voice.
4. `{{SLUG}}_spec-ad_30s_preview_960x540.mp4` — the half-size preview you reviewed.
5. A poster PNG per format, from the hero frame (f360).
6. The mix as WAV and its stems; the saved EffectCraft project and SoundCraft session.
7. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If `ui/` is missing, or a screen shows a real customer's data, stop here and list what is needed: never draw UI the product does not have.
2. Lay out the stations on the beat grid (below) and derive every frame number from the beats.
3. Build the 16:9 master in EffectCraft: the chaos planes from generic shapes, the real panels at their depths, the camera path, the text.
4. With a voice: write `vo-script.md` (at most one line per station, 60 words in all, never over f360) and record it with the voice-over skill before the music.
5. Score it in SoundCraft on the same grid, with a marker on every station; place the voice.
6. Render the preview, review it against **Checks**, fix what fails.
7. Compose the other three formats each on its own, render them and the posters, write `review.md`.

## Format

- 1920×1080 master, 30 fps, exactly 900 frames (30.0 s), 180° shutter, a 3D camera with depth of field.
- 100 BPM = 18 frames per beat, 50 beats.

## Stations

| # | Station | Beats | Frames | Seconds | What happens |
|---|---|---|---|---|---|
| 1 | Hook | 6 | f0–107 | 0.0–3.6 | The camera already flying through a cloud of generic table cells. `{{HOOK}}`; the logo small in a corner before f150. |
| 2 | Chaos | 8 | f108–251 | 3.6–8.4 | Spreadsheets, messages and files as planes in disarray (generic shapes, no real app). `{{PROBLEM}}`. |
| 3 | Assembly ★ | 10 | f252–431 | 8.4–14.4 | The real panels fly in from the depth and assemble into the dashboard (f270–360); the impact on f360 as the last panel clicks into place. `{{SOLUTION}}`. The hero frame. |
| 4 | Feature 1 | 7 | f432–557 | 14.4–18.6 | A push into depth to `{{PANEL_1}}`; `{{BENEFIT_1}}`. |
| 5 | Feature 2 | 7 | f558–683 | 18.6–22.8 | Lateral to `{{PANEL_2}}`; `{{BENEFIT_2}}` and a fact from `proof.txt` (no fact, no line). |
| 6 | Bigger picture | 6 | f684–791 | 22.8–26.4 | A pull back: the whole dashboard small in the space, connections around it as generic shapes. |
| 7 | End card | 6 | f792–899 | 26.4–30.0 | The logo on f810, `{{CTA}}` and `{{URL}}` on f828; the camera comes to rest on f899 only. |

The beats add up to 50 (6 + 8 + 10 + 7 + 7 + 6 + 6) and the frames to 900.

## Sound

- The same 100 BPM grid with a marker at every station; `{{MUSIC_STYLE}}`; the chaos sounds like dense ticking, and on f360 everything resolves into one clean chord.
- A whoosh on every measured velocity peak (at most 2 frames off); a tick as each panel locks in.
- The voice, when there is one, with the music 12–18 dB below it; no voice over f360.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## Craft rules

- Panels are the product's real UI, exported as layers, never redrawn; every number on them is demo data or from `proof.txt`.
- No other company's logo: integrations are generic shapes unless the material has the partner's logo with permission.
- Savings, time and percentage claims only as `proof.txt` states them.
- Every piece of UI text on screen is either legible or deliberately out of focus; nothing half-readable.
- Burned-in text carries the spot without sound (feeds play muted); headlines in `{{HEADLINE_FONT}}`, body in `{{BODY_FONT}}`.
- Each format is composed, not cropped: in 1:1 and 4:5 the camera goes closer to each panel; in 9:16 one panel at a time, text above it, nothing in the bottom 20 %.

## Checks

- The camera's velocity, measured frame by frame: never 0 before f899.
- Frames saved at every arrival, departure and velocity peak, looked at side by side.
- The impact and the last panel locking on f360; the whooshes within 2 frames of the measured peaks.
- Every UI text legible or clearly blurred at phone size (a frame rendered 360 px wide); no real customer's data anywhere (every panel compared to `ui/`).
- Every fact found in `proof.txt`; the `.srt` matches the voice when there is one.
- Measured loudness and true peak of the mix.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: format, length, file, poster, measured peaks, whoosh offsets, loudness.
