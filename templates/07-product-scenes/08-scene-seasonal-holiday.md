---
name: Seasonal — an occasion, a season, a gift
category: Product scenes
description: Two seasonal frames of the real product for an occasion or season you name: one element carries the occasion, the light matches the season in your market; feed, story and link sizes, with and without the offer. The first message cuts out the product and writes prompts for your own AI image tool; with your takes, it composites in PhotoCraft.
skills: product-scenes, ad-creative, social-formats, typography
plan_first: false
generator: true
---
Make two seasonal frames of `{{PRODUCT}}` by `{{BRAND}}` for `{{OCCASION}}` in `{{MARKET}}`: the occasion shows through one element that carries it, never through every motif at once, and the light is the light of that time of year there. The scenes come from the user's own AI image tool, from prompts you write into `prompts.md`; in every final the product is the user's real photo, cut out and composited in PhotoCraft over the generated stand-in, and any offer text is set in FigCraft. Use the product-scenes skill (mode: seasonal), ad-creative for the headline, typography for the type, and social-formats for sizes and safe zones.

## Inputs

- `{{PRODUCT}}` — the product as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{OCCASION}}` — the occasion or season, in the community's own words (required).
- `{{MARKET}}` — where the frames run; it sets the hemisphere, the season's light and the local customs (required).
- `{{OCCASION_ELEMENT}}` — the one element that carries the occasion (optional; default: chosen from the user's words or `occasion.txt`, an everyday thing of the occasion such as light, food, a table or a plant, never a sacred symbol or script).
- `{{SOFT_SURFACE}}` — something soft the product sinks into a little (optional; default: chosen for the season).
- `{{OFFER}}`, `{{DEADLINE}}`, `{{CTA}}` — only from `offer.txt` (optional; without them the frames are purely atmospheric).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; never guessed when the brand has them.
- `{{LANGUAGE}}` — of the text (default: the language of the user's words).
- `{{IMAGE_TOOL}}` — the AI image tool and model the user runs the prompts in (optional; default: tool-neutral prompts, with the settings to choose named in `handoff.md`).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — sharp photos of the real product in its true color, front and three-quarter (required).
  - `packaging/` — photos of the real gift packaging the user offers (optional; without it, no packaging in a frame).
  - `occasion.txt` — the occasion's dates for this year with the official source, and the terms and greeting the community uses (required when the text names a date or a greeting).
  - `symbols/` — any sacred or cultural symbol, script or text the user wants, as a verified file with its source (optional).
  - `offer.txt` — the real offer, its dates and terms.
  - `brand/` — the logo, `brand.json`, the fonts.
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the takes the user generates from `prompts.md` (`S1_a.png`, `S1w_a.png`, `S2_a.png` …); empty on the first message.

## Deliverables

1. `brief.md` — the filled brief, with the occasion's dates and terms and their sources.
2. `{{SLUG}}_cutout_<angle>.psd` and a transparent `.png` for every angle used.
3. `prompts.md` — the product notes, the look, and per frame its prompt, attachments and aspect ratio; once judged, the takes and the chosen one with the reason.
4. `handoff.md` — what the user generates: per frame the prompt to paste, the images to attach in order, the aspect ratio and resolution, 2–4 takes, and the file names and folder for them.
5. With the takes: `{{SLUG}}_S1_master.psd` (with its wide version) and `{{SLUG}}_S2_master.psd`, layers kept.
6. Finals per frame, each clean (`_clean`) and, when the offer is real, with text (`_text`): `{{SLUG}}_seasonal_instagram-feed_1080x1350_<nn>_<variant>.png`, `{{SLUG}}_seasonal_instagram-story_1080x1920_<nn>_<variant>.png`, and for S1 `{{SLUG}}_seasonal_link_1200x630_01_<variant>.png`.
7. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice you made, MISSING for every gap. If there is no photo of the real product, stop here and list what is needed: never let a generated, stock or look-alike product stand in for it.
2. The occasion: take its dates only from the official source in `occasion.txt` (a date without one is MISSING and stays off the frames); use the community's own terms; find out when it falls in `{{MARKET}}` this year and which season and light that is there (an occasion on a moving calendar can fall in any season; the hemisphere decides summer and winter).
3. Choose `{{OCCASION_ELEMENT}}` and the season's light; shift the brand colors toward the season instead of taking stock holiday colors.
4. Read the product from the photos (product-scenes › Steps, step 2) and cut out each angle in PhotoCraft (step 3).
5. Write the look once, then the prompts (**Prompts**) in the skill's order (product-scenes craft.md › Fixed blocks). Write `handoff.md`.
6. The rest needs the takes. If `assets/takes/` holds none yet, the job ends here with `handoff.md`; the same steps run when the user adds them.
7. Judge the takes (step 5 of the skill): the season's light, no lettering or symbol on any prop; note the chosen ones in `prompts.md`.
8. Composite the real product in PhotoCraft on a master copy of each chosen take (step 6 of the skill): the cut-out over the stand-in, lined up at half opacity or in Difference; the stand-in's remains filled; the season's light matched on the product with clipped adjustment layers, never its hue; a contact shadow where it sinks into the soft surface and a cast shadow from the real silhouette. A symbol from `symbols/` is composited as its verified file, never redrawn.
9. Set the text in FigCraft when the offer is real (**Text**); lay out every size from its master; export.
10. Review against **Checks**, fix, write `review.md`.

## Frames

- **S1 — the occasion.** The product sinking a little into `{{SOFT_SURFACE}}`, the occasion element behind it, out of focus; the product is the brightest point.
- **S2 — the gift moment.** The product beside the real packaging from `packaging/`, or alone; seasonal props never look as if they come with the product.
- Framed loose, with calm background where text may go.

## Prompts

- S1 and S2 at 9:16 (the 4:5 is cut from them); S1w is S1's prompt at 16:9 for the link size, the same look, the product on a third.
- The look, the same words in every prompt: the surface, two or three palette tones, the season's key with its Kelvin value, camera height and lens.
- The theme named outright and its one element; no greeting, script, letters or sacred symbol asked for or allowed in any prompt.
- Image 1 is the cut-out; Image 2 the packaging for S2. The avoid block adds the hero/seasonal line, the printing line and "calligraphy, script or letters on any object".

## Text

- Only with a real offer: a headline of 3–6 words about the occasion in `{{LANGUAGE}}`, then `{{OFFER}}` and its end date `{{DEADLINE}}`, then `{{CTA}}`; in `{{HEADLINE_FONT}}` and `{{BODY_FONT}}`.
- 9:16: inside x 180–900, y 250–1420. No invented seals or badges.

## Craft rules

- One element carries the occasion; the product stays the subject.
- The light belongs to the season in `{{MARKET}}`: winter props under summer light is the first error to catch.
- Occasions and beliefs: the community's own terms, dates only from an official source, no generated sacred text, script or symbol, and no worship used as a prop.
- The product is the photo: never described in a prompt, its label never spelled out.
- Each size is laid out from its master, never stretched; resampled once.

## Checks

- The occasion is recognisable within a second at 360 px wide, and the product is still the subject.
- The light matches the season; every shadow falls away from the key; a contact shadow.
- Each master's product beside the original photo at the same size: silhouette, label and hue read the same.
- At 200 %: no lettering, script or symbol on any prop that did not come from `symbols/`; no halo.
- Every date, offer and term on a final found in `occasion.txt` or `offer.txt`.
- Every final at its exact pixel size; the fonts check comes back empty.
