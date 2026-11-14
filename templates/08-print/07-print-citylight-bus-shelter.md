---
name: Citylight / bus shelter poster
category: Posters & print
description: Backlit case at a bus stop or in a pedestrian zone, seen from 1–5 m by day and night — big headline for passers-by, detail for people waiting, QR at phone height, 1185×1750 mm print.
skills: graphic-design, typography, product-scenes
plan_first: false
---
Make a citylight poster for {{BRAND}} that works at a bus stop: the pedestrian walking past (2–3 s) and the person waiting (20 s or more). Two reading levels: a big headline for passing, detail for waiting.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `brand/` logo, brand.json, fonts/
- `product/` a real photo of the product (if it is on the poster)
- `info.txt` headline {{HEADLINE}} (max 6 words), one sentence for people who are waiting, {{CTA}}, {{URL}} or QR (optional)

Media spec: {{PRINTER_SPEC}} (exact print size, visible area, material: backlit film or blueback paper).

=== FORMAT ===

- Print 1185×1750 mm (unless the media owner says otherwise); visible area ~1160×1710 mm — everything important at least 40 mm inside the visible area.
- Work at full size in DesignCraft or at 1:2 scale at 300 ppi (images at ≥150 ppi effective at full size).
- Backlit: colors look brighter at night; print deep dark areas as rich black per the printer's instructions; avoid large pure-white areas (they glare at night).

=== HIERARCHY ===

1. Image or product: ~55% of the area, upper part.
2. Headline: cap height 70–100 mm, max 2 lines.
3. Sentence for people waiting: 28–36 mm letter height (~110 pt), max 15 words.
4. CTA + {{URL}} or a 70×70 mm QR (at 120–160 cm from the ground, where the phone is), logo bottom right.

=== DELIVERY ===

1. prompts.md (if the image is generated) — stop.
2. {{BRAND}}_citylight_1185x1750.dcraft, _print.pdf (bleed per spec), a night preview (simulation: preview at +15% brightness and saturation) and a day preview.
3. preflight.md.

=== CHECK ===

Preview at 12 cm tall (passing) and at 40 cm (waiting). Scan the QR from the screen at 1 m (if there is one). Nothing important outside the visible area. If the product is in the image: real cut-out, checked against the original.

### AI generator prompt

*Evening lifestyle key art (it is also seen at night):*

```text
Image 1 is a photo of the real product. Put this exact object into the scene unchanged: the same silhouette and proportions, the same colors and finish, the same label and printing, and the same state (what is closed stays closed). Create only the surroundings, the light and the shadows around it.

Composition: vertical 2:3 frame; the product stands on a small round café table on a city sidewalk at blue hour, in the upper-middle part of the frame, filling about 30% of the frame height, three-quarter view at table height; behind it, a softly defocused street with warm shop windows and a passing tram's lights as long soft shapes. The lower 40% of the frame is the dark, smooth stone pavement and table base in deep blue shadow, calm, for text later.
Light: a warm 2800 K practical glow from a café window on the left falls across the table and the product, making it the brightest object; cool 7000 K blue-hour sky light fills the rest of the scene.
Shadow: a soft contact shadow on the tabletop, a gentle shadow to the right.
Camera: 50 mm lens look, f/2, the product sharp, the street dissolving into soft glowing shapes.
Mood: the city slowing down after work. Palette: deep blue, warm amber, the product's colors.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one; readable shop signs, street signs or posters in the background.
```

## Going further

- An evening scene looks best in a lit case: a warm point of light on the product "glows" out of the poster.
- Put the QR where the hand holding a phone is, not at the bottom or the top.
- Ask the media owner for an exact photo of the case or a PDF template: frames differ from city to city.
