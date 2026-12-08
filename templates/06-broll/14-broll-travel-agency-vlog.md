---
name: Owner on location – selfie vlog with real tour footage (9:16)
category: B-roll
description: A travel agency, tour operator or hotel owner records a selfie on location; lays cutaways in FilmCraft only from real footage of that trip or stay (the hotel, the places, the food), never stock or generated places, with the price and what is and is not included on the face; the length unchanged.
skills: broll-cutaways, typography, social-formats
plan_first: false
---
Lay cutaways over the finished selfie video `{{BASE_VIDEO}}`, in which `{{SPEAKER}}` of `{{BRAND}}` presents `{{PRODUCT}}` from `{{DESTINATION}}`, in FilmCraft: every place named is shown with the business's own footage of this trip, while the voice runs on; the price, the dates and what is and is not included stay on the face. Stock or generated shots never stand in for the place being sold. The length stays the base's to the frame. Use the broll-cutaways skill for the method, typography for the captions and labels and social-formats for the safe band.

## Inputs

- `{{BASE_VIDEO}}` — the finished, approved selfie video without burned-in captions, wind noise already cleaned (required). Its size, frame rate and length are read from the file.
- `{{TRANSCRIPT}}` — an `.srt` of the base (optional; default: FilmCraft's transcript).
- `{{SPEAKER}}` — the owner or guide (required).
- `{{BRAND}}` — the agency, operator or hotel (required).
- `{{PRODUCT}}` — the trip, tour or stay being sold (required).
- `{{DESTINATION}}` — the place, as the material names it (required).
- `{{LANGUAGE}}` — of the speech, captions and labels (default: detected from the base).
- `{{BODY_FONT}}` — the captions and labels font (default: from `brand/`).
- `{{SLUG}}` — the short name every file starts with (default: from the trip).
- Material in `{{MATERIAL_FOLDER}}`:
  - `trip/` — the business's footage from this trip or stay (the hotel, the beach or old town, excursions, food), with `trip/consents.txt` for any traveler who is recognizable (required).
  - `facts.md` — dates, price, what is included and what is not, contact, exactly as they must read (required).
  - `brand/` — the fonts and the logo.

## Deliverables

1. `brief.md` — the filled brief, ASSUMPTION and MISSING lines.
2. `cutaways.md` — the base's measured size, frame rate and length; one row per cutaway (start, end, length, quoted words, place, file, consent for any traveler); the coverage sum.
3. `{{SLUG}}_broll_<length>s_<w>x<h>.mp4` with captions and labels burned in; `<length>` the base's length in whole seconds.
4. A half-resolution preview; the saved FilmCraft project.
5. `review.md` — the checks below with their results.
6. `handoff.md` — the places without footage and what to film on the next trip; consents to collect from travelers at the start of a tour.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If the base, `trip/` or `facts.md` is missing, stop here and list what is needed.
2. Open and measure the base in FilmCraft as the broll-cutaways skill does; write its size, frame rate and length into `cutaways.md`; lock V1 and A1.
3. Get the words with their times; check three against the picture.
4. Plan every window in `cutaways.md` (below), each quoting its words.
5. Pick a clip from `trip/` for every window; a place without footage gets no cutaway.
6. Place the cutaways on V2 as the skill does, silent, color matched to the base only; add the price and inclusion labels from `facts.md` on the face; captions last.
7. Render the preview and a frame from the middle of every cutaway; review against **Checks**, fix, render the final, write `review.md` and `handoff.md`.

## Where the cutaways go

- The hook on the face: the owner on location is proof in itself.
- The hotel, a beach, an old town, an excursion named: footage of exactly that from this trip.
- Meals named: footage of the food from this trip.
- Price, dates and what is and is not included on the face, with the labels from `facts.md`.
- The last sentence and the call to action on the face.
- Coverage 40–50 %, cutaways of 1.5–2.5 s; the count follows from the measured length: coverage × length ÷ average cutaway length (45 % of 40 s with 2 s cutaways is 9).

## Craft rules

- Only this trip's footage; no stock, no generated places, no footage from another season or property passed off as this one.
- No grading more dramatic than the place looked: match the base only.
- Recognizable travelers only as `trip/consents.txt` allows; otherwise shots from behind or far away.
- "Not included" is said and shown as clearly as "included".
- The base never moves; the final is the base's length to the frame.
- Captions and labels inside the safe band of the skill social-formats, unchanged across the cutaways.

## Checks

- The final's length equals the base's to the frame; V1 and A1 unchanged; no cutaway carries sound.
- Every cutaway traced to a file in `trip/`; every recognizable traveler to `trip/consents.txt`.
- Price, dates and inclusions compared with `facts.md` and on the face.
- Every cut between words; the coverage sum inside 40–50 %, or the reason stated; no fallback font.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with the table: window, quoted words, place, file, and the coverage in %.
