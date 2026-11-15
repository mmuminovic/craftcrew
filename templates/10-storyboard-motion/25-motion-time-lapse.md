---
name: Time-lapse (day into dusk)
category: Storyboard & motion
description: Pick to show time passing — day to night in front of a shop, a city, the sky, an event being set up — as a locked-off time-lapse. Prompts per video model plus take checks. 5–6 s.
skills: video-prompts, promo-video, storyboard
plan_first: false
generator: true
---
Write a time-lapse shot for the user's video: time passing from day into night in front of a shop, a city, the sky, an event being set up. 5–6 s, 16:9 / 9:16.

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
Wide eye-level photograph of {{SUBJECT — e.g. a small corner shopfront with a large window and a plain awning}} across a quiet street in late afternoon, clouds in a blue sky above, warm sun on the facade, the window interior dim. A generic, fictional street with no readable signs or brand names. No text or logos.
```

### Motion prompt

```text
Look: time-lapse, locked-off tripod camera, light changing from day to evening.
Clip: a locked-off time-lapse of the shopfront from late afternoon into dusk.
Beat 1 (0.0–3.0 s): clouds race across the sky and the shadows of the street slide quickly across the facade as the sun lowers.
Beat 2 (3.0–6.0 s): the sky deepens to blue dusk and the shop window lights up warm from inside, blurred streaks of passers-by flicking past on the pavement.
Audio: a fast, compressed city ambience. No music, no speech.
The camera does not move; the building keeps its exact shape, windows and proportions. Light changes smoothly. No on-screen text, captions, logo or watermark.
```

### Avoid

```text
building morphing, camera shake, window count changing, sudden cuts, readable signs, text, watermark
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

- The camera does not move or shake.
- The building keeps its exact shape, windows and proportions; the window count does not change.
- The light changes smoothly with no sudden cuts.
- Passers-by remain blurred streaks, with no recognisable faces.
- No readable signs except a real sign from the user's own facade photo; no text or watermark.

## Going further

- For the opening of a real shop, use a photo of your own facade as the start frame. The shop sign should be the real one from the photo, not a generated one.
- Passers-by in a time-lapse must stay blurred streaks. Recognisable faces are not needed there.
- This is an excellent transition between "before opening" and "open". Plan it on a music cut.
