---
name: Studio shot on a seamless backdrop
category: Product scenes
description: A calm, exact studio shot of the real product for the feed, a brand page or a campaign catalogue (not the main shop image); two angles, one look, seamless sweep.
skills: product-scenes, product-photo, brand-kit
plan_first: false
---
Using the product-scenes skill (mode: studio), create a set of 2 studio shots of {{PRODUCT}} by {{BRAND}}. In every shot the product must be the real cut-out from my photo, never generated.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `product/` photos of the real product: front, three-quarter (sharp, true colors, ideally 3000 px+)
- `brand/` logo.svg (or logo.png with a transparent background), brand.json if it exists

Brand colors: {{COLORS}}. Font: {{FONT}}.
If the photo has dust, a wrong color or a messy background, first clean it up with the product-photo skill and use that cleaned version as the reference.

=== SHOTS ===

F1 — front, camera at the height of the product's middle, the product fills ~70% of the frame height. Argument: "this is exactly how it arrives".
F2 — three-quarter, camera ~15° above, the shadow as a graphic shape falling right and back. Argument: "it has form and weight".
A shot may only use an angle I have a real photo of.

=== FORMAT ===

- Generated master in 4:5 at the tool's highest resolution, with at least 15% breathing room on every side (so the crops never have to invent anything).
- Finals: 1080×1350 (Instagram feed), 1080×1080, 2000×2000 (brand page). Every crop is recomposed, never stretched.

=== LOOK (one look for the whole set, the same wording in both prompts) ===

- Background: a seamless paper sweep, no seam and no corner; a light product on a darker background, a dark product on a lighter one. Color: {{BACKGROUND_COLOR}} (in words, e.g. "warm mid-grey").
- Light: one large soft source high on the left, 5500 K; a second source only for the shadow side or the edge.
- Camera: 90 mm look, stopped down (the whole product sharp), neutral white balance.
- A contact shadow is mandatory.
- Text: none. Only the logo in the 1080 formats, bottom right, ~10% of the width, 80 px from the edges.

=== DELIVERY (everything into this task's folder) ===

1. prompts.md: notes on the product, the set's look, a prompt per shot, attachments (Image 1 = front cut-out…), aspect ratio. Stop there and tell me exactly what to run.
2. Once I drop the takes into {{MATERIAL_FOLDER}}/takes/: {{PRODUCT}}_F1_master.psd and {{PRODUCT}}_F2_master.psd with the real product composited in.
3. Finals: {{PRODUCT}}_studio_instagram-feed_1080x1350_01.jpg, …_1080x1080_01.jpg, …_brand_2000x2000_01.jpg (JPEG through LightCraft).
4. A table: shot, take, why that one, what you fixed.

=== CHECK ===

Put every master next to the original photo at the same size and compare silhouette, color and label. Zoom into the edges (no halos); the contact shadow must be there, and the shadow must fall away from the light source. If the generated product's angle differs from all of my photos, reject the take and change only one thing in the prompt.

### AI generator prompt

Run these in your image tool with the real product photo attached as Image 1, 2–4 takes per shot, saved to `{{MATERIAL_FOLDER}}/takes/` under the shot name (`F1_a.png`, `F1_b.png`…). The agent adapts them to your product in prompts.md; the first paragraph and the last two (fidelity, quality, avoid) are fixed: do not change them.

*F1, front:*

```text
Image 1 is a photo of the real product. Put this exact object into the scene unchanged: the same silhouette and proportions, the same colors and finish, the same label and printing, and the same state (what is closed stays closed). Create only the surroundings, the light and the shadows around it.

Composition: straight-on view, camera at the height of the product's middle, the product standing slightly below the center of a 4:5 vertical frame and filling about 70% of the frame height, even generous space on every side.
Background: a seamless paper sweep in warm mid-grey, no seam and no corner, a gentle falloff from lighter directly behind the product to a deeper grey toward the top edge.
Light: key light a large soft source high on the left at about 45 degrees, 5500 K; a broad white bounce on the right keeps soft detail on the shadow side at roughly a 1:3 ratio; a thin rim from behind on the right lifts the product's right edge off the background.
Shadow: a dark, tight contact shadow where the product meets the floor and a short soft cast shadow falling right and back.
Camera: 90 mm lens look, f/11, the whole product sharp front to back, neutral white balance, clean low-noise file.
Mood: calm, exact, honest. Palette: warm grey and off-white, the product's own colors the only saturated element.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one.
```

*F2, three-quarter with a graphic shadow:*

```text
Image 1 is a photo of the real product. Put this exact object into the scene unchanged: the same silhouette and proportions, the same colors and finish, the same label and printing, and the same state (what is closed stays closed). Create only the surroundings, the light and the shadows around it.

Composition: three-quarter view, camera about 15 degrees above the product, the product on the left third of a 4:5 frame, filling about 60% of the height.
Background: the same seamless warm mid-grey paper sweep, no seam, no corner.
Light: a small, harder key low on the left at about 30 degrees above the floor, 5500 K, so the product throws a long, clean-edged shadow that runs diagonally to the right and back across the sweep and becomes part of the composition; a soft white bounce from the front right holds detail on the shadow side.
Shadow: a dark contact shadow at the base, then a cast shadow twice the product's height with an edge that softens with distance.
Camera: 90 mm lens look, f/11, everything sharp, neutral white balance.
Mood: graphic, quiet, sculptural. Palette: warm grey with charcoal shadow, the product's colors the only accent.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one.
```

## Going further

- Send a photo taken from the same camera height as the shot: the composite is only as good as the angle of the photo.
- If the product is glossy (glass, lacquer, metal), add a photo that shows how it reflects: the agent then describes the reflection field instead of just "shine".
- For a product range, keep the same background and the same camera height: the feed looks like one shoot.
