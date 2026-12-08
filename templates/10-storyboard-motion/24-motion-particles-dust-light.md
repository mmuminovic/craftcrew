---
name: Particles / dust in light
category: Storyboard & motion
description: Writes the start-frame and motion prompts for dust floating in one sunbeam as the camera drifts past (5–8 s), for atmosphere, an intro, a text background or a quiet reveal, with or without the product, for each of the user's video models, in prompts.md with a handoff. The user generates the frame and clips in their own AI image and video tools; takes already in the folder are reviewed.
skills: video-prompts, spec-ad, promo-video
plan_first: false
generator: true
---
Write the prompts for a `{{LENGTH}}` shot of dust floating in a single beam of light in `{{SPACE}}`: a dim start frame with the beam landing on the product (or on an empty surface for a text background), then an image-to-video prompt in which the particles swirl and the camera drifts slowly sideways, written for every model in `{{VIDEO_MODEL}}`. Use the video-prompts skill (its `reference.md` for each model's shape), spec-ad for the reveal and promo-video for text over the background.

## Inputs

- `{{SPACE}}` — the dim room the beam falls into (optional; default: an old wooden workshop).
- `{{PRODUCT}}` — the product as one exact noun phrase, when it stands in the beam (optional; without it, the beam lands on an empty surface and the clip is a background for text).
- `{{VIDEO_MODEL}}` — the AI video tool and model(s) the user generates with, name and version (required; without it, write the neutral shape and mark the model MISSING).
- `{{IMAGE_TOOL}}` — the AI image tool for the start frame (optional; default: any tool that takes a reference image).
- `{{LENGTH}}` — 5, 6 or 8 s (default 6 s).
- `{{ASPECT_RATIO}}` — any (default 16:9); a setting in the tool, never prompt text.
- `{{SLUG}}` — the short name every file starts with (default: from the product or the space).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — a sharp photo of the real product, when it is in the shot (Image 1).
  - `frames/` — an approved start frame, if the user already has one (then no start-frame prompt is written).
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the user's takes, when there already are some.

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for each choice, MISSING for each gap.
2. `prompts.md` — the start-frame prompt with its media; the motion prompt for each model in `{{VIDEO_MODEL}}`; the avoid list; tool, model, settings and media order; takes A–C and the one thing each changes.
3. `handoff.md` — generate the start frame in `{{IMAGE_TOOL}}` (with Image 1 when the product is in it) and the prompt; approve it only when the beam is a single clean shaft and the product is intact; put it in `frames/`; then 2–3 takes per model from that frame, named `{{SLUG}}_dust-light_<model>_take-a.mp4` …, into `assets/takes/`.
4. `review.md` — only when takes are already in `assets/takes/`: frames every 0.5 s, the verdict per take in one line, the chosen take and why.

## Work plan

1. Read the material. Write `brief.md`. When the product is in the shot and its photo is missing, stop and list it: never a stock or generated product in its place.
2. Read the video-prompts skill and, for each model in `{{VIDEO_MODEL}}`, its section of `skills/video-prompts/reference.md`.
3. Fill the start-frame prompt below (skip it when `frames/` holds an approved frame).
4. Fill the neutral motion prompt below for `{{LENGTH}}`, then write the result once per model in that model's shape: the same beats, camera and closing block; only the layout and tags change.
5. Write the avoid list, the take plan and `handoff.md`.
6. If takes are in `assets/takes/`: import them into FilmCraft (`file.import` with `paths`, then `timeline.place`), export a frame every 0.5 s (`file.exportFrame`), judge motion first and look second against **Checks**, choose one take, write `review.md`. Check the commands with `app_commands` first.
7. Review the prompts against **Checks** and fix them.

## Start frame

Without a product, replace "{{PRODUCT}} from Image 1 standing on a workbench" by "an empty workbench" and drop the last two sentences.

```text
A dim {{SPACE}} with a single beam of warm sunlight falling diagonally from a high window on the left, fine dust particles visible in the beam, {{PRODUCT}} from Image 1 standing on a workbench at the point where the beam lands, its front catching the light. Deep, soft shadows everywhere else. The product exactly as in Image 1. No text or logo except the product's own printed label.
```

## Motion prompt

Neutral shape for 6 s; for 5 s the beats are 0.0–2.5 and 2.5–5.0 s; for 8 s add Beat 3 (6.0–8.0 s): the drift continues and the swirl settles back into the beam.

```text
Look: warm volumetric light, still and quiet; a very slow lateral drift.
Clip: dust floats through the sunbeam while the camera drifts slowly past the bench.
Beat 1 (0.0–3.0 s): the camera is already drifting slowly to the right; dust particles float and swirl lazily inside the beam, glinting as they turn.
Beat 2 (3.0–6.0 s): the drift continues and a faint breeze sends a soft swirl of particles across the bench, the beam brightening very slightly.
Audio: near silence, a distant creak of wood, soft room tone. No music, no speech.
Particles stay small and only inside the beam; everything on the bench keeps its shape and position. No on-screen text, captions, logo or watermark.
```

## Avoid

For a negative field, where the tool has one; otherwise the closing block above already states the clean result.

```text
particles turning into insects, snow-like clumps, particles outside the light, flicker, product moving, text, watermark
```

## Craft rules

- A background for text keeps the product out and a calm area where the text will sit; such a clip can be reused across videos.
- The model never forms a logo out of particles: the logo is composited in the edit.
- A slow move and a longer clip give the edit more material.
- Only what moves goes into the motion prompt; the start frame is not described again.
- Beats of 2.5–3 s (a closing 2.0 s beat for 8 s), the first already underway, adding up to `{{LENGTH}}`; one slow drift for the whole clip.
- No text, logo or subtitles in the clip; the label is never generated. A label that swims is replaced by the real packshot in the edit.
- One tool and one model for the whole video; 2–3 takes, one change between takes (the verb, the move, the length).

## Checks

- Prompts: the beats add up to `{{LENGTH}}`; one moving verb and at most one camera move per beat; no aspect ratio in any prompt text; the closing block on every prompt; every model's version has the same beats and camera move.
- Takes (in `review.md`): particles small and only inside the beam, never insects or clumps; the product and the bench keeping their shapes and positions; a slow, even drift without flicker; no text or watermark.
