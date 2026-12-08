---
name: Local business bumper (YouTube, 6 s, 16:9 + 9:16)
category: Promo video
description: An unskippable 6 s YouTube bumper and a matching 6 s Story for a local business (a salon, a bakery, a garage, a studio): one idea, one or two shots of the real place, no intro. Cut in FilmCraft from the user's footage, with music from SoundCraft.
skills: promo-video, music-for-video, social-formats, typography
plan_first: false
---
Cut a bumper of exactly 6 s for `{{BRAND}}`, a local business offering `{{PRODUCT}}`, in FilmCraft from the user's own footage of the place, in 16:9 for YouTube and composed again in 9:16 for Stories, with music made in SoundCraft. One idea, one or two shots, no intro. Use the promo-video skill (its bumper rules and hooks) with music-for-video, social-formats and typography.

## Inputs

- `{{BRAND}}` — the business name exactly as in `info.txt` (required).
- `{{PRODUCT}}` — what the business offers, in a few words (required).
- `{{AUDIENCE}}` — who should come in (optional; default: people near the business who need `{{PRODUCT}}`).
- `{{HOOK}}` — at most three words on the first shot (optional; default: written from the strongest shot).
- `{{CTA}}` — the end card's call to action, one short phrase (optional; default: written from the business type).
- `{{TONE}}` — three words (optional; default: from the brand).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/`; never guessed when the brand has them.
- `{{LANGUAGE}}` — of the on-screen text (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the business name).
- Material in `{{MATERIAL_FOLDER}}`:
  - `footage/` — 2–4 short clips from the place, the work happening (required); shot with room around the subject so it can be framed both ways.
  - `brand/` — the logo and the fonts.
  - `info.txt` — the address, opening hours and phone, exactly as they must read (required for the end card).

## Deliverables

1. `brief.md` — the filled brief, the hook candidates with their scores, the shot table (frames, source file, in and out point) for both formats.
2. `{{SLUG}}_youtube-bumper_6s_1920x1080.mp4` and `{{SLUG}}_instagram-story_6s_1080x1920.mp4`.
3. A half-size preview of the 16:9 cut and a poster PNG per format.
4. The music as WAV; the saved FilmCraft project (one sequence per format) and SoundCraft session.
5. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice you made, MISSING for every gap. If there is no footage of the place or `info.txt` is missing, stop here and list what is needed: stock never stands in for the business.
2. Pick the strongest shot (the moment someone would retell) and write at least five hooks for it; score them as the promo-video skill does and keep the best.
3. Cut the 16:9 sequence on the frames below; compose the 9:16 sequence for itself (reframed, never stretched).
4. Make the music in SoundCraft, exactly 180 frames long, and place it in both sequences.
5. Render the preview, review against **Checks**, fix; render both finals and the posters, write `review.md`.

## Format

- 1920×1080 and 1080×1920, 30 fps, exactly 180 frames (6.0 s) each.
- 120 BPM = 15 frames per beat, 12 beats.

## Beats

| # | Beat | Frames | Seconds | What happens |
|---|---|---|---|---|
| 1 | Hook | f0–59 | 0.0–2.0 | The strongest shot, already in motion; `{{HOOK}}` on screen from f0; a hit on f0. |
| 2 | The moment | f60–119 | 2.0–4.0 | A punch-in on the detail or a speed ramp from 100 % to 50 % on the result; one word on screen. |
| 3 | End card | f120–179 | 4.0–6.0 | The logo, `{{CTA}}` and the short address from `info.txt`; the logo on screen for all 60 frames. |

The frames add up to 180 (60 + 60 + 60).

## Sound

- The music exactly 180 frames, energy from f0, an impact on f0 and on f120, no tail past f179.
- The place's own sound (scissors, an oven door, a tool) kept under it where it helps.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## Craft rules

- One idea only; no intro, no logo first, no opening hours in the hook.
- 16:9: text center-left, clear of the corner where YouTube draws its controls; 9:16: text inside the safe band of the skill social-formats.
- When a shot has no room for 9:16, put it over a blurred, enlarged copy of itself; never stretch it.
- A 50 % speed ramp only from footage shot at 60 fps or more; from 30 fps footage use a punch-in instead.
- The name, address and phone character for character as in `info.txt`.

## Checks

- Both exports exactly 180 frames.
- Frames at 0.0, 1.0, 2.0, 3.0, 4.0 and 5.9 s side by side for each format: f0 already moving with the hook readable, the logo visible from f120 to f179.
- Muted, a stranger can say what the business offers from the frames alone.
- No fallback font; text readable at phone size (a frame rendered 360 px wide).
- Name, address and phone compared with `info.txt`.
- Measured loudness and true peak.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: format, file, frames, poster, loudness, true peak.
