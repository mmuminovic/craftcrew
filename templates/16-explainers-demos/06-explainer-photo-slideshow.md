---
name: Photo slideshow on music (about 1 minute)
category: Explainers & demos
description: A folder of the user's photos as a finished film: the pictures chosen and put in an order that tells something, a slow move of its own on every photo, every change on the music's beat, portrait and landscape pictures mixed without stretching, a title and a closing line, cut in FilmCraft. Comes with a numbered contact sheet of the order.
skills: photo-slideshow, music-for-video, typography, photo-edit
plan_first: false
---
Make a slideshow of the photos in `{{MATERIAL_FOLDER}}` for `{{OCCASION}}`, about `{{TARGET_LENGTH}}` long, in FilmCraft, on the music given or on a track made for it. Use the photo-slideshow skill for the choosing, the order, the moves and the build, music-for-video for the track and its tempo, typography for the titles and photo-edit for a picture that needs a fix.

## Inputs

- `{{OCCASION}}` — what the slideshow is for and who watches it (required).
- `{{TITLE_TEXT}}` — the words of the opening title, exactly as they are to be written (optional; without them there is no title).
- `{{CLOSING_TEXT}}` — the closing line (optional).
- `{{MUST_INCLUDE}}` — the pictures that have to be in, by file name (optional).
- `{{TARGET_LENGTH}}` — the length wanted (default: about 1 minute, or the whole track when it is shorter than 2 minutes).
- `{{TONE}}` — three words for the mood (optional; default: from the photos).
- `{{PLATFORM}}` — where it is shown (default: 16:9 at 1920 × 1080).
- `{{HEADLINE_FONT}}`, `{{PRIMARY_COLOR}}` — for the titles (default: a quiet serif or sans-serif in white).
- `{{SLUG}}` — the short name every file starts with (default: from the occasion).
- Material in `{{MATERIAL_FOLDER}}`:
  - `photos/` — the user's own pictures (required).
  - `music/` — a track the user has the rights to, with a note on where it came from (optional; default: a track made in SoundCraft).

## Deliverables

1. `slideshow.md` — how many pictures were used and left out and why, the order's idea, the tempo and the frames per beat, and the table: file, shape, seconds, move, why here.
2. `{{SLUG}}_contact-sheet.png` — the chosen pictures in order, numbered.
3. `{{SLUG}}_slideshow_<length>s_1920x1080.mp4`, a half-size preview, a poster frame, the saved FilmCraft project.
4. `review.md` — the checks below with their results.

## Work plan

1. Read every photo's size and orientation. Leave out near-duplicates (keep the sharpest), blurred pictures and those smaller than the frame; never leave out a picture named in `{{MUST_INCLUDE}}` without saying so.
2. The music: measure the given track's tempo and length, or make one for `{{TONE}}` at the wanted length. Compute the frames per beat and how many pictures the track carries.
3. Order the pictures and write `slideshow.md` with the table; make the contact sheet.
4. Build in FilmCraft: the music first, each photo placed at its computed time, the treatment for mixed shapes, a move per photo, the one kind of change.
5. Add the title and the closing line when their text is given.
6. Export a half-size preview and frames from the start and the end of several photos; fix.
7. Export the final, review against **Checks**, write `review.md`.

## Craft rules

- The order is planned: it opens on a picture that says where and who, groups by place, time or people, keeps the strongest picture for the music's peak and ends on a quiet one.
- Every photo moves slowly toward its subject, and no two neighbours move the same way.
- The picture is always larger than the frame while it moves; an edge never shows.
- Every change is on a beat, computed from the tempo; one kind of change in the whole film.
- Nothing is stretched and no face is cropped; portrait and landscape pictures get one and the same treatment.
- The music ends on a phrase and the last photo rests through its last bar.
- Only the user's photos; no picture is generated or taken from elsewhere, and none is retouched beyond exposure and color unless asked.

## Checks

- The table's seconds add up to the film's measured length; every change's frame is a whole multiple of the frames per beat.
- Frames from the first and last frame of at least a third of the photos: no edge, no cut face, nothing stretched (width to height as in the file).
- The moves in the table read in order: no two neighbours the same.
- Every photo on the timeline is at least as large in pixels as the area it fills.
- The title and the closing line read against the given text, letter for letter, and are on screen for their reading time.
- The final measured: size, frame rate, about −14 LUFS, true peak at most −1 dBTP; the music's source is written in `slideshow.md`.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
