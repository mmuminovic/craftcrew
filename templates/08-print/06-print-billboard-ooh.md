---
name: Billboard (OOH) — a 3-second read
category: Posters & print
description: Roadside billboard a driver sees for 2–3 seconds from a distance — one message, at most 7 words, built at 1:10 scale in VectorCraft for a 504×238 cm board.
skills: ad-creative, graphic-design, typography, product-scenes
plan_first: false
---
Make a billboard for {{BRAND}} with ONE message a driver reads in 3 seconds. At most 7 words in total (headline + brand), no address, no sentences, no small print.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `brand/` logo.svg (vector required), brand.json, fonts/ (the font must be legible from a distance: open letterforms, strong weight)
- `product/` a real photo of the product if it is on the billboard

Message (just one): {{MESSAGE}}. What people should remember: {{WHAT_TO_REMEMBER}} (the brand name, or one short URL/search name — not both).
Billboard location: {{LOCATION}} (direction of travel, speed, whether it is on a bend — this affects the layout).

=== FORMAT ===

- 504×238 cm. Work in VectorCraft at 1:10 scale: artboard 504×238 mm; images at 300 ppi at that size (= 30 ppi at full size, enough for a billboard). If the printer asks for another scale or full size, their spec wins: {{PRINTER_SPEC}}.
- Bleed and panel assembly (a billboard is pasted up from several sheets) per the printer; no text across a panel seam if you know where the seams are.
- Safe zone: 10% on every side (the frame and the lighting cover the edges).

=== LAYOUT ===

- One element dominates: the image OR the headline.
- Headline: cap height at least 40 cm at full size (40 mm at 1:10), max 2 lines, left or right, never over the product.
- Product/image: at least 1/3 of the area, a clear silhouette on a contrasting background (it has to read at dusk too).
- Logo: at least 15% of the billboard height, bottom right (the last point the eye lands on).
- Max 3 elements in total. Strong contrast, no thin fonts, no gradient behind text.

=== DELIVERY ===

1. Three sketches (different layouts) as small PNGs, 1000 px wide — stop so I can choose.
2. prompts.md for the image (if it is generated) — stop.
3. {{BRAND}}_billboard_504x238_1-10.vcraft, _print.pdf (1:10 scale, bleed per spec), preview PNG 2520×1190 px.
4. A small version at 504×238 px (simulates viewing from 100 m).

=== CHECK ===

The 3-second test — open the small preview (504 px wide), look for 3 seconds, close it and write down what you remember. If that is not the message + the brand, remove an element. Word count ≤ 7. Grayscale: the message pops even without color.

### AI generator prompt

*Key art with the real product, wide format:*

```text
Image 1 is a photo of the real product. Put this exact object into the scene unchanged: the same silhouette and proportions, the same colors and finish, the same label and printing, and the same state (what is closed stays closed). Create only the surroundings, the light and the shadows around it.

Composition: a very wide 2.1:1 horizontal frame for a roadside billboard; the product stands on the right third, large, filling about 75% of the frame height, three-quarter view at the product's height. The left 55% of the frame is a single, flat-feeling field of saturated cobalt blue backdrop with a barely visible soft gradient, calm and uniform, where a two-line headline will be placed.
Background: a seamless cobalt blue sweep, no texture, no props.
Light: a large soft key from the front left, 5500 K, strong and bright so the product's silhouette reads instantly against the blue; a crisp white rim from behind right outlining the whole shape.
Shadow: a short, dark contact shadow only.
Camera: 100 mm lens look, f/11, everything sharp.
Mood: bold, simple, instantly readable from far away. Palette: cobalt blue and the product's colors, nothing else.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one; props, patterns or busy details.
```

## Going further

- One thought. If it needs explaining, it is not a billboard, it is a flyer.
- Send a photo of the location: a dark street, the wall behind it or trees change the choice of background color.
- A brand name people can search for works better than a URL with slashes.
