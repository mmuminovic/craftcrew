---
name: Lifestyle — the product where it is really used
category: Product scenes
description: Three lifestyle frames that sell the outcome and the feeling in the buyer's kind of space (in place, in the hand, the wider picture) for feed, Pinterest and newsletter. The first message cuts out the product and writes prompts for your own AI image tool; with your takes, the real product is composited in PhotoCraft and cropped per channel.
skills: product-scenes, brand-kit, social-formats
plan_first: false
generator: true
---
Make three lifestyle frames of `{{PRODUCT}}` by `{{BRAND}}` in the kind of space where `{{AUDIENCE}}` really uses or keeps it, as rich as their own home and no richer or poorer. The scenes come from the user's own AI image tool, from prompts you write into `prompts.md`; in every final the product is the user's real photo, cut out and composited in PhotoCraft over the generated stand-in. Use the product-scenes skill (mode: lifestyle), brand-kit for the colors and logo, and social-formats for the sizes.

## Inputs

- `{{PRODUCT}}` — the product as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{AUDIENCE}}` — the buyer described as a person (how they live, what they own), not as an age bracket; the props come from this (optional; default: from the brand and the product, as ASSUMPTION).
- `{{USE}}` — how and where the product is really used or kept, in one or two sentences (optional; default: from the material).
- `{{SETTING}}` — the room or spot (optional; default: from `{{USE}}`).
- `{{LOOK}}` — time of day, the light's source and the materials of the space (optional; default: daylight through a window on one side, one temperature for room and product, natural materials tuned to the brand palette).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}` — from `brand/` or `brand.json`; never guessed when the brand has them.
- `{{IMAGE_TOOL}}` — the AI image tool and model the user runs the prompts in (optional; default: tool-neutral prompts, with the settings to choose named in `handoff.md`).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — sharp photos of the real product in its true color from several angles: front, three-quarter, top-down if there is one (required).
  - `ref/` — one to three photos of a space or a mood the user likes (optional; described in words, never copied).
  - `brand/` — the logo and `brand.json`.
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the takes the user generates from `prompts.md` (`L1_a.png`, `L2_a.png`, `L3_a.png` …); empty on the first message.

## Deliverables

1. `brief.md` — the filled brief.
2. `{{SLUG}}_cutout_<angle>.psd` and a transparent `.png` for every angle used.
3. `prompts.md` — the product notes, the set's look, and per frame its argument, prompt, attachments and aspect ratio; once judged, the takes and the chosen one with the reason.
4. `handoff.md` — what the user generates: per frame the prompt to paste, the images to attach in order, the aspect ratio and resolution, 2–4 takes, and the file names and folder for them.
5. With the takes: `{{SLUG}}_L1_master.psd`, `_L2_master.psd`, `_L3_master.psd` with the real product composited in, layers kept.
6. Finals per frame (`<nn>` = 01, 02, 03): `{{SLUG}}_lifestyle_instagram-feed_1080x1350_<nn>.jpg`, `{{SLUG}}_lifestyle_pinterest_1000x1500_<nn>.jpg`, `{{SLUG}}_lifestyle_square_1080x1080_<nn>.jpg` — sRGB JPEGs from LightCraft.
7. `{{SLUG}}_lifestyle_contact-sheet.png` — the three frames side by side.
8. `review.md` — the checks below with their results, and a table: frame, take used, why, what you fixed.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice you made, MISSING for every gap. If there is no photo of the real product, stop here and list what is needed: never let a generated, stock or look-alike product stand in for it.
2. Read the product from the photos (product-scenes › Steps, step 2): how a person really holds and uses it, what stays closed. Cut out each angle in PhotoCraft (step 3). Each frame uses an angle there is a real photo of.
3. Choose the props from `{{AUDIENCE}}` and `{{USE}}`: a few things this person owns, signs of recent use, nothing branded.
4. Write the look once, then the three prompts (**Prompts**) in the skill's order (product-scenes craft.md › Fixed blocks). Write `handoff.md`.
5. The rest needs the takes. If `assets/takes/` holds none yet, the job ends here with `handoff.md`; the same steps run when the user adds them.
6. Judge the takes (step 5 of the skill), zoomed on hands, fingers and props; note the chosen ones in `prompts.md`.
7. Composite the real product in PhotoCraft on a master copy of each chosen take (step 6 of the skill): the cut-out over the stand-in, lined up at half opacity or in Difference; the stand-in's remains filled; the room's light direction and temperature matched on the product with clipped adjustment layers, never its own hue; a contact shadow and a cast shadow that falls from the window like the other objects' shadows; where generated fingers overlap the product, mask those fingers back over the cut-out; the take's grain on the product.
8. Make the contact sheet; lay out each size from its master; place the logo on the Pinterest versions; export through LightCraft.
9. Review against **Checks**, fix, write `review.md`.

## Frames

- **L1 — "this is where it belongs".** The product in its place in `{{SETTING}}`, signs of recent use around it, no people; the product on a third, about 30 % of the frame height.
- **L2 — "in the hand".** One hand doing what people really do with the product (reaching, picking it up, passing it on); only a hand and forearm, never a face; the product keeps its state unless the user asks otherwise.
- **L3 — "the wider picture".** The product small in the frame but the brightest or only sharp point; the space and the time of day read at once.

## Prompts

- The look, the same words in all three: `{{LOOK}}`; camera at the eye height of a seated person; a 50 mm look at a wide aperture, the background falling into blur; one light source that belongs to the scene, with its Kelvin.
- Each at 2:3 and the tool's highest resolution, the product in the middle band of the frame so the 4:5 and the 1:1 are cut from it without inventing anything.
- Image 1 is the cut-out of the frame's angle. The avoid block adds the hero/lifestyle line, the printing line, and for L2 the person line; also no labels or brand marks on any prop.

## Craft rules

- Sell the outcome: each frame argues one thing; the three differ in argument, not only in angle.
- The product is the photo: never described in a prompt, its label never spelled out.
- No text in the generated pictures; the only mark is the real logo, small at the bottom of the Pinterest versions.
- No other company's packaging or logo in a frame.
- Each size is laid out from its master, never stretched; resampled once.

## Checks

- Each master's product beside the original photo at the same size: silhouette, label and hue read the same (brightness may follow the room's light).
- At 200 %: hands and fingers (count them, nails, how the product is held), objects melting into each other, fake lettering on props; no halo, nothing of the stand-in left.
- The product's shadow falls the same way as the other objects' shadows.
- On the contact sheet: the same light direction, temperature and camera height in all three.
- Every final at its exact pixel size, sRGB JPEG; each at 360 px wide, where the product is found at once.
- The takes and the original photos are unchanged.
