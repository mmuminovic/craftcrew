---
name: Brand manifesto in typography (30 s, one-take)
category: Spec ad
description: A 30 s one-take manifesto for an anniversary, a rebrand or a values campaign: the world is pure typography, the camera dollies forward through it and every station is one phrase, with an optional voice reading it. Built in EffectCraft and SoundCraft, in four aspect ratios.
skills: spec-ad, typography, music-for-video, voice-over, social-formats
plan_first: false
---
Build a 30 s brand manifesto for `{{BRAND}}` in EffectCraft, with its music in SoundCraft: the world is made only of the manifesto's letters and words placed in depth, the camera moves forward the whole time in one long dolly, and each station is one phrase. Use the spec-ad skill, with typography, music-for-video, voice-over (only when there is a voice) and social-formats.

## Inputs

- `{{BRAND}}` — the brand (required).
- `{{MANIFESTO}}` — the approved text, six short phrases, at most 40 words in all (optional; default: drafted from the brand's values in the material, marked DRAFT for the brand's approval).
- `{{OCCASION}}` — what the manifesto marks, such as an anniversary or a rebrand (optional).
- `{{AUDIENCE}}` — who it speaks to (optional; default: from the brand).
- `{{CTA}}` and `{{URL}}` — an optional last line and address on the end card (`{{URL}}` only from the material).
- `{{TONE}}` — three words (optional; default: from the brand); `{{AVOID}}` (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; the headline face is the display face of the world.
- `{{VOICE_OVER}}` — yes or no (optional; default: yes); `{{VOICE}}` — the kind of voice (optional; default: chosen to fit the tone from the narrator's voices for `{{LANGUAGE}}`).
- `{{MUSIC_STYLE}}` — the score (optional; default: a cinematic build, piano then strings).
- `{{LANGUAGE}}` — of the text and the voice (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the brand).
- Material in `{{MATERIAL_FOLDER}}`:
  - `manifesto.txt` — the approved text, one phrase per line, and who approved it (optional; see `{{MANIFESTO}}`).
  - `brand/` — the logo and the fonts (required: the world is the font).

## Deliverables

1. `brief.md` — the filled brief, the phrases with their word counts, the station table with frame numbers and the cue sheet.
2. `vo-script.md` and the voice clips, when there is a voice.
3. `{{SLUG}}_manifesto_30s_1920x1080.mp4` and the same film composed for `_1080x1920`, `_1080x1080` and `_1080x1350`; an `.srt` per format when there is a voice.
4. `{{SLUG}}_manifesto_30s_preview_960x540.mp4` — the half-size preview you reviewed.
5. A poster PNG per format, from the turn (station 5).
6. The mix as WAV and its stems; the saved EffectCraft project and SoundCraft session.
7. `review.md` — the checks below with their results; `handoff.md` — the text's approval by the brand when it is a DRAFT.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If the brand's fonts are missing, stop here and list them. If the approved text has more than six phrases or 40 words, stop and say so: it does not fit 30 s, and approved copy is never shortened by you.
2. Without an approved text, draft six phrases from the brand's values in the material, mark them DRAFT, and put the approval into `handoff.md`.
3. Lay out the stations on the beat grid (below) and derive every frame number from the beats.
4. With a voice: write `vo-script.md` (one clip per phrase) and record it with the voice-over skill before the music.
5. Build the 16:9 master in EffectCraft: the near letters, the phrases, the far words, the dolly, the color flip.
6. Score it in SoundCraft on the same grid, with a marker on every station; place each clip at its station's start plus 0.3 s.
7. Render the preview, review it against **Checks**, fix what fails.
8. Compose the other three formats each on its own, render all four and the posters, write `review.md` and `handoff.md`.

## Format

- 1920×1080 master, 30 fps, exactly 900 frames (30.0 s), 180° shutter, a 3D camera with depth of field.
- 90 BPM = 20 frames per beat, 45 beats.

## Stations

Each station is one phrase: near, large letters passing by; mid, the phrase; far, faded large words.

| # | Station | Beats | Frames | Seconds | What happens |
|---|---|---|---|---|---|
| 1 | Phrase 1 | 7 | f0–139 | 0.0–4.67 | The first phrase, word by word from f0; the dolly already moving. |
| 2 | Phrase 2 | 8 | f140–299 | 4.67–10.0 | The second phrase. |
| 3 | Phrase 3 | 8 | f300–459 | 10.0–15.33 | The third phrase. |
| 4 | Phrase 4 | 8 | f460–619 | 15.33–20.67 | The fourth phrase. |
| 5 | Turn ★ | 7 | f620–759 | 20.67–25.33 | The fifth phrase: the background flips from dark to `{{ACCENT_COLOR}}`, and for the first time the camera changes direction (a 3° yaw). The hero frame. |
| 6 | End card | 7 | f760–899 | 25.33–30.0 | The sixth phrase and the logo on f780, `{{CTA}}` and `{{URL}}` if given; the camera comes to rest on f899 only. |

The beats add up to 45 (7 + 8 + 8 + 8 + 7 + 7) and the frames to 900.

Transitions: 2 beats each, through the letters of the next phrase; letters close to the lens fade out before the camera reaches them.

## Sound

- The same 90 BPM grid with a marker at every station; `{{MUSIC_STYLE}}`: piano in stations 1–2, strings from 3, full power on f620, the last chord to f899.
- A quiet whoosh on every transition, its peak on the measured velocity peak (at most 2 frames off).
- The voice, when there is one: one clip per phrase at its station's start plus 0.3 s, the music 12–18 dB below it.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## Craft rules

- Typography is the whole world: `{{HEADLINE_FONT}}` with tight tracking, `{{BODY_FONT}}` for small text, two families at most, one accent word per phrase in `{{ACCENT_COLOR}}` or a heavier weight.
- Words enter on the beat, word by word, with a 6-frame blur-in; nothing flickers.
- With a voice, a phrase of more than seven words gets a shorter form on screen; the voice says the full phrase.
- Each phrase stays readable for at least 0.3 s per word plus 0.5 s.
- No photos or footage: words, lines and light only.
- Each format is composed, not cropped: in 9:16 the phrases break into two or three lines in a larger size, nothing in the bottom 20 %.

## Checks

- Every phrase on screen for at least 0.3 s per word plus 0.5 s (word counts in `brief.md` against the station lengths).
- No word cut off or crossing the safe zone in any format (a frame of every phrase per format).
- No fallback font (the missing-fonts check in EffectCraft and a zoomed frame of each phrase).
- The camera's velocity, measured frame by frame: never 0 before f899; never backward.
- The whooshes within 2 frames of the measured peaks; each voice clip inside its station.
- The on-screen text matches the approved text or is marked DRAFT in `handoff.md`.
- Measured loudness and true peak of the mix.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: format, length, file, poster, measured peaks, whoosh offsets, loudness.
