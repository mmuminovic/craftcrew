---
name: Motion prompts and take review from a storyboard
category: Storyboard & motion
description: Pick when the storyboard and key frames are approved and you are moving to clip generation: motion prompts per clip in the exact shape your model reads, then a frame-by-frame review of the takes.
skills: video-prompts, storyboard, promo-video
plan_first: false
generator: true
---
The storyboard is approved ({{STORYBOARD_MD_PATH}}), and the key frames are in {{KEY_FRAMES_FOLDER}}.

I generate in {{TOOL}} with the model {{MODEL — e.g. Kling 3 / Veo 3 / Seedance 2 / Wan / Grok Imagine / Gemini}}, {{CLIP_LENGTH}} s per clip, {{FORMAT}}.

1. Write the motion prompt for EVERY clip before I generate any of them, in the shape that model reads (order of elements, reference tags, speech, sound).
2. Only what moves: camera, action, physics, pace, sound. Do not re-describe what is already in the start frame.
3. One verb that drives something per beat, beats of 2–3 s, adding up to exactly the clip length. Hands counted.
4. Sound: {{"ambience and 2–3 action sounds only, no music and no speech — we add narration and music in CraftCrew" / "the character speaks on camera: the lines from the storyboard exactly, word for word"}}.
5. At the end of every prompt, a closing block (clean faces, two normal hands, no text, logos or watermark), plus the known failure modes of that model.
6. Everything in prompts.md: tool, model, settings, media order, prompt.

When I drop the takes into {{TAKES_FOLDER}}: import them into FilmCraft, extract a frame every 0.5 s, judge motion first and look second, and pick one take per clip with a one-sentence reason. For a clip that fails in every take, propose a change to the panel, not a longer prompt.

## Ground rules

- 2–3 takes per clip, and between takes change only one thing (the verb, the camera move, the length).
- One tool and one model for the whole video, so the clips match in light and look.
- No text, logos or subtitles in a generated clip; the logo and product label are never generated — the real packshot is composited in PhotoCraft or EffectCraft.
- People in generated shots are fictional, never real customers, and AI content is labelled as the platform requires.

## Going further

- Give the agent the exact model name and version. The prompt shape differs from family to family.
- If the tool has a negative prompt field, ask for the avoid list to go there as short nouns.
- When a take has one bad second, do not regenerate it. Tell the agent to cut it out in the edit.
