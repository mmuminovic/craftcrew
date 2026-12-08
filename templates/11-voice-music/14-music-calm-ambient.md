---
name: Calm ambient bed (premium, wellness, children, 15–60 s)
category: Voice-over & music
description: A calm ambient bed for beauty, wellness, luxury, a calm tutorial or an ad for parents of young children, composed in SoundCraft on the cut: long pads already sounding on the first frame, a soft swell into the product shot, shimmers instead of whooshes, a held chord that ends with the video; bounces per length with stems.
skills: music-for-video, voice-over
plan_first: false
---
Compose a calm ambient bed in SoundCraft for the video of `{{PRODUCT}}` (`{{VIDEO}}`) at `{{TEMPO}}` BPM in `{{KEY}}`, in every length the cut has, and deliver the mixes, the stems and the session. Use the music-for-video skill (its steps and its reference for the calm / ambient style, the pad sound and the effects) and voice-over when a narration has to be made room for.

## Inputs

- `{{PRODUCT}}` — what the video shows (for names and the brief).
- `{{VIDEO}}` — the cut, a FilmCraft or EffectCraft project or a rendered video in the session folder (required).
- `{{LENGTHS}}` — the versions (default: the lengths the cut has, from 15 to 60 s).
- `{{AUDIENCE}}` — who listens; when young children listen too, the bed is brighter and has no sudden sounds (optional; default: adults).
- `{{TEMPO}}` — the tempo (optional; default: 72 BPM, in the style's range of 70–90).
- `{{KEY}}` — the key and progression (optional; default: D major, D – Bm – G – A, one chord a bar).
- `{{FPS}}` — the cut's frame rate (default: read from the video, else 30).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`: `cuts.md` or `storyboard.md` (the product shot, the transitions and the end card with their times, when the project does not show them), `vo/` (narration clips, a reference only), `reference/` (a track for the feel, never copied).

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for every choice, MISSING for every gap.
2. `cue-sheet.md` — per version: the product shot, every transition, the voice's pauses where the motif may play, the end card; each with time, bar|beat and frame.
3. `{{SLUG}}_music_<length>s_<tempo>bpm.wav` per version — 24-bit WAV, the music alone.
4. `{{SLUG}}_stems_<length>s/` per version — drums, bass, music, sfx.
5. With a voice: `{{SLUG}}_check-with-voice_<length>s.wav` per version.
6. `{{SLUG}}_music.scraft`.
7. `review.md` — the checks below with the bounce readings.

## Work plan

1. Read the material and the cut. Write `brief.md`. Without `{{VIDEO}}` or its times, stop here and ask for them.
2. Fit the grid: a bar lasts 240 / tempo seconds; at 72 BPM a bar is 3.33 s and a beat 25 frames at 30 fps, so 30 s is 9 bars and 60 s is 18. Choose the tempo in the style's range so the product shot lands on a downbeat; write `cue-sheet.md`.
3. New session, the tempo, markers, the video imported.
4. Tracks from the skill's reference (calm / ambient): long pads (slow attack, long release) through a plate reverb, a bass on the roots, a soft kick on beat 1 only, no snare, one quiet pluck motif.
5. The structure below; a shimmer (a short, high pad) on each transition.
6. Mix; with `vo/`, the clips as a reference, the music ducked 15 dB under them, the motif only in the pauses, the check bounce, then the voice muted.
7. Bounce every version from the same session; stems for each; save the session.
8. Review against **Checks**, write `review.md`.

## Structure

| Moment | What happens |
|---|---|
| f0 | A soft swell already sounding on the first frame, never a fade-in from silence |
| The body | Pad and bass; the pluck motif only in the voice's pauses |
| The product shot | A 1-bar reverse swell that ends on the shot's downbeat |
| End card | A held chord with its release; silence exactly on the video's last frame |

## Craft rules

- Calm, not empty: one small repeating motif gives the bed its identity.
- Shimmers instead of whooshes; no impact except at most one quiet one on the end card.
- When children listen: higher octaves, a brighter pad, nothing low and dark, no sudden hits, not even on the end card.
- Under a voice, the music 15 dB below it while it speaks; the motif never under a word.
- Loudness: the finished program about −14 LUFS integrated, true peak at most −1 dBTP; with a voice, measured on the check bounce. Reach it with levels and gentle limiting; a pad pushed hard into the maximizer stops sounding calm.
- Synthesised sounds, the user's own samples, or a CC0 sound with its source and license.

## Checks

- Each bounce exactly its length; sound on the first frame; silence on the last; the reverse swell ending on the product shot's frame (markers against the video in an Edit window screenshot).
- With a voice: no motif note under a spoken line (the clips' times against the cue sheet).
- The bounce readings per version: integrated LUFS, true peak, peak; no clipping.
- Every bounced or recorded sound file read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (length, sample rate, channels) and with the tool `check` (`platform: "custom"`, `lufs`: this brief's target, `content: true`), which reads the loudness and the true peak and finds silence and dropouts. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: version, length, tempo, key, file, LUFS, true peak, stems.
