---
name: Unboxing hands
category: Storyboard & motion
description: Writes the start-frame and motion prompts for a top-down unboxing in three short beats, two hands lifting the product out of its box (6 s, 9:16), for e-commerce, subscription boxes or premium packaging, for each of the user's video models, in prompts.md with a handoff. The user generates the frame and clips in their own AI image and video tools; takes already in the folder are reviewed.
skills: video-prompts, ugc-video, ai-commercial
plan_first: false
generator: true
---
Write the prompts for a 6 s top-down unboxing of `{{PRODUCT}}`: a start frame with the box already open and two hands at its edges, then an image-to-video prompt in three 2 s beats in which the hands fold the tissue back, lift the product out and turn it to the lens, written for every model in `{{VIDEO_MODEL}}`. Use the video-prompts skill (its `reference.md` for each model's shape), ugc-video for the tactile, handheld feel and ai-commercial for replacing a swimming label in the edit.

## Inputs

- `{{PRODUCT}}` — the product as one exact noun phrase (its name and what it is), written once and used identically in every prompt (required).
- `{{BOX}}` — the box as it really is: color, type and how it opens (required; from the packaging photo).
- `{{SURFACE}}` — the table under the box (optional; default: light wood).
- `{{VIDEO_MODEL}}` — the AI video tool and model(s) the user generates with, name and version (required; without it, write the neutral shape and mark the model MISSING).
- `{{IMAGE_TOOL}}` — the AI image tool for the start frame (optional; default: any tool that takes a reference image).
- `{{LENGTH}}` — 6 s: three beats of 2 s (fixed; a longer unboxing is two clips with a cut).
- `{{ASPECT_RATIO}}` — 9:16 (default) or 1:1; a setting in the tool, never prompt text.
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — a sharp photo of the real product, the label readable (required: Image 1).
  - `packaging/` — a photo of the real box, open (optional: Image 2; without it, the box is plain with no print).
  - `hands/` — a photo of the user's own hands above the box, if they want real hands (then it is the start frame and no start-frame prompt is written).
  - `frames/` — an approved start frame, if the user already has one (then no start-frame prompt is written).
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the user's takes, when there already are some.

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for each choice, MISSING for each gap.
2. `prompts.md` — the start-frame prompt with its media; the motion prompt for each model in `{{VIDEO_MODEL}}`; the avoid list; tool, model, settings and media order; takes A–C and the one thing each changes.
3. `handoff.md` — generate the start frame in `{{IMAGE_TOOL}}` with Image 1 (and Image 2) and the prompt; approve it only after zooming in on both hands, every finger, the label and the box; put it in `frames/`; then 2–3 takes per model from that frame, named `{{SLUG}}_unboxing_<model>_take-a.mp4` …, into `assets/takes/`.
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

Without a packaging photo, replace "the box exactly as in Image 2, with its own print only" by "a plain {{BOX}} with no print" and pass Image 1 only.

```text
Top-down photograph of {{BOX}} on a {{SURFACE}} table, the lid already lifted off and lying beside it, tissue paper folded open. Inside, {{PRODUCT}} from Image 1 resting in its insert. Two hands with natural skin and short clean nails rest at the edges of the box, fingertips touching the tissue. Soft window daylight from the top of the frame, gentle shadows. The product exactly as in Image 1; the box exactly as in Image 2, with its own print only. No other text or logo except the product's own printed label.
```

## Motion prompt

```text
Look: soft daylight, overhead, calm and tactile; a locked-off top-down camera.
Clip: two hands lift {{PRODUCT}} out of its box and hold it up toward the camera.
Beat 1 (0.0–2.0 s): the hands are already moving, folding the tissue back to both sides with slow, careful movements.
Beat 2 (2.0–4.0 s): the right hand lifts the product out of the insert by its body while the left hand steadies the box.
Beat 3 (4.0–6.0 s): the right hand raises the product slightly toward the lens and turns it so the front faces the camera, then holds it still.
Audio: soft rustle of tissue paper, the light scrape of the product leaving the insert, quiet room tone. No music, no speech.
Exactly two hands, each with five well-formed fingers, moving naturally. The {{PRODUCT}} keeps its exact shape and printed label at its real size. The lid stays on the table beside the box. No on-screen text, captions, logo or watermark.
```

## Avoid

For a negative field, where the tool has one; otherwise the closing block above already states the clean result.

```text
extra hands, extra fingers, fused fingers, product duplicating, box changing shape, lid reappearing, label warping, text, watermark
```

## Craft rules

- Three beats of 2 s is the most hands hold in one clip; a longer unboxing is split into two clips with a cut.
- Hands counted in every beat: one lifts, one steadies; the product is never held by a third.
- The user's own hands, photographed above the real box, make the most consistent start frame.
- If the lid closes by itself in a take, the next take keeps the sentence "the lid stays on the table beside the box" and moves it earlier.
- Only what moves goes into the motion prompt; the start frame is not described again.
- Three beats of 2.0 s, the first already underway, adding up to 6.0 s; the camera locked off for the whole clip.
- No text, logo or subtitles in the clip; the label is never generated. A label that swims is replaced by the real packshot in the edit.
- One tool and one model for the whole video; 2–3 takes, one change between takes (the verb, the move, the length).

## Checks

- Prompts: the beats add up to `{{LENGTH}}`; one moving verb and at most one camera move per beat; `{{PRODUCT}}` written identically everywhere; no aspect ratio in any prompt text; the closing block on every prompt; every model's version has the same beats and camera move.
- Takes (in `review.md`): exactly two hands, five well-formed fingers each, no fused fingers, natural movement; the product not duplicated and keeping its shape and label at real size; the box keeping its shape and the lid staying beside it; each beat's action complete within its 2 s; no text or watermark beyond the product's label and the box's own print.
