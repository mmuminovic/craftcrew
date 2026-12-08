---
name: Cinematic key art poster (700×1000 mm)
category: Posters & print
description: Premiere-style poster for a film, documentary, series, launch or event: one strong image, the title as a mark, a tagline, the date and a credits block. The first message writes two key art directions for the user's own AI image tool (or uses a real photo), builds the title mark in VectorCraft and lays out the 700×1000 mm print PDF and three digital formats around a marked placeholder.
skills: graphic-design, typography, brand-kit, social-formats, product-scenes
plan_first: false
generator: true
---
Make a cinematic key art poster for `{{PROJECT_NAME}}` by `{{BRAND}}`: one powerful image, the title as a typographic mark built in VectorCraft, a tagline, the date and a credits block, laid out at 700×1000 mm in DesignCraft, plus 1080×1350, 1080×1920 and 1920×1080 versions. The image is a real photo from the material or a scene the user generates in their own AI image tool from your prompts; when a product is the hero, its real photo is put back over the generated stand-in (product-scenes). Use graphic-design and typography for the layout, brand-kit for the brand and social-formats for the digital versions.

## Inputs

- `{{PROJECT_NAME}}` — the title as it is written (required); `{{BRAND}}` — the studio, brand or organizer (required).
- `{{TAGLINE}}` — at most 8 words (optional; default: written from `{{KEY_MESSAGE}}`, marked ASSUMPTION).
- `{{KEY_MESSAGE}}` — what the project is about, in one sentence (required).
- `{{RELEASE_DATE}}`, `{{URL}}` — when and where to watch or attend (only from `info.txt`).
- `{{TONE}}` — three words (optional); `{{AVOID}}` — looks to stay away from (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; the body font a condensed sans for the credits when the brand has one.
- `{{LANGUAGE}}` — of the text (default: the language of the user's words).
- `{{PRINTER_SPEC}}` — the printer's spec; it wins over every default below (optional). `{{BLEED}}` — default 5 mm. `{{COLOR_PROFILE}}` — the output profile the printer names (optional).
- `{{SLUG}}` — the short name every file starts with (default: from the title).
- Material in `{{MATERIAL_FOLDER}}`:
  - `info.txt` — title, tagline, date, where to watch, and the credits: only real names of people who worked on it and agreed to be listed (required).
  - `brand/` — the logo, the fonts.
  - `photos/` — real photos of the cast or participants, with consent (optional; without them, key art without recognisable faces).
  - `product/` — a real photo when a product is the hero (optional).

## Deliverables

1. `brief.md` — the filled brief, the idea in one sentence, ASSUMPTION for each choice, MISSING for each gap.
2. `prompts.md` — two key art directions (for example one close and intimate, one small figure in a vast space), each vertical 7:10, and a horizontal 16:9 version of each that extends the same scene.
3. `{{SLUG}}_title-mark.vectorcraft` and its SVG.
4. `{{SLUG}}_keyart_700x1000.designcraft` and `{{SLUG}}_keyart_700x1000_print.pdf` (bleed and crop marks), with a marked placeholder until the take is placed.
5. `{{SLUG}}_keyart_1080x1350.png`, `_1080x1920.png`, `_1920x1080.png`, and a trimmed preview PNG.
6. `review.md` — preflight and the checks below with their results.
7. `handoff.md` — which direction to generate, how many takes, where to save them (`assets/takes/`), what the next message does with them; the printer's proof.

## Work plan

1. Read the material. Write `brief.md`. If the credits name people without confirmation in `info.txt`, leave them out and list them as MISSING.
2. Write the two directions in `prompts.md`, or choose the real photo when one carries the idea.
3. Build the title mark in VectorCraft from `{{HEADLINE_FONT}}` or the project's existing logotype.
4. Lay out 700×1000 in DesignCraft on the layout below, then compose each digital version for its own frame.
5. Review against **Checks**, fix, export proofs, write `review.md` and `handoff.md`.

## Print spec

- 700×1000 mm portrait, bleed `{{BLEED}}`, safe margin 20 mm.
- The key art at least 150 ppi effective at full size: 700×1000 mm with 5 mm bleed is 4193×5965 px; a take is upscaled to that before it is placed and checked at 100 %.
- Large dark areas: ask in `handoff.md` for the printer's rich black, so they do not print muddy.
- Print PDF from DesignCraft with bleed and crop marks, fonts embedded, PDF/X-4 unless `{{PRINTER_SPEC}}` asks for another standard. Do not promise a CMYK file: `handoff.md` names `{{COLOR_PROFILE}}` as the printer's conversion.

## Layout

- The image fills the poster; the subject in the upper half or the middle; the lower third darker, within the scene, for the title and credits.
- Tagline above the image at 36–48 pt, tracked out (+100), lowercase or tracked capitals.
- Title mark in the lower third, 200–300 pt equivalent; the date 60–80 pt below it.
- Credits block: the condensed font, 14–18 pt, 4–6 lines, centred, above the logo at the bottom.
- The 16:9 version uses the horizontal take that extends the scene; never a stretched or padded vertical.

## Key art prompt

Each direction in `prompts.md`, in this order: frame and ratio; the scene and its one subject (no visible face unless real people with consent are the material); the composition with the calm lower third for the title, described as part of the scene; light with direction and colour temperature; camera (lens look, aperture, what is sharp); mood and palette from the brand colours; "Avoid: any text, letters, numbers, logos or signs; a visible face; warped hands; melted or doubled shapes; HDR halos". When a product is the hero, follow product-scenes: the real photo is the reference, the prompt does not describe the product.

## Craft rules

- One image, one idea: the tagline, the image and the title tell the same story.
- The title is a mark, the same one the trailer and social posts will carry.
- A real, well-lit photo of a participant, with consent, is stronger than a generated face; generated people are fictional and never presented as cast.
- Credits only as `info.txt` spells them; no names you were not given.
- No other company's logo, character or title.

## Checks

- The key art at 100 %: hands, faces, fake lettering in the background, objects melting into each other; anything wrong is retouched or the take is rejected.
- The distance test: render the poster about 690 px tall (at roughly one arcminute per pixel, what normal eyesight resolves from 5 m); the title and the date read, the subject is recognisable.
- Every credit compared with `info.txt` letter by letter.
- `preflight.run` and `font.list` clean; in PdfCraft the page size includes the bleed and every font is embedded; effective ppi of the key art in `review.md`.
- Each digital version checked against its safe zones (social-formats).
