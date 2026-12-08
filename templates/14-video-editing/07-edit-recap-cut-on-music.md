---
name: Recap from raw footage, cut on music
category: Video editing
description: A folder of raw clips from a shoot, a trip, a conference or a launch: selects the best moments, cuts them in FilmCraft on the beat of a music track with an opening, a build and an ending, grades them to one look and delivers a short recap in one or several formats.
skills: video-editing, music-for-video, social-formats, typography
plan_first: false
---
Cut a recap of `{{SUBJECT}}` of about `{{TARGET_LENGTH}}` from the raw clips in `{{MATERIAL_FOLDER}}` for `{{PLATFORM}}`, in FilmCraft: the best moments only, on the beat of the music, with an opening that holds, a build and a clear ending, one look across all clips. Use the video-editing skill for the cut, the rhythm and the grade, music-for-video when no track is given, social-formats for sizes and typography for the titles.

## Inputs

- `{{SUBJECT}}` — what the footage shows and what the recap is for (required).
- `{{TARGET_LENGTH}}` — the length (default: 45 s).
- `{{PLATFORM}}` — where it is posted (default: 9:16 at 1080 × 1920; a 16:9 version when the footage is horizontal).
- `{{TONE}}` — three words for the feel (optional; default: from the footage).
- `{{KEY_MESSAGE}}` — one line shown at the end (optional).
- `{{HEADLINE_FONT}}`, `{{PRIMARY_COLOR}}` — for the titles (default: from `brand/`).
- `{{SLUG}}` — the short name every file starts with (default: from `{{SUBJECT}}`).
- Material in `{{MATERIAL_FOLDER}}`: `footage/` (the raw clips, required), `music/` (a track the user has the rights to, with its license in `music/license.txt`), `brand/` (fonts, colors, logo).

## Deliverables

1. `edit-plan.md` — every clip as measured (size, rate, length), the music's tempo and its bars, the delivery's row, ASSUMPTION and MISSING lines.
2. `selects.md` — the moments chosen: clip, from, to, what happens, a score; and the order with the bar each lands on.
3. `{{SLUG}}_recap_<width>x<height>.mp4` per format, a cover frame as PNG.
4. A half-size preview, the saved FilmCraft project, `SOURCES.md` with the music's license.
5. `review.md` — the checks below with the readings.

## Work plan

1. Measure every clip with the media tools and look at a contact sheet of each; write `edit-plan.md`. Without footage, stop and say so. Without a track, make one with the music-for-video skill at the recap's exact length.
2. Find the music's tempo and put a marker on every bar; compute frames per beat from the tempo and the sequence's rate.
3. Write `selects.md`: from each clip only the moment where something happens (a movement, a face, a reveal), 3–10 times more than you need, scored; then the order: the strongest picture first, a build, the peak at about two thirds, a calm last shot.
4. Lay the selects on the markers: cuts on the beat in the fast stretches, every second or fourth beat in the calm ones, each cut 1–2 frames before the beat.
5. Slow motion only from clips shot at a high frame rate; a speed ramp at most twice, landing on a beat.
6. Grade: correct each clip, match the clips to the best one, then one mild look over all.
7. Sound: the music at full level, the clips' own sound low under it only where it adds something (a cheer, a wave, a laugh); the music ends on the last frame.
8. The title at the start (at most 2 s) and `{{KEY_MESSAGE}}` with the logo at the end, inside the safe area.
9. Export the half-size preview, check the cuts against the beat, fix; export the finals per format, each reframed for its shape; measure them; review against **Checks**; write `review.md`.

## Craft rules

- A shot stays as long as something happens in it and no longer; average shot 0.5–2.5 s, the first three shots the shortest.
- Vary: a wide shot, a detail, a face; never three shots of the same size in a row.
- People shown clearly are people who agreed to be filmed; children and bystanders in close-up only with consent noted in the material.
- Music only with a license the user holds or made in the session; never a commercial track taken from elsewhere.
- Mixed frame rates are conformed to the sequence's rate once, at import; no clip stutters.

## Checks

- The cuts counted against the markers: at least nine in ten land within 2 frames before a beat.
- The length equals `{{TARGET_LENGTH}}` to the frame and the music ends with the picture.
- A frame from every shot: sharp, exposed, the subject inside the safe area; no shot repeated.
- The clips look like one film: frames of neighbours side by side, the same white and the same skin.
- Size, rate, codecs, loudness (within 1 LU of −14 LUFS) and true peak (at most −1 dBTP) of each final, measured.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: shot, source clip, from–to, bar; and the readings per format.
