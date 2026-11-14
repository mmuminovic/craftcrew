---
name: Flat lay — everything on one surface, from above
category: Product scenes
description: The product with its ingredients, tools or "everything you get", shot straight from above for Instagram and Pinterest, with calm surface for the headline and no scrim.
skills: product-scenes, graphic-design
plan_first: false
---
Using the product-scenes skill (mode: flat lay), create a flat lay of {{PRODUCT}} ({{BRAND}}), shot exactly from above, with props that tell {{STORY}} (e.g. "what fits into the morning routine" or "what it is made of").

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `product/` REQUIRED: a photo of the product taken exactly from above (lens parallel to the surface). A front photo cannot be laid flat. If I don't have one, first tell me how to take it (phone overhead, 1 m, daylight from the side) and wait.
- `props.txt` a list of real objects my customer owns (optional)

Brand colors: {{COLORS}}.

=== COMPOSITION ===

- The surface is the background: {{SURFACE}} (e.g. "coarse white linen", "cream-grey terrazzo tile", "old oak wood").
- The product off-center, on a third, the largest or brightest object.
- An odd number of props (5 or 7), all belonging to one owner, laid out along a diagonal; they overlap each other, never the product.
- A third to two thirds of the surface left free: the upper third stays calm surface for the headline.
- Variant B (knolling): the same objects arranged at right angles in a grid, with equal gaps.

=== LOOK ===

- One light source raking in from the left (5500 K), all shadows in the same direction, medium-soft.
- Everything sharp from edge to edge.

=== TEXT (FigCraft) ===

Headline of 3–6 words in the upper third, {{FONT}}, 96–120 px on 1080×1350, a color from the palette with at least 4.5:1 contrast against the surface; logo bottom right.

=== DELIVERY ===

1. prompts.md (variant A diagonal, variant B knolling) — stop.
2. A .psd master with the real product from above, a contact shadow and a shadow in the direction of the light.
3. {{PRODUCT}}_flatlay_instagram-feed_1080x1350_01.png, …_1080x1080_01.png, …_pinterest_1000x1500_01.png

=== CHECK ===

Is the cut-out's perspective really "from above" like the other objects (no visible sides that the others don't show)? All shadows in the same direction and of the same length. Props without fake lettering or labels.

### AI generator prompt

Run these in your image tool with the real product photo attached as Image 1, 2–4 takes per shot, saved to `{{MATERIAL_FOLDER}}/takes/` under the shot name (`F1_a.png`, `F1_b.png`…). The agent adapts them to your product in prompts.md; the first paragraph and the last two (fidelity, quality, avoid) are fixed: do not change them.

*Variant A, diagonal:*

```text
Image 1 is a top-down photo of the real product. Put this exact object into the scene unchanged: the same silhouette and proportions, the same colors and finish, the same label and printing, and the same state (what is closed stays closed). Create only the surroundings, the light and the shadows around it.

Camera: directly overhead, lens parallel to the surface, far enough back that objects near the edges are seen flat-on; 4:5 vertical frame.
Surface: coarse natural white linen with soft creases, filling the whole frame; the upper third of the frame is calm, uncluttered linen in the same warm white tone.
Composition: the product lies on the lower-left third and is the largest, brightest object. Five companion objects run along a diagonal from bottom left to upper right: a small ceramic dish with a few dried lavender buds, a folded cotton cloth in sage green, a wooden spoon, a sprig of eucalyptus, a plain glass of water. They overlap each other slightly but never touch or cover the product.
Light: a single soft daylight source raking in from the left side at a low angle, 5500 K, giving every object a medium-soft shadow falling to the right, all the same length and direction.
Camera settings: 35 mm lens look, f/8, everything sharp edge to edge.
Mood: tidy, fresh, natural. Palette: warm white linen, sage, pale wood, the product's colors as the accent.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one; double shadows; any object seen from the side.
```

## Going further

- Shoot the product from above in the same light you want in the shot (window on the left): the composite then needs almost no correction.
- Give the agent a list of real things your customer uses: props from real life make the shot believable.
- The knolling variant is great for "what's in the box", but only with the real contents of the box.
