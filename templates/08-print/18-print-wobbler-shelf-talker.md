---
name: Shelf wobbler and shelf talker
category: Posters & print
description: Make a product jump off the store shelf (new, on sale, recommended) for a shopper deciding in 2 seconds from 1 m — die-cut Ø 100 mm wobbler and a 297×60 mm shelf talker with the real cut-out.
skills: graphic-design, typography, product-scenes
plan_first: false
---
Make a wobbler and a shelf talker for {{PRODUCT}} ({{BRAND}}) for the shelves in {{STORES}}. The shopper stands 1 m from the shelf and decides in 2 seconds.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `product/` the real cut-out of the product (PNG with a transparent background; if I do not have one, make it from the photo in PhotoCraft)
- `brand/` logo.svg, fonts/, brand.json
- `info.txt` message: "New" / sale price {{PRICE}} (old price {{OLD_PRICE}} only if that really was the price in the preceding period) / one benefit (max 4 words); deadline {{DEADLINE}}

Retailer spec (if any): {{RETAILER_SPEC}} — dimensions of the shelf rail, material.

=== WOBBLER ===

- Circle Ø 100 mm + a 40×20 mm tab (stuck to the rail) — shape and cut contour in VectorCraft, the contour as a separate "CutContour" layer (spot color).
- 2 mm bleed around the circle, 5 mm safe zone.
- One message: "NEW" or the price, 36–48 pt Black; a small cut-out of the product or the logo; double-sided (the back identical, or color only).

=== SHELF TALKER ===

- 297×60 mm (or per the rail), 3 mm bleed, 4 mm safe zone.
- Left: the cut-out of the product (real); center: the message at 28–36 pt; right: the price at 40–52 pt with the currency (e.g. "KM"), tabular figures; struck-through old price at 18–22 pt only if it is real.

=== DELIVERY ===

1. {{PRODUCT}}_wobbler.vcraft + _wobbler_print.pdf (with CutContour), _shelftalker_297x60.dcraft + _print.pdf
2. Mockup: both on a photo of the shelf (if I send a shelf photo in shelf/) or on a simple shelf scene.

=== CHECK ===

Print at 100% and place it at 1 m — message and price readable within 2 s. The cut contour is a closed curve, with no extra nodes. Prices and deadline from info.txt.

### AI generator prompt

*Not needed for the artwork (real product cut-out). For the shelf mockup, if you have no photo:*

```text
Horizontal 3:2 photograph of a generic supermarket shelf section seen straight on at eye level: three shelves of plain unbranded white and kraft boxes and jars without any labels, evenly spaced; a clean empty gap in the middle of the second shelf; the front edge of each shelf a plain grey price rail with no tags.
Light: even, cool store lighting from above, 4500 K, soft shadows under each shelf.
Camera: 35 mm lens look, f/8, everything sharp, verticals straight.
Mood: neutral retail. Palette: white, kraft brown, light grey.
Photorealistic, true to life.
Avoid: any text, letters, numbers, logos, price tags, labels, brand marks or watermarks; people; clutter; colored packaging.
```

## Going further

- The "old price" is legally sensitive: only the price the product was actually sold at before the sale.
- The wobbler's color must pop among the neighboring products: send a photo of the shelf.
- The same system (color, font, shape) for every product on sale builds recognition in the store.
