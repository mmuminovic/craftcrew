---
name: Minimalist typographic poster
category: Posters & print
description: When one sentence is strong enough to carry the poster with no image: a manifesto, a stance, a real quote or a cultural event. Set by hand in DesignCraft (kerning in VectorCraft when needed) as a 500×700 mm print PDF, A3 and 1080×1350, with three layout sketches compared.
skills: typography, graphic-design, brand-kit, social-formats
plan_first: false
---
Make a typographic poster for `{{BRAND}}` whose whole content is one sentence, `{{SENTENCE}}`: no photo, no illustration, the typography is the image. Sketch three layouts, build the strongest at 500×700 mm in DesignCraft with A3 and 1080×1350 versions, and kern the display lines by hand (VectorCraft when DesignCraft does not give enough control). Use typography for the setting, graphic-design for the layout, brand-kit for the brand and social-formats for the post.

## Inputs

- `{{BRAND}}` — whose poster it is (required).
- `{{SENTENCE}}` — the sentence, exactly as it must be printed (required). If it is a quote, `{{QUOTE_AUTHOR}}` — the person who said it, who agreed to its publication (required for a quote; the agreement stated in the material).
- `{{BOLD_MOVE}}` — the one striking idea, such as the sentence running from the top edge to the bottom, or one line in a second colour because it is the answer (optional; default: chosen in the sketches).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}` — at most two colours plus the paper; `{{HEADLINE_FONT}}` — one display family with several weights; `{{BODY_FONT}}` for the attribution (from `brand/` or `brand.json`).
- `{{URL}}` — only if the poster needs one (from the material).
- `{{LANGUAGE}}` — of the sentence (default: the language of the user's words).
- `{{PRINTER_SPEC}}` — the printer's spec, including paper and whether spot colours are offered (optional; it wins over every default below). `{{BLEED}}` — default 5 mm. `{{COLOR_PROFILE}}` — the output profile the printer names (optional).
- `{{SLUG}}` — the short name every file starts with (default: from the brand and the first words).
- Material in `{{MATERIAL_FOLDER}}`: `brand/` — the logo, `brand.json`, the font files (required for the display font).

## Deliverables

1. `brief.md` — the filled brief, ASSUMPTION for each choice, MISSING for each gap.
2. `{{SLUG}}_typo_sketch_1.png` to `_3.png` — three layouts (line breaks, alignment, scale), 1000 px tall, and in `brief.md` why the chosen one wins.
3. `{{SLUG}}_typo_500x700.designcraft`, `_500x700_print.pdf` and `_A3_print.pdf` (bleed and crop marks).
4. `{{SLUG}}_typo_1080x1350.png` and a trimmed preview PNG.
5. `review.md` — preflight and the checks below with their results.
6. `handoff.md` — paper and spot colours to confirm with the printer, the printer's proof.

## Work plan

1. Write `brief.md`. If the sentence is a quote and the material does not state the author's agreement, stop before building and list it.
2. Break the sentence into lines three ways and render the three sketches; choose by the Checks below and write why.
3. Set the chosen layout at 500×700 in DesignCraft; kern the display lines by hand.
4. Recompose A3 and the 1080×1350 post (the line breaks may change with the shape).
5. Review against **Checks**, fix, export, write `review.md` and `handoff.md`.

## Print spec

- 500×700 mm, bleed `{{BLEED}}`, safe margin 25 mm (the wide margin is part of the look); A3 297×420 mm, safe margin 15 mm.
- Uncoated paper and one or two spot colours suit this poster when `{{PRINTER_SPEC}}` offers them and the document's swatches can carry them; otherwise flat brand colours, and `handoff.md` says so.
- Print PDF from DesignCraft with bleed and crop marks, fonts embedded, PDF/X-4 unless the printer asks for another standard. Do not promise a CMYK file: `handoff.md` names `{{COLOR_PROFILE}}` as the printer's conversion.
- If text is converted to outlines for the final PDF, keep an editable copy of the document.

## Typography

- 3–5 lines; each break keeps a phrase together; no single word on the last line.
- The longest line fills about 85 % of the safe width; leading 0.95–1.05; tracking −1 % to −2 % at display size.
- Capital pairs and figure pairs kerned by eye at full size.
- One bold move, only one.
- At the bottom, on one baseline: `{{QUOTE_AUTHOR}}` or the logo at 12–16 pt, and `{{URL}}` when needed.

## Craft rules

- The sentence is printed exactly as given; you change line breaks, never words.
- A quote carries its author's name, as the author writes it.
- Two colours and the paper at most; the shape of the text block is the composition.
- No image, no ornament that competes with the words.

## Checks

- The distance test: render the poster about 480 px tall (at roughly one arcminute per pixel, what normal eyesight resolves from 5 m); the sentence reads in one glance.
- At 100 %: no rivers between words, even word spacing, no awkward kerning pairs.
- `font.list` with nothing missing; zoom on distinctive letters (a, g, R) and compare them with the chosen font, since a missing font draws in a fallback.
- `preflight.run` clean; in PdfCraft the page size includes the bleed and every font is embedded.
- The sentence on the poster compared with `{{SENTENCE}}` character by character, including punctuation.
