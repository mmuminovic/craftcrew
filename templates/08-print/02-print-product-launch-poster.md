---
name: Product launch poster (A2, A3, story)
category: Posters & print
description: Poster for a new product in a shop, at a fair or in a partner's window — hero shot with the real product composited, headline and price set in DesignCraft, A2 and A3 print PDFs plus a 1080×1920 screen version.
skills: product-scenes, ad-creative, graphic-design, typography
plan_first: false
---
Make a launch poster for the product {{PRODUCT}} ({{BRAND}}) in A2 and A3. The key visual is a hero shot (product-scenes skill, hero mode) with the REAL product composited in; the headline and the details are set in DesignCraft.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `product/` real photos of the product (three-quarter, front), high resolution (min 4000 px on the long side — the poster is seen up close)
- `brand/` logo, brand.json, fonts/
- `info.txt` name, what is new ({{WHATS_NEW}}), launch price {{PRICE}}, available from {{DATE}}, where {{LOCATION}} / {{URL}}

Brand colors: {{COLORS}}. Font: {{FONT}}.

=== FORMAT ===

- A2 420×594 mm portrait, 3 mm bleed, 12 mm safe zone. Key visual at 300 ppi at the size it is placed (the product must be sharp up close).
- A3 297×420 mm, recomposed. 1080×1920 px for stories and the in-store digital screen.
- CMYK PDF if possible; otherwise RGB + a note to the printer.

=== LAYOUT ===

- Product in the lower two thirds, on the right third, larger than life if it is small (e.g. 2× for cosmetics).
- Top third: headline of 3–6 words, 140–180 pt (A2), {{FONT}} Bold, left-aligned; below it one sentence at 36–44 pt.
- Bottom: "From {{DATE}}" or "New" (24–30 pt, accent color), {{PRICE}} at 60–80 pt if the price is shown, logo bottom right, {{URL}} at 20–24 pt.
- No invented badges ("#1", "award-winning") unless they are real.

=== DELIVERY ===

1. Hero shot: prompts.md — stop; then the master .psd with the real product.
2. {{PRODUCT}}_launch_A2.dcraft, _A2_print.pdf, _A3_print.pdf, _story_1080x1920.png, preview PNG.
3. preflight.md.

=== CHECK ===

The product on the poster next to the original photo at 100% (label sharp, color identical; the CMYK conversion must not shift the brand color — compare the CMYK preview against the HEX values). Fonts with no fallback. Price and date taken from info.txt.

### AI generator prompt

*Key art, with the real product photo as Image 1:*

```text
Image 1 is a photo of the real product. Put this exact object into the scene unchanged: the same silhouette and proportions, the same colors and finish, the same label and printing, and the same state (what is closed stays closed). Create only the surroundings, the light and the shadows around it.

Composition: vertical 3:4 frame for a poster, camera low at the product's base, three-quarter view; the product stands on the lower right third on a polished dark terrazzo floor, filling about 45% of the frame height; the upper third of the frame is a smooth, softly graded deep burgundy wall, calm and even, carrying a headline later.
Light: a large soft key from the upper left, 5000 K, so the product's front is the brightest value; a crisp rim from behind right; light falls off toward the frame edges.
Shadow: a dark contact shadow and a soft mirror-like reflection of the product in the terrazzo, fading quickly.
Camera: 100 mm lens look, f/8, the whole product sharp front to back.
Mood: a confident new arrival. Palette: deep burgundy, charcoal terrazzo with pale flecks, the product's colors.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one; any added text, numbers or logos.
```

## Going further

- An in-store poster is seen from 1–2 m: the product has to be sharp at 300 ppi, so shoot the real photo at the highest resolution you can.
- Also make the 1080×1920 digital version for the screen at the till: same layout, recomposed.
- Have the agent do an A4 version for the glass door as well (see prompt 11 for window vinyl).
