---
name: Calm premium narrator (brand film, 30 s and 60 s)
category: Voice-over & music
description: A warm, calm, low narration with plenty of air for a brand film, a premium product or an emotional spot: a 30 s and a 60 s script written from the user's material, recorded line by line with CraftCrew's narrator, with captions, and placed under the cut when there is one.
skills: voice-over, music-for-video
plan_first: false
---
Write and record a calm, premium narration for `{{BRAND}}` (`{{PRODUCT}}`) in `{{LANGUAGE}}`, in a 30 s and a 60 s version, with CraftCrew's narrator. The scripts come from the user's words and material on the structure below. When there is a cut (`{{VIDEO}}`), place the clips under it in FilmCraft or EffectCraft. Use the voice-over skill (and its `directing.md`), and music-for-video only to duck a score that is already there.

## Inputs

- `{{BRAND}}` — the brand as it is said and written (required).
- `{{PRODUCT}}` — what the film is about: a product, a service or the brand itself (required).
- `{{KEY_MESSAGE}}` — the one feeling or idea the film leaves (optional; default: from the material).
- `{{AUDIENCE}}` — who listens (optional; default: from the brand and the product).
- `{{TONE}}` — three words (optional; default: warm, calm, unhurried).
- `{{LANGUAGE}}` — of the narration and the captions (default: the language of the user's words).
- `{{VOICE}}` — the narrator voice (optional; default: the session's narrator, else one chosen as in the voice-over skill: warm, calm, low).
- `{{CTA}}` and `{{URL}}` — the closing line and the address as it is spoken (`{{URL}}` only from the material; none, no address line).
- `{{VIDEO}}` — the cut the narration goes under, a FilmCraft or EffectCraft project or a rendered video in the session folder (optional; without it you deliver the clips, the captions and the timed script).
- `{{SLUG}}` — the short name every file starts with (default: from the brand).
- Material in `{{MATERIAL_FOLDER}}`:
  - `script.md` or `copy.txt` — the user's draft lines, key points or story (optional; you write from it, never from nothing).
  - `proof.txt` — the facts the film may state (origin, process, numbers, years), each with its source.
  - `brand.json` — the tone of voice and the captions font.
  - `pronunciation.txt` — how the brand and other names are said (optional).
  - `storyboard.md` or the cut's own timings — when the lines must land on shots.

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for every choice, MISSING for every gap.
2. `vo-script.md` — both scripts as tables: line, role, window, word budget, words used, the text as spoken, the caption text; the voice and why; the pronunciation list.
3. `{{SLUG}}_vo_30s_<nn>.wav` and `{{SLUG}}_vo_60s_<nn>.wav`, each with its `.srt` (from `narrate`).
4. `{{SLUG}}_captions_30s.srt` and `{{SLUG}}_captions_60s.srt` — one caption file per length, timed to the windows.
5. With `{{VIDEO}}`: the cut with the narration on the voice track and the captions burned in, `{{SLUG}}_brand-film_30s_vo.mp4` and `_60s_vo.mp4`, a half-size preview of each and a screenshot of each timeline.
6. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`. If nothing says what `{{PRODUCT}}` is or what is true about it (no draft, no key points, no `proof.txt`), stop here and list what is needed: never invent a story, a process or a fact.
2. Write both scripts in `vo-script.md` on the structures below, from the material: each line in its role, within its word budget, written for the ear (numbers, names and the address as they are spoken).
3. Choose the voice. If it is not set, record the 30 s opening line with two or three fitting voices (`{{SLUG}}_vo_audition_<voice>`), pick one and write in `vo-script.md` why.
4. Record the 30 s opening line with the chosen voice and check its `duration_s` and the brand's name against the pronunciation list; fix the text before you record the rest.
5. Record every line of both versions, one clip per line, with the same voice and settings. Check each `duration_s` against its window; fix as in **Craft rules**.
6. Write the two caption files from the clips' `.srt`, each moved to its line's window, in the real spelling.
7. With `{{VIDEO}}`: place the clips at their windows on the voice track, import the captions in the captions font from `brand.json`, duck any music under the voice, export the preview, look at it and the timeline, fix, export the finals.
8. Review against **Checks**, write `review.md`.

## Script — 30 s

Pace 2.0 words a second; the budget is the most words a window holds at that pace (seconds × 2, rounded down). Aim for about 40 words in total.

| # | Role | Window | Seconds | Word budget |
|---|---|---|---|---|
| 01 | An observation the audience recognises, no product yet | 0.0–4.0 | 4.0 | 8 |
| 02 | What `{{PRODUCT}}` is or how it is made, from the material | 4.6–10.0 | 5.4 | 10 |
| 03 | What it means for the listener (`{{KEY_MESSAGE}}`) | 10.6–16.4 | 5.8 | 11 |
| 04 | One fact from `proof.txt`; no fact, cut the line and give its time to 02 and 03 | 17.0–22.6 | 5.6 | 11 |
| 05 | `{{BRAND}}` and the closing line | 23.4–28.0 | 4.6 | 9 |
| — | Silence, end card | 28.0–30.0 | 2.0 | — |

The windows (25.4 s), the air between lines (0.6 + 0.6 + 0.6 + 0.8 = 2.6 s) and the end card (2.0 s) add up to 30.0 s.

## Script — 60 s

Same pace. Aim for about 90 words in total.

| # | Role | Window | Seconds | Word budget |
|---|---|---|---|---|
| 01 | The world before: a moment, a place, a time of day | 0.0–4.5 | 4.5 | 9 |
| 02 | The people or the making behind `{{PRODUCT}}` | 5.2–11.0 | 5.8 | 11 |
| 03 | Why they do it that way | 11.8–18.0 | 6.2 | 12 |
| 04 | The craft detail the listener can picture | 18.8–25.6 | 6.8 | 13 |
| 05 | Fact one from `proof.txt` | 26.4–33.0 | 6.6 | 13 |
| 06 | Fact two from `proof.txt` (none, cut it and give its time to 04 and 07) | 33.8–40.4 | 6.6 | 13 |
| 07 | The turn: what it means for the listener (`{{KEY_MESSAGE}}`) | 41.2–47.6 | 6.4 | 12 |
| 08 | `{{BRAND}}` and the closing line | 48.4–54.2 | 5.8 | 11 |
| 09 | `{{CTA}}` or `{{URL}}` as spoken (none, silence) | 55.0–57.8 | 2.8 | 5 |
| — | Silence, end card | 57.8–60.0 | 2.2 | — |

The windows (51.5 s), the air (0.7 + seven times 0.8 = 6.3 s) and the end card (2.2 s) add up to 60.0 s. With a cut, retime the windows to its shots and keep the budget at seconds × 2.

## Craft rules

- One voice for the whole film: warm, calm, low, no sales tone. The voice sounds expensive because of the pauses, not the words: never fill the air between lines.
- 0.6–0.8 s of air between lines and before the end card is real silence on the timeline, not dots in the text.
- Short sentences; the word that matters last in its sentence; the brand's closing line in the same words in both versions.
- A line too long for its window: cut words first; only then a faster rate, at most +10 % (Edge `rate: "+10%"`, ElevenLabs `speed: 1.1`): a calm read stops sounding calm beyond that.
- Facts (origin, years, numbers, awards, people) only from `proof.txt`, each with its source in `vo-script.md`; no quotes or customer statements unless the material has them with permission.
- A respelling for pronunciation lives only in the narrator's text; the captions keep the real spelling.
- Record the narration before any music; a score is built around its pauses (music-for-video).

## Checks

- Every line's words within its budget; the totals of both versions in `review.md`.
- Every clip's `duration_s` within its window, with the rate used (never above +10 %).
- Every fact in the scripts found in `proof.txt`.
- The captions match the spoken words, in the real spelling, and fall inside the windows.
- With `{{VIDEO}}`: the timeline screenshot shows no clip running into the next one or into the end card; a frame at 360 px wide with a caption is legible; the voice sits clearly above any music.
- `review.md` ends with a table: version, line, words, budget, duration, window, rate, file.
