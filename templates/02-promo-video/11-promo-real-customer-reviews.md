---
name: Real customer reviews ad (15 s, 9:16 + 4:5)
category: Promo video
description: A 15 s ad carried by genuine customer reviews the user has permission to show, quoted word for word over the product in use and never invented or strengthened; built in EffectCraft with music from SoundCraft, in 9:16 and 4:5.
skills: promo-video, ad-creative, music-for-video, social-formats, typography
plan_first: false
---
Make a 15 s ad for `{{PRODUCT}}` by `{{BRAND}}` in EffectCraft carried by real customer reviews: three short quotes, word for word, each with its reviewer and source as the customer agreed, over footage of the product in use, with music made in SoundCraft. Use the ad-creative skill for the proof list, then promo-video for the edit, with music-for-video, social-formats and typography.

## Inputs

- `{{PRODUCT}}` — the product as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{AUDIENCE}}` — who the ad is for (optional; default: from the reviews' own words).
- `{{CTA}}` and `{{URL}}` — the end card's call to action and address.
- `{{TONE}}` — three words (optional; default: from the brand).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/`.
- `{{LANGUAGE}}` — of the text around the quotes (default: the language of the reviews); quotes stay in the language they were written in.
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `reviews/` — the real reviews as text or screenshots, each with the name or initials the customer agreed to, the date, the source and the permission to use it (required).
  - `rating.txt` — an overall rating with its platform, count and date (optional).
  - `product/` — the product cut out and footage of it in use (required).
  - `brand/` — the logo and the fonts.

## Deliverables

1. `proof.md` — every usable review: the exact quote, the reviewer as approved, the source, the date, what it supports; the three chosen and why.
2. `brief.md` — the filled brief and the beat table with frames.
3. `{{SLUG}}_instagram-reel_15s_1080x1920.mp4` and `{{SLUG}}_instagram-feed_15s_1080x1350.mp4`.
4. A half-size preview of the 9:16 cut, a poster PNG per file, the music as WAV, the saved EffectCraft project and SoundCraft session.
5. `review.md` — the checks below with their results.

## Work plan

1. Read the material. If `reviews/` is missing or empty, or a review has no permission, stop here and list what is needed: a review is never written, paraphrased or made stronger.
2. Write `proof.md`; choose three quotes of at most 12 words each, the strongest for the hook. Shorten only with "…" and only where the meaning does not change; keep the full quote in `proof.md`.
3. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap.
4. Build the 9:16 composition in EffectCraft on the frames below: each quote typeset in the brand's fonts as a card, with its reviewer and source as text.
5. Make the music in SoundCraft, a soft pop as each card lands; place it.
6. Render the preview, review against **Checks**, fix. Compose the 4:5 version for itself, render both, write `review.md`.

## Format

- 1080×1920 and 1080×1350, 30 fps, exactly 450 frames (15.0 s).
- 120 BPM in a calm, sparse arrangement = 15 frames per beat, 30 beats.

## Beats

| # | Beat | Frames | Seconds | What happens |
|---|---|---|---|---|
| 1 | Hook | f0–89 | 0.0–3.0 | The strongest quote, huge, coming in word by word over the product in use; reviewer and source below it. |
| 2 | Use | f90–209 | 3.0–7.0 | The product in use up close; the second quote lands as a card. |
| 3 | Third | f210–329 | 7.0–11.0 | The third quote; a rating only from `rating.txt`, with its platform and count. |
| 4 | End card | f330–449 | 11.0–15.0 | The product, logo, `{{CTA}}`, `{{URL}}`. |

The frames add up to 450 (90 + 120 + 120 + 120).

## Sound

- Calm, a soft pop as each card lands, the peak on the end card, no tail past f449.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## Craft rules

- Every quote is the customer's exact words; nothing added, merged or "improved".
- Quotes typeset in the brand's fonts; no reconstructed or restyled review card of another platform and no other company's logo or star graphics: the source is named as text.
- A reviewer's name only as they approved it; a face only from footage they gave with consent; no generated person as a customer.
- Each quote on screen long enough to read twice at a calm pace (the typography skill's reading times).
- Quotes about a feeling or a concrete change beat "great product": prefer them when choosing.
- Every format composed for itself; text inside the safe band of the skill social-formats.

## Checks

- Both exports exactly 450 frames.
- Every quote on screen compared character for character with `reviews/` (and its "…" with the full quote in `proof.md`).
- Every reviewer name and source matches the permission; the rating, if any, matches `rating.txt`.
- The slideshow test on the first 3 s; no fallback font; quotes readable at phone size.
- Measured loudness and true peak.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: format, file, frames, quotes used (with source), poster, loudness.
