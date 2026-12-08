---
name: Process as proof, no reviews (20 s, 9:16 + 4:5)
category: Promo video
description: A 20 s ad for a food or craft business (a restaurant, a bakery, a workshop) where the proof of quality is the making itself, filmed up close, with no reviews, ratings or quotes; cut in FilmCraft from the user's footage, the place's own sounds leading the music.
skills: promo-video, music-for-video, social-formats, typography
plan_first: false
---
Cut a 20 s ad for `{{PRODUCT}}` by `{{BRAND}}` in FilmCraft from the user's footage of the making: the proof of quality is what the camera sees, fresh, by hand, up close, with no reviews, ratings or quotes. The place's own sounds lead; a quiet music bed made in SoundCraft sits under them. Use the promo-video skill with music-for-video, social-formats and typography.

## Inputs

- `{{PRODUCT}}` — what is made and sold (a dish, a bread, a piece of craft) (required).
- `{{BRAND}}` — the business (required).
- `{{AUDIENCE}}` — who should come or order (optional; default: people nearby who would buy `{{PRODUCT}}`).
- `{{HOOK}}` — the first line on screen (optional; default: the best of the candidates).
- `{{CTA}}` — the end card's call to action (optional; default: book, order or visit, from `info.txt`).
- `{{TONE}}` — three words (optional; default: from the brand).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/`.
- `{{LANGUAGE}}` — of the text (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the business).
- Material in `{{MATERIAL_FOLDER}}`:
  - `footage/` — the making, with macro shots (steam, a crust breaking, a pour, a tool at work) and the product going out (required).
  - `facts.txt` — true facts about the process (times, sources of ingredients or materials), each as it must read.
  - `info.txt` — address, opening hours, how to order or book, prices if any.
  - `brand/` — the logo and the fonts.

## Deliverables

1. `brief.md` — the filled brief, the hook candidates with scores, the shot table (beat, frames, source, in and out, the fact shown).
2. `{{SLUG}}_instagram-reel_20s_1080x1920.mp4` and `{{SLUG}}_instagram-feed_20s_1080x1350.mp4`.
3. A half-size preview of the 9:16 cut, a poster PNG per file (the macro shot), the music as WAV, the saved FilmCraft project and SoundCraft session.
4. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If there is no footage of the making, stop here and list what is needed: stock never stands in for the product.
2. Find the one macro shot that cannot be faked; write at least five "detail" hooks around it, score them as the promo-video skill does, keep the best.
3. Cut the 9:16 sequence on the frames below, each process shot paired with one fact from `facts.txt`.
4. Make a quiet bed in SoundCraft on the grid, mixed under the place's own sounds.
5. Render the preview, review against **Checks**, fix. Compose the 4:5 version for itself, render both, write `review.md`.

## Format

- 30 fps, exactly 600 frames (20.0 s).
- 120 BPM in a half-time feel = 15 frames per beat, 40 beats; every cut on a beat.

## Beats

| # | Beat | Frames | Seconds | What happens |
|---|---|---|---|---|
| 1 | Hook | f0–89 | 0.0–3.0 | The macro shot, already moving on f0; `{{HOOK}}` on screen. |
| 2 | Process | f90–269 | 3.0–9.0 | Four shots of 45 frames, each with one fact from `facts.txt`. |
| 3 | Served | f270–389 | 9.0–13.0 | The product goes out, cut on the action (a hand sets it down, the first bite or touch). |
| 4 | Re-hook | f390–479 | 13.0–16.0 | A second detail, or a price only if `info.txt` states it. |
| 5 | End card | f480–599 | 16.0–20.0 | Logo, address, `{{CTA}}` with the way to order or book from `info.txt`. |

The frames add up to 600 (90 + 180 + 120 + 90 + 120).

## Sound

- The place's sounds lead (sizzling, a knife on a board, a tool); the music sits under them and peaks on the end card.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## Craft rules

- No ratings, stars, review quotes or awards: the process is the proof.
- Warm light, a dark background, macro: the texture carries the ad; one strong move per shot.
- A guest's or customer's face only with their consent; otherwise hands and the product.
- Facts only from `facts.txt`, prices and hours only from `info.txt`.
- Every format composed for itself; text inside the safe band of the skill social-formats.

## Checks

- Both exports exactly 600 frames; every cut on a beat (frame numbers divisible by 15).
- No rating, star, quote or award anywhere in the video.
- Every fact compared with `facts.txt` and every price or hour with `info.txt`.
- The slideshow test on the first 3 s; no fallback font; text readable at phone size.
- Measured loudness and true peak.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: format, file, frames, poster, loudness.
