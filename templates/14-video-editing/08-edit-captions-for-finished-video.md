---
name: Captions for a finished video
category: Video editing
description: A finished video with speech and no captions: transcribes it, corrects every name and number, times and styles the captions in FilmCraft, and delivers a version with captions burned in plus subtitle files in the video's language and, when asked, a translation.
skills: video-editing, typography, social-formats
plan_first: false
---
Caption the finished video `{{SOURCE_VIDEO}}` in `{{LANGUAGE}}` for `{{PLATFORM}}`, in FilmCraft: every spoken word, correct and readable, timed to the speech, in the brand's font inside the safe area; the picture, the cut and the sound stay as they are. Use the video-editing skill for the method and the checks, typography for the font and social-formats for the safe area.

## Inputs

- `{{SOURCE_VIDEO}}` — the finished video without burned-in captions (required).
- `{{LANGUAGE}}` — of the speech and the captions (default: detected).
- `{{TRANSLATIONS}}` — other languages wanted as subtitle files (optional; default: none).
- `{{PLATFORM}}` — where it is published; it sets the safe area and whether captions are burned in (default: burned in for vertical feeds, a side file for YouTube).
- `{{GLOSSARY}}` — names, product names and terms as they must be written (optional; default: from `glossary.txt` and the brand's material).
- `{{BODY_FONT}}`, `{{PRIMARY_COLOR}}` — the captions font and color (default: from `brand/`).
- `{{SLUG}}` — the short name every file starts with (default: from the source's file name).
- Material in `{{MATERIAL_FOLDER}}`: `brand/` (fonts, colors), `glossary.txt`, `script.txt` (the script, when there was one).

## Deliverables

1. `edit-plan.md` — the source as measured, the caption style (font, size, lines, position), ASSUMPTION and MISSING lines.
2. `{{SLUG}}_<language>.srt` (and `.vtt`), and one `.srt` per language of `{{TRANSLATIONS}}`.
3. `{{SLUG}}_captioned_<width>x<height>.mp4` with the captions burned in.
4. Frames with a caption on them: the first, the longest and one over the busiest picture; the saved FilmCraft project.
5. `review.md` — the checks below, and the list of words you were not sure of, with times.

## Work plan

1. Measure the source with the media tools; write `edit-plan.md`. Without a speech model installed, stop and say what the user can install.
2. Import, a sequence from the source, transcribe in `{{LANGUAGE}}`.
3. Create the captions from the transcript: at most 42 characters a line for horizontal and 32 for vertical, one or two lines, each on screen 1.0–3.5 s, breaking at the ends of phrases.
4. Read every caption against the sound, with `script.txt` and `{{GLOSSARY}}` beside it: names, numbers, terms, punctuation. A word you cannot make out is marked in `review.md`, never guessed in silence.
5. Style once: the font, a size readable at phone size, an outline or a band behind the text, the position clear of the platform's buttons and of text already in the picture (move the captions up for those shots).
6. Export the subtitle files; export the video with captions burned in, the sound and picture settings equal to the source's.
7. For each language of `{{TRANSLATIONS}}`: translate the corrected captions cue by cue, keeping the times and the line lengths, names as in `{{GLOSSARY}}`; say in `review.md` that a native speaker should read it before it is published.
8. Measure the captioned video, look at the frames, review against **Checks**, write `review.md`.

## Craft rules

- Captions are what was said. Fillers and false starts may go; the meaning and the words that carry it may not.
- A caption appears with its first word and leaves when the next begins; it never stays over a cut to another speaker.
- Two lines break where the sentence does, never between an article and its noun or inside a name.
- Sounds that matter and are not seen are written in brackets, in the captions' language.
- Captions never cover a face, a product or text the viewer must read.

## Checks

- Ten captions spread over the video, each read while listening: the words match and the timing is on the word.
- No caption shorter than 1 s unless the next one starts; none longer than two lines; none outside the safe area (frames).
- Every name and term spelled as in `{{GLOSSARY}}`; the subtitle files open and their last cue ends before the video does.
- The captioned video's size, rate, length and loudness equal the source's, measured.
- The font in the frames is the one chosen, not a fallback; the text is legible at 360 px wide.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: file, language, cues, last cue's end; and the list of uncertain words.
