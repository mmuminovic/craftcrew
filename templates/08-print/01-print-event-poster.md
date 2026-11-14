---
name: Event poster (500×700 mm, A3, Instagram)
category: Posters & print
description: Street and online poster for a workshop, fair, opening, charity event or talk — key art, date as the second-strongest element, print PDF with bleed, A3 and Instagram versions.
skills: graphic-design, typography, brand-kit, pdf-delivery
plan_first: false
---
Make a poster for the event {{EVENT_NAME}} ({{BRAND}}) in DesignCraft, with a key art image I will generate from your prompt, plus an A3 version and a version for Instagram.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `brand/` logo.svg (vector; for dark and light backgrounds if both exist), brand.json, fonts/*.ttf|otf
- `info.txt` name, date {{DATE}}, time {{TIME}}, venue {{LOCATION}}, admission ({{PRICE}} or "free admission"), registration {{URL}}, organizer, partners (only those who agreed to have their logo on the poster, files in partners/)
- `photos/` (optional) real photos of the venue or of a past edition — better than generated ones

Brand colors: {{COLORS}}. Font: {{FONT}}.

=== FORMAT ===

- Main: 500×700 mm portrait, 5 mm bleed, 20 mm safe zone, 300 ppi for all images (key art at least 150 ppi effective at full size: ~2950×4130 px; if it is smaller, upscale it before placing and check it at 100%).
- A3: 297×420 mm, 3 mm bleed, 10 mm safe zone — recomposed, not just scaled down.
- Instagram: 1080×1350 px (FigCraft), text in the same hierarchy.
- Color: CMYK PDF if DesignCraft offers it, otherwise RGB + a note for the printer ({{PRINTER_SPEC}}).

=== HIERARCHY (500×700) ===

1. Event name: 180–240 pt, {{FONT}} Bold, max 2 lines, upper half.
2. Date and time: 90–110 pt (the second-strongest element; people look for "when").
3. Venue: 48–60 pt. 4. One sentence on what people get out of it: 36–42 pt.
5. Registration/admission + {{URL}}: 30–36 pt; QR code 35×35 mm bottom right if there is registration (vector, 4-module quiet zone).
6. Organizer logo bottom left (~12% of the width), partners in a single row, all the same height, max 12 mm.

Smallest type on the poster: 14 pt.

=== LOOK ===

The key art takes the top 60% or the whole poster with a calm zone for the title (described in the prompt as part of the scene). Palette: {{COLORS}} in a 60/30/10 ratio; one bold move: {{BOLD_MOVE}} (e.g. "a huge date across the full width").

=== DELIVERY ===

1. prompts.md (key art, 2:3 portrait, title zone described) — stop so I can generate.
2. {{EVENT_NAME}}_poster_500x700.dcraft, _poster_500x700_print.pdf (with bleed and crop marks), _poster_A3_print.pdf
3. _poster_500x700_preview.png (no bleed, 2000 px tall) and _instagram_1080x1350.png
4. preflight.md: fonts, ppi of every image, bleed, color profile.

=== CHECK ===

preflight.run and font.list with no missing; in PdfCraft check the bleed box and the embedded fonts. Shrink the preview to 10 cm tall (the poster seen from 5 m): do the name and the date read? Compare every piece of information with info.txt letter by letter (date, day of the week, address, price).

### AI generator prompt

*Key art, example for a pottery workshop:*

```text
Vertical 2:3 key art for an event poster, photographic.
Scene: a pair of hands shaping wet clay on a turning potter's wheel, seen from above at a steep angle; only the hands, forearms and the clay are in frame, no face; clay-streaked fingers, a small bowl of water and a wooden tool at the edge of the wheel.
Composition: the wheel and hands sit in the lower 55% of the frame, slightly right of center; the upper 45% is the dark, softly out-of-focus wooden floor of the studio in deep warm brown, calm and even in tone, carrying the event title later.
Light: a single window light from the upper left, 4800 K, soft but directional, raking across the wet clay so it glistens; deep, warm shadows on the right; no second source.
Camera: 50 mm lens look, f/4, sharpest point on the fingertips and the clay rim, motion blur on the turning wheel's edge.
Mood: focus, patience, the pleasure of making. Palette: terracotta, raw clay grey, deep warm brown, a touch of cream.
Professional editorial photograph, photorealistic, natural skin texture, true-to-life materials.
Avoid: any text, letters, numbers, logos, signs or watermarks anywhere in the image; warped hands or wrong numbers of fingers; skin without pores; a plastic, waxy sheen; melted or doubled shapes; a flat on-camera flash look; oversharpened edges.
```

## Going further

- A real photo of a past edition or of the venue beats a generated one: people are coming to a real place.
- Send the printer's spec PDF: the agent sets bleed, profile and crop marks exactly.
- On a street poster the date must be the second-largest element: check it by just blinking at the preview.
