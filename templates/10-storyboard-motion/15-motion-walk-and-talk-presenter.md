---
name: Walk-and-talk presenter (fictional AI presenter)
category: Storyboard & motion
description: Writes the start-frame and motion prompts for a fictional AI presenter walking toward the camera and speaking to it (6–8 s per clip), with lip-sync and identity rules, for each of the user's video models, in prompts.md with a handoff. The user generates the frame and clips in their own AI image and video tools; takes already in the folder are reviewed.
skills: video-prompts, ai-commercial, ugc-video
plan_first: false
generator: true
---
Write the prompts for a `{{LENGTH}}` walk-and-talk with the user's fictional presenter: a start frame of the presenter from their approved reference walking through `{{LOCATION}}`, then an image-to-video prompt in which the camera tracks backward at walking pace while the presenter speaks `{{LINE_1}}` and `{{LINE_2}}`, written for every model in `{{VIDEO_MODEL}}`. Use the video-prompts skill (its `reference.md` for each model's shape and speech marks), ai-commercial for presenter consistency and ugc-video for the honest-presenter rules.

## Inputs

- `{{LOCATION}}` — the space the presenter walks through (optional; default: a calm, generic street or interior with no readable signs).
- `{{WARDROBE}}` — what the presenter wears, matching the reference (optional; default: from the reference).
- `{{LINE_1}}` and `{{LINE_2}}` — the two lines, word for word from the user's script, at most 7 words each for a 3 s beat (required when the presenter speaks on camera).
- `{{VOICE_MODE}}` — the presenter speaks on camera, or CraftCrew's narrator speaks over a silent walk (optional; default: on camera).
- `{{LANGUAGE}}` — of the lines (default: the language of the user's words).
- `{{VIDEO_MODEL}}` — the AI video tool and model(s) the user generates with, name and version (required; without it, write the neutral shape and mark the model MISSING).
- `{{IMAGE_TOOL}}` — the AI image tool for the start frame (optional; default: any tool that takes a reference image).
- `{{LENGTH}}` — 6 or 8 s (default 6 s).
- `{{ASPECT_RATIO}}` — 9:16 or 16:9 (default 9:16); a setting in the tool, never prompt text.
- `{{SLUG}}` — the short name every file starts with (default: from the topic of the lines).
- Material in `{{MATERIAL_FOLDER}}`:
  - `presenter/` — the approved reference image of the fictional presenter: face, hair, build (required: Image 1).
  - `frames/` — an approved start frame, if the user already has one (then no start-frame prompt is written).
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the user's takes, when there already are some.

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for each choice, MISSING for each gap.
2. `prompts.md` — the start-frame prompt with its media; the motion prompt for each model in `{{VIDEO_MODEL}}`; the avoid list; tool, model, settings and media order; takes A–C and the one thing each changes.
3. `handoff.md` — generate the start frame in `{{IMAGE_TOOL}}` with Image 1 and the prompt; approve it only when face, hair and build match the reference and both hands are whole; put it in `frames/`; then 2–3 takes per model from that frame, named `{{SLUG}}_walk-talk_<model>_take-a.mp4` …, into `assets/takes/`.
4. `review.md` — only when takes are already in `assets/takes/`: frames every 0.5 s, the verdict per take in one line, the chosen take and why.

## Work plan

1. Read the material. Write `brief.md`. If the presenter reference is missing, stop and list it: the presenter is approved before any frame. Count the words of each line: over 7 for a 3 s beat, propose a shorter line in `brief.md` and use it marked ASSUMPTION; a line is never sped up.
2. Read the video-prompts skill and, for each model in `{{VIDEO_MODEL}}`, its section of `skills/video-prompts/reference.md`.
3. Fill the start-frame prompt below (skip it when `frames/` holds an approved frame).
4. Fill the neutral motion prompt below for `{{LENGTH}}`, then write the result once per model in that model's shape: the same beats, camera and closing block; only the layout and tags change.
5. Write the avoid list, the take plan and `handoff.md`.
6. If takes are in `assets/takes/`: import them into FilmCraft (`file.import` with `paths`, then `timeline.place`), export a frame every 0.5 s (`file.exportFrame`), judge motion first and look second against **Checks**, choose one take, write `review.md`. Check the commands with `app_commands` first.
7. Review the prompts against **Checks** and fix them.

## Start frame

```text
Medium shot of the presenter from Image 1, walking toward the camera through {{LOCATION}}, mid-stride, relaxed shoulders, looking into the lens with an easy half-smile. Wardrobe: {{WARDROBE}}. Late-afternoon sun from behind left, a warm rim on the hair and shoulders, background softly out of focus with no readable signs. The presenter's face, hair and build exactly as in Image 1. No text, logos or brand names anywhere in the frame.
```

## Motion prompt

Neutral shape for 6 s; for 8 s add Beat 3 (6.0–8.0 s): the presenter slows to a stop, holds the look to the lens and nods once, mouth closed.

```text
Look: warm late-afternoon light, natural and unhurried; a steady gimbal tracking backward.
Clip: the presenter from Image 1 walks toward the camera and talks, the camera retreating at walking pace.
Beat 1 (0.0–3.0 s): the presenter from Image 1 is already walking and talking, hands loose; the camera tracks backward at exactly the presenter's pace, keeping a medium shot. The presenter says: "{{LINE_1}}" and closes the mouth for a moment while glancing to the side.
Beat 2 (3.0–6.0 s): the presenter from Image 1 turns back to the lens, the grin arriving a beat late, and gestures once with the right hand toward the side of the frame. The presenter says: "{{LINE_2}}".
Audio: the presenter's voice recorded clean and close, light ambience of the place, footsteps. No music.
Face, hair and outfit stay identical to Image 1 throughout; two well-formed hands. Background people are distant and blurred. No reflection of anyone in windows or glass. Keep it subtitle-free: no on-screen text, captions, logo or watermark.
```

With `{{VOICE_MODE}}` set to the narrator, replace both "says" sentences by "does not speak; the mouth stays relaxed and closed" and the audio line by footsteps and ambience only.

## Avoid

For a negative field, where the tool has one; otherwise the closing block above already states the clean result.

```text
face changing, identity drift, extra people close to camera, mouth moving when silent, extra hands, readable signs, shop logos, mirror or window reflections, subtitles, watermark
```

## Craft rules

- The presenter is fictional: never a customer, never speaking as someone who bought or used the product, no results or reviews in the lines; AI content labelled as the platform requires.
- The lines are the user's script word for word, split at phrase breaks, about 2.5 words a second; a moment with the mouth closed in every beat.
- Lip-sync that does not match a voice is noticed at once: with the narrator, the presenter does not speak.
- Past about 8 s the face starts to drift: two clips with a cut and the same reference instead of one long one.
- Only what moves goes into the motion prompt; the start frame is not described again.
- Beats of 3.0 s (and a closing 2.0 s beat for 8 s), the first already underway, adding up to `{{LENGTH}}`; one camera move, the backward track, for the whole clip.
- No text, logo or subtitles in the clip: text is set in the edit.
- One tool and one model for the whole video; 2–3 takes, one change between takes (the verb, the move, the length).

## Checks

- Prompts: the beats add up to `{{LENGTH}}`; one moving verb and at most one camera move per beat; the presenter named by the label of Image 1 at the first mention in every beat; no aspect ratio in any prompt text; the closing block on every prompt; every model's version has the same beats and camera move.
- Takes (in `review.md`): face, hair and outfit identical to Image 1 the whole clip; the mouth moving only on the lines, closed in the pause, the words exactly as scripted; two well-formed hands; a steady medium shot at walking pace; background people distant and blurred, no readable signs, logos or reflections, no subtitles; no purchase claim or result in the lines.
