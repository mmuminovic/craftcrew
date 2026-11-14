---
name: Brochure cover (A4 front and back)
category: Posters & print
description: Cover for a catalog, client proposal or service brochure, where the cover decides whether it gets opened — front and back as a print spread with spine if perfect-bound, plus PNGs for web and email.
skills: graphic-design, typography, brand-kit, product-scenes
plan_first: false
---
Make the covers of the brochure {{BROCHURE_NAME}} ({{BRAND}}) in DesignCraft: the front cover and the back cover (contact, summary), as a print spread, plus PDF pages for online use.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `brand/` logo, brand.json, fonts/
- `photos/` real photos (product, building, team, projects) — preferred over generated ones
- `info.txt` title {{HEADLINE}}, subtitle, year/season, page count {{PAGE_COUNT}}, binding type ({{BINDING}}: saddle-stitched or perfect-bound), contact {{PHONE}}, {{URL}}, address

Brand colors: {{COLORS}}. Font: {{FONT}}.

=== FORMAT ===

- Cover spread: 420×297 mm (back on the left, front on the right) for saddle stitching; for perfect binding add a spine: width = page count × paper thickness (ask the printer for the exact figure) — {{SPINE_MM}} mm.
- 3 mm bleed, 10 mm safe zone (15 mm toward the binding on the inside).
- Images at 300 ppi. CMYK PDF; special finishes (UV varnish, foil) as a separate spot layer if the printer offers them.

=== FRONT COVER ===

- One image, full page or the top 2/3; title 48–72 pt, {{FONT}}, in the planned calm zone of the image; subtitle 16–20 pt; year/season 11–12 pt; logo small at top left or at the bottom.
- Bold move: {{BOLD_MOVE}} (e.g. "the title runs across the fold onto the back cover" or "one close-up detail instead of the whole product").

=== BACK COVER ===

- A short summary (40–60 words, 10–11 pt), contact block, 22×22 mm QR to {{URL}}, logo; the rest calm space or a continuation of the front image.
- Spine (if any): title and logo, text rotated, at least 2 mm from the spine edges.

=== DELIVERY ===

1. prompts.md if the image is generated — stop.
2. {{BROCHURE_NAME}}_covers.dcraft, _covers_print.pdf (spread with bleed, crop and fold marks), _front.png and _back.png (for web and email).
3. preflight.md.

=== CHECK ===

Fold/spine marks in the right place; nothing important in the fold zone. The front cover shrunk to 6 cm tall (an email thumbnail) — the title still legible. Contact details exactly as in info.txt.

### AI generator prompt

*Key art, example for an architecture practice:*

```text
Vertical 3:4 architectural photograph for a brochure cover.
Scene: a close, abstract view of a modern concrete and glass building facade at late afternoon: a long board-formed concrete wall meeting a tall window band, a single narrow staircase shadow cutting diagonally across the concrete; a thin line of sky at the very top.
Composition: the concrete wall fills the left two thirds and the upper half of the frame, smooth and evenly textured, carrying the title later; the window band and the diagonal shadow occupy the lower right third.
Light: low sun from the right, 4000 K, raking across the concrete so the board texture reads softly; deep cool shadow in the window reflections; no people.
Camera: 50 mm tilt-shift look, verticals perfectly straight, f/8, everything sharp.
Mood: calm, precise, confident. Palette: warm grey concrete, deep blue-black glass, a sliver of pale sky, one warm sunlit edge.
Professional architectural photograph, photorealistic, natural contrast.
Avoid: any text, letters, numbers, logos, signage or watermarks; people; converging verticals; HDR halos; oversaturated sky; melted or doubled structures; a real, recognizable landmark building.
```

## Going further

- For buildings, projects and real estate use only real photos: a generated building is not your work.
- Ask the printer for the paper thickness before the agent sets the spine.
- The cover is also the PDF thumbnail in an email: make it readable at 6 cm too.
