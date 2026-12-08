---
name: Real customer testimonial – cutaways of their own project (9:16 + 16:9)
category: B-roll
description: A recorded statement from a real, satisfied customer with written consent gets cutaways in FilmCraft of their actual job only (before, during, after), never stock and never generated, their words untouched and every verdict on their face; 9:16 and 16:9, the length unchanged.
skills: broll-cutaways, typography, social-formats
plan_first: false
---
Lay cutaways over the finished testimonial `{{BASE_VIDEO}}` by `{{CUSTOMER}}` about `{{PRODUCT}}` from `{{BRAND}}`, in FilmCraft: every cutaway is real footage or a photo of this customer's own project, the before state when they describe it, the work when they name it, the result when they show it, while their voice runs on; every rating, experience and claim stays on their face. Their words are not touched, shortened or reordered. Two sequences, 9:16 and 16:9, each exactly as long as the base. Use the broll-cutaways skill for the method, typography for the captions and social-formats for the formats.

## Inputs

- `{{BASE_VIDEO}}` — the finished testimonial in 9:16, approved by the business and the customer, without burned-in captions (required). Its size, frame rate and length are read from the file.
- `{{SECOND_BASE_VIDEO}}` — the same cut in 16:9 (optional; default: the 16:9 is MISSING, since a vertical base cannot fill a wide frame without changing it).
- `{{TRANSCRIPT}}` — an `.srt` of the base (optional; default: FilmCraft's transcript).
- `{{CUSTOMER}}` — the customer, named as their consent allows (required).
- `{{PRODUCT}}` and `{{BRAND}}` — the service or product and the business (required).
- `{{LANGUAGE}}` — of the speech and captions (default: detected from the base).
- `{{BODY_FONT}}` — the captions font (default: from `brand/`).
- `{{SLUG}}` — the short name every file starts with (default: from the business and the customer).
- Material in `{{MATERIAL_FOLDER}}`:
  - `consent.txt` — the customer's written consent covering the statement and the pictures of their property (required).
  - `project/before/`, `project/during/`, `project/after/` — the business's own photos and footage of this job (required).
  - `project.txt` — where and when the job was done, as the label may state it.
  - `brand/` — the fonts.

## Deliverables

1. `brief.md` — the filled brief, ASSUMPTION and MISSING lines.
2. `cutaways.md` — the base's measured size, frame rate and length; one row per cutaway (start, end, length, quoted words, shot, the file in `project/`); the coverage sum.
3. `{{SLUG}}_broll_<length>s_1080x1920.mp4` and, with `{{SECOND_BASE_VIDEO}}`, `{{SLUG}}_broll_<length>s_1920x1080.mp4`, captions burned in; `<length>` the base's length in whole seconds.
4. A half-resolution preview of each; the saved FilmCraft project.
5. `review.md` — the checks below with their results.
6. `handoff.md` — the shots worth taking on every job (before, during, after from the same spot) and, if the consent does not cover the property pictures, what to ask the customer.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If the base, `consent.txt` or `project/` is missing, stop here and list what is needed.
2. Open and measure the base in FilmCraft as the broll-cutaways skill does; write its size, frame rate and length into `cutaways.md`; lock V1 and A1 (and the 16:9 base in its own sequence).
3. Get the words with their times; check three against the picture.
4. Plan every window in `cutaways.md` (below), each quoting its words.
5. Pick the file from `project/` for every window; a window with no shot of this job gets no cutaway.
6. Place the cutaways on V2 as the skill does; photos with a push-in from 100 to 108 %; before and after never retouched. A small label from `project.txt` (the place and the year) on the first cutaway.
7. Captions last.
8. Render the previews and a frame from the middle of every cutaway; review against **Checks**, fix, render the finals, write `review.md` and `handoff.md`.

## Where the cutaways go

- The hook and every rating or experience ("they were on time", "would recommend") on the face.
- The before state they describe: a real before picture of their project.
- The work they name: real footage or a photo of that work on their job; a time or a number they say ("in ten days") stays on the face, it is their claim.
- The result: real footage of the finished job, up to 2.5 s.
- The last sentence on the face.
- Coverage 30–40 %, cutaways of 1.5–2.5 s; the count follows from the measured length: coverage × length ÷ average cutaway length (35 % of 40 s with 2 s cutaways is 7).

## Craft rules

- The customer's words, order and pauses stay as approved; the final is the base's length to the frame.
- Every shot comes from this job: nothing generated, nothing stock; one foreign shot casts doubt on the whole testimonial.
- Before and after are shown as photographed: the same grade on both, no retouching.
- Captions inside the safe area of each format, unchanged across the cutaways.

## Checks

- Each final's length equals the base's to the frame; V1 and A1 unchanged.
- Not a word changed: the captions and the base's audio compared with the transcript.
- Every cutaway traced to a file in `project/`; `consent.txt` covers the statement and the property pictures.
- Every rating, claim and number on the face (frames at each); every cut between words.
- The coverage sum inside 30–40 %, or the reason stated; no fallback font.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with the table: window, quoted words, shot, file, and the coverage in %.
