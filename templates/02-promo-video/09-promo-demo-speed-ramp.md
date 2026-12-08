---
name: Product demo with speed ramp (30 s + 15 s, 9:16 + 1:1)
category: Promo video
description: A demo ad for a product that has to be shown step by step without being boring (an appliance, a tool, a device): the result first, three steps with speed ramps and a slow-motion payoff, cut in FilmCraft from the user's footage of one real use, music from SoundCraft.
skills: promo-video, music-for-video, voice-over, social-formats, typography
plan_first: false
---
Cut a 30 s demo ad and a 15 s cut for `{{PRODUCT}}` by `{{BRAND}}` in FilmCraft from the user's footage of one complete, real use: the result first, then how it works in three steps, the boring parts sped through and the payoff in slow motion, over music made in SoundCraft. Use the promo-video skill with music-for-video, social-formats and typography, and voice-over only when `{{VOICE_OVER}}` asks for it.

## Inputs

- `{{PRODUCT}}` — the product as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{KEY_MESSAGE}}` — the result the demo proves (optional; default: the result in the footage).
- `{{STEP_1}}`, `{{STEP_2}}`, `{{STEP_3}}` — the three steps in 2–4 words each (optional; default: from the footage).
- `{{VOICE_OVER}}` — yes or no (optional; default: no); yes means one narrated line per step.
- `{{CTA}}` and `{{URL}}` — the end card's call to action and address.
- `{{TONE}}` — three words (optional; default: from the brand).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/`.
- `{{LANGUAGE}}` — of the text and the voice (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `footage/` — one complete use from start to finish, plus close-ups; 60 fps or more for the slow motion (required).
  - `photos/` — the product on a clean background.
  - `specs.txt` — exact data (time, capacity, power) with sources.
  - `brand/` — the logo and the fonts.

## Deliverables

1. `brief.md` — the filled brief, the hook candidates with scores, the shot tables of both cuts (beat, frames, source, in and out, speed).
2. `{{SLUG}}_instagram-reel_30s_1080x1920.mp4`, `{{SLUG}}_instagram-reel_15s_1080x1920.mp4`, `{{SLUG}}_instagram-feed_30s_1080x1080.mp4`.
3. With a voice-over: `vo-script.md` and the voice clips.
4. A half-size preview of the 30 s cut, a poster PNG per file, the music as WAV, the saved FilmCraft project and SoundCraft session.
5. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If there is no footage of a real use, stop here and list what is needed.
2. Write at least five hooks, result first among them; a time in the hook only when `specs.txt` measures it. Score them as the promo-video skill does, keep the best.
3. Log the footage into the three steps and their key moments; note each clip's frame rate.
4. Cut the 30 s sequence on the frames below; then the 15 s from the same shots.
5. With a voice-over, record one line per step with the narrator before the music. Make the music in SoundCraft; place it.
6. Render the preview, review against **Checks**, fix. Compose the 1:1 version for itself, render all, write `review.md`.

## Format

- 30 fps output; 30 s = 900 frames, 15 s = 450 frames.
- 120 BPM = 15 frames per beat.

## Beats

30 s:

| # | Beat | Frames | Seconds | What happens |
|---|---|---|---|---|
| 1 | Result first | f0–89 | 0.0–3.0 | The finished result on f0, the hook on screen. |
| 2 | Step 1 | f90–239 | 3.0–8.0 | `{{STEP_1}}`: wide, then a 140 % punch-in on the detail over 4 frames. |
| 3 | Step 2 | f240–419 | 8.0–14.0 | `{{STEP_2}}`: a speed ramp, 300 % through the dull part, back to 100 % on the key moment. |
| 4 | Step 3 | f420–599 | 14.0–20.0 | `{{STEP_3}}`: 50 % slow motion on the result, a freeze frame with one word. |
| 5 | Proof | f600–749 | 20.0–25.0 | A re-hook and a number from `specs.txt` counting up; none, then the result from a second angle. |
| 6 | End card | f750–899 | 25.0–30.0 | The product photo, logo, `{{CTA}}`, `{{URL}}`. |

The frames add up to 900 (90 + 150 + 180 + 180 + 150 + 150).

15 s:

| # | Beat | Frames | Seconds | What happens |
|---|---|---|---|---|
| 1 | Result first | f0–89 | 0.0–3.0 | The same hook. |
| 2 | Steps | f90–269 | 3.0–9.0 | The three steps, 60 frames each, the key moment of each. |
| 3 | Proof | f270–359 | 9.0–12.0 | The number from `specs.txt` or the slow-motion payoff. |
| 4 | End card | f360–449 | 12.0–15.0 | Logo, `{{CTA}}`, `{{URL}}`. |

The frames add up to 450 (90 + 180 + 90 + 90).

## Sound

- The product's own sounds (a hum, a click) kept and lifted on the steps; a whoosh on the speed ramp; one beat of silence (15 frames) before the slow motion; the music's peak on the end card.
- With a voice-over: the music 12–18 dB under it. Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## Craft rules

- Every step is shown on the product, not explained in text; a step counter "1/3, 2/3, 3/3" in the top-left of the safe band.
- Slow motion only from footage shot at 60 fps or more (50 % at 60 fps); from 30 fps footage hold real speed and use a freeze frame instead; never blended frames.
- A speed ramp eases in and out over 4–6 frames; one ramp per step at most.
- Data only from `specs.txt`; no time or capacity the user did not measure.
- Every format composed for itself; text inside the safe band of the skill social-formats.

## Checks

- Exact frame counts (900, 450, 900).
- The slow-motion clip's source frame rate is 60 fps or more (from the media's properties).
- The slideshow test on the first 3 s; every step visible on the product in frames at its start and end.
- Every number compared with `specs.txt`; no fallback font; text readable at phone size.
- Measured loudness and true peak.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: cut, format, file, frames, poster, loudness.
