---
name: Creative shot that breaks the category's look
category: Product scenes
description: One scroll-stopping frame (wrong scale, an impossible place, a transformation) for an ad, launch or poster, built on one true idea about the product. The first message writes three ideas, picks one, cuts out the product and writes the prompt for your own AI image tool; with your take, the real product is composited in PhotoCraft.
skills: product-scenes, ad-creative, graphic-design, social-formats
plan_first: false
generator: true
---
Make one creative frame of `{{PRODUCT}}` by `{{BRAND}}` that breaks how its category is usually shown, built on one idea that is true of the product. The scene comes from the user's own AI image tool, from a prompt you write into `prompts.md`; in every final the product is the user's real photo, cut out and composited in PhotoCraft over the generated stand-in, so the product stays recognisably the real one. Use the product-scenes skill (mode: creative), ad-creative for the idea and the headline it will carry later, graphic-design for the layout, and social-formats for the sizes.

## Inputs

- `{{PRODUCT}}` — the product as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{PRODUCT_TRUTH}}` — what the product is made of, how it works or what it does, the ground the idea grows from; a measured property only with its source (optional; default: from the material).
- `{{CATEGORY}}` — the product's category (optional; default: from the product).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}` — from `brand/` or `brand.json`; never guessed when the brand has them.
- `{{IMAGE_TOOL}}` — the AI image tool and model the user runs the prompt in (optional; default: a tool-neutral prompt, with the settings to choose named in `handoff.md`).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — sharp photos of the real product in its true color, front and three-quarter (required).
  - `proof.txt` — facts behind the idea, each with its source.
  - `brand/` — the logo and `brand.json`.
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the takes the user generates from `prompts.md` (`X1_a.png`, `X1_b.png` …); empty on the first message.

## Deliverables

1. `brief.md` — the filled brief.
2. `{{SLUG}}_cutout_<angle>.psd` and a transparent `.png` for every angle used.
3. `prompts.md` — first, outside the prompt: how `{{CATEGORY}}` is usually shown, three candidate ideas each in one sentence with its source in the product's truth, and which one you picked and why; then the product notes and the prompt with its attachments and aspect ratio; once judged, the takes and the chosen one with the reason.
4. `handoff.md` — what the user generates: the prompt to paste, the images to attach in order, the aspect ratio and resolution, 2–4 takes, and the file names and folder for them; the two ideas not picked, in a line each, so the user can ask for one of them instead.
5. With the takes: `{{SLUG}}_X1_master.psd` with the real product composited in, layers kept.
6. Finals: `{{SLUG}}_creative_instagram-feed_1080x1350_01.png`, `{{SLUG}}_creative_instagram-story_1080x1920_01.png`.
7. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice you made, MISSING for every gap. If there is no photo of the real product, stop here and list what is needed: never let a generated, stock or look-alike product stand in for it.
2. Write how the category is usually shown, then three ideas from `{{PRODUCT_TRUTH}}`. Pick the one that would not work with any other product of the category and is true at the level of the metaphor ("as light as paper" only if it really is light).
3. Read the product from the photos (product-scenes › Steps, step 2) and cut out each angle in PhotoCraft (step 3).
4. Write the prompt (**Prompts**) in the skill's order (product-scenes craft.md › Fixed blocks). Write `handoff.md`.
5. The rest needs the takes. If `assets/takes/` holds none yet, the job ends here with `handoff.md`; the same steps run when the user adds them.
6. Judge the takes (step 5 of the skill): the idea lands at phone size, the product's place and angle match a real photo; note the chosen one in `prompts.md`.
7. Composite the real product in PhotoCraft on a master copy of the take (step 6 of the skill): the cut-out over the stand-in, lined up at half opacity or in Difference; the stand-in's remains filled; the idea's light matched on the product with clipped adjustment layers, never its hue; a contact shadow where it rests, or an offset shadow and none at contact where it floats; the take's grain on the product.
8. Lay out both sizes from the master; export.
9. Review against **Checks**, fix, write `review.md`.

## Frame

- **X1.** One impossible thing, stated as a physical fact ("the product stands on the summit of …, at the scale of a boulder"); never the word "surreal".
- The product recognisable and the most saturated element; props smaller, plainer, less saturated.
- Two or three palette tones with clear contrast between them; the light is part of the idea: each source's color, where the highlights fall, what stays dark.

## Prompts

- Generate at 9:16 and the tool's highest resolution, the idea inside the middle band so the 4:5 is cut from it.
- The idea goes in as a physical description; the reasoning behind it stays in `prompts.md`.
- Image 1 is the cut-out of the frame's angle. The avoid block adds the printing line, and "printed words or patterns" on any surface that could carry them.

## Craft rules

- The idea comes from the product's truth; a claim it implies needs its source in `proof.txt`.
- The headline is set later (ad-creative, graphic-design): headline and image make the meaning together, and the headline never describes the image. No text in the generated picture.
- The product is the photo: never described in a prompt, its label never spelled out.
- No other company's logo, character or product in the frame.

## Checks

- The category test: with another product of the category in its place, the frame stops working.
- The idea lands within a second at 360 px wide.
- The master's product beside the original photo at the same size: silhouette, label and hue read the same; no halo; shadows follow the idea's light.
- Both finals at their exact pixel size.
