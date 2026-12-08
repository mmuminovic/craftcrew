---
name: Energetic narrator (6 s bumper, 15 s, three hooks)
category: Voice-over & music
description: An energetic narration for a short social ad, a launch or a promotion: a 6 s bumper, a 15 s script and three hook variants for an A/B test, written from the user's material, recorded with CraftCrew's narrator, with captions, and placed under the 9:16 cut when there is one.
skills: voice-over, promo-video, ad-variants
plan_first: false
---
Write and record an energetic narration for `{{PRODUCT}}` by `{{BRAND}}` in `{{LANGUAGE}}`: a 6 s bumper, a 15 s script and three hooks that can replace the 15 s opening line, with CraftCrew's narrator. When there is a cut (`{{VIDEO}}`), place the clips under it and export one 15 s version per hook. Use the voice-over skill (and its `directing.md`), promo-video for the edit and ad-variants for the hook versions.

## Inputs

- `{{PRODUCT}}` — what is advertised: a product, service or app (required).
- `{{BRAND}}` — the name said in the closing line (required; it may be the product's name).
- `{{BENEFIT}}` — the main thing it does for the viewer (optional; default: from the material).
- `{{OFFER}}` — a promotion, only from the material with its terms (optional; none, no offer line).
- `{{CTA}}` — the closing call to action, two to four words (optional; default: written from the platform and the product).
- `{{AUDIENCE}}` and `{{PLATFORM}}` — who scrolls past and where (optional; default: from the material).
- `{{LANGUAGE}}` — of the narration and the captions (default: the language of the user's words).
- `{{VOICE}}` — the narrator voice (optional; default: the session's narrator, else an energetic one chosen as in the voice-over skill).
- `{{VIDEO}}` — the 9:16 cut, a FilmCraft or EffectCraft project or a rendered video in the session folder (optional).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`: `script.md` or `copy.txt` (the user's draft lines or key points), `proof.txt` (facts and offer terms with sources), `brand.json` (tone and captions font), `pronunciation.txt` (optional).

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for every choice, MISSING for every gap.
2. `vo-script.md` — the 6 s, the 15 s and the hooks as tables: line, role, window, word budget, words used, the text as spoken, the caption text; the voice and why; the hook angle of each.
3. Clips with their `.srt`: `{{SLUG}}_vo_6s_<nn>.wav`, `{{SLUG}}_vo_15s_<nn>.wav`, `{{SLUG}}_vo_hook-H1.wav`, `_hook-H2.wav`, `_hook-H3.wav`.
4. `{{SLUG}}_captions_6s.srt` and `{{SLUG}}_captions_15s_H1.srt`, `_H2.srt`, `_H3.srt`.
5. With `{{VIDEO}}`: `{{SLUG}}_ad_6s_1080x1920.mp4` and `{{SLUG}}_ad_15s_H1_1080x1920.mp4`, `_H2_`, `_H3_` with the captions burned in, and a screenshot of each timeline.
6. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`. If nothing says what `{{PRODUCT}}` does, stop here and list what is needed.
2. Write the scripts in `vo-script.md` on the structures below. Write three hooks with three different angles: a question the audience asks itself, the outcome in a few words, a surprising true detail. A hook that states a number or a result needs its fact in `proof.txt`.
3. Choose the voice; record H1 and check its `duration_s` and the product's name; fix the text before the rest.
4. Record every line and the other two hooks, one clip each, same voice and settings; check each `duration_s` against its window and fix as in **Craft rules**.
5. Write the caption files: one for the 6 s, one per hook for the 15 s (the hook's caption, then the shared body).
6. With `{{VIDEO}}`: place the clips at their windows, captions in the captions font from `brand.json`, duck any music, export the four versions, look at a frame of each at phone size.
7. Review against **Checks**, write `review.md`.

## Script — 6 s bumper

Pace 2.7 words a second for the body, 2.0 for the closing line; budget = seconds × pace, rounded down. Aim for about 10 words.

| # | Role | Window | Seconds | Word budget |
|---|---|---|---|---|
| 01 | Hook and `{{BENEFIT}}` in one line | 0.0–2.8 | 2.8 | 7 |
| 02 | `{{BRAND}}` and `{{CTA}}`, slower | 3.1–5.6 | 2.5 | 5 |
| — | Silence | 5.6–6.0 | 0.4 | — |

2.8 + 0.3 of air + 2.5 + 0.4 = 6.0 s.

## Script — 15 s

Aim for about 28 words.

| # | Role | Window | Seconds | Word budget |
|---|---|---|---|---|
| 01 | Hook (H1, H2 or H3) | 0.0–2.4 | 2.4 | 6 |
| 02 | What `{{PRODUCT}}` does | 2.8–5.8 | 3.0 | 8 |
| 03 | How the viewer uses it, or `{{BENEFIT}}` | 6.2–9.2 | 3.0 | 8 |
| 04 | One true difference or `{{OFFER}}` with its terms from the material | 9.6–12.0 | 2.4 | 6 |
| 05 | `{{BRAND}}` and `{{CTA}}`, slower | 12.4–14.6 | 2.2 | 4 |
| — | Silence | 14.6–15.0 | 0.4 | — |

The windows (13.0 s), four airs of 0.4 s (1.6 s) and the tail (0.4 s) add up to 15.0 s. The three hooks share window 01 and its budget; lines 02–05 are recorded once and used in every version.

## Craft rules

- Energy from the first word, no warm-up; a smile in the voice, never shouting. Energy comes from short sentences and full stops, not speed: a flat read gets shorter sentences before another voice.
- At most one exclamation mark in the whole script.
- The closing line is slower and clear: if the script runs long, shorten line 03 or 04, never the closing line.
- A line too long for its window: cut words first; then a faster rate, at most +10 %.
- An A/B test changes one thing: the hooks differ, the body and the music stay identical in every version.
- Offers, prices, dates and results only from `proof.txt` with their terms; no urgency that the offer's terms do not state.

## Checks

- Every line within its word budget; every clip's `duration_s` within its window, with the rate used.
- The three hooks each fit 0.0–2.4 s and have different angles (named in `vo-script.md`).
- Every fact and offer term found in `proof.txt`.
- Captions match the spoken words in the real spelling; with `{{VIDEO}}`, legible in a frame at 360 px wide and clear of the bottom fifth of the 9:16 frame (the platform's controls).
- With `{{VIDEO}}`: each version exactly 6.0 or 15.0 s; the timeline screenshots show no clip running into the next.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: version, line, words, budget, duration, window, rate, file.
