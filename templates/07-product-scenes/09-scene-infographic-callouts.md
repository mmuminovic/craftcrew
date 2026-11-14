---
name: Infographic — callouts, specs, contents
category: Product scenes
description: The buyer asks "what exactly do I get and what does it do" (extra shop image, carousel, Callout ad); a clean product photo with 3–5 real callouts and leader lines set in FigCraft.
skills: product-scenes, graphic-design, typography
plan_first: false
---
Using the product-scenes skill (mode: infographic), create an infographic for {{PRODUCT}} ({{BRAND}}): a photo of the product + 3–5 callouts with thin lines to the part they describe. Only the photo is generated; every word, line and number is set in the app.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `product/` the real product from an angle where ALL the labelled parts are visible at once
- `brand/` brand.json, fonts

Callouts (real ones only, from me, max 8 words per callout):
  1. {{CALLOUT_1}} → part: {{PART_1}}
  2. {{CALLOUT_2}} → part: {{PART_2}}
  3. {{CALLOUT_3}} → part: {{PART_3}}
  (4 and 5 optional)
If you're not sure which part a callout points to, ask me before placing it.

=== PHOTO ===

- A flat, calm background in {{BACKGROUND_COLOR}}, broad soft light, everything sharp.
- The product in the center, 50–60% of the frame; to its left and right, zones in the background tone for the callouts (described as part of the scene, not as "empty space").

=== LAYOUT (FigCraft) ===

- Headline at the top: 4–6 words, {{FONT}} Bold, 120 px on 2000×2000 (96 px on 1080×1350).
- Callouts alternating left and right, equally spaced, in the same style: 44–52 px on 2000, 36–40 px on 1080.
- Lines: 3 px, the same weight and the same end (a small dot on the part), short, angled toward the product's edges, crossing nothing.
- Logo at the bottom, small. No invented seals, "certificates" or badges.

=== DELIVERY ===

1. prompts.md — stop.
2. A .psd master (the photo with the real product), a .figcraft with the callout layer.
3. {{PRODUCT}}_infographic_shop_2000x2000_01.png, …_instagram-feed_1080x1350_01.png

=== CHECK ===

Every callout points exactly at the part it names; no line crosses the label or another line; the text reads at 375 px wide; no callout repeats what is already printed on the product. The missing-fonts check must come back empty.

### AI generator prompt

Run these in your image tool with the real product photo attached as Image 1, 2–4 takes per shot, saved to `{{MATERIAL_FOLDER}}/takes/` under the shot name (`F1_a.png`, `F1_b.png`…). The agent adapts them to your product in prompts.md; the first paragraph and the last two (fidelity, quality, avoid) are fixed: do not change them.

```text
Image 1 is a photo of the real product. Put this exact object into the scene unchanged: the same silhouette and proportions, the same colors and finish, the same label and printing, and the same state (what is closed stays closed). Create only the surroundings, the light and the shadows around it.

Kind of image: a clean product photograph that will later receive callout labels.
Composition: square frame, three-quarter view from about 20 degrees above, chosen so the top, the front and one side of the product are all visible at once; the product centered, filling about 55% of the frame. Left and right of the product, broad calm areas of the same pale cool grey backdrop, evenly lit, and a calm band across the top in the same tone.
Background: a seamless pale cool grey sweep with a very gentle gradient, no texture, no props.
Light: a broad soft key from the front left above, 5500 K; a large soft fill from the right at about 1:2; even light so every part of the product is clearly visible and nothing is lost in shadow.
Shadow: a soft, short contact shadow under the product only.
Camera: 100 mm lens look, f/11, everything sharp front to back, neutral color.
Mood: clear, informative, trustworthy. Palette: pale cool grey and white, the product's own colors.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one; any text, numbers, arrows, icons or lines in the image.
```

## Going further

- Write the callouts the way customers ask in messages and reviews, not from the technical spec sheet.
- If you have a cutaway, a technical drawing or a photo of the inside, attach them: a callout on the real inner part convinces more than five words.
- Health, cosmetic and food claims are regulated: only what you are allowed to print on the packaging.
