---
name: Web-shop image set around the real packshot
category: Product scenes
description: Six product-page images in one look: two real packshots on white, a real callout and a real dimensions image, plus a lifestyle and a detail scene. The first message finishes the four real-photo images and writes prompts for the two scenes for your own AI image tool; with your takes, the real product is composited in PhotoCraft.
skills: product-photo, product-scenes, typography, graphic-design
plan_first: false
generator: true
---
Make the product-page image set for `{{PRODUCT}}` by `{{BRAND}}`: six images in page order, so the buyer gets exactly what they see. Images 01, 02, 04 and 06 are the user's real photos, developed and put on white with product-photo in LightCraft and PhotoCraft, with callouts and dimension lines set in FigCraft; images 03 and 05 are scenes from the user's own AI image tool, from prompts you write into `prompts.md`, with the real product (or its real detail) composited in PhotoCraft over the generated stand-in. Use product-photo, product-scenes (modes: lifestyle, close-up), typography and graphic-design.

## Inputs

- `{{PRODUCT}}` — the product as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{SHOP_IMAGE_SIZE}}` — the shop's image size (optional; default: 2000 × 2000).
- `{{BENEFITS}}` — three or four real benefits for image 04, each with its source (from `info.txt`).
- `{{DIMENSIONS}}` — the real measurements for image 06 (from `info.txt`; required for image 06, which is left out without them).
- `{{AUDIENCE}}` — who buys it, for the lifestyle scene (optional; default: from the brand and the product).
- `{{LOOK}}` — the shared look of images 03 and 05: time of day, the light's source, the materials (optional; default: daylight from one side and natural materials tuned to the brand).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; never guessed when the brand has them.
- `{{LANGUAGE}}` — of the text (default: the language of the user's words).
- `{{IMAGE_TOOL}}` — the AI image tool and model the user runs the prompts in (optional; default: tool-neutral prompts, with the settings to choose named in `handoff.md`).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `photos/` — all product photos, RAW or JPEG: front, three-quarter, back, top-down, and a sharp close-up of the detail for image 05 (required: front and three-quarter).
  - `info.txt` — dimensions, material, package contents, benefits, each with its source.
  - `brand/` — `brand.json`, the fonts.
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the takes the user generates from `prompts.md` (`W3_a.png`, `W5_a.png` …); empty on the first message.

## Deliverables

1. `brief.md` — the filled brief.
2. Finished in the first message: `{{SLUG}}_shop_01_main_<w>x<h>.jpg`, `_02_three-quarter_`, `_04_infographic_`, `_06_dimensions_` at `{{SHOP_IMAGE_SIZE}}`, sRGB JPEGs from LightCraft.
3. `{{SLUG}}_cutout_<angle>.psd` and transparent `.png`s; the FigCraft file with images 04 and 06.
4. `prompts.md` — the product notes, the shared look, and the prompts for W3 and W5 with their attachments and aspect ratio; once judged, the takes and the chosen ones with the reason.
5. `handoff.md` — what the user generates: per scene the prompt to paste, the images to attach in order, the aspect ratio and resolution, 2–4 takes, and the file names and folder for them.
6. With the takes: `{{SLUG}}_W3_master.psd` and `{{SLUG}}_W5_master.psd`, then `{{SLUG}}_shop_03_lifestyle_<w>x<h>.jpg` and `_05_detail_`, and both again as `{{SLUG}}_social_<nn>_instagram-feed_1080x1350.jpg`.
7. `{{SLUG}}_shop_contact-sheet.png` — all six side by side.
8. `review.md` — the checks below with their results, and each claim with its source line in `info.txt`.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice you made, MISSING for every gap. If there are no real front and three-quarter photos, stop here and list what is needed: a generated image never replaces a shop photo.
2. Images 01 and 02 with product-photo: develop and match the photos in LightCraft, the background pure white (RGB 255, 255, 255), the product centered at about 85 % of the frame with the same margin on both, no text.
3. Image 04: the real front or three-quarter photo on white with three or four callouts set in FigCraft (**Text**); image 06: the real front photo with dimension lines and `{{DIMENSIONS}}` from `info.txt`.
4. Images 03 and 05: read the product from the photos (product-scenes › Steps, step 2), cut out the angle and the detail in PhotoCraft (step 3), write the shared look once, then the two prompts (**Prompts**) in the skill's order (product-scenes craft.md › Fixed blocks). Write `handoff.md`.
5. The rest needs the takes. If `assets/takes/` holds none yet, the job ends here with images 01, 02, 04, 06 and `handoff.md`; the same steps run when the user adds them.
6. Judge the takes (step 5 of the skill): a scene that shows anything the product does not have is rejected.
7. Composite in PhotoCraft on a master copy of each chosen take (step 6 of the skill): the real cut-out (W3) or the real detail (W5) over the generated one, lined up at half opacity or in Difference; the stand-in's remains filled; the light matched with clipped adjustment layers, never the product's hue; contact and cast shadows from the real silhouette; no halo.
8. Lay out 03 and 05 at the shop size and at 1080 × 1350; export through LightCraft; make the contact sheet.
9. Review against **Checks**, fix, write `review.md`.

## Set

| # | Image | Source | Generated |
|---|---|---|---|
| 01 | main, white, no text | real photo | nothing |
| 02 | three-quarter, the same white and light | real photo | nothing |
| 03 | lifestyle: where it lives, its size read against everyday things | scene W3 + real cut-out | the room and light |
| 04 | `{{BENEFITS}}` as callouts | real photo + FigCraft | nothing |
| 05 | one property up close | scene W5 + real close-up | the background and light |
| 06 | dimensions as lines with the numbers | real photo + FigCraft | nothing |

## Prompts

- W3 and W5 share `{{LOOK}}`, written once and pasted unchanged into both.
- W3 square at the tool's highest resolution, with room around, so the 1080 × 1350 is cut from it; the product at about 45 % of the frame height so its size reads against everyday objects. W5 at 4:5, the detail filling about 65 %.
- W3: Image 1 is the three-quarter cut-out. W5: Image 1 is the close-up, Image 2 the whole product. The avoid block adds the printing line; W3 the lifestyle line and "titles or text on book spines and packaging"; W5 "parts or stitching not visible in Image 1".

## Text

- In `{{BODY_FONT}}`, at least 44 px on 2000 × 2000, in brand colors at 4.5:1 or more against the background; only on 04 and 06.
- Dimension lines 3 px with arrows at both ends; numbers in tabular figures; units as `info.txt` gives them.

## Craft rules

- The buyer gets exactly what they see: 01 and 02 are untouched real photos apart from development and background; no scene changes the shape, color, label or contents.
- The same product color in all six images.
- Benefits and numbers only from `info.txt`, with their sources; nothing on the main image.
- The product is the photo in the scenes: never described in a prompt, its label never spelled out.

## Checks

- On the contact sheet the product's color is the same in all six (sample it against image 01).
- Image 01: the background samples exactly 255, 255, 255; the product's share of the frame measured.
- Every number on 06 and every claim on 04 found in `info.txt`.
- Scene masters beside the original photo at the same size: silhouette, label and hue read the same; no halo.
- Every final at its exact pixel size, sRGB JPEG from LightCraft; the text read at 375 px wide.
