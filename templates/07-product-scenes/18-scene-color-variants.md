---
name: Color variants — the same scene for every color
category: Product scenes
description: The product comes in 3–6 colors or scents and you need identical shots for the variant picker, a grid post and a carousel; one scene, real color of every variant from the photo.
skills: product-photo, product-scenes, graphic-design
plan_first: false
---
Create a color variant set for {{PRODUCT}} ({{BRAND}}): colors {{COLOR_LIST}}. Every variant in an identical scene; ONLY the product differs. Each product's color is the color of my photo, never the generator's.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `colors/` a real photo of every color, the same angle, the same light (the same session if possible). If the colors look different than in real life, first use the product-photo skill: match each one to the real product (I confirm the color by looking at the product).

Brand colors: {{COLORS}}.

=== SCENE (one, generated once) ===

- Generate ONE empty scene with a stand-in product (reference = the most neutral color), then composite the real cut-out of every color into it in the same spot, at the same size, with the same shadow.
- A neutral background so it doesn't change how the product's color reads: {{NEUTRAL_BACKGROUND}} (e.g. "warm light grey, no tint").
- Soft light, 5500 K, the same contact shadow copied as a layer onto every variant.

=== FORMATS ===

1. Per color: 2000×2000 (shop, variant picker).
2. Grid 1080×1350: all colors in one frame (2×2 or 2×3), the same scale, the same shadows, the color name under each ({{FONT}}, 36 px).
3. Carousel 1080×1350: one slide per color, the color name in the same position on every slide.

=== DELIVERY ===

1. prompts.md (1 scene) — stop.
2. {{PRODUCT}}_scene_master.psd with a layer group per color.
3. {{PRODUCT}}_color-<color>_2000x2000.jpg for every color; {{PRODUCT}}_colors-grid_1080x1350.png; {{PRODUCT}}_carousel-<nn>_1080x1350.png
4. A color table: name, HEX sampled from my photo, HEX on the final (they must be the same ±2).

=== CHECK ===

All variants side by side — the same position (±2 px), the same size, the same shadow. Sample the product's color on the final and on the original photo: the same.

### AI generator prompt

Run these in your image tool with the real product photo attached as Image 1, 2–4 takes per shot, saved to `{{MATERIAL_FOLDER}}/takes/` under the shot name (`F1_a.png`, `F1_b.png`…). The agent adapts them to your product in prompts.md; the first paragraph and the last two (fidelity, quality, avoid) are fixed: do not change them.

```text
Image 1 is a photo of the real product in its most neutral color. Put this exact object into the scene unchanged: the same silhouette and proportions, the same colors and finish, the same label and printing, and the same state (what is closed stays closed). Create only the surroundings, the light and the shadows around it.

Composition: square frame, three-quarter view, camera slightly above the product's middle; the product centered, filling about 60% of the frame height, on a low rectangular plinth of pale travertine stone whose top edge runs horizontally just below the frame's middle.
Background: a seamless warm light grey wall, completely neutral in hue, a gentle falloff from lighter behind the product to slightly darker at the corners.
Light: a large soft key from the front left at about 45 degrees, 5500 K; a soft white fill from the right at about 1:2; a faint rim from behind right to separate the edge.
Shadow: a crisp contact shadow on the travertine and a soft, short shadow falling right and back.
Camera: 90 mm lens look, f/11, everything sharp, neutral white balance, no color cast anywhere in the scene.
Mood: calm, even, honest about color. Palette: neutral warm light grey and pale travertine only, so the product's color is the only color.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one; colored light, tinted shadows or colored reflections.
```

## Going further

- Shoot all colors in one session, on a tripod: the composite then swaps only one layer.
- Write the color name the way it appears in the shop: the customer looks for "Olive", not "green 2".
- The grid with all colors makes a great first carousel slide or Pinterest pin (1000×1500).
