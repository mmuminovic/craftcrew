---
name: Chapters and description from a finished video
category: YouTube
description: A finished video without chapters or a written description: transcribes it, puts the chapter boundaries where the subject changes and the speaker pauses, names them, and writes the description, tags and hashtags, all ready to paste. No design work.
skills: youtube-package, copywriting
plan_first: false
---
Write the chapters and the description for the finished video `{{SOURCE_VIDEO}}` of the channel `{{BRAND}}`, from its own transcript, in FilmCraft. Use the youtube-package skill for the chapter rules and the description's order, and copywriting for the channel's voice.

## Inputs

- `{{SOURCE_VIDEO}}` — the finished video, exactly as it will be uploaded (required): the times must match the upload.
- `{{BRAND}}` — the channel's name (required).
- `{{VIDEO_TITLE}}` — the title, when it is already decided (optional).
- `{{URL}}` — the link or resource the video promises (optional; MISSING when the video promises one and none is given).
- `{{LANGUAGE}}` — of the text (default: the language spoken in the video).
- `{{SLUG}}` — the short name every file starts with (default: from the video's file name).
- Material in `{{MATERIAL_FOLDER}}`: `voice/` (three of the channel's own descriptions, optional), `credits.txt` (music, footage and pictures with their sources and licenses, and any sponsor or affiliate disclosure, optional).

## Deliverables

1. `{{SLUG}}_chapters.txt` — one line per chapter, `MM:SS Title` (or `H:MM:SS` for a long video), ready to paste.
2. `{{SLUG}}_description.txt` — the first two lines, the promised link, the chapters, the longer text, the credits and disclosures, up to 15 tags and at most three hashtags.
3. `{{SLUG}}_chapters.csv` — the same boundaries exported from the sequence's chapter markers, and the saved FilmCraft project.
4. `review.md` — the checks below, and the parts of the video that could not be named in five words (a note for the edit).

## Work plan

1. Import the video into FilmCraft, make a sequence from it, measure its length. Transcribe it. If it has no speech or the speech cannot be transcribed, stop and say what is needed.
2. Read the whole transcript. Mark a boundary where the subject changes and the speaker paused; aim for a chapter every one to four minutes.
3. Name each chapter in three to five words, as the promise of that part, in the channel's voice. Set the boundaries as chapter markers on the sequence and export them.
4. Check the three rules on the finished list against the measured length; merge or move chapters until they hold.
5. Write the description in the skill's order. Credits and disclosures only from `credits.txt`; without it write MISSING and list what the video uses that needs a credit.
6. Review against **Checks**, write `review.md`.

## Craft rules

- A chapter title promises what the part gives; it is not a label. Three to five words.
- A part that cannot be named in five words is two parts or filler: say so in `review.md` instead of forcing a name.
- The first two lines of the description say what the video gives in about 150 characters, in the words people type; no greeting, no channel slogan.
- Nothing in the description that the video does not contain: no result, number or name from outside the transcript and the user's material.
- Tags are for other spellings and abbreviations; a wall of them helps nothing.

## Checks

- The first chapter is 00:00; there are at least three; every chapter is at least 10 seconds long; the times ascend and the last starts before the video's measured end.
- Each boundary opened in FilmCraft: it falls in a pause, not inside a sentence.
- Every chapter title counted: three to five words.
- The first two lines of the description counted: about 150 characters, and they contain the subject's own words.
- Every name and number in the text read against the transcript.
