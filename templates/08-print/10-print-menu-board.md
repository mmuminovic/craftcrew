---
name: Menu board (printed A1 and digital screen)
category: Posters & print
description: Menu for a café, restaurant, bakery or food truck, on the wall above the counter or on a screen — find a category in 5 s, choose in 15. Real dish photos only, prices from your CSV.
skills: graphic-design, typography, product-scenes
plan_first: false
---
Make a menu board for {{BRAND}} ({{VENUE_TYPE}}): a printed A1 landscape board above the counter and a digital one for a screen. A customer must find a category in 5 seconds and choose in 15.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `brand/` logo, brand.json, fonts/
- `menu.csv` category, name, description (max 8 words), price {{PRICE}} (in KM or your local currency), allergens (codes), "new"/"recommended" only if it is actually so
- `dishes/` REAL photos of your own dishes/drinks (the 3–5 most important). A generated dish that is not yours does not go on the menu.

Brand colors: {{COLORS}}.

=== FORMAT ===

- Print: A1 841×594 mm landscape, 3 mm bleed, 15 mm safe zone, 300 ppi; if it goes in a frame, ask how much the frame covers and add that to the safe zone. Matte paper or PVC board (no glare under the venue's lighting).
- Digital: 1920×1080 (horizontal screen) and 1080×1920 (vertical), PNG.

=== LAYOUT (A1) ===

- 3 columns by category (e.g. Coffee | Hot drinks | Cakes), category titles 80–100 pt.
- Items: name 40–48 pt Bold, description 24–28 pt, price 40–48 pt right-aligned, tabular figures, no dot leaders to the price if they create noise.
- 3–5 real dish photos as cut-outs (real cut-out, same shadow), next to the items they belong to.
- Allergens: codes (letters or icons in one style) + a legend at the bottom at 18–20 pt.
- Logo and {{URL}}/Wi-Fi at the bottom, small.
- No "best seller" tags unless you have the sales data.

=== DELIVERY ===

1. Dish photos: retouching and cut-out (product-photo); if an atmospheric background is needed, prompts.md — stop.
2. {{BRAND}}_menu_A1.dcraft, _menu_A1_print.pdf, _menu_screen_1920x1080.png, _menu_screen_1080x1920.png
3. Easy updates: prices in a separate style/layer; write down for me how to change a price next time.

=== CHECK ===

Every price and name from menu.csv (count the items: same number). Preview at 20 cm wide (the view from 3 m in front of the counter): categories and prices legible. Allergens correct.

### AI generator prompt

*Background and atmosphere only (the dishes are real photos):*

```text
Horizontal 16:9 background photograph for a café menu board.
Scene: an empty dark slate countertop seen from slightly above at a low angle, its surface subtly textured with faint chalk dust; along the very top edge of the frame, softly out of focus, a few plain ceramic cups and a small copper milk jug; nothing else on the slate.
Composition: the slate fills the lower 85% of the frame evenly, with no strong highlights, so menu text and cut-out dish photos can be placed anywhere on it.
Light: soft warm light from the upper left, 3400 K, a gentle falloff to slightly darker corners on the right; no hard reflections.
Camera: 35 mm lens look, f/5.6, the slate sharp, the cups soft.
Mood: cozy, calm, crafted. Palette: charcoal slate, warm copper, cream.
Photorealistic, true-to-life texture.
Avoid: any text, letters, numbers, chalk writing, logos, signs, price tags or watermarks; food; hands; strong reflections; patterns.
```

## Going further

- Most important: real photos of your dishes, shot from above or at 45° on the same table, on the same day.
- Group items the way people order (drinks, then food), not by kitchen station.
- Give the digital menu a morning and an afternoon version if the offer changes during the day.
