---
name: Localising a narration into other languages (same cut)
category: Voice-over & music
description: Takes an approved narration in one language and makes it in one or more other languages for the same edit: scripts written for the ear in each language (not literal translations) in the same line windows, recorded with CraftCrew's narrator, with captions, translated on-screen text and one export per language.
skills: voice-over, promo-video, social-formats
plan_first: false
---
Make the approved `{{SOURCE_LANGUAGE}}` narration of `{{PRODUCT}}` by `{{BRAND}}` in each of `{{TARGET_LANGUAGES}}` for the same cut: the same messages in the same line windows, written for the ear in each language, recorded with CraftCrew's narrator, with captions and the on-screen text in that language. Use the voice-over skill (and its `directing.md`), promo-video for the edit and social-formats for the exports.

## Inputs

- `{{SOURCE_LANGUAGE}}` — the language of the approved narration (required).
- `{{TARGET_LANGUAGES}}` — the languages to make, each with its market when it differs by country (required).
- `{{PRODUCT}}` and `{{BRAND}}` — the names, which stay as they are in every language unless the material gives a local name.
- `{{MARKET}}` — per target language, where it runs (optional; default: the language's main market, ASSUMPTION).
- `{{VOICE}}` — per language, a voice of the same character as the source voice (optional; default: chosen from `narration_voices` for that language as in the voice-over skill).
- `{{VIDEO}}` — the cut, a FilmCraft or EffectCraft project in the session folder (required for the on-screen text and the exports; without it you deliver clips, captions and scripts).
- `{{SLUG}}` — the short name every file starts with (default: from the source files).
- Material in `{{MATERIAL_FOLDER}}`:
  - `vo-script.md` — the approved source script with its line windows (required), and its clips.
  - `proof.txt` — facts, prices, currencies, delivery and offer terms per market, with sources.
  - `glossary.md` — terms the brand keeps or translates in a fixed way, per language (optional).
  - `pronunciation.txt` — how the names are said in each language (optional).

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for every choice, MISSING for every gap (for example a price for a market the material does not cover).
2. `vo-script_<language>.md` per target language — line, window, the source line, the new line as spoken, the caption text, its duration; the voice and why.
3. `{{SLUG}}_vo_<language>_<nn>.wav` with their `.srt`; `{{SLUG}}_captions_<language>.srt`.
4. `onscreen_<language>.md` — every title, label and CTA on screen, source and translation, and whether it fits its space.
5. With `{{VIDEO}}`: one export per language, `{{SLUG}}_<length>s_<language>.mp4` (the language as its two-letter code), captions burned in, and a frame of each title at phone size.
6. `review.md` — the checks below and a table per language: line, words, duration, window, difference from the source clip.

## Work plan

1. Read the material. Write `brief.md`. Without the approved source script and its windows, stop here and ask for them.
2. For each language, write `vo-script_<language>.md`: each line carries the source line's message in that language's natural phrasing, idioms and word order; the CTA is a natural phrase of that language, not a word-for-word translation. Prices, currencies, dates and terms come from `proof.txt` for that market; MISSING when they are not there.
3. Choose the voice per language, of the same character as the source (gender, age, warmth, energy). Record line 01 and check its `duration_s` and the names; fix before the rest.
4. Record every line, one clip each, same voice and settings within a language; check each `duration_s` against the source window. Languages differ in length: when a line runs over, rewrite it shorter first; then a faster rate, at most +10 %.
5. Translate the on-screen text into `onscreen_<language>.md`. In the project, replace it per language, render each title's frame and check it fits its space; a title that does not fit is rewritten shorter in that language, never shrunk below the size of the source title.
6. With `{{VIDEO}}`: per language, the clips at the source windows, the captions, the on-screen text; export, look at a frame of each title at phone size.
7. Review against **Checks**, write `review.md`.

## Craft rules

- Write for the ear in each language, not a translation of the source text: the same message and the same line windows, the language's own rhythm.
- Measure durations, not word counts: a word count means different things in different languages; the clip's `duration_s` against its window is the test.
- Names, the brand's fixed terms (`glossary.md`) and the product's name stay as they are; test their pronunciation in each language with the first line.
- Each market gets its own true terms: price, currency, delivery, offer dates, legal lines only from the material for that market.
- The same voice character in every language, so the brand sounds like one person.
- Captions and on-screen text in the same language as the voice of that export.

## Checks

- Every line of every language within its source window, with the rate used (never above +10 %).
- Every price, date and term found in `proof.txt` for that market; none carried over from the source market.
- Every on-screen text replaced in every export (frames compared with the source at each title).
- The captions match the spoken words in the real spelling.
- `review.md` ends with the table per language, including the difference in seconds from each source clip.
