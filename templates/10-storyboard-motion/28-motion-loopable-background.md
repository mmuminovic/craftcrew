---
name: Loopable background (seamless loop)
category: Storyboard & motion
description: Pick when you need a seamless looping background for text, an end card, a web hero, in-store screens or stories: slow satin waves in brand colors. Prompts per video model plus take checks. 4–8 s.
skills: video-prompts, social-formats, graphic-design
plan_first: false
generator: true
---
Write a loopable background for the user: a backdrop for text, an end card, a web hero, digital screens in a shop, or stories. 4–8 s loop, 9:16 / 16:9.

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

The same image is used as both the start frame and the end frame.

```text
Abstract background of soft, flowing satin-like waves in {{BRAND_COLOR_1}} and {{BRAND_COLOR_2}}, gentle diagonal folds from bottom left to top right, a subtle sheen along each crest, smooth gradients with no hard edges. Calm, premium, minimal. The central area evenly toned and quiet so text can sit on it. No objects, no text, no logos.
```

### Motion prompt

With the same image as start and end frame:

```text
Look: soft, even light; a fixed camera.
Clip: a seamless loop of the satin waves rolling slowly and returning exactly to where they began.
Beat 1 (0.0–3.0 s): the waves roll slowly and continuously toward the top right, the sheen gliding along each crest.
Beat 2 (3.0–6.0 s): the same slow rolling continues at the same speed and the folds settle back into exactly the arrangement of the first frame.
Audio: silence.
One constant, slow speed from start to end with no acceleration; colors stay exactly {{BRAND_COLOR_1}} and {{BRAND_COLOR_2}}. The last frame matches the first frame. No on-screen text, captions, logo or watermark.
```

### Avoid

```text
speed change, color shift, hard edges, objects appearing, banding, flicker, text, watermark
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

- One constant slow speed from start to end, with no acceleration.
- The colors stay exactly the brand HEX values — check them on the export.
- No hard edges, banding, objects or flicker.
- The last frame matches the first frame, so the loop is seamless.
- The central area stays calm and low-contrast enough for text.

## Going further

- The loop works only if your model accepts both a start and an end frame. If it does not, ask CraftCrew to build a crossfade loop in EffectCraft (the last 1 s over the first 1 s).
- Write the exact HEX colors from `brand.json`, and check the color on the export, because models shift the tone slightly.
- The background must never be more interesting than the text on it. Slow motion and low contrast are the goal.
