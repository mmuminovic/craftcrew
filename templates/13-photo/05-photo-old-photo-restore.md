---
name: Old photo restored (scan cleaned, faded tones brought back)
category: Photo editing
description: A scanned old print or slide repaired - dust, scratches, creases and stains removed, fading and color cast corrected, torn edges rebuilt only where the picture itself shows how - with the untouched scan kept, a before/after board and files for print and for sharing. Faces are never redrawn or invented.
skills: photo-edit
plan_first: false
---
Restore the scan in `{{MATERIAL_FOLDER}}` so it looks like the print did when it was new: damage gone, tones and color back, and every person and detail exactly as the photo recorded them. Use the photo-edit skill: tone and color in LightCraft, damage in PhotoCraft on layers.

## Inputs

- `{{USE}}` — what the restored photo is for: a reprint at a given size, a frame, sharing on screens, an archive (required; default when not said: a print at the original's size and a copy for screens).
- `{{FIXES}}` — what matters most to the user, in their words (optional; default: every kind of damage in the list of step 2).
- `{{COLOR_TREATMENT}}` — keep it as it was (black and white stays black and white, a faded color print gets its color back), or a neutral black and white from a color print (optional; default: as it was; never colorized).
- `{{OUTPUT_SIZE}}` — the print size or pixels (optional; default: the scan's own size).
- `{{SLUG}}` — the short name every file starts with (default: from the file name).
- Material in `{{MATERIAL_FOLDER}}`: the scan, as large and as little compressed as there is (TIFF or PNG before JPEG; 600 ppi of a small print is better than a phone photo of it); other prints of the same people or place only as a reference for tones.

## Deliverables

1. `brief.md` — the filled brief and the damage list with where each item is.
2. `{{SLUG}}_scan-original.<ext>` — a copy of the scan as it came, untouched.
3. `{{SLUG}}_master-v<n>.psd` — the repair on its own layers over the corrected scan, a version per stage.
4. `{{SLUG}}_restored_print.tif` — full size, 16-bit, with the resolution for `{{OUTPUT_SIZE}}`; `{{SLUG}}_restored_screen.jpg` — 2000 px on the long edge, sRGB.
5. `{{SLUG}}_before-after.pdf`.
6. `review.md` — the checks with their results, what could not be repaired honestly, and the largest print the scan gives.

## Work plan

1. Read the material and write `brief.md`: every field filled, ASSUMPTION for every choice you made, MISSING for every gap. With no scan, stop here and say what is needed and how to scan it (flat, 600 ppi, uncompressed).
2. Read the scan with `image_info` and look at it at 100 % in a grid, corner to corner. Write the damage list: dust and specks, scratches and hairs, creases and folds, stains and tide marks, tears and missing parts, fading, a color cast, silvering. Mark each item that lies on a face or on writing.
3. Straighten and crop to the picture; keep a border that belongs to the print when it carries a date or writing.
4. Tone first: set black and white points so the print has a full range again, then the midtones; a color print gets its cast removed on something that was neutral (a white collar, paper, a wall). A named version.
5. Damage in PhotoCraft, from small to large, each kind on its own layer with a snapshot before it: specks with the spot healing brush; scratches and hairs along their length; creases and stains with content-aware fill over small selections; tears and missing parts rebuilt only from what the picture shows next to them.
6. Faces and writing last, with the smallest brush, one mark at a time, comparing with the scan after each: a face is cleaned, never smoothed or redrawn. Where a part of a face is missing, leave it and say so.
7. Grain: keep the film's own; give repaired areas the same grain so they do not look smooth.
8. Export the print file and the screen copy; make the before/after board. Review against **Checks**, fix, write `review.md`.

## Craft rules

- The scan as it came is kept and never edited.
- Repair, never invention: nothing is added that the photo does not show, no generated face, no guessed pattern across a large gap.
- A black and white photo keeps its own tone (neutral or warm as the print was); color is restored, never repainted.
- The picture is not sharpened or enlarged beyond what the scan holds: twice its pixels at most.
- Writing, stamps and dates on the print are kept unless the user asks otherwise.

## Checks

- The restored photo beside the scan at the same size, then in a grid at 100 %: every item of the damage list gone or explained; no smear, no repeated patch, no patch smoother than its surroundings.
- Every face compared with the scan at 200 %: the same features, nothing redrawn.
- The histogram reaches from near black to near white without clipping detail the scan had.
- A neutral thing is neutral in a color print; a black and white print has one tone throughout.
- `image_info`: the print file is TIFF, 16-bit, the pixel size and resolution for `{{OUTPUT_SIZE}}`; the screen copy is JPEG, sRGB, 2000 px on the long edge.
- The untouched scan is in the folder.
