---
name: Step-by-step tutorial – close-up steps over the face (9:16)
category: B-roll
description: A recipe, DIY, craft, makeup or skincare tutorial where a person talks to camera and filmed the steps separately: lays every step as a close-up cutaway in the spoken order in FilmCraft, with step numbers and the spoken quantities on screen, so it can be followed with the sound off; the length unchanged.
skills: broll-cutaways, typography, social-formats
plan_first: false
---
Lay the steps over the finished tutorial `{{BASE_VIDEO}}`, in which `{{SPEAKER}}` shows how to make `{{TOPIC}}`, in FilmCraft: every ingredient, material and action named becomes a close-up of exactly that, in the order it is said, with step numbers and the spoken quantities as text, while the voice runs on; the tips and the "why" stay on the face. The length stays the base's to the frame. Use the broll-cutaways skill for the method, typography for the labels and captions and social-formats for the safe band.

## Inputs

- `{{BASE_VIDEO}}` — the finished, approved talk to camera without burned-in captions (required). Its size, frame rate and length are read from the file.
- `{{TRANSCRIPT}}` — an `.srt` of the base (optional; default: FilmCraft's transcript).
- `{{SPEAKER}}` — the person teaching (required).
- `{{TOPIC}}` — what is made or done (required).
- `{{LANGUAGE}}` — of the speech, labels and captions (default: detected from the base).
- `{{HEADLINE_FONT}}` (step numbers), `{{BODY_FONT}}` (labels and captions) — from `brand/`.
- `{{SLUG}}` — the short name every file starts with (default: from the topic).
- Material in `{{MATERIAL_FOLDER}}`:
  - `steps/` — one clip per step, filmed from above or close, numbered in the spoken order, each longer than its window (8–15 s), ideally 4K so a 9:16 crop stays sharp (required).
  - `result/` — the finished result (required).
  - `brand/` — the fonts.

## Deliverables

1. `brief.md` — the filled brief, ASSUMPTION and MISSING lines.
2. `cutaways.md` — the base's measured size, frame rate and length; the steps in spoken order; one row per cutaway (start, end, length, quoted words, step, clip and in-point, the label on screen); the coverage sum.
3. `{{SLUG}}_broll_<length>s_<w>x<h>.mp4` with captions, step numbers and quantity labels burned in; `<length>` the base's length in whole seconds.
4. A half-resolution preview; the saved FilmCraft project.
5. `review.md` — the checks below with their results.
6. `handoff.md` — the steps that had no clip and how to film them next time.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If the base, `steps/` or `result/` is missing, stop here and list what is needed.
2. Open and measure the base in FilmCraft as the broll-cutaways skill does; write its size, frame rate and length into `cutaways.md`; lock V1 and A1.
3. Get the words with their times; list every ingredient, material, quantity and action in the order spoken.
4. Plan every window in `cutaways.md` (below), each quoting its words; set each clip's in-point on the moment of the action (the pour, the cut, the stroke).
5. Place the cutaways on V2 as the skill does, each reframed for 9:16 on the hands and the material.
6. Add the step numbers and the quantity labels, then the captions, all inside the safe band.
7. Render the preview and a frame from the middle of every cutaway; review against **Checks**, fix, render the final, write `review.md` and `handoff.md`.

## Where the cutaways go

- The hook (at least the first 3 s) on the face, which may hold the finished result.
- Every ingredient or material named: the shot of it being added, from the moment it is named; the spoken quantity as a label, word for word as said.
- Every action named: the shot of that action.
- Tips, warnings and the "why" on the face.
- The end: the finished result for about 2 s, then the face for the last sentence.
- Coverage 45–50 % (the demonstration is the content), cutaways of 1.5–2.5 s; the count follows from the measured length: coverage × length ÷ average cutaway length (48 % of 60 s with 2.4 s cutaways is 12).

## Craft rules

- The order of the shots is the order of the words: a cutaway never skips or swaps a step.
- A clip shorter than its window gives a shorter window; never slow motion, a loop or a freeze to fill.
- Step numbers ("1"–"n") in one style, in the same place, inside the safe band of the skill social-formats; quantities exactly as spoken, units as said.
- Only the speaker's own footage; nothing stock, nothing generated.
- Safety warnings the speaker gives (heat, sharp tools, allergens, skin tests) stay on the face and in the captions; none added or dropped.
- The base never moves; the final is the base's length to the frame.

## Checks

- The final's length equals the base's to the frame; V1 and A1 unchanged.
- Every ingredient, material and action named has its shot when it is named (the list from step 3 ticked off in `cutaways.md`).
- The shots' order matches the spoken order; every quantity label matches the transcript.
- Muted, the steps can be followed from the picture and the labels alone (frames from every step side by side).
- Every cut between words; the coverage sum inside 45–50 %, or the reason stated.
- Captions match the speech; no fallback font; labels readable at phone size.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with the table: window, quoted words, step, clip, label, and the coverage in %.
