---
name: Owner talking head + b-roll (30–45 s, 9:16)
category: Promo video
description: A 30–45 s vertical video for a small business where the owner's face builds trust (a craftsperson, a shop, a practice): the owner's self-filmed takes cut tight in FilmCraft, b-roll of the work laid over on the spoken words, captions and an end card. Without the owner's footage it writes the shooting brief.
skills: ugc-video, broll-cutaways, promo-video, music-for-video, typography, social-formats
plan_first: false
---
Cut a 30–45 s vertical video in FilmCraft in which `{{SPEAKER}}`, the owner of `{{BRAND}}`, speaks to camera about `{{PRODUCT}}`: the best takes cut tight with jump cuts, then b-roll of the work laid over the words it shows while the owner's voice runs on, captions, and an end card. Use the ugc-video skill (the real-footage path) for the cut, broll-cutaways for the cutaways, promo-video for the hook and captions, music-for-video if music helps, typography and social-formats.

## Inputs

- `{{SPEAKER}}` — the owner, as they want to be named (required).
- `{{BRAND}}` — the business (required).
- `{{PRODUCT}}` — what the business offers (required).
- `{{AUDIENCE}}` — who should call or come in (optional; default: from the business).
- `{{KEY_MESSAGE}}` — the one reason to choose this business (optional; default: from what the owner says).
- `{{CTA}}` — what the owner asks the viewer to do, said by the owner (optional; default: from the takes).
- `{{TONE}}` — three words (optional; default: from the owner's way of speaking).
- `{{HEADLINE_FONT}}`, `{{BODY_FONT}}`, `{{PRIMARY_COLOR}}` — from `brand/`.
- `{{LANGUAGE}}` — of the speech and captions (default: the language of the takes).
- `{{SLUG}}` — the short name every file starts with (default: from the business).
- Material in `{{MATERIAL_FOLDER}}`:
  - `face/` — the owner speaking to camera, vertical, phone on a tripod, daylight; several takes are fine (required to cut).
  - `broll/` — short clips of the work, 5–10 s each.
  - `consents.txt` — consent of anyone else recognizable in `broll/` (staff, customers).
  - `info.txt` — address and phone, exactly as they must read.
  - `brand/` — the logo and the fonts.

## Deliverables

1. `brief.md` — the filled brief, five candidates for the first sentence with scores, the transcript with the chosen takes and the cutaway windows marked.
2. `cutaways.md` — one row per cutaway: start, end, the words it covers quoted, the shot, the source.
3. `{{SLUG}}_instagram-reel_<length>s_1080x1920.mp4`, `<length>` the cut's length in whole seconds; captions burned in and as `.srt`.
4. A half-size preview, a poster PNG (the owner mid-sentence, eyes open), the saved FilmCraft project; music as WAV if used.
5. `review.md` — the checks below with their results.
6. Without face footage instead: `shoot-brief.md` (the hook candidates, three to five points to say, framing, light, sound, how many takes) and `handoff.md` (what to film and where to put it).

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If there is no face footage, write `shoot-brief.md` and `handoff.md` and stop before building.
2. Transcribe the takes in FilmCraft; choose the best take of each point; write five candidates for the first sentence and score them as the promo-video skill does. If no take opens strongly, say which candidate to re-record in `review.md`.
3. Cut the face track: the first sentence from 0.0 s (no filler, no greeting or self-introduction before it), jump cuts with no pauses, a 115 % punch-in every 4–6 s, the owner's call to action last; 30–45 s in all. Lock it.
4. Plan the cutaways in `cutaways.md` and lay them over the locked cut as the broll-cutaways skill does, on V2, without sound.
5. Captions from the transcript; a 2 s end card (60 frames) after the last word with the logo and the address from `info.txt`.
6. Music, if it sounds natural: made in SoundCraft, 18 dB under the voice; or none.
7. Render the preview, review against **Checks**, fix, render the final, write `review.md`.

## Format

- 1080×1920, 30 fps; the length is the locked face cut plus 60 frames of end card, 30–45 s in all.

## Cutaways

- Each starts on the word it shows and ends between words; 1–2.5 s each, about 35–50 % of the time between the hook and the call to action.
- The first 3 s and the call to action stay on the owner's face; at least 1 s of face between two cutaways.
- Only the business's own footage; people other than the owner only as `consents.txt` allows.

## Craft rules

- The owner's words are not reordered to change what they mean; cuts remove pauses and false starts only.
- Captions word for word, one style, inside the safe band of the skill social-formats, never covering the face.
- For practices where trust is everything (a doctor, a lawyer), no music often sounds more honest.
- No claim on screen that the owner does not say or `info.txt` does not state.

## Checks

- The export's length equals the locked face cut plus 60 frames.
- No cutaway in the first 3 s; every cut in and out between words; every window quotes its words in `cutaways.md`.
- Captions match the speech word for word; no fallback font; captions readable at phone size.
- Address and phone compared with `info.txt`.
- Measured loudness (about −14 LUFS integrated, true peak at most −1 dBTP).
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: file, length, cutaways, coverage %, poster, loudness.
