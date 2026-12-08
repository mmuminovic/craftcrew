---
name: Macro detail (texture and material)
category: Storyboard & motion
description: Writes the start-frame and motion prompts for a macro slider shot along one detail of the product (a seam, a texture, an edge, a finish) as proof of quality, 3–5 s in any format, for each of the user's video models, in prompts.md with a handoff. The user generates the frame and clips in their own AI image and video tools; takes already in the folder are reviewed.
skills: video-prompts, product-scenes, broll-cutaways
plan_first: false
generator: true
---
Write the prompts for a `{{LENGTH}}` macro shot of `{{DETAIL}}` on `{{PRODUCT}}`: an extreme close-up start frame with raking light, then an image-to-video prompt in which a slow slider glides along the detail while the focus travels, written for every model in `{{VIDEO_MODEL}}`. Use the video-prompts skill (its `reference.md` for each model's shape), product-scenes for the close-up and broll-cutaways when the details become cutaways.

## Inputs

- `{{PRODUCT}}` — the product as one exact noun phrase (its name and what it is), written once and used identically in every prompt (required).
- `{{DETAIL}}` — the one detail filmed, as it really is on the product: a seam, a texture, an edge, a finish, the product itself as a swirl or drop (required; one detail per prompt, up to five prompts for a b-roll set).
- `{{BACKGROUND_TONE}}` — the tone around the detail (optional; default: neutral tones matching the product).
- `{{VIDEO_MODEL}}` — the AI video tool and model(s) the user generates with, name and version (required; without it, write the neutral shape and mark the model MISSING).
- `{{IMAGE_TOOL}}` — the AI image tool for the start frame (optional; default: any tool that takes a reference image).
- `{{LENGTH}}` — 3, 4 or 5 s (default 5 s).
- `{{ASPECT_RATIO}}` — any (default 16:9); a setting in the tool, never prompt text.
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — a sharp photo of the real product with `{{DETAIL}}` visible, close enough to read its texture (required: Image 1).
  - `footage/` — the user's own macro shots of the product, if any (a real macro beats a generated one: write prompts only for details not covered).
  - `frames/` — an approved start frame, if the user already has one (then no start-frame prompt is written).
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the user's takes, when there already are some.

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for each choice, MISSING for each gap.
2. `prompts.md` — the start-frame prompt with its media, one per detail; the motion prompt for each model in `{{VIDEO_MODEL}}`; the avoid list; tool, model, settings and media order; takes A–C and the one thing each changes.
3. `handoff.md` — generate the start frame in `{{IMAGE_TOOL}}` with Image 1 and the prompt; approve it only when the material and color match the photo; put it in `frames/`; then 2–3 takes per model from that frame, named `{{SLUG}}_macro_<model>_take-a.mp4` …, into `assets/takes/`.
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

```text
Extreme macro photograph of {{DETAIL}} of {{PRODUCT}} from Image 1, filling most of the frame. Very shallow depth of field: a thin sharp plane across the center, foreground and background melting into soft blur. Raking side light from the right that brings out every ridge and fibre. Neutral {{BACKGROUND_TONE}} tones. Material and color exactly as in Image 1. No text or logo.
```

## Motion prompt

Neutral shape for 5 s; for 4 s the beats are 0.0–2.0 and 2.0–4.0 s; for 3 s, one beat 0.0–3.0 s with the slide only.

```text
Look: macro, very shallow focus, raking light; a slow, precise slider move.
Clip: a macro slider shot glides along {{DETAIL}} while the focus plane travels with it.
Beat 1 (0.0–2.5 s): the camera is already sliding slowly to the left, a few millimetres per second; the sharp plane drifts across the texture.
Beat 2 (2.5–5.0 s): the slide continues and the focus racks gently forward to the nearest edge, the raking light catching each ridge as it passes.
Audio: near silence with a soft studio air tone. No music, no speech.
The material keeps its exact texture and color throughout; the surface stays solid and continuous. No flicker, no crawling texture. No on-screen text, captions, logo or watermark.
```

## Avoid

For a negative field, where the tool has one; otherwise the closing block above already states the clean result.

```text
crawling texture, boiling surface, morphing pattern, focus pumping, dust specks appearing, text, watermark
```

## Craft rules

- A texture that crawls or boils means the move is too fast: the next take halves the speed.
- The detail shown is the product's real detail; nothing is added to make it look finer than it is.
- For a b-roll set (skill broll-cutaways), every detail gets its own prompt in the same light and the same slider direction.
- Only what moves goes into the motion prompt; the start frame is not described again.
- Beats of 2–3 s (one beat for 3 s), the first already underway, adding up to `{{LENGTH}}`; one camera move for the whole clip.
- No text, logo or subtitles in the clip: text is set in the edit.
- One tool and one model for the whole video; 2–3 takes, one change between takes (the verb, the move, the length).

## Checks

- Prompts: the beats add up to `{{LENGTH}}`; one moving verb and at most one camera move per beat; `{{PRODUCT}}` written identically everywhere; no aspect ratio in any prompt text; the closing block on every prompt; every model's version has the same beats and camera move.
- Takes (in `review.md`): the material keeps its exact texture and color and the surface stays solid; no crawling, boiling or morphing pattern; the focus racks smoothly without pumping; no dust specks, flicker, text or watermark.
