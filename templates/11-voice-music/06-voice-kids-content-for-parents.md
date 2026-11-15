---
name: Narrator for children's products (ad for parents, 30 s)
category: Voice-over & music
description: A warm, gentle 30 s narration for an app, toy, book or course for children, addressed to parents while children may be listening: a script written from the user's material under strict no-pressure rules, recorded with CraftCrew's narrator, with captions, placed under the cut when there is one.
skills: voice-over, promo-video, ad-creative
plan_first: false
---
Write and record a 30 s narration for `{{PRODUCT}}` by `{{BRAND}}` in `{{LANGUAGE}}`, with CraftCrew's narrator: the ad speaks to parents, children may hear it, and nothing in it pressures either. When there is a cut (`{{VIDEO}}`), place the clips under it. Use the voice-over skill (and its `directing.md`), ad-creative for the message and promo-video for the edit.

## Inputs

- `{{PRODUCT}}` — the product for children (required), with the age it is for (from the material).
- `{{BRAND}}` — the name in the closing line (required; it may be the product's name).
- `{{AUDIENCE}}` — the parents it is for (optional; default: parents of children of the product's age).
- `{{KEY_MESSAGE}}` — what the child gets from it, in the parent's words (optional; default: from the material).
- `{{LANGUAGE}}` — of the narration and the captions (default: the language of the user's words).
- `{{VOICE}}` — the narrator voice (optional; default: the session's narrator, else a warm, gentle adult voice chosen as in the voice-over skill).
- `{{CHARACTER}}` — a character of the product with its own voice and lines, defined in the material (optional; none, one voice).
- `{{VIDEO}}` — the cut, 9:16 or 16:9, in the session folder (optional).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`: `script.md` or `copy.txt` (draft or key points), `proof.txt` (features, the age range, any learning or safety claim with its source), `brand.json` (tone, captions font), `pronunciation.txt` (optional).

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for every choice, MISSING for every gap.
2. `vo-script.md` — the script as a table: line, role, window, word budget, words used, the text as spoken, the caption text; the voice and why; the source of every claim.
3. `{{SLUG}}_vo_30s_<nn>.wav` with their `.srt`; `{{SLUG}}_captions_30s.srt`.
4. With `{{VIDEO}}`: `{{SLUG}}_ad_30s_<width>x<height>.mp4` with the captions burned in, and a screenshot of the timeline.
5. `handoff.md` — what the user must check before publishing: the platform's rules for ads about products for children in each market, and the targeting the platform allows.
6. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`. If nothing says what `{{PRODUCT}}` is and for which age, stop here and list what is needed.
2. Write the script in `vo-script.md` on the structure below. Mark every claim (learning, development, safety, screen time) with its source in `proof.txt`; a claim without a source is cut.
3. Choose the voice; record line 02 and check its `duration_s` and the product's name; fix the text before the rest.
4. Record every line, one clip each, same voice and settings; with `{{CHARACTER}}`, its lines in its own voice, the same in every clip. Check each `duration_s` against its window and fix as in **Craft rules**.
5. Write the caption file. With `{{VIDEO}}`: place the clips, captions in the captions font from `brand.json`, keep any music gentle and under the voice, export, look at a frame at phone size.
6. Review against **Checks**, write `review.md` and `handoff.md`.

## Script — 30 s

Pace 2.0 words a second; budget = seconds × 2, rounded down. Aim for about 45 words.

| # | Role | Window | Seconds | Word budget |
|---|---|---|---|---|
| 01 | A moment parents recognise with their child | 0.0–3.6 | 3.6 | 7 |
| 02 | What `{{PRODUCT}}` is | 4.2–9.0 | 4.8 | 9 |
| 03 | What the child does with it | 9.6–14.8 | 5.2 | 10 |
| 04 | What the parent controls or can trust (a real feature: limits, no ads, safety) | 15.4–20.6 | 5.2 | 10 |
| 05 | The balance: the parent decides, the child enjoys (`{{KEY_MESSAGE}}`) | 21.2–26.0 | 4.8 | 9 |
| 06 | `{{BRAND}}` and a gentle closing line | 26.6–29.4 | 2.8 | 5 |
| — | Silence | 29.4–30.0 | 0.6 | — |

The windows (26.4 s), five airs of 0.6 s (3.0 s) and the tail (0.6 s) add up to 30.0 s.

## Craft rules

- Warm, smiling and soft, like a good teacher; simple words, never baby talk. A slower pace than a usual social ad.
- Speak to the parent. Never ask the child to ask a parent to buy, never tell a child to want it.
- No pressure: no "today only", no "every child already has one", no countdowns, no fear.
- Learning, development, health or safety claims only as `proof.txt` states them, with the source; no promise of results.
- Parents look for control and safety (time limits, no ads, no chat): when the product really has them, line 04 says so.
- No generated child's voice presented as a real child or a customer; a character's voice speaks only the character's lines from the material.
- A line too long for its window: cut words first; then a faster rate, at most +10 %.

## Checks

- Every line within its word budget; every clip's `duration_s` within its window, with the rate used.
- Every claim found in `proof.txt`; no line addresses the child as a buyer; no urgency words (search the script for them).
- The captions match the spoken words in the real spelling.
- With `{{VIDEO}}`: the timeline screenshot shows no clip running into the next; a frame at 360 px wide with a caption is legible.
- `review.md` ends with a table: line, words, budget, duration, window, rate, claim source, file.
