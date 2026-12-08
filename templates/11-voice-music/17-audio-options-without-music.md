---
name: Audio options for audiences that avoid music or instruments
category: Voice-over & music
description: For an audience or an occasion where music, instruments or percussion may be unwelcome: three soundtracks under the same video, made in SoundCraft (no music at all; an unaccompanied voice recording the user supplies; a soft bed without percussion), each bounced with stems, for the user to choose with their audience.
skills: music-for-video, voice-over, promo-video
plan_first: false
---
Make three soundtracks for the same video, `{{VIDEO}}`, for `{{AUDIENCE}}` (and `{{OCCASION}}` when there is one), each with less music than the last option: A has no music at all, B only an unaccompanied voice recording the user supplies, C a soft bed with no percussion. Deliver them side by side so the user can choose with people from the audience. Use the music-for-video skill for the sounds, the mix and the bounces, voice-over when there is a narration, and promo-video for the exports.

## Inputs

- `{{VIDEO}}` — the cut, a FilmCraft or EffectCraft project in the session folder (required).
- `{{AUDIENCE}}` — who it is for, and what the user knows of the audience's view on music, instruments and voices (required; in the user's words).
- `{{OCCASION}}` — a religious, cultural or national occasion the video is for (optional).
- `{{TEMPO}}` and `{{KEY}}` — for option C (optional; default: 72 BPM, D major or D minor, long chords).
- `{{FPS}}` — the video's frame rate (default: read from the video, else 30).
- `{{SLUG}}` — the short name every file starts with (default: from the video's name).
- Material in `{{MATERIAL_FOLDER}}`:
  - `vo/` — the narration clips with their times, when there is a narration.
  - `vocal/` — for option B, an unaccompanied vocal recording (the user's own, or one licensed or used with permission) with `vocal-license.txt` stating who performed it and the right to use it (without it, option B is not made).
  - `occasion.md` — for `{{OCCASION}}`: its dates from an official source, its own terms and what the user's community considers appropriate, from the user or a source they give.
  - `sounds/` — the user's own field recordings (optional).

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for every choice, MISSING for every gap.
2. `cue-sheet.md` — the moments of the video (cuts, the reveal, the end card, any moment of worship, reflection or remembrance on screen) with time and frame, and what each option does there.
3. `{{SLUG}}_audio_A-no-music.wav`, `{{SLUG}}_audio_B-voice-only.wav` (only with `vocal/`), `{{SLUG}}_audio_C-no-percussion.wav` — 24-bit, each the video's exact length, the narration muted.
4. Stems per option in `{{SLUG}}_stems_A/`, `_B/`, `_C/` (ambience, sfx, vocal, music: only what the option has); a check bounce with the narration per option when there is one.
5. `{{SLUG}}_A-no-music.mp4`, `_B-voice-only.mp4`, `_C-no-percussion.mp4` — the same video with each soundtrack and the narration, for side-by-side listening.
6. `{{SLUG}}_audio-options.scraft`; any downloaded sound with its source and license in `sounds.md`.
7. `handoff.md` — what the user does next: play the three to people from the audience, choose, and confirm anything left MISSING in `occasion.md`.
8. `review.md` — the checks below with the bounce readings.

## Work plan

1. Read the material and the video. Write `brief.md`. Without `{{VIDEO}}`, stop here and ask for it. Without `vocal/` and its license, plan A and C only and say so.
2. Write `cue-sheet.md`: every moment, and the moments where nothing may hit (worship, reflection, remembrance on screen).
3. New session, markers on every moment, the video imported; with `vo/`, the narration as a reference.
4. Option A: natural ambience and foley matched to what is on screen (room tone, outdoors, water, steps, pages, fabric) and sound design with no musical character: soft filtered-noise whooshes on transitions, a quiet "air" before the reveal. No pitched instrument, no drum.
5. Option B: the vocal recording in the sampler or on an audio track, with only a gentle reverb for space; the narration between its phrases, or the vocal 15 dB under the narration. No instrument under it.
6. Option C: long pads and low bass tones only, no drums, no hand percussion, no rhythmic pulse, no melody that sounds like a song.
7. Mix each option under the narration; bounce the check with the narration (about −14 LUFS integrated, true peak at most −1 dBTP), then mute it and bounce the option and its stems; export the three videos.
8. Review against **Checks**, write `review.md` and `handoff.md`.

## Craft rules

- Do not decide for the audience what it accepts: views differ within every community, which is why there are three options. Option A turns nobody away.
- Sacred texts, prayers, calls to worship, scripture and recitation are never a bed, never mixed with instruments, never generated or sung by a synthesiser or the narrator; they appear only as a recording from a verified source the user gives, with permission.
- Never use worship as a prop: nothing hits over a moment of worship, reflection or remembrance on screen; silence or the room tone there.
- No generated singing voice; option B exists only with a real recording the user has the right to use, its license recorded.
- An occasion's dates and terms come from `occasion.md` (an official source the user gives), in the community's own words; MISSING otherwise.
- The same narration, timing and picture in all three, so the choice is only about the sound.

## Checks

- Each option exactly the video's length; option A contains no pitched instrument or drum track; option C no drum track or rhythmic part (the session's track list in `review.md`).
- Option B made only with `vocal/` and `vocal-license.txt`, and named with its license in `review.md`.
- No hit within the moments marked in `cue-sheet.md` (markers against the hits in an Edit window screenshot).
- The check bounces' readings per option: integrated LUFS, true peak, peak; no clipping.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: option, file, length, tracks used, LUFS, true peak, video.
