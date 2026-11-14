---
name: Bundle and gift set — several products, one story
category: Product scenes
description: Selling a bundle, a gift box or a collection, where the buyer must see what's inside and how it looks as a gift; knolling, gift hero and unboxing with exact relative sizes.
skills: product-scenes, product-photo, graphic-design
plan_first: false
---
Create a set for the bundle {{BUNDLE_NAME}} ({{BRAND}}) that contains: {{BUNDLE_CONTENTS}} (exactly that, no less and no more). Bundle price {{PRICE}} (savings {{SAVINGS}} only if it is the real difference from the sum of the individual prices).

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `products/` a real photo of every product in the bundle (front + top-down), all in similar light
- `box/` a photo of the real gift box/packaging, open and closed (if I have it). If I don't, there is no box in the shot.

Brand colors: {{COLORS}}.

=== SHOTS ===

B1 CONTENTS (flat lay, knolling) — all products laid out in a grid from above, equal gaps, on {{SURFACE}}; the real box next to them if it exists. For the shop and "what's inside".
B2 GIFT (hero) — the bundle as a gift: the closed real box with the products in front, soft fabric, one warm light; headline zone at the top.
B3 OPENING (lifestyle) — hands holding the open real box, the products inside. Only if I have a photo of the open box from above.

Every product is a real cut-out; the products' relative sizes must be exact (measure from {{DIMENSIONS_EACH}}).

=== TEXT (FigCraft) ===

B1: headline "{{BUNDLE_NAME}}" + a small label next to each product (name, 2–4 words).
B2: headline of 3–6 words + {{PRICE}} (+ "{{SAVINGS}} less than buying separately" only if true) + {{CTA}}.

=== DELIVERY ===

1. prompts.md — stop.
2. .psd masters. 3. {{BUNDLE_NAME}}_bundle_<B1|B2|B3>_<channel>_<w>x<h>.png (2000×2000, 1080×1350, 1080×1920).
4. Scale check: a table of product → real height → height in px in B1.

=== CHECK ===

The size ratio of the products in B1 matches the real measurements (±3%). Every product in the bundle is in the shot, and none that isn't. No generated boxes, ribbons with writing or greeting cards with text.

### AI generator prompt

Run these in your image tool with the real product photo attached as Image 1, 2–4 takes per shot, saved to `{{MATERIAL_FOLDER}}/takes/` under the shot name (`F1_a.png`, `F1_b.png`…). The agent adapts them to your product in prompts.md; the first paragraph and the last two (fidelity, quality, avoid) are fixed: do not change them.

*B1, contents knolling:*

```text
Image 1, Image 2, Image 3 and Image 4 are top-down photos of four real products that make up one gift set. Put these exact objects into the scene unchanged: the same silhouettes and proportions, the same colors and finish, the same labels and printing, and the same state (what is closed stays closed). Create only the surroundings, the light and the shadows around them. Keep their relative sizes exactly as in the photos.

Camera: directly overhead, lens parallel to the surface, square frame.
Composition: knolling — the four products laid out in a tidy grid with right angles and equal gaps, aligned to the frame edges, Image 1 the largest at the top left; the grid sits in the lower two thirds of the frame; the upper third is calm, even surface in the same tone.
Surface: smooth warm sand-colored paper with a very fine fiber texture.
Light: one large soft source from the upper left, 5000 K, giving each object a soft, short shadow toward the lower right, all the same length; no second shadow.
Camera settings: 50 mm lens look, f/8, everything sharp edge to edge.
Mood: orderly, generous, clear. Palette: warm sand, soft white, the products' own colors.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one; extra objects, boxes, ribbons or cards.
```

*B2, gift hero:*

```text
Image 1 is a photo of the real gift box, closed; Image 2 and Image 3 are photos of two real products from the set. Put these exact objects into the scene unchanged: the same silhouettes and proportions, the same colors and finish, the same labels and printing, and the same state (what is closed stays closed). Create only the surroundings, the light and the shadows around them.

Composition: 4:5 vertical, three-quarter view slightly above; the closed box stands center-right on a soft fold of heavy cream velvet, the two products standing in front of it to the left and right, slightly overlapping the box's lower edge but never each other. The upper third is a softly lit warm taupe wall, calm.
Light: a single warm soft key from the upper left, 3400 K, the box's front and the products' fronts the brightest values; a faint warm bounce from the velvet; the frame edges fall into gentle shadow.
Shadow: contact shadows where the box and products press into the velvet, soft shadows to the right.
Camera: 85 mm lens look, f/5.6, box and products sharp, velvet folds softening toward the edges.
Mood: a gift someone will be glad to receive. Palette: cream, taupe, warm gold light, the products' colors.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one; ribbons, tags or cards with writing.
```

## Going further

- Shoot all the products in the bundle on the same day, from the same height and in the same light: the composite becomes easy.
- If the bundle has no box yet, VectorCraft/DesignCraft can design one, but it goes into the scene only once a real photo or render exists (`product-3d`).
- Calculate the savings openly and verifiably: the sum of the individual prices minus the bundle price.
