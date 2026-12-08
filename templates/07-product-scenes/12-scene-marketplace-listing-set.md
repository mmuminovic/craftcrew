---
name: Marketplace listing set (7 images)
category: Product scenes
description: All seven images of a marketplace listing to the platform's image rules: a real white main image, benefits, in use, dimensions, what's in the box, a detail and how to use it. The first message finishes the real-photo images and writes prompts for the scenes for your own AI image tool; with your takes, the product is composited in PhotoCraft.
skills: product-photo, product-scenes, typography, graphic-design
plan_first: false
generator: true
---
Make the seven listing images for `{{PRODUCT}}` by `{{BRAND}}` on `{{PLATFORM}}`, each built to the platform's image rules. The main, benefits, dimensions and contents images are the user's real photos, developed with product-photo, with text and lines set in FigCraft; the in-use, detail and how-to scenes come from the user's own AI image tool, from prompts you write into `prompts.md`, with the real product composited in PhotoCraft over the generated stand-in. Use product-photo, product-scenes (modes: lifestyle, close-up, infographic), typography and graphic-design.

## Inputs

- `{{PRODUCT}}` — the product as it is called on the listing (required).
- `{{BRAND}}` — the brand (required).
- `{{PLATFORM}}` — the marketplace (required).
- `{{PLATFORM_RULES}}` — the platform's image rules: main image, text on images, minimum and maximum size, file size, from `platform-rules.txt` or a link the user gives (optional; default: the strict defaults under **Format**, as ASSUMPTION).
- `{{BENEFITS}}` — four real benefits, at most six words each, with their sources (from `info.txt`).
- `{{DIMENSIONS}}` — the real measurements and weight (from `info.txt`; required for image 4, which is left out without them).
- `{{AUDIENCE}}` — who it is for (optional; default: from `info.txt`).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; never guessed when the brand has them.
- `{{LANGUAGE}}` — of the text (default: the listing's language).
- `{{IMAGE_TOOL}}` — the AI image tool and model the user runs the prompts in (optional; default: tool-neutral prompts, with the settings to choose named in `handoff.md`).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `photos/` — real photos: front, three-quarter, back, the package contents spread out from above, a sharp close-up of one quality detail (required: front and contents).
  - `info.txt` — dimensions, weight, material, package contents, benefits, who it is for, each with its source.
  - `brand/` — the fonts and colors.
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the takes the user generates from `prompts.md` (`P3_a.png`, `P6_a.png`, `P7_a.png` …); empty on the first message.

## Deliverables

1. `brief.md` — the filled brief, with the platform rules applied and their source.
2. Finished in the first message: `{{SLUG}}_listing_01_main_2000x2000.jpg`, `_02_benefits_`, `_04_dimensions_`, `_05_in-the-box_`, sRGB JPEGs from LightCraft.
3. `{{SLUG}}_cutout_<angle>.psd` and transparent `.png`s; the FigCraft file with images 2, 4, 5 and 7.
4. `prompts.md` — the product notes, the shared look, and the prompts for P3, P6 and P7 with their attachments and aspect ratio; once judged, the takes and the chosen ones with the reason.
5. `handoff.md` — what the user generates: per scene the prompt to paste, the images to attach in order, the aspect ratio and resolution, 2–4 takes, and the file names and folder for them.
6. With the takes: `{{SLUG}}_P3_master.psd`, `_P6_master.psd`, `_P7_master.psd`, then `{{SLUG}}_listing_03_in-use_2000x2000.jpg`, `_06_detail_`, `_07_how-to_`.
7. `listing-notes.md` — what is on each image, every claim, and the line of `info.txt` it comes from.
8. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice you made, MISSING for every gap. If there are no real front and contents photos, stop here and list what is needed: the main image and the contents are never generated.
2. Image 1 with product-photo: the real front photo, pure white background (RGB 255, 255, 255), the product at about 85 % of the frame, no text, props, logo or generated element.
3. Images 2, 4 and 5 on real photos, laid out in FigCraft (**Images**, **Format**).
4. Images 3, 6 and 7: read the product from the photos (product-scenes › Steps, step 2), cut out the angles and the detail in PhotoCraft (step 3), write the shared look once, then the prompts (**Prompts**) in the skill's order (product-scenes craft.md › Fixed blocks). Write `handoff.md`.
5. The rest needs the takes. If `assets/takes/` holds none yet, the job ends here with images 1, 2, 4, 5 and `handoff.md`; the same steps run when the user adds them.
6. Judge the takes (step 5 of the skill), zoomed on hands; note the chosen ones in `prompts.md`.
7. Composite in PhotoCraft on a master copy of each chosen take (step 6 of the skill): the real cut-out or detail over the generated one, lined up at half opacity or in Difference; the stand-in's remains filled; the light matched with clipped adjustment layers, never the product's hue; fingers masked back over the cut-out; contact and cast shadows from the real silhouette; no halo.
8. Set the text on 7; export 3, 6 and 7 through LightCraft; write `listing-notes.md`.
9. Review against **Checks**, fix, write `review.md`.

## Images

1. **Main** — real photo on white (above).
2. **Benefits** — the real photo with four callouts from `{{BENEFITS}}`.
3. **In use** — scene P3: a hand using the product in its ordinary way for `{{AUDIENCE}}`; the product keeps its state.
4. **Dimensions** — the real front photo with dimension lines and `{{DIMENSIONS}}` from `info.txt`. A familiar object for scale only when its size is known and the scale is calculated: measure the object in pixels, derive px per cm, and scale the cut-out to its real measurements.
5. **What's in the box** — the real contents photo from above, every part labelled; only the real contents.
6. **Detail** — scene P6: one quality property up close, the real close-up composited.
7. **How to use** — scene P7: three steps as three panels from one scene, or one in-use frame with a short line of text.

## Prompts

- P3, P6 and P7 share one look, written once and pasted unchanged; bright, even light that stays clean at thumbnail size.
- Each square at the tool's highest resolution with room around the product.
- Image 1 is the cut-out of the frame's angle (P6: the close-up, Image 2 the whole product). The avoid block adds the printing line, the person line for a hand, and "writing on notebooks, screens or packaging".

## Format

- Unless `{{PLATFORM_RULES}}` says otherwise: 2000 × 2000, sRGB, JPEG at about quality 85 from LightCraft, under 10 MB each.
- Text only on 2, 4, 5 and 7: headline in `{{HEADLINE_FONT}}` at 110 px, callouts in `{{BODY_FONT}}` at 56–64 px, nothing under 44 px; the same 120 px margin and line style on every image with callouts.
- No "best seller", "#1", stars, ratings or seals the platform or the brand has not actually been awarded.

## Craft rules

- The buyer gets exactly what they see: no image changes the product's shape, color, label or contents.
- The callouts answer what buyers ask, in their words, from `info.txt`.
- The product is the photo in the scenes: never described in a prompt, its label never spelled out.

## Checks

- All seven shrunk to 160 px wide: the main image reads clearly; at 500 px the callouts on 2 and 4 still read.
- Image 1: the background samples exactly 255, 255, 255; nothing but the product.
- The product's color the same on all seven (sampled against image 1).
- Every claim and number found in `info.txt`, as listed in `listing-notes.md`.
- Every file at 2000 × 2000 and under the size limit, sRGB.
- Scene masters beside the original photo: silhouette, label and hue read the same; no halo.
