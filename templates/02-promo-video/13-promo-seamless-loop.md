---
name: Seamless loop ad (jewelry/cosmetics, 8 s)
category: Promo video
description: Feed and Stories where the video plays on repeat; good for products people look at (jewelry, watch, candle, cosmetics). The last frame joins the first perfectly. 4:5, 1:1, 9:16.
skills: promo-video, music-for-video
plan_first: false
---
Use the promo-video skill. In EffectCraft, make an ad of exactly 8 s that loops perfectly for {{PRODUCT}} ({{BRAND}}). The last frame must join the first seamlessly (same position, same speed of movement).

=== MATERIAL ({{MATERIAL_FOLDER}}) ===

- `product/` product cut-out, high resolution
- `clips/` a generated light/shine clip from the prompt below (optional)
- `brand/` logo, fonts, colors

=== IDEA ===

The product turns slowly (or light travels across it) and makes exactly one full revolution in 8 s; the text changes in 3 phases: 0–2.7 s "{{LINE_1}}", 2.7–5.3 s "{{LINE_2}}", 5.3–8.0 s logo + "{{CTA}}". Each text exits with the same move the next one enters with, so even the loop point never shows a "beginning".

Hook: the first frame is already mid-movement and the text is readable (a loop has no "intro").

=== SOUND ===

music-for-video: a loop of exactly 4 bars at 120 BPM (8.0 s); the last bar flows into the first with no pause and no tail.

=== DELIVERY ===

Preview → stop. Final: {{CAMPAIGN}}_instagram-feed_8s_1080x1350.mp4, _1080x1080.mp4, _instagram-story_8s_1080x1920.mp4, poster, project.

Check: export the last and the first frame side by side (they must look like adjacent frames); play 3 loops in a row and look for a hitch.

### AI generator prompt

*Key frame (reference: {{MATERIAL_FOLDER}}/product/hero.png as the product, unchanged):*

```text
The exact product from the reference on a seamless {{BACKGROUND_COLOR}} background, soft studio light, a gentle reflection beneath it, minimal, premium. No text, no logos added, no other objects.
```

*Motion prompt (start frame = key frame):*

```text
A soft band of light sweeps slowly across the product from left to right and fades out at the right edge, then the frame returns to exactly the starting light. Locked-off camera, no zoom. 8 seconds, calm, seamless loop. The product does not move or change shape. Avoid: flicker, reflections changing the product's color, new objects.
```

## Going further

- A product filmed on a turntable gives a real 360° loop with no generation at all.
- Knob: a 6 s loop for Stories, 12 s for the feed with more text.
- The same loop without text makes an excellent "living" header for a website.
