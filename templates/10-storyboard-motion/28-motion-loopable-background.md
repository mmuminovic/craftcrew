---
name: Loopable background (seamless loop)
category: Storyboard & motion
description: Writes the frame and motion prompts for a seamless looping background in the brand's colors (4–8 s), for text, an end card, a web hero, in-store screens or stories, for each of the user's video models, in prompts.md with a handoff. The user generates the frame and clips in their own AI image and video tools; takes already in the folder are reviewed.
skills: video-prompts, social-formats, graphic-design
plan_first: false
generator: true
---
Write the prompts for a `{{LENGTH}}` seamless loop of `{{MOTIF}}` in `{{PRIMARY_COLOR}}` and `{{ACCENT_COLOR}}`: one frame used as both the start and the end frame, then an image-to-video prompt in which the motion runs at one slow speed and returns exactly to the first arrangement, written for every model in `{{VIDEO_MODEL}}`. Use the video-prompts skill (its `reference.md` for each model's shape and which models take an end frame), social-formats for the formats and graphic-design for the text area.

## Inputs

- `{{PRIMARY_COLOR}}` and `{{ACCENT_COLOR}}` — the brand's colors as exact HEX values, from `brand/` or `brand.json` (required; never guessed).
- `{{MOTIF}}` — what moves (optional; default: soft, flowing satin-like waves).
- `{{TEXT_AREA}}` — where text will sit on the loop (optional; default: the center).
- `{{BRAND}}` — the brand (optional; for the brief).
- `{{VIDEO_MODEL}}` — the AI video tool and model(s) the user generates with, name and version (required; without it, write the neutral shape and mark the model MISSING).
- `{{IMAGE_TOOL}}` — the AI image tool for the start frame (optional; default: any tool that takes a reference image).
- `{{LENGTH}}` — 4, 6 or 8 s (default 6 s).
- `{{ASPECT_RATIO}}` — 9:16 or 16:9 (default 16:9); a setting in the tool, never prompt text.
- `{{SLUG}}` — the short name every file starts with (default: from the brand).
- Material in `{{MATERIAL_FOLDER}}`:
  - `brand/` — `brand.json` or the brand guide with the HEX colors (required).
  - `frames/` — an approved start frame, if the user already has one (then no start-frame prompt is written).
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the user's takes, when there already are some.

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for each choice, MISSING for each gap.
2. `prompts.md` — the frame prompt (start and end frame); the motion prompt for each model in `{{VIDEO_MODEL}}`; the avoid list; tool, model, settings and media order; takes A–C and the one thing each changes.
3. `handoff.md` — generate the frame in `{{IMAGE_TOOL}}` with the prompt; approve it only when the colors match the brand and the text area is calm; put it in `frames/` and pass it as both the start and the end frame; then 2–3 takes per model from that frame, named `{{SLUG}}_loop_<model>_take-a.mp4` …, into `assets/takes/`.
4. `review.md` — only when takes are already in `assets/takes/`: frames every 0.5 s, the verdict per take in one line, the chosen take and why, and whether the last frame joins the first without a jump.

## Work plan

1. Read the material. Write `brief.md`. Without the brand's HEX colors, stop and list them: the colors are never guessed.
2. Read the video-prompts skill and, for each model in `{{VIDEO_MODEL}}`, its section of `skills/video-prompts/reference.md`.
3. Fill the frame prompt below (skip it when `frames/` holds an approved frame).
4. Fill the neutral motion prompt below for `{{LENGTH}}`, then write the result once per model in that model's shape: the same beats, camera and closing block; only the layout and tags change.
5. Write the avoid list, the take plan and `handoff.md`.
6. If takes are in `assets/takes/`: import them into FilmCraft (`file.import` with `paths`, then `timeline.place`), export a frame every 0.5 s (`file.exportFrame`), judge motion first and look second against **Checks**, choose one take, write `review.md`. Check the commands with `app_commands` first.
7. Review the prompts against **Checks** and fix them.

## Frame

The same image is the start frame and the end frame.

```text
Abstract background of {{MOTIF}} in {{PRIMARY_COLOR}} and {{ACCENT_COLOR}}, gentle diagonal folds from bottom left to top right, a subtle sheen along each crest, smooth gradients with no hard edges. Calm, premium, minimal. The {{TEXT_AREA}} evenly toned and quiet so text can sit on it. No objects, no text, no logos.
```

## Motion prompt

Neutral shape for 6 s, with the same image as start and end frame; for 4 s the beats are 0.0–2.0 and 2.0–4.0 s; for 8 s, 0.0–3.0, 3.0–6.0 and a last beat 6.0–8.0 s in which the folds settle back.

```text
Look: soft, even light; a fixed camera.
Clip: a seamless loop of {{MOTIF}} rolling slowly and returning exactly to where it began.
Beat 1 (0.0–3.0 s): the folds roll slowly and continuously toward the top right, the sheen gliding along each crest.
Beat 2 (3.0–6.0 s): the same slow rolling continues at the same speed and the folds settle back into exactly the arrangement of the first frame.
Audio: silence.
One constant, slow speed from start to end with no acceleration; the colors stay exactly {{PRIMARY_COLOR}} and {{ACCENT_COLOR}}. The last frame matches the first frame. No on-screen text, captions, logo or watermark.
```

## Avoid

For a negative field, where the tool has one; otherwise the closing block above already states the clean result.

```text
speed change, color shift, hard edges, objects appearing, banding, flicker, text, watermark
```

## Craft rules

- A true loop needs a model that takes a start and an end frame; without one, the loop is made in the edit by crossfading the last second over the first, and `handoff.md` says so.
- Models shift the tone slightly: the colors are written as exact HEX values and compared on the exported frames.
- The background is never more interesting than the text on it: slow motion and low contrast in the text area.
- Only what moves goes into the motion prompt; the start frame is not described again.
- Beats of 2–3 s adding up to `{{LENGTH}}`, the last one returning to the first frame; the camera fixed for the whole clip.
- No text, logo or subtitles in the clip: text is set in the edit.
- One tool and one model for the whole video; 2–3 takes, one change between takes (the verb, the move, the length).

## Checks

- Prompts: the beats add up to `{{LENGTH}}`; one moving verb and at most one camera move per beat; the colors written as their exact values; no aspect ratio in any prompt text; the closing block on every prompt; every model's version has the same beats and camera move.
- Takes (in `review.md`): one constant slow speed with no acceleration; the colors compared with the brand's HEX values on exported frames (a swatch frame beside them in FigCraft); no hard edges, banding, objects or flicker; the last frame joining the first without a jump; the text area calm and low in contrast.
