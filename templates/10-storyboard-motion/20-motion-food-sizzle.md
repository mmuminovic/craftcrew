---
name: Food sizzle
category: Storyboard & motion
description: Writes the start-frame and motion prompts for a real dish searing with backlit steam under a slow push-in (4–6 s), for restaurants, delivery, recipes or food products, for each of the user's video models, in prompts.md with a handoff. The user generates the frame and clips in their own AI image and video tools, from a photo of the real dish; takes already in the folder are reviewed.
skills: video-prompts, product-scenes, ai-commercial
plan_first: false
generator: true
---
Write the prompts for a `{{LENGTH}}` sizzle shot of `{{DISH}}`: a start frame of the dish searing in `{{COOKWARE}}`, made from the user's own photo of it, then an image-to-video prompt in which oil pops, steam curls through the backlight and the camera pushes in, written for every model in `{{VIDEO_MODEL}}`. Use the video-prompts skill (its `reference.md` for each model's shape), product-scenes for the set and ai-commercial for the generated shot.

## Inputs

- `{{DISH}}` — the dish as it is on the menu, its real ingredients and its real portion (required).
- `{{COOKWARE}}` — what it cooks in (optional; default: a black cast-iron pan on a flame).
- `{{BRAND}}` — the restaurant or the food brand (optional; for the brief, never shown generated).
- `{{VIDEO_MODEL}}` — the AI video tool and model(s) the user generates with, name and version (required; without it, write the neutral shape and mark the model MISSING).
- `{{IMAGE_TOOL}}` — the AI image tool for the start frame (optional; default: any tool that takes a reference image).
- `{{LENGTH}}` — 4, 5 or 6 s (default 5 s).
- `{{ASPECT_RATIO}}` — 9:16 or 4:5 (default 9:16); a setting in the tool, never prompt text.
- `{{SLUG}}` — the short name every file starts with (default: from the dish).
- Material in `{{MATERIAL_FOLDER}}`:
  - `dish/` — a photo of the real dish as it is served or cooked (required: Image 1).
  - `frames/` — an approved start frame, if the user already has one (then no start-frame prompt is written).
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the user's takes, when there already are some.

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for each choice, MISSING for each gap.
2. `prompts.md` — the start-frame prompt with its media; the motion prompt for each model in `{{VIDEO_MODEL}}`; the avoid list; tool, model, settings and media order; takes A–C and the one thing each changes.
3. `handoff.md` — generate the start frame in `{{IMAGE_TOOL}}` with Image 1 and the prompt; approve it only when the dish, its ingredients and its portion match the photo; put it in `frames/`; then 2–3 takes per model from that frame, named `{{SLUG}}_sizzle_<model>_take-a.mp4` …, into `assets/takes/`.
4. `review.md` — only when takes are already in `assets/takes/`: frames every 0.5 s, the verdict per take in one line, the chosen take and why.

## Work plan

1. Read the material. Write `brief.md`. If the photo of the dish is missing, stop and list it: never a generated dish standing in for the real one.
2. Read the video-prompts skill and, for each model in `{{VIDEO_MODEL}}`, its section of `skills/video-prompts/reference.md`.
3. Fill the start-frame prompt below (skip it when `frames/` holds an approved frame).
4. Fill the neutral motion prompt below for `{{LENGTH}}`, then write the result once per model in that model's shape: the same beats, camera and closing block; only the layout and tags change.
5. Write the avoid list, the take plan and `handoff.md`.
6. If takes are in `assets/takes/`: import them into FilmCraft (`file.import` with `paths`, then `timeline.place`), export a frame every 0.5 s (`file.exportFrame`), judge motion first and look second against **Checks**, choose one take, write `review.md`. Check the commands with `app_commands` first.
7. Review the prompts against **Checks** and fix them.

## Start frame

```text
Close food photograph of {{DISH}} from Image 1 searing in {{COOKWARE}}, oil already glistening and tiny bubbles around the edges, wisps of steam rising, a wooden spatula resting on the rim. Three-quarter view slightly above, 60 mm lens look, dark slate background, warm key light from behind left backlighting the steam. Appetising, real textures, nothing glossy or plastic. The dish, its ingredients and its portion exactly as in Image 1. No text or logos.
```

## Motion prompt

Neutral shape for 5 s; for 4 s the beats are 0.0–2.0 and 2.0–4.0 s, for 6 s 0.0–3.0 and 3.0–6.0 s.

```text
Look: warm, backlit steam, rich contrast; a slow push-in.
Clip: {{DISH}} sizzles while the camera moves closer.
Beat 1 (0.0–2.5 s): the camera is already pushing in slowly; oil pops in small bursts around the food and steam curls upward through the backlight.
Beat 2 (2.5–5.0 s): the spatula turns one piece over, revealing a deep golden sear, and a fresh puff of steam rises as the push-in ends on a close-up.
Audio: loud, crisp sizzle and small oil pops, the soft scrape of the wooden spatula. No music, no speech.
The food keeps its real shape and texture; steam behaves naturally and rises. The cookware stays the same size. No on-screen text, captions, logo or watermark.
```

## Avoid

For a negative field, where the tool has one; otherwise the closing block above already states the clean result.

```text
food morphing, extra pans, steam falling, plastic-looking food, melting utensils, hands appearing, text, watermark
```

## Craft rules

- Only a real dish from the menu, at its real portion: nothing the business does not sell, nothing embellished.
- The user's own photo of the dish is the start frame's reference; the model adds only the steam and the motion.
- Sound is half of this shot: when the tool makes sound, the sizzle is kept in the edit and the music ducks under it.
- A dish that does not sear (a salad, a dessert) does not take this shot: `brief.md` says so.
- Only what moves goes into the motion prompt; the start frame is not described again.
- Two beats of 2–3 s, the first already underway, adding up to `{{LENGTH}}`; one camera move for the whole clip.
- No text, logo or subtitles in the clip: text is set in the edit.
- One tool and one model for the whole video; 2–3 takes, one change between takes (the verb, the move, the length).

## Checks

- Prompts: the beats add up to `{{LENGTH}}`; one moving verb and at most one camera move per beat; `{{DISH}}` written identically everywhere; no aspect ratio in any prompt text; the closing block on every prompt; every model's version has the same beats and camera move.
- Takes (in `review.md`): the food keeps its real shape and texture, never plastic or morphing; the steam rises and never falls; the cookware stays the same size with no extra pans; utensils do not melt and no hands appear; the dish and portion match the photo; the sizzle usable when the tool makes sound.
