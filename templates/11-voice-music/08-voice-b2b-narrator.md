---
name: B2B narrator (30 s ad, 60 s demo)
category: Voice-over & music
description: A confident, composed colleague's narration for a B2B product or service: a 30 s ad and a 60 s landing-page or demo version, written from the user's material with only real numbers, recorded with CraftCrew's narrator, with captions, placed under the 16:9 or 1:1 cut when there is one.
skills: voice-over, promo-video
plan_first: false
---
Write and record a B2B narration for `{{PRODUCT}}` by `{{BRAND}}` in `{{LANGUAGE}}`, with CraftCrew's narrator: a 30 s ad and a 60 s version for a landing page, an email or a demo, the same proof on a shorter or longer path. When there is a cut (`{{VIDEO}}`), place the clips under it. Use the voice-over skill (and its `directing.md`) and promo-video for the edit.

## Inputs

- `{{PRODUCT}}` — the product or service (required).
- `{{BRAND}}` — the company (required).
- `{{AUDIENCE}}` — the role and the team it is for, and the problem they live with (required; from the user's words or the material).
- `{{BENEFIT}}` — the outcome for that team (optional; default: from the material).
- `{{CTA}}` and `{{URL}}` — the next step (a demo, a trial, a call) and the address as spoken (`{{URL}}` only from the material).
- `{{LANGUAGE}}` — of both versions (default: the language of the user's words).
- `{{VOICE}}` — the narrator voice (optional; default: the session's narrator, else a steady, composed one chosen as in the voice-over skill).
- `{{VIDEO}}` — the cut, 16:9 or 1:1, in the session folder (optional).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`: `script.md` or `copy.txt` (draft or key points), `proof.txt` (numbers, set-up time, integrations, client results, each with its source and permission to cite), `brand.json` (tone, captions font), `pronunciation.txt` (optional).

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for every choice, MISSING for every gap.
2. `vo-script.md` — both scripts as tables: line, role, window, word budget, words used, the text as spoken, the caption text, the source of every number; the voice and why.
3. `{{SLUG}}_vo_30s_<nn>.wav` and `{{SLUG}}_vo_60s_<nn>.wav` with their `.srt`; `{{SLUG}}_captions_30s.srt` and `_60s.srt`.
4. With `{{VIDEO}}`: `{{SLUG}}_b2b_30s_<width>x<height>.mp4` and `{{SLUG}}_b2b_60s_<width>x<height>.mp4` with the captions burned in, and a screenshot of each timeline.
5. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`. If nothing says what `{{PRODUCT}}` does or for whom, stop here and list what is needed.
2. Write both scripts in `vo-script.md` on the structures below. A line that needs a number or a client result and has none in `proof.txt` is rewritten without it, never with an invented one.
3. Choose the voice; record the 30 s line 02 and check its `duration_s` and the product's name; fix the text before the rest.
4. Record every line of both versions, one clip each, same voice and settings; check each `duration_s` against its window and fix as in **Craft rules**.
5. Write the caption files. With `{{VIDEO}}`: place the clips, captions in the captions font from `brand.json`, duck any music, export, look at a frame at phone size.
6. Review against **Checks**, write `review.md`.

## Script — 30 s

Pace 2.3 words a second, 2.0 for the closing line; budget = seconds × pace, rounded down. Aim for about 52 words.

| # | Role | Window | Seconds | Word budget |
|---|---|---|---|---|
| 01 | The problem the audience lives with, concrete | 0.0–3.4 | 3.4 | 7 |
| 02 | What `{{PRODUCT}}` does about it | 3.8–8.2 | 4.4 | 10 |
| 03 | How hard it is to start (set-up, migration), only as the material states | 8.6–13.4 | 4.8 | 11 |
| 04 | One proof point from `proof.txt` | 13.8–19.6 | 5.8 | 13 |
| 05 | The outcome for the team (`{{BENEFIT}}`) | 20.0–25.4 | 5.4 | 12 |
| 06 | `{{CTA}}` and `{{URL}}` as spoken, slower | 25.8–29.4 | 3.6 | 7 |
| — | Silence | 29.4–30.0 | 0.6 | — |

The windows (27.4 s), five airs of 0.4 s (2.0 s) and the tail (0.6 s) add up to 30.0 s.

## Script — 60 s

Aim for about 100 words.

| # | Role | Window | Seconds | Word budget |
|---|---|---|---|---|
| 01 | The scene of the problem, concrete | 0.0–5.6 | 5.6 | 12 |
| 02 | Its cost, and that it does not have to be so | 6.0–11.4 | 5.4 | 12 |
| 03 | What `{{PRODUCT}}` does | 11.8–17.6 | 5.8 | 13 |
| 04 | What the team sees or gets, day to day | 18.0–23.8 | 5.8 | 13 |
| 05 | How hard it is to start, only as the material states | 24.2–30.0 | 5.8 | 13 |
| 06 | Proof one from `proof.txt` | 30.4–36.4 | 6.0 | 13 |
| 07 | Proof two from `proof.txt` (none, give its time to 04 and 08) | 36.8–42.8 | 6.0 | 13 |
| 08 | The outcome for the team (`{{BENEFIT}}`) | 43.2–49.6 | 6.4 | 14 |
| 09 | `{{CTA}}` and `{{URL}}` as spoken, slower | 50.0–55.4 | 5.4 | 10 |
| — | Silence, end card | 55.4–60.0 | 4.6 | — |

The windows (52.2 s), eight airs of 0.4 s (3.2 s) and the end card (4.6 s) add up to 60.0 s.

## Craft rules

- Confident and composed, an experienced colleague, not an ad: no sales excitement, no superlatives.
- The concrete beats the promise: say what is on the screen and what changes on Monday, not "a revolution".
- Numbers, set-up times, integrations and client results only from `proof.txt` with their source; a client's name, logo or quote only with the client's permission stated in the material.
- The same proof in both versions; the 60 s adds the scene and the second proof, not new claims.
- A line too long for its window: cut words first; then a faster rate, at most +10 %. The closing line is never the one that gets faster.

## Checks

- Every line within its word budget; every clip's `duration_s` within its window, with the rate used.
- Every number and named client found in `proof.txt`, with permission for the client.
- The captions match the spoken words in the real spelling; the address in the captions written as it is typed.
- With `{{VIDEO}}`: the timeline screenshot shows no clip running into the next one or the end card; a frame at 360 px wide with a caption is legible.
- `review.md` ends with a table: version, line, words, budget, duration, window, rate, source, file.
