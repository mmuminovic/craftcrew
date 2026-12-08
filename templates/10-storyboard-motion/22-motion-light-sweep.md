---
name: Light sweep across the product
category: Storyboard & motion
description: Writes the start-frame and motion prompts for one strip of light sweeping across a still product on a locked-off camera (3–5 s), a premium sheen and a safe end-card shot, for each of the user's video models, in prompts.md with a handoff. The user generates the frame and clips in their own AI image and video tools; takes already in the folder are reviewed.
skills: video-prompts, spec-ad, product-3d
plan_first: false
generator: true
---
Write the prompts for a `{{LENGTH}}` light sweep across `{{PRODUCT}}`: a low-key start frame with one narrow highlight at the product's edge, then an image-to-video prompt in which that highlight glides across the still product while the camera stays locked off, written for every model in `{{VIDEO_MODEL}}`. Use the video-prompts skill (its `reference.md` for each model's shape), spec-ad for the end card and its sound, and product-3d when a 3D model of the product exists.

## Inputs

- `{{PRODUCT}}` — the product as one exact noun phrase (its name and what it is), written once and used identically in every prompt (required).
- `{{SURFACE}}` — what the product stands on (optional; default: a glossy black surface).
- `{{SWEEP_DIRECTION}}` — the direction of the light (optional; default: left to right).
- `{{VIDEO_MODEL}}` — the AI video tool and model(s) the user generates with, name and version (required; without it, write the neutral shape and mark the model MISSING).
- `{{IMAGE_TOOL}}` — the AI image tool for the start frame (optional; default: any tool that takes a reference image).
- `{{LENGTH}}` — 3, 4 or 5 s (default 4 s).
- `{{ASPECT_RATIO}}` — 16:9, 1:1 or 9:16 (default 16:9); a setting in the tool, never prompt text.
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — a sharp photo of the real product, the label readable (required: Image 1).
  - `3d/` — a 3D model of the product, if there is one (then a rendered sweep is sharper: `handoff.md` names it as the alternative).
  - `frames/` — an approved start frame, if the user already has one (then no start-frame prompt is written).
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the user's takes, when there already are some.

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for each choice, MISSING for each gap.
2. `prompts.md` — the start-frame prompt with its media; the motion prompt for each model in `{{VIDEO_MODEL}}`; the avoid list; tool, model, settings and media order; takes A–C and the one thing each changes.
3. `handoff.md` — generate the start frame in `{{IMAGE_TOOL}}` with Image 1 and the prompt; approve it only when the shape reads in the dark and the label is intact; put it in `frames/`; then 2–3 takes per model from that frame, named `{{SLUG}}_light-sweep_<model>_take-a.mp4` …, into `assets/takes/`.
4. `review.md` — only when takes are already in `assets/takes/`: frames every 0.5 s, the verdict per take in one line, the chosen take and why, the frame where the light crosses the center.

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
Low-key studio photograph of {{PRODUCT}} from Image 1 standing on {{SURFACE}}, straight-on front view, centered, a dark charcoal background. The product lit only by a faint fill so its shape is readable; one narrow, crisp vertical highlight sits at the edge where the sweep begins. The product exactly as in Image 1, at its real size. No text or logo except the product's own printed label.
```

## Motion prompt

Neutral shape for 4 s; for 5 s the beats are 0.0–2.5 and 2.5–5.0 s; for 3 s, one beat 0.0–3.0 s in which the highlight crosses from edge to edge.

```text
Look: dark and premium, one moving light; the camera locked off and perfectly still.
Clip: a narrow strip of light sweeps across {{PRODUCT}}, {{SWEEP_DIRECTION}}.
Beat 1 (0.0–2.0 s): the vertical highlight is already moving, gliding smoothly across the product from its first edge toward the center, revealing the surface it passes.
Beat 2 (2.0–4.0 s): the highlight continues at the same speed to the far edge and slips off, leaving a soft afterglow on the product's edges.
Audio: a soft, airy shimmer that rises and falls with the light. No music, no speech.
The product stays completely still and keeps its exact shape and printed label; only the light moves. The reflection on the surface below follows the light smoothly. No on-screen text, captions, logo or watermark.
```

## Avoid

For a negative field, where the tool has one; otherwise the closing block above already states the clean result.

```text
product moving, camera moving, label warping, flicker, double highlights, reflection mismatching, text, watermark
```

## Craft rules

- The safest end-card shot: the product stands still, so the real packshot and the logo are composited over it easily in the edit.
- One highlight at one even speed; the moment it crosses the center is where a shimmer or the sonic logo goes, noted in `review.md`.
- With a 3D model of the product (skill product-3d), a rendered sweep is sharper; this prompt is for when there is none.
- Only what moves goes into the motion prompt; the start frame is not described again.
- Beats of 2–2.5 s (one beat for 3 s), adding up to `{{LENGTH}}`; the camera locked off for the whole clip, only the light moves.
- No text, logo or subtitles in the clip; the label is never generated. A label that swims is replaced by the real packshot in the edit.
- One tool and one model for the whole video; 2–3 takes, one change between takes (the verb, the move, the length).

## Checks

- Prompts: the beats add up to `{{LENGTH}}`; one moving verb and at most one camera move per beat; `{{PRODUCT}}` written identically everywhere; no aspect ratio in any prompt text; the closing block on every prompt; every model's version has the same beats and camera move.
- Takes (in `review.md`): the product and the camera completely still, only the light moving; one highlight at one even speed, no double highlights or flicker; the label not warped and the shape exact; the reflection following the light smoothly; the center crossing frame noted.
