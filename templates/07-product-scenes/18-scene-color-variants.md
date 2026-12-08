---
name: Color variants — the same scene for every color
category: Product scenes
description: A product in 3–6 colors or finishes: one identical scene with only the product changing, for the variant picker, a grid post and a carousel, each color the real one from your photos. The first message matches the photos, cuts out every variant and writes one scene prompt for your own AI image tool; with the take, each variant is composited in PhotoCraft.
skills: product-photo, product-scenes, graphic-design, typography
plan_first: false
generator: true
---
Make a color-variant set for `{{PRODUCT}}` by `{{BRAND}}` in `{{VARIANTS}}`: every variant in one identical scene, where only the product differs. The scene is generated once in the user's own AI image tool, from a prompt you write into `prompts.md`; each variant is the user's real photo, matched in LightCraft, cut out and composited in PhotoCraft into the same spot, at the same size, with the same shadow, so every color is the photo's, never the generator's. Use product-photo for matching the colors and the final JPEGs, the product-scenes skill (mode: studio) for the scene, graphic-design for the grid and typography for the names.

## Inputs

- `{{PRODUCT}}` — the product as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{VARIANTS}}` — three to six colors or finishes, named exactly as in the shop (required).
- `{{NEUTRAL_BACKGROUND}}` — a background that does not change how the colors read, in words (optional; default: a warm or cool light grey with no tint).
- `{{BODY_FONT}}`, `{{PRIMARY_COLOR}}` — from `brand/` or `brand.json`; never guessed when the brand has them.
- `{{LANGUAGE}}` — of the names (default: the shop's language).
- `{{IMAGE_TOOL}}` — the AI image tool and model the user runs the prompt in (optional; default: a tool-neutral prompt, with the settings to choose named in `handoff.md`).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `colors/` — a real photo of every variant from the same angle in the same light, ideally one session on a tripod (required).
  - `brand/` — `brand.json`, the fonts.
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the takes the user generates from `prompts.md` (`CV1_a.png`, `CV1_b.png` …); empty on the first message.

## Deliverables

1. `brief.md` — the filled brief.
2. `{{SLUG}}_cutout_<variant>.psd` and a transparent `.png` per variant, after matching.
3. `prompts.md` — the product notes, the scene's prompt with its attachment and aspect ratio; once judged, the takes and the chosen one with the reason.
4. `handoff.md` — what the user generates: the prompt to paste, the image to attach, the aspect ratio and resolution, 2–4 takes, and the file names and folder for them; and that the user confirms each matched color by looking at the real product.
5. With the take: `{{SLUG}}_scene_master.psd` with one layer group per variant and one shared shadow layer.
6. Finals: `{{SLUG}}_color-<variant>_2000x2000.jpg` per variant (JPEG from LightCraft), `{{SLUG}}_colors-grid_1080x1350.png`, `{{SLUG}}_carousel-<nn>_1080x1350.png` per variant.
7. `colors.md` — per variant: name, the HEX sampled from the matched photo, the HEX on the final, the difference.
8. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice you made, MISSING for every gap. If a variant has no real photo, stop here and list it: a color is never recolored from another variant or generated.
2. Match the series with product-photo in LightCraft: one reference photo with true color, its settings copied to the others; note in `handoff.md` which colors the user should confirm against the real product.
3. Cut out every variant in PhotoCraft (product-scenes › Steps, step 3).
4. Write the scene's prompt (**Prompts**) in the skill's order (product-scenes craft.md › Fixed blocks), with the most neutral variant as the reference. Write `handoff.md`.
5. The rest needs the take. If `assets/takes/` holds none yet, the job ends here with `handoff.md`; the same steps run when the user adds it.
6. Judge the takes (step 5 of the skill): neutral light with no color cast; note the chosen one in `prompts.md`.
7. Composite in PhotoCraft on a master copy of the take (step 6 of the skill): remove the stand-in with content-aware fill to an empty scene; build one contact and one cast shadow from the real silhouette on their own layer; place each variant's cut-out in the same position and size in its own group; match brightness and the light's direction with clipped adjustment layers shared by all groups, never a variant's hue.
8. Export each variant at 2000 × 2000 through LightCraft; lay out the grid and the carousel (**Formats**).
9. Review against **Checks**, fix, write `colors.md` and `review.md`.

## Prompts

- One scene, id CV1. Square at the tool's highest resolution; the product centered at about 60 % of the frame height on a simple plinth or surface; `{{NEUTRAL_BACKGROUND}}`; a large soft key with a soft fill at about 1:2, 5500 K, neutral white balance.
- Image 1 is the cut-out of the most neutral variant. The avoid block adds the printing line and "colored light, tinted shadows or colored reflections".

## Formats

- Per variant: 2000 × 2000 for the shop and the variant picker.
- Grid 1080 × 1350, every variant at the same scale with the same shadow and its name below in `{{BODY_FONT}}` at 36 px:
  - 3–4 variants, 2 × 2: cells 465 × 465 with a 50 px name band under each, 30 px gutters; 60 px side margins (60 + 465 + 30 + 465 + 60 = 1080) and 145 px top and bottom (145 + 515 + 30 + 515 + 145 = 1350).
  - 5–6 variants, 2 × 3: cells 340 × 340 with a 50 px name band, 30 px gutters; 185 px side margins (185 + 340 + 30 + 340 + 185 = 1080) and 60 px top and bottom (60 + 390 + 30 + 390 + 30 + 390 + 60 = 1350).
  - An odd count leaves the last cell for the product's name or the logo.
- Carousel 1080 × 1350: one slide per variant, the name in the same place on every slide.

## Craft rules

- Only the product changes between variants: same position, size, shadow, light.
- Each color is the photo's; the scene is neutral so it does not shift how a color reads.
- The names exactly as the shop shows them.
- The product is the photo: never described in a prompt, its label never spelled out.

## Checks

- All variants side by side: the same position (±2 px), size and shadow.
- `colors.md`: the HEX on each final within ±2 per channel (0–255) of its matched photo.
- At 200 %: no halo, nothing of the stand-in left.
- The grid's cells and margins measured as above; every final at its exact pixel size; the names read at 375 px wide; the fonts check comes back empty.
