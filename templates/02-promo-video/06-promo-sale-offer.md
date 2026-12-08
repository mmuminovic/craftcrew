---
name: Sale or offer ad (10 s + 15 s, 9:16 + 4:5 + 1:1)
category: Promo video
description: A sale, promotion, store opening or bundle deal where the offer itself is the hook and a real end date gives the urgency: a 15 s and a 10 s cut built in EffectCraft from the user's product cut-outs and exact prices, music from SoundCraft, in 9:16, 4:5 and 1:1.
skills: promo-video, music-for-video, social-formats, typography
plan_first: false
---
Make an ad for `{{OFFER}}` at `{{BRAND}}`, valid until `{{DEADLINE}}`, in EffectCraft: a 15 s and a 10 s cut where the offer is on screen from the first frame, the products and their prices come in on the beat, and the end card carries the terms, with music made in SoundCraft. Use the promo-video skill with social-formats, music-for-video and typography.

## Inputs

- `{{OFFER}}` — the offer exactly as `offer.txt` states it (required).
- `{{BRAND}}` — the store or brand (required).
- `{{DEADLINE}}` — the last day of the offer, from `offer.txt` (required).
- `{{SALE_NAME}}` — the brand's own name for the promotion (optional; never another company's promotion name).
- `{{OCCASION}}` — the occasion the sale is tied to (optional; when given, its dates come from a source the user gives and its name is the one the user uses).
- `{{AUDIENCE}}` — who buys (optional; default: from the brand).
- `{{CTA}}` and `{{URL}}` — the end card's call to action and the shop's address or web address.
- `{{TONE}}` — three words (optional; default: from the brand).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/`; prices in a font with tabular figures.
- `{{LANGUAGE}}` — of the text (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the brand and the offer).
- Material in `{{MATERIAL_FOLDER}}`:
  - `products/` — 6–10 products cut out (PNG with transparency) or photographed on a model (required).
  - `offer.txt` — the offer, its terms, its dates and, per product, the old and new price exactly as they must read (required).
  - `footage/` — the store or the shelves (optional).
  - `brand/` — the logo and the fonts.

## Deliverables

1. `brief.md` — the filled brief, the hook candidates with scores, the product order with each price copied from `offer.txt`, the beat tables with frames.
2. `{{SLUG}}_instagram-reel_15s_1080x1920.mp4`, `{{SLUG}}_instagram-reel_10s_1080x1920.mp4`, `{{SLUG}}_instagram-feed_15s_1080x1350.mp4`, `{{SLUG}}_instagram-feed_15s_1080x1080.mp4`.
3. A half-size preview of the 15 s 9:16 cut, a poster PNG per file, the music as WAV, the saved EffectCraft project and SoundCraft session.
4. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If `offer.txt` or the product pictures are missing, stop here and list what is needed: a price or a term is never invented.
2. Write at least five hooks of different types (the number, a question, before and after price, the end date, "this weekend only" when true), score them as the promo-video skill does, keep the best.
3. Choose the products: the six strongest for the 15 s cut, four of them for the 10 s cut.
4. Build the 15 s and the 10 s compositions in EffectCraft on the frames below, every cut on a beat.
5. Make the music in SoundCraft on the grid, with a pop on every price; place it.
6. Render the preview, review against **Checks**, fix. Compose the 4:5 and 1:1 versions for themselves, render all, write `review.md`.

## Format

- 30 fps; 15 s = 450 frames, 10 s = 300 frames.
- 120 BPM = 15 frames per beat; every product holds 2 beats (30 frames, 1.0 s).

## Beats

15 s:

| # | Beat | Frames | Seconds | What happens |
|---|---|---|---|---|
| 1 | Offer | f0–59 | 0.0–2.0 | The offer's number or short line huge and already moving on f0 (flies in with motion blur). |
| 2 | Products | f60–239 | 2.0–8.0 | Six products, 30 frames each, each with its old price struck through and its new price, cut on the beat. |
| 3 | Re-hook | f240–329 | 8.0–11.0 | "Until" and the date of `{{DEADLINE}}`. |
| 4 | End card | f330–449 | 11.0–15.0 | Logo, `{{CTA}}`, `{{URL}}`, the terms from `offer.txt`. |

The frames add up to 450 (60 + 180 + 90 + 120).

10 s:

| # | Beat | Frames | Seconds | What happens |
|---|---|---|---|---|
| 1 | Offer | f0–59 | 0.0–2.0 | The same opening. |
| 2 | Products | f60–179 | 2.0–6.0 | Four products, 30 frames each. |
| 3 | End card | f180–299 | 6.0–10.0 | The date, logo, `{{CTA}}`, the terms. |

The frames add up to 300 (60 + 120 + 120).

## Sound

- An impact on the offer at f0, a short pop on every price, energy throughout, the last hit ending on the last frame.
- Sound effects free to use (CC0) or made in SoundCraft. Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## Craft rules

- The urgency is the real date: show the end date, not a day count, which is true on one day only. A version per day ("3 days left") only when the user asks, each named for its day.
- Prices character for character as in `offer.txt`, tabular figures so they do not jump; an old price only as `offer.txt` states it.
- Terms ("while stocks last", what the offer excludes) legible: at least 28 px in 9:16 and on screen for the whole end card.
- No superlatives ("lowest prices", "best deal") unless `offer.txt` gives the proof.
- With `{{OCCASION}}`: use the name and dates the user gives, no symbol or greeting you cannot source, nothing that makes a religious or cultural occasion a sales prop.
- Every format composed for itself; products never stretched; text inside the safe band of the skill social-formats.

## Checks

- Exact frame counts (450 and 300).
- Every price, date and term compared with `offer.txt`, character for character.
- Every product cut on a beat (frame numbers divisible by 30 from f60).
- The slideshow test on the first 3 s; terms readable on a frame rendered 360 px wide.
- No fallback font; measured loudness and true peak.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: cut, format, file, frames, poster, loudness.
