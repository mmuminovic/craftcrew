---
name: Shop window vinyl (cut and printed film)
category: Posters & print
description: Seasonal window decoration, new collection, opening or sale applied to the glass — cut-vinyl message readable from the sidewalk, optional printed scene in the lower third, mockup on a photo of your window.
skills: graphic-design, typography, product-scenes
plan_first: false
---
Make a shop window decoration for {{BRAND}} for {{OCCASION}}: vinyl on a {{GLASS_WIDTH}}×{{GLASS_HEIGHT}} mm pane. It must work from two viewpoints: from the sidewalk at 3–5 m (the message) and up close (the detail). The inside of the shop must still be visible through the glass.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `brand/` logo.svg (vector required for cut vinyl), fonts/, brand.json
- `window/` a photo of the window from outside, straight on, with a tape measure or a known dimension (door, frame) in shot
- `product/` real photos of the product if it goes on the vinyl

Message: {{MESSAGE}} (max 5 words). Offer, if it is real: {{DISCOUNT}} until {{DEADLINE}}. Opening hours (for the door): {{OPENING_HOURS}}.
Mounting: {{OUTSIDE_OR_INSIDE}} — if it is applied from the inside, the print is mirrored (ask the printer for "reverse print").

=== TWO LAYERS ===

1. Cut vinyl (VectorCraft): message and logo as vector curves in one color ({{VINYL_COLOR}}, e.g. matte white), no details smaller than 5 mm (they cannot be cut), letters at least 80 mm tall. The cut contour on a separate "CutContour" layer as a spot color.
2. Printed vinyl (optional): a scene or the product in the lower third of the glass (up to ~100 cm from the floor) so the upper part stays transparent.

=== FORMAT ===

Dimensions from the actual glass minus 10 mm on every side (the frame). If the glass is wider than 1500 mm, the printer applies it in strips: ask for the strip width, nothing important across a seam. Resolution of the printed part 150 ppi at full size.

=== DELIVERY ===

1. Mockup: the design placed on the photo of the window (PhotoCraft) — stop so I can approve.
2. prompts.md for the scene (if it is generated) — stop.
3. {{BRAND}}_window_cut.vcraft + _cut.pdf (vectors and CutContour only), _window_print.pdf (printed part, bleed per the printer), _mockup.png.
4. Mounting instructions: what is mirrored, which side is up, measurements from the floor.

=== CHECK ===

On the mockup the message is readable from the sidewalk (shrink to 15 cm wide), and the inside of the shop is still visible. The thinnest cut-vinyl detail ≥ 5 mm. If it is mounted from the inside, the PDF is mirrored.

### AI generator prompt

*Winter scene for the lower third of the glass:*

```text
Image 1 is a photo of the real product. Put this exact object into the scene unchanged: the same silhouette and proportions, the same colors and finish, the same label and printing, and the same state (what is closed stays closed). Create only the surroundings, the light and the shadows around it.

Composition: a very wide 4:1 horizontal frame for the lower band of a shop window; the product stands on the right third, three-quarter view at its own height, nestled into a low drift of soft white felt snow; scattered along the band from left to right, small fir sprigs, pine cones and a few undyed wool pompoms, all low, never higher than the product. The top edge of the frame fades into a soft, even pale grey so it can be cut cleanly.
Light: soft, even winter daylight from the upper left, 6000 K; a gentle warm 3000 K glow from the right as if from the shop inside.
Shadow: soft contact shadows in the felt snow.
Camera: 70 mm lens look, f/8, everything sharp.
Mood: cozy winter shop window. Palette: snow white, fir green, warm wood, the product's colors.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one; signs, cards or tags with writing.
```

## Going further

- A photo of the window from outside, straight on and in daylight, is the most important material: the agent builds the mockup on it.
- Leave the upper part of the glass transparent: a shop you can see into sells more than covered glass.
- Opening hours on the door go on as a small piece of cut vinyl, not into the seasonal decoration.
