---
name: Occasion menu or offer for a food business (15 s, Reel + Story)
category: Promo video
description: A warm, unpushy 15 s ad for a restaurant, bakery or caterer during an occasion (a holiday, a religious or cultural season, a festival): the special menu, reservations or pre-orders, with a Story version and an optional follow-up variant; cut in FilmCraft from the user's footage of the real food, music from SoundCraft.
skills: promo-video, music-for-video, social-formats, typography
plan_first: false
---
Cut a 15 s ad for the `{{OCCASION}}` menu or offer of `{{BRAND}}` in FilmCraft from the user's footage of the real food: a Reel, a Story composed for itself and, when `{{FOLLOW_UP_OFFER}}` is given, a variant for it in the same rhythm, with calm music made in SoundCraft. The tone is warm and respectful, never pushy, and the occasion is shown as the community that keeps it would recognize it. Use the promo-video skill with music-for-video, social-formats and typography.

## Inputs

- `{{OCCASION}}` — the occasion, in the name the community itself uses (required).
- `{{BRAND}}` — the business (required).
- `{{PRODUCT}}` — the special menu, box or offer for the occasion (required).
- `{{FOLLOW_UP_OFFER}}` — a second offer later in the occasion, such as pre-orders for its closing day (optional; with its deadline from the material).
- `{{GREETING}}` — the greeting for the occasion, exactly as the business wants it written (optional; only from `greeting.txt`, never composed or translated by you).
- `{{AUDIENCE}}` — who keeps the occasion and would book (optional; default: from the business and `{{MARKET}}`).
- `{{MARKET}}` — the place and community the ad is for (optional; default: from `info.txt`).
- `{{CTA}}` — book, pre-order or order (optional; default: from `menu.txt`).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/`.
- `{{LANGUAGE}}` — of the text (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the business and the occasion).
- Material in `{{MATERIAL_FOLDER}}`:
  - `footage/` — the real dishes of the menu, being served and on the table, in warm light (required).
  - `atmosphere/` — the place itself (a window, the lights, the room) (optional; real footage only).
  - `menu.txt` — the menu, prices, times and how to book or order, exactly as they must read (required).
  - `occasion.txt` — the occasion's dates and any times that matter (for example when a daily fast ends), with the official source the user relies on (required when the ad states a date or time).
  - `greeting.txt` — the greeting (optional).
  - `brand/` — the logo and the fonts.

## Deliverables

1. `brief.md` — the filled brief, the occasion's dates and times with their source, the hook candidates with scores, the shot table with frames.
2. `{{SLUG}}_instagram-reel_15s_1080x1920.mp4` and `{{SLUG}}_instagram-story_15s_1080x1920.mp4`.
3. With `{{FOLLOW_UP_OFFER}}`: `{{SLUG}}_follow-up_instagram-reel_15s_1080x1920.mp4`.
4. A half-size preview of the Reel, a poster PNG per file, the music as WAV, the saved FilmCraft project and SoundCraft session.
5. `review.md` — the checks below with their results, and every word or image you left out because you could not confirm it was appropriate.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If there is no footage of the food or no `menu.txt`, stop here and list what is needed; a date or time the ad states needs `occasion.txt` and its source.
2. Read up on the occasion in the user's material and the sources the user gives: its own terms, what is customary to show and what is not; note in `brief.md` what you will avoid.
3. Write at least five "moment" hooks (the table being set, a dish served, the first light of the evening), none pushy; score them as the promo-video skill does and keep the best.
4. Cut the Reel on the frames below; compose the Story for itself; cut the follow-up variant in the same rhythm with its own dishes and end card.
5. Make calm music in SoundCraft on the grid; place it under the food's own sounds.
6. Render the preview, review against **Checks**, fix; render all, write `review.md`.

## Format

- 1080×1920, 30 fps, exactly 450 frames (15.0 s) each.
- 120 BPM in a slow half-time feel = 15 frames per beat, 30 beats; every cut on a beat.

## Beats

| # | Beat | Frames | Seconds | What happens |
|---|---|---|---|---|
| 1 | Hook | f0–89 | 0.0–3.0 | The moment, already in motion on f0; the hook on screen. |
| 2 | Menu | f90–269 | 3.0–9.0 | Four dishes, 45 frames each, each named as in `menu.txt`. |
| 3 | Re-hook | f270–329 | 9.0–11.0 | The price per person or the serving time, only as `menu.txt` and `occasion.txt` state them. |
| 4 | End card | f330–449 | 11.0–15.0 | How to book or order and the contact from `menu.txt`, the logo, `{{GREETING}}` when given. |

The frames add up to 450 (90 + 180 + 60 + 120).

## Sound

- Calm and warm, sparse, no hard hits; the food's own sounds (a pour, a crust breaking) kept.
- No imitation of a call to prayer, hymns, chant or liturgical music, and nothing sacred as a sound effect.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## Craft rules

- The occasion's dates and times only from `occasion.txt` and its source; the greeting only from `greeting.txt`, in its exact spelling.
- No sacred text, script, calligraphy or symbol unless it comes from a verified file the user gives; never generated, never decorative.
- Worship and prayer are never a prop: no people praying, no places of worship as a backdrop for selling.
- Only real food from this business; no stock or generated dishes. The atmosphere is the real place.
- Warm, inviting hooks; no "hurry", no countdown pressure.
- The Story keeps the text inside the Stories safe area of the skill social-formats, with the bottom clear for a link sticker the user adds.
- Prices, times and contacts character for character as in `menu.txt`.

## Checks

- Every export exactly 450 frames; every cut on a beat (frame numbers divisible by 15).
- Every price, time, date and contact compared with `menu.txt` and `occasion.txt`; the greeting compared with `greeting.txt`.
- Frames from every beat checked for symbols, script or imagery that the material does not supply; none.
- The slideshow test on the first 3 s; no fallback font; text readable at phone size.
- Measured loudness and true peak.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: file, frames, poster, loudness, and the sources of the dates.
