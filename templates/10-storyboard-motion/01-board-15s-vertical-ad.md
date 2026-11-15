---
name: Storyboard for a 15 s vertical ad (Reels/TikTok)
category: Storyboard & motion
description: Pick when you have a product and an idea for a short vertical ad and want to see every shot on a storyboard before anything is generated. 15 s, 9:16 plus a 4:5 crop.
skills: ad-creative, promo-video, storyboard, social-formats
plan_first: false
generator: true
---
Create a storyboard for a 15-second vertical ad for {{PRODUCT}} ({{WHAT_IT_IS_IN_ONE_SENTENCE}}).

## Brief

- Audience: {{AUDIENCE}}
- The one thing the viewer must remember: {{KEY_MESSAGE}}
- Platforms: Instagram Reels and TikTok (9:16), plus 4:5 for the feed.
- Goal: {{GOAL — e.g. purchase in the web shop / install / sign-up}}
- CTA: {{CTA}}

## Material (folder: {{MATERIAL_FOLDER}})

- product/: {{COUNT}} product photos (front side, label readable)
- person/: {{one photo of the person who acts / "no person"}}
- reference/: {{a video whose pacing I like, or "none"}}

If there is no photo of a person, do not invent a face: work with rough frames and keep the person out of the key frames.

## What I need

1. If there is no script, first propose 5 hooks and score them, then take the strongest; work out the first 3 seconds shot by shot.
2. storyboard.md: a "locks" block (product, person, space, time of day and light direction, wardrobe, look), then one row per panel: #, time, duration, shot, camera move, action, on-screen text, sound, image source, status.
3. One action per panel. Generated shots are 2 s, at most 3 s. The durations add up to exactly 15.0 s — check it.
4. Sheets in FigCraft: at most 5 panels of 9:16 per sheet, the panel number large in the corner, shot details under each panel (min. 16 px). For the first round use rough frames (grey shapes, an arrow for the camera move, a placeholder for text inside the safe zone).
5. Export: a PNG per sheet + one PDF in storyboard/.

On-screen text: at most 6 words per shot, as a placeholder where I have no exact figure. Do not invent numbers, ratings or customer quotes.

Stop after the rough sheets and wait for my approval. Only then write the key-frame prompts (prompts.md), sheet by sheet.

## Ground rules

- No clip is generated until its panel is approved. A change on paper costs a minute; in video it costs a whole set of takes.
- One tool and one model for the whole video, so the clips match in light and look.
- No text, logos or subtitles in a generated clip. Titles, subtitles and the end card are built in FilmCraft or EffectCraft. The product logo and label are never generated: the real packshot is composited in PhotoCraft or EffectCraft.
- People in generated shots are fictional. Never present them as real customers, never put reviews in their mouths, and label AI content as the platform requires.
- Every claim, figure and quote is a `{{PLACEHOLDER}}` filled with true data.

## Going further

- Send one clear front photo of the product under flat light. That reference goes into every key frame.
- If you have a video whose pacing you like, attach it. The agent takes shot lengths and framing from it, not content.
- When you approve, be specific ("panel 1.3 closer, cut 2.1"). The agent writes it under the sheet and makes a `-v2`.
