---
name: Bundle and gift set — several products, one story
category: Product scenes
description: A bundle, gift box or collection: a knolling contents frame, a gift hero and an optional opening frame, with the products at their exact relative sizes. The first message cuts out every product and writes prompts for your own AI image tool; with your takes, the real products and box are composited to scale in PhotoCraft.
skills: product-scenes, product-photo, graphic-design, typography
plan_first: false
generator: true
---
Make a set for the bundle `{{BUNDLE_NAME}}` by `{{BRAND}}`, which contains exactly `{{BUNDLE_CONTENTS}}`, no more and no less. The scenes come from the user's own AI image tool, from prompts you write into `prompts.md`; in every final each product and the box are the user's real photos, cut out and composited in PhotoCraft over the generated stand-ins, scaled to their real measurements, and every word is set in FigCraft. Use the product-scenes skill (modes: flat lay, hero, lifestyle), product-photo for photos that need matching, graphic-design for the layout and typography for the type.

## Inputs

- `{{BUNDLE_NAME}}` — the bundle's name (required).
- `{{BRAND}}` — the brand (required).
- `{{BUNDLE_CONTENTS}}` — every item in the bundle (required).
- `{{PRICE}}` — the bundle price, only from the material (optional).
- `{{SAVINGS}}` — the difference between the sum of the single prices and the bundle price, only when all those prices are in the material; shown with the sum in `brief.md` (optional).
- `{{SURFACE}}` — the knolling surface (optional; default: a calm material that suits the products).
- `{{CTA}}` — the call to action (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; never guessed when the brand has them.
- `{{LANGUAGE}}` — of the text (default: the language of the user's words).
- `{{IMAGE_TOOL}}` — the AI image tool and model the user runs the prompts in (optional; default: tool-neutral prompts, with the settings to choose named in `handoff.md`).
- `{{SLUG}}` — the short name every file starts with (default: from the bundle's name).
- Material in `{{MATERIAL_FOLDER}}`:
  - `products/` — a real photo of every item, front and top-down, in similar light (required).
  - `sizes.txt` — each item's real height and width, and its single price if the savings are shown (required for the scale).
  - `box/` — photos of the real gift box, closed, and open from above (optional; without them no box appears).
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the takes the user generates from `prompts.md` (`B1_a.png`, `B2_a.png`, `B3_a.png` …); empty on the first message.

## Deliverables

1. `brief.md` — the filled brief, with the savings calculation when shown.
2. `{{SLUG}}_cutout_<item>_<angle>.psd` and transparent `.png`s for every item and the box.
3. `prompts.md` — the product notes, the set's look, and per frame its prompt, attachments and aspect ratio; once judged, the takes and the chosen ones with the reason.
4. `handoff.md` — what the user generates: per frame the prompt to paste, the images to attach in order, the aspect ratio and resolution, 2–4 takes, and the file names and folder for them.
5. With the takes: `{{SLUG}}_B<n>_master.psd`, layers kept.
6. Finals per frame: `{{SLUG}}_bundle_B<n>_shop_2000x2000.png`, `_instagram-feed_1080x1350.png`, `_instagram-story_1080x1920.png`.
7. `scale-check.md` — per item: real height, height in px in B1, the px per cm it gives; all within ±3 % of one value.
8. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice you made, MISSING for every gap. If an item has no real photo or no measurements, stop here and list what is needed: never let a generated or look-alike item, box, ribbon or card stand in.
2. Match the items' photos with product-photo if their light differs; read each item (product-scenes › Steps, step 2) and cut out every item and the box in PhotoCraft (step 3).
3. Fix the scale: one px per cm for the whole of B1, taken from the largest item, and each item's height in px from `sizes.txt`.
4. Write the set's look once, then the prompts (**Prompts**) in the skill's order (product-scenes craft.md › Fixed blocks); B3 only with a real photo of the open box from above. Write `handoff.md`.
5. The rest needs the takes. If `assets/takes/` holds none yet, the job ends here with `handoff.md`; the same steps run when the user adds them.
6. Judge the takes (step 5 of the skill); note the chosen ones in `prompts.md`.
7. Composite in PhotoCraft on a master copy of each chosen take (step 6 of the skill): each item's real cut-out over its stand-in, scaled to its height in px (B1) or kept in true proportion to the others (B2, B3); the stand-ins' remains filled; the light matched with clipped adjustment layers, never an item's hue; contact and cast shadows from each real silhouette; the box from `box/`.
8. Set the text in FigCraft (**Text**); lay out every size from its master; export; write `scale-check.md`.
9. Review against **Checks**, fix, write `review.md`.

## Frames

- **B1 — contents (knolling).** Every item laid out in a grid from above with equal gaps, on `{{SURFACE}}`, the real box beside them if there is one; for the shop and "what's inside".
- **B2 — the gift (hero).** The closed real box with the items in front, soft fabric, one warm light; a headline zone at the top. Without a box, the items grouped as a gift on the fabric.
- **B3 — opening (lifestyle).** Hands holding the open real box with the items inside; only with the real open-box photo.

## Prompts

- B1 square, B2 and B3 at 9:16 (the 4:5 and 1:1 cut from them), each at the tool's highest resolution with room around.
- The look, the same words in all three: the key's position, size and Kelvin value, the palette, the camera lens.
- B1 asks for the surface and the light, with stand-ins placed in the grid only to give the shadows; the real items replace them at the calculated scale.
- Name every attached image in the prompt (Image 1 the box, Image 2 … the items). The avoid block adds the printing line, "extra objects, boxes, ribbons or cards", "ribbons, tags or cards with writing", and for B3 the person line.

## Text

- B1: `{{BUNDLE_NAME}}` as the headline and a small label of 2–4 words beside each item.
- B2: a headline of 3–6 words, `{{PRICE}}`, and the savings line only when `{{SAVINGS}}` is calculated from real prices; `{{CTA}}`.
- 9:16: inside x 180–900, y 250–1420.

## Craft rules

- Exactly the bundle's contents in every frame: nothing added, nothing missing.
- Relative sizes are real: the generator does not know sizes, you calculate them.
- No generated box, ribbon with writing or greeting card; a box appears only from a real photo.
- Every item is the photo: never described in a prompt, its label never spelled out.

## Checks

- `scale-check.md`: every item's px per cm within ±3 % of the set's value.
- Every item of `{{BUNDLE_CONTENTS}}` in B1, and nothing else.
- Each item beside its original photo at the same size: silhouette, label and hue read the same; no halo; a contact shadow under each.
- The savings, when shown, equal the sum of the single prices minus the bundle price.
- Every final at its exact pixel size, each looked at 360 px wide; the fonts check comes back empty.
