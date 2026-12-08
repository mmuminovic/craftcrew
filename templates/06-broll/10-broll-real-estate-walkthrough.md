---
name: Property tour over a talking head – real rooms only (9:16 + 16:9)
category: B-roll
description: An estate agent or developer talks to camera about a property and the cutaways are that property's real rooms, view and surroundings, only from the user's own footage of it, never stock, generated or "improved"; laid in FilmCraft with the listing facts on the face, 9:16 and 16:9, the length unchanged.
skills: broll-cutaways, typography, social-formats
plan_first: false
---
Lay cutaways of the real property over the finished talking-head video `{{BASE_VIDEO}}`, in which `{{SPEAKER}}` presents `{{PRODUCT}}`, in FilmCraft: every room named becomes footage of that room in this property, the view is the view from it, the surroundings are filmed there, while the voice runs on; the area, the price, the terms and the contact stay on the face and as text from the listing. Buyers must see the real place. Two sequences, 9:16 and 16:9, each exactly as long as the base. Use the broll-cutaways skill for the method, typography for the captions and labels and social-formats for the formats.

## Inputs

- `{{BASE_VIDEO}}` — the finished, approved video in 9:16 without burned-in captions (required). Its size, frame rate and length are read from the file.
- `{{SECOND_BASE_VIDEO}}` — the same cut in 16:9 (optional; default: the 16:9 is MISSING).
- `{{TRANSCRIPT}}` — an `.srt` of the base (optional; default: FilmCraft's transcript).
- `{{SPEAKER}}` — the agent or developer (required).
- `{{PRODUCT}}` — the property as it is listed (required).
- `{{BRAND}}` — the agency or developer (optional).
- `{{LANGUAGE}}` — of the speech, captions and labels (default: detected from the base).
- `{{BODY_FONT}}` — the captions and labels font (default: from `brand/`).
- `{{SLUG}}` — the short name every file starts with (default: from the property).
- Material in `{{MATERIAL_FOLDER}}`:
  - `rooms/` — the user's walk-through footage of this property, a clip per room (required).
  - `view/` — footage from its windows or balcony; `area/` — footage of the actual surroundings; `aerial/` — aerial footage, only if the user supplies it.
  - `listing.md` — area, floor, price, terms and contact exactly as they must read (required).
  - `brand/` — the fonts and the logo.

## Deliverables

1. `brief.md` — the filled brief, ASSUMPTION and MISSING lines.
2. `cutaways.md` — the base's measured size, frame rate and length; one row per cutaway (start, end, length, quoted words, the room or place, the file and in-point); the coverage sum.
3. `{{SLUG}}_broll_<length>s_1080x1920.mp4` and, with `{{SECOND_BASE_VIDEO}}`, `{{SLUG}}_broll_<length>s_1920x1080.mp4`, captions and listing labels burned in; `<length>` the base's length in whole seconds.
4. A half-resolution preview of each; the saved FilmCraft project.
5. `review.md` — the checks below with their results.
6. `handoff.md` — the rooms or views without footage, and how to film them (a slow walk-through of every room in one direction).

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If the base, `rooms/` or `listing.md` is missing, stop here and list what is needed.
2. Open and measure the base in FilmCraft as the broll-cutaways skill does; write its size, frame rate and length into `cutaways.md`; lock V1 and A1 (and the 16:9 base in its own sequence).
3. Get the words with their times; check three against the picture.
4. Plan every window in `cutaways.md` (below), each quoting its words; set each in-point on the best part of the walk-through.
5. Place the cutaways on V2 as the skill does, color matched to the base only.
6. Add the listing labels (area, price, floor) on the face where they are said, then the captions.
7. Render the previews and a frame from the middle of every cutaway; review against **Checks**, fix, render the finals, write `review.md` and `handoff.md`.

## Where the cutaways go

- The hook on the face.
- Every room named: footage of that room in this property.
- "The view": footage from this property's window or balcony.
- A place nearby (a school, a park, a station): footage of that actual place, or no cutaway.
- Area, price, terms and contact on the face, with the label from `listing.md`.
- The last sentence on the face.
- Coverage 35–45 %, cutaways of 1.5–2.5 s; the count follows from the measured length: coverage × length ÷ average cutaway length (40 % of 45 s with 2 s cutaways is 9).

## Craft rules

- Only this property: no stock, no generated rooms, no virtual staging, no sky replacement, no "nicer" view.
- No grading beyond matching the base; wide-angle footage is not stretched or corrected to make a room look bigger.
- The room in the shot is the room named; a room without footage gets no cutaway.
- The base never moves; each final is the base's length to the frame.
- Labels and captions inside the safe area of each format, unchanged across the cutaways.

## Checks

- Each final's length equals the base's to the frame; V1 and A1 unchanged.
- Every cutaway traced to a file in `rooms/`, `view/`, `area/` or `aerial/`; the room shown matches the words.
- Every number on screen compared with `listing.md`; every number said is on the face.
- Every cut between words; the coverage sum inside 35–45 %, or the reason stated.
- Captions match the speech; no fallback font; labels readable at phone size.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with the table: window, quoted words, room or place, file, and the coverage in %.
