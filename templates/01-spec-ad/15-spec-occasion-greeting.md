---
name: Occasion brand greeting (20 s, 2 text versions)
category: Spec ad
description: A warm, unobtrusive 20 s one-take greeting from a brand for a holiday, a religious or cultural season or a national day, with no sales pressure: the camera travels from the occasion's light through its own elements to the greeting, in two text versions. Built in EffectCraft and SoundCraft, in four aspect ratios.
skills: spec-ad, music-for-video, typography, social-formats
plan_first: false
---
Build a 20 s one-take greeting from `{{BRAND}}` for `{{OCCASION}}` in EffectCraft, with its music in SoundCraft: the camera glides from the light of the occasion's time of day past its own elements, past a moment of gathering, up to a wide sky and down to the greeting. Version A and version B share the world and differ only in their text. The tone is quiet, warm and dignified; the brand is a guest, not the subject. Use the spec-ad skill, with music-for-video, typography and social-formats.

## Inputs

- `{{OCCASION}}` — the occasion, in the community's own name for it (required).
- `{{MARKET}}` — where and to whom the greeting is shown (required).
- `{{BRAND}}` — the brand that greets (required).
- `{{GREETING_A}}` and `{{GREETING_B}}` — the exact, approved text of the two versions, such as two days of the occasion, two audiences or two languages (required; from `text.txt`).
- `{{OCCASION_SOURCE}}` — the official or community source the user gives for the occasion's dates, terms and customs (required).
- `{{PRODUCT}}` — a product shown as part of the gathering (optional; only when the brand wants it and the occasion's customs allow it; default: none).
- `{{VOICE_OVER}}` — yes or no (optional; default: no).
- `{{TONE}}` — three words (optional; default: quiet, warm, dignified); `{{AVOID}}` (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/`, with the occasion's own colors when the source names them.
- `{{MUSIC_STYLE}}` — the score (optional; default: a calm ambient pad, no drums).
- `{{LANGUAGE}}` — of the greeting (default: the language of the greeting text).
- `{{SLUG}}` — the short name every file starts with (default: from the brand and the occasion).
- Material in `{{MATERIAL_FOLDER}}`:
  - `text.txt` — greetings A and B word for word, with who approved them (required).
  - `elements/` — the occasion's own elements (objects, patterns, light, places) as cut-outs or photos from a verified source; any sacred text, script, calligraphy or symbol only as a file from a source the user names (optional; without them the world is built from light, gradients and abstract shapes).
  - `product/` — the product cut out, when it appears.
  - `brand/` — the logo and the fonts.

## Deliverables

1. `brief.md` — the filled brief: the occasion, its dates and terms with their source, what to show and what to avoid, the station table with frame numbers and the cue sheet.
2. `{{SLUG}}_greeting-a_20s_1920x1080.mp4` and `{{SLUG}}_greeting-b_20s_1920x1080.mp4`, each also composed for `_1080x1920`, `_1080x1080` and `_1080x1350`.
3. `{{SLUG}}_greeting-a_20s_preview_960x540.mp4` — the half-size preview you reviewed.
4. A poster PNG per version and format, from the greeting frame.
5. The mix as WAV and its stems; the saved EffectCraft project and SoundCraft session.
6. `review.md` — the checks below with their results, and the source and license of every downloaded sound; `handoff.md` — the posting dates from the source, and a review of both versions by someone from the community before they are published.

## Work plan

1. Read the material and the source. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap; the occasion's dates, its proper terms, its customs around greetings and images, and what would offend, each with its source. If `text.txt` or the source is missing, stop here and list what is needed.
2. Decide station 3: with a product, the gathering station shows it; without one, it is left out and its beats go to the wide station (below). Lay out the stations on the beat grid and derive every frame number from the beats.
3. Build the 16:9 master in EffectCraft: the light, the occasion's elements from `elements/` or from light and abstract shapes, the camera path, the greeting. Never draw, generate or imitate a sacred text, script or symbol.
4. With a voice: one line in station 5, recorded with the voice-over skill before the music.
5. Score it in SoundCraft on the same grid, with a marker on every station.
6. Render the preview of version A, review it against **Checks**, fix what fails.
7. Make version B by swapping the text only; compose the other three formats of each on its own; render all eight and the posters; write `review.md` and `handoff.md`.

## Format

- 1920×1080 master, 30 fps, exactly 600 frames (20.0 s), 180° shutter, a 3D camera with depth of field.
- 90 BPM = 20 frames per beat, 30 beats.

## Stations

| # | Station | Beats | Frames | Seconds | What happens |
|---|---|---|---|---|---|
| 1 | Light | 6 | f0–119 | 0.0–4.0 | The sky or light of the occasion's time of day changes slowly; the camera glides laterally; no text. |
| 2 | Elements | 7 | f120–259 | 4.0–8.67 | The occasion's own elements at three depths (the near ones blurred), lighting up one by one on f140, f180 and f220. |
| 3 | Gathering ★ | 7 | f260–399 | 8.67–13.33 | A table or a gathering place in warm light with `{{PRODUCT}}` as one part of it; the camera rises gently. The hero frame. |
| 4 | Wide | 5 | f400–499 | 13.33–16.67 | A tilt upward to a wide, calm view (the bigger picture); a pattern or light turning slowly. |
| 5 | Greeting | 5 | f500–599 | 16.67–20.0 | `{{GREETING_A}}` or `{{GREETING_B}}`, the logo small below it (at most 12 % of the width); the camera comes to rest on f599 only. |

The beats add up to 30 (6 + 7 + 7 + 5 + 5) and the frames to 600.

Without a product: station 3 is left out and station 4 takes its beats, 12 beats, f260–499 (8.67–16.67 s), the hero frame moving to the greeting; the beats then add up to 30 (6 + 7 + 12 + 5).

## Sound

- The same 90 BPM grid with a marker at every station; `{{MUSIC_STYLE}}`, a soft pad with piano or plucked strings, no drums.
- No imitation of the occasion's sacred, liturgical or devotional music and no recorded recitation; music of the occasion only as a licensed recording the user gives.
- A quiet atmosphere and a soft chime as each element lights up, from a free-to-use sound library when the synth cannot make them; the last chord rings out to f599.
- A voice, when there is one, 12–18 dB above the music. Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## Craft rules

- Dates, names and terms only as `{{OCCASION_SOURCE}}` gives them, in the community's own words; nothing about the occasion assumed from another market.
- No sacred text, script, calligraphy or symbol is generated, drawn or traced: such elements come only from the verified files the user gives, placed whole and upright.
- Worship, prayer and religious figures are never props; no people at all unless the user gives photos with consent.
- No prices, offers or calls to buy; the brand appears only as the small logo.
- The greeting exactly as in `text.txt`, in `{{HEADLINE_FONT}}`; a font that has every letter of the greeting's script, checked in the app.
- Each format is composed, not cropped: in 9:16 the greeting in the middle third, nothing in the bottom 20 %.

## Checks

- Every date, name and term in `brief.md` has its source; the greeting matches `text.txt` letter for letter in both versions.
- No generated or imitated script, calligraphy or sacred symbol in any frame (frames every 10 frames looked at zoomed in).
- No fallback font and no missing glyph (the missing-fonts check and a zoomed frame of each greeting).
- The camera's velocity, measured frame by frame: never 0 before f599.
- The logo at most 12 % of the frame's width; no price or offer anywhere.
- Text legible at phone size (a frame rendered 360 px wide); measured loudness and true peak of the mix.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: version, format, length, file, poster, loudness.
