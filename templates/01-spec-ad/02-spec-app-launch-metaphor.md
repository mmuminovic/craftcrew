---
name: App launch through a metaphor world (20 s, one-take)
category: Spec ad
description: A 20 s one-take launch spot for an app that sells a feeling rather than a feature list: the world is a metaphor of the problem, the app puts it in order and its real screens appear once it is set up. Built in EffectCraft and SoundCraft, in four aspect ratios.
skills: spec-ad, music-for-video, typography, social-formats
plan_first: false
---
Build a 20 s one-take spec ad for the app `{{PRODUCT}}` by `{{BRAND}}` in EffectCraft, with its music in SoundCraft: the world is made of `{{METAPHOR}}`, a visual metaphor of the problem the app solves; as the camera passes through, the elements line up into order, the app's icon lands in the middle of them and three real screens prove it. Use the spec-ad skill, with music-for-video, typography and social-formats.

## Inputs

- `{{PRODUCT}}` — the app, as it is called in the store (required).
- `{{BRAND}}` — the company behind it (optional; default: the app's own name).
- `{{AUDIENCE}}` — who the spot is for (optional; default: from the app's material).
- `{{KEY_MESSAGE}}` — the feeling the app gives, one idea without "and" (optional; default: from the material).
- `{{METAPHOR}}` — the physical stand-in for the problem: loose pieces that can visibly line up (optional; default: chosen from the problem and written in `brief.md` as ASSUMPTION).
- `{{HOOK}}` — 3–6 words that open the spot (optional; default: written from the problem).
- `{{PROBLEM}}` — the tension in at most five words (optional; default: written from the material).
- `{{BENEFIT_1}}`, `{{BENEFIT_2}}`, `{{BENEFIT_3}}` — one benefit per screen, up to five words each (optional; default: written from what each screen shows).
- `{{CTA}}` and `{{URL}}` — the end card's call to action and address (`{{URL}}` only from the material).
- `{{TONE}}` — three words (optional; default: from the brand); `{{AVOID}}` — what the spot must not look or sound like (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; never guessed when the brand has them.
- `{{MUSIC_STYLE}}` — the style of the score (optional; default: a cluttered texture that resolves into a clean groove at the reveal).
- `{{VOICE_OVER}}` — yes or no (optional; default: no).
- `{{LANGUAGE}}` — of the on-screen text and the voice (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the app).
- Material in `{{MATERIAL_FOLDER}}`:
  - `screens/` — real app screens as PNG at the device's native size, at least three that show the benefits (required).
  - `brand/` — the app icon (PNG with transparency, required), the logo, the fonts (.ttf/.otf), and the official store badges if the end card should carry them.
  - `elements/` — cut-out pieces for the metaphor, if the user has them (optional).
  - `proof.txt` — facts the spot may state, each with its source (optional).

## Deliverables

1. `brief.md` — the filled brief, the station table with frame numbers and the cue sheet.
2. `{{SLUG}}_spec-ad_20s_1920x1080.mp4` and the same spot composed for `_1080x1920`, `_1080x1080` and `_1080x1350`.
3. `{{SLUG}}_spec-ad_20s_preview_960x540.mp4` — the half-size preview you reviewed before the final render.
4. A poster PNG per format, from the hero frame (the icon in the ordered grid).
5. The mix as WAV and its stems; the voice-over clips and `vo-script.md` when there is a voice; the saved EffectCraft project and SoundCraft session.
6. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice you made, MISSING for every gap. If the app icon or three real screens are missing, stop here and list what is needed: never draw UI the app does not have.
2. Choose the metaphor's pieces and how they line up (a grid, a row, a stack); lay out the stations on the beat grid (below) and derive every frame number from the beats.
3. Build the metaphor's pieces: from `elements/` when the user gave them, otherwise from shape layers with a texture (paper, thread, tiles) in EffectCraft.
4. Build the 16:9 master: the 2.5D layers, the camera path, the screens as panels, the text.
5. With a voice-over, write `vo-script.md` (one line per station at most, never over the impact) and record it with the voice-over skill before the music.
6. Score it in SoundCraft on the same grid, with a marker on every station.
7. Render the preview, review it against **Checks**, fix what fails.
8. Compose the other three formats each on its own, render all four and the posters, write `review.md`.

## Format

- 1920×1080 master, 30 fps, exactly 600 frames (20.0 s), 180° shutter, a 3D camera with depth of field.
- 90 BPM = 20 frames per beat, 30 beats.

## Stations

| # | Station | Beats | Frames | Seconds | What happens |
|---|---|---|---|---|---|
| 1 | Hook | 4 | f0–79 | 0.0–2.67 | The camera is already gliding through a cloud of the metaphor's pieces (near, mid, far). `{{HOOK}}`, first word on f0. |
| 2 | Problem | 5 | f80–179 | 2.67–6.0 | The pieces at their densest; `{{PROBLEM}}`. On f160 the first pieces start to line up: the first sign of the turn. |
| 3 | Reveal ★ | 8 | f180–339 | 6.0–11.33 | The app icon lands in the middle on f200 and the pieces settle into order around it. `{{PRODUCT}}` on f220, `{{KEY_MESSAGE}}` on f240. The hero frame. |
| 4 | Screens | 9 | f340–519 | 11.33–17.33 | Three real screens as floating panels with rounded corners, staggered in depth; the camera glides from one to the next, 3 beats each (f340, f400, f460). Under each, `{{BENEFIT_1}}`, `{{BENEFIT_2}}`, `{{BENEFIT_3}}`. |
| 5 | End card | 4 | f520–599 | 17.33–20.0 | A pull back: the icon, `{{CTA}}` and `{{URL}}`, the store badges only from `brand/`; the camera comes to rest on f599 only. |

The beats add up to 30 (4 + 5 + 8 + 9 + 4) and the frames to 600.

Transitions:
- T1 (stations 1→2): lateral, 2,800 px, f60–100, velocity peak near f80.
- T2 (stations 2→3): a push into depth through the lined-up pieces, 4,000 px, f150–200, velocity peak near f175; near pieces fade out before they reach the lens.

## Sound

- The same 90 BPM grid with a marker at every station; `{{MUSIC_STYLE}}`, so the sound goes from disorder to order with the picture.
- A soft pop for each piece that snaps into line, 12–18 dB below the impact; a whoosh whose peak lands on the measured velocity peak of T1 and of T2 (at most 2 frames off); half a beat of silence before the icon (f190–199); the impact on f200.
- A voice, when there is one, 12–18 dB above the music, never over f200.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## Craft rules

- One feeling per spot: the hook, the reveal and the end card all say `{{KEY_MESSAGE}}`.
- The metaphor must be readable in one second without words: physical pieces that are clearly disordered and can visibly line up. Order arrives with the app, never before it.
- Lateral means "meanwhile", into depth means "inside", back means "the bigger picture". Drift 1–2 px per frame on a station, glide 30–60, whip 90–160; linear paths between keys, no overshoot; focus on the station plane, a rack focus only as a planned event.
- Screens are the app's real screens, placed whole, never redrawn or edited; demo data only, no real person's data.
- Headlines in `{{HEADLINE_FONT}}`, body in `{{BODY_FONT}}`; one accent word per station in `{{ACCENT_COLOR}}`.
- Each format is composed, not cropped: in 9:16 the screens are larger and one at a time, the text above them, nothing in the bottom 20 % (the platform's controls).
- Store badges only as the official files from `brand/`, only for stores the app is in; facts only from `proof.txt`.

## Checks

- The camera's velocity, measured frame by frame through every transition: never 0 before f599.
- Frames saved at every arrival, departure and velocity peak, looked at side by side: depth in every frame, no layer crossing the lens.
- Every screen sharp and legible at phone size in 9:16 (render a frame at 360 px wide and read it).
- The whooshes within 2 frames of the measured peaks; the impact on f200.
- Measured loudness and true peak of the mix.
- Every screen matches a file in `screens/`; every fact found in `proof.txt`.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: format, length, file, poster, measured peaks, whoosh offset, loudness.
