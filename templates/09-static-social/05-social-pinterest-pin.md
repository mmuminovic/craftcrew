---
name: Pinterest pin (keyword-led, 2:3)
category: Static social ads
description: For products or content people plan around (home, food, weddings, fashion, DIY) — a 1000×1500 inspiration pin with search keywords in the title, built to live in search for months.
skills: product-scenes, graphic-design, ad-creative
plan_first: false
---
Make a 1000×1500 Pinterest pin for {{PRODUCT}} ({{BRAND}}). Pinterest is a search engine: the title on the image and the description contain what people actually type ({{KEYWORDS}}, e.g. "small balcony ideas", "gift for mom"). The image is inspiration, not an ad.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `product/` real photos of the product (front, three-quarter, top-down)
- `brand/` logo, brand.json, fonts/

For which idea/search: {{IDEA}}. Destination: {{URL}} (product page or article).

=== IMAGE ===

A lifestyle or flat lay shot (product-scenes skill) that shows the idea in a real space; the product is the real cut-out; vertical 2:3, rich but tidy; the top quarter calm (wall, sky, surface) for the title.

=== TEXT ON THE IMAGE (FigCraft) ===

- Title with the keyword, 4–8 words, 90–130 px, {{FONT}}, on the calm part of the image or on a solid-color band across the top quarter.
- Optional subtitle at 40–52 px ("5 combinations", "with {{PRODUCT}}"), only if it is exactly what the page offers.
- Logo or {{URL}} small, bottom center, 26–30 px.

=== PIN COPY ===

- Pin title: max 100 characters, keyword at the start.
- Description: up to 500 characters, natural sentences with 2–3 keywords, no hashtag lists.

=== DELIVERY ===

prompts.md, stop; {{CAMPAIGN}}_pinterest_1000x1500_01.png (and _02 with a different title); pin-copy.md.

=== CHECK ===

At 236 px width (the thumbnail in the Pinterest grid) the title reads and the product is recognizable. The title promises exactly what is on the destination page.

### AI generator prompt

Run it in your image tool (e.g. ArtCraft) with the real product photo as Image 1 and return the takes to `{{MATERIAL_FOLDER}}/takes/`. The generator never draws text, a logo or a label.

*"Small balcony ideas":*

```text
Image 1 is a photo of the real product. Put this exact object into the scene unchanged: the same silhouette and proportions, the same colors and finish, the same label and printing, and the same state (what is closed stays closed). Create only the surroundings, the light and the shadows around it.

Composition: tall 2:3 vertical frame, camera at standing eye height looking slightly down into a small city apartment balcony; the product sits on a small folding wooden table in the lower middle of the frame, filling about 20% of the frame height, the sharpest and brightest object; around it, potted herbs, a striped cotton cushion on a folding chair, a string of unlit bulbs along the railing. The upper quarter of the frame is a soft, out-of-focus pale evening sky over rooftops, calm and even.
Light: golden hour sun from the left, 3800 K, warm and low, long soft shadows to the right; the product catches a clear warm highlight.
Shadow: contact shadow on the table, soft shadows from the plants.
Camera: 35 mm lens look, f/4, the table and product sharp, the rooftops soft.
Mood: a small space made lovely. Palette: warm terracotta pots, herb green, cream and soft blue stripes, the product's colors.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one. Also avoid rooms tidier than anyone lives in, staging that looks arranged, a background that looks pasted behind the subject.
```

## Going further

- Make 3–5 pins for the same page with different images and titles: Pinterest favors fresh pins.
- Take keywords from Pinterest search (the suggestions as you type), not from your head.
- A lifestyle pin leads to an article or a collection; a clean product pin leads to the product page.
