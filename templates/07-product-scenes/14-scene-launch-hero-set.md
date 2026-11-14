---
name: Launch set — teaser, reveal, hero, available now
category: Product scenes
description: Launching a new product and need a run of posts that builds tension and reveals it, from a real silhouette at D-7 through a detail and the hero to the product in life.
skills: product-scenes, ad-creative, carousel
plan_first: false
---
Create a launch set for the new product {{PRODUCT}} ({{BRAND}}), launch date {{LAUNCH_DATE}}: 4 shots posted in order that build tension. First lay out the sequence in prompts.md: what stops the scroll, what carries the middle, what stays last.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `product/` the real product: front, three-quarter, detail; side profile (for the silhouette)
- `brand/` logo, brand.json, fonts

What is new (for real): {{WHATS_NEW}}. Launch price: {{PRICE}}. Where to buy: {{URL}}.

=== SEQUENCE ===

D-7 SILHOUETTE — the product only as a dark shape with a thin bright edge (back light), recognisable by its shape, no detail. The silhouette must be REAL: the agent builds it from my cut-out (filled dark) with an edge of light, not from a generated shape. Text: "{{LAUNCH_DATE}}".
D-3 DETAIL — one close-up detail that reveals what is new, the rest in darkness. Text: one sentence about what's new.
D-0 HERO — the whole product, full light, headline zone. Text: name, {{PRICE}}, {{CTA}}.
D+3 IN LIFE — lifestyle with a hand, "already with the first customers" ONLY if that is true; otherwise "available at {{URL}}".

=== LOOK ===

The same set for all 4: dark background {{DARK_TONE}}, the same surface, the key light from the same direction; the light grows from shot to shot (from an edge to full light). The camera at the same height and focal length in D-7 and D-0.

=== FORMAT AND TEXT ===

Every shot in 1080×1350 and 1080×1920. Text in FigCraft, {{FONT}}: the date at 220–300 px on D-7 (a big number), headline 110–140 px on D-0. Invent nothing (no "revolutionary", no "world first" without proof).

=== DELIVERY ===

1. prompts.md (sequence + 4 prompts) — stop.
2. 4 .psd masters. 3. {{PRODUCT}}_launch_<D-7|D-3|D-0|D+3>_<channel>_<w>x<h>.png
4. A suggested post caption for each day (the first line is the hook, up to 125 characters).

=== CHECK ===

Line all 4 shots up in a row — the light grows, the set stays the same. The D-7 silhouette next to the cut-out: an identical outline. D-0 next to the original photo: the same color and label.

### AI generator prompt

Run these in your image tool with the real product photo attached as Image 1, 2–4 takes per shot, saved to `{{MATERIAL_FOLDER}}/takes/` under the shot name (`F1_a.png`, `F1_b.png`…). The agent adapts them to your product in prompts.md; the first paragraph and the last two (fidelity, quality, avoid) are fixed: do not change them.

*D-7, silhouette:*

```text
Image 1 is a photo of the real product. Put this exact object into the scene unchanged: the same silhouette and proportions, the same colors and finish, the same label and printing, and the same state (what is closed stays closed). Create only the surroundings, the light and the shadows around it.

Composition: 4:5 vertical, side profile at the product's height; the product stands in the center on a dark slate surface, filling about 55% of the frame height. The scene is almost black.
Background: a deep charcoal-blue void, a faint soft glow on the wall directly behind the product, so the product reads as a dark shape against it.
Light: no front light. A narrow strip light directly behind the product, slightly to the left, 6000 K, draws a thin bright rim along the product's left edge and top; a second, dimmer rim from behind right on the right edge. The face of the product stays in deep shadow.
Shadow: a faint reflection of the rim on the slate in front of the base.
Camera: 100 mm lens look, f/8, the edge sharp.
Mood: secret, tense, about to be revealed. Palette: near-black charcoal blue, one cold white edge light.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one; smoke, haze or lens flares.
```

*D-0, hero (same set, full light):*

```text
Image 1 is a photo of the real product. Put this exact object into the scene unchanged: the same silhouette and proportions, the same colors and finish, the same label and printing, and the same state (what is closed stays closed). Create only the surroundings, the light and the shadows around it.

Composition: 4:5 vertical, three-quarter view at the product's height; the product on the right third on the same dark slate surface, filling about 60% of the frame height; the upper-left area is the same deep charcoal-blue wall, softly lit and calm, carrying a headline later.
Light: the same strip light behind left, 6000 K, now joined by a large soft key from the front right, 5500 K, revealing the whole product with the brightest values on its front; the rim still separates its left edge.
Shadow: a crisp contact shadow, a soft reflection on the slate.
Camera: 100 mm lens look, f/8, the whole product sharp.
Mood: arrival, confidence. Palette: charcoal blue, slate grey, the product's colors fully saturated.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one.
```

## Going further

- Send a side profile of the product: the silhouette is strongest when the shape is unique.
- Use the D-0 shot as the launch poster too (Posters & print template `print-product-launch-poster`).
- If you have a waitlist, give D-3 the CTA "Sign up" with {{URL}}.
