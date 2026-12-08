---
name: Hero slow-motion
category: Storyboard & motion
description: Writes the start-frame and motion prompts for the climax of an ad: the product in one action in slow motion, with water, powder or paint reacting around it (4–5 s), for each of the user's video models, in prompts.md with a handoff. The user generates the frame and clips in their own AI image and video tools; takes already in the folder are reviewed.
skills: video-prompts, ai-commercial, spec-ad
plan_first: false
generator: true
---
Write the prompts for a `{{LENGTH}}` hero slow-motion shot of `{{PRODUCT}}`: a low-angle start frame at the instant before `{{HERO_ACTION}}`, then an image-to-video prompt in which that one action plays out in slow motion while `{{ELEMENT}}` reacts and the camera slides sideways, written for every model in `{{VIDEO_MODEL}}`. Use the video-prompts skill (its `reference.md` for each model's shape), ai-commercial for the hero shot and spec-ad for placing it on the strongest hit.

## Inputs

- `{{PRODUCT}}` — the product as one exact noun phrase (its name and what it is), written once and used identically in every prompt (required).
- `{{HERO_ACTION}}` — the one thing the product does, as it really does it in use (required; one event only).
- `{{ELEMENT}}` — what reacts around it: water, powder, paint, dust, crumbs (optional; default: from the action).
- `{{SETTING}}` — the place and light behind it (optional; default: a soft blur in a dawn light).
- `{{VIDEO_MODEL}}` — the AI video tool and model(s) the user generates with, name and version (required; without it, write the neutral shape and mark the model MISSING).
- `{{IMAGE_TOOL}}` — the AI image tool for the start frame (optional; default: any tool that takes a reference image).
- `{{LENGTH}}` — 4 or 5 s (default 5 s).
- `{{ASPECT_RATIO}}` — 16:9 or 9:16 (default 16:9); a setting in the tool, never prompt text.
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — sharp photos of the real product from the angle of the action, its marks readable (required: Image 1).
  - `frames/` — an approved start frame, if the user already has one (then no start-frame prompt is written).
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the user's takes, when there already are some.

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for each choice, MISSING for each gap.
2. `prompts.md` — the start-frame prompt with its media; the motion prompt for each model in `{{VIDEO_MODEL}}`; the avoid list; tool, model, settings and media order; takes A–C and the one thing each changes.
3. `handoff.md` — generate the start frame in `{{IMAGE_TOOL}}` with Image 1 and the prompt; approve it only when the product's shape and marks match the photo; put it in `frames/`; then 2–3 takes per model from that frame, named `{{SLUG}}_hero-slowmo_<model>_take-a.mp4` …, into `assets/takes/`.
4. `review.md` — only when takes are already in `assets/takes/`: frames every 0.5 s, the verdict per take in one line, the chosen take and why, the exact frame of contact or peak.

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
Low-angle action photograph: {{PRODUCT}} from Image 1 at the instant just before {{HERO_ACTION}}, the first traces of {{ELEMENT}} already lifting around it. Fast shutter look, crisp product detail, a strong backlight that makes every particle catch the light, the background a soft blur of {{SETTING}}. The product exactly as in Image 1, at its real size and proportions. No text or logo except the product's own printed marks from Image 1.
```

## Motion prompt

Neutral shape for 5 s; for 4 s the beats are 0.0–2.0 and 2.0–4.0 s.

```text
Look: dramatic backlight, ultra slow motion with crisp detail; the camera tracks slowly sideways at product height.
Clip: in extreme slow motion, {{HERO_ACTION}} while {{ELEMENT}} sprays outward.
Beat 1 (0.0–2.5 s): in slow motion the action begins and a fan of {{ELEMENT}} spreads outward, each particle catching the light.
Beat 2 (2.5–5.0 s): the action completes at the same slow speed, {{ELEMENT}} hanging in the air, as the camera keeps sliding sideways.
Audio: a deep, slowed-down impact and a long, airy rush. No music, no speech.
Real physics at slow speed: everything falls in arcs, the product flexes only where it really bends and keeps its exact shape and marks. No on-screen text, captions, logo or watermark.
```

## Avoid

For a negative field, where the tool has one; otherwise the closing block above already states the clean result.

```text
speed ramp jumps, particles flowing upward, product melting, extra products, shape change, motion stutter, text, watermark
```

## Craft rules

- One event per clip: an impact, a splash and a turn in the same clip break the slow motion.
- The action is what the product really does; no performance it does not have.
- Only the slow part is generated; a speed ramp (normal, slow, normal) is made in the edit.
- The frame of contact is where the strongest hit of the music goes: note it in `review.md`.
- Only what moves goes into the motion prompt; the start frame is not described again.
- Two beats of 2–3 s, the first already underway, adding up to `{{LENGTH}}`; one camera move for the whole clip. One even slow speed for the whole clip.
- No text, logo or subtitles in the clip; the label is never generated. A label that swims is replaced by the real packshot in the edit.
- One tool and one model for the whole video; 2–3 takes, one change between takes (the verb, the move, the length).

## Checks

- Prompts: the beats add up to `{{LENGTH}}`; one moving verb and at most one camera move per beat; `{{PRODUCT}}` written identically everywhere; no aspect ratio in any prompt text; the closing block on every prompt; every model's version has the same beats and camera move.
- Takes (in `review.md`): one event at one even slow speed, no speed jumps or stutter; real physics, nothing flowing upward; the product flexing only where it really bends and keeping its shape and marks; no extra products, text or watermark; the frame of contact noted.
