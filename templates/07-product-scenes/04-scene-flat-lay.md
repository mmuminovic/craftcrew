---
name: Flat lay — everything on one surface, from above
category: Product scenes
description: The real product with what it goes with, shot from above for Instagram and Pinterest, in a diagonal and a knolling variant with room for a headline. The first message cuts out the top-down photo and writes prompts for your own AI image tool; with your takes, the real product is composited in PhotoCraft and the headline set in FigCraft.
skills: product-scenes, graphic-design, typography, social-formats
plan_first: false
generator: true
---
Make a flat lay of `{{PRODUCT}}` by `{{BRAND}}`, seen exactly from above, with props that tell `{{PROP_STORY}}`, in two variants: a diagonal composition and a knolling grid. The scenes come from the user's own AI image tool, from prompts you write into `prompts.md`; in every final the product is the user's real top-down photo, cut out and composited in PhotoCraft over the generated stand-in, and the headline is set in FigCraft. Use the product-scenes skill (mode: flat lay), graphic-design and typography for the text, and social-formats for the sizes.

## Inputs

- `{{PRODUCT}}` — the product as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{PROP_STORY}}` — what the props say together: what it is made of, the routine it belongs to, what comes with it (optional; default: from the material).
- `{{SURFACE}}` — the surface that is the whole background (optional; default: a natural material that suits the product and contrasts with its value).
- `{{HEADLINE}}` — 3–6 words (optional; default: written from the key benefit in the material; none if there is nothing to say).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}` — from `brand/` or `brand.json`; never guessed when the brand has them.
- `{{LANGUAGE}}` — of the headline (default: the language of the user's words).
- `{{IMAGE_TOOL}}` — the AI image tool and model the user runs the prompts in (optional; default: tool-neutral prompts, with the settings to choose named in `handoff.md`).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — a photo of the product taken exactly from above, lens parallel to the surface (required: a front photo cannot be laid flat).
  - `props.txt` — real objects the buyer owns, or the real contents of the box for knolling (optional).
  - `brand/` — the logo, `brand.json`, the fonts.
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the takes the user generates from `prompts.md` (`FL1_a.png`, `FL2_a.png` …); empty on the first message.

## Deliverables

1. `brief.md` — the filled brief.
2. `{{SLUG}}_cutout_top.psd` and a transparent `.png`.
3. `prompts.md` — the product notes, the look, and per variant its prompt, attachments and aspect ratio; once judged, the takes and the chosen one with the reason.
4. `handoff.md` — what the user generates: per variant the prompt to paste, the image to attach, the aspect ratio and resolution, 2–4 takes, and the file names and folder for them.
5. With the takes: `{{SLUG}}_FL1_master.psd` and `{{SLUG}}_FL2_master.psd` with the real product composited in, layers kept.
6. Finals per variant (`<nn>` = 01 diagonal, 02 knolling): `{{SLUG}}_flatlay_instagram-feed_1080x1350_<nn>.png`, `{{SLUG}}_flatlay_square_1080x1080_<nn>.png`, `{{SLUG}}_flatlay_pinterest_1000x1500_<nn>.png`.
7. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice you made, MISSING for every gap. If there is no top-down photo of the real product, stop here and list it with how to take it (phone held flat above the product at about arm's height, daylight from one side, no flash); never lay a front photo flat or let a generated product stand in.
2. Read the product from the photo (product-scenes › Steps, step 2) and cut it out in PhotoCraft (step 3).
3. Pick the props for `{{PROP_STORY}}`: an odd number (5 or 7), one owner's things, nothing branded; for knolling, only the real contents when the frame claims "what's in the box".
4. Write the look once, then both prompts (**Prompts**) in the skill's order (product-scenes craft.md › Fixed blocks). Write `handoff.md`.
5. The rest needs the takes. If `assets/takes/` holds none yet, the job ends here with `handoff.md`; the same steps run when the user adds them.
6. Judge the takes (step 5 of the skill): every object seen flat-on, shadows one way; note the chosen ones in `prompts.md`.
7. Composite the real product in PhotoCraft on a master copy of each chosen take (step 6 of the skill): the top-down cut-out over the stand-in, lined up at half opacity or in Difference; the stand-in's remains filled; the light matched with clipped adjustment layers, never the product's hue; a contact shadow and a cast shadow of the same direction, length and softness as the props'.
8. Set the headline in FigCraft (**Text**); lay out each size from its master; export.
9. Review against **Checks**, fix, write `review.md`.

## Composition

- **FL1 — diagonal.** The product off center on a third, the largest or brightest object; the props along a diagonal, overlapping each other but never the product.
- **FL2 — knolling.** The same objects squared to the frame in a grid with equal gaps.
- A third to two thirds of the surface left free; the upper third stays calm surface for the headline.
- One light source raking from one side, all shadows the same way, medium-soft; everything sharp edge to edge.

## Prompts

- The look, the same words in both: `{{SURFACE}}` filling the frame; the key from one side at a low angle, with its Kelvin; the camera directly overhead, far enough back that edge objects are seen flat-on.
- Each at 2:3 and the tool's highest resolution, the composition inside the middle band so the 4:5 and 1:1 are cut from it.
- Image 1 is the top-down cut-out. The avoid block adds the printing line, "double shadows" and "any object seen from the side".

## Text

- `{{HEADLINE}}` in `{{HEADLINE_FONT}}` in the upper third, 96–120 px on 1080 × 1350, in a palette color that reaches at least 4.5:1 against the surface; the logo bottom right. Nothing generated.

## Craft rules

- The product is the photo: never described in a prompt, its label never spelled out.
- Props tell one story and belong to one owner; none hides the product or carries a brand.
- No text in the generated pictures.
- Each size is laid out from its master, never stretched; resampled once.

## Checks

- The cut-out's perspective is "from above" like every prop: no side visible that the others don't show.
- All shadows in the same direction and of similar length; a contact shadow under the product.
- Each master's product beside the original photo at the same size: silhouette, label and hue read the same.
- At 200 %: no halo, nothing of the stand-in left, no fake lettering on props.
- The headline's contrast measured (at least 4.5:1); the fonts check comes back empty; text read at 360 px wide.
- Every final at its exact pixel size.
