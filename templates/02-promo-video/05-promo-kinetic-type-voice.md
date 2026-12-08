---
name: Kinetic typography with voice-over (30 s, 9:16 + 1:1)
category: Promo video
description: A 30 s promo carried by moving words for an offer with little footage but a strong message (a course, a webinar, a book, a talk): the narrator's voice first, then 1–4 words at a time timed to it, built in EffectCraft with music from SoundCraft, in 9:16 and 1:1.
skills: promo-video, voice-over, typography, music-for-video, social-formats
plan_first: false
---
Make a 30 s kinetic typography promo for `{{PRODUCT}}` by `{{BRAND}}`, aimed at `{{AUDIENCE}}`, in EffectCraft: the words are the actors, 1–4 at a time, each landing on the spoken word of a voice-over recorded first with CraftCrew's narrator, over music made in SoundCraft. Never a paragraph. Use the promo-video, voice-over and typography skills, with music-for-video and social-formats.

## Inputs

- `{{PRODUCT}}` — what is promoted: a course, a webinar, a book, a talk (required).
- `{{BRAND}}` — the person or company behind it (required).
- `{{AUDIENCE}}` — who it is for (required).
- `{{KEY_MESSAGE}}` — the one change it promises (optional; default: from `facts.txt`).
- `{{HOOK}}` — the first spoken line, a question or a claim (optional; default: the best of the hook candidates).
- `{{CTA}}` and `{{URL}}` — the end card's call to action and address; price and dates only from `facts.txt`.
- `{{VOICE}}` — the narrator voice (optional; default: one that fits the tone, chosen with the voice-over skill).
- `{{LANGUAGE}}` — of the voice and the text (default: the language of the user's words).
- `{{TONE}}` — three words (optional; default: from the brand).
- `{{PRIMARY_COLOR}}` (background), `{{ACCENT_COLOR}}` (the key word), `{{HEADLINE_FONT}}` (display), `{{BODY_FONT}}` — from `brand/`; the text color is the brand's text color on that background.
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `brand/` — the logo and the fonts.
  - `footage/` — 2–3 short clips (a lesson screen, the speaker, the book) (optional).
  - `facts.txt` — what people get (modules, chapters, sessions), length, price, dates, each as it must read (required).

## Deliverables

1. `brief.md` — the filled brief, the hook candidates with scores, the word-timed text plan (each on-screen phrase with the frame it lands on).
2. `vo-script.md` — the script (about 70 words), the clips' measured lengths, and the voice's `.srt`.
3. `{{SLUG}}_instagram-reel_30s_1080x1920.mp4` and `{{SLUG}}_instagram-feed_30s_1080x1080.mp4`, each composed for its format.
4. A half-size preview of the 9:16 cut, a poster PNG per format, captions as `.srt`, the music as WAV, the saved EffectCraft project and SoundCraft session.
5. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If `facts.txt` is missing, stop here and list what is needed: what the offer contains is never invented.
2. Write at least five hooks of different types, score them as the promo-video skill does, keep the best as the first line.
3. Write `vo-script.md` from `facts.txt` (the hook at 0.0 s, then the problem, what they get, the proof, the CTA), record it line by line with the narrator, and lock its timing: every word's frame is the clock for the text.
4. Build the 9:16 composition in EffectCraft: each phrase enters on its word; footage cut in where it exists.
5. Make the music in SoundCraft under the locked voice; place it.
6. Render the preview, review against **Checks**, fix. Compose the 1:1 version for itself, render both, write `review.md`.

## Format

- 1080×1920 and 1080×1080, 30 fps, exactly 900 frames (30.0 s).
- 100 BPM = 18 frames per beat, 50 beats.

## Text and motion

- 1–4 words on screen at a time; each phrase enters on its spoken word (a 6-frame slide or scale with an ease-out), holds still while it is read, and leaves with the same move the next one enters with.
- The key word of each line bigger and in `{{ACCENT_COLOR}}`; one motion language for the whole video.
- A change of layout every 3–5 s (90–150 frames): the layout rotates, a zoom-through a letter, a color inversion, a number that counts up from `facts.txt`; footage, when there is any, for 2–3 s with a push-in.
- The display font at about 140 px in 9:16, inside the safe band of the skill social-formats; sizes for 1:1 from the typography skill.

## Sound

- The voice leads; the music 12–18 dB under it, ducked where it speaks; a soft pop on a few key words, the peak on the CTA, the last hit ending by f899.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## Craft rules

- The voice is locked before any text is animated; the text follows the voice, never the other way round.
- The on-screen words are the shortest form of what is said, not a transcript; the captions transcribe, the kinetic text designs.
- Never a centered paragraph, never a whole sentence fading in at once, nothing that flickers or shows for a frame or two.
- Prices, dates, modules and results only from `facts.txt`; no promise of results.

## Checks

- Both exports exactly 900 frames.
- Every phrase lands within 3 frames of its spoken word (the text plan against the voice's `.srt`, checked on frames at five words).
- The slideshow test on the first 3 s; a layout change at least every 150 frames.
- No fallback font (the typography skill's check in EffectCraft and on a zoomed frame); text readable at phone size.
- Every fact on screen or in the voice found in `facts.txt`.
- Measured loudness and true peak.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: format, file, frames, poster, fonts per role, loudness.
