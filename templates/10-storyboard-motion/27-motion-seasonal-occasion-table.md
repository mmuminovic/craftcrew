---
name: Seasonal: an occasion's table at dusk
category: Storyboard & motion
description: Writes the start-frame and motion prompts for a calm dolly along a table set for the user's occasion at dusk (5–6 s), no people, no generated writing or symbols, from the customs in the user's own source, for each of the user's video models, in prompts.md with a handoff. The user generates the frame and clips in their own AI image and video tools; takes already in the folder are reviewed.
skills: video-prompts, product-scenes, ai-commercial, storyboard
plan_first: false
generator: true
---
Write the prompts for a `{{LENGTH}}` shot for `{{OCCASION}}` in `{{MARKET}}`: a dusk start frame of a table set as the community sets it for the occasion, then an image-to-video prompt in which the camera glides along the table while the lights glow and the sky deepens, written for every model in `{{VIDEO_MODEL}}`. Everything about the occasion comes from the source the user gives; nothing is assumed. Use the video-prompts skill (its `reference.md` for each model's shape), product-scenes for the set, ai-commercial for the generated shot and storyboard for where it sits in the campaign.

## Inputs

- `{{OCCASION}}` — the occasion, named in the community's own terms (required).
- `{{MARKET}}` — where and for whom the campaign runs (optional; default: from the user's words).
- `{{TABLE_ITEMS}}` — the foods and objects on the table as the community sets it for the occasion (required; from `occasion.md`).
- `{{LIGHTS}}` — the lights on the table as the occasion uses them (optional; default: from `occasion.md`, else plain warm lamps with no symbolic pattern).
- `{{SETTING}}` — where the table stands (optional; default: a terrace at dusk).
- `{{PRODUCT}}` — the product as one exact noun phrase, when it belongs on such a table (optional; an app or a service is never put on the table).
- `{{VIDEO_MODEL}}` — the AI video tool and model(s) the user generates with, name and version (required; without it, write the neutral shape and mark the model MISSING).
- `{{IMAGE_TOOL}}` — the AI image tool for the start frame (optional; default: any tool that takes a reference image).
- `{{LENGTH}}` — 5 or 6 s (default 6 s).
- `{{ASPECT_RATIO}}` — 9:16, 4:5 or 16:9 (default 9:16); a setting in the tool, never prompt text.
- `{{SLUG}}` — the short name every file starts with (default: from the brand and the occasion).
- Material in `{{MATERIAL_FOLDER}}`:
  - `occasion.md` — from a source the user gives: the occasion's name in the community's own terms, how the table is set, what is appropriate and what is not, whether music suits it, and its dates from an official source (required).
  - `product/` — a sharp photo of the real product, when it is on the table (Image 1).
  - `frames/` — an approved start frame, if the user already has one (then no start-frame prompt is written).
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the user's takes, when there already are some.

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for each choice, MISSING for each gap.
2. `prompts.md` — the start-frame prompt with its media; the motion prompt for each model in `{{VIDEO_MODEL}}`; the avoid list; tool, model, settings and media order; takes A–C and the one thing each changes.
3. `handoff.md` — generate the start frame in `{{IMAGE_TOOL}}` (with Image 1 when the product is in it) and the prompt; approve it only when there is no writing, script or symbol anywhere and the table matches `occasion.md`; put it in `frames/`; then 2–3 takes per model from that frame, named `{{SLUG}}_occasion-table_<model>_take-a.mp4` …, into `assets/takes/`.
4. `review.md` — only when takes are already in `assets/takes/`: frames every 0.5 s, the verdict per take in one line, the chosen take and why.

## Work plan

1. Read the material. Write `brief.md`. Without `occasion.md`, stop and list what is needed: the customs, the terms and the dates of an occasion are never assumed. When the product is on the table and its photo is missing, stop and list it.
2. Read the video-prompts skill and, for each model in `{{VIDEO_MODEL}}`, its section of `skills/video-prompts/reference.md`.
3. Fill the start-frame prompt below (skip it when `frames/` holds an approved frame).
4. Fill the neutral motion prompt below for `{{LENGTH}}`, then write the result once per model in that model's shape: the same beats, camera and closing block; only the layout and tags change.
5. Write the avoid list, the take plan and `handoff.md`.
6. If takes are in `assets/takes/`: import them into FilmCraft (`file.import` with `paths`, then `timeline.place`), export a frame every 0.5 s (`file.exportFrame`), judge motion first and look second against **Checks**, choose one take, write `review.md`. Check the commands with `app_commands` first.
7. Review the prompts against **Checks** and fix them.

## Start frame

Without a product, drop "and {{PRODUCT}} from Image 1 placed naturally among them" and the product's label from the last sentence.

```text
Evening photograph of a table set for {{OCCASION}} on {{SETTING}} at dusk: {{TABLE_ITEMS}}, and {{PRODUCT}} from Image 1 placed naturally among them. {{LIGHTS}} glow warm on the table and softly out of focus above. A clear deep-blue dusk sky behind. Warm light on the table, cool dusk all around. Calm, modest and dignified. No people. No text, no writing or script of any kind, no symbols, no places of worship, no logos except the product's own printed label.
```

## Motion prompt

Neutral shape for 6 s; for 5 s the beats are 0.0–2.5 and 2.5–5.0 s.

```text
Look: warm glow against blue dusk, calm and quiet; a slow lateral dolly.
Clip: the camera glides slowly along the table as the lights glow and dusk deepens.
Beat 1 (0.0–3.0 s): the camera is already sliding slowly to the right along the table at table height; the lights flicker gently, casting soft moving light on the cloth.
Beat 2 (3.0–6.0 s): the dolly continues past the dishes and the sky behind deepens a shade.
Audio: a quiet evening breeze, the faintest clink of a glass. No music, no speech.
Everything on the table keeps its shape, count and position; any pattern stays regular and symmetrical. No people appear. Keep it free of any writing: no on-screen text, captions, script, symbols, logo or watermark.
```

## Avoid

For a negative field, where the tool has one; otherwise the closing block above already states the clean result.

```text
writing, script, calligraphy, garbled lettering, symbols, people appearing, food multiplying, patterns melting, flicker, text, watermark
```

## Craft rules

- The occasion is named, set and described only as `occasion.md` says, in the community's own terms; nothing is borrowed from another occasion or culture.
- No sacred text, script, calligraphy or symbol is generated: models distort them and a distorted one gives offence. When the user wants one, it is a verified graphic from their source, added in the edit.
- Worship is never a prop: no prayer objects, places of worship or people praying as decoration.
- Dates and times are never in the clip; when the campaign states them, they come from the official source in `occasion.md`.
- No music in the clip; whether the edit uses music, ambience only or voice only follows `occasion.md`.
- Only what moves goes into the motion prompt; the start frame is not described again.
- Two beats of 2–3 s, the first already underway, adding up to `{{LENGTH}}`; one camera move for the whole clip.
- No text, logo or subtitles in the clip; the label is never generated. A label that swims is replaced by the real packshot in the edit.
- One tool and one model for the whole video; 2–3 takes, one change between takes (the verb, the move, the length).

## Checks

- Prompts: the beats add up to `{{LENGTH}}`; one moving verb and at most one camera move per beat; `{{OCCASION}}` named in the community's own terms everywhere; no aspect ratio in any prompt text; the closing block on every prompt; every model's version has the same beats and camera move.
- Takes (in `review.md`): no writing, script, calligraphy, garbled lettering or symbol anywhere in the frame (reject any take that has one); no people; everything on the table keeping its shape, count and position, nothing multiplying; patterns regular and not melting; only the gentle glow moving; the table matching `occasion.md`; no text or watermark.
