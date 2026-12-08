---
name: Desktop / web (SaaS) app ad from screen recordings (30 s)
category: App ads
description: A 30 s ad for a desktop or web tool (design, finance, CRM, developer tools) for LinkedIn and YouTube: monitor recordings are wide and their text tiny, so cursor-following zooms carry the ad. Built in EffectCraft with SoundCraft sound, in 16:9, 1:1 and 4:5.
skills: promo-video, music-for-video, voice-over, social-formats
plan_first: false
---
Build a 30 s ad for the desktop or web app `{{PRODUCT}}` in EffectCraft from its screen recordings: a zoom on the result as the hook, the problem and the first flow, two more flows with re-hooks and a proof point, and an end card. The camera never shows the whole monitor for long; it follows the cursor and the point of action. Use the promo-video skill for the edit, music-for-video for the sound, voice-over only when there is a voice, and social-formats for the formats.

## Inputs

- `{{PRODUCT}}` — the app (required).
- `{{BRAND}}` — the company (optional; default: the app's name).
- `{{AUDIENCE}}` — the role and the kind of company it is for (required).
- `{{RESULT}}` — what the app produces that the hook zooms in on (optional; default: chosen from the recordings).
- `{{HOOK}}` — the opening line (optional; default: written from the result).
- `{{PROBLEM}}` — the problem in one sentence (optional; default: written for the audience).
- `{{CTA}}` and `{{URL}}` — the end card's call to action and address (a free trial or plan only when the material says one exists; `{{URL}}` only from the material).
- `{{VOICE_OVER}}` — yes or no (optional; default: no; the on-screen text carries the ad).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{MUSIC_STYLE}}` — the bed (optional; default: clean and confident).
- `{{LANGUAGE}}` — of the text and the voice (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the app).
- Material in `{{MATERIAL_FOLDER}}`:
  - `screen/` — screen recordings of three flows at 2560×1440 or larger (for the zooms), a clean desktop, demo data, bookmarks and notifications hidden, ideally with the system's display scaling at 125–150 % (required).
  - `brand/` — the logo and the fonts.
  - `proof.txt` — facts the ad may state, each with its source.

## Deliverables

1. `brief.md` — the filled brief and the shot list: each flow's in and out points and the zoom targets.
2. `vo-script.md` and the voice clips, when there is a voice.
3. `{{SLUG}}_youtube-instream_30s_1920x1080.mp4`, `{{SLUG}}_linkedin-feed_30s_1080x1080.mp4` and `{{SLUG}}_linkedin-feed_30s_1080x1350.mp4`, with burned-in text and, with a voice, burned-in captions and an `.srt` each.
4. A poster PNG per format; the EffectCraft project; the mix WAV and the SoundCraft session.
5. `review.md` — the checks below with their results.

## Work plan

1. Watch the recordings. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If there are no recordings, or one shows a real customer's data or a private tab, stop here and list what is needed.
2. Mark each flow's in and out points and, for every shot, the point of action the camera follows.
3. Build the 16:9 composition: the app window on a brand-colored background with a slight 3D tilt (about 5°) and a shadow, zooms of 150–250 % that follow the action with 12–18-frame eases, a small circle in `{{ACCENT_COLOR}}` on each click, typing and loading sped up 4×.
4. With a voice: about 70 words, the first line from 0.0 s, recorded with the voice-over skill before the music.
5. Music in SoundCraft (skill music-for-video), 12–18 dB under the voice when there is one.
6. Lay out 1:1 and 4:5 each on its own, zooming in closer for the narrower frame; render; review against **Checks**; fix; write `review.md`.

## Structure

| Time | Part | What happens |
|---|---|---|
| 0–3 s | Hook | A zoom on `{{RESULT}}` that has just appeared; `{{HOOK}}`; the logo small in a corner, before 5 s. |
| 3–10 s | Problem and flow 1 | `{{PROBLEM}}`, then the first flow. |
| 10–24 s | Flows 2 and 3 | The second and third flows; a re-hook at 14 s and at 20 s; a fact from `proof.txt` at 22 s (no fact, no line). |
| 24–30 s | End card | `{{CTA}}` and `{{URL}}`, the logo. |

The parts add up to 30 s (3 + 7 + 14 + 6).

## Craft rules

- Never the whole monitor for more than 1 s: the camera follows the cursor and the action, smoothly.
- Every important UI text readable on a phone, thanks to the zoom; anything else out of focus, never half-readable.
- Demo data only: no real customer, email address or private tab anywhere.
- The brand before 5 s (the skippable YouTube placement); the text carries the ad with the sound off (LinkedIn plays muted).
- Claims about time saved, results or integrations only as `proof.txt` states them; no other company's logo without permission.
- Each format is composed on its own: the 1:1 and 4:5 zooms go closer.

## Checks

- Each format exactly 30.0 s; the logo on screen before 5 s.
- No frame shows the whole monitor for more than 30 frames in a row (frames every 15 frames looked at).
- Every important UI text readable in a frame rendered 360 px wide; no fallback font.
- No real customer data or private tab in any frame; every fact found in `proof.txt`.
- With a voice: the captions match it and the music sits 12–18 dB under it; the mix around −14 LUFS.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
