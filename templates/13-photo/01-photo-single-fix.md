---
name: Fix one photo (straighten, light, color, clean-up)
category: Photo editing
description: One photo made right for its use - straightened and cropped, exposure and color corrected, dust and small distractions removed - with a before/after board, a full-size master and the exports for where it will be shown. The original stays untouched.
skills: photo-edit
plan_first: false
---
Make the photo in `{{MATERIAL_FOLDER}}` right for `{{USE}}`: straight, well framed, correctly exposed, true in color and clean, and still the same photo. Use the photo-edit skill: settings in LightCraft first, PhotoCraft only for what settings cannot do.

## Inputs

- `{{USE}}` — where the photo will be shown: a web page, a social post, a print at a given size, an archive copy (required; default when not said: the web, plus a full-size master).
- `{{FIXES}}` — what the user wants changed, in their words (optional; default: what you find wrong in step 2, and nothing else).
- `{{OUTPUT_SIZE}}` — pixels, or a print size with its resolution (optional; default: 2000 px on the long edge for the web, the platform's size for social, full size for print and archive).
- `{{SLUG}}` — the short name every file starts with (default: from the photo's file name).
- Material in `{{MATERIAL_FOLDER}}`: the photo, as it came from the camera or phone if there is such a file (RAW before JPEG); a second photo of the same scene only as a color reference.

## Deliverables

1. `brief.md` — the filled brief and the list of what is wrong with the photo and what you will do about each point.
2. `{{SLUG}}_master.tif` — the developed photo at full size, 16-bit; `{{SLUG}}_master-v<n>.psd` as well when pixels were edited.
3. `{{SLUG}}_<use>_<w>x<h>.jpg` — one export per use, sRGB.
4. `{{SLUG}}_before-after.pdf` — the original and the result side by side, captioned.
5. `review.md` — the checks below with their results, what you left alone and why, and the largest size the photo honestly gives.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice you made, MISSING for every gap. With no photo in the material, stop here and say what is needed.
2. Read the file with `image_info` and look at the photo whole and at 100 %. List what is wrong, in order: tilt and framing, exposure, white balance, color, noise, dust and spots, distractions. Add what `{{FIXES}}` names. That list is the whole job.
3. Keep the before and make the first named version (photo-edit › Steps, step 2).
4. Straighten and crop to the ratio of `{{OUTPUT_SIZE}}`; then white balance, exposure, highlights and shadows, contrast, color; then noise and sharpening. A named version after each stage.
5. Remove dust and small spots in LightCraft. Take the photo to PhotoCraft only when the list has something settings cannot do (an object to remove, a larger size), on a layered master with a snapshot before each job.
6. Make the before/after board.
7. Export for `{{USE}}` from LightCraft and the master at full size.
8. Review against **Checks**, fix, write `review.md`.

## Craft rules

- The original is never changed, moved or renamed; every result is in the session folder.
- The photo stays true: nothing added, nobody reshaped, no color changed to taste. When the user tuned something themselves, that choice stands.
- A correction is right when the scene looks as it did: neutral things neutral, skin natural, detail in the brightest and darkest parts that the original had.
- Resampled once, at the end. Never enlarged past twice its pixels; when `{{USE}}` needs more, say so with the size the photo gives.
- Final JPEGs come from LightCraft.

## Checks

- `image_info` on every delivered file: the pixel size is the one asked, the profile is sRGB (or the printer's), the resolution is set for print, the file size fits where it goes.
- The result beside the original at the same size: better at a glance, the same photo at a second look.
- At 100 %: no halo, smear or repeated pattern where something was removed; no noise sharpened into grain.
- The horizon and verticals are straight; the crop is the output's ratio; nothing is cut at a joint.
- No clipped highlights or blocked shadows that the original did not have.
- Every point of the list in `brief.md` is done or explained in `review.md`.
- The original file is unchanged.
