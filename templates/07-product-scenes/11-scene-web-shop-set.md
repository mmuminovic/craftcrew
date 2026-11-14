---
name: Web-shop image set around the real packshot
category: Product scenes
description: Building a product page and need 5–6 images that sell together, the real white packshot plus scenes that show use, details, callouts and dimensions, all one look.
skills: product-photo, product-scenes, typography
plan_first: false
---
Create a complete image set for the product page of {{PRODUCT}} ({{BRAND}}) in the web shop {{URL}}. The main image is a REAL photo on white (product-photo skill); the other images are scenes made with the product-scenes skill with the real product composited in. The customer must get exactly what they see.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `photos/` all product photos (RAW or JPG): front, three-quarter, back, top-down, detail
- `brand/` brand.json, fonts
- `info.txt` dimensions {{DIMENSIONS}}, material, package contents, 3 real benefits

Image size in the shop: {{SHOP_IMAGE_SIZE}} (e.g. 2000×2000 or 1600×2000). If I don't know, use 2000×2000.

=== SET (order on the page) ===

1. Main: a real photo, white background (RGB 255,255,255), the product at 80–85% of the frame, no text (product-photo).
2. Three-quarter: a real photo, the same background and light as 1 (product-photo).
3. Lifestyle: the product where it is used (product-scenes, lifestyle), argument "this is how it lives at your place".
4. Infographic: 3–4 real benefits as callouts (product-scenes, infographic).
5. Detail: one property up close (product-scenes, close-up).
6. Dimensions: measurements as lines with the numbers from info.txt, on a clean background (real photo + lines in FigCraft).

Images 3–5 are generated scenes with the real product; they must not show anything the product doesn't have.

=== LOOK ===

Images 1, 2, 6: the same studio light, white background. Images 3–5: one shared look ({{SCENE_LOOK}}, e.g. "warm morning light, oak and linen, 5200 K") written once and copied into every prompt.
Text on 4 and 6: {{FONT}}, min 44 px on 2000×2000, colors {{COLORS}}.

=== DELIVERY ===

1. The processed real photos (LightCraft/PhotoCraft) and prompts.md for images 3–5 — stop so I can run them.
2. All images: {{PRODUCT}}_shop_<nn>_<what>_2000x2000.jpg (01_main, 02_three-quarter, 03_lifestyle, 04_infographic, 05_detail, 06_dimensions), JPEG through LightCraft, sRGB.
3. Bonus: 03 and 05 as 1080×1350 for Instagram.
4. A contact sheet of all 6 side by side.

=== CHECK ===

On the contact sheet the product must be the same color in all 6 images (compare with image 1). The numbers on image 6 exactly from info.txt. No generated scene changes the shape, color or label.

### AI generator prompt

Run these in your image tool with the real product photo attached as Image 1, 2–4 takes per shot, saved to `{{MATERIAL_FOLDER}}/takes/` under the shot name (`F1_a.png`, `F1_b.png`…). The agent adapts them to your product in prompts.md; the first paragraph and the last two (fidelity, quality, avoid) are fixed: do not change them.

*Image 3, lifestyle for the shop:*

```text
Image 1 is a photo of the real product. Put this exact object into the scene unchanged: the same silhouette and proportions, the same colors and finish, the same label and printing, and the same state (what is closed stays closed). Create only the surroundings, the light and the shadows around it.

Composition: square frame, three-quarter view, camera slightly above the product; the product sits in the center-right on a light oak sideboard, filling about 45% of the frame height so its size reads clearly against everyday objects nearby.
Setting: a calm, real living room corner: a pale linen-colored wall, a small stack of two plain cloth-bound books without titles, a ceramic bowl with keys, a trailing green plant soft in the background left. Signs of daily life: a folded reading glasses case, a slightly crumpled linen runner.
Light: soft morning window light from the left, 5200 K; the product in the clearest pool of light; gentle shade on the right side of the frame.
Shadow: a dark contact shadow under the product, a soft shadow to the right in the same direction as the books' shadows.
Camera: 50 mm lens look, f/4, the product sharp front to back, the background softly blurred but recognizable.
Mood: lived-in, calm, believable. Palette: oak, linen, soft green, the product's colors.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one. Also avoid rooms tidier than anyone lives in, staging that looks arranged, a background that looks pasted behind the subject; titles or text on book spines.
```

*Image 5, detail:*

```text
Image 1 is a close-up photo of a detail of the real product; Image 2 is the whole product. Put this exact object and this exact detail into the scene unchanged: the same silhouette and proportions, the same colors and finish, the same label and printing, and the same state (what is closed stays closed). Create only the surroundings, the light and the shadows around it.

Framing: square frame, a close crop of the detail shown in Image 1 filling about 65% of the frame, positioned on the left half; on the right, a soft defocused continuation of the product's own surface in the same tone.
Background: warm light oak, completely out of focus.
Light: soft morning light from the left raking at a low angle, 5200 K, matching the lifestyle image; gentle bounce from the right.
Camera: macro lens look, f/5.6, the sharpest point at the center of the detail, rapid falloff behind.
Mood: careful, tactile. Palette: oak, linen, the product's colors.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one; parts or stitching not visible in Image 1.
```

## Going further

- Shoot the white packshots at home by a window with a white card: the agent evens them out; a generated white shot must never replace the real image.
- If you have several colors of the same product, look at the color variants template (`scene-color-variants`) first.
- Ask the agent to lay out the same set as an Instagram carousel too (`carousel`, Walkthrough structure).
