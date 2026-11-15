---
name: Unboxing hands
category: Storyboard & motion
description: Pick for e-commerce, subscription boxes or premium packaging: two hands lift the product out of its box in three short beats, top-down. Prompts per video model plus take checks. 5–6 s, 9:16.
skills: video-prompts, ugc-video, ai-commercial
plan_first: false
generator: true
---
Write an unboxing-hands shot for the user's product: e-commerce, subscription boxes, premium packaging. 5–6 s, 9:16.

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
Top-down photograph of a {{BOX_COLOR}} {{BOX_TYPE}} gift box on a {{SURFACE — e.g. light oak table}}, lid already lifted off and lying beside it, tissue paper folded open. Inside, {{PRODUCT_NAME}} from Image 1 resting in its insert. Two hands with natural skin and short clean nails rest at the edges of the box, fingertips touching the tissue. Soft window daylight from the top of the frame, gentle shadows. The product exactly as in Image 1. No text or logo except the product's own printed label and {{"the box's own printed logo from Image 2" / "a plain box"}}.
```

### Motion prompt

```text
Look: soft daylight, overhead, calm and tactile; a locked-off top-down camera.
Clip: two hands lift {{PRODUCT_NAME}} out of its box and hold it up toward the camera.
Beat 1 (0.0–2.0 s): the hands are already moving, folding the tissue back to both sides with slow, careful movements.
Beat 2 (2.0–4.0 s): the right hand lifts the product out of the insert by its body while the left hand steadies the box.
Beat 3 (4.0–6.0 s): the right hand raises the product slightly toward the lens and turns it so the front faces the camera, then holds it still.
Audio: soft rustle of tissue paper, the light scrape of the product leaving the insert, quiet room tone. No music, no speech.
Exactly two hands, each with five well-formed fingers, moving naturally. The {{PRODUCT_NAME}} keeps its exact shape and printed label at its real size. No on-screen text, captions, logo or watermark.
```

### Avoid

```text
extra hands, extra fingers, fused fingers, product duplicating, box changing shape, lid reappearing, label warping, text, watermark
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

- Exactly two hands, each with five well-formed fingers, no fused fingers; natural movement.
- The product is not duplicated and keeps its exact shape and printed label at real size.
- The box keeps its shape and the lid stays beside it (it does not reappear or close).
- Each beat's action completes inside its 2 s.
- No text or watermark beyond the product's own label and, if used, the box's own printed logo.

## Going further

- The hands can be yours: photograph your own hands above the box and use that photo as the start frame. Consistency improves at once.
- Three beats of 2 s is the maximum for hands. Split longer actions into two clips with a cut.
- If the box "closes" by itself in a take, repeat with the sentence "the lid stays on the table beside the box".
