---
name: Package for a finished video (titles, thumbnail, chapters, description)
category: YouTube
description: Everything a finished video needs to be chosen and found: two titles kept out of ten, thumbnail variants of at most three words that never repeat the title, chapters from the transcript, the description and an end-screen plate. The title and the words on the thumbnail are approved before anything is designed.
skills: youtube-package, graphic-design, typography, copywriting
plan_first: true
---
Package the finished video `{{SOURCE_VIDEO}}` of the channel `{{BRAND}}` for YouTube: titles, a thumbnail that works with the title, chapters, the description and an end-screen plate. Use the youtube-package skill for every rule and number, graphic-design and typography for the thumbnail (PhotoCraft for the cut-out, FigCraft for the layout), copywriting for the channel's voice. CraftCrew never uploads: everything is handed over ready to paste.

## Inputs

- `{{SOURCE_VIDEO}}` — the finished video or its locked cut (required). Its length is measured from the file.
- `{{BRAND}}` — the channel's name as it is written (required).
- `{{KEY_MESSAGE}}` — what the viewer gets from the video, in the creator's words (optional; default: from the transcript).
- `{{AUDIENCE}}` — who it is for (optional; default: from the channel's own videos).
- `{{GOAL}}` — search, or the home feed and subscribers (default: search).
- `{{NEXT_VIDEO}}` — the video the end screen sends people to (optional; MISSING when not given).
- `{{LANGUAGE}}` — of all the text (default: the language spoken in the video).
- `{{HEADLINE_FONT}}`, `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}` — from `brand/` or `brand.json`.
- `{{SLUG}}` — the short name every file starts with (default: from the video's file name).
- Material in `{{MATERIAL_FOLDER}}`:
  - `face/` or `object/` — real photos made for the thumbnail (optional; default: frames exported from the video).
  - `voice/` — three of the channel's own titles and descriptions, and the words it never uses (optional).
  - `facts.txt` — the numbers, names, results and links that may be used, each with its source (optional).
  - `brand/` — fonts, colors, the logo.

## Deliverables

1. `youtube.md` — the promise in one sentence with its time in the video, ten titles in a table (length, what remains at 40 characters, the fact each names), the two kept, the thumbnail's words and brief, the three searches, the chapters, the description, tags and hashtags, each block ready to paste.
2. `{{SLUG}}_thumbnail_a_1280x720.jpg`, `_b`, and `_c` when a third differs in something worth testing; each under 2 MB; the cut-outs and the FigCraft file.
3. `{{SLUG}}_end-plate_1920x1080.png`, and a line in `youtube.md` saying which element goes where.
4. `review.md` — the checks below with their results.

## Phases

1. **Words** — `youtube.md` with the promise, the ten titles and the two kept, the thumbnail's words and brief, the chapters and the description; nothing designed; review: which title, which words, and any fact that needs a source.
2. **Thumbnail** — the variants at full size and at 320 px wide beside the chosen title; review: the variants as they look in a feed.
3. **Finals** — the JPGs, the end-screen plate, `youtube.md` complete, `review.md`; review: the finished files.

## Craft rules

- The title and the thumbnail are one unit: no word of the title is on the thumbnail, and together they make one question the video answers.
- A title is at most 60 characters with the subject and the hook inside the first 40; it promises only what the video delivers, and `youtube.md` names the time of that delivery.
- No number, result, name or quote that is not in the video or in `facts.txt`. A stronger title that needs a missing fact is written without it, and the fact is listed as MISSING.
- The thumbnail shows a real face or the real object from the video; never a generated face, never a person who did not agree.
- Chapters start at 00:00, are at least three, each at least 10 seconds long, each named in three to five words.
- The first two lines of the description carry the promise in the words people type; no greeting.

## Checks

- Every title: its character count written, at most 60, and the first 40 characters read alone.
- The thumbnail's words compared with the chosen title word by word: none shared.
- Each thumbnail exported at 320 px wide and in grayscale: the face or object and every word still read; the bottom-right corner is empty.
- The chapter list against the measured length of the video: first line 00:00, at least three, none shorter than 10 s, ascending.
- The words of the three searches are in the title and the first two lines of the description.
- Each JPG is exactly 1280 × 720 and under 2 MB (write the sizes); the missing-fonts check is empty.
