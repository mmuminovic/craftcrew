---
name: Floating product with ingredients around it
category: Product scenes
description: Energy and lightness for an ad or a launch — the real product hangs mid-air, slightly tilted, with its real ingredients floating around it. Good for cosmetics, food, drinks, tech.
skills: product-scenes, ad-creative
plan_first: false
---
Using the product-scenes skill (mode: floating), create a shot in which {{PRODUCT}} ({{BRAND}}) floats in mid-air, slightly tilted, with up to 5 kinds of product-related elements floating around it: {{ELEMENTS}} (e.g. "lemon slices, mint leaves, water droplets" or "coffee beans and shards of dark chocolate"). Nothing holds it up.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `product/` a photo of the product taken from slightly below (so the base shows) + a front photo. Description of the base (the only product fact that goes into the prompt): {{BASE_DESCRIPTION}} (e.g. "flat, matte, with a recessed ring")

Brand colors: {{COLORS}}.

=== SHOT ===

- Camera at the product's height or slightly below; the surface underneath and the gap are visible in the frame.
- The product tilted ~12°, "caught mid-move"; more air below it than above.
- One soft shadow on the surface, offset from the point below the product; no contact shadow.
- The elements at different heights and distances, each with its own shadow; one close to the camera, out of focus.
- Background: a single color, a gentle tonal gradient ({{BACKGROUND_TONE}}); 5000 K key, a back light for the edge.

=== FORMAT ===

A 4:5 master with background above and below that can be extended to 9:16. Finals 1080×1350 and 1080×1920 (in 9:16 everything important within y 250–1420).

=== TEXT ===

None in this shot (it is added later in the ad with the ad-creative skill). Keep the top quarter as calm background.

=== DELIVERY ===

1. prompts.md — stop.
2. A .psd master: the cut-out tilted like the generated one, the offset shadow drawn from the product's real silhouette.
3. {{PRODUCT}}_floating_instagram-feed_1080x1350_01.png, …_instagram-story_1080x1920_01.png

=== CHECK ===

No element touches the product or covers its label; the product's shadow matches its real shape and tilt; the elements don't look pasted on (each has a shadow and the same light direction). If there is no photo from below, don't invent the base: either ask for the photo or make a version where the base is not visible.

### AI generator prompt

Run these in your image tool with the real product photo attached as Image 1, 2–4 takes per shot, saved to `{{MATERIAL_FOLDER}}/takes/` under the shot name (`F1_a.png`, `F1_b.png`…). The agent adapts them to your product in prompts.md; the first paragraph and the last two (fidelity, quality, avoid) are fixed: do not change them.

```text
Image 1 is a photo of the real product taken from slightly below. Put this exact object into the scene unchanged: the same silhouette and proportions, the same colors and finish, the same label and printing, and the same state (what is closed stays closed). Create only the surroundings, the light and the shadows around it.

Composition: 4:5 vertical, camera at the product's height looking very slightly up; the product hangs in mid-air in the center, tilted about 12 degrees to the right as if caught mid-turn, its base clearly lifted above a pale stone floor, with more air below it than above. Its underside is flat and matte with a recessed ring.
Companions: fresh lemon slices, mint leaves and small water droplets float around it at different heights and depths, never touching it: two lemon slices low on the left, mint leaves high on the right, droplets scattered; one lemon slice very close to the lens, large and out of focus in the lower right corner. Each element casts its own soft shadow on the floor.
Background: a seamless backdrop in soft pale yellow, slightly lighter behind the product and deeper toward the top.
Light: key light a large soft source from the upper left, 5000 K; a crisp rim from behind right outlines the product and the leaves; gentle fill from the front.
Shadow: one soft shadow of the product on the floor, offset down and to the right of the point directly below it; no contact shadow.
Camera: 85 mm lens look, f/5.6, the product and nearby elements sharp, the nearest slice soft.
Mood: fresh, light, buoyant. Palette: pale yellow, leaf green, white stone.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one; strings, stands or hands holding anything.
```

## Going further

- The elements must really be in the product or go with it: lemon for a product without lemon is a lie in a picture.
- The photo from slightly below is the most important material for this mode: take it at the edge of a table, phone held low.
- For video later, the same shot makes a good start frame for image-to-video in your tool.
