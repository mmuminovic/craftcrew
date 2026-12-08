---
name: Podcast clip with two speakers – light cutaways (9:16)
category: B-roll
description: A podcast or interview excerpt already cut to 9:16 with two faces and a lot of talk: lays light cutaways in FilmCraft only on the concrete things named, never over a reaction or across a cut between speakers, the length unchanged, with two-color captions.
skills: broll-cutaways, typography, social-formats
plan_first: false
---
Lay light b-roll cutaways over the finished podcast clip `{{BASE_VIDEO}}`, with `{{GUEST}}` and `{{HOST}}` talking about `{{TOPIC}}`, in FilmCraft: a podcast lives on faces and reactions, so cutaways come only on concrete nouns and images in the speech, inside one person's turn, while both voices run on; the length stays the base's to the frame. Use the broll-cutaways skill for the method, typography for the captions and social-formats for the safe band.

## Inputs

- `{{BASE_VIDEO}}` — the finished, approved clip with its cuts between the speakers, without burned-in captions (required). Its size, frame rate and length are read from the file.
- `{{TRANSCRIPT}}` — an `.srt` of the base (optional; default: FilmCraft's transcript).
- `{{GUEST}}` and `{{HOST}}` — the two speakers as they are named on the show (required).
- `{{TOPIC}}` — what the excerpt is about (optional; default: from the transcript).
- `{{LANGUAGE}}` — of the speech and captions (default: detected from the base).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}` — the two caption colors, one per speaker (optional; default: from the show's brand).
- `{{BODY_FONT}}` — the captions font (default: from `brand/`).
- `{{SLUG}}` — the short name every file starts with (default: from the base's file name).
- Material in `{{MATERIAL_FOLDER}}`:
  - `guest/` — photos, slides and footage the guest gave, with their consent for this use in `guest/consent.txt`.
  - `broll/` — the show's own footage.
  - `brand/` — the show's fonts and colors.

## Deliverables

1. `brief.md` — the filled brief, ASSUMPTION and MISSING lines.
2. `cutaways.md` — the base's measured size, frame rate and length; the speaker turns (who speaks from when to when, read from the picture's cuts); one row per cutaway (start, end, length, speaker, quoted words, shot, source); the coverage sum.
3. `{{SLUG}}_broll_<length>s_<w>x<h>.mp4` with captions burned in; `<length>` the base's length in whole seconds.
4. A half-resolution preview; `SOURCES.md` for any stock clip with its license; the saved FilmCraft project.
5. `review.md` — the checks below with their results.
6. `handoff.md` — what to ask the next guest for before recording (photos, slides, footage of what they will talk about).

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If the base is missing or only exists with burned-in captions, stop here and list what is needed.
2. Open and measure the base in FilmCraft as the broll-cutaways skill does; write its size, frame rate and length into `cutaways.md`; lock V1 and A1.
3. Get the words with their times; mark the speaker turns from the cuts in the picture; check three words against it.
4. Plan every window in `cutaways.md` (below), each quoting its words and naming its speaker.
5. Gather a clip for every window: `guest/` first, then `broll/`, then free stock for places and general things with its license; check lengths.
6. Place the cutaways on V2 as the skill does.
7. Captions last: one line, word-by-word emphasis, one color per speaker when both colors stay legible on the footage.
8. Render the preview and a frame from the middle of every cutaway; review against **Checks**, fix, render the final, write `review.md` and `handoff.md`.

## Where the cutaways go

- The guest's first sentence (the hook) on the face.
- Only on concrete nouns and images: a place named, a thing they built, a chart from the guest's slides.
- Reactions (laughter, nodding, a surprised question) are never covered.
- Every cutaway starts and ends inside one speaker's turn, never across a cut between speakers.
- The final point on the face.
- Coverage 20–30 %, cutaways of 1.2–2.0 s; the count follows from the measured length: coverage × length ÷ average cutaway length (25 % of 50 s with 1.6 s cutaways is about 8).

## Craft rules

- The base and its cuts never move; the final is the base's length to the frame.
- Images of the guest's life and work only from `guest/` with their consent; stock never shows faces; nothing generated.
- Fewer is fine: a clip that lives on its conversation may carry five cutaways if only five things are concrete; say so.
- Captions inside the safe band of the skill social-formats, unchanged across the cutaways.

## Checks

- The final's length equals the base's to the frame; V1 and A1 unchanged.
- No cutaway crosses a speaker cut or covers a reaction (frames at each turn and each laugh).
- Every cut between words; every row quotes its words and names its speaker.
- Every image of the guest traced to `guest/` and its consent; every stock clip in `SOURCES.md`.
- The coverage sum inside 20–30 %, or the reason stated.
- Captions match the speech and the right color per speaker; no fallback font.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with the table: window, speaker, quoted words, shot, source, and the coverage in %.
