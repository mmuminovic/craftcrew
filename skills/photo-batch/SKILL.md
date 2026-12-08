---
name: photo-batch
description: For the same operation on a folder or many photos (resize, convert, compress, rename, watermark, develop, color-correct, export for a web shop or site) - three samples checked first, then the full pass in LightCraft or with images_batch, a manifest and image_info checks. One photo is photo-edit.
---

# Photos in a batch

Many photos, one operation, no surprises: decide the chain on three photos, prove it, then run it
on all of them and count what came out.

## Which way

| The job | Way |
|---|---|
| Only files change: another size, another format, another quality | the `images_batch` tool (below): one call for the whole folder, no app window |
| One ready look on every photo: a LightCraft preset or a settings file | `images_batch` with `op: "develop"` |
| A name scheme, a byte limit, a watermark, metadata removed | LightCraft's export (step 3) |
| The photos need developing by eye: exposure, white balance, a look made for this set, a crop ratio | LightCraft: develop one, sync the rest, export the folder |
| Every photo needs pixel work (a background removed, an object retouched) | skill `photo-edit` step 7, photo by photo, in groups of ten with a check after each group |

A camera's RAW and JPG of the same frame are one photo: develop the RAW, leave the JPG alone.

## The `images_batch` tool

One call does one operation on every file given. PhotoCraft's or LightCraft's command line program
does it without a window, so no app has to be open and a task without apps can call it too.

| `op` | What it does | Its arguments |
|---|---|---|
| `convert` | another format | `format` (needed: `jpg`, `png`, `webp`, `tif`, …), `quality` (1–100) |
| `resize` | another pixel size | `long_edge`; or `width` and/or `height`, and with both `fit`: `"fit"` (whole inside the frame, the default) or `"fill"` (exactly that size, cut evenly from the middle); `enlarge` (default false); `format`, `quality` |
| `develop` | a photo or a RAW file developed with one look, by LightCraft | `preset` (a preset's id, from `presets.list`) or `settings` (a `.lcpreset`, an XMP preset or a settings JSON file); `long_edge`; `format` (default `jpg`), `quality` |
| `actions` | a recorded PhotoCraft action list played on each file | `actions` (an `actions.json`, a droplet or an `.atn` file), `action` (which one of a set); `format`, `quality` |

Every call also takes `inputs` (files, or folders: every image of a folder, not of its subfolders;
at most 2000 files) and may take `out`, the name of the results' folder under the results folder
(default `converted`, `resized`, `developed`, `actions`).

- The results are new files named `<name>_<width>x<height>.<ext>`. A name that is taken gets `-2`:
  nothing is ever replaced, and the source folder is never written to.
- A photo is never enlarged unless `enlarge` is true: with `long_edge: 1600` a 1200 px photo stays
  1200 px, and its file name says so. List those in the manifest.
- The answer has a row per file (`files`: input, output, width, height, bytes) and `failed_files`
  with each reason; the reasons are also in `errors.txt` in the results' folder. A file that fails
  does not stop the rest.
- One operation a call. A size and a format together is `resize` with `format`; a look and a size
  together is `develop` with `long_edge`.
- It is refused in the Read only mode; `actions` asks the user first (an action list can run any
  command). Without the program the answer says how to install it (`craftcrew install-cli
  photocraft`): tell the user that line and use LightCraft's export meanwhile.

The three samples, then the folder:

```
images_batch {op: "resize", inputs: ["<a>", "<b>", "<c>"], long_edge: 1600, format: "jpg", quality: 85, out: "sample"}
images_batch {op: "resize", inputs: ["<the folder>"], long_edge: 1600, format: "jpg", quality: 85, out: "web"}
```

## Rules

- **The source folder is read only.** Nothing is written, renamed or deleted there; results go to
  a folder of their own in the session's folder, one subfolder per output kind (`web/`, `print/`).
- **Three samples first.** No full pass before three photos went through the whole chain to the
  final file and passed the check (step 3).
- **Never over a file.** `conflict: "unique"` in LightCraft's export (`images_batch` never writes
  over one); a second run goes to a new folder (`web-v2/`).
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
   - with `images_batch`: the call on the three, `out: "sample"`; the rest of this step's bullets
     are LightCraft's way;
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
4. **The full pass.** With `images_batch`: the same call with the folder as `inputs` and the final
   `out`; read `failed_files` in the answer. In LightCraft, the look to all: `library.select` with every id and `active` the reference,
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
`<slug>_<nnn>.<ext>` in the source's order. `images_batch` names its results itself, the source's
name with the size written (`<name>_<width>x<height>.<ext>`): keep those names. Output folders by kind: `web/`, `print/`, `sample/`;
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
