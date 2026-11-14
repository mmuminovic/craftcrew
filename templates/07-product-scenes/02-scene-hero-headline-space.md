---
name: Campaign hero shot with room for the headline
category: Product scenes
description: One shot carries the whole campaign (banner, ad, page header, poster); a low-angle hero with a planned headline zone that works in 4:5, 9:16 and 16:9.
skills: product-scenes, ad-creative, graphic-design, typography
plan_first: false
---
Using the product-scenes skill (mode: hero), create one hero shot of {{PRODUCT}} ({{BRAND}}) that works in three formats: feed 4:5, story 9:16 and a horizontal 16:9 banner. The headline is added later in the app, so the shot must have a planned text zone.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `product/` the real product: three-quarter and front, plus a close-up of the label if I have one
- `brand/` logo, brand.json, fonts in brand/fonts/

Brand colors: {{COLORS}}. Font: {{FONT}}.
The campaign's main claim (it decides the angle and the light, but does NOT go into the prompt): {{KEY_MESSAGE}}

=== SHOT ===

- Camera low, slightly below the middle of the product (the product feels bigger and more "important").
- The product on the right third; the left ~40% of the frame is the headline zone: soft, blurred, darker, in the tone {{TEXT_ZONE_TONE}} (in words, e.g. "deep olive").
- Surface: {{SURFACE}} (e.g. dark honed stone); background: a wall in the same tone, far away and out of focus.
- At most 1–2 props, smaller and quieter than the product, tied to it by color or texture; one closer to the camera, out of focus.
- Graded light: brightest on the product, darker toward the edges; 4300 K.

=== FORMAT ===

- Generate a 3:2 master at the highest resolution, with enough background above and below to cut a 9:16 out of it as well (or extend it with content-aware fill / outpainting, never by stretching).
- Finals: 1080×1350, 1080×1920 (text and product inside the zone x 180–900, y 250–1420), 1920×1080.

=== TEXT (set in FigCraft, fonts from the typography skill) ===

1. Headline of 3–8 words: {{HEADLINE}} (if I have none, let ad-creative propose 5 and stop so I can pick)
2. One support line (up to 12 words)
3. A small logo, bottom left; the CTA {{CTA}} only in the ad versions

Headline on 1080×1350: 110–140 px, left-aligned, 2–3 lines; nothing below 28 px.

=== DELIVERY ===

1. prompts.md with the prompt and the attachments — stop so I can run it.
2. {{PRODUCT}}_hero_master.psd (the real product composited in, layers kept)
3. {{PRODUCT}}_hero_instagram-feed_1080x1350_01.png, …_instagram-story_1080x1920_01.png, …_web-banner_1920x1080_01.jpg
4. design-notes.md: two review rounds at phone size and what you changed.

=== CHECK ===

The master next to the original photo (silhouette, color and label identical). Look at every format at ~375 px wide: does the headline read, and is the product the first thing you see? Grayscale test for the headline's contrast. If the text zone runs over the product in any crop, recompose that format.

### AI generator prompt

Run these in your image tool with the real product photo attached as Image 1, 2–4 takes per shot, saved to `{{MATERIAL_FOLDER}}/takes/` under the shot name (`F1_a.png`, `F1_b.png`…). The agent adapts them to your product in prompts.md; the first paragraph and the last two (fidelity, quality, avoid) are fixed: do not change them.

```text
Image 1 is a photo of the real product. Put this exact object into the scene unchanged: the same silhouette and proportions, the same colors and finish, the same label and printing, and the same state (what is closed stays closed). Create only the surroundings, the light and the shadows around it.

Composition: 3:2 horizontal frame, camera low, just below the product's middle, looking slightly up; the product stands on the right third and fills about 55% of the frame height. The left 40% of the frame is a soft, out-of-focus stretch of deep olive wall that darkens gently toward the left edge, calm enough to carry a headline later.
Set: the product stands on a dark honed stone slab with a faint matte texture; the wall behind is far away and fully defocused in the same deep olive tone. One small sprig of dried grass lies on the slab in the near foreground on the left, heavily out of focus.
Light: key light a medium soft source from the upper right, slightly behind the product, 4300 K, so the brightest value in the whole frame is on the product; a dim warm bounce from the front left holds the shadow side; a narrow rim from behind left separates the product's left edge from the wall. Light falls off toward every edge of the frame.
Shadow: a dark contact shadow at the base, a soft cast shadow running forward left.
Camera: 100 mm lens look, f/4, the product sharp from front to back, the foreground sprig and the wall soft.
Mood: quiet confidence, evening calm. Palette: deep olive, charcoal stone, warm amber highlights.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one. Also avoid rooms tidier than anyone lives in, staging that looks arranged, a background that looks pasted behind the subject.
```

## Going further

- Write the key message before the agent picks the angle: "it's light" needs a different light than "it lasts for years".
- Ask the agent to lay the headline over all three crops before the finals: the text zone must be the same in all of them.
- If you have three directions (dark and sculptural, bright and graphic, soft and natural), have it write one prompt for each and decide only once you see the takes.
