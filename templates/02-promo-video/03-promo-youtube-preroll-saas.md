---
name: YouTube pre-roll for B2B software (15 s + 30 s, 16:9 + 1:1)
category: Promo video
description: A skippable YouTube ad for a B2B software product, in a 15 s and a 30 s cut, where the hook and the brand land before the skip button; built in EffectCraft from the user's screen recordings with a narrated voice-over, music from SoundCraft and 1:1 versions for LinkedIn.
skills: promo-video, ad-creative, voice-over, music-for-video, typography, social-formats
plan_first: false
---
Make two cuts of a skippable YouTube in-stream ad for `{{PRODUCT}}` by `{{BRAND}}`, aimed at `{{AUDIENCE}}`: 15 s and 30 s, built in EffectCraft from the user's screen recordings, with a voice-over from CraftCrew's narrator and music from SoundCraft, then composed again in 1:1 for LinkedIn. The viewer knows what the product is and what they get before the skip button. Use the ad-creative skill for the angle and the proof, then promo-video for the edit, with voice-over, music-for-video, typography and social-formats.

## Inputs

- `{{PRODUCT}}` — the software, as it is named (required).
- `{{BRAND}}` — the company (required).
- `{{AUDIENCE}}` — the role and the situation of the buyer (required).
- `{{AWARENESS_STAGE}}` — problem-aware or solution-aware (optional; default: problem-aware).
- `{{KEY_MESSAGE}}` — the promise the viewer gets by not skipping, one sentence (optional; default: from the ad-creative angle).
- `{{CTA}}` and `{{URL}}` — the end card's call to action and address; a trial or a discount only if the material states it.
- `{{LANGUAGE}}` — of the voice and the text (default: the language of the user's words).
- `{{TONE}}` — three words (optional; default: from the brand); the voice is professional and warm unless the tone says otherwise.
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/`.
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `screen/` — screen recordings of the main flow on a demo account, 1920×1080 or larger, 30 fps (required).
  - `brand/` — the logo and the fonts.
  - `proof.txt` — facts with their sources (users, integrations, certifications); empty means no proof with a number.

## Deliverables

1. `brief.md` — the filled brief, the angle, the hook candidates with scores, the beat tables of both cuts with source and frames.
2. `vo-script.md` — the voice lines per beat with their measured lengths, and the voice clips.
3. `{{SLUG}}_youtube-instream_15s_1920x1080.mp4` and `{{SLUG}}_youtube-instream_30s_1920x1080.mp4`.
4. `{{SLUG}}_linkedin-feed_15s_1080x1080.mp4` and `{{SLUG}}_linkedin-feed_30s_1080x1080.mp4`, each composed for the square.
5. A half-size preview of the 15 s cut, a poster PNG per file, the captions as `.srt`, the music as WAV, the saved EffectCraft project and SoundCraft session.
6. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If there are no screen recordings, stop here and list what is needed: a mock-up never stands in for the product.
2. With ad-creative, choose the angle for `{{AWARENESS_STAGE}}` (a pain hook for problem-aware, a demo hook for solution-aware) and list the proof from `proof.txt`. Write at least five hooks of different types, score them, keep the best.
3. Write `vo-script.md` (about 35 words for 15 s, about 70 for 30 s; the hook is the first sentence, said from 0.0 s), record it with the narrator, measure every line and fit it to its beat.
4. Build the 15 s and 30 s compositions in EffectCraft on the frames below; the first 150 frames are the same in both.
5. Make the music in SoundCraft for the locked voice, ducked under it; place voice, music and captions.
6. Render the 15 s preview, review against **Checks**, fix. Compose both 1:1 versions, render everything, write `review.md`.

## Format

- 1920×1080 and 1080×1080, 30 fps; 15 s = 450 frames, 30 s = 900 frames.
- 120 BPM = 15 frames per beat.

## Beats

Both cuts open the same way:

| Frames | Seconds | What happens |
|---|---|---|
| f0–44 | 0.0–1.5 | The screen recording in motion: the cursor clicks, the result appears; the hook on screen and spoken from f0. |
| f45–89 | 1.5–3.0 | A 140 % punch-in on the result; `{{PRODUCT}}` small in the top-left corner. |
| f90–149 | 3.0–5.0 | `{{KEY_MESSAGE}}` and a small logo: the viewer knows what they get if they stay. |

15 s, then:

| Frames | Seconds | What happens |
|---|---|---|
| f150–329 | 5.0–11.0 | Three features, 60 frames each, each with its benefit in 3–5 words; a re-hook at f240. |
| f330–449 | 11.0–15.0 | End card: logo, `{{CTA}}`, `{{URL}}`. |

The 15 s frames add up to 450 (150 + 180 + 120).

30 s, then:

| Frames | Seconds | What happens |
|---|---|---|
| f150–359 | 5.0–12.0 | The old way shown (the workaround the audience uses today), on screen, not in words. |
| f360–659 | 12.0–22.0 | Three features, 100 frames each; a re-hook at f510. |
| f660–779 | 22.0–26.0 | Proof from `proof.txt`; no proof, then a fourth result on screen. |
| f780–899 | 26.0–30.0 | End card: logo, `{{CTA}}`, `{{URL}}`. |

The 30 s frames add up to 900 (150 + 210 + 300 + 120 + 120).

## Sound

- The voice leads; the music 12–18 dB under it, ducked where it speaks; an impact on f0, the peak on the end card.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP; burned-in captions from the voice's `.srt`.

## Craft rules

- The product name or logo is on screen before f150 in both cuts: a skipped ad still leaves the brand.
- Screens keep their real UI colors; enlarge the part that matters instead of showing a whole desktop.
- Demo data only: no real customer names, emails or figures in any recording.
- The 1:1 versions are composed for the square: the screen cropped to the relevant part, text re-laid out, never a letterboxed 16:9.
- Claims, numbers and certifications only from `proof.txt`.

## Checks

- Exact frame counts of every export (450 and 900).
- The frame at 4.9 s (f147) contains the product name or the logo in every cut.
- Every voice line inside its beat (measured lengths in `vo-script.md`); the hook line starts within 0.3 s of f0.
- No fallback font; captions match the voice word for word.
- Every claim on screen or in the voice found in `proof.txt`.
- Measured loudness and true peak of each mix.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: cut, format, file, frames, poster, loudness, true peak.
