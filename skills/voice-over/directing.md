# Directing the read

The narrator reads `text` exactly as written: every character is a sound or a pause. Directing
the read means writing the text so it can only be said one way, choosing the voice, and fixing a
bad take by changing the words, not by hoping.

## Text for the ear

**Only spoken words go into `text`**: no speaker labels, stage directions, bracketed cues,
markdown, emoji or hashtags. Keep the script table for those; `text` is the line alone.

**Numbers as they are said** (in the language of the read; these are English):

| Written | In `text` |
|---|---|
| 2026 (a year) | twenty twenty-six |
| 1,299 (a count) / $1,299 (a price) | one thousand two hundred ninety-nine / twelve ninety-nine |
| €4.99 | four ninety-nine (or "four euros ninety-nine" where that is how it is said) |
| 3.5 | three point five |
| 50% | fifty percent |
| 3–5 days | three to five days |
| 9:30 | nine thirty |
| 14 Nov | November fourteenth |
| 1st, 2nd | first, second |
| 24/7 | twenty-four seven |
| +1 555 0100 | plus one, five five five, zero one hundred (digits grouped with commas) |

**Units and symbols** written out: "250 ml" → "two hundred fifty milliliters", "5 kg" → "five
kilos", "20°C" → "twenty degrees", "4K" → "four K", "5000 mAh" → "five thousand milliamp-hours",
"&" → "and", "+" → "plus", "/" → "or" or "per", "#1" → "number one", "×2" → "two times".

**Abbreviations** written out: "e.g." → "for example", "etc." → "and so on", "vs." → "versus",
"approx." → "about", "min" → "minutes", "Dr." → "Doctor".

**Acronyms**: said as letters, write them with spaces or hyphens ("U S B", "F-A-Q"); said as a
word, leave them ("NASA"); mixed, write how they sound ("JPEG" → "jay-peg"). Never ALL CAPS for
emphasis: a voice may spell it out.

**Web addresses**: "craftcrew.app/start" → "craftcrew dot app slash start"; no "https", no "www"
unless the brand says it.

**Brand and product names**: record the name alone first (voice-over step 3). If it is said
wrong, respell it the way it sounds ("Qiro" → "keer-oh", "Lumae" → "loo-may") and keep a
pronunciation list in `vo-script.md`: the name, how it is said, the respelling that worked. The
respelling lives only in `text`: **the captions keep the real spelling**, so correct the `.srt`
or the caption (FilmCraft `captions.setText`) wherever the respelling shows. Try the real
spelling first; respell only what a take proves wrong.

## Punctuation is the pacing

- **Comma**: a short breath. **Full stop**: a full pause and a falling end. Most of the rhythm
  comes from these two.
- **Question mark**: the pitch rises; use it only for real questions.
- **Dash**: a break with a little tension before what follows ("It's light — really light.").
- **Ellipsis**: hesitation; once a script at most. **Exclamation mark**: rarely; a row of them
  sounds shouted.
- **A longer silence** is air in the timeline between two clips, not a string of dots.
- Every clip ends with a full stop (or a real question mark) so the voice lands down, not mid-air.

## Emphasis

No setting moves the stress; the words do.

- Put the word that matters **last** in the sentence: "Ten hours of battery" is weaker than "The
  battery lasts ten hours."
- **Isolate it**: a short sentence after a long one carries the weight ("One tap. Done.").
- **Contrast** puts stress where you want it: "Not faster. Simpler."
- Repeat a key word rather than replace it with a synonym; the ear holds on to the repeat.

## Pace per format

| Format | Pace | How it should sound |
|---|---|---|
| Social ad, reel (6–30 s) | 2.5–3 words a second | energy from the first word, no warm-up; the hook line first |
| Product demo | as fast as the action allows | each line lands as its action happens on screen |
| Explainer, tutorial | 2–2.3 words a second | steady and clear; a beat of air after each step |
| Brand film, premium | 1.8–2.2 words a second | more air, longer pauses, lower energy |
| CTA and end card | slower than the rest | the brand name and the verb clear, nothing after it |

Count the words of every line against its time (voice-over step 1). Too many: cut words first;
the narrator's rate or speed comes only after that, and only a little (voice-over step 3).

## Splitting lines into clips

- **Split where the picture cuts**, so each clip can be moved on its own: one line per shot.
- **Never split a sentence** across two clips: the intonation restarts and the seam is heard.
- **Keep clips short**, a sentence or two; a long block of text can drift in tone and pace
  toward its end. Split long narration at paragraph breaks.
- **One voice and the same settings for every clip** (`voice`, `language`, the same rate), so the
  clips sound like one read.

## Choosing the voice

`narration_voices` with the `language` lists the voices with gender and description.

1. **Hard requirements first**: the language, and the gender or age when the user or the brand
   names one. Read them from the list's fields, never from a voice's name.
2. **Then the tone**, by what the listener is doing: scrolling a feed wants attack and momentum;
   learning something wants a calm voice that stays out of the way; a premium brand wants
   warmth and space. A brand narrator should be neutral enough to use again next month.
3. **A character** (a customer quote, a dialogue) gets a voice that fits the age and the way the
   line is written, and keeps it on every line of that character.
4. **Unsure between two or three?** Record the same short line (the hook) with each, named
   `<campaign>_vo_audition_<voice>`, and let the user choose (when this message may ask), or pick
   and say why. When the narrator counts characters (the `narrate` answer says which narrator
   spoke), auditions are one short line, never the script.

## Retakes

Listen to the clip or look at its `duration_s`; then fix the cause:

| What is wrong | Fix |
|---|---|
| a name, number or acronym said wrong | write it as it is said, or respell it (above) |
| stress on the wrong word | reorder the sentence or split it; no setting fixes stress |
| too long for its time | cut words; then a small rate change |
| flat, no energy | shorter sentences, a dash or a full stop where the line should land; else another voice |
| a glitch, a garbled word, a strange breath | record the same text again |
| the voice drifts over a long clip | split it into shorter clips |
| wrong accent or language | the right `language`, and a voice that covers it |
| right words, wrong character | another voice, then every line again with it |

A retake has the same voice and settings as its neighbors; if it still sounds different, record
the neighbors again too. `narrate` gives a taken name `-2`, `-3`: use the answer's `audio`, never
write over a take, and note in `vo-script.md` which take is used.

Parts adapted from superCMO-skills by SupercmoHQ (Apache 2.0; the license is in NOTICE.md next to this file).
