---
name: Floating / levitation
category: Storyboard & motion
description: Pick for cosmetics, food or tech when the product should float with its real ingredients or parts around it, drifting gently as the camera eases in. Prompts per video model plus take checks. 4–5 s.
skills: video-prompts, product-scenes
plan_first: false
generator: true
---
Write a floating / levitation shot: the user's product hovers with its real ingredients or parts around it. 4–5 s, 9:16 / 1:1.

## Task

1. Read the request for the user's product and shot. Fill `{{PRODUCT_NAME}}` with the exact product name as one noun phrase (e.g. "the amber glass serum bottle") and use it identically everywhere. Fill every other `{{...}}` from the request or the material folder; ask if something is missing.
2. Adapt the start frame (key frame) prompt below for the user's image tool, with the user's real product photo as `Image 1` (and the person as `Image 2` where there is one). The aspect ratio (9:16, 16:9…) is chosen in the tool's settings, not in the prompt. The user approves the frame before any video: zoom in on hands, face and label.
3. Adapt the motion prompt (image-to-video from the approved frame) and write it for each video model the user has, reshaping the neutral form (look → clip → timed beats → audio → closing block) per the model-family table below. It describes only what moves. Remind the user to check their tool's guide: models change fast.
4. If the tool has a negative prompt field, the avoid list goes there. If it does not, the closing block at the end of the motion prompt already states the clean result you want.
5. Save everything in prompts.md: tool, model, settings, media order, prompt.
6. Plan 2–3 takes per clip and change only one thing between takes (verb, camera move, length). When the user drops the takes into the material folder, review them shot by shot against the checks below and pick one take per clip with a one-sentence reason.

Sound: when the music comes from SoundCraft and the narration from the CraftCrew narrator, the clip needs only ambience and action sounds (or silence). That is why the motion prompts say "no music, no speech".

Rules that always apply: no text, logos or subtitles in a generated clip — titles, subtitles and the end card are built in FilmCraft or EffectCraft. The product logo and label are never generated: the real packshot is composited in PhotoCraft or EffectCraft. People in generated shots are fictional: never present them as real customers, never put reviews in their mouths, and label AI content as the platform requires. Every claim, figure and quote is a placeholder filled with true data. One tool and one model for the whole video, so the clips match in light and look.

## Library entry

### Start frame

```text
Product photograph of {{PRODUCT_NAME}} from Image 1 floating in mid-air at the center of the frame, tilted about 10 degrees, a soft shadow on a {{SURFACE_COLOR}} surface far below it. Around it {{INGREDIENTS — e.g. three slices of fresh lemon and a few green mint leaves}} hang in the air at different depths, some nearer and softly blurred. Bright, clean, high-key light from above left, a pastel {{BACKGROUND_COLOR}} background. The product exactly as in Image 1, at its real size. No text or logo except the product's own printed label.
```

### Motion prompt

```text
Look: bright and weightless; a slow push-in.
Clip: {{PRODUCT_NAME}} and the ingredients drift gently in the air as the camera moves in.
Beat 1 (0.0–2.5 s): the camera is already easing forward; the product bobs up very slightly and turns a few degrees to the right, the ingredients drifting slowly in different directions.
Beat 2 (2.5–5.0 s): the product settles back down by the same small distance as a lemon slice drifts past the lens in the foreground, softly out of focus.
Audio: a gentle, airy hum and the faintest crisp rustle of leaves. No music, no speech.
The product keeps its exact shape and printed label and turns no more than a few degrees. The ingredients keep their shapes and count. No on-screen text, captions, logo or watermark.
```

### Avoid

```text
product spinning, ingredients multiplying, ingredients merging into the product, product falling, shape change, label warping, text, watermark
```

## Model families

Rewrite the neutral shape above for the model family the user works with. This is a summary as of 2026. **Check your tool's guide**: tools often wrap the model in their own fields, and versions change. A faster or smaller variant (`-fast`, `-lite`, `-turbo`, `-mini`) takes its family's shape.

| Family | Order | Beats | Camera | Sound | References | Watch out |
|---|---|---|---|---|---|---|
| **Seedance (2.x)** | subject (2–3 stable traits) → action → scene → light → camera → style → constraints | `Shot 1 (0–3 s):`, few wide ranges | plain words (close-up, slow push-in, fixed shot), one move per shot | speech in `{}`, sound effects in `<>`, music in `（）` | `Image 1`, `Subject 1@Image 1`, at most 4–5 assets | adds subtitles and a logo on its own, so write "keep it subtitle-free, no logo, no watermark"; style tags do nothing |
| **Kling (3.x)** | like a director's script: the subject in the same words every time → action → camera → environment; 2–5 short sentences | shots, each with its own framing and move | film terms (tracking shot, rack focus, POV) and the relation to the subject | sound on by default; speaker tagged `[Presenter: warm, unhurried]: "..."`, speech in lowercase | start and end frame, `@Element1` | no negative field; when details get lost, simplify the text |
| **Veo (3.x)** | camera first → subject → action → context → style | `[00:00-00:02]` segments | standard film terms, one move that completes | speech in quotes, `SFX:`, `Ambient noise:`; say explicitly whether there is music | "using the provided image of…" | precise adjectives and adverbs help; contradictions weaken the result |
| **Wan (2.7+)** | prose, the most important and unchanging first → scene → motion (speed, weight) → camera → light | `Shot 1 [0–3 s] wide shot:` | film terms; a camera that is not written stays still | dialogue naturally in the text; without an audio track it adds its own music, so write what is heard | start/end frames go with the call and are not named in the text | describe the clean state |
| **Grok Imagine** | short, 30–60 words; the first 20–30 carry the most weight | one action per clip | name the move; without it the shot stays still | a separate `AUDIO:` line, every sound tied to an action, or explicit silence | with a start frame describe only the change, "keep … unchanged" at the end | "no X" is unreliable; change one thing per take |
| **Gemini (Omni)** | concrete scene, mood, motion, camera, light, sound; do not overdo the detail | natural time words or timecode; "a single continuous shot, no cuts" | everyday film terms | music, effects, dialogue; plain exclusions work ("no dialogue") | the image is the first frame unless you say it is only a reference | strong at editing an existing clip: one change per round, "keep everything else the same" |

A model that is not in the table is written in the shape of the family it most resembles; note that in prompts.md.

## What to check in the takes

- The product turns no more than a few degrees; it does not spin or fall.
- The product keeps its exact shape and printed label; the label does not warp.
- The ingredients keep their shapes and count — no multiplying, none merging into the product.
- The ingredients shown are real ingredients of the product.
- No text or watermark.

## Going further

- The ingredients must be the product's real ingredients. Lemon next to a product with no lemon in it is deception.
- A small movement (a few degrees, a few centimetres) looks more expensive than a big one, and the model holds it better.
- If the ingredients multiply, reduce them to 3 in the start frame and write the exact count in the prompt.
