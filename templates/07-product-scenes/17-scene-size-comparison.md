---
name: Size comparison — how big it really is
category: Product scenes
description: Answers how big it is: dimension lines on the real photo, plus a scale-exact comparison with a familiar object, best from your own photo. The first message finishes the dimension image; without a real comparison photo it also writes a prompt for your own AI image tool, and with the take the product is scaled into it in PhotoCraft by calculation.
skills: product-scenes, product-photo, typography
plan_first: false
generator: true
---
Make a size comparison for `{{PRODUCT}}` by `{{BRAND}}` from its real measurements, `{{DIMENSIONS}}`. V1 sets dimension lines on the real photo in FigCraft; V2 shows the product beside `{{KNOWN_OBJECT}}`, from the user's own photo when there is one, otherwise in a scene from the user's own AI image tool, from a prompt you write into `prompts.md`, with the real cut-out scaled into it in PhotoCraft. The generator does not know sizes: you calculate the scale. Use product-photo for the real photo on a clean background, the product-scenes skill (mode: infographic) for V2, and typography for the numbers.

## Inputs

- `{{PRODUCT}}` — the product as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{DIMENSIONS}}` — height × width × depth with the unit, from `info.txt` (required).
- `{{MARKET}}` — where it sells; it decides the units (metric, imperial or both) and which familiar object the buyer knows (optional; default: from the user's words).
- `{{KNOWN_OBJECT}}` — an object of standard, known size that the buyer knows, with its exact size and source (optional; default: a standard paper sheet of the market: A4, 21 × 29.7 cm, or US Letter, 8.5 × 11 in). Never a hand: hands differ.
- `{{HEADLINE}}` — for V1 (optional; default: "Actual size" in `{{LANGUAGE}}`).
- `{{BODY_FONT}}` — from `brand/` or `brand.json`; never guessed when the brand has it.
- `{{LANGUAGE}}` — of the text (default: the language of the user's words).
- `{{IMAGE_TOOL}}` — the AI image tool and model the user runs the prompt in (optional; default: a tool-neutral prompt, with the settings to choose named in `handoff.md`).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — the real product straight on, with as little perspective as possible (a long lens from a distance), and from above when it lies flat (required).
  - `info.txt` — the measurements with their source (required).
  - `scale/` — the user's own photo of the product beside an object of known size, both in the same plane (optional, and best: with it, nothing is generated).
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the takes the user generates from `prompts.md` (`V2_a.png`, `V2_b.png` …); empty on the first message.

## Deliverables

1. `brief.md` — the filled brief.
2. Finished in the first message: `{{SLUG}}_scale_dimensions_2000x2000.png` and `{{SLUG}}_scale_dimensions_1080x1350.png` (V1).
3. From `scale/`, in the first message; otherwise with the take: `{{SLUG}}_scale_compare_2000x2000.png` and `{{SLUG}}_scale_compare_1080x1350.png` (V2), and `{{SLUG}}_V2_master.psd`.
4. Only without `scale/`: `prompts.md` with the V2 prompt, its attachment and aspect ratio, and `handoff.md` — the prompt to paste, the image to attach, the aspect ratio and resolution, 2–4 takes, and the file names and folder for them.
5. `scale-check.md` — the known object's measured size in px, the px per cm it gives, the product's height in px, and the height in cm that comes back.
6. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice you made, MISSING for every gap. Without real measurements or a real straight-on photo, stop here and list what is needed.
2. V1: put the straight-on photo on a clean background with product-photo; set the dimension lines and numbers in FigCraft (**V1**); export both sizes.
3. V2 with a `scale/` photo: develop it, set the label, measure the known object, check the product's size against `{{DIMENSIONS}}` (**V2**), export. Nothing is generated; the job ends here.
4. V2 without one: cut out the product in PhotoCraft (product-scenes › Steps, step 3), write the prompt (**Prompts**) in the skill's order (product-scenes craft.md › Fixed blocks), and write `handoff.md`. If `assets/takes/` holds none yet, the job ends here; the next steps run when the user adds them.
5. Judge the takes: the known object complete, flat-on, in the product's plane, its sides in the true ratio (an A4 or Letter sheet 1.414 or 1.294 : 1, within 1 %); otherwise reject.
6. Composite in PhotoCraft on a master copy of the take (step 6 of the skill): measure the known object's long side in px, derive px per cm, scale the real cut-out so its height in px is its real height × px per cm; place it over the stand-in in the same plane; the stand-in's remains filled; the light matched with clipped adjustment layers, never the hue; contact and cast shadows like the object's.
7. Set the V2 label, export both sizes, write `scale-check.md`.
8. Review against **Checks**, fix, write `review.md`.

## V1

- The real photo on a clean background, the product centered with room for the lines.
- Lines 3 px with arrows at both ends; numbers in `{{BODY_FONT}}` at 52 px on 2000 × 2000, tabular figures; the unit after every number, both units when `{{MARKET}}` uses both.
- `{{HEADLINE}}` at the top.

## V2

- The known object and the product in the same plane and the same camera angle, side by side, not overlapping.
- A short label with both measurements, such as the object's name and size and the product's height.
- No "compact", "huge" or similar word without a number.

## Prompts

- Square at the tool's highest resolution; camera straight on (or directly overhead for a flat product), lens parallel to the plane, no perspective distortion at the edges; the known object complete with all its corners, a clear gap to the product; one large soft key, the same short shadow under both; a plain surface.
- Image 1 is the straight-on cut-out. The avoid block adds the printing line, "any writing, lines or marks on the paper", "hands", "rulers with numbers".

## Craft rules

- The user's own comparison photo always beats a generated one.
- Dimension lines never lie: V1 is made in every case.
- Every number comes from `info.txt`; units converted exactly (1 in = 2.54 cm) and rounded once.

## Checks

- `scale-check.md`: the product's height in the image, back in cm, within ±3 % of the real height.
- The known object and the product share one plane and one camera angle; otherwise V2 is dropped and only V1 ships.
- The V2 master's product beside the original photo at the same size: silhouette, label and hue read the same.
- Every number on V1 and V2 found in `info.txt`.
- Every final at its exact pixel size; the numbers read at 375 px wide.
