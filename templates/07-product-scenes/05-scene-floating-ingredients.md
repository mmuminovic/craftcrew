---
name: Floating product with ingredients around it
category: Product scenes
description: Energy and lightness for an ad or a launch: the real product hangs in mid-air, slightly tilted, with its real ingredients or companions floating around it, in 4:5 and 9:16. The first message cuts out the product and writes the prompt for the user's own AI image tool; the user generates the scene there, and with their takes the real product is composited in PhotoCraft with its offset shadow.
skills: product-scenes, ad-creative, social-formats
plan_first: false
generator: true
---
Make one frame in which `{{PRODUCT}}` by `{{BRAND}}` floats in mid-air, slightly tilted, with up to five kinds of `{{COMPANIONS}}` floating around it and nothing holding it up. The scene comes from the user's own AI image tool, from a prompt you write into `prompts.md`; in every final the product is the user's real photo, cut out, tilted to match and composited in PhotoCraft over the generated stand-in. Use the product-scenes skill (mode: floating), ad-creative when the frame becomes an ad's key visual, and social-formats for the sizes and safe zones.

## Inputs

- `{{PRODUCT}}` — the product as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{COMPANIONS}}` — up to five kinds of elements that are really in the product or go with it (ingredients, a splash, leaves, fabric); only what the material confirms (required; MISSING otherwise, and the frame floats the product alone).
- `{{BACKGROUND_TONE}}` — one color with a gentle tonal change, in words (optional; default: a tone from the brand palette or from the companions).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}` — from `brand/` or `brand.json`; never guessed when the brand has them.
- `{{IMAGE_TOOL}}` — the AI image tool and model the user runs the prompt in (optional; default: a tool-neutral prompt, with the settings to choose named in `handoff.md`).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — a photo taken from slightly below, so the base shows, and a front photo (required: the front photo at least).
  - `ingredients.txt` — what the product contains, with its source (for `{{COMPANIONS}}`).
  - `brand/` — the logo and `brand.json`.
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the takes the user generates from `prompts.md` (`F1_a.png`, `F1_b.png` …); empty on the first message.

## Deliverables

1. `brief.md` — the filled brief.
2. `{{SLUG}}_cutout_<angle>.psd` and a transparent `.png` for every angle used.
3. `prompts.md` — the product notes, the look, the prompt with its attachments and aspect ratio; once judged, the takes and the chosen one with the reason.
4. `handoff.md` — what the user generates: the prompt to paste, the images to attach in order, the aspect ratio and resolution, 2–4 takes, and the file names and folder for them.
5. With the takes: `{{SLUG}}_F1_master.psd` with the real product composited in, layers kept.
6. Finals: `{{SLUG}}_floating_instagram-feed_1080x1350_01.png`, `{{SLUG}}_floating_instagram-story_1080x1920_01.png`.
7. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice you made, MISSING for every gap. If there is no photo of the real product, stop here and list what is needed: never let a generated, stock or look-alike product stand in for it.
2. Read the product from the photos (product-scenes › Steps, step 2) and cut out each angle in PhotoCraft (step 3). With a photo from below, the frame shows the base and the prompt states only what the base looks like; without one, the camera sits slightly above the product so the base is not seen, and you invent no base.
3. Check each companion against `ingredients.txt`: an element the product does not contain or go with is left out.
4. Write the prompt (**Prompts**) in the skill's order (product-scenes craft.md › Fixed blocks). Write `handoff.md`.
5. The rest needs the takes. If `assets/takes/` holds none yet, the job ends here with `handoff.md`; the same steps run when the user adds them.
6. Judge the takes (step 5 of the skill) and note the chosen one in `prompts.md`.
7. Composite the real product in PhotoCraft on a master copy of the take (step 6 of the skill): the cut-out rotated to the stand-in's tilt and lined up at half opacity or in Difference; the stand-in's remains filled; the light matched with clipped adjustment layers, never the product's hue; one soft shadow painted on the surface from the real silhouette, offset from the point below the product, and no contact shadow; companions in front of the product kept in front; the take's grain on the product.
8. Lay out both sizes from the master; export.
9. Review against **Checks**, fix, write `review.md`.

## Frame

- **F1.** Camera at the product's height or slightly below; the surface underneath and the gap in frame; the product tilted about 12°, caught mid-move, with more air below it than above.
- The companions at different heights and distances, each with its own shadow; one close to the camera, out of focus; none touches the product or covers its label.
- A plain background in `{{BACKGROUND_TONE}}`; a soft key, a rim from behind for the edge.
- The top quarter stays calm background, for a headline set later.

## Prompts

- Generate at 9:16 and the tool's highest resolution, the product and companions inside the middle band so the 4:5 is cut from it without inventing anything.
- The prompt states the base only as the photo from below shows it, and names the companions and where each floats; it never describes the product.
- Image 1 is the cut-out from below (or the front cut-out). The avoid block adds the printing line and "strings, stands or hands holding anything".

## Craft rules

- Companions tell the truth about the product: nothing it does not contain or go with.
- The product is the photo: never described in a prompt, its label never spelled out.
- No text in the generated picture.
- 9:16: anything added later stays inside x 180–900, y 250–1420.
- Each size is laid out from the master, never stretched; resampled once.

## Checks

- No companion touches the product or covers its label.
- The product's shadow matches its real silhouette and tilt, offset from the point below it; no contact shadow.
- Every companion has a shadow in the same direction as the product's.
- The master's product beside the original photo at the same size: silhouette, label and hue read the same.
- At 200 %: no halo, nothing of the stand-in left.
- Every companion found in `ingredients.txt` or the user's words.
- Both finals at their exact pixel size; each at 360 px wide, where the product reads first.
