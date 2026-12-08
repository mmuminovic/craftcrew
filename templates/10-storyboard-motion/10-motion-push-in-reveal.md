---
name: Push-in reveal (out of the shadow)
category: Storyboard & motion
description: Writes the start-frame and motion prompts for a slow push-in while light rises on the product out of darkness (4–6 s, usually the first shot after the hook), for each of the user's video models, in prompts.md with a handoff. The user generates the frame and clips in their own AI image and video tools; takes already in the folder are reviewed.
skills: video-prompts, promo-video, spec-ad
plan_first: false
generator: true
---
Write the prompts for a `{{LENGTH}}` push-in reveal of `{{PRODUCT}}`: a low-key start frame in which only an edge light outlines the product, then an image-to-video prompt in which the camera pushes in as a front light rises and reveals it, written for every model in `{{VIDEO_MODEL}}`. Use the video-prompts skill (its `reference.md` for each model's shape), promo-video for where the reveal sits in the cut and spec-ad for timing the reveal to the sound.

## Inputs

- `{{PRODUCT}}` — the product as one exact noun phrase (its name and what it is), written once and used identically in every prompt (required).
- `{{SURFACE}}` — the dark surface the product stands on (optional; default: matte black stone).
- `{{VIDEO_MODEL}}` — the AI video tool and model(s) the user generates with, name and version (required; without it, write the neutral shape and mark the model MISSING).
- `{{IMAGE_TOOL}}` — the AI image tool for the start frame (optional; default: any tool that takes a reference image).
- `{{LENGTH}}` — 4, 5 or 6 s (default 5 s).
- `{{ASPECT_RATIO}}` — 16:9 or 9:16 (default 16:9); a setting in the tool, never prompt text.
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — a sharp photo of the real product, the label readable (required: Image 1).
  - `frames/` — an approved start frame, if the user already has one (then no start-frame prompt is written).
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the user's takes, when there already are some.

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for each choice, MISSING for each gap.
2. `prompts.md` — the start-frame prompt with its media (and the end-frame prompt, when the model takes one); the motion prompt for each model in `{{VIDEO_MODEL}}`; the avoid list; tool, model, settings and media order; takes A–C and the one thing each changes.
3. `handoff.md` — generate the start frame in `{{IMAGE_TOOL}}` with Image 1 and the prompt; approve it only when the silhouette reads in the dark and the label is intact; put it in `frames/`; then 2–3 takes per model from that frame, named `{{SLUG}}_push-in_<model>_take-a.mp4` …, into `assets/takes/`.
4. `review.md` — only when takes are already in `assets/takes/`: frames every 0.5 s, the verdict per take in one line, the chosen take and why, the frame where the light reaches full strength.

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
Low-key product photograph: {{PRODUCT}} from Image 1 standing on a dark {{SURFACE}} surface in a nearly black space, seen straight on from a slightly low angle, medium-wide framing with the product small in the lower center third. Only a narrow edge light from behind outlines its silhouette; the front is in deep shadow but the shape is readable. A faint haze in the air catches the edge light. The product exactly as in Image 1, at its real size. No text, numbers or logo except the product's own printed label.
```

When the model takes an end frame, also write the end frame: the same set-up as a medium close-up with the soft front light at full strength. Both frames go to the model and the transition becomes predictable.

## Motion prompt

Neutral shape for 5 s; for 4 s the beats are 0.0–2.0 and 2.0–4.0 s, for 6 s 0.0–3.0 and 3.0–6.0 s.

```text
Look: dark and dramatic, light rising slowly; one smooth dolly move forward.
Clip: the camera pushes in on {{PRODUCT}} while a soft front light fades up and reveals it.
Beat 1 (0.0–2.5 s): the camera is already pushing in slowly and steadily; a soft frontal light begins to rise from darkness, the haze glowing.
Beat 2 (2.5–5.0 s): the push-in continues to a medium close-up as the light reaches full strength and the front of the product comes fully into view, highlights blooming gently along its edges.
Audio: a low, slowly swelling room drone and the faint hiss of haze. No music, no speech.
The {{PRODUCT}} keeps its exact shape, colors and printed label, at its real size, from the first frame to the last. Smooth light change with no flicker or pulsing. No on-screen text, captions, logo or watermark.
```

## Avoid

For a negative field, where the tool has one; otherwise the closing block above already states the clean result.

```text
light flicker, strobing, sudden exposure jump, product changing shape, extra objects appearing, lens flare streaks, text, watermark
```

## Craft rules

- One camera move: a push-in and an orbit in the same clip give an unstable picture.
- The light rises over the whole clip and peaks on one frame; that frame is where the impact and the end of the riser go in the score, so it is noted in `review.md`.
- Only what moves goes into the motion prompt; the start frame is not described again.
- Two beats of 2–3 s, the first already underway, adding up to `{{LENGTH}}`; one camera move for the whole clip.
- No text, logo or subtitles in the clip; the label is never generated. A label that swims is replaced by the real packshot in the edit.
- One tool and one model for the whole video; 2–3 takes, one change between takes (the verb, the move, the length).

## Checks

- Prompts: the beats add up to `{{LENGTH}}`; one moving verb and at most one camera move per beat; `{{PRODUCT}}` written identically everywhere; no aspect ratio in any prompt text; the closing block on every prompt; every model's version has the same beats and camera move.
- Takes (in `review.md`): the product keeps its exact shape, colors and printed label at its real size from the first frame to the last; the light rises smoothly with no flicker, strobing or exposure jump; one steady push-in ending on a medium close-up; no extra objects, lens flare streaks, text or watermark; the frame of full light noted.
