---
name: Food sizzle
category: Storyboard & motion
description: Pick for restaurants, delivery, recipes or food products: a dish searing in a pan with backlit steam and a slow push-in. Only real dishes from the menu. Prompts per video model plus take checks. 4–6 s.
skills: video-prompts, product-scenes, ai-commercial
plan_first: false
generator: true
---
Write a food sizzle shot for the user's restaurant, delivery service, recipe or food product. 4–6 s, 9:16 / 4:5.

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
Close food photograph of {{DISH — e.g. thin-sliced beef and peppers}} searing in a black cast-iron pan on a gas flame, oil already glistening and tiny bubbles around the edges, wisps of steam rising, a wooden spatula resting on the rim. Three-quarter view slightly above the pan, 60 mm lens look, dark slate background, warm key light from behind left backlighting the steam. Appetising, real textures, nothing glossy-plastic. No text or logos.
```

### Motion prompt

```text
Look: warm, backlit steam, rich contrast; a slow push-in.
Clip: the food sizzles in the pan while the camera moves closer.
Beat 1 (0.0–2.5 s): the camera is already pushing in slowly; oil pops in small bursts around the meat and steam curls upward through the backlight.
Beat 2 (2.5–5.0 s): the spatula turns one slice over, revealing a deep golden sear, and a fresh puff of steam rises as the push-in ends on a close-up.
Audio: loud, crisp sizzle and small oil pops, the soft scrape of the wooden spatula on iron. No music, no speech.
The food keeps its real shape and texture; steam behaves naturally and rises. The pan stays the same size. No on-screen text, captions, logo or watermark.
```

### Avoid

```text
food morphing, extra pans, steam falling, plastic-looking food, melting utensils, hands appearing, text, watermark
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

- The food keeps its real shape and texture and does not look plastic or morph.
- Steam rises naturally (never falls); the pan stays the same size and there are no extra pans.
- Utensils do not melt; no hands appear.
- If the tool makes sound, the sizzle is crisp and usable.
- The dish shown is a real dish from the user's menu, at a real portion size.

## Going further

- Here the sound is half the shot. If your tool makes sound, keep the sizzle from the clip and duck the music under it.
- The dish in the image must be a real dish from your menu. Do not generate what you do not sell and do not embellish the portion.
- It works best with your own photo of the dish as the start frame. The model then adds only the steam and the motion.
