---
name: Hand interaction with a phone app
category: Storyboard & motion
description: Writes the start-frame and motion prompts for a hand holding a phone whose thumb taps and swipes on a flat, empty screen (4–5 s, 9:16), so the app's real screen recording can be placed over it in the edit, for each of the user's video models, in prompts.md with a handoff. The user generates the frame and clips in their own AI image and video tools; takes already in the folder are reviewed.
skills: video-prompts, promo-video, app-store-assets, ai-commercial
plan_first: false
generator: true
---
Write the prompts for a `{{LENGTH}}` shot for the app `{{PRODUCT}}`: a start frame of a hand holding a phone with a flat, evenly lit screen in `{{SETTING}}`, then an image-to-video prompt in which the thumb taps, swipes and taps again while the screen stays empty, written for every model in `{{VIDEO_MODEL}}`. The real screen recording goes over the flat screen in the edit. Use the video-prompts skill (its `reference.md` for each model's shape), promo-video for the edit and app-store-assets for how the app's screens are shown.

## Inputs

- `{{PRODUCT}}` — the app (required for the brief; never named in a prompt and never shown generated).
- `{{SETTING}}` — where the phone is used (optional; default: a bright room by a window).
- `{{SCREEN_COLOR}}` — the flat screen fill (optional; default: an even, flat light grey).
- `{{WARDROBE}}` — the sleeve at the wrist (optional; default: a plain knit in a neutral color).
- `{{VIDEO_MODEL}}` — the AI video tool and model(s) the user generates with, name and version (required; without it, write the neutral shape and mark the model MISSING).
- `{{IMAGE_TOOL}}` — the AI image tool for the start frame (optional; default: any tool that takes a reference image).
- `{{LENGTH}}` — 4 or 5 s (default 5 s).
- `{{ASPECT_RATIO}}` — 9:16 (default); a setting in the tool, never prompt text.
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `recordings/` — the app's real screen recording that will be placed on the screen in the edit (optional for this job; its tap times decide where the taps go).
  - `frames/` — an approved start frame, if the user already has one (then no start-frame prompt is written).
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the user's takes, when there already are some.

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for each choice, MISSING for each gap.
2. `prompts.md` — the start-frame prompt; the motion prompt for each model in `{{VIDEO_MODEL}}`; the avoid list; tool, model, settings and media order; takes A–C and the one thing each changes.
3. `handoff.md` — generate the start frame in `{{IMAGE_TOOL}}` with the prompt; approve it only when the screen is one flat color edge to edge with no interface, the phone has no logo and the hand has five well-formed fingers; put it in `frames/`; then 2–3 takes per model from that frame, named `{{SLUG}}_hand-phone_<model>_take-a.mp4` …, into `assets/takes/`.
4. `review.md` — only when takes are already in `assets/takes/`: frames every 0.5 s, the verdict per take in one line, the chosen take and why, the second of every tap in the chosen take.

## Work plan

1. Read the material. Write `brief.md`. No photo of the product is needed: the app is never generated. If `recordings/` holds the screen recording, note the times of its taps so the prompt's taps match them.
2. Read the video-prompts skill and, for each model in `{{VIDEO_MODEL}}`, its section of `skills/video-prompts/reference.md`.
3. Fill the start-frame prompt below (skip it when `frames/` holds an approved frame).
4. Fill the neutral motion prompt below for `{{LENGTH}}`, then write the result once per model in that model's shape: the same beats, camera and closing block; only the layout and tags change.
5. Write the avoid list, the take plan and `handoff.md`.
6. If takes are in `assets/takes/`: import them into FilmCraft (`file.import` with `paths`, then `timeline.place`), export a frame every 0.5 s (`file.exportFrame`), judge motion first and look second against **Checks**, choose one take, write `review.md`. Check the commands with `app_commands` first.
7. Review the prompts against **Checks** and fix them.

## Start frame

```text
Over-the-shoulder close-up of a hand holding a modern smartphone in portrait orientation, thumb resting near the lower third of the screen, in {{SETTING}}. The phone screen is a flat, evenly lit {{SCREEN_COLOR}} with no interface, no icons and no text, filling the whole display edge to edge. Natural skin, short clean nails, a {{WARDROBE}} sleeve at the wrist. Shallow depth of field, background softly blurred. No logo on the phone, no brand marks anywhere.
```

## Motion prompt

Neutral shape for 5 s; for 4 s the beats are 0.0–2.0 and 2.0–4.0 s.

```text
Look: warm natural light, shallow focus; a handheld camera with a very small, natural sway.
Clip: the thumb taps the screen twice and the hand tilts the phone slightly toward the camera.
Beat 1 (0.0–2.5 s): the thumb is already moving, tapping the lower part of the screen once, then sliding up in a short, relaxed swipe.
Beat 2 (2.5–5.0 s): the thumb taps once more and the wrist tilts the phone a few degrees toward the lens, holding it steady.
Audio: a soft tap of a fingertip on glass, the quiet ambience of the room. No music, no speech.
The screen stays one flat, evenly lit color with sharp corners and no interface the whole time. One hand, five well-formed fingers. The phone keeps its exact shape with no logo. No reflection of a face in the screen. No on-screen text, captions, logo or watermark.
```

## Avoid

For a negative field, where the tool has one; otherwise the closing block above already states the clean result.

```text
interface on screen, icons, garbled text on screen, phone logo, extra fingers, two phones, phone bending, screen reflections of a face, watermark
```

## Craft rules

- The app's screen is never generated: the model invents an interface. The screen stays flat and the real recording is placed over it in the edit with a perspective track (skill ai-commercial), so the tap lands on the real button.
- The taps are timed to the recording: the second of each tap in the chosen take goes into `review.md` so the recording can be shifted to it.
- A facial reaction is its own shot after a cut, never the face and the thumb in the same clip.
- No other company's phone design or logo: a generic modern phone.
- Only what moves goes into the motion prompt; the start frame is not described again.
- Two beats of 2–3 s, the first already underway, adding up to `{{LENGTH}}`; one camera move for the whole clip. The handheld sway stays small and even.
- No text, logo or subtitles in the clip: text is set in the edit.
- One tool and one model for the whole video; 2–3 takes, one change between takes (the verb, the move, the length).

## Checks

- Prompts: the beats add up to `{{LENGTH}}`; one moving verb and at most one camera move per beat; the app named in no prompt; no aspect ratio in any prompt text; the closing block on every prompt; every model's version has the same beats and camera move.
- Takes (in `review.md`): the screen stays one flat, evenly lit color with sharp corners and no interface, icons or garbled text; one hand with five well-formed fingers; one phone that keeps its shape and shows no logo; no face reflected in the screen and no brand marks anywhere; the second of every tap noted.
