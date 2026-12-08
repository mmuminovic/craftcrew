---
name: Whip-pan transition
category: Storyboard & motion
description: Writes the start-frame and motion prompts for two 3 s clips that meet in a matching whip-pan blur, for a fast transition between two scenes (two states, two places, two variants), for each of the user's video models, in prompts.md with a handoff. The user generates the frames and clips in their own AI image and video tools; takes already in the folder are reviewed.
skills: video-prompts, promo-video, music-for-video
plan_first: false
generator: true
---
Write the prompts for a whip-pan transition from `{{SCENE_A}}` to `{{SCENE_B}}`: two start frames framed so the composition continues across the pan, then two image-to-video prompts, clip A ending in a full-frame motion blur and clip B starting in one, written for every model in `{{VIDEO_MODEL}}`. Use the video-prompts skill (its `reference.md` for each model's shape), promo-video for the cut and music-for-video for the whoosh on it.

## Inputs

- `{{SCENE_A}}` — the first scene: place, subject, light (required).
- `{{SCENE_B}}` — the second scene, the same eye height and lens, its own light (required).
- `{{SUBJECT_B}}` — what clip B settles on (optional; default: `{{PRODUCT}}` when there is one, else the subject of scene B).
- `{{PRODUCT}}` — the product as one exact noun phrase, when it appears in scene B (optional).
- `{{WHIP_DIRECTION}}` — left or right, the same in both clips (optional; default: right).
- `{{VIDEO_MODEL}}` — the AI video tool and model(s) the user generates with, name and version (required; without it, write the neutral shape and mark the model MISSING).
- `{{IMAGE_TOOL}}` — the AI image tool for the start frame (optional; default: any tool that takes a reference image).
- `{{LENGTH}}` — 3 s per clip, two clips (fixed).
- `{{ASPECT_RATIO}}` — the video's format, the same for both clips (default 9:16); a setting in the tool, never prompt text.
- `{{SLUG}}` — the short name every file starts with (default: from the video).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — a sharp photo of the real product, when it appears in scene B (Image 1).
  - `scenes/` — the user's own photos of either scene, if any (then they are the start frames).
  - `frames/` — an approved start frame, if the user already has one (then no start-frame prompt is written).
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the user's takes, when there already are some.

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for each choice, MISSING for each gap.
2. `prompts.md` — the two start-frame prompts with their media; the motion prompt for each model in `{{VIDEO_MODEL}}`; the avoid list; tool, model, settings and media order; takes A–C and the one thing each changes.
3. `handoff.md` — generate both start frames in `{{IMAGE_TOOL}}`; approve them side by side only when eye height, lens and light direction continue from A to B; put them in `frames/`; then 2–3 takes per model per clip, each from its own frame, named `{{SLUG}}_whip-<a|b>_<model>_take-a.mp4` …, into `assets/takes/`.
4. `review.md` — only when takes are already in `assets/takes/`: frames every 0.5 s, the verdict per take in one line, the chosen take and why, the blurriest frame of each clip (the cut goes there).

## Work plan

1. Read the material. Write `brief.md`. When the product appears in scene B and its photo is missing, stop and list it: never a stock or generated product in its place.
2. Read the video-prompts skill and, for each model in `{{VIDEO_MODEL}}`, its section of `skills/video-prompts/reference.md`.
3. Fill both start-frame prompts below (skip either when `frames/` or `scenes/` holds it).
4. Fill both neutral motion prompts below (3 s each), then write the result once per model in that model's shape: the same beats, camera and closing block; only the layout and tags change.
5. Write the avoid list, the take plan and `handoff.md`.
6. If takes are in `assets/takes/`: import them into FilmCraft (`file.import` with `paths`, then `timeline.place`), export a frame every 0.5 s (`file.exportFrame`), judge motion first and look second against **Checks**, choose one take, write `review.md`. Check the commands with `app_commands` first.
7. Review the prompts against **Checks** and fix them.

## Start frames

**Clip A, first frame**

```text
{{SCENE_A}}, medium shot from eye level, the side of the frame toward the {{WHIP_DIRECTION}} open and uncluttered. Even, soft light. No text or logos.
```

**Clip B, first frame**

```text
{{SCENE_B}}, {{SUBJECT_B}} in the center, the same eye-level height and lens as the previous frame, framed slightly off center against the {{WHIP_DIRECTION}} so the composition continues the direction of the pan. Its own light. No text or logos except the product's own printed label from Image 1.
```

## Motion prompts

**Clip A**

```text
Look: the light of scene A; handheld steady, then a fast pan.
Clip: a calm hold on the scene that ends in a fast whip pan to the {{WHIP_DIRECTION}}.
Beat 1 (0.0–2.0 s): the camera drifts very slightly to the {{WHIP_DIRECTION}} across the scene.
Beat 2 (2.0–3.0 s): the camera whips hard to the {{WHIP_DIRECTION}}, the image streaking into a horizontal motion blur that fills the whole frame by the last frame.
Audio: quiet room tone, then a short rush of air on the whip. No music, no speech.
Objects keep their shapes until the blur. No on-screen text, captions, logo or watermark.
```

**Clip B**

```text
Look: the light of scene B; a fast pan settling into a steady hold.
Clip: the shot arrives out of a fast whip pan to the {{WHIP_DIRECTION}} and settles on {{SUBJECT_B}}.
Beat 1 (0.0–1.0 s): the frame starts in a full horizontal motion blur moving to the {{WHIP_DIRECTION}} and decelerates quickly as the scene comes into focus.
Beat 2 (1.0–3.0 s): the camera settles and drifts gently in toward {{SUBJECT_B}}, light glinting on its edge.
Audio: the tail of a rush of air, then a calm room tone. No music, no speech.
{{SUBJECT_B}} keeps its exact shape and label once in focus. No on-screen text, captions, logo or watermark.
```

## Avoid

For a negative field, where the tool has one; otherwise the closing blocks above already state the clean result.

```text
blur in the wrong direction, camera reversing, scene morphing during the pan, objects duplicating, text, watermark
```

## Craft rules

- Both clips pan in the same direction; the direction is written into `brief.md` and `prompts.md` so it is never swapped.
- The cut goes on the blurriest frame of both clips; the whoosh peaks exactly on the cut.
- If no take ends in a clean blur, the calm parts are kept and the whip is built in the edit; `review.md` says so.
- Only what moves goes into the motion prompt; the start frame is not described again.
- Per clip: a 2.0 s calm beat and a 1.0 s whip beat (clip A), or a 1.0 s arrival and a 2.0 s settle (clip B), adding up to 3.0 s; the whip is the only fast move.
- No text, logo or subtitles in the clip; the label is never generated. A label that swims is replaced by the real packshot in the edit.
- One tool and one model for the whole video; 2–3 takes, one change between takes (the verb, the move, the length).

## Checks

- Prompts: the beats add up to `{{LENGTH}}`; one moving verb and at most one camera move per beat; the pan direction the same in both clips; no aspect ratio in any prompt text; the closing block on every prompt; every model's version has the same beats and camera move.
- Takes (in `review.md`): both clips pan the same way and the blur runs that way; clip A ends and clip B starts in a full-frame horizontal blur, the camera never reversing; objects keep their shapes until the blur and nothing morphs or duplicates; in clip B the subject keeps its shape and label once in focus; the blurriest frame of each clip noted.
