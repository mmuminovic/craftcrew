---
name: Seasonal campaign, 4 shots, one look, every channel
category: Product scenes
description: A campaign for one occasion or season that looks like one shoot across feed, story, link image and newsletter: four shots, 16 finals and a posting plan, in phases you review. Concepts first; after you pick one, prompts for your own AI image tool; with your takes, the real products are composited in PhotoCraft and the offer set in FigCraft.
skills: product-scenes, ad-creative, social-formats, graphic-design, typography
plan_first: true
generator: true
---
Make a seasonal campaign for `{{OCCASION}}` in `{{MARKET}}` for `{{BRAND}}` with `{{PRODUCTS}}`: four shots in one look, each with its own argument, exported to every channel, with a posting plan. The scenes come from the user's own AI image tool, from prompts you write into `prompts.md`; in every final each product is the user's real photo, cut out and composited in PhotoCraft over the generated stand-in, and all text is set in FigCraft. Use ad-creative for the concepts and headlines, the product-scenes skill (modes: hero, flat lay, close-up, seasonal) for the shots, social-formats for sizes and safe zones, and graphic-design and typography for the text.

## Inputs

- `{{OCCASION}}` — the occasion or season, in the community's own words (required).
- `{{MARKET}}` — where the campaign runs; it sets the hemisphere, the season's light and the local customs (required).
- `{{BRAND}}` — the brand (required).
- `{{PRODUCTS}}` — the products in the campaign; the main one first (required).
- `{{OFFER}}`, `{{OFFER_START}}`, `{{DEADLINE}}` — the real offer, its first and last day, from `offer.txt` (optional; without them the campaign carries no offer, and C4 becomes a closing gift frame).
- `{{CTA}}` — the call to action (optional; default: from the offer).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; never guessed when the brand has them.
- `{{LANGUAGE}}` — of the text (default: the language of the user's words).
- `{{IMAGE_TOOL}}` — the AI image tool and model the user runs the prompts in (optional; default: tool-neutral prompts, with the settings to choose named in `handoff.md`).
- `{{SLUG}}` — the short name every file starts with (default: from the brand and the occasion).
- Material in `{{MATERIAL_FOLDER}}`:
  - `products/` — sharp photos of every product in its true color: front, three-quarter, top-down for the flat lay, and a sharp close-up of the detail for C3 (required).
  - `offer.txt` — the offer, the products it covers, its dates and terms.
  - `occasion.txt` — the occasion's dates for this year with the official source, and the terms and greeting the community uses (required when any text names a date or a greeting).
  - `symbols/` — any sacred or cultural symbol, script or text the user wants, as a verified file with its source (optional).
  - `brand/` — the logo, `brand.json`, the fonts.
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the takes the user generates from `prompts.md` (`C1v_a.png`, `C1w_a.png` … `C4w_d.png`); empty until the prompts phase.

## Deliverables

1. `brief.md` — the filled brief, with the occasion's dates, terms and the offer, each with its source.
2. `concepts.md` — three campaign concepts: the idea, the look in a few lines, the four arguments.
3. `{{SLUG}}_cutout_<product>_<angle>.psd` and transparent `.png`s.
4. `prompts.md` — the product notes, the look written once, and the eight prompts with their attachments and aspect ratios; once judged, the takes and the chosen ones with the reason.
5. `handoff.md` — what the user generates: per prompt the text to paste, the images to attach in order, the aspect ratio and resolution, 2–4 takes, and the file names and folder for them.
6. Four masters `{{SLUG}}_C<n>_master.psd`, each with its vertical and wide take and the real products composited in, layers kept.
7. 16 finals `{{SLUG}}_<channel>_C<n>_<w>x<h>.png`: per shot `instagram-feed_1080x1350`, `instagram-story_1080x1920`, `link_1200x630`, `newsletter-header_600x300`.
8. `{{SLUG}}_contact-sheet.png` of all 16, and `posting-plan.md`: which shot on which channel on which day, from the offer's dates.
9. `review.md` — the checks below with their results.

## Phases

1. **Concepts** — delivers `brief.md` (the occasion's dates and terms from their official source, the offer from `offer.txt`, MISSING for every gap) and `concepts.md` with three concepts written with ad-creative; review: the user picks one concept or asks for changes.
2. **Prompts** — delivers the cut-outs, the chosen concept's look written once in physical terms, `prompts.md` with the eight prompts in the skill's order (product-scenes craft.md › Fixed blocks), and `handoff.md`; review: the user runs the prompts in their own tool and puts the takes in `assets/takes/`.
3. **Takes** — delivers the takes judged (product-scenes › Steps, step 5), a contact sheet of the chosen take per prompt with the rejected ones and why; review: the chosen takes, or a changed prompt the user agrees to.
4. **Composite** — delivers the four masters: each product's real cut-out over its stand-in, lined up at half opacity or in Difference, the stand-in's remains filled, the season's light matched with clipped adjustment layers without shifting a product's hue, contact and cast shadows from the real silhouettes, symbols from `symbols/` composited as their verified files (step 6 of the skill); review: each master beside the original photos, zoomed on every product.
5. **Finals** — delivers the text set in FigCraft, the 16 finals laid out from the masters, the contact sheet, `posting-plan.md` and `review.md`; review: the contact sheet and the posting plan.

## Shots

| Shot | Mode | Argument | Text |
|---|---|---|---|
| C1 announcement | hero | the occasion is coming | headline, `{{OFFER_START}}` |
| C2 gift picks | flat lay | a gift for everyone | headline, `{{OFFER}}` until `{{DEADLINE}}` |
| C3 quality | close-up | why this one | one sentence about quality, from the material |
| C4 last day | seasonal | there is still time | the days left, only when that is the true count to `{{DEADLINE}}` |

- C1: the main product, the occasion's one element behind it, the headline zone on one side.
- C2: three to five products from the offer from above, on a seasonal surface, never covering each other.
- C3: one product detail in the season's light, from a real close-up photo.
- C4: the product in a gift moment, warmer and closer.

## Prompts

- Each shot twice: `C<n>v` at 9:16 (the 4:5 is cut from it) and `C<n>w` at 16:9 (the 1200 × 630 and the 600 × 300 are cut from it), the same composition re-laid for the shape.
- The look, the same words in all eight: the surface, three palette tones, the key's position, size and Kelvin value, the camera height and lens, the grade. The season's light is that of the occasion's date in `{{MARKET}}`.
- No greeting, script, letters or sacred symbol asked for or allowed. The avoid block adds the hero/seasonal line, the printing line, "tags or cards with writing", and for C2 "double shadows".
- Attach each product's cut-out of the shot's angle, named Image 1, Image 2 … in the prompt.

## Text

- Set in FigCraft in `{{HEADLINE_FONT}}` and `{{BODY_FONT}}`, in `{{LANGUAGE}}`; `{{CTA}}` on every shot.
- 9:16: inside x 180–900, y 250–1420. On 600 × 300, the headline only.
- Every date and number exactly as in `offer.txt` and `occasion.txt`.

## Craft rules

- One look across all four shots: the same light direction, temperature, grade and camera height; only the argument changes.
- Occasions and beliefs: the community's own terms, dates only from an official source, no generated sacred text, script or symbol, and no worship used as a prop.
- Every product is the photo: never described in a prompt, its label never spelled out; the brand colors shifted toward the season, never stock holiday colors.
- Each size is laid out from its master, never stretched; resampled once.

## Checks

- The four masters side by side: the same light direction, temperature, grade and camera height.
- Each product beside its original photo at the same size: silhouette, label and hue read the same; no halo; shadows away from the key.
- Every date, percentage and day count found in `offer.txt` or `occasion.txt`.
- All 16 finals at their exact pixel size, each looked at 360 px wide; text inside the safe band on 9:16; the fonts check comes back empty.
- At 200 %: no generated lettering, script or symbol anywhere.
