---
name: Storyboard for a 30 s AI commercial (product + actor)
category: Storyboard & motion
description: Pick when you are making a TV-style commercial from generated shots with a fictional presenter or actor and need the look bible and storyboard first. 30 s, 16:9 master plus 9:16 and 1:1.
skills: ai-commercial, storyboard, video-prompts, product-scenes
plan_first: false
generator: true
---
Prepare a storyboard for a 30-second AI commercial for {{PRODUCT}}, style: {{STORY / LIFESTYLE / PRODUCT ONLY}}.

## Idea

{{2–3 sentences: who the character is, where they are, what problem they have, how the product enters the story, the ending}}

- Tone: {{e.g. warm and funny / calm premium / energetic}}
- Voice: {{no narration / narration by the CraftCrew narrator / the character speaks on camera}}

## Material ({{MATERIAL_FOLDER}})

- product/packshot-front.png and {{other sides, if you have them}}: the real product, the reference for every shot
- presenter/: {{approved reference of the fictional presenter, or "write the reference prompt first"}}
- look/: {{2–3 images for look, color and light, or "propose a look bible"}}

## Rules

- First a one-page look bible: palette, light, lens, texture, wardrobe, space. Every shot follows it.
- One fictional presenter with one approved reference, the same in every shot. Not a real customer and gives no review.
- Never generate the label or logo: in the key frames the product carries only its own printed label from the reference, and the real packshot is composited later in PhotoCraft.
- Fit the lines the character speaks to the clip length: ~2.5 words per second, never over 3.
- One shot per panel, 2–3 s, adding up to exactly 30.0 s. Sheets of 3 panels in 16:9.

## Delivery

storyboard.md (locks + table), sheets as PNG + PDF, look bible PNG. The presenter reference prompt and the key-frame prompts for the first sheet in prompts.md.

Stop after the look bible and the rough sheets. Key frames and motion prompts only once I approve.

## Ground rules

- No clip is generated until its panel is approved.
- One tool and one model for the whole video, so the clips match in light and look.
- No text, logos or subtitles in a generated clip; titles and the end card are built in FilmCraft or EffectCraft.
- People in generated shots are fictional. Never present them as real customers, never put reviews in their mouths, and label AI content as the platform requires.
- Every claim, figure and quote is a `{{PLACEHOLDER}}` filled with true data.

## Going further

- Generate and approve the presenter reference first. Every later shot is compared against it (face, hair, build).
- For shots where the product turns, also provide a photo of the back, otherwise the model will invent it.
- Ask the agent for 6, 15 and 30 s versions from the same storyboard, with the panels that drop out of the shorter cuts marked.
