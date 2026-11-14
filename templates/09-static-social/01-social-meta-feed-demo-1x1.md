---
name: Meta / Instagram feed 1:1, product demo in action
category: Static social ads
description: Cold-audience feed ad that shows the product doing exactly what it promises, at the moment of the result; square master plus a recomposed 4:5.
skills: ad-creative, product-scenes, graphic-design, social-formats
plan_first: false
---
Make a 1:1 Meta/Instagram feed ad for {{PRODUCT}} ({{BRAND}}) using the Demo template: the image shows the product at the moment it does what people buy it for. Cold audience, problem-aware.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `product/` real photos of the product (or `screenshots/` if it is an app: the real screen, cropped to the action)
- `proof/` reviews, customer messages, comments (for language and pain points); invent nothing
- `brand/` logo, brand.json, fonts/

Customer: {{CUSTOMER}}. What the product does, in one sentence: {{WHAT_IT_DOES}}.

=== CONCEPT (ad-creative, short mode) ===

Strategy in one sentence, 5 headlines from 3 different angles (pain, outcome, demonstration), and a recommendation of one. Stop so I can choose.

=== LAYOUT 1080×1080 ===

- Action image 60–70% of the frame (the product in use; for an app, the screenshot zoomed in so the UI text reads on a phone).
- Headline of 3–6 words at the top, 96–120 px, {{FONT}} Bold, left-aligned, 80 px margin.
- One arrow or marker on the moment that matters (thin, in the accent color).
- Logo bottom left, ~10% of the width. No CTA button in the image (Meta adds it).
- 4:5 version recomposed: the image larger, the headline stays at the top.

=== AD COPY ===

- Primary text: the first 125 characters are a hook that works on its own; up to 300 characters in total.
- Headline under the image: max 40 characters. Description: max 30. CTA button: {{META_CTA}} (e.g. "Shop now", "Download").

=== DELIVERY ===

concepts.md, proof.md, prompts.md (if the scene is generated, stop), {{CAMPAIGN}}_instagram-feed_1080x1080.png, …_1080x1350.png, ad-copy.md (primary text, headline, description, characters counted).

=== CHECK ===

One-second test at 375 px: what do you see first, second, third (it must be: action, headline, logo). The headline does not describe the image, it adds meaning. Every character counted. The missing-fonts check is empty.

### AI generator prompt

Run it in your image tool (e.g. ArtCraft) with the real product photo as Image 1 and return the takes to `{{MATERIAL_FOLDER}}/takes/`. The generator never draws text, a logo or a label.

*Product in use, square:*

```text
Image 1 is a photo of the real product. Put this exact object into the scene unchanged: the same silhouette and proportions, the same colors and finish, the same label and printing, and the same state (what is closed stays closed). Create only the surroundings, the light and the shadows around it.

Composition: square frame, three-quarter view from slightly above at arm's length; an adult hand enters from the lower right and is using the product in its ordinary way at the exact moment of the result; the product sits on the center-right, filling about 45% of the frame; the upper 30% of the frame is a softly blurred, evenly toned pale wall, calm, for a headline later.
Setting: a real, slightly busy kitchen counter in daylight: a chopping board, a dish towel, a glass, all plain without labels.
Light: bright daylight from a window on the left, 5500 K, soft and directional; the product and the hand in the brightest area; a white bounce from the counter fills shadows.
Shadow: a crisp contact shadow under the product, soft shadows falling right.
Camera: 35 mm lens look, f/4, the product and fingertips sharp, background soft.
Mood: practical, satisfying, believable. Palette: pale wall, light wood, the product's colors as the strongest accent; slightly higher contrast for a paid feed.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid warped faces or hands, wrong numbers of fingers, skin without pores, lifeless eyes, impossible poses. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one.
```

## Going further

- Language from real customer messages makes the strongest headline: send 10–20 screenshots of messages.
- For an app, use the real screen at the moment of the result, not the start screen.
- Test it against the bold-headline template (typographic) in `ad-variants`, with the visual as the variable.
