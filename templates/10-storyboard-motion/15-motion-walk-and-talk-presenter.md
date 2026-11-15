---
name: Walk-and-talk presenter (fictional AI presenter)
category: Storyboard & motion
description: Pick when a fictional AI presenter walks the viewer through a space (shop, office, city) and talks to camera. Prompts per video model, lip-sync rules and take checks. 6–8 s per clip.
skills: video-prompts, ai-commercial, ugc-video
plan_first: false
generator: true
---
Write a walk-and-talk shot with the user's fictional AI presenter: they lead the viewer through a space (shop, office, city) and speak to camera. 6–8 s per clip, 9:16 / 16:9.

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
Medium shot of the presenter from Image 1, walking toward the camera along {{LOCATION — e.g. a sunlit street of small shops / a bright open-plan office}}, mid-stride, relaxed shoulders, looking into the lens with an easy half-smile. Wardrobe: {{WARDROBE — e.g. navy overshirt over a white t-shirt}}. Late-afternoon sun from behind left, warm rim on the hair and shoulders, background softly out of focus with no readable signs. The presenter's face, hair and build exactly as in Image 1. No text, logos or brand names anywhere in the frame.
```

### Motion prompt

```text
Look: warm late-afternoon light, natural and unhurried; a steady gimbal tracking backward.
Clip: the presenter from Image 1 walks toward the camera and talks, the camera retreating at walking pace.
Beat 1 (0.0–3.0 s): she is already walking and talking, hands loose; the camera tracks backward at exactly her pace, keeping a medium shot. She says: "{{LINE_1 — max 7 words}}" and closes her mouth for a moment as she glances to the side.
Beat 2 (3.0–6.0 s): she turns her head back to the lens, her grin arriving a beat late, and gestures once with her right hand toward the side of the frame. She says: "{{LINE_2 — max 7 words}}".
Audio: her voice recorded clean and close, light street ambience, footsteps on stone. No music.
Her face, hair and outfit stay identical to Image 1 throughout; two well-formed hands. Background people are distant and blurred. No reflection of anyone in shop windows. Keep it subtitle-free: no on-screen text, captions, logo or watermark.
```

### Avoid

```text
face changing, identity drift, extra people close to camera, mouth moving when silent, extra hands, readable signs, shop logos, mirror or window reflections, subtitles, watermark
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

- Face, hair and outfit stay identical to Image 1 the whole clip (no identity drift).
- The mouth moves only on the lines and stays closed in the pause; the lines are exactly the scripted words.
- Two well-formed hands; the camera keeps a steady medium shot at walking pace.
- Background people stay distant and blurred; no readable signs, shop logos or reflections in windows; no subtitles.
- The presenter's lines contain no purchase claims or results.

## Going further

- If the narration comes from the CraftCrew narrator, remove the lines from the prompt and write "she does not speak; her mouth stays relaxed and closed". Lip-sync that does not match the voice is noticed at once.
- The presenter is fictional. She must not say "I bought this" or present results. Presenter script only, and AI content labelled as the platform requires.
- Beyond ~8 s the face starts to "wander". Two clips with a cut and the same reference are better.
