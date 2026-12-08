---
name: Drone / establishing shot
category: Storyboard & motion
description: Writes the start-frame and motion prompts for a slow drone glide that opens on a place (5–8 s, 16:9), for the first shot of a brand film or an opening, for each of the user's video models, in prompts.md with a handoff. The user generates the frame and clips in their own AI image and video tools; a real place comes only from the user's own photo. Takes already in the folder are reviewed.
skills: video-prompts, ai-commercial, storyboard
plan_first: false
generator: true
---
Write the prompts for a `{{LENGTH}}` establishing shot over `{{LOCATION}}`: an aerial start frame at `{{TIME_OF_DAY}}` (or the user's own aerial photo), then an image-to-video prompt in which a drone glides forward and descends toward `{{FOCAL_POINT}}`, written for every model in `{{VIDEO_MODEL}}`. Use the video-prompts skill (its `reference.md` for each model's shape), ai-commercial for the generated shot and storyboard for where it opens the film.

## Inputs

- `{{LOCATION}}` — the place: its landscape, buildings and character (required). A real, named place only from the user's own photo or footage; otherwise a generic, fictional place.
- `{{FOCAL_POINT}}` — what the drone descends toward: a building, a crossing, a shopfront (optional; default: the most distinctive feature of the place).
- `{{TIME_OF_DAY}}` — the hour and light (optional; default: golden hour, low warm sun from the right).
- `{{VIDEO_MODEL}}` — the AI video tool and model(s) the user generates with, name and version (required; without it, write the neutral shape and mark the model MISSING).
- `{{IMAGE_TOOL}}` — the AI image tool for the start frame (optional; default: any tool that takes a reference image).
- `{{LENGTH}}` — 5, 6 or 8 s (default 6 s).
- `{{ASPECT_RATIO}}` — 16:9 (default); a 9:16 version is reframed in the edit, never generated twice.
- `{{SLUG}}` — the short name every file starts with (default: from the place or the brand).
- Material in `{{MATERIAL_FOLDER}}`:
  - `location/` — the user's own aerial photo or footage of the real place (optional: Image 1; with it, the prompt writes only the motion).
  - `frames/` — an approved start frame, if the user already has one (then no start-frame prompt is written).
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the user's takes, when there already are some.

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for each choice, MISSING for each gap.
2. `prompts.md` — the start-frame prompt (or the note that Image 1 is the user's photo); the motion prompt for each model in `{{VIDEO_MODEL}}`; the avoid list; tool, model, settings and media order; takes A–C and the one thing each changes.
3. `handoff.md` — generate the start frame in `{{IMAGE_TOOL}}` with the prompt, or use the user's own photo as the start frame; approve it only when there are no readable signs or recognisable landmarks it should not have; put it in `frames/`; then 2–3 takes per model from that frame, named `{{SLUG}}_drone_<model>_take-a.mp4` …, into `assets/takes/`.
4. `review.md` — only when takes are already in `assets/takes/`: frames every 0.5 s, the verdict per take in one line, the chosen take and why.

## Work plan

1. Read the material. Write `brief.md`. When `{{LOCATION}}` is a real, named place and `location/` is empty, the frame stays a generic place and `brief.md` says it may not be presented as the real one.
2. Read the video-prompts skill and, for each model in `{{VIDEO_MODEL}}`, its section of `skills/video-prompts/reference.md`.
3. Fill the start-frame prompt below, unless `location/` or `frames/` holds the start frame.
4. Fill the neutral motion prompt below for `{{LENGTH}}`, then write the result once per model in that model's shape: the same beats, camera and closing block; only the layout and tags change.
5. Write the avoid list, the take plan and `handoff.md`.
6. If takes are in `assets/takes/`: import them into FilmCraft (`file.import` with `paths`, then `timeline.place`), export a frame every 0.5 s (`file.exportFrame`), judge motion first and look second against **Checks**, choose one take, write `review.md`. Check the commands with `app_commands` first.
7. Review the prompts against **Checks** and fix them.

## Start frame

```text
High aerial photograph at {{TIME_OF_DAY}} over {{LOCATION}}, camera about 80 metres up looking forward and slightly down, a line in the landscape leading the eye toward {{FOCAL_POINT}} and the horizon, soft haze in the distance, long shadows from the low sun. No text, signs or logos. No recognisable landmark unless it is in the user's own photo.
```

## Motion prompt

Neutral shape for 6 s; for 5 s the beats are 0.0–2.5 and 2.5–5.0 s; for 8 s add Beat 3 (6.0–8.0 s): the glide levels out and holds over the focal point.

```text
Look: {{TIME_OF_DAY}}, soft haze, wide and calm; a smooth drone glide.
Clip: the drone glides forward over the place and slowly descends toward {{FOCAL_POINT}}.
Beat 1 (0.0–3.0 s): the drone is already flying forward at a slow, steady speed, the ground passing below.
Beat 2 (3.0–6.0 s): the forward glide continues as the drone descends gently and tilts up a little, {{FOCAL_POINT}} growing larger in the center of the frame.
Audio: soft wind and the quiet ambience of the place. No music, no speech.
Buildings keep their shapes and positions; roads, rivers and lines in the landscape stay continuous. No flicker in the light. No on-screen text, captions, logo or watermark.
```

## Avoid

For a negative field, where the tool has one; otherwise the closing block above already states the clean result.

```text
buildings morphing, roads bending, duplicated buildings, sudden camera turns, flicker, birds appearing suddenly, text, watermark
```

## Craft rules

- A generated place is never presented as a real one: an opening in a real town, a real shop or a real venue uses the user's own aerial photo or footage as Image 1.
- From a real photo, the model extends the view well: write only the motion.
- Generate 16:9 once; the 9:16 version is reframed in the edit.
- Only what moves goes into the motion prompt; the start frame is not described again.
- Beats of 2.5–3 s (a closing 2.0 s beat for 8 s), the first already underway, adding up to `{{LENGTH}}`; one smooth glide for the whole clip.
- No text, logo or subtitles in the clip: text is set in the edit.
- One tool and one model for the whole video; 2–3 takes, one change between takes (the verb, the move, the length).

## Checks

- Prompts: the beats add up to `{{LENGTH}}`; one moving verb and at most one camera move per beat; no aspect ratio in any prompt text; the closing block on every prompt; every model's version has the same beats and camera move.
- Takes (in `review.md`): buildings keep their shapes and positions and roads do not bend; lines in the landscape stay continuous and nothing is duplicated; one smooth glide with no sudden turns; no flicker, birds appearing suddenly, readable signs, landmarks not in the user's photo, text or watermark.
