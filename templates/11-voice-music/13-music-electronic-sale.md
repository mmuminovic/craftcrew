---
name: Driving electronic bed for a sale or promotion (15 s and 6 s)
category: Voice-over & music
description: A driving electronic bed for a fast promotion video (a sale, a countdown, prices popping in), composed in SoundCraft on the cut: an impact on the first frame, a drop-out right before the main offer, the offer on a downbeat, a hard stop on the end card, every hit on its own stem; 15 s and 6 s bounces.
skills: music-for-video, promo-video, ad-variants
plan_first: false
---
Compose a driving electronic bed in SoundCraft for the promotion video `{{VIDEO}}` (`{{OFFER}}` for `{{PRODUCT}}`) at `{{TEMPO}}` BPM in `{{KEY}}`, in a 15 s and a 6 s version, and deliver the mixes, the stems and the session. Use the music-for-video skill (its steps and its reference for the energetic / electronic style, the sounds and the effects), promo-video for the edit and ad-variants when the same bed runs under several variants.

## Inputs

- `{{VIDEO}}` — the cut, a FilmCraft or EffectCraft project or a rendered video in the session folder (required).
- `{{PRODUCT}}` and `{{OFFER}}` — what the video sells (for names and the brief only; the music states nothing).
- `{{LENGTHS}}` — the versions (default: 15 s and 6 s; only lengths the cut has).
- `{{TEMPO}}` — the tempo (optional; default: 128 BPM, in the style's range of 124–128).
- `{{KEY}}` — the key and progression (optional; default: F minor, Fm – D♭ – A♭ – E♭).
- `{{FPS}}` — the cut's frame rate (default: read from the video, else 30).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`: `cuts.md` or `storyboard.md` (the main offer, the end card, every cut, every price and any countdown with its time, when the project does not show them), `vo/` (narration clips, a reference only), `reference/` (a track for the feel, never copied).

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for every choice, MISSING for every gap.
2. `cue-sheet.md` — per version: every moment, cut and price with its time, bar|beat and frame, and the sound on it.
3. `{{SLUG}}_music_15s_<tempo>bpm.wav` and `{{SLUG}}_music_6s_<tempo>bpm.wav` — 24-bit WAV, the music alone.
4. `{{SLUG}}_stems_15s/` and `{{SLUG}}_stems_6s/` — drums, bass, music, sfx; every hit on the sfx stem.
5. With a voice: `{{SLUG}}_check-with-voice_15s.wav` and `_6s.wav`.
6. `{{SLUG}}_music.scraft`; any downloaded sound with its source and license in `sounds.md`.
7. `review.md` — the checks below with the bounce readings.

## Work plan

1. Read the material and the cut. Write `brief.md`. Without `{{VIDEO}}` or its times, stop here and ask for them.
2. Fit the grid: a bar lasts 240 / tempo seconds; at 128 BPM a bar is 1.875 s and 15 s is exactly 8 bars. Choose the tempo in the style's range so the main offer lands on a downbeat; write `cue-sheet.md`, rounding each time to the nearest frame.
3. New session, the tempo, a marker per moment, the video imported.
4. Tracks and sounds from the skill's reference: a driving eighth-note bass, open hat on the off-beats, clap on 2 and 4, a stab or pluck on the chords; the structure below.
5. Sound design on its own tracks: the impacts, a whoosh on every cut, a pop on every price, the drop-out, a tick-tock hat pattern when the video counts down.
6. Mix; with `vo/`, the clips as a reference, the music ducked under them, the check bounce, then the voice muted.
7. Bounce the 15 s, make the 6 s from the same session; stems for each; save the session.
8. Review against **Checks**, write `review.md`.

## Structure — 15 s

At the default 128 BPM (a beat is 0.46875 s) and 30 fps; at another tempo, keep the bars and recompute.

| Bar\|beat | Seconds | Frame | What happens |
|---|---|---|---|
| 1\|1 | 0.0 | f0 | Impact on the first frame, the bass already playing |
| 1–4 | 0.0–7.5 | f0–224 | Groove; a whoosh on every cut, a pop on every price |
| 4\|4, second half | 7.27–7.5 | f218–224 | Drop-out: half a beat of silence |
| 5\|1 | 7.5 | f225 | Main offer: impact and crash, all parts, on the downbeat |
| 5–7 | 7.5–13.125 | f225–393 | The fullest section; the tick-tock hats over a countdown |
| 8\|1 | 13.125 | f394 | End card: the final hit; everything stops by 15.0 s (f449 is the last frame) |

8 bars × 1.875 s = 15.0 s = 450 frames.

## Structure — 6 s

| Bar\|beat | Seconds | Frame | What happens |
|---|---|---|---|
| 1\|1 | 0.0 | f0 | Impact, the bass already playing |
| 1\|4, second half | 1.64–1.875 | f49–55 | Drop-out |
| 2\|1 | 1.875 | f56 | The offer: impact and crash |
| 2–3 | 1.875–4.69 | f56–140 | The fullest section |
| 3\|3 | 4.69 | f141 | End card: the final hit; everything stops by 6.0 s (f179) |

6.0 s = 3.2 bars = 180 frames.

## Craft rules

- Short and punchy: the video is fast, the music pushes it; energy from the first frame.
- The drop-out is the re-hook: silence right before the main offer, never after it.
- At 128 BPM a beat is not a whole number of frames at 30 fps (about 14.06): place every hit on the nearest frame. When frame-exact hits matter more than the style's tempo, 120 BPM at 30 fps (15 frames a beat) or 125 BPM at 25 fps (12 frames) keep every beat on a frame.
- Every hit on its own track and on the sfx stem, so it can move when the cuts change between variants; the music itself stays identical under every variant of an A/B test.
- The message is in the picture: fast ads are often watched muted.
- Loudness: the finished program about −14 LUFS integrated, true peak at most −1 dBTP; with a voice, measured on the check bounce.

## Checks

- Each bounce exactly its length; the main offer's impact on its downbeat and on the offer's frame; the final hit on the end card's frame (markers against the video in an Edit window screenshot).
- Every whoosh and pop within 2 frames of its cut or price (listed in `cue-sheet.md`).
- The bounce readings per version: integrated LUFS, true peak, peak; no clipping.
- Every bounced or recorded sound file read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (length, sample rate, channels) and with the tool `check` (`platform: "custom"`, `lufs`: this brief's target, `content: true`), which reads the loudness and the true peak and finds silence and dropouts. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: version, length, tempo, file, LUFS, true peak, stems.
