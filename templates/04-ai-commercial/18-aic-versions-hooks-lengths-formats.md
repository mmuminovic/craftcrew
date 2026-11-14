---
name: Versions of an approved AI spot (hooks, lengths, formats)
category: AI commercial
description: You have an approved spot and need hook A/B tests, a 6 s bumper, 1:1 and 4:5, or a seasonal end card without a new concept; 6/15/30 s in 9:16, 4:5, 1:1 and 16:9.
skills: ai-commercial, promo-video, social-formats, video-prompts, creative-review
plan_first: false
---
Open the existing project {{PROJECT_FOLDER}} (commercial.md, prompts.md, the FilmCraft and EffectCraft projects, all chosen takes). The spot "{{TITLE}}" is approved and you do not change its body. Make new versions (skill ai-commercial, finals phase; hooks with the promo-video skill).

=== WHAT IS NEEDED ===

- 1) Three hook variants for the 15 s: write at least 5 candidates of different types (result first, counter-claim, curiosity gap, pattern interrupt, question), score them, take the best 3. Each hook = a new first 2–3 s, then the same body. A hook may use existing shots or ONE new shot (in that case write a still + motion prompt from the same look bible and product lock, verbatim).
- 2) 6 s bumper: a new cut from the signature shot + packshot + end card (not a trimmed fifteen).
- 3) Formats: 9:16, 4:5, 1:1, 16:9; reframe every shot by hand (position and scale), product and faces whole, text inside each format's safe band. Where reframing cuts off the product: ask me for a new still in that ratio (write the prompt with the old still as the reference).
- 4) Seasonal end card: {{SEASON}} with "{{SEASONAL_OFFER}}" until {{DATE}}; only the end card and the super, the same music.
- 5) No narration in the new hooks unless the original has it; in that case a new VO for the hook only (the same voice).

=== RULES ===

The product lock, the look bible and the presenter reference stay exactly the same. Not a single new claim: the hook uses only facts from commercial.md. Music: the same, cut to the exact lengths (music-for-video versions of 6/15 s), ending on the end card.

=== DELIVERY ===

{{CAMPAIGN}}_commercial_15s_hookA_1080x1920.mp4, hookB, hookC; the same in 4:5, 1:1; {{CAMPAIGN}}_commercial_6s_1920x1080.mp4 and _1080x1920.mp4; seasonal versions _{{SEASON}}_; never over an old file (-v2). Table: version, hook (type, text, score), length, format, file.

=== CHECK ===

Frames at 0.0 / 0.5 / 1.0 / 2.0 / 3.0 s of every hook variant side by side: do they really differ in the first 2 s? Open every format at 3 frames and check that nothing is cut off; run the creative-review skill on hookA 9:16.

### AI generator prompt

*Key frame, new hook shot (re-framed for 1:1, example):*

```text
Image 1 = real product photo of {{PRODUCT}} (exact shape, colors, anchors). Image 2 = the approved 9:16 still of shot {{SHOT_NN}}: keep its light, palette, setting and product position, recompose it for a square frame with more space on both sides. Product: {{PRODUCT_LOCK}}. Scene: {{LOOK_BIBLE}}.
Square 1:1 composition, the product whole and centered slightly low, the same key light direction and grade as Image 2. No text, letters or logos anywhere (label area plain for compositing), no other brands, no reflections.
```

*Motion, new hook shot (2 s):*

```text
{{ONE_ACTION_IN_ONE_SENTENCE}}, already underway on the first frame. Camera: one fast but smooth push-in that settles in the last half second. Energetic pace. Audio: {{ONE_OR_TWO_REAL_SOUNDS}}, no music. {{PRODUCT}} keeps its exact shape, size and label area throughout. No on-screen text, subtitles, captions, logo or watermark.
```

## Going further

- Test hooks, not whole spots: 3 hooks × 1 body is the cheapest test in ads.
- 1:1 and 4:5 often need a new still for only 1–2 shots; the agent tells you exactly which.
- Make seasonal versions from the same project so the grade and sound stay the same: the brand looks consistent all year.
