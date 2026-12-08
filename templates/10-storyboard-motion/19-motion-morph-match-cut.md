---
name: Morph / match-cut
category: Storyboard & motion
description: Writes the frame and motion prompts for a visual rhyme between two objects that share one shape, as a clean match-cut (two 3 s clips) or a morph from a start to an end frame (5 s), for each of the user's video models, in prompts.md with a handoff. The user generates the frames and clips in their own AI image and video tools; takes already in the folder are reviewed.
skills: video-prompts, storyboard, spec-ad
plan_first: false
generator: true
---
Write the prompts for a visual rhyme from `{{OBJECT_A}}` to `{{OBJECT_B}}`, which share `{{SHARED_SHAPE}}` at the same place and size in the frame: two frames, then either two clips for a match-cut or one morph from frame A to frame B, written for every model in `{{VIDEO_MODEL}}`. Use the video-prompts skill (its `reference.md` for each model's shape and which models take an end frame), storyboard for where the rhyme sits and spec-ad for landing it on a beat.

## Inputs

- `{{OBJECT_A}}` and `{{OBJECT_B}}` — the two objects, as they look in the frame (required); either may be the product.
- `{{SHARED_SHAPE}}` — the shape they share: a circle, a vertical line, an arch (required).
- `{{RHYME}}` — what the rhyme means for the product, in one line (required: a rhyme that says nothing is left out).
- `{{PRODUCT}}` — the product as one exact noun phrase, when it is one of the objects (optional).
- `{{RHYME_MODE}}` — match-cut or morph (optional; default: match-cut, the safer one; a morph only with a model that takes a start and an end frame).
- `{{VIDEO_MODEL}}` — the AI video tool and model(s) the user generates with, name and version (required; without it, write the neutral shape and mark the model MISSING).
- `{{IMAGE_TOOL}}` — the AI image tool for the start frame (optional; default: any tool that takes a reference image).
- `{{LENGTH}}` — 3 s per clip for the match-cut, 5 s for the morph.
- `{{ASPECT_RATIO}}` — 1:1 or 9:16 (default 1:1); a setting in the tool, never prompt text.
- `{{SLUG}}` — the short name every file starts with (default: from the video).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — a sharp photo of the real product, when it is one of the objects (Image 1).
  - `frames/` — an approved start frame, if the user already has one (then no start-frame prompt is written).
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the user's takes, when there already are some.

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for each choice, MISSING for each gap.
2. `prompts.md` — the prompts for frame A and frame B with their media; the motion prompt for each model in `{{VIDEO_MODEL}}`; the avoid list; tool, model, settings and media order; takes A–C and the one thing each changes.
3. `handoff.md` — generate frame A and frame B in `{{IMAGE_TOOL}}`; approve them only after the overlay check (the shape at the same place and size); put them in `frames/`; then 2–3 takes per model per clip (or for the morph), from the approved frames, named `{{SLUG}}_rhyme_<model>_take-a.mp4` …, into `assets/takes/`.
4. `review.md` — only when takes are already in `assets/takes/`: frames every 0.5 s, the verdict per take in one line, the chosen take and why.

## Work plan

1. Read the material. Write `brief.md`. When the product is one of the objects and its photo is missing, stop and list it. Without `{{RHYME}}`, stop: write in `brief.md` why the rhyme needs a meaning.
2. Read the video-prompts skill and, for each model in `{{VIDEO_MODEL}}`, its section of `skills/video-prompts/reference.md`.
3. Fill both frame prompts below (skip either when `frames/` holds it). Overlay the two approved frames in FigCraft (one over the other at half opacity) to check the shape's place and size.
4. Fill the match-cut prompts or the morph prompt below, per `{{RHYME_MODE}}`, then write the result once per model in that model's shape: the same beats, camera and closing block; only the layout and tags change.
5. Write the avoid list, the take plan and `handoff.md`.
6. If takes are in `assets/takes/`: import them into FilmCraft (`file.import` with `paths`, then `timeline.place`), export a frame every 0.5 s (`file.exportFrame`), judge motion first and look second against **Checks**, choose one take, write `review.md`. Check the commands with `app_commands` first.
7. Review the prompts against **Checks** and fix them.

## Frames

**Frame A**

```text
{{OBJECT_A}}, its {{SHARED_SHAPE}} exactly centered and filling 40 percent of the frame width, warm side light from the left. Simple, uncluttered surroundings. No text or logos except the product's own printed label from Image 1.
```

**Frame B** (the end frame of the morph, or the first frame of clip B)

```text
{{OBJECT_B}}, its {{SHARED_SHAPE}} exactly centered and filling 40 percent of the frame width, at the same position and size as in the previous image, its own light. Simple, uncluttered surroundings. No text or logos.
```

## Motion prompts

**Match-cut, clip A and clip B** (3 s each, from frame A and from frame B)

```text
Look: one locked-off shot, calm.
Clip: a locked-off hold on {{OBJECT_A}}, the {{SHARED_SHAPE}} never leaving its place.
Beat 1 (0.0–3.0 s): the camera holds perfectly still; only a small natural movement on the surface of {{OBJECT_A}}.
Audio: a soft room tone. No music, no speech.
The {{SHARED_SHAPE}} stays centered and the same size. No on-screen text, captions, logo or watermark.
```

Clip B is the same prompt with `{{OBJECT_B}}`; the cut goes on a beat.

**Morph from frame A to frame B** (5 s, both frames passed)

```text
Look: one continuous locked-off shot; the light shifting from the first image to the second.
Clip: a single continuous shot in which {{OBJECT_A}} slowly becomes {{OBJECT_B}}, the {{SHARED_SHAPE}} never leaving its place.
Beat 1 (0.0–2.5 s): the camera holds; the surface of {{OBJECT_A}} begins to change and the light around it shifts toward the second image.
Beat 2 (2.5–5.0 s): the {{SHARED_SHAPE}} keeps its exact size and position while it turns into {{OBJECT_B}} and the surroundings dissolve into those of the second image.
Audio: a soft, sustained tone that rises slightly in pitch. No music, no speech.
The {{SHARED_SHAPE}} stays centered and the same size from the first frame to the last. Smooth, continuous change with no flicker. No on-screen text, captions, logo or watermark.
```

## Avoid

For a negative field, where the tool has one; otherwise the closing blocks above already state the clean result.

```text
shape moving off-center, size jump, flicker, double exposure ghosting, extra shapes, text, watermark
```

## Craft rules

- The rhyme carries the message only when it means something for the product (`{{RHYME}}`); otherwise it is decoration and is not made.
- The shape must match in position and size: the overlay of the two frames is checked before any clip.
- A clean match-cut is safer than a morph; a morph only with a model that takes a start and an end frame (`reference.md`, the tool's guide).
- Only what moves goes into the motion prompt; the start frame is not described again.
- The match-cut clips are one locked-off beat of 3.0 s each; the morph two beats of 2.5 s adding up to 5.0 s; no camera move.
- No text, logo or subtitles in the clip; the label is never generated. A label that swims is replaced by the real packshot in the edit.
- One tool and one model for the whole video; 2–3 takes, one change between takes (the verb, the move, the length).

## Checks

- Prompts: the beats add up to `{{LENGTH}}`; one moving verb and at most one camera move per beat; the shape at the same place and size in both frames; no aspect ratio in any prompt text; the closing block on every prompt; every model's version has the same beats and camera move.
- Takes (in `review.md`): the shape centered and the same size from the first frame to the last, with no size jump; a smooth, continuous change without flicker, ghosting or extra shapes; for a match-cut, the last frame of A and the first of B overlaid in FigCraft to confirm place and size; no text or watermark.
