---
name: Macro close-up of one material or detail
category: Product scenes
description: Proof of quality (a stitch, a texture, a finish, a mechanism) for a carousel, an extra shop image or a "detail" ad; two macro shots, one property each, real texture composited.
skills: product-scenes, product-photo
plan_first: false
---
Using the product-scenes skill (mode: close-up), create 2 macro shots of {{PRODUCT}} ({{BRAND}}), each showing one property: C1 {{FEATURE_1}} (e.g. "hand stitching on the leather edge"), C2 {{FEATURE_2}} (e.g. "the matte finish of the ceramic").

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `product/closeup/` SHARP close-up photos of that part, one for each property (without them the composite cannot bring back the real texture)
- `product/` the whole product, for orientation

Brand colors: {{COLORS}}.

=== SHOTS ===

C1 — the detail fills ~70% of the frame, the crop cuts boldly through the product (the whole object is not visible); behind it a soft, dark, fully blurred background.
C2 — the detail in the lower half, above it a calm, blurred stretch of the product's surface in the same tone.
Light: raking, at a shallow angle to the surface, from the left; C1 harder (leather, stitching), C2 softer (ceramic); 4800 K.
In the prompt I do NOT describe what the light reveals (the texture comes from the reference).

=== FORMAT ===

Generate a square and a 4:5 at maximum resolution. Finals 1080×1350 (carousel slide) and 2000×2000 (extra shop image, if it matches the real product 1:1).

=== DELIVERY ===

1. prompts.md — stop.
2. Two .psd masters: the real texture from my photo composited over the generated detail.
3. {{PRODUCT}}_closeup_<feature>_1080x1350_01.jpg and …_2000x2000_01.jpg

=== CHECK ===

Compare the texture at 100% with my detail photo: the same stitch, the same number of stitches, the same grain. If the generator invents a detail the product doesn't have (an extra seam, a different edging), the take is rejected, not retouched.

### AI generator prompt

Run these in your image tool with the real product photo attached as Image 1, 2–4 takes per shot, saved to `{{MATERIAL_FOLDER}}/takes/` under the shot name (`F1_a.png`, `F1_b.png`…). The agent adapts them to your product in prompts.md; the first paragraph and the last two (fidelity, quality, avoid) are fixed: do not change them.

*C1:*

```text
Image 1 is a close-up photo of a detail of the real product; Image 2 shows the whole product for orientation. Put this exact object and this exact detail into the scene unchanged: the same silhouette and proportions, the same colors and finish, the same label and printing, and the same state (what is closed stays closed). Create only the surroundings, the light and the shadows around it.

Framing: an extreme close-up of the detail shown in Image 1 filling about 70% of a 4:5 frame; the crop cuts boldly through the product so only this part is seen; the detail runs diagonally from lower left to upper right.
Background: a dark, warm charcoal space behind the product, completely defocused, with a faint lighter glow on the right.
Light: a small, fairly hard source from the left, skimming the surface at a very shallow angle, 4800 K; a dim warm bounce from the right keeps the shadow side from going black.
Camera: macro lens look, about 1:2 magnification, f/5.6; the plane of focus lies along the detail, the sharpest point at its center; everything in front and behind falls off quickly.
Mood: craft, care, quiet pride. Palette: charcoal, warm tan, the product's own colors.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one; extra stitches, seams or parts that are not in Image 1.
```

## Going further

- Shoot the detail with your phone in macro mode by a window, light from the side: that is half the success.
- One property per shot. Two details in the same shot cancel each other out.
- The close-up works best as the second or third carousel slide, after the hero shot.
