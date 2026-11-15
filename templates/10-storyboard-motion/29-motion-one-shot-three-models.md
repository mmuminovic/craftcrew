---
name: Same shot in three model shapes (push-in reveal)
category: Storyboard & motion
description: Pick when you want to see how one neutral motion prompt is rewritten for a specific video model — the push-in reveal in Seedance, Veo and Grok Imagine shapes — and adapt it to your product. 5 s, 16:9.
skills: video-prompts
plan_first: false
generator: true
---
Show how the same shot is rewritten for a specific model family, using the push-in reveal as the example, and adapt it to the user's product. 5 s, 16:9.

## Task

1. Read the request for the user's product and fill `{{PRODUCT_NAME}}` with the exact product name as one noun phrase (e.g. "the amber glass serum bottle"), identical in every shape.
2. Take the shape that matches the video model the user has from the examples below (see the table). The content does not change from model to model — only the layout and the tags. Same beats, same camera move, same closing block.
3. For a model that is not in the table, write the prompt in the shape of the family it most resembles and note that in prompts.md.
4. Save everything in prompts.md: tool, model, settings, media order, prompt. Remind the user to check their tool's guide: models change fast.
5. Plan 2–3 takes per clip, changing only one thing between takes. When the takes arrive, review them against the checks below and pick one with a one-sentence reason.

Rules that always apply: no text, logos or subtitles in a generated clip — titles and the end card are built in FilmCraft or EffectCraft; the product logo and label are never generated, the real packshot is composited; people in generated shots are fictional and AI content is labelled as the platform requires.

## Library entry

### Motion prompt

**Seedance shape**

```text
Subject 1@Image 1: {{PRODUCT_NAME}}, standing still on a dark surface.
Shot 1 (0–2.5 s): slow push-in; a soft front light rises from darkness, haze glowing around Subject 1. <low room drone>
Shot 2 (2.5–5 s): push-in continues to a medium close-up as the light reaches full strength and the front of Subject 1 is fully revealed. <faint haze hiss>
Subject 1 keeps its exact shape, colors and printed label. Steady light with no flicker. Keep it subtitle-free, no logo, no watermark.
```

**Veo shape**

```text
[00:00-00:02.5] Medium-wide, slightly low angle, slow dolly in: using the provided image of {{PRODUCT_NAME}}, a soft frontal light fades up from darkness as haze glows around the product.
[00:02.5-00:05] Medium close-up, the dolly in completes: the light reaches full strength and the front of the product is fully revealed, highlights blooming gently along its edges.
SFX: a faint hiss of haze. Ambient noise: a low, slowly swelling room drone. No music, no dialogue.
The product keeps its exact shape, colors and printed label throughout; the frame is clean, with only the product and the haze.
```

**Grok Imagine shape**

```text
A soft front light slowly rises and reveals {{PRODUCT_NAME}} in a dark, hazy studio as the camera pushes in to a medium close-up. Smooth, steady dolly. Warm highlights bloom on the edges.
AUDIO: low swelling room drone, faint haze hiss.
Keep the product's shape, colors and printed label unchanged.
```

## Model families

Summary as of 2026. **Check your tool's guide**: tools often wrap the model in their own fields, and versions change. A faster or smaller variant (`-fast`, `-lite`, `-turbo`, `-mini`) takes its family's shape.

| Family | Order | Beats | Camera | Sound | References | Watch out |
|---|---|---|---|---|---|---|
| **Seedance (2.x)** | subject (2–3 stable traits) → action → scene → light → camera → style → constraints | `Shot 1 (0–3 s):`, few wide ranges | plain words (close-up, slow push-in, fixed shot), one move per shot | speech in `{}`, sound effects in `<>`, music in `（）` | `Image 1`, `Subject 1@Image 1`, at most 4–5 assets | adds subtitles and a logo on its own, so write "keep it subtitle-free, no logo, no watermark"; style tags do nothing |
| **Veo (3.x)** | camera first → subject → action → context → style | `[00:00-00:02]` segments | standard film terms, one move that completes | speech in quotes, `SFX:`, `Ambient noise:`; say explicitly whether there is music | "using the provided image of…" | precise adjectives and adverbs help; contradictions weaken the result |
| **Grok Imagine** | short, 30–60 words; the first 20–30 carry the most weight | one action per clip | name the move; without it the shot stays still | a separate `AUDIO:` line, every sound tied to an action, or explicit silence | with a start frame describe only the change, "keep … unchanged" at the end | "no X" is unreliable; change one thing per take |

For Kling, Wan and Gemini, see the model-family table in any other motion template in this category.

## What to check in the takes

- Every shape keeps the same beats, the same camera move (one slow push-in to a medium close-up) and the same closing block.
- The product keeps its exact shape, colors and printed label from the first frame to the last.
- The light rises smoothly, with no flicker or pulsing.
- The Seedance take is subtitle-free, with no logo or watermark added by the model.

## Going further

- The content does not change from model to model, only the layout and the tags. Same beats, same camera move, same closing block.
- Write a model that is not in the table in the shape of the family it most resembles, and note that in `prompts.md`.
- When CraftCrew writes the prompts (the template "Motion prompts and take review from a storyboard"), just tell it the model. It applies this shape on its own.
