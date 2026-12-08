---
name: Script and package before the shoot
category: YouTube
description: A video that is not recorded yet, planned from its idea: the promise, two titles and the thumbnail's words first, then five openings for the first 15 seconds, the outline with a reason to stay at every turn, the full script in the creator's voice and a shot list for the thumbnail photo. Text only; the title is approved before the script is written.
skills: youtube-package, copywriting, typography
plan_first: true
---
Plan the video `{{TOPIC}}` for the channel `{{BRAND}}` before anything is recorded: the package first, then the script that keeps its promise. Use the youtube-package skill (the title and thumbnail rules, and its part on the script before the shoot) and copywriting for the channel's voice. Every fact comes from the user's material.

## Inputs

- `{{TOPIC}}` — what the video is about, in the creator's words (required).
- `{{BRAND}}` — the channel's name (required).
- `{{AUDIENCE}}` — who it is for and what they already know (optional; default: from the channel's own videos).
- `{{KEY_MESSAGE}}` — the one thing the viewer can do or say afterwards (optional; default: proposed in the first phase).
- `{{TARGET_LENGTH}}` — the length wanted (default: 8–12 minutes).
- `{{GOAL}}` — search, or the home feed and subscribers (default: search).
- `{{CTA}}` — the one ask at the end (optional; default: the next video).
- `{{LANGUAGE}}` — of the script (default: the channel's language).
- `{{SLUG}}` — the short name every file starts with (default: from the topic).
- Material in `{{MATERIAL_FOLDER}}`: `facts.txt` (numbers, results, names, quotes and links with their sources), `voice/` (three of the channel's own scripts or transcripts, and the words it never uses), `notes/` (the creator's own notes, optional).

## Deliverables

1. `youtube.md` — the promise in one sentence, ten titles in a table and the two kept, the thumbnail's words (at most three, none from the title) and its brief, the three searches.
2. `{{SLUG}}_script.md` — the opening options, the outline, and the script in spoken sentences with a time estimate per part.
3. `{{SLUG}}_shot-list.md` — what to film: the takes the script needs, the cutaways each claim needs, and the photo for the thumbnail (expression, framing, where the words go).
4. `review.md` — the checks below; `handoff.md` — what only the creator can do: record, and confirm every MISSING fact.

## Phases

1. **Package** — `youtube.md`: the promise, the titles, the thumbnail's words and brief; review: the title and the promise, since the script is written to them.
2. **Opening and outline** — five openings for the first 15 seconds with two kept, and the outline: each part with what it gives and what makes the viewer stay for the next; review: the opening and the order.
3. **Script** — the full script, the shot list, `review.md` and `handoff.md`; review: the script read aloud by the creator.

## Craft rules

- The first 15 seconds confirm what the title promised, open a question the viewer cannot close, and show that the payoff exists. No channel intro, no greeting, no "in this video".
- Then one sentence on what the video will do, and it starts doing it.
- Every part ends by opening the next; the payoff the title promised has a place in the outline, and it is not saved for the last ten seconds.
- Written for the mouth: short sentences, the creator's own words, about 150 spoken words a minute.
- No number, result, name or quote outside `facts.txt` and the notes; a gap is written MISSING, never filled.
- One ask at the end.

## Checks

- Every title counted: at most 60 characters, the subject and the hook inside the first 40; the thumbnail's words share none with the chosen title.
- The script's words counted and divided by 150: the estimate is within a tenth of `{{TARGET_LENGTH}}`.
- The first 15 seconds (about 38 words) read alone: the title's promise is confirmed in them.
- Every fact in the script found in `facts.txt` or the notes, with its line; every MISSING listed in `handoff.md`.
- The channel's forbidden words searched for in the script: none.
