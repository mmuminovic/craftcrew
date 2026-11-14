---
name: Stories 9:16 static ad
category: Static social ads
description: A static ad for Instagram and Facebook Stories placements — vertical, full screen, seen for 1–2 seconds, with the platform safe zones respected.
skills: ad-creative, graphic-design, social-formats, product-scenes
plan_first: false
---
Make a 1080×1920 static Stories ad for {{PRODUCT}} ({{BRAND}}). It is viewed full screen on a phone: it has to feel like a story, not like a shrunken poster.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `product/` or `screenshots/` the real product or the real app screen
- `brand/` logo, brand.json, fonts/

Offer or benefit: {{BENEFIT_OR_OFFER}} (real). CTA: {{CTA}}.

=== SAFE ZONES ===

- The top 250 px (profile name, progress bar) and the bottom 340 px (reply field, CTA sticker): background only.
- Text, faces, product and CTA inside x 180–900, y 250–1420 (the band that is safe on every platform).

=== LAYOUT ===

- Headline at the top of the band (y 300–700): 3–6 words, 120–150 px, centered or left-aligned (one, not both).
- Product or screen in the middle, large (real cut-out with a shadow; the screen in a generic phone frame, UI legible).
- CTA above y 1350: the text "{{CTA}}" at 48 px + a small arrow pointing up or down (toward the platform's CTA sticker), in the accent color.
- The bottom 500 px: the background continues (color or scene), no content.
- Logo top left inside the band, small.

=== DELIVERY ===

prompts.md (if there is a scene), stop; {{CAMPAIGN}}_instagram-story_1080x1920.png; a copy with the platform zones overlaid (a preview-only layer) _safezone-check.png.

=== CHECK ===

Place a transparent layer with the platform zones over the design: nothing important may sit underneath. Look at it at 375 px width for 1 second: the product and the headline are visible, the CTA reads.

### AI generator prompt

Run it in your image tool (e.g. ArtCraft) with the real product photo as Image 1 and return the takes to `{{MATERIAL_FOLDER}}/takes/`. The generator never draws text, a logo or a label.

*Vertical scene with calm top and bottom:*

```text
Image 1 is a photo of the real product. Put this exact object into the scene unchanged: the same silhouette and proportions, the same colors and finish, the same label and printing, and the same state (what is closed stays closed). Create only the surroundings, the light and the shadows around it.

Composition: tall 9:16 vertical frame; the product stands in the vertical middle of the frame, centered, three-quarter view at its own height, filling about 35% of the frame height, on a smooth pale coral plinth; the upper third is a calm, softly graded coral backdrop; the lower quarter continues the plinth's front face and the floor in the same coral tones, calm and empty.
Light: a large soft key from the upper left, 5500 K; a soft white fill from the right; a gentle rim from behind to separate the edge; the product the brightest value.
Shadow: a crisp contact shadow on the plinth, a soft shadow falling right.
Camera: 85 mm lens look, f/8, everything sharp.
Mood: bright, friendly, direct. Palette: coral, soft peach, white, the product's colors; slightly higher contrast for a paid feed.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one; props.
```

## Going further

- Make 3 cards of a stories sequence (problem, product, offer) in the same system: Meta plays them in order.
- Take a current screenshot of the Stories screen on your own phone: the zones change with app updates.
- A story that looks native (simple background, big text) often works better than a polished poster.
