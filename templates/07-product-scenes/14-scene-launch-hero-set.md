---
name: Launch set — teaser, reveal, hero, available now
category: Product scenes
description: Four launch posts that build tension and reveal a new product: a real silhouette, a detail, the hero on launch day and the product in life, in 4:5 and 9:16 with captions. The first message cuts out the product and writes prompts for your own AI image tool; with your takes, it composites in PhotoCraft and sets the text in FigCraft.
skills: product-scenes, ad-creative, social-formats, typography
plan_first: false
generator: true
---
Make a launch set for the new product `{{PRODUCT}}` by `{{BRAND}}`, launching on `{{LAUNCH_DATE}}`: four frames posted in order, one set whose light grows from a rim to full light. The scenes come from the user's own AI image tool, from prompts you write into `prompts.md`; in every final the product is the user's real photo, cut out and composited in PhotoCraft (the teaser's silhouette is the real cut-out filled dark), and every word is set in FigCraft. Use the product-scenes skill (modes: hero, close-up, lifestyle), ad-creative for the sequence and captions, social-formats for sizes and safe zones, and typography for the type.

## Inputs

- `{{PRODUCT}}` — the product's launch name (required).
- `{{BRAND}}` — the brand (required).
- `{{LAUNCH_DATE}}` — the launch day, as the user gives it (required).
- `{{NEW_FEATURE}}` — what is really new, with its source (required).
- `{{PRICE}}` — the launch price, only from the material (optional; MISSING leaves it off).
- `{{URL}}` — where to buy, only from the material (optional).
- `{{CTA}}` — the call to action (optional; default: from the offer and the URL).
- `{{BACKGROUND_TONE}}` — the dark tone of the set in words (optional; default: a deep tone from the brand palette).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; never guessed when the brand has them.
- `{{LANGUAGE}}` — of the text and captions (default: the language of the user's words).
- `{{IMAGE_TOOL}}` — the AI image tool and model the user runs the prompts in (optional; default: tool-neutral prompts, with the settings to choose named in `handoff.md`).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — sharp photos of the real product in its true color: side profile (for the silhouette), front, three-quarter, and a close-up of what is new (required).
  - `proof.txt` — the facts the posts may state, each with its source.
  - `brand/` — the logo, `brand.json`, the fonts.
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the takes the user generates from `prompts.md` (`L1_a.png` … `L4_d.png`); empty on the first message.

## Deliverables

1. `brief.md` — the filled brief, with the sequence: what stops the scroll, what carries the middle, what stays last.
2. `{{SLUG}}_cutout_<angle>.psd` and transparent `.png`s.
3. `prompts.md` — the product notes, the set's look, and per frame its prompt, attachments and aspect ratio; once judged, the takes and the chosen ones with the reason.
4. `handoff.md` — what the user generates: per frame the prompt to paste, the images to attach in order, the aspect ratio and resolution, 2–4 takes, and the file names and folder for them; and the posting days counted from `{{LAUNCH_DATE}}`.
5. With the takes: `{{SLUG}}_L<n>_master.psd` for the four frames, layers kept.
6. Finals: `{{SLUG}}_launch_L<n>_instagram-feed_1080x1350.png` and `{{SLUG}}_launch_L<n>_instagram-story_1080x1920.png` for each frame.
7. `captions.md` — one caption per post in `{{LANGUAGE}}`, its first line the hook in at most 125 characters.
8. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice you made, MISSING for every gap. If there is no photo of the real product, or no side profile for the silhouette, stop here and list what is needed: never let a generated, stock or look-alike product or shape stand in for it.
2. Read the product from the photos (product-scenes › Steps, step 2) and cut out each angle in PhotoCraft (step 3).
3. Write the set's look once, then the four prompts (**Prompts**) in the skill's order (product-scenes craft.md › Fixed blocks). Write `handoff.md`, then `captions.md`.
4. The rest needs the takes. If `assets/takes/` holds none yet, the job ends here with `handoff.md` and the captions; the same steps run when the user adds them.
5. Judge the takes (step 5 of the skill): the same set and camera across the four; note the chosen ones in `prompts.md`.
6. Composite in PhotoCraft on a master copy of each chosen take (step 6 of the skill): the real cut-out over the stand-in, lined up at half opacity or in Difference; the stand-in's remains filled; the light matched with clipped adjustment layers, never the product's hue; contact and cast shadows from the real silhouette. For L1, fill the side-profile cut-out dark and paint the rim along its real edge, matching the take's rim light.
7. Set the text in FigCraft (**Sequence**); lay out both sizes from each master; export.
8. Review against **Checks**, fix, write `review.md`.

## Sequence

| Frame | Posted | Shows | Text |
|---|---|---|---|
| L1 silhouette | 7 days before | the product only as a dark shape with a thin bright rim, recognisable by its outline | `{{LAUNCH_DATE}}`, large |
| L2 detail | 3 days before | one close-up of `{{NEW_FEATURE}}`, the rest in darkness | one sentence about what is new |
| L3 hero | launch day | the whole product in full light, a headline zone | the name, `{{PRICE}}`, `{{CTA}}` |
| L4 in life | 3 days after | a hand using it | "available at" `{{URL}}`; "already with its first customers" only when the material says so |

- The light grows from frame to frame, from a rim to full light; the same `{{BACKGROUND_TONE}}`, surface and key direction throughout; L1 and L3 at the same camera height and focal length.
- Text sizes on 1080 × 1350: the date on L1 at 220–300 px, the headline on L3 at 110–140 px. 9:16: inside x 180–900, y 250–1420.

## Prompts

- Each at 9:16 and the tool's highest resolution, the product inside the middle band so the 4:5 is cut from it.
- The look, the same words in all four: the dark backdrop, the surface, the rim light behind the product, the camera height and lens; each frame adds only its key (none for L1, a narrow side key for L2, a large soft front key for L3, the lifestyle setting for L4).
- Image 1 is the cut-out of the frame's angle (L1 the side profile, L2 the close-up). The avoid block adds the printing line; L1 "smoke, haze or lens flares"; L4 the person line.

## Craft rules

- Each post must stand alone and still pull to the next one.
- Nothing invented: no "revolutionary", "world first" or customer claim without its source in `proof.txt`.
- The silhouette is the real outline, never a generated shape.
- The product is the photo: never described in a prompt, its label never spelled out.

## Checks

- The four frames in a row: the light grows, the set stays the same.
- L1's silhouette over the side-profile cut-out in Difference: the outlines match.
- L3 beside the original photo at the same size: silhouette, color and label read the same; no halo.
- Every fact, price and address found in `proof.txt` or the user's words.
- Every final at its exact pixel size, each looked at 360 px wide; every caption's first line counted at 125 characters or fewer.
