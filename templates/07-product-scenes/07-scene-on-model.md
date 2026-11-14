---
name: On-model — worn, held or applied
category: Product scenes
description: The buyer must see size, fit or how it's worn (jewellery, watches, glasses, bags, clothing, cosmetics in the hand); two on-model shots where the person serves the product.
skills: product-scenes, brand-kit
plan_first: false
---
Using the product-scenes skill (mode: on-model), create 2 shots in which a person wears or holds {{PRODUCT}} ({{BRAND}}). The person serves the product: the shot proves {{WHAT_IT_PROVES}} (e.g. "the size of the bag on the shoulder" or "how the watch sits on a slim wrist").

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `product/` the real product from the angle it is seen at on the body (e.g. a watch from above and at 30°, a bag from the front and the side)
- `model/` (optional) photos of my model WITH a signed release; no release, no real face
- `logo/` the logo or label as a file (for textiles, so the real label can be put back onto the fold)

Product type: {{RIGID_OR_TEXTILE}} (rigid: bottle, glasses, watch — the real cut-out goes in; textile: keeps the generated shape, but the color is corrected to my photo and the real label is put back).

=== MODEL (the same words in both prompts) ===

{{MODEL_DESCRIPTION}} (e.g. "a woman, late twenties, slim, dark hair in a low bun, natural skin with visible texture, makeup not the focus"). Resembles no known person.

=== SHOTS ===

M1 — a crop from shoulder to waist (or wrist and hand for a watch/jewellery); crops fall between joints, never on a joint; the hand is doing something real.
M2 — wider, a three-quarter figure in a simple space; the gaze goes out of frame toward the side where the text goes.
Light: a large soft key from the left, 5000 K; a simple background: {{BACKGROUND}}.

=== FORMAT ===

A 4:5 master with room above the head for 9:16. Finals 1080×1350, 1080×1920.

=== DELIVERY ===

1. prompts.md — stop.
2. .psd masters: a rigid product as the real cut-out with the fingers masked over it; textiles with the color taken from my photo (masked Hue/Saturation) and the real label bent along the fold.
3. {{PRODUCT}}_onmodel_instagram-feed_1080x1350_01.jpg, …_instagram-story_1080x1920_01.jpg
4. A note on which shots have a generated product shape (textiles) — those shots do NOT go on the product page.

=== CHECK ===

Zoom into the face, eyes, teeth, hands and the number of fingers. A changed cut, pocket, seam or strap = rejected take. Compare the textile's color with the original at the same size.

### AI generator prompt

Run these in your image tool with the real product photo attached as Image 1, 2–4 takes per shot, saved to `{{MATERIAL_FOLDER}}/takes/` under the shot name (`F1_a.png`, `F1_b.png`…). The agent adapts them to your product in prompts.md; the first paragraph and the last two (fidelity, quality, avoid) are fixed: do not change them.

*M1, rigid product (watch on the wrist):*

```text
Image 1 is a photo of the real product. Put this exact object into the scene unchanged: the same silhouette and proportions, the same colors and finish, the same label and printing, and the same state (what is closed stays closed). Create only the surroundings, the light and the shadows around it.

Composition: 4:5 vertical, a close crop of a woman's left forearm and hand resting on the edge of a pale linen-covered table, the wrist turned slightly toward the camera so the product on the wrist faces the lens at about 30 degrees; the crop runs from mid-forearm to the fingertips, never cutting at a joint. The fingers rest loosely around a plain white ceramic cup.
Model: a woman in her late twenties, slim build, natural skin with visible texture and fine hair on the forearm, short natural nails, the sleeve of a cream cotton shirt pushed back. She resembles no known person.
Setting: a simple light room, a soft out-of-focus warm white wall behind, the upper third of the frame calm wall in the same tone.
Light: a large soft key from the left window side, 5000 K, wrapping the forearm; a gentle bounce from the right; the product catches the brightest highlight in the frame.
Shadow: soft contact shadow of the forearm and cup on the linen.
Camera: 85 mm lens look, f/4, sharpest point on the product, fingers slightly softer.
Mood: calm, everyday elegance. Palette: cream, warm white, soft skin tones, the product as the accent.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid warped faces or hands, wrong numbers of fingers, skin without pores, lifeless eyes, impossible poses. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one.
```

## Going further

- A real model with a release always beats a generated one: send 3–4 of her photos in the same light.
- For clothing, ask the agent for a table of which shots show a generated cut: those go to social media only.
- Copy the model description word for word into every prompt of the set, or you get a different person in every shot.
