---
name: Infographic — callouts, specs, contents
category: Product scenes
description: Answers what the buyer gets and what it does, for a shop image, carousel or callout ad: the real product with 3–5 real callouts and leader lines set in FigCraft, in 1:1 and 4:5. The first message cuts out the product, lays out the callouts and writes the background prompt for your own AI image tool; with your take, it composites in PhotoCraft.
skills: product-scenes, graphic-design, typography
plan_first: false
generator: true
---
Make an infographic for `{{PRODUCT}}` by `{{BRAND}}`: a calm frame of the product with three to five callouts and thin leader lines to the parts they name. Only the backdrop and light come from the user's own AI image tool, from a prompt you write into `prompts.md`; the product is the user's real photo, composited in PhotoCraft over the generated stand-in, and every word, line and number is set in FigCraft. Use the product-scenes skill (mode: infographic), graphic-design for the layout and typography for the type.

## Inputs

- `{{PRODUCT}}` — the product as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{CALLOUTS}}` — three to five callouts, each at most eight words and the part of the product it names, from `callouts.txt` with the source of every claim (required).
- `{{HEADLINE}}` — 4–6 words (optional; default: written from the callouts).
- `{{BACKGROUND_COLOR}}` — a flat, calm backdrop tone in words (optional; default: a pale neutral that the text reaches 4.5:1 against).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; never guessed when the brand has them.
- `{{LANGUAGE}}` — of the text (default: the language of the user's words).
- `{{IMAGE_TOOL}}` — the AI image tool and model the user runs the prompt in (optional; default: a tool-neutral prompt, with the settings to choose named in `handoff.md`).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — a sharp photo of the real product from an angle where every labelled part is visible at once (required).
  - `callouts.txt` — the callouts, the part each names, and each claim's source (required).
  - `brand/` — `brand.json`, the logo, the fonts.
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the takes the user generates from `prompts.md` (`I1_a.png`, `I1_b.png` …); empty on the first message.

## Deliverables

1. `brief.md` — the filled brief.
2. `{{SLUG}}_cutout_<angle>.psd` and a transparent `.png`.
3. `prompts.md` — the product notes, the prompt with its attachments and aspect ratio; once judged, the takes and the chosen one with the reason.
4. `handoff.md` — what the user generates: the prompt to paste, the image to attach, the aspect ratio and resolution, 2–4 takes, and the file names and folder for them.
5. The FigCraft file with the callout layout for both sizes, laid out on the cut-out from the first message.
6. With the takes: `{{SLUG}}_I1_master.psd` with the real product composited in, layers kept.
7. Finals: `{{SLUG}}_infographic_shop_2000x2000_01.png`, `{{SLUG}}_infographic_instagram-feed_1080x1350_01.png`.
8. `review.md` — the checks below with their results, and each callout with its source.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice you made, MISSING for every gap. If there is no photo showing every labelled part, stop here and list what is needed: never let a generated product stand in for it. A callout whose part you cannot find on the photo, or whose claim has no source, is MISSING and stays off the image.
2. Read the product from the photo (product-scenes › Steps, step 2) and cut it out in PhotoCraft (step 3).
3. Lay out the callouts in FigCraft on the cut-out for both sizes (**Layout**); this fixes where the callout zones must be in the frame.
4. Write the prompt (**Prompts**) in the skill's order (product-scenes craft.md › Fixed blocks). Write `handoff.md`.
5. The rest needs the takes. If `assets/takes/` holds none yet, the job ends here with `handoff.md` and the layout; the same steps run when the user adds them.
6. Judge the takes (step 5 of the skill): an even backdrop, every part visible, no text or lines generated; note the chosen one in `prompts.md`.
7. Composite the real product in PhotoCraft on a master copy of the take (step 6 of the skill): the cut-out over the stand-in, lined up at half opacity or in Difference; the stand-in's remains filled; the light matched with clipped adjustment layers, never the hue; a short soft contact shadow.
8. Place the master under the FigCraft layout, adjust the lines to the composited product, export both sizes.
9. Review against **Checks**, fix, write `review.md`.

## Frame

- **I1.** The product in the center at 50–60 % of the frame, three-quarter from about 20° above so every labelled part shows; to its left and right, zones of the backdrop tone for the callouts; a calm band across the top for the headline; the backdrop in `{{BACKGROUND_COLOR}}`.
- A broad soft key, a soft fill, everything sharp front to back, neutral color.

## Prompts

- Generate square at the tool's highest resolution, with backdrop above and below, so the 4:5 is laid out from it without inventing anything.
- The callout zones described as calm areas of the backdrop, never as empty space; no props.
- Image 1 is the cut-out. The avoid block adds the printing line and "any text, numbers, arrows, icons or lines in the image".

## Layout

- `{{HEADLINE}}` at the top: `{{HEADLINE_FONT}}` Bold, 120 px on 2000 × 2000, 96 px on 1080 × 1350.
- The callouts from `{{CALLOUTS}}`, alternating left and right, equally spaced, one style, in `{{BODY_FONT}}`: 44–52 px on 2000 × 2000, 36–40 px on 1080 × 1350.
- Leader lines 3 px, one weight and one end style (a small dot on the part), short, angled to the product's edges, crossing nothing.
- The logo small at the bottom. No invented seals, certificates or badges.

## Craft rules

- A callout points only at a part you know it names; no callout repeats what is printed on the product.
- Every claim is the brand's, from `callouts.txt` with its source; health, cosmetic, food, finance and children's claims only as the material states them, and no promise of results.
- The product is the photo; the generated part is only the backdrop and light.

## Checks

- Every callout points exactly at the part it names; no line crosses the label, another line or a callout.
- The text reads at 375 px wide; the fonts check (`type.fonts`, or FigCraft's missing fonts) comes back empty; the text's contrast measured at 4.5:1 or more.
- The master's product beside the original photo at the same size: silhouette, label and hue read the same; no halo.
- Every callout's claim found in `callouts.txt` with a source.
- Both finals at their exact pixel size.
