---
name: Narrated app demo with real-world cutaways (9:16)
category: B-roll
description: A finished app demo (a screen recording in a phone frame with narration, no face) gets "air" between screens: situation cutaways with no people, laid in FilmCraft on the narration's own timings, every named feature kept on the screen, the length unchanged.
skills: broll-cutaways, typography, social-formats
plan_first: false
---
Lay situation cutaways over the finished app demo `{{BASE_VIDEO}}` for `{{PRODUCT}}`, in FilmCraft: the base is a screen recording with narration and no face, so here "on the face" means "on the app": the hook, every feature shown, the price and the call to action stay on the screen, and a cutaway shows only the situation the voice describes, with no people. The narration runs on; the length stays the base's to the frame. Use the broll-cutaways skill for the method, typography for the captions and social-formats for the safe band.

## Inputs

- `{{BASE_VIDEO}}` — the finished, approved demo without burned-in captions (required). Its size, frame rate and length are read from the file.
- `{{TRANSCRIPT}}` — the narration's `.srt` with a line per sentence (preferred; default: FilmCraft's transcript).
- `{{PRODUCT}}` — the app (required).
- `{{BRAND}}` — its maker (optional).
- `{{LANGUAGE}}` — of the narration and captions (default: detected from the base).
- `{{BODY_FONT}}` — the captions font (default: from `brand/`).
- `{{SLUG}}` — the short name every file starts with (default: from the app).
- Material in `{{MATERIAL_FOLDER}}`:
  - `broll/` — the user's footage of the places and moments the narration names (the first source).
  - `brand/` — the fonts.

## Deliverables

1. `brief.md` — the filled brief, ASSUMPTION and MISSING lines.
2. `cutaways.md` — the base's measured size, frame rate and length; one row per cutaway (start, end, length, quoted sentence, the situation, source); the coverage sum.
3. `{{SLUG}}_broll_<length>s_<w>x<h>.mp4` with captions burned in; `<length>` the base's length in whole seconds.
4. A half-resolution preview; `SOURCES.md` for every stock clip with its license; the saved FilmCraft project.
5. `review.md` — the checks below with their results.
6. `handoff.md` — the situations worth filming next time (and, if use should be shown, filming real hands on a real phone).

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If the base is missing or only exists with burned-in captions, stop here and list what is needed.
2. Open and measure the base in FilmCraft as the broll-cutaways skill does; write its size, frame rate and length into `cutaways.md`; lock V1 and A1.
3. Get the sentences with their times from `{{TRANSCRIPT}}` (cut on sentence boundaries, or at a pause you can hear inside one); check three against the picture.
4. Plan every window in `cutaways.md` (below), each quoting its sentence.
5. Gather a clip for every window: `broll/` first, then free stock of general scenes with its license; check lengths.
6. Place the cutaways on V2 as the skill does; captions from `{{TRANSCRIPT}}` last.
7. Render the preview and a frame from the middle of every cutaway; review against **Checks**, fix, render the final, write `review.md` and `handoff.md`.

## Where the cutaways go

- The hook on the app screen.
- A sentence that describes a situation (a rushed morning, an evening at home, a place of use): that situation, no people.
- Every sentence that names or shows a feature: the screen, no cutaway.
- The price and the call to action on the screen.
- Coverage 25–35 % (the screen is the proof), cutaways of 1.5–2.5 s; the count follows from the measured length: coverage × length ÷ average cutaway length (30 % of 40 s with 2 s cutaways is 6).

## Craft rules

- There is no person in the base, so there is none in the cutaways: no recognizable faces, at most people so far and blurred they are not a person in the shot.
- A phone in a cutaway lies face down or has a dark screen: never another app, never content that is not this app.
- Nothing generated; stock only for general scenes, never standing in for the app.
- The base never moves; the final is the base's length to the frame.
- Captions inside the safe band of the skill social-formats, unchanged across the cutaways.

## Checks

- The final's length equals the base's to the frame; V1 and A1 unchanged.
- No cutaway over a sentence that names a feature (each row's sentence read against the feature list).
- No recognizable person and no lit phone screen in any cutaway (a frame from each).
- Every cut on a sentence boundary or a pause; every row quotes its sentence.
- The coverage sum inside 25–35 %, or the reason stated; every stock clip in `SOURCES.md`.
- Captions match the narration; no fallback font.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with the table: window, quoted sentence, situation, source, and the coverage in %.
