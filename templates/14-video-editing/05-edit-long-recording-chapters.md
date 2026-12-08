---
name: Long recording into chapters
category: Video editing
description: A long recording (a talk, a webinar, a lesson, a stream): trims the start and the end, removes the dead stretches, marks chapters from the transcript and delivers one video with a chapter list for its description, and optionally one file per chapter.
skills: video-editing, typography
plan_first: false
---
Turn the long recording `{{SOURCE_VIDEO}}` about `{{TOPIC}}` into a watchable video with chapters for `{{PLATFORM}}`, in FilmCraft: the waiting before the start and after the end gone, dead stretches (technical trouble, silence, housekeeping) removed, a chapter wherever the subject changes. Use the video-editing skill for the method and the checks, and typography for chapter titles on screen.

## Inputs

- `{{SOURCE_VIDEO}}` — the recording (required). Measured from the file.
- `{{TOPIC}}` — what it is about (optional; default: from the transcript).
- `{{PLATFORM}}` — where it is published (default: YouTube at the source's size).
- `{{PER_CHAPTER_FILES}}` — whether each chapter is also its own file (default: no).
- `{{CHAPTER_TITLES_ON_SCREEN}}` — whether a title card of 2 s opens each chapter (default: no).
- `{{LANGUAGE}}` — of the speech, the chapter names and the captions (default: detected).
- `{{HEADLINE_FONT}}` — the font of the title cards (default: from `brand/`).
- `{{SLUG}}` — the short name every file starts with (default: from the source's file name).
- Material in `{{MATERIAL_FOLDER}}`: `brand/` (fonts, colors), `agenda.txt` (the planned parts, when there is one).

## Deliverables

1. `edit-plan.md` — the source as measured, the delivery's row, ASSUMPTION and MISSING lines.
2. `cut-list.md` — every stretch removed (from, to, why) and the length before and after.
3. `{{SLUG}}_<platform>_<width>x<height>.mp4`, `{{SLUG}}_<language>.srt`, and `chapters.txt` as lines of `MM:SS Title` (`H:MM:SS` past an hour) ready for the description.
4. With `{{PER_CHAPTER_FILES}}`: `{{SLUG}}_ch<nn>_<short-title>.mp4` per chapter.
5. The saved FilmCraft project with the chapter markers, a CSV of the markers.
6. `review.md` — the checks below with the readings.

## Work plan

1. Measure the source with the media tools and write `edit-plan.md`. For a heavy or very long file, make proxies first.
2. Transcribe. Read the transcript with `agenda.txt` beside it and write `cut-list.md`: the waiting at both ends, technical trouble, long silences, housekeeping; never content.
3. Make the cuts; every cut between words with a short audio fade.
4. Mark a chapter where the subject changes, each named in two to five words that say what the viewer gets; the first at 00:00, at least three, each at least 10 s long.
5. Level the speakers; captions from the transcript when the delivery wants them.
6. With `{{CHAPTER_TITLES_ON_SCREEN}}`: a 2 s title card at each chapter, the same layout every time.
7. Export a half-size preview and check every cut and every chapter start in it; export the final; write `chapters.txt` from the markers' times in the **finished** cut.
8. With `{{PER_CHAPTER_FILES}}`: one file per chapter from the same sequence, or cut from the finished master without re-encoding with a media tool when nothing in the picture differs.
9. Measure the files, review against **Checks**, write `review.md`.

## Craft rules

- Remove waiting, never content: a question from the audience that the answer needs stays, even when it is quiet.
- A chapter's name is what is in it, in the viewer's words; no "Part 2", no "Introduction" when a real name exists.
- Chapter times are read from the finished file, not from the source: every cut before a chapter moves it.
- The video starts with content within the first 5 s.

## Checks

- Each time in `chapters.txt` opened in the finished file: the chapter really starts there (a frame and the caption at that second).
- The first chapter at 00:00, at least three chapters, none shorter than 10 s, times rising.
- `cut-list.md` matches the timeline; the lengths add up: source minus cuts equals the final, to the second.
- Size, rate, codecs, loudness and true peak of the final against the delivery's row, measured.
- With per-chapter files: their lengths sum to the master's; each starts on its chapter's first word.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: chapter, start, length, title; and the readings of the master.
