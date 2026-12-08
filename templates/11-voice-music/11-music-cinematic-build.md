---
name: Cinematic build (brand film or spec ad, 60 s and 30 s)
category: Voice-over & music
description: A cinematic score that grows across four acts to one peak on the product or logo reveal, for a brand film, a one-take spec ad or an emotional spot, composed in SoundCraft on the cut's moments, with impacts, risers and whooshes on their own stem, 60 s and 30 s bounces with stems.
skills: music-for-video, spec-ad, voice-over
plan_first: false
---
Compose a cinematic build in SoundCraft for the film of `{{BRAND}}` (`{{VIDEO}}`) at `{{TEMPO}}` BPM in `{{KEY}}`, in a 60 s and a 30 s version: quiet on the first frame, growing across four acts to one peak on the reveal, stopping on the end card. Use the music-for-video skill (its steps and its reference for the cinematic style, the half-time pattern, the sounds and the effects), spec-ad when the picture is a one-take camera move, and voice-over when a narration has to be made room for.

## Inputs

- `{{BRAND}}` — whose film it is (for names and the brief).
- `{{VIDEO}}` — the cut or the EffectCraft project, in the session folder (required).
- `{{LENGTHS}}` — the versions (default: 60 s and 30 s; only lengths the cut has).
- `{{TEMPO}}` — the tempo (optional; default: 100 BPM, in the style's range of 90–100).
- `{{KEY}}` — the key and progression (optional; default: D minor, Dm – B♭ – F – C, a held D at the end).
- `{{TONE}}` — three words (optional; default: from the brand).
- `{{FPS}}` — the cut's frame rate (default: read from the video, else 30).
- `{{SLUG}}` — the short name every file starts with (default: from the brand).
- Material in `{{MATERIAL_FOLDER}}`:
  - `cuts.md`, `storyboard.md` or the station table of a spec ad — the reveal, the end card, every cut, camera arrival and velocity peak with its time.
  - `vo/` — the narration clips with their times (a reference only).
  - `reference/` — a track for tempo, energy and instruments (never copied); `sounds/` — the user's own samples (optional).

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for every choice, MISSING for every gap.
2. `cue-sheet.md` — per version: every act, moment, cut and camera arrival with its time, bar|beat and frame, and the sound placed on it.
3. `{{SLUG}}_music_60s_<tempo>bpm.wav` and `{{SLUG}}_music_30s_<tempo>bpm.wav` — 24-bit WAV, the music alone.
4. `{{SLUG}}_stems_60s/` and `{{SLUG}}_stems_30s/` — drums, bass, music, sfx.
5. With a voice: `{{SLUG}}_check-with-voice_60s.wav` and `_30s.wav`.
6. `{{SLUG}}_music.scraft`; any downloaded sound with its source and license in `sounds.md`.
7. `review.md` — the checks below with the bounce readings.

## Work plan

1. Read the material and the cut. Write `brief.md` with the reveal, the end card, every cut and, for a spec ad, every station arrival and velocity peak. Without `{{VIDEO}}` or its times, stop here and ask for them.
2. Fit the grid: a bar lasts 240 / tempo seconds; at 100 BPM a bar is 2.4 s and a beat 18 frames at 30 fps (15 at 25 fps). Choose the tempo in the style's range so the reveal lands on a downbeat and, with a narration, in a pause between two lines. Write `cue-sheet.md`.
3. New session, the tempo, a marker per moment, the video imported.
4. Tracks and sounds from the skill's reference (cinematic build): pad, bass, pluck motif, toms, ride, soft kick; the structure below on the markers.
5. Sound design on its own tracks: the opening low hit, the reverse swell and riser into the peak, the peak impact, a whoosh peaking on every velocity peak of the camera, the final hit.
6. Mix; with `vo/`, the clips as a reference, the music ducked 15–18 dB under them, the check bounce, then the voice muted.
7. Bounce the 60 s, make the 30 s from the same session; stems for each; save the session.
8. Review against **Checks**, write `review.md`.

## Structure — 60 s

At the default 100 BPM and 30 fps; at another tempo, keep the bars and recompute.

| Bars | Seconds | Frames | What happens |
|---|---|---|---|
| 1\|1 | 0.0 | f0 | Hook: a deep, quiet low hit on the key's root, through a plate reverb, on the first frame |
| 1–6 | 0.0–14.4 | f0–431 | Act 1: pad and bass only, room for the voice; no drums |
| 7–12 | 14.4–28.8 | f432–863 | Act 2: the ride and a soft kick come in; a 4-note pluck motif |
| 13–18 | 28.8–43.2 | f864–1295 | Act 3: toms, the pad opens (cutoff up); in bar 18 a reverse swell and a 1-bar riser, stopped dead on the next downbeat |
| 19\|1 | 43.2 | f1296 | Peak: impact and crash, everything at its fullest, on the reveal |
| 19–23 | 43.2–55.2 | f1296–1655 | Act 4: it settles; pad and motif remain |
| 24\|1 | 55.2 | f1656 | End card: the final hit and a held tonic with a long release; silence at 60.0 s (f1799 is the last frame) |

25 bars × 2.4 s = 60.0 s = 1,800 frames.

## Structure — 30 s

| Bars | Seconds | Frames | What happens |
|---|---|---|---|
| 1\|1 | 0.0 | f0 | The same low hit |
| 1–2 | 0.0–4.8 | f0–143 | Act 1, shortened |
| 3–4 | 4.8–9.6 | f144–287 | Act 2, shortened |
| 5–9 | 9.6–21.6 | f288–647 | Act 3; the reverse swell and riser in bar 9 |
| 10\|1 | 21.6 | f648 | Peak on the reveal |
| 10–11 | 21.6–26.4 | f648–791 | Act 4 |
| 12\|1 | 26.4 | f792 | End card: final hit, held tonic, silence at 30.0 s (f899) |

12.5 bars × 2.4 s = 30.0 s = 900 frames.

## Craft rules

- One peak only, on the reveal; everything before builds to it, everything after settles.
- Half-time rhythm, toms and big hits on downbeats; no drums in act 1.
- Silence before the peak (the riser stopped dead, or a half-beat drop-out) makes the peak land.
- For a one-take spec ad: picture and sound share the grid; every station arrival on a beat, a whoosh peaking at the camera's top speed between stations.
- With a narration, the peak sits in a pause between two lines, never under a sentence; the music 15–18 dB under the voice while it speaks.
- Loudness: the finished program about −14 LUFS integrated, true peak at most −1 dBTP; with a voice, measured on the check bounce, the music alone bounced with nothing else changed.
- The ending stops on the end card: a held chord with release, never a fade past the end.

## Checks

- Each bounce exactly its length; the peak on the reveal's frame and the final hit on the end card's frame (markers against the video in an Edit window screenshot).
- For a spec ad: every whoosh peak within 2 frames of the camera's measured velocity peak (frames in `cue-sheet.md`).
- With a narration: no peak or hit under a spoken line (the clips' times against the cue sheet).
- The bounce readings per version: integrated LUFS, true peak, peak; no clipping.
- Every bounced or recorded sound file read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (length, sample rate, channels) and with the tool `check` (`platform: "custom"`, `lufs`: this brief's target, `content: true`), which reads the loudness and the true peak and finds silence and dropouts. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: version, length, tempo, key, file, LUFS, true peak, stems.
