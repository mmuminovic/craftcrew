---
name: Conversational UGC-style narrator (15 s and 30 s)
category: Voice-over & music
description: A relaxed, talk-to-a-friend narration for a faceless 9:16 ad over b-roll: a 15 s and a 30 s "three things" script written from the user's material, recorded with CraftCrew's narrator, with word-by-word captions. The narrator is never presented as a customer.
skills: voice-over, ugc-video, broll-cutaways
plan_first: false
---
Write and record a conversational, UGC-style narration for `{{PRODUCT}}` in `{{LANGUAGE}}`, in a 15 s and a 30 s version, with CraftCrew's narrator, and word-by-word captions. When there is a cut (`{{VIDEO}}`), place the clips under it and put a b-roll cutaway on every thing the narration names. Use the voice-over skill (and its `directing.md`), ugc-video for the style and broll-cutaways for the cutaways.

## Inputs

- `{{PRODUCT}}` — what is advertised (required).
- `{{BRAND}}` — when the closing line names it (optional).
- `{{AUDIENCE}}` — who the narrator talks to, and the everyday moment where the problem shows (optional; default: from the material).
- `{{CTA}}` — a casual closing line, such as where the link is (optional; default: written for the platform).
- `{{LANGUAGE}}` — of the narration and the captions (default: the language of the user's words).
- `{{VOICE}}` — the narrator voice (optional; default: the session's narrator, else a natural, informal one chosen as in the voice-over skill).
- `{{VIDEO}}` — the 9:16 cut or the b-roll it is cut from, in the session folder (optional).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`: `script.md` or `copy.txt` (the user's draft or key points), `proof.txt` (the product's real features and facts, with sources), `broll/` (clips or a shot list, for the cutaways), `brand.json` (captions font), `pronunciation.txt` (optional).

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for every choice, MISSING for every gap.
2. `vo-script.md` — both scripts as tables: line, role, window, word budget, words used, the text as spoken, the caption text, the cutaway it calls for; the voice and why.
3. `{{SLUG}}_vo_15s_<nn>.wav` and `{{SLUG}}_vo_30s_<nn>.wav`, each with its `.srt`.
4. `{{SLUG}}_captions_15s.srt` and `{{SLUG}}_captions_30s.srt` — word by word (one or two words per caption).
5. With `{{VIDEO}}`: `{{SLUG}}_ugc_15s_1080x1920.mp4` and `_30s_1080x1920.mp4` with the captions burned in, and a screenshot of each timeline.
6. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`. The 30 s version needs three true points about the product; with fewer in the material, make only the 15 s and say so. With no true point at all, stop here and list what is needed.
2. Write both scripts in `vo-script.md` on the structures below, in the second person, as spoken: contractions, short sentences, pauses where a person breathes.
3. Choose the voice; record the first line of the 15 s and check its `duration_s` and the product's name; fix the text before the rest.
4. Record every line, one clip each, same voice and settings; check each `duration_s` against its window and fix as in **Craft rules**.
5. Split each line's `.srt` into word-by-word captions (when the `.srt` times whole lines, spread the words over the line's time by their length) and write one caption file per version.
6. With `{{VIDEO}}`: place the clips, a cutaway on each named thing (broll-cutaways), the captions in the captions font from `brand.json`, export, look at a frame at phone size.
7. Review against **Checks**, write `review.md`.

## Script — 15 s

Pace 2.5 words a second; budget = seconds × 2.5, rounded down. Aim for about 27 words.

| # | Role | Window | Seconds | Word budget |
|---|---|---|---|---|
| 01 | Hook: the everyday moment the audience knows | 0.0–3.0 | 3.0 | 7 |
| 02 | What `{{PRODUCT}}` does about it | 3.4–6.8 | 3.4 | 8 |
| 03 | A second true feature | 7.2–10.8 | 3.6 | 9 |
| 04 | `{{CTA}}`, casual | 11.2–13.6 | 2.4 | 6 |
| — | End card | 13.6–15.0 | 1.4 | — |

The windows (12.4 s), three airs of 0.4 s (1.2 s) and the end card (1.4 s) add up to 15.0 s.

## Script — 30 s ("three things")

Aim for about 50 words. The viewer stays for the third thing, so the third is the one that matters most.

| # | Role | Window | Seconds | Word budget |
|---|---|---|---|---|
| 01 | Setup: three things people miss when they choose this kind of product | 0.0–3.6 | 3.6 | 9 |
| 02 | Thing one, and why it matters | 4.0–8.2 | 4.2 | 10 |
| 03 | Thing two, and why it matters | 8.6–12.8 | 4.2 | 10 |
| 04 | Thing three, flagged as the one that matters most | 13.2–17.0 | 3.8 | 9 |
| 05 | How `{{PRODUCT}}` handles it | 17.4–21.0 | 3.6 | 9 |
| 06 | Wrap: all three, one product | 21.4–24.0 | 2.6 | 6 |
| 07 | `{{CTA}}` | 24.6–26.4 | 1.8 | 4 |
| — | Product b-roll and end card | 26.4–30.0 | 3.6 | — |

The windows (23.8 s), five airs of 0.4 s and one of 0.6 s (2.6 s) and the end card (3.6 s) add up to 30.0 s.

## Craft rules

- The narrator is a narrator or a fictional presenter, never a customer: no line in the first person about buying or using the product, no results, ratings or testimonials. They speak to the viewer about what the product actually does.
- Natural and slightly informal, as if telling a friend; no announcer tone; pauses where a person would breathe.
- Every point (things one to three, the features) is a real feature from the material; no point, no line.
- A line too long for its window: cut words first; then a faster rate, at most +10 %.
- A cutaway lands on the word that names the thing, not after it.
- Captions word by word, high in the safe area, never in the bottom fifth of the 9:16 frame.

## Checks

- Every line within its word budget; every clip's `duration_s` within its window, with the rate used.
- No line in the first person about using or buying the product; every feature found in `proof.txt` or the user's words.
- Captions match the spoken words, in the real spelling, one or two words each.
- With `{{VIDEO}}`: each version exactly its length; the timeline screenshot shows each cutaway starting while the word that names it is heard; a frame at 360 px wide with a caption is legible.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: version, line, words, budget, duration, window, rate, file.
