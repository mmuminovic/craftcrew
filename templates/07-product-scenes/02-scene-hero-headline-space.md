---
name: Campaign hero shot with room for the headline
category: Product scenes
description: One hero image that carries a campaign (banner, ad, header, poster): a low-angle shot of the real product with a planned headline zone, in 4:5, 9:16 and 16:9, with and without text. The first message cuts out the product, drafts the headline and writes prompts for your own AI image tool; with your takes, it composites in PhotoCraft and sets text in FigCraft.
skills: product-scenes, ad-creative, graphic-design, typography, social-formats
plan_first: false
generator: true
---
Make one campaign hero for `{{PRODUCT}}` by `{{BRAND}}` that works as a feed post (4:5), a story (9:16) and a wide banner (16:9), each with a calm zone planned for the headline. The scene comes from the user's own AI image tool, from prompts you write into `prompts.md`; in every final the product is the user's real photo, cut out and composited in PhotoCraft over the generated stand-in, and the headline, support line, logo and CTA are set afterwards in FigCraft. Use the product-scenes skill (mode: hero), ad-creative for the headline, graphic-design and typography for the layout and type, and social-formats for sizes and safe zones.

## Inputs

- `{{PRODUCT}}` — the product as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{KEY_MESSAGE}}` — the campaign's one claim; it decides the angle and the light but never goes into a prompt (optional; default: the product's main benefit from the material).
- `{{HEADLINE}}` — 3–8 words (optional; default: five candidates written with ad-creative from the key message, the strongest used, the others listed in `brief.md`).
- `{{SUPPORT_LINE}}` — up to 12 words (optional; default: written from the material).
- `{{CTA}}` — for the ad versions only (optional; default: none).
- `{{SURFACE}}` — what the product stands on (optional; default: chosen to suit the product's material and the brand).
- `{{TEXT_ZONE_TONE}}` — the tone of the headline zone in words (optional; default: a deep or a pale tone from the brand palette that the headline color reaches 4.5:1 against).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; never guessed when the brand has them.
- `{{LANGUAGE}}` — of the text (default: the language of the user's words).
- `{{IMAGE_TOOL}}` — the AI image tool and model the user runs the prompts in (optional; default: tool-neutral prompts, with the settings to choose named in `handoff.md`).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — sharp photos of the real product in its true color, three-quarter and front, and the label up close if there is one (required).
  - `brand/` — the logo, `brand.json`, the fonts (.ttf/.otf).
  - `proof.txt` — the facts the text may state, each with its source.
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the takes the user generates from `prompts.md` (`H1_a.png`, `H2_a.png` …); empty on the first message.

## Deliverables

1. `brief.md` — the filled brief, with the headline candidates.
2. `{{SLUG}}_cutout_<angle>.psd` and a transparent `.png` for every angle used.
3. `prompts.md` — the product notes, the look, and per frame its prompt, attachments and aspect ratio; once judged, the takes and the chosen one with the reason.
4. `handoff.md` — what the user generates: per frame the prompt to paste, the images to attach in order, the aspect ratio and resolution, 2–4 takes, and the file names and folder for them.
5. With the takes: `{{SLUG}}_H1_master.psd` and `{{SLUG}}_H2_master.psd` with the real product composited in, layers kept; the FigCraft file with the text layouts.
6. Finals, each clean (`_clean`) and with text (`_text`): `{{SLUG}}_hero_instagram-feed_1080x1350_<variant>.png`, `{{SLUG}}_hero_instagram-story_1080x1920_<variant>.png`, `{{SLUG}}_hero_web-banner_1920x1080_<variant>.jpg`; with `{{CTA}}`, an `_ad` variant of each.
7. `review.md` — the checks below with their results, the two review rounds at phone size and what changed.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice you made, MISSING for every gap. If there is no photo of the real product, stop here and list what is needed: never let a generated, stock or look-alike product stand in for it.
2. Write the headline candidates with ad-creative if `{{HEADLINE}}` is not given; facts only from `proof.txt`.
3. Read the product from the photos (product-scenes › Steps, step 2) and cut out each angle in PhotoCraft (step 3). Each frame uses an angle there is a real photo of.
4. Write the look once, then both prompts (**Prompts**) in the skill's order (product-scenes craft.md › Fixed blocks). Write `handoff.md`.
5. The rest needs the takes. If `assets/takes/` holds none yet, the job ends here with `handoff.md`; the same steps run when the user adds them.
6. Judge the takes (step 5 of the skill) and note the chosen ones in `prompts.md`.
7. Composite the real product in PhotoCraft on a master copy of each chosen take (step 6 of the skill): the cut-out over the stand-in, lined up at half opacity or in Difference; the stand-in's remains filled; the light matched with clipped adjustment layers so the product stays the brightest value, never shifting its hue; contact and cast shadows from the real silhouette; no halo; the take's grain on the product.
8. Lay out the three sizes: 16:9 from H1, 9:16 and 4:5 from H2. Set the text in FigCraft (**Text**) and export clean and text versions; JPEG through LightCraft.
9. Review every size at phone size, fix, review again; write `review.md`.

## Frames

- **H1 — wide (16:9).** Camera low, just below the product's middle, looking slightly up; the product on the right third, about 55 % of the frame height; the left 40 % is the headline zone.
- **H2 — tall (9:16).** The same look and camera height; the product in the lower half, inside the band x 180–900; the upper part, from y 250 down to the product, is the headline zone. The 4:5 is cut from it.
- One or two props at most, smaller and quieter than the product, tied to it by color or texture; one nearer the camera, out of focus.
- The light graded: brightest on the product, falling off toward every edge.

## Prompts

- The look, the same words in both: `{{SURFACE}}`; a far, defocused wall in `{{TEXT_ZONE_TONE}}`; the key a medium soft source from the upper side opposite the headline zone, slightly behind the product; a dim bounce on the shadow side; a narrow rim that separates the product's edge from the wall; one Kelvin value for the whole scene, chosen for the mood of the key message.
- The headline zone described as part of the scene ("the left 40 % of the frame is soft, out-of-focus wall in …"), never as empty space.
- Generate at the tool's highest resolution with background continuing beyond every edge.
- Image 1 is the three-quarter cut-out. The avoid block adds the printing line and the hero line.

## Text

- Set in FigCraft, fonts from typography; nothing generated.
- On 1080 × 1350: headline in `{{HEADLINE_FONT}}` at 110–140 px, left-aligned, 2–3 lines; `{{SUPPORT_LINE}}` in `{{BODY_FONT}}`; nothing below 28 px. Scale the other sizes to the same share of the frame height.
- A small logo bottom left; `{{CTA}}` only in the `_ad` variants.
- 9:16: text, logo and CTA inside x 180–900, y 250–1420.

## Craft rules

- One idea: the key message picks the angle and the light; the headline and the image make the meaning together.
- The product is the photo: never described in a prompt, its label never spelled out.
- The headline zone is the same region relative to the product in every size; the text never runs over the product.
- Each size is laid out from its master, never stretched; resampled once.

## Checks

- Each master's product beside the original photo at the same size: silhouette, color and label read the same.
- At 200 % along every edge: no halo, nothing of the stand-in left; a contact shadow; shadows fall away from the key.
- Every size at 375 px wide: the headline reads and the product is the first thing seen.
- The headline in grayscale against its zone, and its contrast measured: at least 4.5:1.
- The fonts check (`type.fonts`, or FigCraft's missing fonts) comes back empty.
- Every final at its exact pixel size; text inside the safe band on 9:16.
- Every fact in the text found in `proof.txt`.
