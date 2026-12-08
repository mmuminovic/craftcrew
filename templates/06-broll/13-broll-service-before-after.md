---
name: Service owner talking head – real before/after cutaways (9:16 + 4:5)
category: B-roll
description: The owner of a service with a visible result (grooming, hair, cleaning, detailing, tailoring, repairs) talks to camera; lays only real, consented, unretouched before/after pairs and work footage from the business's own jobs as cutaways in FilmCraft, prices and contact on the face; 9:16 and 4:5, the length unchanged.
skills: broll-cutaways, typography, social-formats
plan_first: false
---
Lay cutaways of real results over the finished video `{{BASE_VIDEO}}`, in which `{{SPEAKER}}`, the owner of `{{BRAND}}`, talks about `{{PRODUCT}}`, in FilmCraft: the before state when it is described, the work when it is named, the after of the same job from the same angle, all from the business's own jobs with the client's consent, while the owner's voice runs on; prices, hours and contact stay on the face. Two sequences, 9:16 and 4:5, each exactly as long as the base. Use the broll-cutaways skill for the method, typography for the captions and labels and social-formats for the formats.

## Inputs

- `{{BASE_VIDEO}}` — the finished, approved video in 9:16 without burned-in captions (required). Its size, frame rate and length are read from the file.
- `{{SECOND_BASE_VIDEO}}` — the same cut in 4:5 (optional; default: the 9:16 base reframed in its own sequence, scale and position only, when the owner stays whole; otherwise the 4:5 is MISSING).
- `{{TRANSCRIPT}}` — an `.srt` of the base (optional; default: FilmCraft's transcript).
- `{{SPEAKER}}` — the owner (required).
- `{{BRAND}}` and `{{PRODUCT}}` — the business and its service (required).
- `{{LANGUAGE}}` — of the speech, captions and labels (default: detected from the base).
- `{{BODY_FONT}}` — the captions and labels font (default: from `brand/`).
- `{{SLUG}}` — the short name every file starts with (default: from the business).
- Material in `{{MATERIAL_FOLDER}}`:
  - `results/` — before/after pairs of real jobs, each pair from the same angle, with `results/jobs.txt` naming, per pair, the job, the date and the client's consent (required).
  - `work/` — footage of the work being done, by the owner or the staff.
  - `place/` — footage of the business's own space and tools.
  - `facts.md` — services, prices, hours, address and contact exactly as they must read.
  - `brand/` — the fonts and the logo.

## Deliverables

1. `brief.md` — the filled brief, ASSUMPTION and MISSING lines.
2. `cutaways.md` — the base's measured size, frame rate and length; one row per cutaway (start, end, length, quoted words, shot, file, the job and its consent); the coverage sum.
3. `{{SLUG}}_broll_<length>s_1080x1920.mp4` and `{{SLUG}}_broll_<length>s_1080x1350.mp4`, captions burned in; `<length>` the base's length in whole seconds.
4. A half-resolution preview of each; the saved FilmCraft project.
5. `review.md` — the checks below with their results.
6. `handoff.md` — how to shoot every job before and after from the same spot and height, and any pair whose consent is missing.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If the base or `results/` with consents is missing, stop here and list what is needed.
2. Open and measure the base in FilmCraft as the broll-cutaways skill does; write its size, frame rate and length into `cutaways.md`; lock V1 and A1 (and the 4:5 sequence).
3. Get the words with their times; check three against the picture.
4. Plan every window in `cutaways.md` (below), each quoting its words.
5. Align every pair (the same scale and position, so the cut from before to after shows only the change); check lengths.
6. Place the cutaways on V2 as the skill does, the same grade on before and after; reframe each for 4:5; captions and the price labels from `facts.md` last.
7. Render the previews and a frame from the middle of every cutaway; review against **Checks**, fix, render the finals, write `review.md` and `handoff.md`.

## Where the cutaways go

- The hook on the face.
- The before state described: the before of a pair, 1.0–1.5 s.
- The work named: footage from `work/`, 1.5–2.0 s; only the owner or the staff in shot.
- "And here is the result": a pair window, the before then the after of the same job on the same framing, a straight cut in the middle, 2.5–3.0 s in all. This is the one place two shots run without the face between them; count the pair as one window.
- Prices, hours and contact on the face, with the label from `facts.md`; the last sentence on the face.
- Coverage 35–45 %, single cutaways of 1.0–2.0 s and pair windows of 2.5–3.0 s; the count follows from the measured length: coverage × length ÷ average window length (40 % of 35 s with 2 s windows is 7).

## Craft rules

- Only this business's real jobs, with the client's consent; nothing generated, no stock, no premises or tools that are not the business's own.
- Before and after unretouched and graded the same; a pair with a different angle is not a pair.
- Clients appear only as their consent allows; the people working are the owner and the staff.
- The base never moves; each final is the base's length to the frame.
- Captions and labels inside the safe area of each format, unchanged across the cutaways.

## Checks

- Each final's length equals the base's to the frame; V1 and A1 unchanged.
- Every pair is the same job and the same angle (fixed marks line up) and is traced to `results/jobs.txt` with its consent.
- The same grade on both halves of every pair; no retouching.
- Every price and contact compared with `facts.md` and on the face.
- Every cut between words; the coverage sum inside 35–45 %, or the reason stated; no fallback font.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with the table: window, quoted words, shot, file, job, and the coverage in %.
