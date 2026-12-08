---
name: Sound of a video cleaned and leveled
category: Video editing
description: A video whose picture is fine but whose sound is not: reduces noise and hum, levels the speakers, ducks the music under the voice and brings the program to the platform's loudness, with the picture untouched and the readings before and after.
skills: video-editing, music-for-video
plan_first: false
---
Clean and level the sound of `{{SOURCE_VIDEO}}` for `{{PLATFORM}}`: the voice clear and even, the noise down without the voice turning thin, the music under the voice, the whole program at the platform's loudness; the picture and the cut stay exactly as they are. Use the video-editing skill for the method and the checks, and music-for-video when the repair needs SoundCraft.

## Inputs

- `{{SOURCE_VIDEO}}` — the video (required). Measured from the file.
- `{{PLATFORM}}` — where it is published; it sets the loudness target (default: −14 LUFS for social and YouTube, −16 for a podcast).
- `{{PROBLEMS}}` — what the user hears as wrong (optional; default: found by listening and measuring).
- `{{SEPARATE_AUDIO}}` — the microphone's own recording or the music as its own file (optional; better than the camera's sound when given).
- `{{SLUG}}` — the short name every file starts with (default: from the source's file name).
- Material in `{{MATERIAL_FOLDER}}`: `audio/` (separate recordings, the music), `project/` (the edit's project, when the user has it).

## Deliverables

1. `edit-plan.md` — the source as measured (loudness, true peak, silent stretches, channels), what is wrong where (with times), what you will do; ASSUMPTION and MISSING lines.
2. `{{SLUG}}_sound-fixed.mp4` — the same picture with the new sound, and `{{SLUG}}_mix.wav` (48 kHz, 24-bit).
3. The saved project (FilmCraft, and SoundCraft when it was used).
4. `review.md` — the readings before and after, and what could not be repaired.

## Work plan

1. Measure the source with the media tools and listen to it at five places; write `edit-plan.md` with the times of every problem.
2. Import into FilmCraft; when `{{SEPARATE_AUDIO}}` is given, synchronize it to the picture by its sound and mute the camera's.
3. Mark each clip as dialogue, music, effects or ambience.
4. Dialogue: hum first, then noise, each only as far as the voice stays natural; then match the level between speakers and between clips.
5. Music under speech: ducking keyframes, 12–18 dB under the voice, back up between sentences.
6. A fault the app's repair cannot reach (clipping, a ringing room, two microphones out of step) goes to SoundCraft and comes back as one WAV under the picture.
7. Export with the loudness target; when the picture was not touched at all, keep the source's picture and replace only the sound with a media tool, so nothing is encoded twice.
8. Measure the result, compare with the first readings, listen to the five places again, review against **Checks**, write `review.md`.

## Craft rules

- Less is more: noise reduced by half with a natural voice beats silence with a voice under water.
- One level for one speaker for the whole video; a whisper and a laugh still differ, but the viewer never reaches for the volume.
- The voice in the middle and in both ears; a voice in one ear is a fault to fix first.
- Room sound stays under every cut; dead silence between sentences is heard as a mistake.
- The picture is not touched: the same frames, the same length.

## Checks

- Loudness within 1 LU of the target, true peak at most −1 dBTP, measured on the delivered file.
- The picture's length, size and rate equal the source's, measured; picture and sound in step at the start, the middle and the end (a clap, a hard consonant).
- No silent stretch that the source did not have; no click at any edit.
- The voice at least 12 dB above the music wherever both sound.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: reading, before, after, target; and the list of what could not be repaired, with times.
