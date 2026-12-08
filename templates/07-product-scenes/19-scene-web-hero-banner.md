---
name: Web hero banner with a mobile version
category: Product scenes
description: A website or landing-page header that works on desktop and mobile: one wide scene with a calm text zone and a portrait version in the same look, clean and as mockups with text. The first message cuts out the product and writes prompts for your own AI image tool; with your takes, it composites in PhotoCraft and sets the mockups in FigCraft.
skills: product-scenes, graphic-design, typography
plan_first: false
generator: true
---
Make a web hero for `{{BRAND}}` with `{{PRODUCT}}` that works as a wide desktop header and as a portrait mobile header without losing the product, the clean images for the page and mockups with the text. The scenes come from the user's own AI image tool, from prompts you write into `prompts.md`; in every final the product is the user's real photo, cut out and composited in PhotoCraft over the generated stand-in. On the web the text is set in HTML on the page; here it goes only into the mockups, set in FigCraft. Use the product-scenes skill (mode: hero), graphic-design for the layout and typography for the type.

## Inputs

- `{{PRODUCT}}` — the product as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{HEADLINE}}` — at most 8 words; `{{SUBHEADLINE}}` — at most 15 words; `{{CTA}}` — the button (optional; default: written from the material, for the mockups only).
- `{{LOOK}}` — the scene: place, surface, light and time of day (optional; default: a bright, calm setting that suits the product and the brand).
- `{{TEXT_ZONE_TONE}}` — the tone of the text zone in words (optional; default: a tone from the scene that the brand's text color reaches 4.5:1 against without a scrim).
- `{{FILE_BUDGET}}` — the largest file size the page allows for the desktop image (optional; default: 400 KB).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; never guessed when the brand has them.
- `{{LANGUAGE}}` — of the mockup text (default: the language of the user's words).
- `{{IMAGE_TOOL}}` — the AI image tool and model the user runs the prompts in (optional; default: tool-neutral prompts, with the settings to choose named in `handoff.md`).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — a sharp photo of the real product in its true color, three-quarter (required).
  - `layout.png` — a screenshot of the page, to match where the site places the headline (optional).
  - `brand/` — the logo, `brand.json`, the fonts.
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the takes the user generates from `prompts.md` (`W1_a.png`, `W2_a.png` …); empty on the first message.

## Deliverables

1. `brief.md` — the filled brief.
2. `{{SLUG}}_cutout_<angle>.psd` and a transparent `.png`.
3. `prompts.md` — the product notes, the look, and per frame its prompt, attachments and aspect ratio; once judged, the takes and the chosen one with the reason.
4. `handoff.md` — what the user generates: per frame the prompt to paste, the image to attach, the aspect ratio and resolution, 2–4 takes, and the file names and folder for them.
5. With the takes: `{{SLUG}}_W1_master.psd` (desktop) and `{{SLUG}}_W2_master.psd` (mobile), layers kept; the FigCraft file with the mockups.
6. Finals: `{{SLUG}}_webhero_desktop_2560x1000.jpg` and `{{SLUG}}_webhero_desktop_1440x560.jpg` (clean), `{{SLUG}}_webhero_mobile_1080x1350.jpg` (clean), `{{SLUG}}_webhero_desktop_mockup.png` and `{{SLUG}}_webhero_mobile_mockup.png` (with text) — the JPEGs sRGB from LightCraft.
7. `review.md` — the checks below with their results, and each JPEG's file size.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice you made, MISSING for every gap. If there is no photo of the real product, stop here and list what is needed: never let a generated, stock or look-alike product stand in for it.
2. Read the product from the photo (product-scenes › Steps, step 2) and cut it out in PhotoCraft (step 3).
3. Write the look once, then both prompts (**Prompts**) in the skill's order (product-scenes craft.md › Fixed blocks). Write `handoff.md`.
4. The rest needs the takes. If `assets/takes/` holds none yet, the job ends here with `handoff.md`; the same steps run when the user adds them.
5. Judge the takes (step 5 of the skill): the text zone calm and even, the product's angle a real one; note the chosen ones in `prompts.md`.
6. Composite the real product in PhotoCraft on a master copy of each chosen take (step 6 of the skill): the cut-out over the stand-in, lined up at half opacity or in Difference; the stand-in's remains filled; the light matched with clipped adjustment layers, never the hue; contact and cast shadows from the real silhouette; no halo. On W1, extend the canvas sideways to 2.56:1 with content-aware fill across the calm zone.
7. Lay out the sizes (**Composition**); export the clean JPEGs through LightCraft, lowering quality toward 70 at most to reach `{{FILE_BUDGET}}`; set the mockups in FigCraft.
8. Review against **Checks**, fix, write `review.md`.

## Composition

- **Desktop 2560 × 1000 (W1).** The product on the right third, its center near x 1800; the left half is the text zone, a calm continuation of the scene in `{{TEXT_ZONE_TONE}}`. The 1440 × 560 is the same image resampled to 1440 wide (562.5 high) and trimmed to 560 high.
- **Mobile 1080 × 1350 (W2).** The product in the lower half, the text zone in the upper half; the product composited again at mobile size, never scaled down from desktop.
- The text zone matches `layout.png` when there is one.

## Prompts

- W1 at the widest aspect ratio the tool offers (21:9 or 2:1), the scene continuing beyond every edge so it can be extended sideways; W2 at 4:5. Both at the tool's highest resolution.
- The look, the same words in both: `{{LOOK}}`, the key's position and Kelvin value, the camera height and lens; the text zone described as part of the scene, never as empty space.
- Image 1 is the three-quarter cut-out. The avoid block adds the printing line and the hero line.

## Text

- Mockups only, in FigCraft, in `{{LANGUAGE}}`: `{{HEADLINE}}` at 72–88 px in `{{HEADLINE_FONT}}`, `{{SUBHEADLINE}}` at 28–32 px and the `{{CTA}}` button at 20–24 px in `{{BODY_FONT}}`; on mobile, scaled to the same share of the width.

## Craft rules

- The clean versions carry no text: on the page the text is HTML, reads better and can be translated.
- The product never sits behind the text at any width.
- The product is the photo: never described in a prompt, its label never spelled out.
- Resampled once from each master; nothing stretched.

## Checks

- The mockups looked at 1440 and at 375 px wide: the headline reads, the product is clear of the text.
- The headline's contrast against the zone measured: at least 4.5:1 without a scrim, or a note in `review.md` where a scrim was needed.
- Each master's product beside the original photo at the same size: silhouette, label and hue read the same; no halo.
- Every final at its exact pixel size; each JPEG's file size measured against `{{FILE_BUDGET}}`.
