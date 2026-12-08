---
name: Macro close-up of one material or detail
category: Product scenes
description: Proof of quality (a stitch, a texture, a finish, a mechanism) for a carousel, shop image or detail ad: two macro frames, one property each, with the real texture from your close-up photos. The first message cuts out the details and writes prompts for your own AI image tool; with your takes, the real detail is composited in PhotoCraft.
skills: product-scenes, product-photo, social-formats
plan_first: false
generator: true
---
Make two macro frames of `{{PRODUCT}}` by `{{BRAND}}`, each showing one property: C1 `{{FEATURE_1}}`, C2 `{{FEATURE_2}}`. The background, light and depth come from the user's own AI image tool, from prompts you write into `prompts.md`; the detail itself is the user's real close-up photo, composited in PhotoCraft over the generated one, so the texture, stitch or grain is the product's, never the generator's. Use the product-scenes skill (mode: close-up), product-photo for the close-up photos and the final JPEGs from LightCraft, and social-formats for the sizes.

## Inputs

- `{{PRODUCT}}` — the product as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{FEATURE_1}}`, `{{FEATURE_2}}` — one property each, a part a few centimetres wide (required).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}` — from `brand/` or `brand.json`; never guessed when the brand has them.
- `{{IMAGE_TOOL}}` — the AI image tool and model the user runs the prompts in (optional; default: tool-neutral prompts, with the settings to choose named in `handoff.md`).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/closeup/` — one sharp close-up photo per property, in light from the side (required: without it the real texture cannot be brought back).
  - `product/` — the whole product, for orientation.
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the takes the user generates from `prompts.md` (`C1_a.png`, `C2_a.png` …); empty on the first message.

## Deliverables

1. `brief.md` — the filled brief.
2. `{{SLUG}}_cutout_<feature>.psd` and a transparent `.png` for each detail.
3. `prompts.md` — the product notes, the look, and per frame its prompt, attachments and aspect ratio; once judged, the takes and the chosen one with the reason.
4. `handoff.md` — what the user generates: per frame the prompt to paste, the images to attach in order, the aspect ratio and resolution, 2–4 takes, and the file names and folder for them.
5. With the takes: `{{SLUG}}_C1_master.psd` and `{{SLUG}}_C2_master.psd` — the take, the real detail composited over it, layers kept.
6. Finals per frame: `{{SLUG}}_closeup_<feature>_carousel_1080x1350_01.jpg` and `{{SLUG}}_closeup_<feature>_shop_2000x2000_01.jpg` — sRGB JPEGs from LightCraft.
7. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice you made, MISSING for every gap. If a property has no sharp close-up photo, stop here and list it with how to take it (phone in macro mode by a window, light from the side); never let a generated texture stand in.
2. Develop and match the close-ups with product-photo if they need it; cut out each detail in PhotoCraft (product-scenes › Steps, step 3).
3. Write the look once, then both prompts (**Prompts**) in the skill's order (product-scenes craft.md › Fixed blocks). Write `handoff.md`.
4. The rest needs the takes. If `assets/takes/` holds none yet, the job ends here with `handoff.md`; the same steps run when the user adds them.
5. Judge the takes (step 5 of the skill): a take that invents a detail the product does not have (an extra seam, other edging) is rejected, not retouched.
6. Composite the real detail in PhotoCraft on a master copy of each chosen take (step 6 of the skill): the close-up cut-out over the generated detail, lined up at half opacity or in Difference; the generated detail's remains filled; brightness and the light's direction matched with clipped adjustment layers, never the hue; the take's focus falloff continued on the cut-out's edges.
7. Lay out both sizes from each master; export the JPEGs through LightCraft.
8. Review against **Checks**, fix, write `review.md`.

## Frames

- **C1.** The detail fills about 70 % of the frame; the crop cuts boldly through the product, so the whole object is not seen; behind it a soft, dark, fully blurred background.
- **C2.** The detail in the lower half; above it a calm, blurred stretch of the product's own surface in the same tone.
- The light rakes at a shallow angle across the surface from one side; hard for a structured surface (stitching, grain, knurling), soft for a smooth finish; one Kelvin value for both frames.

## Prompts

- Each at 4:5 and the tool's highest resolution, with enough around the detail that the 1:1 is cut from it.
- Write where the light comes from and how hard it is, never what it reveals: the texture comes from the reference.
- Image 1 is the close-up of the property, Image 2 the whole product for orientation. The avoid block adds the printing line when there is lettering, and "extra stitches, seams or parts that are not in Image 1".

## Craft rules

- One property per frame; two details in one frame cancel each other out.
- The detail is the photo: the prompt names the part and the framing, never its texture.
- The 2000 × 2000 is an extra shop image only when the detail in it is the real photo, composited; otherwise only the carousel size ships.
- No text in the generated pictures.

## Checks

- The detail at 100 % beside the close-up photo: the same stitch, count, grain and edge.
- Nothing the product lacks appears anywhere in the frame.
- At 200 %: no halo where the real detail meets the generated background.
- The hue sampled on the final and on the close-up photo reads the same.
- Every final at its exact pixel size, sRGB JPEG from LightCraft.
