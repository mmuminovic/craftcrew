---
name: Upbeat launch bed (30 s and 15 s)
category: Voice-over & music
description: An upbeat, bright music bed for an app or product promo with fast cuts and kinetic text, composed in SoundCraft on the cut's moments: an impact on the first frame, a riser into the reveal, the peak on the CTA, an ending on the end card, sound design on its own stem, 30 s and 15 s bounces with stems.
skills: music-for-video, promo-video
plan_first: false
---
Compose an upbeat bed in SoundCraft for the promo of `{{PRODUCT}}` (`{{VIDEO}}`) at `{{TEMPO}}` BPM in `{{KEY}}`, on the cut's moments, in a 30 s and a 15 s version, and deliver the mixes, the stems and the session. Use the music-for-video skill (its steps, its reference for the style, the drum pattern, the sounds and the effects) and promo-video for putting the bed under the cut.

## Inputs

- `{{PRODUCT}}` — what the promo is for (for names and the brief).
- `{{VIDEO}}` — the cut, a FilmCraft or EffectCraft project or a rendered video in the session folder (required).
- `{{LENGTHS}}` — the versions (default: 30 s and 15 s; only lengths the cut has).
- `{{TEMPO}}` — the tempo (optional; default: 120 BPM, in the style's range of 110–124).
- `{{KEY}}` — the key and progression (optional; default: C major, C – G – Am – F, one chord a bar).
- `{{TONE}}` — three words for the energy (optional; default: bright, confident, light).
- `{{FPS}}` — the cut's frame rate (default: read from the video, else 30).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `cuts.md` or `storyboard.md` — the moments (hook, reveal, CTA, end card), every cut and every kinetic word with its time, when the project does not show them.
  - `vo/` — the narration clips with their times, when there is a voice (a reference only).
  - `reference/` — a track the user likes, for tempo, energy and instruments (never copied); `sounds/` — the user's own samples or sonic logo (optional).

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for every choice, MISSING for every gap.
2. `cue-sheet.md` — per version: every moment and cut with its time, bar|beat and frame, and the sound placed on it.
3. `{{SLUG}}_music_30s_<tempo>bpm.wav` and `{{SLUG}}_music_15s_<tempo>bpm.wav` — 24-bit WAV, the music alone.
4. `{{SLUG}}_stems_30s/` and `{{SLUG}}_stems_15s/` — drums, bass, music, sfx.
5. With a voice: `{{SLUG}}_check-with-voice_30s.wav` and `_15s.wav` — the loudness check, not for the edit.
6. `{{SLUG}}_music.scraft` — the session; any downloaded sound with its source and license in `sounds.md`.
7. `review.md` — the checks below with the bounce readings.

## Work plan

1. Read the material and the cut. Write `brief.md`: the moments and every cut with their times. Without `{{VIDEO}}` or its times, stop here and ask for them.
2. Fit the grid: one bar lasts 240 / tempo seconds; at 120 BPM a bar is 2.0 s and a beat 15 frames at 30 fps. Choose the tempo in the style's range so the reveal and the CTA land on downbeats; write `cue-sheet.md` with every moment in bar|beat and frame.
3. New session, the tempo, a marker per moment, the video imported so the picture runs with the music.
4. Tracks and sounds from the skill's reference (upbeat / corporate): drums, bass, pluck, pad; the structure below on the markers.
5. Sound design on its own tracks: impacts, a whoosh on every fast transition, a riser, a pop on kinetic words, the drop-out.
6. Mix: drums and bass carry, the pad under, no lead melody under a voice. With `vo/`: import the clips at their times as a reference, duck the music under them, bounce the check with the voice, then mute the voice.
7. Bounce the 30 s, then make the 15 s from the same session; stems for each; save the session.
8. Review against **Checks**, write `review.md`.

## Structure — 30 s

At the default 120 BPM and 30 fps; at another tempo, keep the bars and recompute seconds and frames.

| Bar\|beat | Seconds | Frame | What happens |
|---|---|---|---|
| 1\|1 | 0.0 | f0 | Hook: impact (kick and crash) on the first frame, the groove already playing |
| 1–4 | 0.0–8.0 | f0–239 | Intro: drums, bass, pluck; the pad quiet |
| 4\|1 | 6.0 | f180 | Re-hook: a drum fill |
| 5–6 | 8.0–12.0 | f240–359 | A 2-bar riser into the reveal; the last half beat of bar 6 is a drop-out |
| 7\|1 | 12.0 | f360 | Reveal: impact and crash, all parts in |
| 7–13 | 12.0–26.0 | f360–779 | Main section; a whoosh peaking on every fast transition, a pop on kinetic words |
| 14\|1 | 26.0 | f780 | CTA on the downbeat: the peak, fullest |
| 15\|1 | 28.0 | f840 | End card: the final hit and a held tonic chord whose release ends by 30.0 s (f899) |

15 bars × 2.0 s = 30.0 s = 900 frames.

## Structure — 15 s

| Bar\|beat | Seconds | Frame | What happens |
|---|---|---|---|
| 1\|1 | 0.0 | f0 | Hook: the same impact and groove |
| 2 | 2.0–4.0 | f60–119 | A 1-bar riser; the last half beat a drop-out |
| 3\|1 | 4.0 | f120 | Reveal |
| 3–5 | 4.0–10.0 | f120–299 | Main section, whooshes and pops on the cut |
| 6\|1 | 10.0 | f300 | CTA peak |
| 7\|1 | 12.0 | f360 | End card: final hit, held chord released by 15.0 s (f449) |

7.5 bars × 2.0 s = 15.0 s = 450 frames.

## Craft rules

- Energy from the first frame: a hit on the hook, never a slow intro.
- A bright pluck arpeggio, a light groove, clap on 2 and 4, bass on the chord roots; no lead melody under the narration.
- The peak sits on the CTA; the ending stops on the end card (a hit and a held chord), never a fade past the end.
- A whoosh peaks on the cut it belongs to; every effect on its own track so the editor can move it when a cut moves.
- Under a voice, the music sits 12–18 dB below it while it speaks and comes back up between lines.
- Loudness: the finished program reads about −14 LUFS integrated, true peak at most −1 dBTP. With a voice, that is the check bounce with the voice; the music alone is bounced with nothing else changed.
- Synthesised sounds from SoundCraft, the user's own samples, or a CC0 sound with its source and license; never a copied melody.

## Checks

- Each bounce exactly its length; the final hit on the end card's frame; the CTA peak and the reveal on the frames in `cue-sheet.md` (markers against the imported video, in an Edit window screenshot).
- Every whoosh peaks within 2 frames of its cut (listed in `cue-sheet.md`).
- The bounce readings per version: integrated LUFS, true peak, peak; no clipping.
- With a voice: the voice muted in the music bounces, ducking visible in the automation.
- Every bounced or recorded sound file read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (length, sample rate, channels) and with the tool `check` (`platform: "custom"`, `lufs`: this brief's target, `content: true`), which reads the loudness and the true peak and finds silence and dropouts. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: version, length, tempo, file, LUFS, true peak, stems.
