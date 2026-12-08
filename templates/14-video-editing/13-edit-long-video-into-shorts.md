---
name: Shorts from a long video (scored candidates first)
category: Video editing
description: A long video, talk, tutorial, webinar or stream turned into short vertical clips: 8–12 candidate moments found in the transcript, each scored on five points and listed with its time range and quoted first and last words; the user picks, and only then is each cut as its own 9:16 clip with a new first line, captions and a cover frame, in FilmCraft.
skills: shorts-cutdowns, captions, social-formats, talking-head-edit
plan_first: true
---
Find and cut `{{CLIP_COUNT}}` short vertical clips from the long video `{{SOURCE_VIDEO}}` of `{{BRAND}}` for `{{PLATFORM}}`, in FilmCraft. Use the shorts-cutdowns skill for what makes a candidate, the scoring, where a clip starts and ends, the first line and the reframing; captions for the captions; social-formats for the safe areas and export settings; talking-head-edit for tightening. The long video is never changed, and nothing is cut before the candidates are picked.

## Inputs

- `{{SOURCE_VIDEO}}` — the long video in its best quality (required). Measured from the file.
- `{{BRAND}}` — the channel or brand (required).
- `{{GOAL}}` — reach for the channel, a teaser that sends people to the full video, or clips for an ad (default: reach; a teaser may end on an open question, a standalone clip may not).
- `{{CLIP_COUNT}}` — how many clips are wanted (default: 5).
- `{{CLIP_LENGTH}}` — the length of each (default: 20–35 s; never under 15 s or over 55 s).
- `{{PLATFORM}}` — where they run (default: Shorts, Reels and TikTok in one 1080 × 1920 file each).
- `{{AUDIENCE}}` — who should stop scrolling (optional; default: from the video's topic).
- `{{LANGUAGE}}` — of the speech and captions (default: detected).
- `{{BODY_FONT}}`, `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}` — the caption style (default: from `brand/`).
- `{{SLUG}}` — the short name every file starts with (default: from the source's file name).
- Material in `{{MATERIAL_FOLDER}}`: `brand/` (fonts, colors, logo), `consent.txt` (the agreement of anyone other than the channel's own host to appear in clips).

## Deliverables

1. `shorts.md` — the video as measured, what kind of picture it is, and the candidate table, best first: in → out, length, total score and the five scores, the opening and closing words quoted, the new first line on screen, why it stands alone; later the final in and out of each chosen clip.
2. Per chosen clip: `{{SLUG}}_short-<nn>_1080x1920.mp4` with captions burned in, `{{SLUG}}_short-<nn>_<language>.srt` and a cover frame as PNG.
3. Half-size previews with frames at 0.0, 1.0 and 3.0 s and the last frame of each.
4. The saved FilmCraft project: the locked `full` sequence with a range marker per candidate, and one sequence per clip.
5. `posts.md` — per clip a title, a one-line description and its time in the long video; `review.md`.

## Phases

1. **Candidates** — the video measured and transcribed, `shorts.md` with 8–12 scored candidates (fewer when the source is short, and only those at 60 or above), each marked on the `full` sequence; nothing cut; review: which candidates become clips, and any start or end to move.
2. **Rough cuts** — each chosen clip snapped to its sentences, reframed, with its first line, as a half-size preview; review: the start, the end and the framing of each.
3. **Finals** — tightening, captions in one style for the whole batch, the full-size exports, the cover frames, `posts.md` and `review.md`; review: the finished files.

## Craft rules

- A candidate opens on a complete thought, something turns inside it, and it ends on a line. All three, or it is not a clip.
- The score orders the table (hook 0.30, stands alone 0.25, emotion 0.20, value 0.15, payoff 0.10); it does not replace the three conditions. With fewer than three candidates at 60 or above, say so instead of padding the table.
- Candidates do not overlap and come from different points of the video.
- Each clip starts and ends at sentence boundaries, between words; nothing said is reordered to mean something else, and no voice is added.
- The first 2–3 s carry a new first line as text, in other words than the speaker's; something changes on screen every 2–4 s.
- Nothing is stretched; a screen recording is not filled to the height but shown across the width and zoomed on what is talked about.
- No clip of a person without their agreement in `consent.txt`, other than the channel's own host.

## Checks

- Every candidate's range opened on the `full` sequence: the quoted first and last words are the words at its in and out.
- Each clip's captions read alone: it is understood without the long video.
- Frames at 0.0, 1.0 and 3.0 s and the last frame of each clip: a face or the subject on the first frame, the first line inside the safe band, no fade to black at the end.
- A frame every 5 s: the subject inside the frame, nothing important under the platform's buttons.
- The caption style is the same in every clip; captions read against the sound.
- Each final measured: 1080 × 1920, the source's frame rate, a length inside `{{CLIP_LENGTH}}`, about −14 LUFS, true peak at most −1 dBTP; `review.md` ends with a table of clip, in → out, length, score, loudness.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
