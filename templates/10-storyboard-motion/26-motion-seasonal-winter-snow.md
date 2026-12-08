---
name: Seasonal: snow and winter warmth
category: Storyboard & motion
description: Writes the start-frame and motion prompts for the product on a warm windowsill while snow falls outside (5–6 s), for winter promotions, gift guides or a winter collection, with no third-party holiday characters, for each of the user's video models, in prompts.md with a handoff. The user generates the frame and clips in their own AI image and video tools; takes already in the folder are reviewed.
skills: video-prompts, product-scenes, ai-commercial
plan_first: false
generator: true
---
Write the prompts for a `{{LENGTH}}` winter shot of `{{PRODUCT}}`: a cosy dusk start frame with the product on a windowsill, warm inside and snow outside, then an image-to-video prompt in which the snow falls and the camera eases in, written for every model in `{{VIDEO_MODEL}}`. Use the video-prompts skill (its `reference.md` for each model's shape), product-scenes for the set and ai-commercial for replacing a swimming label in the edit.

## Inputs

- `{{PRODUCT}}` — the product as one exact noun phrase (its name and what it is), written once and used identically in every prompt (required).
- `{{OCCASION}}` — the winter occasion or season the campaign is for, in the words the user and their audience use (optional; default: the winter season, no named holiday).
- `{{MARKET}}` — where it runs (optional; it decides whether snow and winter fit the season there at all).
- `{{PROPS}}` — what stands beside the product (optional; default: a mug of something warm and a folded knitted blanket).
- `{{VIDEO_MODEL}}` — the AI video tool and model(s) the user generates with, name and version (required; without it, write the neutral shape and mark the model MISSING).
- `{{IMAGE_TOOL}}` — the AI image tool for the start frame (optional; default: any tool that takes a reference image).
- `{{LENGTH}}` — 5 or 6 s (default 6 s).
- `{{ASPECT_RATIO}}` — 9:16 or 4:5 (default 9:16); a setting in the tool, never prompt text.
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — a sharp photo of the real product, the label readable (required: Image 1).
  - `occasion.md` — for a named occasion: its name in the community's own terms and its dates from an official source the user gives (optional).
  - `frames/` — an approved start frame, if the user already has one (then no start-frame prompt is written).
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the user's takes, when there already are some.

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for each choice, MISSING for each gap.
2. `prompts.md` — the start-frame prompt with its media; the motion prompt for each model in `{{VIDEO_MODEL}}`; the avoid list; tool, model, settings and media order; takes A–C and the one thing each changes.
3. `handoff.md` — generate the start frame in `{{IMAGE_TOOL}}` with Image 1 and the prompt; approve it only when the label is intact, the snow is outside and no holiday character or symbol has crept in; put it in `frames/`; then 2–3 takes per model from that frame, named `{{SLUG}}_winter_<model>_take-a.mp4` …, into `assets/takes/`.
4. `review.md` — only when takes are already in `assets/takes/`: frames every 0.5 s, the verdict per take in one line, the chosen take and why.

## Work plan

1. Read the material. Write `brief.md`. If the product photo is missing, stop and list what is needed: never a stock or generated product in its place. When `{{MARKET}}` has no snow in the season of `{{OCCASION}}`, `brief.md` says so before any prompt is written.
2. Read the video-prompts skill and, for each model in `{{VIDEO_MODEL}}`, its section of `skills/video-prompts/reference.md`.
3. Fill the start-frame prompt below (skip it when `frames/` holds an approved frame).
4. Fill the neutral motion prompt below for `{{LENGTH}}`, then write the result once per model in that model's shape: the same beats, camera and closing block; only the layout and tags change.
5. Write the avoid list, the take plan and `handoff.md`.
6. If takes are in `assets/takes/`: import them into FilmCraft (`file.import` with `paths`, then `timeline.place`), export a frame every 0.5 s (`file.exportFrame`), judge motion first and look second against **Checks**, choose one take, write `review.md`. Check the commands with `app_commands` first.
7. Review the prompts against **Checks** and fix them.

## Start frame

```text
Cosy interior photograph at dusk: {{PRODUCT}} from Image 1 on a wooden windowsill, {{PROPS}} beside it, warm lamp light from inside on the right. Through the window behind, a blue winter evening with snow-covered rooftops and softly falling snowflakes, slightly out of focus. Warm inside, cool outside. The product exactly as in Image 1. No text, no logos except the product's own printed label, no characters or holiday symbols.
```

## Motion prompt

Neutral shape for 6 s; for 5 s the beats are 0.0–2.5 and 2.5–5.0 s.

```text
Look: warm lamp light against blue winter dusk; a slow push-in.
Clip: snow falls outside the window while the camera eases toward the product on the sill.
Beat 1 (0.0–3.0 s): the camera is already pushing in slowly; large, soft snowflakes drift down outside the glass while the lamp light glows steadily on the sill.
Beat 2 (3.0–6.0 s): the push-in ends on a medium close-up of the product as the snowfall thickens slightly.
Audio: muffled winter quiet, the faint tick of a radiator. No music, no speech.
Snow stays outside the window; the product keeps its exact shape and printed label. The window glass shows no reflection of anyone. No on-screen text, captions, logo or watermark.
```

## Avoid

For a negative field, where the tool has one; otherwise the closing block above already states the clean result.

```text
snow inside the room, reflections of people in the glass, product changing, props multiplying, text, watermark, holiday characters
```

## Craft rules

- No characters, mascots, symbols or campaign names of other brands, and no trademarked holiday figures.
- A named occasion is used in the community's own terms, with its dates from the official source in `occasion.md`; no sacred symbol is generated.
- Offer text, prices and dates are never in the clip: they are set in the edit, only from the user's own terms.
- The same set without snow, with other props, makes another season from the same locks.
- Only what moves goes into the motion prompt; the start frame is not described again.
- Two beats of 2–3 s, the first already underway, adding up to `{{LENGTH}}`; one camera move for the whole clip.
- No text, logo or subtitles in the clip; the label is never generated. A label that swims is replaced by the real packshot in the edit.
- One tool and one model for the whole video; 2–3 takes, one change between takes (the verb, the move, the length).

## Checks

- Prompts: the beats add up to `{{LENGTH}}`; one moving verb and at most one camera move per beat; `{{PRODUCT}}` written identically everywhere; no aspect ratio in any prompt text; the closing block on every prompt; every model's version has the same beats and camera move.
- Takes (in `review.md`): the snow staying outside the window; the product keeping its shape and label; no reflection of anyone in the glass, no props multiplying; no holiday characters, third-party symbols, text or watermark.
