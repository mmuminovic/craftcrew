---
name: Liquid pour / splash
category: Storyboard & motion
description: Writes the start-frame and motion prompts for a backlit pour that ends in a small splash, for drinks, oils, cosmetics or sauces (4–6 s), for each of the user's video models, in prompts.md with a handoff. The user generates the frame and clips in their own AI image and video tools; takes already in the folder are reviewed.
skills: video-prompts, ai-commercial, product-scenes
plan_first: false
generator: true
---
Write the prompts for a `{{LENGTH}}` pour of `{{LIQUID}}` from `{{PRODUCT}}` into a `{{VESSEL}}`: a backlit start frame with the stream already flowing, then an image-to-video prompt in which the level rises and the pour ends in a small splash, written for every model in `{{VIDEO_MODEL}}`. Use the video-prompts skill (its `reference.md` for each model's shape), product-scenes for the set and ai-commercial for replacing a warped label in the edit.

## Inputs

- `{{PRODUCT}}` — the product as one exact noun phrase (its name and what it is), written once and used identically in every prompt (required).
- `{{LIQUID}}` — what flows, with its real color and texture, as the product really is (required).
- `{{VESSEL}}` — what it pours into: a glass, a bowl, a dish (optional; default: a clear glass).
- `{{SURFACE}}` and `{{BACKGROUND_COLOR}}` — the counter and the backdrop (optional; default: dark stone and a dark tone that lets the backlight glow).
- `{{VIDEO_MODEL}}` — the AI video tool and model(s) the user generates with, name and version (required; without it, write the neutral shape and mark the model MISSING).
- `{{IMAGE_TOOL}}` — the AI image tool for the start frame (optional; default: any tool that takes a reference image).
- `{{LENGTH}}` — 4, 5 or 6 s (default 5 s).
- `{{ASPECT_RATIO}}` — 9:16 or 16:9 (default 9:16); a setting in the tool, never prompt text.
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — a sharp photo of the real bottle or container, the label readable (required: Image 1); a photo of the real liquid poured, if there is one (Image 2).
  - `frames/` — an approved start frame, if the user already has one (then no start-frame prompt is written).
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the user's takes, when there already are some.

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for each choice, MISSING for each gap.
2. `prompts.md` — the start-frame prompt with its media; the motion prompt for each model in `{{VIDEO_MODEL}}`; the avoid list; tool, model, settings and media order; takes A–C and the one thing each changes.
3. `handoff.md` — generate the start frame in `{{IMAGE_TOOL}}` with Image 1 and the prompt; approve it only when the bottle and the liquid's color match the product; put it in `frames/`; then 2–3 takes per model from that frame, named `{{SLUG}}_pour_<model>_take-a.mp4` …, into `assets/takes/`.
4. `review.md` — only when takes are already in `assets/takes/`: frames every 0.5 s, the verdict per take in one line, the chosen take and why.

## Work plan

1. Read the material. Write `brief.md`. If the product photo is missing, stop and list what is needed: never a stock or generated product in its place.
2. Read the video-prompts skill and, for each model in `{{VIDEO_MODEL}}`, its section of `skills/video-prompts/reference.md`.
3. Fill the start-frame prompt below (skip it when `frames/` holds an approved frame).
4. Fill the neutral motion prompt below for `{{LENGTH}}`, then write the result once per model in that model's shape: the same beats, camera and closing block; only the layout and tags change.
5. Write the avoid list, the take plan and `handoff.md`.
6. If takes are in `assets/takes/`: import them into FilmCraft (`file.import` with `paths`, then `timeline.place`), export a frame every 0.5 s (`file.exportFrame`), judge motion first and look second against **Checks**, choose one take, write `review.md`. Check the commands with `app_commands` first.
7. Review the prompts against **Checks** and fix them.

## Start frame

```text
Commercial photograph: {{PRODUCT}} from Image 1 held at a pouring angle above a {{VESSEL}} on a {{SURFACE}} counter, a smooth stream of {{LIQUID}} already flowing from it into the half-filled {{VESSEL}}. Side view at vessel height, 100 mm lens look, dark {{BACKGROUND_COLOR}} background, strong backlight through the liquid making it glow. The bottle exactly as in Image 1, partly out of frame at the top. No text or logo except the bottle's own printed label.
```

## Motion prompt

Neutral shape for 5 s; for 4 s the beats are 0.0–2.0 and 2.0–4.0 s, for 6 s 0.0–3.0 and 3.0–6.0 s.

```text
Look: backlit, glowing liquid, crisp detail; a locked-off camera with a very slight drift.
Clip: the liquid keeps pouring into the {{VESSEL}} until it is nearly full and a few droplets splash up.
Beat 1 (0.0–2.5 s): the stream is already flowing in one smooth, unbroken column; the level rises steadily, small bubbles swirling up through it.
Beat 2 (2.5–5.0 s): the pour thins and stops; the surface ripples and a crown of small droplets jumps up and falls back, catching the backlight.
Audio: the gentle pour and splash of liquid into the {{VESSEL}}, quiet room tone. No music, no speech.
The liquid behaves with real weight and stays the same color; the {{VESSEL}} keeps its exact shape with clean reflections. The bottle's position holds steady. No on-screen text, captions, logo or watermark.
```

## Avoid

For a negative field, where the tool has one; otherwise the closing block above already states the clean result.

```text
liquid flowing upward, vessel morphing, extra glasses, broken stream, color shift in the liquid, bottle warping, label distortion, text, watermark
```

## Craft rules

- The shot opens with the liquid already flowing: the model cannot open a cap. An opening, when wanted, is the user's real footage.
- The label warps while pouring: frame the bottle partly out of shot and let the real packshot carry the label in the next shot.
- The liquid is the product's real liquid in its real color and thickness; never a more appetising one.
- A slow-motion look ("slow motion, high frame rate look") only when the model's section in `reference.md` or the tool's guide says it supports it.
- Only what moves goes into the motion prompt; the start frame is not described again.
- Two beats of 2–3 s, the first already underway, adding up to `{{LENGTH}}`; one camera move for the whole clip.
- No text, logo or subtitles in the clip; the label is never generated. A label that swims is replaced by the real packshot in the edit.
- One tool and one model for the whole video; 2–3 takes, one change between takes (the verb, the move, the length).

## Checks

- Prompts: the beats add up to `{{LENGTH}}`; one moving verb and at most one camera move per beat; `{{PRODUCT}}` written identically everywhere; no aspect ratio in any prompt text; the closing block on every prompt; every model's version has the same beats and camera move.
- Takes (in `review.md`): the stream is one smooth, unbroken column with real weight and nothing flows upward; the liquid keeps its color and the splash rises and falls back naturally; the vessel keeps its shape with clean reflections and there are no extra vessels; the bottle holds its position, does not warp and the label is not distorted (or the bottle is partly out of shot); no text or watermark.
