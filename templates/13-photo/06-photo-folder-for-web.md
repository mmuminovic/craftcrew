---
name: Folder of photos made ready for a website (resize, convert, rename)
category: Photo editing
description: Every photo of a folder exported for a website, gallery or newsletter - one long-edge size, light JPEGs in sRGB under a size limit, clean names, an optional second size for thumbnails - proven on three samples first and counted in a manifest. No photo is enlarged and the originals stay untouched.
skills: photo-batch
plan_first: false
---
Make every photo in `{{MATERIAL_FOLDER}}` ready for `{{USE}}`: the same long edge, a light file, a clean name. Use the photo-batch skill: the chain proven on three samples, then the full pass, then the count.

## Inputs

- `{{USE}}` — where the photos go: a website gallery, a blog, a newsletter, a shared album (required).
- `{{OUTPUT_SIZE}}` — the long edge in pixels (optional; default: 2000 for a gallery, 1200 for a newsletter).
- `{{THUMBNAIL_SIZE}}` — a second, smaller long edge (optional; default: none).
- `{{SIZE_LIMIT}}` — the largest file allowed (optional; default: 500 KB for the web).
- `{{NAMING}}` — how to name the files, in the user's words (optional; default: the source's name, lowercase, in ASCII, spaces as hyphens).
- `{{LOOK}}` — a correction for all of them, in the user's words (optional; default: none; the photos are exported as they are).
- `{{SLUG}}` — the short name the folders and the manifest start with (default: from the folder's name).
- Material in `{{MATERIAL_FOLDER}}`: the photos, in any of the formats LightCraft opens; RAW before JPEG when both exist.

## Deliverables

1. `brief.md` — the filled brief, the count of photos and the chain in one line.
2. `sample/` — three photos that differ most, through the whole chain.
3. `web/` — every photo as a JPEG in sRGB, `{{OUTPUT_SIZE}}` on the long edge.
4. `thumbs/` — the same at `{{THUMBNAIL_SIZE}}`, when asked.
5. `{{SLUG}}_contact-sheet.pdf` — the results at a glance.
6. `batch.md` — the settings, the count in and out, and every photo that is not as the rest, with the reason.

## Work plan

1. Read the folder with `image_info`: the count, the formats, the smallest and largest photo, profiles other than sRGB, mixed orientations. Write `brief.md`: every field filled, ASSUMPTION for every choice you made, MISSING for every gap. With an empty folder, stop here.
2. Import the folder into a LightCraft library in the session folder, the photos left where they are.
3. When `{{LOOK}}` asks for a correction: develop one photo, show it beside its original, and copy its settings to the others.
4. Three samples (the brightest, the darkest, the odd one) through the whole chain into `sample/`; check them (**Checks**) and fix the chain until all three pass. Save the export settings as a preset.
5. The full pass into `web/`, then `thumbs/`, with the preset; sharpening for the screen at the smaller size.
6. Count and check the results with `image_info`; open the files whose size is far from the rest.
7. Make the contact sheet and write `batch.md`.

## Craft rules

- The source folder is read only; nothing is exported over a file; a second run goes to a new folder.
- A photo smaller than `{{OUTPUT_SIZE}}` keeps its own size and is listed; none is enlarged.
- sRGB with the profile embedded, so the colors hold in every browser.
- The quality is the highest that fits `{{SIZE_LIMIT}}`, never below what shows blocks in skies and skin.
- Location data is removed from photos that go on a public page, unless the user wants it kept.

## Checks

- `image_info` on `web/` and `thumbs/`: as many files as photos; the long edge is `{{OUTPUT_SIZE}}` (or smaller for the listed ones) in both orientations; every file JPEG, sRGB, under `{{SIZE_LIMIT}}`.
- Five results spread across the set at 100 %: sharp, no blocks or banding.
- The contact sheet: no photo missing, none rotated wrongly, one look when `{{LOOK}}` was asked.
- The names follow `{{NAMING}}`, unique, in ASCII.
- `batch.md` accounts for every source photo.
- The source folder has the same files as before.
