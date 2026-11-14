---
name: Product + one benefit (always-on ad)
category: Static social ads
description: A steady, simple always-on ad for cold and warm audiences; the real product large, one benefit as the headline, and a scene that proves the benefit without words.
skills: product-scenes, ad-creative, graphic-design
plan_first: false
---
Make a "product + one benefit" ad for {{PRODUCT}} ({{BRAND}}). One benefit, not a list: {{BENEFIT}} (arrived at by asking "so what?" from the feature down to the feeling; e.g. the feature "double wall" → the benefit "coffee stays hot to the last sip").

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `product/` real photos of the product (the angle that best shows the benefit)
- `brand/` logo, brand.json, fonts/

Proof of the benefit (if any): {{PROOF}} (a measurement, a specification).

=== LAYOUT 1080×1350 ===

- The product (a real cut-out in a product-scenes scene) at 50–60% of the frame, lower part, on a third.
- The benefit as a 4–7 word headline, 110–140 px, upper third, in the scene's planned calm zone.
- One small detail that proves the benefit (optional): a thin callout on a part of the product, or a short 32 px proof line.
- The scene's background in the brand palette, one accent color; logo bottom left.

=== AD COPY ===

Primary text: the moment the benefit is felt (concretely), then the proof, then the CTA. Headline under the image: the product name + the price {{PRICE}} if it is a standing price. 40 characters max.

=== DELIVERY ===

prompts.md — stop; {{CAMPAIGN}}_product-benefit_1080x1350.png, _1080x1080.png, _1080x1920.png, ad-copy.md.

=== CHECK ===

The competitor-logo test — does the benefit belong only to us? The product next to the original photo. The headline and the product register within 1 second at 375 px.

### AI generator prompt

*Example "coffee stays hot to the last sip":*

```text
Image 1 is a photo of the real product, a double-walled travel mug, closed. Put this exact object into the scene unchanged: the same silhouette and proportions, the same colors and finish, the same label and printing, and the same state (what is closed stays closed). Create only the surroundings, the light and the shadows around it.

Composition: 4:5 vertical, three-quarter view at the mug's height; the mug stands on the lower right third on the frosty wooden railing of a mountain cabin porch in early winter morning; a soft breath of steam rises from a separate open enamel cup on the left, out of focus, never from the closed mug. The upper third is a soft, out-of-focus pale blue-grey winter valley and sky, calm and even.
Light: low cold morning sun from the left, 6500 K, crisp; a warm 3000 K glow from a cabin window behind right falls on the mug, making it the warmest, brightest object.
Shadow: contact shadow on the frosted wood, a long soft shadow to the right.
Camera: 85 mm lens look, f/2.8, the mug sharp, the valley soft.
Mood: cold outside, warm in hand. Palette: frost white, blue-grey, weathered wood, warm amber, the mug's colors.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one. Also avoid rooms tidier than anyone lives in, staging that looks arranged, a background that looks pasted behind the subject.
```

## Going further

- One benefit per ad; three benefits = three ads to test.
- The scene should prove the benefit without words (cold outside → warm in hand); the headline names it.
- This ad makes a good "always-on": change only the scene with the season (07, prompt 13).
