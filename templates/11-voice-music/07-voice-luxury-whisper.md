---
name: Luxury whisper (6 s and 15 s, minimum words)
category: Voice-over & music
description: An intimate near-whisper narration for a luxury or night-time spot (fragrance, jewellery, watches, premium beauty, fashion): a 6 s and a 15 s script of a few sensory words written from the product's real materials, about 1.5 words a second with real silence between lines, recorded with CraftCrew's narrator.
skills: voice-over, spec-ad, music-for-video
plan_first: false
---
Write and record a quiet, intimate narration for `{{PRODUCT}}` by `{{BRAND}}` in `{{LANGUAGE}}`, in a 6 s and a 15 s version, with CraftCrew's narrator: very few words, each one true to the product, with real silence between them. When there is a cut (`{{VIDEO}}`), place the clips under it. Use the voice-over skill (and its `directing.md`), spec-ad for the spot and music-for-video only to keep any score out of the voice's way.

## Inputs

- `{{PRODUCT}}` — the product's name as it is said (required).
- `{{BRAND}}` — the house or brand (required; it may be said in the last line with the product's name).
- `{{KEY_MESSAGE}}` — the one feeling the spot leaves (optional; default: from the material).
- `{{LANGUAGE}}` — of the narration (default: the language of the user's words).
- `{{VOICE}}` — the narrator voice (optional; default: the session's narrator, else the softest, closest voice in `narration_voices`).
- `{{VIDEO}}` — the cut in the session folder (optional).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`: `proof.txt` (the product's real composition, notes, materials, finish, with sources; required), `script.md` or `copy.txt` (draft lines, optional), `brand.json` (tone, captions font), `pronunciation.txt` (how the names are said).

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for every choice, MISSING for every gap.
2. `vo-script.md` — both scripts as tables: line, role, window, word budget, words used, the text as spoken; the voice and why; the source of every sensory word.
3. `{{SLUG}}_vo_6s_<nn>.wav` and `{{SLUG}}_vo_15s_<nn>.wav` with their `.srt`; `{{SLUG}}_captions_6s.srt` and `_15s.srt`.
4. With `{{VIDEO}}`: `{{SLUG}}_spot_6s_vo.mp4` and `_15s_vo.mp4`, and a screenshot of each timeline.
5. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`. Without the product's real composition or materials, stop here and list what is needed: the sensory words must be true.
2. Write both scripts in `vo-script.md` on the structures below: nouns and short phrases from `proof.txt`, the product's name last.
3. Choose the voice: the softest, closest one. If none can whisper, the softest and slowest: a soft normal voice is better than a hollow whisper. Record the product's name alone first and check it against `pronunciation.txt`.
4. Record every line, one clip each, same voice and settings, at the normal rate. A line too long for its window loses a word.
5. Write the caption files (minimal; none when the words are already on screen as type). With `{{VIDEO}}`: place the clips with the air as silence on the timeline, keep any music out from under the words, export.
6. Review against **Checks**, write `review.md`.

## Script — 6 s

Pace 1.5 words a second; budget = seconds × 1.5, rounded down.

| # | Role | Window | Seconds | Word budget |
|---|---|---|---|---|
| 01 | Three sensory words from the product's real materials | 0.0–2.6 | 2.6 | 3 |
| 02 | `{{PRODUCT}}` (and `{{BRAND}}` if it fits) | 3.4–5.6 | 2.2 | 3 |
| — | Silence | 5.6–6.0 | 0.4 | — |

2.6 + 0.8 of silence + 2.2 + 0.4 = 6.0 s.

## Script — 15 s

Aim for about 12 words.

| # | Role | Window | Seconds | Word budget |
|---|---|---|---|---|
| 01 | An opening image, a few words | 0.0–3.0 | 3.0 | 4 |
| 02 | Its turn, shorter still (`{{KEY_MESSAGE}}`) | 3.8–7.0 | 3.2 | 4 |
| 03 | Up to three real notes or materials, one word each | 7.8–11.4 | 3.6 | 5 |
| 04 | `{{PRODUCT}}` (and `{{BRAND}}` if it fits) | 12.2–14.4 | 2.2 | 3 |
| — | Silence | 14.4–15.0 | 0.6 | — |

The windows (12.0 s), three silences of 0.8 s (2.4 s) and the tail (0.6 s) add up to 15.0 s.

## Craft rules

- The softest, closest read, almost a whisper; about 1.5 words a second. Never speed this voice up.
- Luxury does not list benefits: a few nouns and the name. The fewer the words, the more expensive it sounds.
- 0.8 s of real silence on the timeline between lines; full stops in the text, never ellipses.
- Every note, material, stone, metal or ingredient is the product's real composition from `proof.txt`.
- Any music stays out from under the words, or there is none; one sound on the end card is enough.

## Checks

- Every line within its word budget; every clip's `duration_s` within its window at the normal rate.
- Every sensory word traced to `proof.txt` in `vo-script.md`.
- The product's name pronounced as `pronunciation.txt` says (or MISSING in `review.md` when it says nothing).
- With `{{VIDEO}}`: the timeline screenshot shows the 0.8 s silences and no clip under a music hit.
- `review.md` ends with a table: version, line, words, budget, duration, window, file.
