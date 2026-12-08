---
name: One base, three b-roll densities – A/B/C test (9:16)
category: B-roll
description: A finished talking-head ad for any business becomes three versions of the same length in FilmCraft that differ only in their cutaways (calm, standard, fast), each its own file with its hypothesis in variants.csv, to test how much b-roll helps; the base, captions and length identical in all three.
skills: broll-cutaways, ad-variants, creative-review, typography, social-formats
plan_first: false
---
Make three versions of the finished talking-head ad `{{BASE_VIDEO}}`, in which `{{SPEAKER}}` presents `{{PRODUCT}}` by `{{BRAND}}`, in FilmCraft, differing only in the cutaways on V2: A calm (little coverage), B standard, C fast (B's coverage in twice as many, shorter cutaways). A against B tests how much b-roll; B against C tests the rhythm. The base, the captions and the length are identical in all three. Use the broll-cutaways skill for the method, ad-variants for the naming and `variants.csv`, creative-review on version B, typography and social-formats.

## Inputs

- `{{BASE_VIDEO}}` — the finished, approved ad without burned-in captions (required). Its size, frame rate and length are read from the file.
- `{{TRANSCRIPT}}` — an `.srt` of the base (optional; default: FilmCraft's transcript).
- `{{SPEAKER}}` — the person speaking (required).
- `{{PRODUCT}}` and `{{BRAND}}` — what is advertised and the business (required).
- `{{LANGUAGE}}` — of the speech and captions (default: detected from the base).
- `{{BODY_FONT}}` — the captions font (default: from `brand/`).
- `{{SLUG}}` — the short name every file starts with (default: from the business).
- Material in `{{MATERIAL_FOLDER}}`:
  - `broll/` — the business's own footage (the product, the place, details, people from behind or with consent in `broll/consents.txt`) (required).
  - `brand/` — the fonts.

## Deliverables

1. `brief.md` — the filled brief, ASSUMPTION and MISSING lines.
2. `cutaways.md` — the base's measured size, frame rate and length; one shared table of every possible window (start, end, quoted words, shot, file) with an A, B and C column marking which version uses it and at what length; each version's count, coverage and average length.
3. `{{SLUG}}_broll_<length>s_A_<w>x<h>.mp4`, `…_B_…` and `…_C_…`, captions burned in; `<length>` the base's length in whole seconds.
4. A half-resolution preview of each; `SOURCES.md` for any stock clip with its license; the saved FilmCraft project with three sequences.
5. `variants.csv` — version, file, cutaways, coverage %, average length, the one thing changed, hypothesis (as the ad-variants skill writes it).
6. `review-<file>.md` for version B from the creative-review skill; `review.md` with the checks below and which version to run first and why.
7. `handoff.md` — how to run the test fairly (the same budget, audience, placement and dates for the three; nothing else changed); running and reading it is the user's.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If the base or `broll/` is missing, stop here and list what is needed.
2. Open and measure the base in FilmCraft as the broll-cutaways skill does; write its size, frame rate and length into `cutaways.md`; lock V1 and A1.
3. Get the words with their times; check three against the picture.
4. Write every possible window into the shared table (below), then the three selections; check each version's coverage and the feasibility of C.
5. Build one sequence per version with the same locked base, the cutaways of that selection on V2 as the skill does, and the same caption track.
6. Render the previews and a frame from the middle of every cutaway; review against **Checks**, run creative-review on B, fix, render the finals, write `variants.csv`, `review.md` and `handoff.md`.

## Versions

- **In all three:** the hook (at least the first 3 s), every claim and the offer, and the call to action on the face; at least 1 s of face between two cutaways; every cut between words.
- **A, calm:** coverage 15–25 %, cutaways of 1.5–2.0 s, only on the strongest nouns (the product up close, the offer's object). The face dominates.
- **B, standard:** coverage 35–45 %, cutaways of 1.0–2.0 s, along the arc problem → product up close → product in use → result, about two product shots for every three context shots.
- **C, fast:** B's coverage within 5 points, in cutaways of 0.8–1.2 s, so about twice B's count; a 110 % punch-in on the face between them; never under 0.7 s.
- **Counts** follow from the measured length: coverage × length ÷ average cutaway length (for 30 s: A at 20 % with 1.75 s is 3–4, B at 40 % with 1.5 s is 8, C at 40 % with 1.0 s is 12).
- **Feasibility of C:** with 1 s of face between cutaways of 1.0 s, at most half the time between the hook (3 s) and the last beat (2 s) can be covered, so C matches a B of coverage c only when c ≤ 0.5 × (length − 5 s) ÷ length (40 % needs a base of at least 25 s). A shorter base gets C's maximum, and `review.md` says so.

## Craft rules

- One variable per comparison: the base, captions, audio and length are the same; only V2 changes.
- The same clip in the same window has the same in-point in every version that uses it.
- People in cutaways are the speaker, nobody, or people listed in `broll/consents.txt`; stock only for general shots with its license, never for the product; nothing generated.
- Captions inside the safe band of the skill social-formats, unchanged across the cutaways and identical in the three files.

## Checks

- All three finals' length equals the base's to the frame; V1, A1 and the caption track identical in the three sequences.
- Each version's coverage and average length computed in `cutaways.md` and inside its range (C within 5 points of B, or its maximum with the reason).
- The hook, claims, offer and call to action on the face in all three (frames at each).
- Every cut between words; at least 1 s of face between cutaways in every version.
- No fallback font; every stock clip in `SOURCES.md`.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with the table: version, file, cutaways, coverage %, average length, and the recommendation.
