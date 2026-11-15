---
name: Pronunciation test before a narration
category: Voice-over & music
description: Before a full recording, finds every word the narrator may say wrong in a script (brand and product names, foreign and technical words, terms of a community or a faith), records each in short test sentences with alternative spellings for the user to hear, then records the full narration with the forms the user picked.
skills: voice-over
plan_first: true
---
Build and test a pronunciation list for the narration of `{{PRODUCT}}` by `{{BRAND}}` in `{{LANGUAGE}}` before the full script is recorded with CraftCrew's narrator, then record the script with the forms that the user confirmed. Use the voice-over skill and its `directing.md` (text for the ear, respelling, retakes).

## Inputs

- `{{BRAND}}` and `{{PRODUCT}}` — the names as written (required).
- `{{LANGUAGE}}` — of the narration (default: the language of the script).
- `{{VOICE}}` — the narrator voice (optional; default: the session's narrator, else one chosen as in the voice-over skill for `{{LANGUAGE}}`).
- `{{AUDIENCE}}` — who listens, and the community whose terms the script uses, if any (optional).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `script.md` or `vo-script.md` — the script to be recorded (required).
  - `pronunciation.txt` — how names and terms are said, from the user or the brand (optional).
  - `terms.md` — the community's or the faith's own spelling of its terms in `{{LANGUAGE}}`, with the source the user trusts (when the script uses such terms).

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for every choice, MISSING for every gap.
2. `pronunciation.md` — per word: as written, its kind (name, foreign word, acronym, number, community term), how it should be said (from the material, else MISSING), the spellings tested, the clip of each, and after review the form chosen.
3. Test clips `{{SLUG}}_pron_<nn>_<a|b|c>.wav`, each a short sentence with the word in it.
4. After the review: the full narration `{{SLUG}}_vo_<nn>.wav` with its `.srt`, the script with the chosen forms in the narrator's text and the real spelling in the captions, and `review.md`.

## Phases

1. **Test** — delivers `brief.md`, `pronunciation.md` and the test clips; review: the user listens to each word's takes and marks the right one, or says how it is said.
2. **Record** — delivers the full narration with the chosen forms, its captions and `review.md`; review: the user listens to the finished narration.

## Phase 1: building the test

1. Read the script and write `brief.md`. Choose the voice; if no voice in `narration_voices` speaks `{{LANGUAGE}}`, record nothing and list in `brief.md` the voices of the nearest languages the narrator has, for the user to choose.
2. List every risky word in `pronunciation.md`: the brand and product names, words from another language, technical terms, acronyms, numbers, units, web addresses, people's and place names, and the community's or faith's terms.
3. For each word, test sentences of three to six words in `{{LANGUAGE}}`, built like the script's own line, with the word in the middle and once at the end. Take `a` uses the real spelling; `b` and `c` only where `a` may be wrong: a respelling the way it sounds, or a written-out form (numbers, acronyms, addresses as in `directing.md`).
4. Record the takes with the same voice and settings the full narration will use. Note each take's file in `pronunciation.md`, and where the material says how a word is said, which take matches it on paper.

## Phase 2: recording

1. Put the chosen forms into the narrator's text of every line; the captions keep the real spelling.
2. Record the script line by line (voice-over skill), same voice and settings as the test; check each `duration_s` against its window.
3. Correct every `.srt` where a respelling shows, and write `review.md`.

## Craft rules

- Try the real spelling first; respell only what a take shows is wrong.
- A respelling or a written-out form lives only in the narrator's text; captions, on-screen text and the script for the user keep the real spelling.
- One voice and the same settings for the test and the narration: a fix found with one voice may not hold for another.
- A community's or a faith's terms in its own spelling for `{{LANGUAGE}}`, from `terms.md` or the user; never your own transliteration presented as correct.
- Never record sacred text (scripture, prayers, recitation) with the narrator: it comes only as a recording from a verified source the user gives, with permission, placed as a separate clip.
- Dates and times of an occasion in the script come from an official source the user gives; MISSING otherwise.

## Checks

- Every name, foreign word, acronym, number and term of the script is in `pronunciation.md`, with at least take `a`.
- Every test clip exists and is named in `pronunciation.md`.
- After the review: every line uses the chosen form; no respelling in any caption (search the `.srt` files for each respelling).
- Every clip's `duration_s` within its window; the same voice and settings in every clip (listed in `review.md`).
