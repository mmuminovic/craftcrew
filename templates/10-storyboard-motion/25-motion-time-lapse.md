---
name: Time-lapse (day into dusk)
category: Storyboard & motion
description: Writes the start-frame and motion prompts for a locked-off time-lapse from late afternoon into dusk in front of a place (5–6 s), to show time passing, for each of the user's video models, in prompts.md with a handoff. The user generates the frame and clips in their own AI image and video tools; a real place comes only from the user's own photo. Takes already in the folder are reviewed.
skills: video-prompts, promo-video, storyboard
plan_first: false
generator: true
---
Write the prompts for a `{{LENGTH}}` time-lapse of `{{LOCATION}}`: an eye-level start frame in late afternoon (or the user's own photo of the place), then an image-to-video prompt in which clouds race, shadows slide and `{{EVENING_LIGHT}}` comes on at dusk, written for every model in `{{VIDEO_MODEL}}`. Use the video-prompts skill (its `reference.md` for each model's shape), promo-video for the cut it bridges and storyboard for where it sits.

## Inputs

- `{{LOCATION}}` — what the camera faces: a shopfront, a street, a venue, a skyline (required). A real place only from the user's own photo; otherwise a generic, fictional one.
- `{{EVENING_LIGHT}}` — what lights up at dusk: windows, a sign, street lamps (optional; default: the windows, warm from inside).
- `{{VIDEO_MODEL}}` — the AI video tool and model(s) the user generates with, name and version (required; without it, write the neutral shape and mark the model MISSING).
- `{{IMAGE_TOOL}}` — the AI image tool for the start frame (optional; default: any tool that takes a reference image).
- `{{LENGTH}}` — 5 or 6 s (default 6 s).
- `{{ASPECT_RATIO}}` — 16:9 or 9:16 (default 16:9); a setting in the tool, never prompt text.
- `{{SLUG}}` — the short name every file starts with (default: from the place or the brand).
- Material in `{{MATERIAL_FOLDER}}`:
  - `location/` — the user's own photo of the real place, taken in daylight from where the camera stands (optional: Image 1; its sign is the only sign that may appear).
  - `frames/` — an approved start frame, if the user already has one (then no start-frame prompt is written).
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the user's takes, when there already are some.

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for each choice, MISSING for each gap.
2. `prompts.md` — the start-frame prompt (or the note that Image 1 is the user's photo); the motion prompt for each model in `{{VIDEO_MODEL}}`; the avoid list; tool, model, settings and media order; takes A–C and the one thing each changes.
3. `handoff.md` — generate the start frame in `{{IMAGE_TOOL}}` with the prompt, or use the user's own photo as the start frame; approve it only when there are no readable signs or brand names except the real ones in the user's photo; put it in `frames/`; then 2–3 takes per model from that frame, named `{{SLUG}}_time-lapse_<model>_take-a.mp4` …, into `assets/takes/`.
4. `review.md` — only when takes are already in `assets/takes/`: frames every 0.5 s, the verdict per take in one line, the chosen take and why.

## Work plan

1. Read the material. Write `brief.md`. When `{{LOCATION}}` is a real place and `location/` is empty, the frame stays a generic place and `brief.md` says it may not be presented as the real one.
2. Read the video-prompts skill and, for each model in `{{VIDEO_MODEL}}`, its section of `skills/video-prompts/reference.md`.
3. Fill the start-frame prompt below, unless `location/` or `frames/` holds the start frame.
4. Fill the neutral motion prompt below for `{{LENGTH}}`, then write the result once per model in that model's shape: the same beats, camera and closing block; only the layout and tags change.
5. Write the avoid list, the take plan and `handoff.md`.
6. If takes are in `assets/takes/`: import them into FilmCraft (`file.import` with `paths`, then `timeline.place`), export a frame every 0.5 s (`file.exportFrame`), judge motion first and look second against **Checks**, choose one take, write `review.md`. Check the commands with `app_commands` first.
7. Review the prompts against **Checks** and fix them.

## Start frame

```text
Wide eye-level photograph of {{LOCATION}} in late afternoon, clouds in a blue sky above, warm sun on the facades, the interiors dim. A generic place with no readable signs or brand names. No text or logos.
```

## Motion prompt

Neutral shape for 6 s; for 5 s the beats are 0.0–2.5 and 2.5–5.0 s.

```text
Look: time-lapse, locked-off tripod camera, light changing from day to evening.
Clip: a locked-off time-lapse of {{LOCATION}} from late afternoon into dusk.
Beat 1 (0.0–3.0 s): clouds race across the sky and shadows slide quickly across the facades as the sun lowers.
Beat 2 (3.0–6.0 s): the sky deepens to blue dusk and {{EVENING_LIGHT}} comes on warm, blurred streaks of passers-by flicking past.
Audio: a fast, compressed ambience of the place. No music, no speech.
The camera does not move; every building keeps its exact shape, windows and proportions. Light changes smoothly. No on-screen text, captions, logo or watermark.
```

## Avoid

For a negative field, where the tool has one; otherwise the closing block above already states the clean result.

```text
building morphing, camera shake, window count changing, sudden cuts, readable signs, recognisable faces, text, watermark
```

## Craft rules

- For a real place, the user's own photo is the start frame and its real sign the only sign; a generated place is never presented as a real one.
- Passers-by stay blurred streaks, never recognisable faces.
- The time-lapse bridges two states (before and after, closed and open) best on a music cut.
- Only what moves goes into the motion prompt; the start frame is not described again.
- Two beats of 2.5–3 s adding up to `{{LENGTH}}`; the camera locked off for the whole clip, only the light and the sky change.
- No text, logo or subtitles in the clip: text is set in the edit.
- One tool and one model for the whole video; 2–3 takes, one change between takes (the verb, the move, the length).

## Checks

- Prompts: the beats add up to `{{LENGTH}}`; one moving verb and at most one camera move per beat; no aspect ratio in any prompt text; the closing block on every prompt; every model's version has the same beats and camera move.
- Takes (in `review.md`): the camera never moving or shaking; every building keeping its shape, windows and proportions, the window count unchanged; the light changing smoothly with no sudden cuts; passers-by blurred, no recognisable faces; no readable signs except a real one from the user's photo, no text or watermark.
