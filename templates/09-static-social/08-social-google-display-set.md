---
name: Google display set from one master
category: Static social ads
description: Display and remarketing campaigns that need both responsive assets and static banners in every standard size (300×250 to 970×250), each file under 150 KB, built from one approved master.
skills: ad-creative, graphic-design, social-formats, typography
plan_first: false
---
Make a Google display set for {{BRAND}} ({{PRODUCT_OR_OFFER}}): static banners in every standard size + the assets for a responsive display ad. First make the 300×250 master (the most common size), stop so I can approve it, then the rest.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `product/` the real product (cut-out) or `screenshots/`
- `brand/` logo (square and wide), brand.json, fonts/
- `offer.txt` message/offer {{OFFER}} (real), CTA {{CTA}}, landing page {{URL}}

=== STATIC BANNERS (FigCraft, one frame per size, each recomposed) ===

Each one has: logo, headline (max 5–6 words), product or image, CTA button. A 1 px grey border if the background is white (so the banner separates from the page).

- 300×250 and 336×280: product left/top, headline 24–28 px, CTA button 16–18 px.
- 728×90 and 970×250: horizontal: logo | headline | product | CTA; on 728×90 the headline 22–26 px, max 4 words.
- 300×600 and 160×600: vertical: logo at the top, headline, product large, CTA at the bottom.
- 320×50 and 320×100 (mobile): only logo + 3–4 words + CTA; no product on 320×50 if it does not fit legibly.
- Smallest text 11 px (nothing smaller).
- Every file ≤ 150 KB (PNG/JPG; JPG at ~80 quality for photos).

=== RESPONSIVE ASSETS ===

- Images 1200×628 and 1200×1200 (and 960×1200 if you want): a product/scene photo WITHOUT text and without a logo in the image (Google adds the text); the product in the center with space around it (Google crops).
- Logo 1200×1200 (square) and 1200×300 (wide), transparent or white background.
- Copy in ad-copy.md: 5 short headlines (max 30 characters, each works on its own), 1 long headline (max 90), 5 descriptions (max 90), business name (max 25).

=== DELIVERY ===

{{CAMPAIGN}}_display_<w>x<h>.png for all 8 sizes, _responsive_1200x628.jpg, _1200x1200.jpg, _logo_1200x1200.png, _logo_1200x300.png, ad-copy.md (characters counted), a contact sheet of all sizes.

=== CHECK ===

Every file is the exact size in px and under 150 KB (write the size in KB). Look at 320×50 and 728×90 at actual size on screen: the CTA and the headline read. The short headlines work in any order.

### AI generator prompt

Responsive image (no text, with room for cropping). Run it in your image tool (e.g. ArtCraft) with the real product photo as Image 1 and return the takes to `{{MATERIAL_FOLDER}}/takes/`. The generator never draws text, a logo or a label.

*Responsive image:*

```text
Image 1 is a photo of the real product. Put this exact object into the scene unchanged: the same silhouette and proportions, the same colors and finish, the same label and printing, and the same state (what is closed stays closed). Create only the surroundings, the light and the shadows around it.

Composition: wide 1.91:1 horizontal frame; the product stands exactly in the center, three-quarter view at its own height, filling about 50% of the frame height, with generous, even space on all sides so it survives a square or wide crop; it sits on a pale oak surface that runs across the whole frame.
Background: a seamless soft sage-green wall, evenly lit, a gentle lighter glow behind the product.
Light: a large soft key from the upper left, 5500 K; a white fill from the right; a subtle rim from behind.
Shadow: a crisp contact shadow and a short soft shadow to the right.
Camera: 85 mm lens look, f/8, everything sharp.
Mood: clean, friendly, trustworthy. Palette: sage green, pale oak, the product's colors.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one; props near the frame edges.
```

## Going further

- For remarketing, show exactly the product the person viewed (dynamic catalog) and the real price.
- Small banners (320×50) sell only the logo and one word of the offer: do not force an image where it does not fit.
- Check Google Ads' current rules for sizes and file weight before uploading.
