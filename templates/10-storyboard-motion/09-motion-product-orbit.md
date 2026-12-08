---
name: Product orbit / turntable shot
category: Storyboard & motion
description: Writes the start-frame and motion prompts for a smooth camera arc around the product (4–6 s, a hero shot for an intro, reveal or end card), for each of the user's video models, in prompts.md with a handoff. The user generates the frame and clips in their own AI image and video tools; takes already in the folder are reviewed.
skills: video-prompts, product-scenes, ai-commercial
plan_first: false
generator: true
---
Write the prompts for a `{{LENGTH}}` orbit shot of `{{PRODUCT}}`: a studio start frame the user generates from their real product photo, then an image-to-video prompt in which the camera arcs steadily around the still product, written for every model in `{{VIDEO_MODEL}}`. Use the video-prompts skill (its `reference.md` for each model's shape), product-scenes for the studio frame and ai-commercial for replacing a swimming label in the edit.

## Inputs

- `{{PRODUCT}}` — the product as one exact noun phrase (its name and what it is), written once and used identically in every prompt (required).
- `{{REAL_SIZE}}` — the product's real height or size (optional; default: from the material, else MISSING and left out of the prompt).
- `{{PLINTH_COLOR}}` and `{{BACKGROUND_COLOR}}` — the plinth and the backdrop (optional; default: neutral tones that suit the brand's colors in `brand/`).
- `{{VIDEO_MODEL}}` — the AI video tool and model(s) the user generates with, name and version (required; without it, write the neutral shape and mark the model MISSING).
- `{{IMAGE_TOOL}}` — the AI image tool for the start frame (optional; default: any tool that takes a reference image).
- `{{LENGTH}}` — 4, 5 or 6 s (default 5 s).
- `{{ASPECT_RATIO}}` — 16:9, 9:16 or 1:1 (default 16:9); a setting in the tool, never prompt text.
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — a sharp photo of the real product, front or three-quarter, the label readable (required: Image 1); side and back photos for an arc wider than about 45° (Image 2, Image 3).
  - `brand/` — the brand's colors (optional).
  - `frames/` — an approved start frame, if the user already has one (then no start-frame prompt is written).
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the user's takes, when there already are some.

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for each choice, MISSING for each gap.
2. `prompts.md` — the start-frame prompt with its media; the motion prompt for each model in `{{VIDEO_MODEL}}`; the avoid list; tool, model, settings and media order; takes A–C and the one thing each changes.
3. `handoff.md` — generate the start frame in `{{IMAGE_TOOL}}` with Image 1 and the prompt; approve it only after zooming in on the label and the edges; put it in `frames/`; then 2–3 takes per model from that frame, named `{{SLUG}}_orbit_<model>_take-a.mp4` …, into `assets/takes/`.
4. `review.md` — only when takes are already in `assets/takes/`: frames every 0.5 s, the verdict per take in one line, the chosen take and why, the frames where the label swims.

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
Studio product photograph of {{PRODUCT}} from Image 1, standing upright on a matte {{PLINTH_COLOR}} round plinth in the center of the frame, three-quarter front view, camera at product height, 85 mm lens look, seamless {{BACKGROUND_COLOR}} backdrop with a soft vertical gradient. Large softbox key light from the left at 45 degrees, a thin rim light from behind right tracing the silhouette, a soft contact shadow under the base. The product exactly as in Image 1: same shape, proportions, colors and printed label, at its real size ({{REAL_SIZE}}). Clear empty space above the product. No other objects. No text, numbers or logo except the product's own printed label.
```

## Motion prompt

Neutral shape for 5 s; for 4 s the beats are 0.0–2.0 and 2.0–4.0 s, for 6 s 0.0–3.0 and 3.0–6.0 s.

```text
Look: clean, even studio light that stays constant; the camera glides at one steady speed.
Clip: the camera arcs a short way around {{PRODUCT}} on its plinth in a quiet studio; the product stays perfectly still.
Beat 1 (0.0–2.5 s): the camera is already moving, arcing slowly to the right around the product at product height; the rim light slides along its left edge.
Beat 2 (2.5–5.0 s): the arc continues at the same speed for about 40 degrees in total, ending on a three-quarter view; the softbox highlight travels smoothly across the surface.
Audio: quiet studio room tone with a faint low air hum. No music, no speech.
The {{PRODUCT}} is the same object in every frame: same shape, proportions and printed label, at its real size, edges crisp. Steady exposure, no flicker. Keep it subtitle-free: no on-screen text, captions, logo or watermark.
```

## Avoid

For a negative field, where the tool has one; otherwise the closing block above already states the clean result.

```text
warped label, melting edges, shape change, extra products, product rotating on its own, flicker, exposure jumps, text, watermark, logo
```

## Craft rules

- The model invents any side it has not seen: keep the arc within about 45° unless side and back photos are passed as Image 2 and Image 3.
- A turntable variant (the product turns, the camera stands) has the same limit: write "the plinth turns slowly, the camera is locked off" and name the angle.
- A small, steady arc looks more expensive than a fast one, and the model holds the product better.
- Only what moves goes into the motion prompt; the start frame is not described again.
- Two beats of 2–3 s, the first already underway, adding up to `{{LENGTH}}`; one camera move for the whole clip.
- No text, logo or subtitles in the clip; the label is never generated. A label that swims is replaced by the real packshot in the edit.
- One tool and one model for the whole video; 2–3 takes, one change between takes (the verb, the move, the length).

## Checks

- Prompts: the beats add up to `{{LENGTH}}`; one moving verb and at most one camera move per beat; `{{PRODUCT}}` written identically everywhere; no aspect ratio in any prompt text; the closing block on every prompt; every model's version has the same beats and camera move.
- Takes (in `review.md`): the product is the same object in every frame (shape, proportions, label, size, crisp edges); the camera arcs at one steady speed and the product does not rotate on its own; steady exposure, the highlights sliding smoothly; no extra products, melting edges, text, logo or watermark beyond the product's own label; the frames where the label swims noted.
