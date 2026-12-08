---
name: Footage corrected, matched and graded
category: Video editing
description: A finished cut or a set of clips shot with different cameras, light or settings: corrects each shot from the scopes, matches the shots of a scene to each other and puts one mild look over all in FilmCraft, with before and after frames and a check of the exported file's color.
skills: video-editing
plan_first: false
---
Grade `{{SOURCE_VIDEO}}` in FilmCraft so it looks like one film: each shot corrected (exposure, white balance), the shots of a scene matched, then one look, `{{LOOK}}`, over all; the cut and the sound stay as they are. Use the video-editing skill for the order of the work, the scope readings and the checks.

## Inputs

- `{{SOURCE_VIDEO}}` — the cut as one file, the project of the cut, or the clips in order (required).
- `{{LOOK}}` — the look wanted, in words or as a LUT file (optional; default: natural, with true skin and no visible style).
- `{{REFERENCE}}` — a still or a clip whose look the user likes (optional).
- `{{PLATFORM}}` — where it is published (default: a normal screen, Rec. 709).
- `{{SLUG}}` — the short name every file starts with (default: from the source's file name).
- Material in `{{MATERIAL_FOLDER}}`: `luts/` (the cameras' own transforms and looks the user holds), `reference/`, `project/`.

## Deliverables

1. `edit-plan.md` — every shot as measured (camera or file, color tags, log or HDR or normal), the scenes, the hero shot of each scene, ASSUMPTION and MISSING lines.
2. `{{SLUG}}_graded_<width>x<height>.mp4`, the cut and the sound unchanged.
3. `frames/` — a before and an after frame of every shot at the same time, named by shot.
4. The saved FilmCraft project; the look as a `.cube` file when one was built.
5. `review.md` — the checks below with the scope readings per shot.

## Work plan

1. Measure the source with the media tools; in FilmCraft read each file's color information. When the source is one flat file, find its shots again by scene detection. Write `edit-plan.md` and export the before frames.
2. Transforms first: log footage gets its camera's transform from `luts/`; HDR footage on a normal delivery is tone-mapped. Without the right transform, say so and correct by the scopes.
3. Correct every shot on its own from the scopes: black just above 0, white under 100, a lit face around 50–70 on the waveform; a white or grey thing level on the parade; skin on its line on the vectorscope.
4. Per scene, match every shot to the hero shot, then compare frames side by side.
5. The look last: `{{LOOK}}` as a preset or LUT, mild; when `{{REFERENCE}}` is given, describe its look in words first (contrast, warmth, saturation, black level) and build toward that.
6. Export the after frames; export a half-size preview and watch it through for a shot that jumps.
7. Export the final; compare a frame from the app with the same frame from the exported file. When they differ, the file's color tags are at fault, not the grade: say so and state the tags read from the file.
8. Review against **Checks**, write `review.md`.

## Craft rules

- Correct, match, look, in that order; a look on uncorrected footage magnifies its faults.
- Skin decides: when the look and the skin disagree, the skin wins.
- Nothing clipped that was not clipped in the source: no white wall turned to paper, no shadow turned to a hole.
- Screen recordings, graphics, logos and brand colors are not graded.
- One look for the whole piece; a change of look only where the story changes place or time.

## Checks

- Scope readings per shot in `review.md`: black, white, the face's level; nothing reaches the edge of the vectorscope.
- After frames of neighbouring shots side by side: the same white, the same skin, the same black.
- The final's length, size, rate and sound equal the source's, measured.
- The frame from the exported file against the frame from the app: the same, or the difference explained with the file's color tags.
- Before and after of every shot in `frames/`, same time, same size.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: shot, what was wrong, what was done, black, white, face level.
