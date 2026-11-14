---
name: Size comparison — how big it really is
category: Product scenes
description: Customers ask "how big is it" or return the product because they expected another size; dimension lines on a real photo, plus a scale-exact comparison with a familiar object.
skills: product-scenes, product-photo, typography
plan_first: false
---
Create a size comparison image for {{PRODUCT}} ({{BRAND}}). Real measurements: {{DIMENSIONS}} (H × W × D in cm). The scale in the image must be exact; the generator doesn't know sizes, so you calculate the scale.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `product/` the real product front (orthographic, as little perspective as possible) and three-quarter
- `scale/` BEST: my own real photo of the product in the hand or next to an object of known size (an A4 sheet, a standard mug, a phone without a logo). If I have one, use it and generate nothing.

=== TWO VARIANTS ===

V1 DIMENSION LINES (always): a real photo on a clean background + dimension lines with the measurements in cm (and inches if I sell outside the region), set in FigCraft. Lines 3 px, arrows at the ends, numbers in {{FONT}} 52 px on 2000×2000, tabular figures.
V2 NEXT TO A FAMILIAR OBJECT (only if there is no real photo): a generated scene with an object of known size ({{KNOWN_OBJECT}}, e.g. "a standard A4 sheet, 21 × 29.7 cm") in the SAME plane as the product. The agent measures the object in pixels, calculates px/cm and scales the real cut-out exactly to my measurements. Hands are NOT used for scale (hands differ).

=== TEXT ===

V1: the headline "Actual size" or {{HEADLINE}} + dimension lines. V2: a short label with the product's and the object's measurements ("A4 sheet · 21 × 29.7 cm"). No "compact", "huge" and similar words without a number.

=== DELIVERY ===

1. For V2, prompts.md — stop.
2. {{PRODUCT}}_scale_dimensions_2000x2000.png (V1), {{PRODUCT}}_scale_compare_2000x2000.png (V2), both also in 1080×1350.
3. scale-check.md: px/cm from the known object, the product's height in px, the calculated height in cm.

=== CHECK ===

The calculated size of the product in the image deviates by at most ±3% from the real size. The perspective of the known object and of the product is the same (the same plane, the same camera angle); if not, V2 is rejected and only V1 remains.

### AI generator prompt

Run these in your image tool with the real product photo attached as Image 1, 2–4 takes per shot, saved to `{{MATERIAL_FOLDER}}/takes/` under the shot name (`F1_a.png`, `F1_b.png`…). The agent adapts them to your product in prompts.md; the first paragraph and the last two (fidelity, quality, avoid) are fixed: do not change them.

*V2, next to an A4 sheet:*

```text
Image 1 is a straight-on photo of the real product. Put this exact object into the scene unchanged: the same silhouette and proportions, the same colors and finish, the same label and printing, and the same state (what is closed stays closed). Create only the surroundings, the light and the shadows around it.

Composition: square frame, camera directly overhead, lens parallel to a desk surface; the product lies flat on the right half; on the left half, a single blank standard A4 sheet of white paper lies flat in exactly the same plane, its long edge parallel to the frame's side, fully visible with all four corners. Product and sheet do not overlap; a clear gap between them.
Surface: smooth medium-grey matte desk surface, even, no texture pattern.
Light: one large soft source from the top of the frame, 5500 K, giving both objects the same short soft shadow toward the bottom; even brightness across the whole frame.
Camera: 50 mm lens look, f/11, everything sharp, no perspective distortion at the edges.
Mood: factual, clear. Palette: mid grey, paper white, the product's colors.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one; any writing, lines or marks on the paper; hands; rulers with numbers.
```

## Going further

- Most convincing of all: photograph the product yourself next to an A4 sheet or in your hand with your phone, and skip generation.
- Dimension lines are always exact and never lie: make V1 a mandatory image in every listing.
- If the product comes in several sizes, make one image with all sizes at the same scale.
