---
name: Expert tips talking head – problem and solution cutaways (9:16)
category: B-roll
description: An expert talks to camera with tips or common mistakes (nutrition, fitness, money, law, beauty, any trade) and the video is only a face: lays problem and solution cutaways from the expert's own footage over the finished base in FilmCraft, the length unchanged, captions on last.
skills: broll-cutaways, typography, social-formats
plan_first: false
---
Lay b-roll cutaways over the finished talking-head video `{{BASE_VIDEO}}`, in which `{{SPEAKER}}` gives tips on `{{TOPIC}}`, in FilmCraft: for every tip a problem cutaway on the words that name the problem and a solution cutaway on the words that name the fix, while the voice runs on underneath; numbers, advice and the ending stay on the face, and the video stays exactly as long as the base. Use the broll-cutaways skill for the method, typography for the captions and social-formats for the safe band.

## Inputs

- `{{BASE_VIDEO}}` — the finished, approved base without burned-in captions (required). Its size, frame rate and length are read from the file, never assumed.
- `{{TRANSCRIPT}}` — an `.srt` of the base (optional; default: FilmCraft's transcript of it).
- `{{SPEAKER}}` — the expert, with the role as they state it (required).
- `{{TOPIC}}` — what the tips are about (optional; default: from the transcript).
- `{{LANGUAGE}}` — of the speech and captions (default: detected from the base).
- `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/`; captions use the body font unless the brand names a captions font.
- `{{SLUG}}` — the short name every file starts with (default: from the base's file name).
- Material in `{{MATERIAL_FOLDER}}`:
  - `broll/` — the expert's own footage (their work, their tools, the objects they talk about) (the first source).
  - `brand/` — the fonts and, if wanted, the logo.

## Deliverables

1. `brief.md` — the filled brief, ASSUMPTION and MISSING lines.
2. `cutaways.md` — the base's measured size, frame rate and length; one row per cutaway: number, start, end, length, the words it covers quoted from the transcript, the shot, the source; the coverage sum.
3. `{{SLUG}}_broll_<length>s_<w>x<h>.mp4` with captions burned in, `<length>` the base's length in whole seconds and `<w>x<h>` its size.
4. `{{SLUG}}_broll_<length>s_preview.mp4` — the half-resolution preview you reviewed first.
5. `SOURCES.md` — every stock clip with its source and license; the saved FilmCraft project.
6. `review.md` — the checks below with their results.
7. `handoff.md` — the shots the expert could film to replace stock or fill windows left on the face.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If the base is missing, or only a version with burned-in captions exists, stop here and list what is needed.
2. Open and measure the base in FilmCraft as the broll-cutaways skill does; write its size, frame rate and length in frames and seconds into `cutaways.md`; lock V1 and A1.
3. Get the words with their times (the transcript or `{{TRANSCRIPT}}`) and check three of them against the picture.
4. Plan every window in `cutaways.md` (below), each quoting its words.
5. Gather a clip for every window: `broll/` first, then free stock for general objects with its license; check each is at least as long as its window.
6. Place the cutaways on V2 as the skill does (overwrite, no sound, filled and reframed, color matched to a frame of the face, a push-in on stills, straight cuts).
7. Captions last, above everything.
8. Render the preview and a frame from the middle of every cutaway and every return to the face; review against **Checks**, fix, render the final, write `review.md` and `handoff.md`.

## Where the cutaways go

- The hook (at least the first 3 s) on the face.
- Each tip: a problem cutaway on the words that name the problem, then at least 1 s of face, then a solution cutaway on the words that name the fix.
- Numbers, amounts, recommendations and every claim on the face, said by the expert.
- The last sentence and the call to follow on the face.
- Coverage 35–45 % of the base, cutaways of 1.0–1.5 s. The count follows from the measured length: coverage × length ÷ average cutaway length (40 % of 45 s with 1.25 s cutaways is about 14). With 1 s of face between them, cutaways of length L can cover at most L ÷ (L + 1) of the time between the hook and the last sentence: check the target against it.

## Craft rules

- The base's picture and sound never move; the final is the base's length to the frame.
- A cutaway shows what is said now; a shot that illustrates nothing in the sentence stays off.
- Stock only for general objects and settings, never faces or another person's hands; nothing generated.
- For health, money or legal tips, no on-screen text adds a claim the expert does not say.
- Captions in 1–2 lines, one style, anchored at the bottom above the platform's buttons (the safe band of the skill social-formats), running unchanged across the cutaways.

## Checks

- The final's length equals the base's to the frame (`sequence.inspect` and the export); V1 and A1 have the same in and out points as at the start.
- Every cut in and out falls between words; every row of `cutaways.md` quotes its words.
- The hook, every number and claim, and the last sentence on the face (frames at each).
- The coverage sum in `cutaways.md` inside 35–45 %, or the reason stated; at least 1 s of face between any two cutaways.
- Every cutaway fills the frame, matches the face's color, nothing stretched or looped; every stock clip in `SOURCES.md`.
- Captions match the speech; no fallback font.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with the table: window, quoted words, shot, source, and the coverage in %.
