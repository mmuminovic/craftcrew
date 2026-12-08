---
name: Photo series for a web shop (one size, one look, checked)
category: Photo editing
description: A folder of product photos turned into the shop's set - every photo the same size, margin, background and color, named by the shop's scheme, under its file-size limit - proven on three samples before the full pass and listed in a manifest. The originals stay untouched.
skills: photo-batch, product-photo, photo-edit
plan_first: false
---
Turn the photos of `{{PRODUCT}}` in `{{MATERIAL_FOLDER}}` into one consistent set for `{{PLATFORM}}`: the same size, margin, background and color on every photo. Use the photo-batch skill for the order of work (three samples, then all), product-photo for matching, framing and the export settings, and photo-edit for a photo that needs work of its own.

## Inputs

- `{{PRODUCT}}` — the product or range the photos show (required).
- `{{PLATFORM}}` — the shop or marketplace the set is for (required; its image rules decide the size and the background when the fields below are empty).
- `{{OUTPUT_SIZE}}` — the pixel size of every image (optional; default: 2000 × 2000, or what `{{PLATFORM}}` asks).
- `{{BACKGROUND}}` — pure white, the photo's own backdrop cleaned, or a brand color (optional; default: pure white for a main image).
- `{{NAMING}}` — how the shop wants the files named, in the user's words (optional; default: the product code and a two-digit number).
- `{{SIZE_LIMIT}}` — the largest file the shop accepts (optional; default: none).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`: the photos (RAW before JPEG when both exist); one photo per color that the user says shows the true color, if there is one.

## Deliverables

1. `brief.md` — the filled brief, the count of photos and the chain in one line (from what, to what size, format, quality, name, folder).
2. `sample/` — three photos that differ most, taken through the whole chain.
3. `web/` — every photo as a JPEG in sRGB at `{{OUTPUT_SIZE}}`, named by `{{NAMING}}`.
4. `masters/` — a layered `.psd` for every photo whose background or pixels were edited.
5. `{{SLUG}}_contact-sheet.pdf` — the finished set at a glance.
6. `batch.md` — the settings, the count in and out, and every photo that is not as the rest (too small, skipped, failed) with the reason.

## Work plan

1. Read the folder with `image_info` and write `brief.md`: every field filled, ASSUMPTION for every choice you made, MISSING for every gap. With no photos, stop here and say what is needed.
2. Import the folder into a LightCraft library in the session folder, the photos left where they are. Make a contact sheet and group the photos into series: one product in one color.
3. Per series, set the reference photo (the one the user named, else the most neutral) and match the others to it: settings copied, then brightness and color compared with the reference.
4. Three samples through the whole chain: develop, background, crop with the same margin, export with the final settings. Check them (**Checks**) before anything else is exported; fix the chain until all three pass.
5. The background, only where `{{BACKGROUND}}` needs it: select the product, check the selection on every photo, a soft contact shadow, a layered master saved.
6. The full pass: every photo exported to `web/` with the settings the samples passed.
7. Make the contact sheet of the results and write `batch.md`.
8. Review against **Checks**, fix, and note the results in `batch.md`.

## Craft rules

- The product's color is the user's: a photo is corrected only to match its series, never to taste.
- The same margin on every photo: the product centered, filling the same share of the frame; a close-up fills the frame.
- Resampled once, from the developed photo; a photo too small for `{{OUTPUT_SIZE}}` is not enlarged but listed.
- Never text, a logo or a watermark on a shop's main image unless the user asked for it.
- The source folder is read only; nothing is exported over a file.

## Checks

- `image_info` on `web/`: as many files as photos; every one exactly `{{OUTPUT_SIZE}}`, JPEG, sRGB, and under `{{SIZE_LIMIT}}`.
- The contact sheet at a glance: one background tone, one product size, one color per series, nothing rotated wrongly.
- At 100 % on five photos spread across the set: no halo or leftover backdrop at the edges, the shadow soft, the product sharp.
- A white background measured at three points away from the product: pure white.
- The names follow `{{NAMING}}`, in ASCII, without gaps in the numbering.
- `batch.md` accounts for every source photo.
