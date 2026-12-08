---
name: Founder story clip – archive, product and team cutaways (16:9 + 1:1)
category: B-roll
description: A founder or CEO tells the company's story to camera for LinkedIn, the website or a pitch: lays calm cutaways of the company's own archive, product screens and team over the finished base in FilmCraft, in 16:9 and 1:1, the length unchanged and numbers and values kept on the face.
skills: broll-cutaways, typography, social-formats
plan_first: false
---
Lay calm b-roll cutaways over the finished founder clip `{{BASE_VIDEO}}`, in which `{{SPEAKER}}` tells the story of `{{BRAND}}` and `{{PRODUCT}}`, in FilmCraft: archive photos on the beginnings, the real product on its name, the team on "the team", everything from the company's own material, while the voice runs on; numbers, values and the last sentence stay on the face. Two sequences, 16:9 and 1:1, each exactly as long as the base. Use the broll-cutaways skill for the method, typography for the captions and social-formats for the formats.

## Inputs

- `{{BASE_VIDEO}}` — the finished, approved base in 16:9 without burned-in captions (required). Its size, frame rate and length are read from the file.
- `{{SECOND_BASE_VIDEO}}` — the same cut in 1:1, if the user has it (optional; default: the 16:9 base reframed in its own sequence, scale and position only, when the speaker stays whole in the square; otherwise the 1:1 is MISSING).
- `{{TRANSCRIPT}}` — an `.srt` of the base (optional; default: FilmCraft's transcript).
- `{{SPEAKER}}` — the founder, with the role as they state it (required).
- `{{BRAND}}` and `{{PRODUCT}}` — the company and what it makes (required).
- `{{LANGUAGE}}` — of the speech and captions (default: detected from the base).
- `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/`.
- `{{SLUG}}` — the short name every file starts with (default: from the base's file name).
- Material in `{{MATERIAL_FOLDER}}`:
  - `archive/` — photos and footage of the early days, each with its year in `archive/years.txt` or the file name.
  - `screens/` — screen recordings of the product on a demo account.
  - `team/` — photos or footage of the team, with `team/consents.txt` naming everyone who agreed.
  - `brand/` — the fonts and the logo.

## Deliverables

1. `brief.md` — the filled brief, ASSUMPTION and MISSING lines.
2. `cutaways.md` — the base's measured size, frame rate and length; one row per cutaway (start, end, length, quoted words, shot, source, year for archive), and the 1:1 reframing of each; the coverage sum.
3. `{{SLUG}}_broll_<length>s_<w>x<h>.mp4` for 16:9 and for 1:1, captions burned in; `<length>` the base's length in whole seconds.
4. A half-resolution preview of each; `SOURCES.md` for any stock texture with its license; the saved FilmCraft project with both sequences.
5. `review.md` — the checks below with their results.
6. `handoff.md` — the archive or team shots that would make the next cut better.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If the base is missing or only exists with burned-in captions, stop here and list what is needed.
2. Open and measure the base in FilmCraft as the broll-cutaways skill does; write its size, frame rate and length into `cutaways.md`; lock V1 and A1. Set up the 1:1 sequence from `{{SECOND_BASE_VIDEO}}` or the reframed base, and lock it too.
3. Get the words with their times and check three against the picture.
4. Plan every window in `cutaways.md` (below), each quoting its words.
5. Gather a clip for every window from `archive/`, `screens/` and `team/`; check lengths.
6. Place the cutaways on V2 of both sequences as the skill does; in 1:1 reframe each on its subject (enlarge the part of a screen that matters instead of shrinking it).
7. Captions last: in 16:9 smaller, in the lower third; in 1:1 two lines.
8. Render both previews and a frame from the middle of every cutaway; review against **Checks**, fix, render the finals, write `review.md` and `handoff.md`.

## Where the cutaways go

- The hook on the face; this is a story, not an ad, so the rhythm is calm.
- "When we started", a year, the first office or version: an archive photo of exactly that, with a push-in.
- The problem the company solves: real footage of it or a screen recording of the old way.
- The product's name: the real product on screen.
- "The team": the team, only people listed in `team/consents.txt`.
- Numbers (clients, growth), values and the last sentence on the face.
- Coverage 25–35 %, cutaways of 1.5–2.5 s; the count follows from the measured length: coverage × length ÷ average cutaway length (30 % of 75 s with 2 s cutaways is about 11).

## Craft rules

- The base never moves; both finals are the base's length to the frame.
- Only the company's own material; stock only for a neutral texture (a city at dawn, a workspace) with its license, never people; nothing generated.
- Archive photos keep their age: no colorizing or "restoring" beyond matching the frame.
- Product screens on a demo account, no client data.
- Captions running unchanged across the cutaways, inside the safe area of each format.

## Checks

- Both finals' length equals the base's to the frame; V1 and A1 unchanged in both sequences.
- Every cut between words; every row quotes its words.
- Every archive year matches `archive/years.txt` or its file name; every team member in shot is in `team/consents.txt`.
- Numbers, values and the last sentence on the face (frames at each).
- The coverage sum inside 25–35 %, or the reason stated; at least 1 s of face between cutaways.
- Every cutaway fills its frame in both formats, nothing stretched or letterboxed; no fallback font.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with the table: window, quoted words, shot, source, and the coverage in % per format.
