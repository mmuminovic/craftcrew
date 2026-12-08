---
name: Hook A / B / C test (20 s, 9:16 + 4:5, 3 variants)
category: Promo video
description: A 20 s paid ad for any business in three variants that share one body and differ only in their first 3 seconds, each exported on its own with its hypothesis in variants.csv, ready for a hook test. Cut in FilmCraft from the user's footage, music from SoundCraft.
skills: promo-video, ad-variants, music-for-video, social-formats, typography
plan_first: false
---
Cut a 20 s ad for `{{PRODUCT}}` by `{{BRAND}}`, aimed at `{{AUDIENCE}}`, in FilmCraft in three hook variants: the same body from 3.0 s to the end, a different first 3 seconds each, every variant its own file in 9:16 and 4:5, with one music bed from SoundCraft. The only thing the test changes is the hook. Use the promo-video skill for the hooks and the cut and ad-variants for the naming and `variants.csv`, with music-for-video, social-formats and typography.

## Inputs

- `{{PRODUCT}}` — what is advertised: a product, a service or an app (required).
- `{{BRAND}}` — the business (required).
- `{{AUDIENCE}}` — who the ad is for and what they struggle with (required).
- `{{KEY_MESSAGE}}` — what the body proves (optional; default: the main benefit in the material).
- `{{OFFER}}` — only from `offer.txt`, with its end date; no offer, no offer beat.
- `{{CTA}}` and `{{URL}}` — the end card's call to action and address (or the address in `info.txt`).
- `{{TONE}}` — three words (optional; default: from the brand).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/`.
- `{{LANGUAGE}}` — of the text and any spoken line (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the brand).
- Material in `{{MATERIAL_FOLDER}}`:
  - `footage/` — the product or service in use, the place, the people (everyone filmed with consent) (required).
  - `face/` — someone from the business speaking a line to camera for 3–5 s (optional; needed for a face hook).
  - `brand/` — the logo and the fonts.
  - `offer.txt` — the exact offer and its terms (optional).

## Deliverables

1. `brief.md` — the filled brief, at least five hook candidates of different types with scores, the three chosen hooks with their hypotheses, the body's shot table with frames and sources.
2. `{{SLUG}}_instagram-reel_20s_hookA_1080x1920.mp4`, `…_hookB_…` and `…_hookC_…`, and the same three at `1080x1350`.
3. `variants.csv` — variant, file, hook type, hook line, the one thing changed, hypothesis (as the ad-variants skill writes it).
4. A half-size preview of variant A, a poster PNG per variant, the music as WAV, the saved FilmCraft project and SoundCraft session.
5. `handoff.md` — how to run the test fairly (same budget, audience, placement and dates for the three; change nothing else); running and reading it is the user's.
6. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If there is no footage of the product or service, stop here and list what is needed.
2. Write at least five hooks of different types (POV pain, a contrarian claim on a face, a challenge, result first, a question), score them as the promo-video skill does, and keep the three best of three different types. A face hook only if `face/` has the footage.
3. Cut the shared body (f90–599) once, then one sequence per hook that opens with it and continues into that same body.
4. Make one music bed in SoundCraft for the body and fit each hook's first 90 frames to it.
5. Render the preview of variant A, review against **Checks**, fix. Compose the 4:5 sequences for themselves, render all six, write `variants.csv`, `handoff.md` and `review.md`.

## Format

- 1080×1920 and 1080×1350, 30 fps, exactly 600 frames (20.0 s).
- 120 BPM = 15 frames per beat, 40 beats; the hook is 6 beats, the body 34.

## Beats

| # | Beat | Frames | Seconds | What happens |
|---|---|---|---|---|
| 1 | Hook (differs) | f0–89 | 0.0–3.0 | The variant's hook: seen, said and on screen from f0. |
| 2 | Answer | f90–209 | 3.0–7.0 | The answer to the hook, shown in the product or service. |
| 3 | Escalate | f210–359 | 7.0–12.0 | Three quick shots (the place, a detail, the people), a re-hook. |
| 4 | Offer | f360–479 | 12.0–16.0 | The offer from `offer.txt`; no offer, then proof or a second result. |
| 5 | End card | f480–599 | 16.0–20.0 | Logo, `{{CTA}}`, `{{URL}}` or the address. |

The frames add up to 600 (90 + 120 + 150 + 120 + 120). Beats 2–5 are the same frames in every variant.

## Sound

- One bed under all variants, the hit on f0 of each hook; a spoken face hook keeps the speaker's voice, with the music 12–18 dB below it.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## Craft rules

- One variable: the three variants differ only in f0–89; the body, the offer, the CTA and the music after f90 are identical.
- Each hook leads into the same answer at f90: write the body's first line so it answers all three.
- Everyone on screen filmed with consent; a spoken claim to camera only as the material supports it.
- Text inside the safe band of the skill social-formats; the 4:5 sequences are composed, not cropped.
- The offer and its terms only from `offer.txt`.

## Checks

- Every export exactly 600 frames.
- The body identical: frames at 3.0, 7.0, 12.0 and 16.0 s from the three variants side by side show the same picture, and the timeline shows the same clips with the same in and out points from f90.
- The slideshow test on each hook (frames at 0.0, 0.5, 1.0, 1.5, 2.0, 3.0 s); every hook scored at least 2 on every line.
- No fallback font; text readable at phone size.
- The offer compared with `offer.txt`; measured loudness and true peak.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: variant, format, file, frames, hook type, loudness.
