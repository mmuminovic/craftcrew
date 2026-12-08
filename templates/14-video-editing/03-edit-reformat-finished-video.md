---
name: Finished video into other formats
category: Video editing
description: A finished, approved video in one shape (such as 16:9) delivered in the others (9:16, 1:1, 4:5): reframed shot by shot in FilmCraft where the subject would be cut off, or by a media tool where no choice is needed, the length and the sound unchanged.
skills: video-editing, social-formats, typography
plan_first: false
---
Deliver the finished video `{{SOURCE_VIDEO}}` in the formats `{{FORMATS}}`: every shot framed for its new shape so the subject, the faces and the text stay whole, the cut, the length and the sound exactly as approved. Use the video-editing skill for the method and the checks, social-formats for each format's safe area, and typography when text has to be laid out again.

## Inputs

- `{{SOURCE_VIDEO}}` — the finished video (required); the version without burned-in captions and titles when one exists.
- `{{FORMATS}}` — the shapes wanted (default: 9:16 at 1080 × 1920, 1:1 at 1080 × 1080, 4:5 at 1080 × 1350).
- `{{PLATFORM}}` — where each goes (optional; default: by shape, from the skill's platform table).
- `{{CAPTIONS}}` — an `.srt` of the video (optional; without it, captions are burned in only if the source has none and the user asks).
- `{{BODY_FONT}}` — the font of captions and titles laid out again (default: from `brand/`).
- `{{SLUG}}` — the short name every file starts with (default: from the source's file name).
- Material in `{{MATERIAL_FOLDER}}`: `brand/` (fonts, colors, logo), `project/` (the edit's project or the clean shots, when the user has them).

## Deliverables

1. `edit-plan.md` — the source as measured; per format, how it is made (reframed shot by shot, or padded on a blurred background) and why; ASSUMPTION and MISSING lines.
2. `shots.md` — the source's shots (from, to), and per format where each shot's subject sits and how it is framed.
3. Per format: `{{SLUG}}_<width>x<height>.mp4`, and a frame from the middle of every shot.
4. The saved FilmCraft project with one sequence per format.
5. `review.md` — the checks below with the readings per format.

## Work plan

1. Measure the source with the media tools and write `edit-plan.md`. If the only source has captions or titles burned in that the new shape would cut, say so there and plan the blurred background for those shots.
2. Import the source, find its shots again (scene detection with cuts applied) and write `shots.md`.
3. Per format: a sequence of that size at the source's rate, the cut shots placed in order, each filled and moved onto its subject; a moving subject gets position keyframes that follow it smoothly.
4. A shot that cannot be framed (two people at the edges, a wide chart, burned-in text) sits whole on a blurred, enlarged copy of itself.
5. Titles, captions and the logo are laid out again inside the format's safe area, never scaled with the picture.
6. Where a format needs no choice at all (a scale down, a centered crop that loses nothing), make it from the finished file with a media tool instead.
7. Export a half-size preview per format, look at a frame per shot, fix; export the finals; save the project.
8. Measure every final, review against **Checks**, write `review.md`.

## Craft rules

- Never stretched, never squeezed: the picture keeps its proportions in every format.
- The cut is the approved one: the same shots at the same frames, the same sound. A format is a new frame, not a new edit.
- Faces and the product stay whole; eyes in the upper third of a vertical frame.
- Text that the viewer must read is never cut by the frame and never under the platform's buttons.
- The source's frame rate is kept in every format.

## Checks

- Each final's size exactly as asked, its rate the source's, its length the source's to the frame, measured.
- The sound of each final the same as the source's: the same length and the same loudness within 0.5 LU.
- A frame from the middle of every shot in every format: the subject whole, no black bars that were not planned, no text cut off.
- Titles and captions inside the safe area of each format.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: format, file, size, rate, length, loudness, how it was made.
