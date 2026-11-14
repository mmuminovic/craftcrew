---
name: Before and after — two situations, one change
category: Product scenes
description: The product changes a visible situation (mess to order, empty shelf to styled, cold light to warm); identical halves except one change, real photos only when it's a result claim.
skills: product-scenes, ad-creative, graphic-design
plan_first: false
---
Using the product-scenes skill (mode: infographic, before/after), create a before/after for {{PRODUCT}} ({{BRAND}}). The change: {{CHANGE}} (e.g. "a drawer full of cables → the same drawer with an organizer").

=== IMPORTANT: WHAT MAY BE GENERATED ===

- If the change is a RESULT of the product (cleaning, skin, hair, health, body weight, energy savings), both sides MUST be real photos of the same place under the same conditions, with no retouching of the result. In that case I don't write a single AI prompt; just align, even out the light and set the text. Cosmetics and health are regulated: ask me whether I'm entitled to the claim.
- If the change is a SITUATION the product makes possible (an orderly drawer, a tidy desk), the scene may be generated, and the product is a real cut-out.

My case: {{RESULT_OR_SITUATION}}.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `product/` the real product (from the angle in the shot)
- `before_after/` real before and after photos (mandatory for a result)

Brand colors: {{COLORS}}.

=== SHOT ===

- Both halves identical in everything (camera, angle, light, space, objects) except the one thing being compared.
- Layout: two halves of 540×1350 side by side, or top/bottom at 1080×675; a clear divider ({{DIVIDER_COLOR}}, 8 px) or an arrow.
- "Before" slightly cooler and more muted in the grade only if that is how it really is; don't make "before" artificially worse.

=== TEXT (FigCraft, {{FONT}}) ===

On each half a label of 2–4 words in the customer's language ("Where's the charger?" → "Everything in its place"), in the same position on both halves, 56–64 px. Below/above: the product name and {{CTA}}. No numbers I haven't measured.

=== DELIVERY ===

1. prompts.md (if it's a situation: 2 prompts with identical text except for one sentence) — stop.
2. {{PRODUCT}}_beforeafter_master.psd. 3. …_instagram-feed_1080x1350_01.png, …_instagram-story_1080x1920_01.png, …_carousel_01_1080x1350.png and _02_
4. A note: which half is a real photo, which is generated.

=== CHECK ===

Overlay both halves at 50% opacity — everything except the change must line up (angle, furniture edges, light). If anything else differs, redo it or reject it.

### AI generator prompt

Run these in your image tool with the real product photo attached as Image 1, 2–4 takes per shot, saved to `{{MATERIAL_FOLDER}}/takes/` under the shot name (`F1_a.png`, `F1_b.png`…). The agent adapts them to your product in prompts.md; the first paragraph and the last two (fidelity, quality, avoid) are fixed: do not change them.

*"Before" (situation):*

```text
No product in this frame.

Composition: 4:5 vertical, camera directly above an open wooden desk drawer, lens parallel to the drawer's bottom; the drawer fills the frame with a thin margin of the desk's light oak edge around it.
Scene: the drawer is crowded with a realistic everyday tangle: several charging cables knotted together, a pair of wired earphones, loose paper clips, two plain pens, a roll of tape, a few coins, a phone charger brick — all generic, without logos or text.
Light: soft daylight from a window on the left, 5000 K, raking slightly across the drawer so the cables cast soft shadows to the right; no second light.
Camera: 35 mm lens look, f/8, everything sharp.
Mood: ordinary mild frustration. Palette: oak, black and white cables, muted metal.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color; brand marks or writing on any object.
```

*"After" (same camera, one change):*

```text
Image 1 is a top-down photo of the real product, a drawer organizer. Put this exact object into the scene unchanged: the same silhouette and proportions, the same colors and finish, the same label and printing, and the same state. Create only the surroundings, the light and the shadows around it.

Composition: 4:5 vertical, the identical camera position directly above the same open wooden desk drawer, the same framing and the same oak desk edge as in the "before" frame.
Scene: the product sits inside the drawer, filling it; the same objects as before — charging cables now coiled neatly, the earphones, paper clips, two pens, tape, coins, the charger brick — each resting in its own compartment of the organizer.
Light: the identical soft daylight from a window on the left, 5000 K, the same shadow direction to the right.
Camera: 35 mm lens look, f/8, everything sharp.
Mood: quiet satisfaction. Palette: oak, the product's colors, black and white cables.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one; new objects that were not in the "before" frame.
```

## Going further

- A real before/after photo of the same place is the strongest proof you have: take it with a tripod, or with the phone resting on the same spot.
- Put the same objects in "after" as in "before": if new ones appear, the customer senses a trick.
- As a carousel: slide 1 "before" with a question, slide 2 "after" with the product.
