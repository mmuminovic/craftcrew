---
name: Real creator UGC ad – product cutaways (9:16 + 4:5)
category: B-roll
description: A finished UGC ad by a real creator (a face, jump cuts, their verdict) gets product close-ups, texture and use as cutaways in FilmCraft, from the creator's and the brand's real footage and product photos, every result claim kept on the creator's face; 9:16 and 4:5, the length unchanged.
skills: broll-cutaways, ugc-video, typography, social-formats
plan_first: false
---
Lay b-roll cutaways over the finished UGC ad `{{BASE_VIDEO}}` by `{{CREATOR}}` for `{{PRODUCT}}` by `{{BRAND}}`, in FilmCraft: the product up close on its name, the creator's own shots of using it, while their voice runs on; every result, the price, the verdict and the call to action stay on their face, and their words are not touched. A 9:16 and a 4:5 sequence, each exactly as long as the base. Use the broll-cutaways skill for the method, ugc-video for the ad's arc and the creator rules, typography for the captions and social-formats for the formats.

## Inputs

- `{{BASE_VIDEO}}` — the finished, approved ad in 9:16 without burned-in captions (required). Its size, frame rate and length are read from the file.
- `{{SECOND_BASE_VIDEO}}` — the same cut in 4:5, if the user has it (optional; default: the 9:16 base reframed in its own sequence, scale and position only, when the creator stays whole; otherwise the 4:5 is MISSING).
- `{{TRANSCRIPT}}` — an `.srt` of the base (optional; default: FilmCraft's transcript).
- `{{CREATOR}}` — the creator, as they are credited (required).
- `{{PRODUCT}}` and `{{BRAND}}` — the product and its brand (required).
- `{{LANGUAGE}}` — of the speech and captions (default: detected from the base).
- `{{BODY_FONT}}` — the captions font, in the creator's caption style (default: from the base's style or `brand/`).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `creator-broll/` — the creator's own b-roll (the product in hand, texture, use).
  - `brand-footage/` — the brand's footage of the product (a moving packshot, details).
  - `product/` — product photos (used as stills with a push-in when no footage fits).
  - `brand/` — the fonts.

## Deliverables

1. `brief.md` — the filled brief, ASSUMPTION and MISSING lines.
2. `cutaways.md` — the base's measured size, frame rate and length; one row per cutaway (start, end, length, quoted words, shot, source, product or context); the coverage sum; the 4:5 reframing of each.
3. `{{SLUG}}_broll_<length>s_1080x1920.mp4` and `{{SLUG}}_broll_<length>s_1080x1350.mp4`, captions burned in; `<length>` the base's length in whole seconds.
4. A half-resolution preview of each; the saved FilmCraft project with both sequences.
5. `review.md` — the checks below with their results.
6. `handoff.md` — the shots to ask the creator for next time, and the platform's paid-partnership label the post needs when it runs.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If the base is missing or only exists with burned-in captions, stop here and list what is needed.
2. Open and measure the base in FilmCraft as the broll-cutaways skill does; write its size, frame rate and length into `cutaways.md`; lock V1 and A1. Set up the 4:5 sequence and lock it.
3. Get the words with their times; check three against the picture.
4. Plan every window in `cutaways.md` along the ad's arc (below), each quoting its words.
5. Gather a clip for every window: `creator-broll/` first, then `brand-footage/`, then a photo from `product/` with a push-in; check lengths.
6. Place the cutaways on V2 of both sequences as the skill does, color matched to the creator's phone look, not graded cinematic; reframe each for 4:5.
7. Captions last, in the creator's style, over the cutaways.
8. Render both previews and a frame from the middle of every cutaway; review against **Checks**, fix, render the finals, write `review.md` and `handoff.md`.

## Where the cutaways go

- The hook (at least the first 3 s) on the face.
- The problem: the creator's own shot of it, or no cutaway; never someone else's skin, home or body.
- The product's name: the product up close, label toward the camera.
- The words that describe using it: the creator's own footage of using it.
- Every result and experience ("it feels…", "after a week…"), the price, a code, the verdict and the call to action on the face.
- Coverage 40–50 %, cutaways of 1.0–2.0 s, about two product shots for every three context shots; the count follows from the measured length: coverage × length ÷ average cutaway length (45 % of 30 s with 1.5 s cutaways is 9).

## Craft rules

- The creator's words, order and verdict stay exactly as approved; the final is the base's length to the frame.
- The only person in a cutaway is the creator, or nobody; no stock and nothing generated for the product.
- The label and logo are the real product's, from footage or photos, never redrawn.
- Captions inside the safe band of the skill social-formats, unchanged across the cutaways.

## Checks

- Both finals' length equals the base's to the frame; V1 and A1 unchanged.
- Every result claim, the price, the verdict and the call to action on the face (frames at each).
- Every cut between words; every row quotes its words; product to context shots near 2 : 3.
- Every cutaway traced to `creator-broll/`, `brand-footage/` or `product/`; no other person in any cutaway.
- The coverage sum inside 40–50 %, or the reason stated; at least 1 s of face between cutaways.
- Captions match the speech; no fallback font.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with the table: window, quoted words, shot, source, and the coverage in % per format.
