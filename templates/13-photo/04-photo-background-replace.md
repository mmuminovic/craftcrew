---
name: Background removed or replaced (cut-out, white, color, new scene)
category: Photo editing
description: The subject of a photo cut out cleanly and delivered as a transparent PNG, on white, on a brand color or on another photo you supply - edge checked at 200 %, light matched and a contact shadow added so it does not look pasted. The original stays untouched.
skills: photo-edit, product-photo
plan_first: false
---
Cut `{{SUBJECT}}` out of the photo in `{{MATERIAL_FOLDER}}` and put it on `{{BACKGROUND}}` so the result reads as one picture. Use the photo-edit skill (its PhotoCraft steps for the mask, the edge and the new background) and product-photo for a product on white.

## Inputs

- `{{SUBJECT}}` — what is kept: a person, a product, an object, in the user's words (required).
- `{{BACKGROUND}}` — what goes behind it: transparent, pure white, a color (a hex value or the brand's), or a photo from the material (required; default when not said: a transparent PNG and a pure white version).
- `{{OUTPUT_SIZE}}` — pixels, and how much of the frame the subject fills (optional; default: the photo's own size, the subject where it was).
- `{{USE}}` — where the result goes (optional; default: the web).
- `{{PRIMARY_COLOR}}` — the brand color, when `{{BACKGROUND}}` is "the brand's" (from `brand.json` or the user's words; never guessed).
- `{{SLUG}}` — the short name every file starts with (default: from the subject).
- Material in `{{MATERIAL_FOLDER}}`: the photo, as large as there is; `background/` with the photo to put behind the subject, when that is the job.

## Deliverables

1. `brief.md` — the filled brief.
2. `{{SLUG}}_master-v<n>.psd` — the subject with its mask, the background, the shadow and the matching adjustments, each on its own layer.
3. `{{SLUG}}_cutout.png` — the subject alone, transparent, trimmed.
4. `{{SLUG}}_<background>_<w>x<h>.jpg` — one flattened result per background asked, sRGB.
5. `{{SLUG}}_before-after.pdf`.
6. `review.md` — the checks with their results.

## Work plan

1. Read the material and write `brief.md`: every field filled, ASSUMPTION for every choice you made, MISSING for every gap. With no photo, or a background photo asked for and not supplied, stop here and say what is needed: never put a stock or invented scene behind the user's subject unasked.
2. Read the photo with `image_info`; develop it in LightCraft first when its light or color is off (the subject is corrected before it is cut out), and export it at full size.
3. In PhotoCraft, save the first master. Make the mask (the app's background removal, or an object selection around the subject when that takes the wrong thing). Nothing is erased: the background is hidden by the mask.
4. Check the edge on a layer of a color that contrasts with the subject, along the whole outline at 200 %: hair, fur, glass, thin straps, the gaps between arm and body. Refine it; remove the old background's color from the edge.
5. Build each background under the subject. For a photo: place it, scale it so its horizon and perspective agree with the subject's camera height, and blur it only as much as the subject's own depth of field suggests.
6. Make it one picture: the subject's brightness, contrast and color temperature matched to the background with adjustment layers clipped to the subject; a soft contact shadow where it stands, falling away from the background's light; the same grain on both.
7. Export the cut-out as PNG and each result as JPEG; make the before/after board.
8. Review against **Checks**, fix, write `review.md`.

## Craft rules

- The subject is not changed: its shape, color and label are the photo's.
- The light must agree: a subject lit from the left on a scene lit from the right looks pasted whatever the mask. When the two cannot agree, say so and offer the plain backgrounds.
- A shadow, always, unless the subject floats on purpose (a cut-out for layout).
- White means pure white on a shop image; a color is the exact value given.
- A cut-out is trimmed to the subject with no stray pixels in the transparent part.

## Checks

- Along the whole edge at 200 % on a contrasting layer: no halo, no fringe of the old background, no part of the subject missing, hair kept.
- `image_info` on the cut-out: PNG with alpha; on each result: the pixel size asked, sRGB, no alpha.
- The background color sampled at three points away from the subject is the value asked.
- The shadow falls away from the light and touches the subject where it stands.
- The result at 360 px wide: it reads as one photo, not a collage.
- The subject beside the original at the same size: identical in shape and color.
- The original file is unchanged.
