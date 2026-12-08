---
name: Fabric / hair motion
category: Storyboard & motion
description: Writes the start-frame and motion prompts for a slow breeze that lifts and ripples a fabric (or hair) while its pattern and weave stay exact (4–6 s), for fashion, textiles, bedding or hair care, for each of the user's video models, in prompts.md with a handoff. The user generates the frame and clips in their own AI image and video tools; takes already in the folder are reviewed.
skills: video-prompts, product-scenes, ai-commercial
plan_first: false
generator: true
---
Write the prompts for a `{{LENGTH}}` motion shot of `{{PRODUCT}}`: a studio start frame with the fabric draping in soft folds (or a model's hair), then an image-to-video prompt in which a slow breeze lifts and ripples it, written for every model in `{{VIDEO_MODEL}}`. Use the video-prompts skill (its `reference.md` for each model's shape), product-scenes for the studio set and ai-commercial for an on-model shot.

## Inputs

- `{{PRODUCT}}` — the product as one exact noun phrase (its name and what it is), written once and used identically in every prompt (required).
- `{{SHOT_MODE}}` — the fabric on its own, or hair (or a garment) on a person (optional; default: the fabric on its own).
- `{{BACKGROUND_COLOR}}` — the backdrop (optional; default: a seamless tone that sets off the fabric's color).
- `{{BREEZE_DIRECTION}}` — where the air comes from (optional; default: the left).
- `{{VIDEO_MODEL}}` — the AI video tool and model(s) the user generates with, name and version (required; without it, write the neutral shape and mark the model MISSING).
- `{{IMAGE_TOOL}}` — the AI image tool for the start frame (optional; default: any tool that takes a reference image).
- `{{LENGTH}}` — 4, 5 or 6 s (default 5 s).
- `{{ASPECT_RATIO}}` — 9:16 or 4:5 (default 9:16); a setting in the tool, never prompt text.
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — a sharp photo of the real fabric or garment, its pattern and weave visible, as large as possible (required: Image 1).
  - `person/` — for an on-model shot, the approved reference of the person (the user's model with consent, or the campaign's fictional model) (Image 2).
  - `frames/` — an approved start frame, if the user already has one (then no start-frame prompt is written).
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the user's takes, when there already are some.

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for each choice, MISSING for each gap.
2. `prompts.md` — the start-frame prompt with its media; the motion prompt for each model in `{{VIDEO_MODEL}}`; the avoid list; tool, model, settings and media order; takes A–C and the one thing each changes.
3. `handoff.md` — generate the start frame in `{{IMAGE_TOOL}}` with Image 1 (and Image 2) and the prompt; approve it only after zooming in on the pattern and the weave; put it in `frames/`; then 2–3 takes per model from that frame, named `{{SLUG}}_fabric_<model>_take-a.mp4` …, into `assets/takes/`.
4. `review.md` — only when takes are already in `assets/takes/`: frames every 0.5 s, the verdict per take in one line, the chosen take and why.

## Work plan

1. Read the material. Write `brief.md`. If the product photo is missing, stop and list what is needed: never a stock or generated product in its place. An on-model shot without a reference in `person/` becomes the fabric on its own.
2. Read the video-prompts skill and, for each model in `{{VIDEO_MODEL}}`, its section of `skills/video-prompts/reference.md`.
3. Fill the start-frame prompt below (skip it when `frames/` holds an approved frame).
4. Fill the neutral motion prompt below for `{{LENGTH}}`, then write the result once per model in that model's shape: the same beats, camera and closing block; only the layout and tags change.
5. Write the avoid list, the take plan and `handoff.md`.
6. If takes are in `assets/takes/`: import them into FilmCraft (`file.import` with `paths`, then `timeline.place`), export a frame every 0.5 s (`file.exportFrame`), judge motion first and look second against **Checks**, choose one take, write `review.md`. Check the commands with `app_commands` first.
7. Review the prompts against **Checks** and fix them.

## Start frame

```text
Studio photograph of {{PRODUCT}} from Image 1 hanging from an invisible point at the top of the frame and draping down in soft folds against a {{BACKGROUND_COLOR}} seamless backdrop, a gentle curve in the lower half as if just touched by air. Soft key light from the left, a subtle sheen on the fabric, delicate shadow in the folds. Pattern, weave and color exactly as in Image 1. No text or logos.
```

For an on-model shot: the person from Image 2 wearing {{PRODUCT}} from Image 1 (or with the hair the product is for), framed from the chest up, the same backdrop and light; the face exactly as in Image 2.

## Motion prompt

Neutral shape for 5 s; for 4 s the beats are 0.0–2.0 and 2.0–4.0 s, for 6 s 0.0–3.0 and 3.0–6.0 s.

```text
Look: soft, airy studio light; a locked-off camera.
Clip: a slow, steady breeze from the {{BREEZE_DIRECTION}} lifts and ripples the fabric.
Beat 1 (0.0–2.5 s): the breeze is already blowing; the lower half of the fabric lifts slowly away from the {{BREEZE_DIRECTION}} in long, flowing waves.
Beat 2 (2.5–5.0 s): the waves travel up the fabric and the hem curls and settles, the sheen sliding across each fold.
Audio: a soft whoosh of moving air, the faint rustle of fabric. No music, no speech.
The fabric keeps its exact pattern, weave and color in every fold, with real weight. No tearing, no new holes. No on-screen text, captions, logo or watermark.
```

On a person, the clip line becomes: the hair (or the garment) lifts in a soft breeze from the {{BREEZE_DIRECTION}}, the face stays still and relaxed.

## Avoid

For a negative field, where the tool has one; otherwise the closing block above already states the clean result.

```text
pattern swimming, fabric tearing, extra layers appearing, liquid-like fabric, stiff motion, face changing, flicker, text, watermark
```

## Craft rules

- A fine print swims: pass a larger reference or frame wider.
- On a person, name what moves (the hair, the hem) and that the face stays still and relaxed, or the whole head moves.
- An on-model shot uses the same person reference as every other shot of the campaign; the person is fictional or the user's model with consent.
- The fabric moves with its real weight: silk floats, wool barely lifts.
- Only what moves goes into the motion prompt; the start frame is not described again.
- Two beats of 2–3 s, the first already underway, adding up to `{{LENGTH}}`; one camera move for the whole clip.
- No text, logo or subtitles in the clip: text is set in the edit.
- One tool and one model for the whole video; 2–3 takes, one change between takes (the verb, the move, the length).

## Checks

- Prompts: the beats add up to `{{LENGTH}}`; one moving verb and at most one camera move per beat; `{{PRODUCT}}` written identically everywhere; no aspect ratio in any prompt text; the closing block on every prompt; every model's version has the same beats and camera move.
- Takes (in `review.md`): the pattern, weave and color exact in every fold, nothing swimming; the fabric moving with real weight, neither liquid nor stiff; no tearing, holes or extra layers, no flicker; on a person, only the hair or garment moving and the face matching the reference; no text or watermark.
