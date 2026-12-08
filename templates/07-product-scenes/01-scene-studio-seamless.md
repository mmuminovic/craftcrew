---
name: Studio shot on a seamless backdrop
category: Product scenes
description: Two calm, exact studio frames of the real product on a seamless sweep (front, and three-quarter with a graphic shadow) for feed, brand page or catalogue. The first message cuts out the product and writes prompts for your own AI image tool; with your takes, the real product is composited in PhotoCraft and exported in three sizes.
skills: product-scenes, product-photo, brand-kit, social-formats
plan_first: false
generator: true
---
Make two studio frames of `{{PRODUCT}}` by `{{BRAND}}` on a seamless sweep. The scenes come from the user's own AI image tool, from prompts you write into `prompts.md`; in every final the product is the user's real photo, cut out and composited in PhotoCraft over the generated stand-in, so its shape, color and label are the photo's, never the generator's. Use the product-scenes skill (mode: studio), product-photo for a source photo that needs work and for the final JPEGs from LightCraft, brand-kit for the logo and colors, and social-formats for the sizes.

## Inputs

- `{{PRODUCT}}` — the product as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{BACKGROUND_COLOR}}` — the sweep's color in words (optional; default: chosen against the product's value, a pale product on a darker sweep and a dark one on a lighter sweep, in a neutral or a muted brand tone).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}` — from `brand/` or `brand.json`; never guessed when the brand has them.
- `{{IMAGE_TOOL}}` — the AI image tool and model the user runs the prompts in (optional; default: tool-neutral prompts, with the settings to choose named in `handoff.md`).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — sharp photos of the real product in its true color, front and three-quarter, ideally 3000 px or more on the long side (required).
  - `brand/` — the logo (SVG, or PNG with transparency) and `brand.json` if there is one.
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the takes the user generates from `prompts.md`, named by frame and take (`S1_a.png`, `S1_b.png`, `S2_a.png` …); empty on the first message.

## Deliverables

1. `brief.md` — the filled brief.
2. `{{SLUG}}_cutout_<angle>.psd` and a transparent `.png` for every angle used.
3. `prompts.md` — the product notes, the set's look, and per frame its argument, prompt, attachments and aspect ratio; once judged, the takes and the chosen one with the reason.
4. `handoff.md` — what the user generates: per frame the prompt to paste, the images to attach in order, the aspect ratio and resolution, 2–4 takes, and the file names and folder for them.
5. With the takes: `{{SLUG}}_S1_master.psd` and `{{SLUG}}_S2_master.psd` — the take, the real cut-out, its clipped adjustment layers and its shadow layers, all kept as layers.
6. Finals per frame (`<nn>` is 01 for S1, 02 for S2): `{{SLUG}}_studio_instagram-feed_1080x1350_<nn>.jpg`, `{{SLUG}}_studio_square_1080x1080_<nn>.jpg`, `{{SLUG}}_studio_brand-page_2000x2000_<nn>.jpg` — sRGB JPEGs from LightCraft.
7. `review.md` — the checks below with their results, and a table: frame, take used, why that one, what you fixed in the composite.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice you made, MISSING for every gap. If there is no photo of the real product, stop here and list what is needed: never let a generated, stock or look-alike product stand in for it.
2. If a photo has dust, a color cast or a messy background, fix it first with product-photo; the cleaned photo is the reference from then on.
3. Read the product from the photos (product-scenes › Steps, step 2): form, materials and how they take light, what must stay identical, which angles there are photos of. Write the notes at the top of `prompts.md`. A frame uses only an angle there is a real photo of.
4. Cut out each angle in PhotoCraft and save the cut-outs (step 3 of the skill).
5. Write the set's look once, then each frame's prompt (**Prompts**), in the skill's order: the fidelity block, the mode's fields, the look, the quality line, the avoid block (product-scenes craft.md › Fixed blocks).
6. Write `handoff.md`.
7. The rest needs the takes. If `assets/takes/` holds none yet, the job ends here with `handoff.md`; the same steps run when the user adds them.
8. Judge the takes (step 5 of the skill): keep the best per frame and note it in `prompts.md`; when none works, write what is wrong and change one thing in the prompt for the next round.
9. Composite the real product in PhotoCraft on a master copy of the take, never on the take (step 6 of the skill): the cut-out over the stand-in, lined up at half opacity or in Difference; what shows of the stand-in filled with content-aware fill; the light matched with clipped adjustment layers, never the product's own hue; a contact shadow and a cast shadow built from the real silhouette; no halo; the take's grain on the product.
10. Place the logo, lay out each size from the master, export the JPEGs through LightCraft.
11. Review against **Checks**, fix, write `review.md`.

## Frames

- **S1 — front.** Camera at the height of the product's middle; the product fills about 70 % of the frame height, slightly below center. It argues "this is exactly how it arrives".
- **S2 — three-quarter, graphic shadow.** Camera about 15° above; the product on the left third, about 60 % of the frame height; a smaller, lower, harder key throws a long clean-edged shadow diagonally back across the sweep, part of the composition. It argues "it has form and weight".

## Prompts

- Both at 4:5 and the tool's highest resolution, with at least 15 % of sweep around the product on every side, so the 1:1 and the 2000 × 2000 are cut without inventing anything.
- The look, the same words in both: a seamless paper sweep in `{{BACKGROUND_COLOR}}` with no seam or corner; the key a large soft source high on the left, 5500 K; a bounce or a rim only for the shadow side or the edge; an 85–100 mm look stopped down so the whole product is sharp; neutral white balance; the contact shadow asked for by name.
- S2 changes only the key (smaller, lower, harder) and gives the cast shadow its direction, length and edge.
- Image 1 is the cut-out of the frame's angle. The avoid block adds the printing line when the product carries a label.

## Craft rules

- The product is the photo: the prompt describes the angle and the light, never the product, and never spells out its label.
- No text in the generated pictures. The only mark on a final is the real logo file, on the 1080 sizes only: bottom right, about 10 % of the width, 80 px from both edges.
- Not for a shop's main image or a marketplace listing: those stay real photos on white (product-photo).
- One look for both frames: the same sweep tone, temperature and camera lens.
- Each size is laid out from the master, never stretched; resampled once.

## Checks

- Each master's product beside the original photo at the same size: silhouette, proportions and label read the same; the color sampled at two points on the product (`document.sampleColor`) differs from the photo by at most 0.02 per channel.
- At 200 % along every edge: no halo, nothing of the generated stand-in left.
- A contact shadow under each product; every shadow falls away from the key.
- A take whose angle no real photo matches was rejected, not retouched.
- S1 and S2 side by side: the same sweep tone, light temperature and grade.
- Every final at its exact pixel size, sRGB, JPEG from LightCraft; the logo's width and margins measured.
- Each final at 360 px wide: the product is what you see first.
- The takes and the original photos are unchanged.
