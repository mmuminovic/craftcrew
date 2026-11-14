---
name: Marketplace listing set (7 images)
category: Product scenes
description: Selling on an online marketplace with strict image rules (white main image, zoom size, extra images with callouts) and need all 7 listing images built to those rules.
skills: product-photo, product-scenes, typography
plan_first: false
---
Create a set of 7 images for the marketplace listing of {{PRODUCT}} ({{BRAND}}) on {{PLATFORM}}. Before you start, check that platform's image rules with me (main image, text on images, minimum size) — if I don't know them, follow the stricter rules below.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `photos/` real photos: front, three-quarter, back, package contents spread out
- `info.txt` dimensions {{DIMENSIONS}}, weight, material, package contents, 4 real benefits, who it is for
- `brand/` fonts, colors {{COLORS}}

=== 7 IMAGES ===

1. MAIN — a real photo, pure white background (255,255,255), the product at 85% of the frame, no text, no props, no logo over the image, no generated elements. (product-photo)
2. BENEFITS — photo + 4 short callouts (max 6 words), large enough to read on a phone. (product-scenes, infographic)
3. IN USE — lifestyle with a hand in action, customer {{CUSTOMER}}. (product-scenes, lifestyle)
4. DIMENSIONS — a real photo + dimension lines with the measurements from info.txt; next to it a familiar object for scale only if the scale is calculated exactly (see `scene-size-comparison`).
5. WHAT'S IN THE BOX — a real photo of the contents (flat lay from above), every part labelled; only the real contents.
6. DETAIL — a close-up of one quality property. (product-scenes, close-up)
7. WHO IT'S FOR / HOW — 3 steps of use as three panels, or a lifestyle shot with a short text.

=== FORMAT AND TYPOGRAPHY ===

- 2000×2000, sRGB, JPEG quality ~85 through LightCraft, under 10 MB.
- Text only on images 2, 4, 5, 7: {{FONT}}, headline 110 px, callouts 56–64 px, min 44 px (the images are viewed as thumbnails on a phone).
- The same margin (120 px) and the same line style on every image with callouts.
- No "best seller", "#1", stars, ratings or seals that the platform or I have not actually awarded.

=== DELIVERY ===

1. prompts.md for images 3 and 6 (and 2/7 if they need a generated background) — stop.
2. {{PRODUCT}}_listing_01_main_2000x2000.jpg … _07_how_2000x2000.jpg
3. listing-notes.md: what is on each image, which claims, and where they come from (the line in info.txt).

=== CHECK ===

Shrink all 7 to 160 px (the thumbnail size in search results): does the main image read clearly, and do the callouts on 2 and 4 still read at 500 px? The product's color identical on all 7.

### AI generator prompt

Run these in your image tool with the real product photo attached as Image 1, 2–4 takes per shot, saved to `{{MATERIAL_FOLDER}}/takes/` under the shot name (`F1_a.png`, `F1_b.png`…). The agent adapts them to your product in prompts.md; the first paragraph and the last two (fidelity, quality, avoid) are fixed: do not change them.

*Image 3, in use:*

```text
Image 1 is a photo of the real product. Put this exact object into the scene unchanged: the same silhouette and proportions, the same colors and finish, the same label and printing, and the same state (what is closed stays closed). Create only the surroundings, the light and the shadows around it.

Composition: square frame, three-quarter view at chest height of a standing person; the product is on the center-left of a bright, uncluttered work surface, and one adult hand enters from the right, using the product in its ordinary way while it stays in the state shown in Image 1. The product fills about 40% of the frame height and is the sharpest thing in it.
Setting: a bright, real home workspace: a white laminate surface with a faint wood edge, a soft grey wall behind, a plain notebook without writing and a pen softly out of focus on the right.
Light: large soft daylight from a window on the left, 5500 K, bright and even enough to look clean at thumbnail size; a white bounce from the right.
Shadow: a crisp contact shadow under the product, a soft shadow to the right; the hand's shadow in the same direction.
Camera: 40 mm lens look, f/5.6, product and fingertips sharp, background lightly soft.
Mood: practical, clear, reassuring. Palette: white, soft grey, a touch of pale wood, the product's colors as the strongest color.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid warped faces or hands, wrong numbers of fingers, skin without pores, lifeless eyes, impossible poses. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one.
```

## Going further

- The main image decides the click: invest in a good real photo (two light sources, a white card), not in a generated one.
- The callouts on image 2 should answer the most common questions from customer messages, in the same words.
- Make an Instagram version of image 3 at 1080×1350 as well: the same scene, recomposed.
