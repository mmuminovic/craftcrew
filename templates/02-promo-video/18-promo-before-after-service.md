---
name: Before/after service ad (15 s, 9:16 + 1:1)
category: Promo video
description: A 15 s ad for a service with a visible result (cleaning, painting, renovation, detailing, gardening) built on the user's real before and after shots from the same angle, which are both the hook and the proof; made in EffectCraft with music from SoundCraft, in 9:16 and 1:1.
skills: promo-video, music-for-video, social-formats, typography
plan_first: false
---
Make a 15 s ad for `{{PRODUCT}}` by `{{BRAND}}` in EffectCraft built on real before and after shots of the business's own jobs: a wipe from before to after in the first 1.5 s, the work in quick shots, two more pairs, an end card, with music made in SoundCraft. Use the promo-video skill with music-for-video, social-formats and typography.

## Inputs

- `{{PRODUCT}}` — the service (required).
- `{{BRAND}}` — the business (required).
- `{{AUDIENCE}}` — who books it (optional; default: from the service and the area).
- `{{SERVICE_AREA}}` — where the business works, from `info.txt`.
- `{{HOOK}}` — the first line on screen (optional; default: the best of the candidates).
- `{{CTA}}` — the end card's call to action (optional; "free" only if `info.txt` says the estimate is free).
- `{{TONE}}` — three words (optional; default: from the brand).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/`.
- `{{LANGUAGE}}` — of the text (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the business).
- Material in `{{MATERIAL_FOLDER}}`:
  - `before/` and `after/` — at least three pairs of real jobs, photos or footage, each pair from the same angle and, ideally, the same time of day (required).
  - `consents.txt` — the owner's permission for each place or object shown (required).
  - `process/` — 2–4 short clips of the work (optional).
  - `info.txt` — phone, service area, what the estimate costs.
  - `brand/` — the logo and the fonts.

## Deliverables

1. `brief.md` — the filled brief, the pairs chosen (with their consent), the hook candidates with scores, the beat table with frames.
2. `{{SLUG}}_instagram-reel_15s_1080x1920.mp4` and `{{SLUG}}_instagram-feed_15s_1080x1080.mp4`.
3. A half-size preview of the 9:16 cut, a poster PNG per file (the frame halfway through the first wipe), the music as WAV, the saved EffectCraft project and SoundCraft session.
4. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If there are not three real pairs with consent, stop here and list what is needed: an "after" is never generated or retouched.
2. Align every pair: the same scale and position, so the wipe shows only the change (check the marks on the wall or the floor).
3. Write at least five before/after hooks, score them as the promo-video skill does, keep the best.
4. Build the 9:16 composition in EffectCraft on the frames below.
5. Make the music in SoundCraft on the grid, a whoosh on every wipe; place it.
6. Render the preview, review against **Checks**, fix. Compose 1:1 for itself, render both, write `review.md`.

## Format

- 30 fps, exactly 450 frames (15.0 s).
- 120 BPM = 15 frames per beat, 30 beats.

## Beats

| # | Beat | Frames | Seconds | What happens |
|---|---|---|---|---|
| 1 | Hook | f0–44 | 0.0–1.5 | The strongest pair: a wipe from before to after, the line moving left to right; `{{HOOK}}` on screen. |
| 2 | Work | f45–179 | 1.5–6.0 | Three quick shots of 30 frames and one speed-ramped shot of 45 frames on the most satisfying moment. |
| 3 | Pairs | f180–329 | 6.0–11.0 | Two more pairs, 75 frames each, each with its own transition (a wipe, a split screen, a zoom-through); a re-hook. |
| 4 | End card | f330–449 | 11.0–15.0 | Logo, `{{CTA}}`, the phone and `{{SERVICE_AREA}}` from `info.txt`. |

The frames add up to 450 (45 + 135 + 150 + 120).

## Sound

- A whoosh on every wipe, peaking as the line crosses the middle; the work's own sounds (spray, a roller, a brush); the music's peak on the end card.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## Craft rules

- Before and after get the same grade: never darken the before or brighten the after beyond what the camera saw.
- Only real jobs of this business, with the owner's permission; no generated, stock or retouched result.
- A pair with a different angle is not a before/after; leave it out.
- Prices, "free" and the service area only as `info.txt` states them.
- Every format composed for itself; text inside the safe band of the skill social-formats.

## Checks

- Both exports exactly 450 frames.
- Each pair side by side at the same frame: the same place (fixed marks line up) and the same grade settings.
- Every pair traced to `consents.txt`.
- The slideshow test on the first 3 s; no fallback font; text readable at phone size.
- Measured loudness and true peak; the whoosh peaks within 2 frames of each wipe's midpoint.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: format, file, frames, pairs used, poster, loudness.
