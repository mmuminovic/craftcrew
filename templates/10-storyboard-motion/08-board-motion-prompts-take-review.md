---
name: Motion prompts and take review from a storyboard
category: Storyboard & motion
description: Writes the motion prompt for every approved panel of a storyboard, in the shape the user's video model reads, into prompts.md with a handoff; the user generates the clips in their own AI video tool. Takes already in the folder are judged frame by frame and one is chosen per clip.
skills: video-prompts, storyboard, promo-video
plan_first: false
generator: true
---
Write the image-to-video motion prompt for every clip of the approved storyboard `{{STORYBOARD}}`, from its approved key frames, for `{{VIDEO_MODEL}}`: every prompt written before any clip is made, logged in `prompts.md`, with a take plan and a handoff for the user's own AI video tool. When takes are already in the folder, judge them frame by frame in FilmCraft and choose one per clip. Use the video-prompts skill (and its `reference.md` for the model's shape), storyboard for the approval status of each panel, and promo-video for what the edit adds later.

## Inputs

- `{{STORYBOARD}}` — `storyboard.md` with its panels and their status (required; default: `storyboard.md` in the session folder).
- `{{VIDEO_MODEL}}` — the AI video tool and the model the user generates with, name and version (required; without it, write the neutral shape from the video-prompts skill and mark the model MISSING).
- `{{CLIP_LENGTH}}` — seconds per clip as the tool offers them (default: the storyboard's clip lengths).
- `{{ASPECT_RATIO}}` — from the storyboard; a setting in the tool, never prompt text.
- `{{AUDIO_MODE}}` — ambience and action sounds only (narration and music added in CraftCrew), or the character speaking on camera, word for word from the storyboard (default: ambience only).
- `{{SLUG}}` — the short name every file starts with (default: the storyboard's).
- Material in `{{MATERIAL_FOLDER}}`:
  - `key-frames/` — the approved key frame of every generated panel (required for those clips).
  - `product/` and `person/` — the references used for the key frames, passed in the same order.
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the user's takes, when there already are some, named `{{SLUG}}_clip-<nn>_take-<a|b|c>.mp4`.

## Deliverables

1. `brief.md` — the filled brief, ASSUMPTION for each choice, MISSING for each gap; the panels that are not `approved` and so get no prompt.
2. `prompts.md` — one entry per clip in the skill's format: panels covered, tool, model, settings, media in order, the whole prompt, the avoid list (for a negative field, where the tool has one), and takes A–C with the one thing each changes.
3. `handoff.md` — for each clip: the prompt to use, the media in order, the settings, how many takes, the file names and the folder for the takes.
4. `review.md` — only when takes are in `assets/takes/`: frames every 0.5 s per take, the verdict per take in one line, the chosen take per clip and why, and the clips that failed in every take with a proposed change to their panel.

## Work plan

1. Read the storyboard and the material. Write `brief.md`. A panel that is not `approved`, or a generated panel without an approved key frame, gets no prompt: list it.
2. Read the video-prompts skill and the section of `skills/video-prompts/reference.md` for `{{VIDEO_MODEL}}`.
3. Group the panels into clips (one cut per panel, hard cuts between them where the clip holds several) and write every clip's prompt before any is made: the look, what the clip is, the timed beats, the camera in every beat, the person and hands, the audio per `{{AUDIO_MODE}}`, the closing block.
4. Write the take plan and `handoff.md`.
5. If takes are in `assets/takes/`: import them into FilmCraft (`file.import` with `paths`, then `timeline.place`), export a frame every 0.5 s (`file.exportFrame` with `time`), judge motion first and look second, choose one per clip; write `review.md`. Check the commands with `app_commands` first.
6. Review the prompts against **Checks** and fix them.

## Craft rules

- Only what moves: camera, action, physics, pace, sound. What the key frame already shows is not described again and never introduced again.
- One verb that moves something per beat; beats of 2–3 s adding up exactly to the clip's length; the first beat already underway.
- Hands counted at every moment; small mechanics (a cap, a zip, a clasp) open the beat already in their new state.
- Speech, when on camera, word for word from the storyboard, split at phrase breaks, about 2.5 words a second; with CraftCrew's narrator, no speech in the prompt.
- No text, logo or subtitles asked of the model; the label and logo are never generated, the real packshot is composited in the edit.
- One tool and one model for the whole video; 2–3 takes per clip, one change between takes, never the same prompt re-run.
- People in generated clips are fictional, never shown as real customers; AI content labelled as the platform requires.
- A clip that fails in every take goes back to its panel (reframe, split the beat), not into a longer prompt; a good take with one bad second is trimmed in the edit.

## Checks

- A prompt for every approved clip, all written before the first clip is made; none for a panel that is not `approved`.
- In every prompt the beats add up to the clip's length; one moving verb and one camera move per beat.
- Media labelled in the order they are passed; no label inside quoted speech.
- The closing block on every prompt; the model's own recurring faults from `reference.md` added.
- `review.md` (when takes exist): every take looked at frame by frame, one chosen per clip, the first frame matching the key frame, the length right.
