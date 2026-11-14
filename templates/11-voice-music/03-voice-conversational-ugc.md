---
name: Conversational UGC-style narrator
category: Voice-over & music
description: Pick for a faceless ad that should sound like talking to a friend, not like an ad. Narrator or fictional presenter only, never a customer. Timed 15 s and 30 s scripts, word-by-word subtitles. 9:16.
skills: voice-over, ugc-video, broll-cutaways
plan_first: false
---
Record a relaxed, conversational narration for {{PRODUCT}}, in UGC style, in {{LANGUAGE}}.

## Important

The narrator is a narrator (or a fictional presenter), NOT a customer. They do not say "I bought it" or "it helped me", and there are no invented results or ratings. They speak to the viewer, in the second person, about what the product actually does.

## Voice

Natural, slightly informal, as if telling a friend in the kitchen. ~2.5 words per second, pauses where a person would breathe. No announcer tone.

## Script — 15 s (≈31 words)

| # | Time | Line | Words |
|---|---|---|---|
| 01 | 0.0–3.0 s | Know that feeling when your backpack falls apart? | 8 |
| 02 | 3.4–6.8 s | Well, this one has a bottom that keeps water out. | 10 |
| 03 | 7.2–10.8 s | {{TRUE_FEATURE_2 — e.g. "And a laptop pocket that opens from the side."}} | up to 9 |
| 04 | 11.2–13.6 s | Take a look, link's below. | 5 |
| — | 13.6–15.0 s | end card | |

## Script — 30 s (≈57 words)

| # | Time | Line | Words |
|---|---|---|---|
| 01 | 0.0–3.6 s | Okay, three things nobody looks at when buying a backpack. | 10 |
| 02 | 4.0–8.2 s | One. The bottom. If it's not reinforced, first snow, wet laptop. | 11 |
| 03 | 8.6–12.8 s | Two. The straps. {{TRUE_FACT_ABOUT_THE_STRAPS}} | 2 + up to 9 |
| 04 | 13.2–17.0 s | Three, and it matters most. Where your keys live. | 9 |
| 05 | 17.4–21.0 s | {{PRODUCT}} hides a small pocket under the handle for that. | 9 |
| 06 | 21.4–24.0 s | All three things, one backpack. | 5 |
| 07 | 24.6–26.4 s | The link's below. | 3 |
| — | 26.4–30.0 s | product b-roll and end card | |

Record sentence by sentence. Subtitles word by word (UGC style), in the subtitle font from brand.json.

## Pacing rules

| Format | Words per second | 6 s | 15 s | 30 s | 60 s |
|---|---|---|---|---|---|
| Social, advertising | 2.5–3 | ~15 | ~35 | ~70 | — |
| Product demo | as much as the action allows | — | ~35 | ~70 | ~140 |
| Explainer, tutorial | 2–2.3 | — | ~30 | ~60 | ~125 |
| Brand film, premium | 1.8–2.2 | — | ~28 | ~55 | ~110 |
| Whisper, luxury | ~1.5 | ~8 | ~20 | ~40 | — |

The numbers in the table are an upper limit without pauses; with air between sentences and an end card, expect 15–25 % fewer words.

- 0.3–0.5 s of air between sentences and before the end card.
- One sentence = one clip (WAV + `.srt` for subtitles), placed under the picture in FilmCraft or EffectCraft.
- Numbers and names written the way they are spoken; the most important word at the end of the sentence.
- If a sentence does not fit, shorten the text first. The voice is sped up by at most +20 %.
- The example lines are **templates**: fill everything in `{{...}}` with true data. Do not invent figures, awards, quotes or customer statements. The word count next to each line excludes placeholders.

## Going further

- If you have a real creator, their voice always beats TTS. This prompt is for "faceless" ads with b-roll.
- The "three things nobody looks at" structure holds attention because the viewer waits for the third. Keep it and replace the content.
- Put a b-roll cutaway exactly on each named thing ("the bottom", "the straps") (`broll-cutaways`).
