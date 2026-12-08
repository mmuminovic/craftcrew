---
name: Finance POV-pain ad (15 s, 9:16 + 1:1)
category: Promo video
description: A 15 s ad for a financial product (a savings account, a budgeting app, insurance, a loan) that opens on an everyday money worry, shows the product with demo amounts only and carries the user's legal disclaimer on screen; built in EffectCraft from screen recordings, music from SoundCraft.
skills: promo-video, ad-creative, music-for-video, social-formats, typography
plan_first: false
---
Make a 15 s ad for `{{PRODUCT}}` by `{{BRAND}}`, aimed at `{{AUDIENCE}}`, in EffectCraft: a first-person hook from an everyday money worry, the answer shown in the product with demo amounts, and the legal disclaimer from the user's compliance text legible on the end card, with music made in SoundCraft. Use the ad-creative skill for the angle, the proof and what must not be claimed, then promo-video for the edit, with music-for-video, social-formats and typography.

## Inputs

- `{{PRODUCT}}` — the financial product or app (required).
- `{{BRAND}}` — the provider (required).
- `{{AUDIENCE}}` — who it is for and their money situation (required).
- `{{PAIN}}` — the everyday worry the hook shows (optional; default: from the audience, in their words).
- `{{BENEFIT}}` — what the product changes, shown in one feature (optional; default: from the material).
- `{{CTA}}` and `{{URL}}` — the end card's call to action and address.
- `{{TONE}}` — three words (optional; default: calm, clear, reassuring).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/`.
- `{{LANGUAGE}}` and `{{MARKET}}` — of the copy and where the ad runs (default: from the user's words and `legal.txt`).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `screen/` — screen recordings of the product with demo amounts (required).
  - `footage/` — everyday shots for the hook (a bill, a phone in hand); real or licensed stock for the setting, never for the product.
  - `legal.txt` — the disclaimer, rates and terms exactly as they must read, with how long they must stay on screen if the user's compliance says so (required).
  - `brand/` — the logo and the fonts.

## Deliverables

1. `brief.md` — the filled brief, the angle, the hook candidates with scores, the list of what the ad must not say, the beat table with frames.
2. `{{SLUG}}_instagram-reel_15s_1080x1920.mp4` and `{{SLUG}}_instagram-feed_15s_1080x1080.mp4`.
3. A half-size preview of the 9:16 cut, a poster PNG per file, the music as WAV, the saved EffectCraft project and SoundCraft session; stock sources and licenses in `SOURCES.md`.
4. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If `legal.txt` or the screen recordings are missing, stop here and list what is needed: this template does not decide what a financial ad must disclose; the user's compliance does.
2. With ad-creative, write the angle and the "must not say" list: no promised returns, no "free money", no rate or term in the hook unless `legal.txt` has it.
3. Write at least five hooks (POV pain, a question, a number, before and after, "stop…"), score them as the promo-video skill does, keep the best.
4. Build the 9:16 composition in EffectCraft on the frames below, the disclaimer designed into the end card from the start.
5. Make the music in SoundCraft on the grid, a soft notification sound on the result; place it.
6. Render the preview, review against **Checks**, fix. Compose 1:1 for itself, render both, write `review.md`.

## Format

- 30 fps, exactly 450 frames (15.0 s).
- 120 BPM = 15 frames per beat, 30 beats.

## Beats

| # | Beat | Frames | Seconds | What happens |
|---|---|---|---|---|
| 1 | Hook | f0–89 | 0.0–3.0 | The worry as the viewer lives it, first person, phone in hand; `{{PAIN}}` on screen from f0. |
| 2 | Answer | f90–209 | 3.0–7.0 | The product on screen, a punch-in on the feature behind `{{BENEFIT}}`. |
| 3 | Benefits | f210–329 | 7.0–11.0 | Two benefit shots, a re-hook. |
| 4 | End card | f330–449 | 11.0–15.0 | Logo, `{{CTA}}`, `{{URL}}` and the disclaimer from `legal.txt`, on screen for all 120 frames or longer if `legal.txt` requires. |

The frames add up to 450 (90 + 120 + 120 + 120). If `legal.txt` asks for more time than the end card has, lengthen it and shorten beat 3, keeping 450 frames.

## Sound

- Upbeat but calm; a soft notification sound on the result; the peak on the end card.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## Craft rules

- The pain shown with empathy, never to frighten; an insurance "absence" hook stays calm.
- Amounts on screen are demo amounts, plainly fictional and consistent, or exactly as `legal.txt` gives them; never real customer data.
- The disclaimer character for character as in `legal.txt`, at least 28 px in 9:16, with contrast against its background.
- No claim of returns, approval or savings beyond what `legal.txt` and the material state; no testimonial unless the material provides a real one with permission.
- Every format composed for itself; text inside the safe band of the skill social-formats.

## Checks

- Both exports exactly 450 frames.
- The disclaimer compared with `legal.txt` character for character, and its time on screen measured.
- Every number and rate on screen traced to `legal.txt` or marked demo in `brief.md`.
- The "must not say" list checked against every line of text.
- The slideshow test on the first 3 s; no fallback font; the disclaimer readable on a frame rendered 360 px wide.
- Measured loudness and true peak.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: format, file, frames, disclaimer time, poster, loudness.
