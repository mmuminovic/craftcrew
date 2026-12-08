---
name: Lo-fi bed under a talking video (15–60 s)
category: Voice-over & music
description: A quiet lo-fi bed for a talking-head, UGC, tutorial or behind-the-scenes video where the voice is the star: composed in SoundCraft as a short loop that runs the video's length about 18 dB under the voice, no hits over words, one drop-out at the re-hook and an ending on the last frame, with stems.
skills: music-for-video, ugc-video
plan_first: false
---
Compose a quiet lo-fi bed in SoundCraft for the talking video `{{VIDEO}}` at `{{TEMPO}}` BPM in `{{KEY}}`, the length of the video, under the voice that is already in it, and deliver the bed, its stems and the session. The voice in the video is never changed. Use the music-for-video skill (its steps and its reference for the lo-fi style, the swung pattern and the sounds) and ugc-video for the edit.

## Inputs

- `{{VIDEO}}` — the talking video or its FilmCraft project, in the session folder (required).
- `{{TEMPO}}` — the tempo (optional; default: 75 BPM, in the style's range of 75–90).
- `{{KEY}}` — the chords (optional; default: A minor sevenths, Am7 – Dm7 – G7 – Cmaj7, one a bar).
- `{{REHOOK}}` — the second where the video re-hooks the viewer (optional; default: from the cut, else none).
- `{{FPS}}` — the video's frame rate (default: read from the video, else 30).
- `{{SLUG}}` — the short name every file starts with (default: from the video's name).
- Material in `{{MATERIAL_FOLDER}}`: `voice.wav` (the video's voice as a WAV, optional: else export it from the cut), `cuts.md` (the hooks, claims and the end card with their times, optional), `reference/` (a track for the feel, never copied).

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for every choice, MISSING for every gap.
2. `cue-sheet.md` — the video's length, the loop, the re-hook drop-out, the hooks and claims where the bed dips, the end card; each with time, bar|beat and frame.
3. `{{SLUG}}_music_<length>s_<tempo>bpm.wav` — 24-bit WAV, the bed alone, exactly the video's length.
4. `{{SLUG}}_stems_<length>s/` — drums, bass, music, sfx.
5. `{{SLUG}}_check-with-voice_<length>s.wav` — the loudness check with the voice.
6. `{{SLUG}}_music.scraft`; with `{{VIDEO}}` as a FilmCraft project, the bed placed on its music track and a half-size export with a screenshot of the timeline.
7. `review.md` — the checks below with the bounce readings.

## Work plan

1. Read the material and the video. Write `brief.md`: the length, where the voice speaks, the hooks and claims, the re-hook, the end card. Without `{{VIDEO}}`, stop here and ask for it.
2. Get the voice as a WAV: `voice.wav`, else export the cut's audio from FilmCraft (find the command with `app_commands`).
3. New session, the tempo, markers, the video and the voice imported (the voice as a reference only).
4. A 4-bar loop from the skill's reference (lo-fi): keys through the lo-fi and saturator inserts, a lazy snare, quiet swung hats, bass on the roots; no lead. At 75 BPM a bar is 3.2 s, the loop 12.8 s and a beat 24 frames at 30 fps.
5. Repeat the loop to the end of the video; a drop-out on `{{REHOOK}}`; one soft impact on the end card; the ending on the last frame.
6. Mix under the voice: the bed about 18 dB below it the whole time, lower still around every hook and claim; bounce the check with the voice, then mute the voice and bounce the bed.
7. Stems, save the session; with a FilmCraft project, place the bed on its music track, export the half-size check and look at it and the timeline.
8. Review against **Checks**, write `review.md`.

## Craft rules

- The voice is the star: the bed never competes with it.
- EQ: room at 1–4 kHz for the voice; a high-pass at 120 Hz on the keys and the pad.
- Swing on the even sixteenths (+40 ticks), hats at velocity 50–70; no lead, no hits over words.
- A loop is fine; the drop-out and the ending keep it from feeling pasted.
- Loudness: the check bounce with the voice reads about −14 LUFS integrated, true peak at most −1 dBTP; the bed alone is bounced with nothing else changed, so it comes out quieter on its own.
- Synthesised sounds, the user's own samples, or a CC0 sound with its source and license.

## Checks

- The bed exactly the video's length; the last sound ends on the last frame.
- The bed's integrated loudness is 16–20 LU below the voice's (both read from bounces of the same range).
- No hit within a spoken word (the voice reference's waveform against the hits, in an Edit window screenshot).
- The check bounce's readings: integrated LUFS, true peak, peak; no clipping. The voice muted in the bed's bounce.
- Every bounced or recorded sound file read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (length, sample rate, channels) and with the tool `check` (`platform: "custom"`, `lufs`: this brief's target, `content: true`), which reads the loudness and the true peak and finds silence and dropouts. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: length, tempo, file, bed LUFS, voice LUFS, check LUFS, true peak, stems.
