---
name: Screen recording into a tight tutorial
category: Video editing
description: A raw screen recording with a spoken explanation: cuts the waiting and the mistakes in FilmCraft, speeds up long typing and loading, zooms in on what is clicked, adds step titles, chapters and captions, and delivers a tutorial that follows the steps in order.
skills: video-editing, typography
plan_first: false
---
Edit the screen recording `{{SOURCE_VIDEO}}` showing how to `{{TASK}}` in `{{PRODUCT}}` into a tight tutorial for `{{PLATFORM}}`, in FilmCraft: every step kept and in order, the waiting, the wrong clicks and the repeats gone, the part of the screen that matters large enough to read. Use the video-editing skill for the method and the checks, and typography for the step titles and captions.

## Inputs

- `{{SOURCE_VIDEO}}` — the screen recording with its narration (required). Its size and frame rate are measured: screen recordings often have a variable rate.
- `{{TASK}}` — what the viewer learns to do (required).
- `{{PRODUCT}}` — the program or site shown (required).
- `{{PLATFORM}}` — where it is published (default: YouTube at 1920 × 1080).
- `{{TARGET_LENGTH}}` — the length wanted (optional; default: what the steps need).
- `{{LANGUAGE}}` — of the narration, titles and captions (default: detected).
- `{{HEADLINE_FONT}}`, `{{BODY_FONT}}`, `{{ACCENT_COLOR}}` — for step titles, captions and the highlight (default: from `brand/`).
- `{{SLUG}}` — the short name every file starts with (default: from the source's file name).
- Material in `{{MATERIAL_FOLDER}}`: `brand/` (fonts, colors, logo), `steps.txt` (the steps as the author lists them, when given).

## Deliverables

1. `edit-plan.md` — the source as measured, the steps in order with their times in the source, the delivery's row, ASSUMPTION and MISSING lines.
2. `cut-list.md` — what was removed and what was sped up (from, to, the speed), with the length before and after.
3. `{{SLUG}}_<platform>_<width>x<height>.mp4`, `{{SLUG}}_<language>.srt`, `chapters.txt` with one chapter per step.
4. A half-size preview, the saved FilmCraft project.
5. `review.md` — the checks below with the readings.

## Work plan

1. Measure the source with the media tools; when its frame rate is variable, first make a constant-rate copy with a media tool and edit that. Write `edit-plan.md`.
2. Transcribe; list the steps from the narration and `steps.txt` with their times.
3. Write `cut-list.md`: wrong clicks and their undoing, repeats, silence while something loads, "um, let me find it". Typing and loading that must be seen are sped up 400–800 % with a small label of the speed; nothing that is a step is removed.
4. Make the cuts and the speed changes; the narration is never sped up: where the picture is faster, the voice is cut to fit or left over the fast part.
5. Zoom: where the action is in a small part of the screen, scale to 150–200 % on it with a short ease in and out, and back out before the next step elsewhere. Text on screen must be readable at phone size.
6. A title of 2–3 s at each step ("Step 3: …" in the narration's words), in the same place every time; a chapter marker on it.
7. Level the voice, reduce keyboard and fan noise only as far as the voice stays natural; captions from the transcript.
8. Export the half-size preview, follow the steps from it as a viewer would, fix; export the final; measure it; review against **Checks**; write `review.md`.

## Craft rules

- The viewer must be able to follow along: every click they need is seen, at a speed they can read; a jump over a step is a broken tutorial.
- The pointer does not teleport: cut when it rests, or where the screen changes.
- Private things on screen (addresses, names, keys, account numbers) are covered or cut; list each in `review.md`.
- One zoom at a time, eased; no zoom that swings across the screen.
- Screen colors are not graded.

## Checks

- Every step of `edit-plan.md` is in the final, in order, each with its title and chapter.
- A frame from each step at 360 px wide: the thing being clicked is readable.
- No private data on any frame (a frame every 5 s and at every screen change).
- The final's rate is constant; size, codecs, loudness and true peak against the delivery's row, measured.
- Captions match the narration; `chapters.txt` times open on their step in the finished file.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: step, start, length; the readings; what was covered or cut for privacy.
