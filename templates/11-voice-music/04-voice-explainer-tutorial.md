---
name: Explainer / tutorial narrator (60 s, step by step)
category: Voice-over & music
description: A calm, clear teacher's narration for a "how it works", onboarding or feature demo: a 60 s step-by-step script written from the user's real steps, each line landing on its action on screen, recorded with CraftCrew's narrator, with captions, placed under the 16:9 and 9:16 cuts when they exist.
skills: voice-over, promo-video, storyboard
plan_first: false
---
Write and record a 60 s explainer narration, "how `{{PRODUCT}}` works", in `{{LANGUAGE}}`, with CraftCrew's narrator: one step per action on screen, each line timed to the moment its action is visible. When there are cuts (`{{VIDEO}}`), place the clips under them. Use the voice-over skill (and its `directing.md`), storyboard for the step timings and promo-video for the edit.

## Inputs

- `{{PRODUCT}}` — the product, service or app being explained (required).
- `{{KEY_MESSAGE}}` — what the viewer can do after the minute (optional; default: from the steps).
- `{{AUDIENCE}}` — who is learning, and what they already know (optional; default: a first-time user).
- `{{CTA}}` — the closing line, as spoken (optional; default: a plain next step such as where to start).
- `{{LANGUAGE}}` — of the narration and the captions (default: the language of the user's words).
- `{{VOICE}}` — the narrator voice (optional; default: the session's narrator, else a calm, clear one chosen as in the voice-over skill).
- `{{VIDEO}}` — the screen recordings or the cut, 16:9 and/or 9:16, in the session folder (optional; without it the windows below are the timing the recordings must follow).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `steps.md` — the real steps in order, what the viewer taps or does and what they see (required).
  - `storyboard.md` or the recordings — when each action is on screen.
  - `proof.txt` — any fact the script states, with its source; `brand.json` — captions font; `pronunciation.txt` (optional).

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for every choice, MISSING for every gap.
2. `vo-script.md` — the script as a table: line, step, the action on screen and its time, window, word budget, words used, the text as spoken, the caption text; the voice and why.
3. `{{SLUG}}_vo_60s_<nn>.wav`, each with its `.srt`; `{{SLUG}}_captions_60s.srt`.
4. With `{{VIDEO}}`: `{{SLUG}}_explainer_60s_1920x1080.mp4` and/or `_1080x1920.mp4` with the captions burned in, a step number on screen with each "step" line, and a screenshot of each timeline.
5. `handoff.md` — only when a recording is too short for its line: which recording, which action, and how many seconds longer it must be captured.
6. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`. Without `steps.md` (or the steps in the user's words), stop here and ask for them: never describe a feature the product may not have.
2. Time the steps: from the recordings or `storyboard.md`, the second each action becomes visible; without them, use the windows below.
3. Write the script in `vo-script.md`: two lines per step (the action, verb first; then what the viewer sees as a result), a promise line first and a wrap line last. Each line's budget is its window × 2.0, rounded down.
4. Choose the voice; record the promise line and check its `duration_s` and the product's name; fix the text before the rest.
5. Record every line, one clip each, same voice and settings; check each `duration_s` against its window. Too long: cut words; never speed this voice up to catch the picture. A line that still does not fit its action goes into `handoff.md`.
6. Write the caption file. With `{{VIDEO}}`: place every clip so it starts as its action appears, add the step numbers, captions in the captions font from `brand.json`, export each format, look at a frame at phone size.
7. Review against **Checks**, write `review.md`.

## Script — 60 s, three steps

Pace 2.0 words a second, a beat of air (0.5 s) after every line. Aim for about 95 words. With two or four steps, keep two lines per step and re-divide the same 57 s; with recordings, take every window from its action.

| # | Role | Window | Seconds | Word budget |
|---|---|---|---|---|
| 01 | Promise: what the viewer can do in a minute (`{{KEY_MESSAGE}}`) | 0.0–5.0 | 5.0 | 10 |
| 02 | Step one: the action | 5.5–11.0 | 5.5 | 11 |
| 03 | Step one: what they see | 11.5–17.5 | 6.0 | 12 |
| 04 | Step two: the action | 18.0–23.5 | 5.5 | 11 |
| 05 | Step two: the choice or detail | 24.0–30.0 | 6.0 | 12 |
| 06 | Step three: the action | 30.5–36.5 | 6.0 | 12 |
| 07 | Step three: what they see | 37.0–43.5 | 6.5 | 13 |
| 08 | One more real feature (none, give its time to the steps) | 44.0–50.5 | 6.5 | 13 |
| 09 | Wrap and `{{CTA}}` | 51.0–57.0 | 6.0 | 12 |
| — | Silence, end card | 57.0–60.0 | 3.0 | — |

The windows (53.0 s), eight airs of 0.5 s (4.0 s) and the end card (3.0 s) add up to 60.0 s.

## Craft rules

- Calm, clear, a friendly teacher: short sentences, the verb first in every action line ("Open…", "Tap…", "Choose…").
- "Step one", "step two", "step three" are anchors for the ear; the step number appears on screen at the same moment.
- One line = one action on screen, and the line starts when the action is visible, never before it.
- Name only what the product really does, from `steps.md`; no claims about results.
- Never speed the voice up to fit the picture: cut words, or record the action longer (`handoff.md`).
- Captions always: many viewers watch without sound.

## Checks

- Every line within its word budget; every clip's `duration_s` within its window, at the normal rate.
- Every step and feature in the script found in `steps.md` or the user's words.
- With `{{VIDEO}}`: in the timeline screenshot every clip starts within 5 frames after its action appears (frame numbers in `review.md`); no clip runs into the next one or into the end card; a frame at 360 px wide with a caption is legible.
- The captions match the spoken words in the real spelling.
- `review.md` ends with a table: line, step, words, budget, duration, window, action time, file.
