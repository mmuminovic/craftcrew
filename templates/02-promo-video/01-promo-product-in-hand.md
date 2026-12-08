---
name: Product in hand (Reels/TikTok, 15 s, 9:16)
category: Promo video
description: A 15 s creator-style vertical ad for a product that sells when people see it working (a gadget, cosmetics, a kitchen tool), cut in FilmCraft from the user's own phone footage and scored in SoundCraft, one file for Reels, TikTok and Shorts.
skills: promo-video, music-for-video, social-formats, typography
plan_first: false
---
Cut a 15 s vertical ad for `{{PRODUCT}}` by `{{BRAND}}`, aimed at `{{AUDIENCE}}`, in FilmCraft from the user's own footage of the product in hand, with its music made in SoundCraft. It looks like a creator shot it on a phone, not like a TV spot. Use the promo-video skill (hooks, the first 3 seconds, edit grammar), with music-for-video, social-formats and typography.

## Inputs

- `{{PRODUCT}}` — the product as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{AUDIENCE}}` — who the ad is for (optional; default: from the product and the material).
- `{{KEY_MESSAGE}}` — the one result the ad shows (optional; default: the clearest result visible in the footage).
- `{{CTA}}` — one verb phrase for the end card (optional; default: written from the offer or the product page); `{{URL}}` only from the material.
- `{{OFFER}}` — a discount or bundle (optional; only from the material).
- `{{TONE}}` — three words (optional; default: from the brand).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; never guessed when the brand has them.
- `{{LANGUAGE}}` — of the on-screen text (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `footage/` — vertical phone footage, 1080×1920 or larger: the product in hand, in use, the result (required).
  - `photos/` — the product on a clean background, for the end card.
  - `brand/` — the logo (SVG or PNG) and the fonts.
  - `proof.txt` — facts the ad may state, each with its source.

## Deliverables

1. `brief.md` — the filled brief, the hook candidates with their scores, the first 3 s frame by frame, and the shot table (beat, frames, source file, in and out point).
2. `{{SLUG}}_instagram-reel_15s_1080x1920.mp4` — the final; text inside the safe band common to Reels, TikTok and Shorts, so the same file serves all three.
3. `{{SLUG}}_instagram-reel_15s_preview_540x960.mp4` — the half-size preview you reviewed first.
4. `{{SLUG}}_instagram-reel_15s_1080x1920.png` — the poster, the hook's strongest frame.
5. The music as WAV with a separate sound-effects stem; the saved FilmCraft project and SoundCraft session.
6. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice you made, MISSING for every gap. If there is no footage of the product in use, stop here and list what is needed (one continuous clip of about 10 s of the product being used is the minimum): stock or generated footage never stands in for the product.
2. Write at least five hooks of different types (demo in hand, result first, POV pain, stop doing X, challenge), score them as the promo-video skill does and keep the best. Write its first 3 s frame by frame.
3. Pick the shots from `footage/` for every beat (below), with in and out points; check that they add up to 450 frames.
4. Cut it in FilmCraft (1080×1920, 30 fps): the hook text from f0, the kinetic text, the punch-ins, the end card.
5. Make the music in SoundCraft on the beat grid (below), place it under the cut with the product's own sound kept.
6. Render the preview and the frames of the slideshow test, review against **Checks**, fix what fails.
7. Render the final and the poster, write `review.md`.

## Format

- 1080×1920, 30 fps, exactly 450 frames (15.0 s), MP4 H.264 with AAC audio.
- 120 BPM = 15 frames per beat, 30 beats.

## Beats

| # | Beat | Frames | Seconds | What happens |
|---|---|---|---|---|
| 1 | Stop the thumb | f0–14 | 0.0–0.5 | The hand is already moving with the product (the shot starts mid-motion); the hook text, 3–7 words, is on screen from f0. |
| 2 | Open the loop | f15–44 | 0.5–1.5 | The line that makes them want the answer; a 130 % punch-in on the key detail over 4 frames. |
| 3 | Tease the payoff | f45–89 | 1.5–3.0 | A glimpse of the result, on a second cut. |
| 4 | Pay off | f90–209 | 3.0–7.0 | The hook's promise answered at once, shown in the product, not explained. |
| 5 | Escalate | f210–329 | 7.0–11.0 | 4–5 quick shots of 24–30 frames that add up to 120; a re-hook (a second use, a counter "2/3"). |
| 6 | Proof | f330–389 | 11.0–13.0 | One fact from `proof.txt`; no fact, then a second result on camera. |
| 7 | End card | f390–449 | 13.0–15.0 | The product photo, the logo, `{{CTA}}` and `{{URL}}`, `{{OFFER}}` only from the material. |

The frames add up to 450 (15 + 30 + 45 + 120 + 120 + 60 + 60).

## Sound

- The 120 BPM grid; a hit on f0, a whoosh on every fast move, the music's peak on f390, the last hit ending by f449 with no tail past it.
- The product's own sound from the footage (a click, a pour, a rustle) kept under the music.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP. The ad still works muted.

## Craft rules

- Native, not polished: handheld footage, natural light, text styled like a creator's; one strong move per shot.
- Text comes in phrase by phrase on the spoken word or the beat (a 4–8 frame scale or slide with an ease-out), on a panel, outline or soft shadow, inside the common safe band of the skill social-formats.
- If the footage has the same move from several angles, cut on the action instead of jumping; if it has a face saying a line to camera, score it as a hook candidate.
- Every shot is real footage of this product; facts only from `proof.txt`, no ratings, numbers or quotes otherwise.
- One idea: the hook, the payoff and the end card say the same thing.

## Checks

- Length exactly 450 frames in the export.
- The slideshow test: frames at 0.0, 0.5, 1.0, 1.5, 2.0 and 3.0 s side by side, each different from the one before; f0 not black, not a logo.
- The stranger test on f0 rendered 360 px wide: the hook is readable and the product is visible.
- No fallback font (the typography skill's check in FilmCraft and on a zoomed frame).
- All text and the CTA inside the safe band on frames from every beat.
- Measured loudness and true peak of the mix.
- Every on-screen fact found in `proof.txt`.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: file, length in frames, poster, hook (type and line), loudness, true peak.
