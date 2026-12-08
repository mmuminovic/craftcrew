---
name: Nonprofit donation appeal (30 s + 15 s, 9:16 + 16:9)
category: Promo video
description: A donation appeal for a charity, association or fundraiser: people's dignity before drama, verified figures only, the organization's real footage with consent and never generated people; a 30 s narrated cut and a 15 s cut, edited in FilmCraft with music from SoundCraft.
skills: promo-video, voice-over, music-for-video, social-formats, typography
plan_first: false
---
Cut a 30 s appeal and a 15 s cut for `{{APPEAL}}` by `{{BRAND}}` in FilmCraft from the organization's real footage, narrated by CraftCrew's narrator, with calm music made in SoundCraft. The goal is a donation at `{{URL}}`. People keep their dignity; every figure is verified. Use the promo-video skill with voice-over, music-for-video, social-formats and typography.

## Inputs

- `{{APPEAL}}` — the campaign's name (required).
- `{{BRAND}}` — the organization (required).
- `{{URL}}` — the donation page (required); `{{CTA}}` — the call to action (optional; default: donate).
- `{{AUDIENCE}}` — who is asked to give (optional; default: the organization's supporters).
- `{{KEY_MESSAGE}}` — what a gift does, concretely (optional; default: an amount and what it covers, from `facts.txt`).
- `{{TONE}}` — three words (optional; default: warm, calm, hopeful).
- `{{VOICE}}` — the narrator voice (optional; default: a warm, calm voice chosen with the voice-over skill).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/`.
- `{{LANGUAGE}}` — of the voice and the text (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the appeal).
- Material in `{{MATERIAL_FOLDER}}`:
  - `footage/` — the organization's real work (volunteers, deliveries, a building site, a classroom) (required).
  - `consents.txt` — written consent of every recognizable person; for children, their parents' (required when people are recognizable).
  - `facts.txt` — verified figures with their sources (what an amount covers, people reached, results of earlier campaigns) (required).
  - `brand/` — the logo and the fonts.

## Deliverables

1. `brief.md` — the filled brief, the hook candidates with scores, the beat tables of both cuts with frames and sources.
2. `vo-script.md` — about 65 words for 30 s and 30 for 15 s, the clips' measured lengths, the `.srt`.
3. `{{SLUG}}_instagram-reel_30s_1080x1920.mp4`, `{{SLUG}}_instagram-reel_15s_1080x1920.mp4`, `{{SLUG}}_youtube_30s_1920x1080.mp4`.
4. A half-size preview of the 30 s cut, a poster PNG per file, captions burned in and as `.srt`, the music as WAV, the saved FilmCraft project and SoundCraft session.
5. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If there is no real footage or `facts.txt` is missing, stop here and list what is needed: generated images of the people being helped are never used.
2. Choose one concrete object that tells the story (from the footage); write at least five "detail" hooks around it, none that shocks with pity; score them as the promo-video skill does, keep the best.
3. Write `vo-script.md` from `facts.txt`, record it line by line with the narrator, and lock its timing.
4. Cut the 30 s and the 15 s sequences on the frames below; make the music in SoundCraft under the locked voice.
5. Render the preview, review against **Checks**, fix. Compose 16:9 for itself, render all, write `review.md`.

## Format

- 30 fps; 30 s = 900 frames, 15 s = 450 frames.
- 60 BPM = 30 frames per beat (one beat a second).

## Beats

30 s:

| # | Beat | Frames | Seconds | What happens |
|---|---|---|---|---|
| 1 | Hook | f0–89 | 0.0–3.0 | The object, already in shot on f0; the first voice line from 0.0 s. |
| 2 | Need | f90–299 | 3.0–10.0 | One number from `facts.txt` counting up, two shots of the work. |
| 3 | What a gift does | f300–599 | 10.0–20.0 | An amount and what it covers, from `facts.txt`, with a shot of exactly that. |
| 4 | Result | f600–749 | 20.0–25.0 | A result of an earlier campaign, from `facts.txt`. |
| 5 | End card | f750–899 | 25.0–30.0 | `{{CTA}}`, `{{URL}}`, the logo. |

The frames add up to 900 (90 + 210 + 300 + 150 + 150).

15 s:

| # | Beat | Frames | Seconds | What happens |
|---|---|---|---|---|
| 1 | Hook | f0–89 | 0.0–3.0 | The same object. |
| 2 | What a gift does | f90–299 | 3.0–10.0 | The amount and what it covers. |
| 3 | End card | f300–449 | 10.0–15.0 | `{{CTA}}`, `{{URL}}`, the logo. |

The frames add up to 450 (90 + 210 + 150).

## Sound

- Calm, cinematic, piano-led; the music 12–18 dB under the voice, its peak on the end card; no trailer hits.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## Craft rules

- Dignity first: people shown as active, never as objects of pity; no shock images.
- Recognizable people only as `consents.txt` allows; children without a recognizable face unless their parents consented.
- No generated people, no staged scenes presented as real work.
- Every figure, amount and result exactly as in `facts.txt`; a progress figure only if the material says it is kept up to date.
- Every format composed for itself; text and captions inside the safe band of the skill social-formats.

## Checks

- Exact frame counts (900, 450, 900).
- Every figure compared with `facts.txt`; every recognizable person matched to `consents.txt`.
- Every voice line inside its beat; captions match the voice word for word.
- The slideshow test on the first 3 s; no fallback font; text readable at phone size.
- Measured loudness and true peak.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: cut, format, file, frames, poster, loudness.
