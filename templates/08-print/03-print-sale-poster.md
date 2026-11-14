---
name: Sale / discount poster (A1, A3, A4)
category: Posters & print
description: In-store sale, seasonal clearance or Black Friday poster that must read from the aisle — the real discount number is the hero, with A3/A4 shelf versions and an Instagram post.
skills: graphic-design, typography, ad-creative
plan_first: false
---
Make a sale poster for the {{BRAND}} store: {{DISCOUNT}} off {{DISCOUNTED_ITEMS}} from {{START_DATE}} to {{DEADLINE}}. The discount is real and applies exactly in that period. The main element is the number, not an image.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `brand/` logo, brand.json, fonts/
- `offer.txt` the exact discount, what it applies to, exclusions, dates, "while stocks last" if that is the case
- `photos/` (optional) real photos of the products on sale

Brand colors: {{COLORS}}. Font: {{FONT}} (the display font must have a strong Bold/Black weight for the number).

=== FORMAT ===

A1 594×841 mm portrait (3 mm bleed, 15 mm safe zone), A3 and A4 in the same hierarchy for shelves and the till; 1080×1350 px for Instagram. CMYK; the large background color as a clean process color (check that the accent does not turn muddy in conversion).

=== HIERARCHY (A1) ===

1. Discount number "{{DISCOUNT}}": 600–900 pt (40% of the poster height), Black weight, tabular figures, the % sign smaller (60% of the number's height) and top-aligned.
2. What it applies to: 120–160 pt, 2–4 words ("on all jackets").
3. Dates: "{{START_DATE}} – {{DEADLINE}}" at 80–100 pt.
4. Exclusions/terms: 28–32 pt, at the bottom, legible (not hidden in fine print).
5. Logo bottom right.

One strong color owns the whole background ({{ACCENT}}), text at a contrast of at least 4.5:1. No starbursts, no "!!!", no five fonts.

=== DELIVERY ===

1. {{BRAND}}_sale_A1.dcraft, _A1_print.pdf, _A3_print.pdf, _A4_print.pdf, _instagram_1080x1350.png, preview.
2. preflight.md.

Note: if offer.txt says "up to X%", the poster says "up to X%", not "X%".

=== CHECK ===

Preview at 5 cm tall (the poster seen from 15 m in a shopping mall) — the number and "on what" read. Compare every date and term with offer.txt. Grayscale test: the number must pop even without color.

### AI generator prompt

*Not needed (typographic poster). If you want a background texture:*

```text
A flat, evenly lit close-up of coarse uncoated poster paper in a saturated warm red-orange, filling a vertical 3:4 frame edge to edge; subtle paper fibers and a faint, irregular ink density like screen printing; soft, even light from directly in front, 5500 K, no shadows, no folds, no vignetting.
Mood: bold, tactile, handmade. Palette: one saturated red-orange with slightly darker fiber specks.
Photorealistic macro texture, true to life.
Avoid: any text, letters, numbers, logos, shapes or patterns; stains; gradients; creases; watermarks.
```

## Going further

- Real number, real deadline: "up to 50%" when most items are 20% off is a reason for angry customers and a complaint.
- Make a series of A4 shelf cards with the same number and the category name: customers recognize the sale by its color.
- On the last day, make a new "Last day" version instead of leaving the poster up after the deadline.
