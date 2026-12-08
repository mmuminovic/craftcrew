---
name: Webinar clip – software feature cutaways (16:9 + 9:16)
category: B-roll
description: A webinar or presentation excerpt where the speaker explains a software product over a small, blurry shared screen: lays sharp, enlarged screen recordings of exactly the feature named over the finished base in FilmCraft, in 16:9 and a 9:16 version built on the speaker, the length unchanged. Nothing generated, nothing stock.
skills: broll-cutaways, typography, social-formats
plan_first: false
---
Lay sharp screen-recording cutaways over the finished webinar excerpt `{{BASE_VIDEO}}`, in which `{{SPEAKER}}` explains `{{PRODUCT}}`, in FilmCraft: every time a feature or a button is named, a new, sharp recording of exactly that part of the product, enlarged, while the voice runs on; the reasons and results stay on the speaker. A 16:9 sequence and a 9:16 sequence built on the speaker, each exactly as long as the base. Use the broll-cutaways skill for the method, typography for the captions and social-formats for the formats.

## Inputs

- `{{BASE_VIDEO}}` — the finished, approved excerpt in 16:9 without burned-in captions (required). Its size, frame rate and length are read from the file.
- `{{TRANSCRIPT}}` — an `.srt` of the base (optional; default: FilmCraft's transcript, with the product's terms corrected by hand).
- `{{SPEAKER}}` — the presenter (required).
- `{{PRODUCT}}` — the software (required).
- `{{TERMS}}` — the feature and button names exactly as the product spells them (optional; default: from `screens/` and the product's UI).
- `{{LANGUAGE}}` — of the speech and captions (default: detected from the base).
- `{{BODY_FONT}}` — the captions font (default: from `brand/`).
- `{{SLUG}}` — the short name every file starts with (default: from the base's file name).
- Material in `{{MATERIAL_FOLDER}}`:
  - `screens/` — new screen recordings of the same steps on a demo account, at 1920×1080 or larger, slow, with notifications off (required for any cutaway).
  - `brand/` — the fonts.

## Deliverables

1. `brief.md` — the filled brief, ASSUMPTION and MISSING lines.
2. `cutaways.md` — the base's measured size, frame rate and length; one row per cutaway (start, end, length, quoted words, the recording and its in-point, the crop in each format); the coverage sum.
3. `{{SLUG}}_broll_<length>s_1920x1080.mp4` and `{{SLUG}}_broll_<length>s_1080x1920.mp4`, captions burned in; `<length>` the base's length in whole seconds.
4. A half-resolution preview of each; the saved FilmCraft project with both sequences.
5. `review.md` — the checks below with their results.
6. `handoff.md` — the steps that still need a sharp recording, and where to record them.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If the base or `screens/` is missing, stop here and list what is needed: a screen is never generated or mocked up.
2. Open and measure the base in FilmCraft as the broll-cutaways skill does; write its size, frame rate and length into `cutaways.md`; lock V1 and A1.
3. Get the words with their times; correct every product term against `{{TERMS}}`; check three words against the picture.
4. Build the 9:16 base sequence: the speaker's webcam image enlarged to fill it, if a frame at full size still looks sharp; otherwise the 16:9 base as a band over a blurred, enlarged copy of itself. Lock it.
5. Plan every window in `cutaways.md` (below), each quoting its words.
6. Place the recordings on V2 of both sequences as the skill does, each cropped and enlarged to the part that matters (150–200 %), a gentle push-in across the window; in 9:16, a section of the screen chosen, never squeezed.
7. Captions last.
8. Render both previews and a frame from the middle of every cutaway at 100 %; review against **Checks**, fix, render the finals, write `review.md` and `handoff.md`.

## Where the cutaways go

- The first 3 s and the last sentence on the speaker.
- Every feature or button named: the recording of exactly that, from the moment it is named.
- The "why", results and numbers on the speaker.
- Coverage 40–50 % (the screen is the subject here), cutaways of 1.5–2.5 s, up to 4 s for one click-through that needs it; the count follows from the measured length: coverage × length ÷ average cutaway length (45 % of 60 s with 2 s cutaways is about 13).
- A window with no new recording gets the base's own frame enlarged with a push-in, or no cutaway.

## Craft rules

- The base never moves; both finals are the base's length to the frame.
- Screens keep the product's exact colors: no grade, no color match on UI.
- Demo data only; no real client names, emails or figures; notifications and personal tabs out of shot.
- Every recording shows the current version of the product as named by the speaker.
- Captions inside the safe area of each format, unchanged across the cutaways.

## Checks

- Both finals' length equals the base's to the frame; V1 and A1 unchanged.
- Every cutaway's screen matches the feature spoken in its window (a frame per cutaway beside its quoted words).
- UI text legible on a frame of the 9:16 final at 100 %.
- No real client data in any frame; every cut between words.
- The coverage sum inside 40–50 %, or the reason stated; at least 1 s of speaker between cutaways.
- Captions match the speech with the product's terms spelled as in `{{TERMS}}`; no fallback font.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with the table: window, quoted words, recording, crop, and the coverage in % per format.
