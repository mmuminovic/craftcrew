---
name: One shot across several video models (model test)
category: Storyboard & motion
description: Writes one shot as a neutral motion prompt and then in the shape of each of two or three video models the user can use, into prompts.md with a handoff, so the takes can be compared side by side and one model chosen for the whole video. The user generates the clips in their own AI video tools; takes already in the folder are compared and a model is recommended. 5 s.
skills: video-prompts
plan_first: false
generator: true
---
Write the test shot `{{SHOT}}` once as a neutral motion prompt and then once per model in `{{VIDEO_MODEL}}`, with the same content in every version and only the layout and tags changed, so the user can generate the same shot in each model, compare the takes side by side and choose one model for the whole video. Use the video-prompts skill for the sections of the prompt and its `reference.md` for each model's shape.

## Inputs

- `{{VIDEO_MODEL}}` — two or three AI video tools and models to compare, name and version (required).
- `{{SHOT}}` — the shot to test, ideally one the video really needs: subject, action, camera move, light (optional; default: the push-in reveal below).
- `{{PRODUCT}}` — the product as one exact noun phrase, when it is in the shot (optional for a shot without a product).
- `{{LENGTH}}` — 5 s (default; the same length in every model).
- `{{ASPECT_RATIO}}` — the video's format, the same in every model (default 16:9); a setting in the tool, never prompt text.
- `{{SLUG}}` — the short name every file starts with (default: from the product or the video).
- Material in `{{MATERIAL_FOLDER}}`:
  - `frames/` — one approved start frame used for every model (required for an image-to-video test; without it, the test is text-to-video and `brief.md` says so).
  - `product/` — a sharp photo of the real product, when it is in the shot.
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the user's takes, when there already are some.

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for each choice, MISSING for each gap; what the test must show (motion, the product's consistency, speech, sound).
2. `prompts.md` — the neutral prompt; one version per model in `{{VIDEO_MODEL}}` with its tool, settings and media order; the avoid list; the note for any model not in `reference.md` saying which family's shape it follows.
3. `handoff.md` — for each model: the prompt, the start frame, the settings, 2 takes, named `{{SLUG}}_model-test_<model>_take-a.mp4` …, into `assets/takes/`.
4. `review.md` — only when takes are in `assets/takes/`: frames every 0.5 s of every take side by side, a table per model (motion as written, product consistency, faces and hands, sound, faults), and the model recommended for the whole video and why.

## Work plan

1. Read the material. Write `brief.md`. When the product is in the shot and its photo or the start frame is missing, stop and list it.
2. Read the video-prompts skill and, for each model in `{{VIDEO_MODEL}}`, its section of `skills/video-prompts/reference.md`.
3. Write the neutral prompt for `{{SHOT}}` (look, what the clip is, timed beats, camera, audio, closing block), or fill the default below.
4. Rewrite it once per model in that model's shape: the same beats, the same camera move, the same closing block; only the order of elements, the timing marks, the speech and sound marks and the reference tags change.
5. Write the avoid list and `handoff.md`.
6. If takes are in `assets/takes/`: import them into FilmCraft (`file.import` with `paths`, then `timeline.place`), export a frame every 0.5 s (`file.exportFrame`), put the models side by side, judge motion first and look second, write `review.md`. Check the commands with `app_commands` first.
7. Review the prompts against **Checks** and fix them.

## Default test shot

When `{{SHOT}}` is not given: a push-in reveal, 5 s, from a low-key start frame of `{{PRODUCT}}` on a dark surface with only an edge light.

```text
Look: dark and dramatic, light rising slowly; one smooth dolly move forward.
Clip: the camera pushes in on {{PRODUCT}} while a soft front light fades up and reveals it.
Beat 1 (0.0–2.5 s): the camera is already pushing in slowly and steadily; a soft frontal light begins to rise from darkness, haze glowing around the product.
Beat 2 (2.5–5.0 s): the push-in continues to a medium close-up as the light reaches full strength and the front of the product comes fully into view.
Audio: a low, slowly swelling room drone and a faint hiss of haze. No music, no speech.
The {{PRODUCT}} keeps its exact shape, colors and printed label from the first frame to the last. Smooth light change with no flicker. No on-screen text, captions, logo or watermark.
```

## Craft rules

- A fair test changes only the model: the same start frame, length, ratio, beats, camera move and closing block in every version.
- The content never changes from model to model, only its layout; a model not in `reference.md` is written in the shape of the family it most resembles, and `prompts.md` says which.
- The test shot is one the video really needs, so the winning take can be used.
- Two takes per model, the same prompt changed in one thing for the second, so luck is not mistaken for the model.
- The chosen model is used for every clip of the video, so the clips match in light and look.
- No text, logo or subtitles asked of any model; the label is never generated.

## Checks

- Every version has the same beats, adding up to `{{LENGTH}}`, the same camera move and the same closing block; read them side by side.
- Every version follows its model's section of `reference.md` (order, timing marks, speech and sound marks, reference tags, its known faults written as the clean state).
- No aspect ratio in any prompt text; the media named in the order they are passed.
- `review.md` (when takes exist): every take looked at frame by frame, the same criteria for every model, one model recommended with the reason.
