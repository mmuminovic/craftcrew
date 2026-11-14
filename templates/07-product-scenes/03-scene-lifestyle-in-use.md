---
name: Lifestyle — the product where it is really used
category: Product scenes
description: Sell the outcome and the feeling ("this is my morning with it") for the feed, Pinterest and the newsletter; three lifestyle shots in the buyer's real kind of home.
skills: product-scenes, brand-kit, social-formats
plan_first: false
---
Using the product-scenes skill (mode: lifestyle), create 3 lifestyle shots of {{PRODUCT}} ({{BRAND}}) in the space where my customer really uses it. Customer: {{CUSTOMER}} (e.g. "a young mum who works from home in a 60 m² flat in Sarajevo"). The space must look like their home: neither richer nor poorer.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `product/` the real product from several angles (front, three-quarter, top-down if I have it)
- `ref/` 1–3 photos of a space or mood I like (optional; only as a description, not a copy)

Brand colors: {{COLORS}}.
How the product is really used: {{HOW_ITS_USED}} (e.g. "it stands on the kitchen counter next to the kettle and gets picked up in the morning").

=== SHOTS (each one has its own argument) ===

L1 — "This is where it belongs": the product in its place ({{PLACE}}), signs of recent use (crumbs, a mug ring, a folded cloth), no people.
L2 — "In the hand": a hand doing what people really do with the product (picks it up, opens it only if I say so, passes it on). Only a hand, never a face.
L3 — "The wider picture": the product small in the frame, but the brightest or the only sharp point; the space and the time of day read clearly.

=== SET LOOK (the same wording in all three prompts) ===

- Morning, natural light through a window on the left, 5200 K, the same temperature for the space and the product.
- The space's palette in tune with the brand: {{COLORS}} shifted toward natural materials (wood, linen, ceramics).
- Camera at the eye height of a seated person; 50 mm look; aperture f/2.8, the background falls into blur.
- No text in the images; no third-party brands (packaging of other products in the frame without labels).

=== FORMAT ===

Masters in 4:5 and 2:3. Finals: 1080×1350 (feed), 1000×1500 (Pinterest), 1080×1080. Logo only on the Pinterest version, at the bottom, small.

=== DELIVERY ===

1. prompts.md (3 shots, the same look, attachments) — stop.
2. Three .psd masters with the real product and a shadow that follows the window.
3. Finals per channel: {{PRODUCT}}_lifestyle_<channel>_<w>x<h>_<nn>.jpg
4. A contact sheet of all three shots together.

=== CHECK ===

Zoom into hands and fingers (number of fingers, nails, how it is held), objects melting into one another, fake lettering on props. The product's shadow must fall from the window like the shadows of the other objects. On the contact sheet: the same light direction, temperature and camera height in all three.

### AI generator prompt

Run these in your image tool with the real product photo attached as Image 1, 2–4 takes per shot, saved to `{{MATERIAL_FOLDER}}/takes/` under the shot name (`F1_a.png`, `F1_b.png`…). The agent adapts them to your product in prompts.md; the first paragraph and the last two (fidelity, quality, avoid) are fixed: do not change them.

*L1, in its place:*

```text
Image 1 is a photo of the real product. Put this exact object into the scene unchanged: the same silhouette and proportions, the same colors and finish, the same label and printing, and the same state (what is closed stays closed). Create only the surroundings, the light and the shadows around it.

Composition: 4:5 vertical, camera at the eye height of a seated person, slightly angled down; the product on a kitchen counter on the right third, filling about 30% of the frame height.
Setting: a small, lived-in apartment kitchen; a light oak counter with a few faint water rings; behind it a pale lime-washed wall and a window edge on the left; a ceramic mug with a little coffee left, a folded linen tea towel and a few bread crumbs near the product; a shelf with plain jars far behind, out of focus. Foreground: the blurred corner of a wooden cutting board.
Light: morning daylight through the window on the left, 5200 K, soft but directional, falling across the counter so the product sits in the brightest pool of light; the right side of the room drops into gentle shade; no second light.
Shadow: a dark contact shadow under the product and a soft shadow stretching to the right, matching the mug's shadow.
Camera: 50 mm lens look, f/2.8, sharpest point on the product's front, the wall and shelf falling into soft blur.
Mood: unhurried weekday morning. Palette: oak, warm white, sage linen, the product's colors as the accent.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one. Also avoid rooms tidier than anyone lives in, staging that looks arranged, a background that looks pasted behind the subject; no labels or brand marks on any jar or prop.
```

*L2, in the hand:*

```text
Image 1 is a photo of the real product. Put this exact object into the scene unchanged: the same silhouette and proportions, the same colors and finish, the same label and printing, and the same state (what is closed stays closed). Create only the surroundings, the light and the shadows around it.

Composition: 4:5 vertical, close three-quarter view from slightly above; a relaxed adult hand enters from the right edge and is reaching to pick the product up from the same oak counter, fingers just touching its side; the wrist and the cuff of a soft oatmeal knit sleeve are visible, no face, no body beyond the forearm. The product sits on the center-left, label side toward camera.
Setting: the same lived-in kitchen, the mug and linen towel softly behind, the window edge glowing on the left.
Light: the same morning window light from the left, 5200 K, soft, the hand and product sharing one light; gentle shade on the right.
Shadow: contact shadow under the product, the hand's soft shadow falling right.
Camera: 50 mm lens look, f/2.8, focus on the product's front edge and the fingertips.
Mood: an ordinary, real gesture. Palette: oak, warm white, oatmeal knit.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid warped faces or hands, wrong numbers of fingers, skin without pores, lifeless eyes, impossible poses. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one. Also avoid rooms tidier than anyone lives in, staging that looks arranged, a background that looks pasted behind the subject.
```

## Going further

- A photo of your real space (kitchen, shop, workshop) gives you a scene that is genuinely yours.
- Describe the customer as a person, not as "women 25–45": that is what the agent picks the props from.
- If fingers overlap the product, the agent masks the real fingers back over the cut-out: check it zoomed in.
