---
name: On-model — worn, held or applied
category: Product scenes
description: Two on-model frames that show size, fit or how the product is worn, held or applied; the person serves the product. The first message cuts out the product and writes prompts for your own AI image tool; with your takes, the real product (or the real color and label on a garment) is composited in PhotoCraft.
skills: product-scenes, brand-kit, social-formats
plan_first: false
generator: true
---
Make two frames in which a person wears, holds or applies `{{PRODUCT}}` by `{{BRAND}}`, to prove `{{PROOF_POINT}}`. The scenes, the person included, come from the user's own AI image tool, from prompts you write into `prompts.md`; the product in every final is the user's: a rigid product is the real cut-out composited over the generated one, a garment keeps the generated shape with its color corrected to the photo and the real label put back, all in PhotoCraft. Use the product-scenes skill (mode: on-model), brand-kit for the colors and logo, and social-formats for the sizes.

## Inputs

- `{{PRODUCT}}` — the product as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{PROOF_POINT}}` — what the frames must prove: the size on the body, the fit, how it sits or how it is applied (required).
- `{{PRODUCT_KIND}}` — rigid (a bottle, glasses, a watch: the real cut-out goes in) or flexible (fabric and anything that bends on a body: the generated shape stays, its color and label are corrected) (optional; default: from the photos).
- `{{MODEL}}` — presentation, age range, build, hair and skin, cast for the buyer (optional; default: from `{{AUDIENCE}}`, as ASSUMPTION).
- `{{AUDIENCE}}` — who buys it (optional; default: from the brand and the product).
- `{{BACKGROUND}}` — a simple background in words (optional; default: a plain wall or space in a tone from the brand palette).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}` — from `brand/` or `brand.json`; never guessed when the brand has them.
- `{{IMAGE_TOOL}}` — the AI image tool and model the user runs the prompts in (optional; default: tool-neutral prompts, with the settings to choose named in `handoff.md`).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — sharp photos of the real product in its true color, from the angles it is seen at on the body (required).
  - `label/` — the logo or label as a flat file, for putting the real label back on fabric (required for a flexible product with a label).
  - `model/` — photos of the user's own model with the signed release (optional; without a release, no real face).
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the takes the user generates from `prompts.md` (`M1_a.png`, `M2_a.png` …); empty on the first message.

## Deliverables

1. `brief.md` — the filled brief.
2. `{{SLUG}}_cutout_<angle>.psd` and a transparent `.png` for every angle used.
3. `prompts.md` — the product notes, the model description, the look, and per frame its prompt, attachments and aspect ratio; once judged, the takes and the chosen one with the reason.
4. `handoff.md` — what the user generates: per frame the prompt to paste, the images to attach in order, the aspect ratio and resolution, 2–4 takes, and the file names and folder for them; and that a generated person must be labelled as AI-generated wherever the platform requires it.
5. With the takes: `{{SLUG}}_M1_master.psd` and `{{SLUG}}_M2_master.psd`, layers kept.
6. Finals per frame (`<nn>` = 01, 02): `{{SLUG}}_onmodel_instagram-feed_1080x1350_<nn>.jpg`, `{{SLUG}}_onmodel_instagram-story_1080x1920_<nn>.jpg`.
7. `review.md` — the checks below with their results, and per frame whether the product's shape is the real photo or generated; a frame with a generated shape is for social only, never a product page.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice you made, MISSING for every gap. If there is no photo of the real product, or no label file for a labelled garment, stop here and list what is needed: never let a generated, stock or look-alike product stand in for it.
2. Read the product from the photos (product-scenes › Steps, step 2) and cut out each angle in PhotoCraft (step 3).
3. Write the model description once; it goes word for word into both prompts. The person is fictional and resembles no known person; with the user's released model, their photos are attached instead.
4. Write the look once, then both prompts (**Prompts**) in the skill's order (product-scenes craft.md › Fixed blocks). Write `handoff.md`.
5. The rest needs the takes. If `assets/takes/` holds none yet, the job ends here with `handoff.md`; the same steps run when the user adds them.
6. Judge the takes (step 5 of the skill), zoomed on face, eyes, teeth, hands and fingers; a changed cut, pocket, seam or strap rejects the take.
7. Composite in PhotoCraft on a master copy of each chosen take (step 6 of the skill and product-scenes modes.md › On-model):
   - rigid: the real cut-out over the generated product, lined up at half opacity or in Difference, the stand-in's remains filled, the fingers that hold it masked back over the cut-out, the light matched with clipped adjustment layers, contact shadows where it touches skin or cloth;
   - flexible: the generated garment's color corrected to the photo with a masked Hue/Saturation sampled from the original, and the real label from `label/` composited and warped to the fold.
8. Lay out both sizes from each master; export.
9. Review against **Checks**, fix, write `review.md`.

## Frames

- **M1 — close.** A crop set by the proof point (shoulder to waist, or wrist and hand for a watch or jewellery); crops fall between joints, never on one; the hand does something real.
- **M2 — wider.** A three-quarter figure in a simple space; the gaze goes out of frame toward the side where text may go.
- A large soft key for skin, visible skin texture, one Kelvin value for both; `{{BACKGROUND}}` behind.

## Prompts

- Each at 9:16 and the tool's highest resolution, with room above the head, so the 4:5 is cut from it.
- The model description and the look, the same words in both prompts.
- Image 1 is the cut-out of the angle seen on the body; Image 2 the label close-up for a garment; the user's model photos after them when released. The avoid block adds the person line and the printing line.

## Craft rules

- The person serves the product: the product is where the light and the sharpest focus fall.
- Generated people are fictional, never presented as customers, users or experts.
- The product is the photo wherever it is rigid; the prompt never describes it or spells out its label.
- No text in the generated pictures.

## Checks

- At 200 %: face, eyes, teeth, hands and the number of fingers; no halo around the product.
- Rigid: the product beside the original photo at the same size, silhouette and label identical; the fingers over it look natural.
- Flexible: the garment's color sampled at three points against the original photo; the label reads exactly as the file; the cut, pockets, seams and straps as in the photo.
- `review.md` says for each frame whether its product shape is real or generated.
- Both finals at their exact pixel size; each at 360 px wide.
