---
name: Parent review of a children's product – safety on the face (9:16)
category: B-roll
description: A parent's review of a children's product (a stroller, a car seat, a toy) gets cutaways in FilmCraft from the parent's own consented footage and the brand's official footage; children only from the parent's material, never stock or generated, and the safety data on the face and as text from the product's label; the length unchanged.
skills: broll-cutaways, typography, social-formats
plan_first: false
---
Lay cutaways over the finished parent review `{{BASE_VIDEO}}`, in which `{{SPEAKER}}` reviews `{{PRODUCT}}` by `{{BRAND}}`, in FilmCraft: the feature they name shown as they describe it, from their own footage or the brand's official footage, while their voice runs on; their verdict and every safety fact stay on their face, the safety data also as text exactly as on the product's label. The base and the length stay as they are. Use the broll-cutaways skill for the method, typography for the captions and labels and social-formats for the safe band.

## Inputs

- `{{BASE_VIDEO}}` — the finished review, approved by the parent, without burned-in captions (required). Its size, frame rate and length are read from the file.
- `{{TRANSCRIPT}}` — an `.srt` of the base (optional; default: FilmCraft's transcript).
- `{{SPEAKER}}` — the parent, named as they agreed (required).
- `{{PRODUCT}}` and `{{BRAND}}` — the product and its maker (required).
- `{{LANGUAGE}}` — of the speech, captions and labels (default: detected from the base).
- `{{BODY_FONT}}` — the captions and labels font (default: from `brand/`).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `parent-broll/` — the parent's footage of the product in use, with `parent-broll/consents.txt` naming, per file, the parent's consent for any child who appears.
  - `brand-footage/` — the brand's official footage (folding, details, features).
  - `label/` — a sharp photo of the product's label with its safety data (certification, age range, weight limit) (required when the review mentions safety).
  - `brand/` — the fonts.

## Deliverables

1. `brief.md` — the filled brief, ASSUMPTION and MISSING lines.
2. `cutaways.md` — the base's measured size, frame rate and length; one row per cutaway (start, end, length, quoted words, shot, file, consent for any child); the coverage sum.
3. `{{SLUG}}_broll_<length>s_<w>x<h>.mp4` with captions and safety labels burned in; `<length>` the base's length in whole seconds.
4. A half-resolution preview; the saved FilmCraft project.
5. `review.md` — the checks below with their results.
6. `handoff.md` — footage worth asking the brand or the parent for, and any child shot whose consent is missing.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If the base is missing, or the review mentions safety and `label/` is missing, stop here and list what is needed.
2. Open and measure the base in FilmCraft as the broll-cutaways skill does; write its size, frame rate and length into `cutaways.md`; lock V1 and A1.
3. Get the words with their times; check three against the picture.
4. Plan every window in `cutaways.md` (below), each quoting its words.
5. Pick a clip for every window: `parent-broll/` (only files whose child consent is recorded), then `brand-footage/`; check lengths.
6. Place the cutaways on V2 as the skill does; add the safety labels from `label/` on the face where safety is said; captions last.
7. Render the preview and a frame from the middle of every cutaway; review against **Checks**, fix, render the final, write `review.md` and `handoff.md`.

## Where the cutaways go

- The hook on the face.
- A feature demonstrated ("folds with one hand"): the official or the parent's footage of exactly that, up to 2.5 s; the verdict on it ("that matters most to us") back on the face.
- Details named (a basket, a brake, the wheels): details from the brand's footage.
- Everyday use (a walk, the car): the parent's footage, a child only from a consented file.
- Safety (certification, age range, weight limit) on the face, with the text exactly as on the label.
- Coverage 35–45 %, cutaways of 1.5–2.5 s; the count follows from the measured length: coverage × length ÷ average cutaway length (40 % of 50 s with 2 s cutaways is 10).

## Craft rules

- Children only from the parent's own footage with consent recorded per file, preferably without a recognizable face; never stock or generated children or children's hands.
- A cutaway shows a feature exactly as the parent describes it; no official shot that shows more than they claim.
- Safety data only from `label/`, never paraphrased; no safety claim the label does not make.
- Nothing generated; no stock.
- The base never moves; the final is the base's length to the frame.
- Captions and labels inside the safe band of the skill social-formats, unchanged across the cutaways.

## Checks

- The final's length equals the base's to the frame; V1 and A1 unchanged.
- Every shot with a child traced to a file and a consent in `parent-broll/consents.txt`.
- Every safety label compared with the photo in `label/`; every safety fact said is on the face.
- Every demonstrated feature matches the parent's words (each row's shot beside its quote).
- Every cut between words; the coverage sum inside 35–45 %, or the reason stated; no fallback font.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with the table: window, quoted words, shot, file, consent, and the coverage in %.
