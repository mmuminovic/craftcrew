---
name: Finished video checked and fixed for delivery
category: Video editing
description: A finished video that must meet a platform's or a client's delivery specification: measures it with CraftCrew's media tools (size, rate, length, codecs, loudness, true peak, black or silent stretches), fixes what a mechanical step can fix without a new edit, and reports the rest.
skills: video-editing, social-formats
plan_first: false
---
Check the finished video `{{SOURCE_VIDEO}}` against the delivery specification `{{SPEC}}` for `{{PLATFORM}}` and fix what can be fixed without editing it again: container, size, bit rate, loudness, a trim of black at the ends; everything else is reported with its time. Use the video-editing skill for when a media tool does the job, the platform rows and the readings, and social-formats for the safe areas.

## Inputs

- `{{SOURCE_VIDEO}}` — the finished video, one file or several versions (required).
- `{{SPEC}}` — the specification: the client's or station's sheet as text or a file (optional; default: the skill's row for `{{PLATFORM}}`).
- `{{PLATFORM}}` — where it is delivered (required when `{{SPEC}}` is not given).
- `{{MAX_FILE_SIZE}}` — a size limit, when there is one (optional).
- `{{SLUG}}` — the short name every file starts with (default: from the source's file name).
- Material in `{{MATERIAL_FOLDER}}`: `spec/` (the sheet), `captions/` (subtitle files to check with the video).

## Deliverables

1. `spec.md` — the specification as a table: reading, required value, where it comes from (the sheet's line, or the skill's row); ASSUMPTION and MISSING lines.
2. `report.md` — per file: every reading measured, pass or fail against `spec.md`, and for every fault its time and whether it was fixed.
3. `{{SLUG}}_<platform>_<width>x<height>.mp4` per file that needed a fix; an untouched source that passes is delivered as it is and named so in the report.
4. Frames: the first, the last, and one at every reported fault.

## Work plan

1. Write `spec.md` from `{{SPEC}}`; where the sheet is silent, take the skill's row and mark it ASSUMPTION.
2. Measure every file with the media tools: size, shape, rate (and whether it is constant), length, codecs, color tags, sound channels and sample rate, loudness, true peak, black and silent stretches. Take the first and the last frame.
3. Compare with `spec.md` and write the first half of `report.md`.
4. Fix what is mechanical, each as one step with a media tool, from the source and never from an already fixed copy: another container, a scale to the required size of the same shape, a bit rate under `{{MAX_FILE_SIZE}}`, loudness to the target, black or silence trimmed at the ends. Where only the sound changes, the picture is copied, not encoded again.
5. What is not mechanical is not touched and is reported with its time and what would fix it: another shape (it needs reframing), a wrong frame rate, text outside the safe area, a caption fault, a black frame inside the cut, clipping in the recording.
6. Measure every fixed file again and complete `report.md`.
7. Review against **Checks**.

## Craft rules

- Measure first, change second, measure again: no file is called right from its export settings.
- As few generations as possible: one fix from the original beats three in a row; a file that passes is not encoded at all.
- Never change the frame rate, the shape or the length of someone's finished cut as a "fix"; report it.
- A loudness fix moves the whole program by one amount; it does not compress it.
- The source files are never written over.

## Checks

- Every reading in `report.md` has a measured value from the delivered file, not from the source.
- Every delivered file passes every row of `spec.md`, or the row is listed as open with its reason.
- Fixed files: the length equals the source's (except a reported trim), picture and sound in step at the start and the end.
- The file size under `{{MAX_FILE_SIZE}}` when one is given.
- Subtitle files in `captions/` open, and their last cue ends before the video does.
- `report.md` ends with a table: file, reading, required, measured, pass or fail, fixed or open.
- Every exported video read with CraftCrew's media tools, the readings in the summary: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, the summary says the file was not measured, never a guessed number.
