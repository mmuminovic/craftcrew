---
name: Seasonal campaign, 4 shots, one look, every channel
category: Product scenes
description: A whole campaign for one occasion (Eid, New Year, Black Friday, summer) that must look like one shoot across feed, story, banner and newsletter; 4 shots, 16 finals, a posting plan.
skills: product-scenes, ad-creative, social-formats, graphic-design
plan_first: false
---
Create a seasonal campaign for {{OCCASION}} for {{BRAND}} with the products {{PRODUCTS}}: 4 shots with one look, each with a different argument, exported to every channel. First propose 3 concepts with the ad-creative skill and stop; then product-scenes for the shots.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `products/` real photos of every product (front, three-quarter, top-down for the flat lay)
- `brand/` logo, brand.json, fonts
- `offer.txt` the real offer: {{DISCOUNT}} on {{OFFER_ITEMS}} from {{START_DATE}} to {{DEADLINE}}; terms

Brand colors: {{COLORS}}, shifted toward the season.

=== SHOTS (posting order) ===

K1 HERO (announcement) — the main product, the seasonal element behind it, headline zone on the left. Argument: "{{OCCASION}} is coming".
K2 FLAT LAY (gift picks) — 3–5 products from the offer from above, on a seasonal surface. Argument: "find a gift for everyone".
K3 CLOSE-UP (quality) — one product detail in the seasonal light. Argument: "why this one".
K4 SEASONAL (last day) — the product in a gift moment, warmer and closer. Argument: "there's still time until {{DEADLINE}}".

=== ONE LOOK (write it once, copy it into all 4 prompts unchanged) ===

surface: {{SURFACE}} · 3 palette tones in words: {{TONES}} · key light: position, size, {{KELVIN}} · camera height and focal length · grade: contrast and saturation.

=== FORMATS AND TEXT ===

Every shot in 1080×1350, 1080×1920 (zone x 180–900, y 250–1420), 1200×628 and 600×300 for the newsletter header. Recomposed, not stretched.
Text (FigCraft, {{FONT}}): K1 headline + date; K2 headline + "{{DISCOUNT}} until {{DEADLINE}}"; K3 one sentence about quality; K4 "X days left" only if that really is the number of days until the offer ends. CTA {{CTA}}.

=== DELIVERY ===

1. concepts.md (3 concepts) — stop. 2. prompts.md (4 shots) — stop.
3. 4 .psd masters. 4. 16 finals: {{BRAND}}-{{OCCASION}}_<channel>_<shot>_<w>x<h>.png
5. A contact sheet of all 16 and a posting plan (which shot when, on which channel).

=== CHECK ===

Contact sheet of all 4 shots — the same light direction, the same temperature, the same grade, the same camera height. Every date and percentage exactly from offer.txt. Every format viewed at phone size.

### AI generator prompt

Run these in your image tool with the real product photo attached as Image 1, 2–4 takes per shot, saved to `{{MATERIAL_FOLDER}}/takes/` under the shot name (`F1_a.png`, `F1_b.png`…). The agent adapts them to your product in prompts.md; the first paragraph and the last two (fidelity, quality, avoid) are fixed: do not change them.

*K1, New Year hero:*

```text
Image 1 is a photo of the real product. Put this exact object into the scene unchanged: the same silhouette and proportions, the same colors and finish, the same label and printing, and the same state (what is closed stays closed). Create only the surroundings, the light and the shadows around it.

Theme: a winter evening before New Year, carried by one element: a few small warm points of light far behind the product.
Composition: 4:5 vertical, camera at the product's height, three-quarter view; the product on the right third on a dark walnut surface dusted with a faint layer of fine frost-white felt; the left 40% of the frame is a deep, softly defocused midnight-green wall with a few distant warm out-of-focus points of light low on the left.
Look (identical in every frame of this campaign): dark walnut and frost-white felt; palette of midnight green, warm brass and frost white; key light a medium soft source from the upper right, slightly behind, 3200 K; camera at product height with a 85 mm lens look; rich contrast, slightly lowered saturation except on the product.
Shadow: a dark contact shadow at the base, soft forward shadow.
Camera: 85 mm, f/2.8, product sharp, background points rendered as soft round glows.
Mood: anticipation, warmth against cold.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one. Also avoid rooms tidier than anyone lives in, staging that looks arranged, a background that looks pasted behind the subject.
```

*K2, gift flat lay (same look):*

```text
Image 1, Image 2 and Image 3 are top-down photos of three real products. Put these exact objects into the scene unchanged: the same silhouettes and proportions, the same colors and finish, the same labels and printing, and the same state (what is closed stays closed). Create only the surroundings, the light and the shadows around them.

Camera: directly overhead, lens parallel to the surface, 4:5 vertical.
Composition: the three products arranged along a diagonal from lower left to upper right, Image 1 the largest and on the lower-left third; between them a few sprigs of fir, two plain brass bells and a length of undyed cotton ribbon, never covering a product; the upper third is calm frost-white felt.
Look (identical in every frame of this campaign): dark walnut and frost-white felt; palette of midnight green, warm brass and frost white; key light a medium soft source from the upper right, 3200 K; rich contrast, slightly lowered saturation except on the products.
Light: the key rakes from the upper right so every object casts a medium-soft shadow toward the lower left, all the same length.
Camera settings: 35 mm lens look, f/8, everything sharp.
Mood: generous, orderly, festive.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one; double shadows; tags or cards with writing.
```

## Going further

- Write the offer and the deadlines before anything else: "2 days left" is only allowed if it is true.
- The same look works for video campaigns too: give it to the short promo prompt as well.
- The campaign works best when K1 goes out 10–14 days before, and K4 on the last day.
