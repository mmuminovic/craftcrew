---
name: AI presenter video – same-person or no-people cutaways (9:16)
category: B-roll
description: A finished AI-presenter video needs b-roll under one strict rule: a cutaway shows the same presenter or nobody. Writes the cutaway plan and the image and video prompts for the user to generate in their own AI tool (with frames of the base as references), then, once the takes are in the folder, judges them and lays them over the base in FilmCraft, the length unchanged.
skills: broll-cutaways, video-prompts, ai-commercial, typography, social-formats
plan_first: false
generator: true
---
Plan and lay cutaways over the finished AI-presenter video `{{BASE_VIDEO}}` for `{{PRODUCT}}` by `{{BRAND}}`, in FilmCraft: each cutaway is either the product or the place with no people, or the same presenter, generated with frames of the base as references, never anyone else's hands or skin. CraftCrew makes no clip from a prompt: the user generates the stills and clips in their own AI tool from `prompts.md`, and this brief then judges the takes and places them; real product photos are used wherever they serve. Use the broll-cutaways skill for the method, video-prompts for the prompts and the takes, ai-commercial for the references and composited labels, typography and social-formats.

## Inputs

- `{{BASE_VIDEO}}` — the finished, approved AI-presenter video without burned-in captions (required). Its size, frame rate and length are read from the file.
- `{{TRANSCRIPT}}` — the narration's `.srt` (optional; default: FilmCraft's transcript).
- `{{PRODUCT}}` and `{{BRAND}}` — the product and its brand (required).
- `{{AI_TOOL}}` — the user's image and video tool and model, the same one that made the base (optional; default: as recorded with the base; else MISSING).
- `{{LANGUAGE}}` — of the speech and captions (default: detected from the base).
- `{{BODY_FONT}}` — the captions font (default: from `brand/`).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — sharp photos of the real product, the label straight on (required).
  - `generated/` — the takes, once the user has generated them, named `<window>_take<N>` (`.png` stills, `.mp4` clips).
  - `brand/` — the fonts and the packshot for compositing the label.

## Deliverables

1. `brief.md` — the filled brief, ASSUMPTION and MISSING lines.
2. `cutaways.md` — the base's measured size, frame rate and length; one row per cutaway (start, end, length, quoted words, shot, source: real photo or a generated window); the coverage sum.
3. `references/` — the frames exported from the base for the prompts: the presenter's face, the hands and sleeves, the room.
4. `prompts.md` — per generated window: the media in the order they are passed, the still prompt, the motion prompt, the avoid list, the clip length; later the takes and verdicts, as the video-prompts skill logs them.
5. `handoff.md` — what to generate, with which prompt and references, how many takes, and where to put them; and the AI-content label the post needs.
6. Once the takes are in: `{{SLUG}}_broll_<length>s_<w>x<h>.mp4` with captions burned in, a half-resolution preview, the saved FilmCraft (and, for labels, EffectCraft) project, and `review.md` with the checks below.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If the base or the product photos are missing, stop here and list what is needed.
2. Open and measure the base in FilmCraft as the broll-cutaways skill does; write its size, frame rate and length into `cutaways.md`; lock V1 and A1.
3. Get the words with their times; check three against the picture.
4. Plan every window in `cutaways.md` (below). A product close-up comes from a real photo in `product/` with a push-in wherever that works; only the rest is generated.
5. Export the reference frames into `references/`. Write `prompts.md` with the video-prompts skill for every generated window and `handoff.md`.
6. If `generated/` does not yet hold takes for every generated window, stop here: the plan, the references, the prompts and the handoff are the delivery.
7. With the takes in: judge every take frame by frame as the video-prompts skill does and log the verdicts; composite the real label from the packshot wherever it must read, as the ai-commercial skill does.
8. Place the cutaways on V2 as the broll-cutaways skill does, color matched to a frame of the base; captions last.
9. Render the preview and a frame from the middle of every cutaway; review against **Checks**, fix, render the final, write `review.md`.

## Where the cutaways go

- The hook (at least the first 2.5 s) on the presenter.
- The product's name: the product up close, no people (a real photo first).
- An action ("here is how it works"): the same presenter's hands, generated with the base's face and hands frames as references, the same clothing and room.
- A fact: the product in use with no people, or the presenter if no clean shot exists.
- The call to action on the presenter.
- Coverage 35–45 %, cutaways of 1.0–2.0 s; the count follows from the measured length: coverage × length ÷ average cutaway length (40 % of 20 s with 1.6 s cutaways is 5).

## Prompts

- References in this order: the real product photo, the presenter's face frame, the hands frame (and the room frame when it helps); each labelled in the prompt as the chosen model reads it (video-prompts reference).
- The still matches the base's look: the same room, the same light, the same phone-video texture.
- The motion prompt describes only what moves, the camera and the pace; silent; about 1 s longer than its window.
- The avoid list: other people, extra or malformed hands, warped label, changed clothing, text, watermark.
- The same tool and model as the base; 2–3 takes per window.

## Craft rules

- A person in a cutaway is the presenter of the base or nobody: same skin, sleeves, jewelry.
- The label and logo are composited from the real packshot; generated letters never stay in a frame.
- The presenter is fictional and never passed off as a customer; the whole video keeps the AI-content label.
- The base never moves; the final is the base's length to the frame.

## Checks

- The final's length equals the base's to the frame; V1 and A1 unchanged.
- Hands in every cutaway compared with the base's hands frame (skin, sleeve, jewelry); the product compared with `product/`.
- No generated letters on any frame; every label from the packshot.
- Every cut between words; the hook and the call to action on the presenter.
- The coverage sum inside 35–45 %, or the reason stated.
- Every chosen take and its verdict in `prompts.md`; captions match the speech; no fallback font.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with the table: window, quoted words, shot, source (photo or take), and the coverage in %.
