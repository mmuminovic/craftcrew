---
name: Final mix (ducking, loudness, stems, every length)
category: Voice-over & music
description: Joins a finished music session and a recorded narration into the final soundtrack for every length of a video: the music ducked under the voice in SoundCraft, each version bounced to its exact length at about −14 LUFS with stems, then assembled under the picture with captions in FilmCraft.
skills: music-for-video, voice-over, promo-video
plan_first: false
---
Make the final mix of `{{PRODUCT}}`'s video in every length of `{{LENGTHS}}`: the music session ducked under the narration in SoundCraft, each version bounced to its exact length with stems, then assembled under the picture with the narration and captions in FilmCraft. Use the music-for-video skill for the mix and bounces, voice-over for the narration and captions, and promo-video for the edit.

## Inputs

- `{{PRODUCT}}` — what the video is for (for names and the brief).
- `{{LENGTHS}}` — the versions (default: the lengths the music session has, such as 15, 30 and 60 s).
- `{{VIDEO}}` — the FilmCraft project of the cut, one sequence per length (required).
- `{{SLUG}}` — the short name every file starts with (default: from the session's files).
- Material in `{{MATERIAL_FOLDER}}`:
  - `music/` — the approved SoundCraft session (`.scraft`) with a section or version per length (required).
  - `vo/` — the narration clips (`.wav` with `.srt`) and `vo-script.md` with each line's time per length (required when the video has a narration).
  - `brand.json` — the captions font.

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for every choice, MISSING for every gap.
2. Per length: `{{SLUG}}_music_<length>s.wav` (24-bit, the music alone, ducked), `{{SLUG}}_check-with-voice_<length>s.wav`, and `{{SLUG}}_stems_<length>s/` (drums, bass, music, sfx).
3. `{{SLUG}}_final-mix.scraft` — the session saved under a new name.
4. Per length: `{{SLUG}}_<length>s.mp4` from FilmCraft, music on its own track, narration on the voice track, captions burned in; a half-size check export and a screenshot of each timeline.
5. `review.md` — the checks below with the bounce readings per length.

## Work plan

1. Read the material. Write `brief.md`: each length, its music section, its narration lines with times. Without the music session or the cut, stop here and ask for them.
2. Open the session and save it at once as `{{SLUG}}_final-mix.scraft` (never over the approved one).
3. Import the narration clips at their times as a reference track.
4. Duck: automate the music 12–18 dB down while the voice speaks, with transitions of about 150 ms, back up between lines and on the end card. Leave room at 1–4 kHz. Dip the music for about half a second around every big hit so the hit sits.
5. Bounce the check with the voice per length, read its loudness, adjust the master, bounce again under a new name until it reads about −14 LUFS integrated with true peak at most −1 dBTP.
6. Mute the voice; bounce the music alone and the stems per length, with nothing else changed.
7. In FilmCraft: per length, the music on a music track, the narration clips on the voice track at their times, the captions from the clips' `.srt` in the captions font from `brand.json`; export the half-size check, look at it and the timeline, fix, export the final.
8. Review against **Checks**, write `review.md`.

## Craft rules

- The voice is clearly above the music everywhere; the music comes back between lines so the cut never sounds empty.
- One loudness target for the program: about −14 LUFS integrated, true peak at most −1 dBTP, read from the check bounce with the voice. Platforms normalise loudness; louder gains nothing.
- The music bounce is the music alone: the narration stays its own clip in FilmCraft, so it can still move or be re-recorded.
- Each version exactly its length and ending on its end card; never a fade that runs past the picture.
- A new mix is a new file (`-v2`), never written over an older one.

## Checks

- Each bounce exactly its length (the bounce report), ending on the end card.
- The check bounces' readings per length: integrated LUFS, true peak, peak; no clipping.
- The voice muted in every music bounce and stem.
- In every FilmCraft timeline screenshot: no narration clip runs into the next one or into the end card; the music and voice on their own tracks.
- A frame at 360 px wide from each export with a caption is legible; the captions match the spoken words.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: length, music file, check LUFS, true peak, stems, final video.
