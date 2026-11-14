---
name: Minimalist typographic poster
category: Posters & print
description: When the message is strong enough to carry the poster with no image — a brand manifesto, a founder's quote, a cultural event or a stance. One sentence, set by hand, 500×700 mm, A3 and 1080×1350.
skills: typography, graphic-design, brand-kit
plan_first: false
---
Make a minimalist typographic poster for {{BRAND}}: the whole poster is one sentence: "{{SENTENCE}}" (mine, or a real quote from the person who said it and agreed to its publication: {{QUOTE_AUTHOR}}). No photo, no illustration. The typography is the image.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `brand/` logo, fonts/ — one display font with several weights (or one serif + one sans), brand.json

Brand colors: {{COLORS}} — use at most two colors + the paper.

=== FORMAT ===

500×700 mm, 5 mm bleed, 25 mm safe zone (the wide margin is part of the look). A3 and 1080×1350 px, recomposed. Print: if possible, uncoated paper and 1–2 spot colors ({{SPOT_COLORS}}) — ask the printer; otherwise CMYK.

=== TYPOGRAPHY ===

- The sentence broken into 3–5 lines so that the breaks keep phrases together; no word alone on the last line.
- Size: the longest line fills ~85% of the safe-zone width (roughly 220–320 pt), leading 0.95–1.05, letter spacing −1% to −2%.
- Kern capital pairs by hand (VectorCraft if DesignCraft does not give enough control; then convert the text to outlines ONLY for the final PDF and keep an editable version).
- One bold move: {{BOLD_MOVE}} (e.g. "the sentence starts at the top edge and runs to the bottom", or "one line in a second color because it is the answer") — just one.
- At the bottom: the quote's author or the logo at 12–16 pt, and {{URL}} if needed, on the same baseline.

=== DELIVERY ===

1. Three layout sketches (line breaks, alignment) as PNG — stop so I can choose.
2. {{BRAND}}_typo_500x700.dcraft, _print.pdf, _A3_print.pdf, _1080x1350.png, preview.
3. preflight.md (fonts embedded, colors, spot colors if any).

=== CHECK ===

Preview at 10 cm — the sentence reads in a single glance, the shape of the text is pleasing and without rivers between words. font.list with no missing; compare the shapes of "a", "g", "R" with the font you chose.

### AI generator prompt

Not needed. The poster is typographic; do not generate an image.

## Going further

- The best sentence is one someone can disagree with: a stance, not a slogan.
- A spot color on uncoated paper gives the poster a quality CMYK cannot: ask the printer for a price.
- Make a series of 3 sentences in the same system (see prompt 19).
