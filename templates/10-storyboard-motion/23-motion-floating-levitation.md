---
name: Floating / levitation
category: Storyboard & motion
description: Writes the start-frame and motion prompts for the product floating with its real ingredients or parts around it, drifting gently as the camera eases in (4–5 s), for each of the user's video models, in prompts.md with a handoff. The user generates the frame and clips in their own AI image and video tools; takes already in the folder are reviewed.
skills: video-prompts, product-scenes
plan_first: false
generator: true
---
Write the prompts for a `{{LENGTH}}` floating shot of `{{PRODUCT}}` with `{{INGREDIENTS}}` around it: a bright, high-key start frame with everything hanging in the air at different depths, then an image-to-video prompt in which they drift gently while the camera eases in, written for every model in `{{VIDEO_MODEL}}`. Use the video-prompts skill (its `reference.md` for each model's shape) and product-scenes for the set.

## Inputs

- `{{PRODUCT}}` — the product as one exact noun phrase (its name and what it is), written once and used identically in every prompt (required).
- `{{INGREDIENTS}}` — the product's real ingredients or parts, with their count (required; from the material: only what is really in it, three pieces by default).
- `{{SURFACE_COLOR}}` and `{{BACKGROUND_COLOR}}` — the surface far below and the backdrop (optional; default: light pastel tones that suit the product).
- `{{VIDEO_MODEL}}` — the AI video tool and model(s) the user generates with, name and version (required; without it, write the neutral shape and mark the model MISSING).
- `{{IMAGE_TOOL}}` — the AI image tool for the start frame (optional; default: any tool that takes a reference image).
- `{{LENGTH}}` — 4 or 5 s (default 5 s).
- `{{ASPECT_RATIO}}` — 9:16 or 1:1 (default 9:16); a setting in the tool, never prompt text.
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — a sharp photo of the real product, the label readable (required: Image 1).
  - `proof.txt` or the pack — the list of real ingredients or parts, with its source (required for `{{INGREDIENTS}}`).
  - `frames/` — an approved start frame, if the user already has one (then no start-frame prompt is written).
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the user's takes, when there already are some.

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for each choice, MISSING for each gap.
2. `prompts.md` — the start-frame prompt with its media; the motion prompt for each model in `{{VIDEO_MODEL}}`; the avoid list; tool, model, settings and media order; takes A–C and the one thing each changes.
3. `handoff.md` — generate the start frame in `{{IMAGE_TOOL}}` with Image 1 and the prompt; approve it only when the ingredients are the real ones, in the stated count, and the label is intact; put it in `frames/`; then 2–3 takes per model from that frame, named `{{SLUG}}_floating_<model>_take-a.mp4` …, into `assets/takes/`.
4. `review.md` — only when takes are already in `assets/takes/`: frames every 0.5 s, the verdict per take in one line, the chosen take and why.

## Work plan

1. Read the material. Write `brief.md`. If the product photo is missing, stop and list what is needed: never a stock or generated product in its place. Without a source for the ingredients, the product floats alone.
2. Read the video-prompts skill and, for each model in `{{VIDEO_MODEL}}`, its section of `skills/video-prompts/reference.md`.
3. Fill the start-frame prompt below (skip it when `frames/` holds an approved frame).
4. Fill the neutral motion prompt below for `{{LENGTH}}`, then write the result once per model in that model's shape: the same beats, camera and closing block; only the layout and tags change.
5. Write the avoid list, the take plan and `handoff.md`.
6. If takes are in `assets/takes/`: import them into FilmCraft (`file.import` with `paths`, then `timeline.place`), export a frame every 0.5 s (`file.exportFrame`), judge motion first and look second against **Checks**, choose one take, write `review.md`. Check the commands with `app_commands` first.
7. Review the prompts against **Checks** and fix them.

## Start frame

```text
Product photograph of {{PRODUCT}} from Image 1 floating in mid-air at the center of the frame, tilted about 10 degrees, a soft shadow on a {{SURFACE_COLOR}} surface far below it. Around it {{INGREDIENTS}} hang in the air at different depths, some nearer and softly blurred. Bright, clean, high-key light from above left, a pastel {{BACKGROUND_COLOR}} background. The product exactly as in Image 1, at its real size. No text or logo except the product's own printed label.
```

## Motion prompt

Neutral shape for 5 s; for 4 s the beats are 0.0–2.0 and 2.0–4.0 s.

```text
Look: bright and weightless; a slow push-in.
Clip: {{PRODUCT}} and the ingredients drift gently in the air as the camera moves in.
Beat 1 (0.0–2.5 s): the camera is already easing forward; the product bobs up very slightly and turns a few degrees to the right, the ingredients drifting slowly in different directions.
Beat 2 (2.5–5.0 s): the product settles back down by the same small distance as one piece of the ingredients drifts past the lens in the foreground, softly out of focus.
Audio: a gentle, airy hum. No music, no speech.
The product keeps its exact shape and printed label and turns no more than a few degrees. The ingredients keep their shapes and their count. No on-screen text, captions, logo or watermark.
```

## Avoid

For a negative field, where the tool has one; otherwise the closing block above already states the clean result.

```text
product spinning, ingredients multiplying, ingredients merging into the product, product falling, shape change, label warping, text, watermark
```

## Craft rules

- Only the product's real ingredients or parts: showing one it does not contain misleads the viewer.
- A small movement (a few degrees, a few centimetres) looks more expensive than a big one, and the model holds it better.
- When ingredients multiply in a take, the next take has fewer in the start frame and their exact count in the prompt.
- Only what moves goes into the motion prompt; the start frame is not described again.
- Two beats of 2–3 s, the first already underway, adding up to `{{LENGTH}}`; one camera move for the whole clip.
- No text, logo or subtitles in the clip; the label is never generated. A label that swims is replaced by the real packshot in the edit.
- One tool and one model for the whole video; 2–3 takes, one change between takes (the verb, the move, the length).

## Checks

- Prompts: the beats add up to `{{LENGTH}}`; one moving verb and at most one camera move per beat; `{{PRODUCT}}` written identically everywhere; no aspect ratio in any prompt text; the closing block on every prompt; every model's version has the same beats and camera move.
- Takes (in `review.md`): the product turning no more than a few degrees, never spinning or falling; its shape and label exact; the ingredients keeping their shapes and count, none multiplying or merging into the product; the ingredients shown the real ones; no text or watermark.
