---
name: photo-batch
description: Do the same thing to a whole folder of photos - resize and convert for a web shop or a website, rename by a scheme, one look for a shoot or an event developed once and copied to all, a watermark, a file-size limit - with three sample photos taken through the whole chain and checked before the full pass, a manifest of what went in and came out, and every result checked with image_info. Use it when the user gives a folder or many photos and asks to resize, convert, compress, rename, watermark, develop, color-correct or export them all the same way. For one photo use photo-edit; for product photos that must match a reference use product-photo.
---

# Photos in a batch

Many photos, one operation, no surprises: decide the chain on three photos, prove it, then run it
on all of them and count what came out.

## Which way

| The job | Way |
|---|---|
| Only files change: another size, format, quality, name, metadata removed | the `images_batch` tool when the tool list has it (its description says what it takes); otherwise LightCraft's export below |
| The photos need developing: exposure, white balance, one look, a crop ratio, a watermark | LightCraft: develop one, sync the rest, export the folder |
| Every photo needs pixel work (a background removed, an object retouched) | skill `photo-edit` step 7, photo by photo, in groups of ten with a check after each group |

A camera's RAW and JPG of the same frame are one photo: develop the RAW, leave the JPG alone.

## Rules

- **The source folder is read only.** Nothing is written, renamed or deleted there; results go to
  a folder of their own in the session's folder, one subfolder per output kind (`web/`, `print/`).
- **Three samples first.** No full pass before three photos went through the whole chain to the
  final file and passed the check (step 3).
- **Never over a file.** `conflict: "unique"`; a second run goes to a new folder (`web-v2/`).
- **One file's failure does not stop the rest.** It is listed in the manifest with the reason.
- **Count in, count out.** The number of results is the number of photos, or the manifest says
  which are missing and why.

## Steps

Check every command and its parameters with `app_commands` for the installed version first (the
names below are examples; they change between versions).

1. **Look at the folder.** `image_info` on it: how many photos, which formats, the smallest and the
   largest in pixels, profiles other than sRGB, portrait and landscape mixed. A photo smaller than
   the size asked is not enlarged: note it. Write the chain down in one line: from what, to what
   size, format, quality, name, where.
2. **Into LightCraft** (not for a job done by `images_batch`): a library in the session's folder
   (`app.newLibrary` with `path`), `library.import` with `paths: [<the folder>]` and `mode: "add"`
   (the photos stay where they are). `catalog.query` lists the ids; `export.contactSheet` with
   `path` gives the set at a glance.
3. **Three samples.** Pick the three that differ most: the brightest, the darkest, the odd one
   (other orientation, other subject, other camera). Run the whole chain on them to the final
   files in `sample/`:
   - a look, when the job has one: develop the first (skill `photo-edit` steps 3–5), then
     `library.select` with `ids` of the three and `active` the developed one, and `develop.sync`
     (by default not the crop, masks and spots: `groups` says which); `develop.matchExposure` when the same scene was shot
     at different exposures;
   - the export: `app.export` with `ids`, `dir`, `format`, `quality`, the size (`longEdge`, or
     `width` and `height` with `fit`; `longEdge: 0` is full size, and without any size the export
     is 3000 px on the long edge), `sharpen: "screen"` for a smaller size, `naming` (`{name}` keeps
     the source's name, `{seq:3}` numbers them), `metadata`, `limitKb` or `watermark` when asked.
   Then `image_info` on `sample/` and each one opened at 100 %: the size is the one asked in both
   orientations, `icc` is sRGB, `bytes` are under the limit, the look holds on the brightest and
   the darkest, the name follows the scheme. Fix the chain and run the three again until all pass.
   Save the export as a preset for the full pass: `export.savePreset` with `name`.
4. **The full pass.** The look to all: `library.select` with every id and `active` the reference,
   `develop.sync`. Then `app.export` with every id, the same parameters (`preset`) and the final
   `dir`. More than about 200 photos: in groups of 100, checking the count after each.
5. **Check the result.** `image_info` on the output folder: as many files as photos; every
   `width` and `height` in the range asked; one `format` and one `icc`; no file of 0 bytes and none
   over the limit. Files whose `bytes` are far from the rest: open and look. Then a contact sheet of
   the results (`library.import` the output folder, `export.contactSheet`) and look at it whole:
   one look, no photo left out, none upside down.
6. **The manifest.** `batch.md` in the output folder: the chain in one line, the settings, the
   count in and out, and a table of the photos that are not as the rest (skipped, too small to
   reach the size, failed) with the reason.

## Phases

When the session works in phases, the plan takes its phases from this table: each one stops with what the user reviews and waits for their answer. Leave out a phase the job does not need.

| Phase | Deliverable | The user reviews | Done when |
|---|---|---|---|
| `brief` | the folder counted and described, the chain in one line, a contact sheet of the set; nothing exported | the chain and the contact sheet | size, format, names and the output folder are agreed |
| `sample` | three photos that differ most, taken through the whole chain to final files | the three finals beside their originals | all three pass step 3 |
| `finals` | every photo exported, the manifest, a contact sheet of the results | the contact sheet and the manifest | step 5 passes; count in equals count out or the manifest says why not |

## Names

The source's name with the new extension (`{name}`), unless the user gave a scheme; then
`<slug>_<nnn>.<ext>` in the source's order. Output folders by kind: `web/`, `print/`, `sample/`;
a second run `web-v2/`. File names in ASCII.

## Checklist

- [ ] The source folder is exactly as it was (same files, same dates).
- [ ] Three samples passed before the full pass.
- [ ] Count in equals count out, or the manifest lists every difference with its reason.
- [ ] Every result passed `image_info`: size, format, sRGB, bytes.
- [ ] No photo enlarged; the ones too small for the size are listed.
- [ ] One look across the set on the contact sheet; nothing rotated wrongly.
- [ ] `batch.md` is in the output folder.

## At the end

Say the chain in one line, how many photos went in and came out, where the results and the
manifest are, and which photos need the user's eye (too small, failed, odd).
