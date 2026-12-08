---
name: photo-edit
description: Edit one photo or a few, start to finish - look at it, straighten and crop, fix exposure and color in LightCraft, then the pixels in PhotoCraft (dust, blemishes, an unwanted object, the background removed or replaced, a larger size within its limits), with a named version before every step that cannot be undone, a before/after board and exports for the web, social, print or a cut-out, checked with image_info. Use it when the user gives a photo to fix, improve, retouch, clean up, brighten, color-correct, crop, straighten, restore, enlarge, cut out or put on another background. For a matching set of product photos use product-photo; for the same operation on a whole folder use photo-batch.
---

# Photo editing

One photo made better without changing what it shows. Settings first (LightCraft: every change can be
taken back), pixels second (PhotoCraft: on layers, over a saved version), and the original never
touched.

## This skill or another

- A set of product photos that must match each other: skill `product-photo`.
- The same operation on a whole folder (resize, convert, one look for an event): skill `photo-batch`.
- A new scene around a product: skill `product-scenes`. A layout with text on the photo:
  `graphic-design` or `social-formats` after this skill.

## Material

This skill edits the user's own photo; it never makes one. With no photo in the material and this
message may ask, ask for it in the quick quiz as a `files` question, together with what decides the
export when it is open: where the photo will be used (web, social, print and at what size, an
archive copy). Without an answer: export for the web and keep a full-size master, and say so.

## Rules that hold for every photo

- **The original is never changed, moved or renamed.** LightCraft works from it in place
  (`library.import` with `mode: "add"`); PhotoCraft opens an export, not the original. Results go to
  the session's folder.
- **Settings before pixels.** Tilt, crop, exposure, white balance, color, noise and small spots are
  LightCraft settings. PhotoCraft is only for what settings cannot do: removing something, a new
  background, a larger size.
- **A named version before every step that cannot be taken back** (skill `craftcrew-basics` ›
  Versions and variants): `version.create` in LightCraft, `history.newSnapshot` and a saved
  `-v<n>.psd` in PhotoCraft.
- **The photo stays true.** No reshaped face, body or product, no invented detail, no sky or person
  added, unless the user asked for exactly that. A restored old photo keeps its people as they are.
- **Resample once, at the end**, and never enlarge past the limit in step 8.
- **Measure, then look.** A size, a profile or a file size is read with `image_info`, never assumed.

## Steps

Check every command and its parameters with `app_commands` for the installed version first (the
names below are examples; they change between versions).

1. **Look.** `image_info` on the file: pixels, `icc`, `bits`, `orientation`. Open it in LightCraft: a
   library in the session's folder (`app.newLibrary` with `path`), then `library.import` with
   `paths` and `mode: "add"`. Look at it whole and at 100 % (`view.zoomFit`, `view.zoom100`,
   `app_screenshot`) and write down what is wrong, in this order: tilt and framing, exposure
   (`view.clipping` shows lost highlights and shadows), white balance, color, noise, dust and small
   spots, things that distract, the background. That list is the plan; fix nothing that is not on it.
2. **Keep the before.** `photo.virtualCopy` with `name: "before"` (it keeps the photo as imported,
   for the board in step 9), then `library.select` the photo itself again and `version.create` with
   `name: "v0 import"`.
3. **Straighten and crop.** `crop.autoStraighten` (or `crop.straighten` with `angle`); buildings
   that lean: `geometry.upright` with `mode: "auto"`. Then the frame: `crop.aspect` for the
   output's ratio and `crop.set` with `rect`. Crop for the subject, not to the middle; leave room
   in the direction a person looks or moves; cut nothing at a joint. A crop must be the output's
   ratio in whole pixels, or the export comes out one pixel short.
4. **Light and color.** In this order, looking after each: white balance (`develop.wbPick` with
   `x`, `y` on something that should be neutral, or `develop.wb` with a `mode`), exposure, then
   highlights and shadows, then contrast, then color. `develop.controls` lists every slider with
   its range and value; `develop.set` with `values` sets them; `develop.auto` is a starting point to
   judge, not the result. One part only (a dark face, a pale sky): `mask.add` with `kind`
   (`subject`, `sky`, `background`, `linear`, `radial`) and `mask.adjust` with `values`. Noise and
   sharpening: the detail settings of skill `product-photo` (reference › Settings). Stop when it
   looks like the scene did; skin stays skin-colored, white stays white. Then `version.create`
   with `name: "v1 light and color"`.
5. **Small spots (LightCraft).** Sensor dust: `spot.findDust`. One spot: `spot.add` with `mode:
   "heal"` and `points` (normalized 0–1). Red eyes: `redeye.add`. Skin blemishes only when the user
   asked for a retouch (`spot.findBlemishes`): remove what is temporary (a spot, a stray hair),
   keep what is the person (moles, lines, freckles). `version.create` again.
6. **Does it need PhotoCraft?** Only for removing an object, the background, or a larger size. If
   not, go to step 9. If so: `app.export` with `path` (`<slug>_developed.tif`), `format: "tiff"`,
   `longEdge: 0` (full size; without a size the export is 3000 px on the long edge), then
   `app.open` with that `path` in PhotoCraft and `app.save` it at once as `<slug>_master-v1.psd`.
7. **Pixels (PhotoCraft).** Before each of the three jobs: `history.newSnapshot` with a `name`.
   - **Find the place first.** Coordinates are document pixels (`document.inspect` gives the size).
     Read the place off a full-frame `app_screenshot` as a fraction of the picture's width and
     height, multiply by the document's size, then prove it before you paint: `select.rect` around
     it and a screenshot (the selection's outline must sit on the thing), or `document.sampleColor`
     with `x`, `y` (the color must be the thing's). `select.deselect` afterwards.
   - **Retouch on its own layer:** `layer.new.layer` with `name: "retouch"`, then
     `paint.spotHealing` with `points`, `size` a little larger than the spot and `sampleAllLayers:
     true`; a longer scratch or a wire: `paint.remove` with `points` along it and `newLayer: true`.
   - **Remove an object:** `select.object` with a `rect` around it (or `select.rect`),
     `select.modify.expand` by a few pixels, `edit.contentAwareFill` with `output: "new"` and
     `sampleAllLayers: true`. Look at 100 %: no repeated pattern, no smear, edges that continue.
   - **Remove the background:** `layer.removeBackground` (a mask, nothing is erased). Put a solid
     layer of a contrasting color under it (`layer.newFillLayer.solidColor`) and look along the
     whole edge at 200 %: no halo, no missing part, hair kept. Fix the edge with
     `select.refineEdge` (`smartRadius: true`, a small `radius`, `decontaminate: true` for a color
     fringe, `output: "layerMask"`). When it took the wrong thing: `layer.layerMask.delete`,
     `select.object` with a `rect` around the subject, then `layer.layerMask.revealSelection`.
   - **A new background:** the solid layer in the wanted color, or an image placed under the subject
     (skill `craftcrew-basics` › Placing an image into PhotoCraft). Then make it one picture: the
     subject's light matched with adjustment layers clipped to it
     (`layer.newAdjustmentLayer.curves`, then `layer.createClippingMask`), a soft contact shadow
     under it, the same sharpness and grain.
   - `app.save` after each job as the next `-v<n>.psd`; never over a version.
8. **A larger size, within limits.** `image.imageSize` with `width` or `percent` and `resample:
   "preserveDetails"`, once, as the last pixel step. At most 200 % of the pixels the photo has; a
   soft, noisy or heavily compressed photo less (150 %). When the use needs more, say what the
   photo gives: print size in inches is pixels ÷ ppi, with 300 ppi for something held in the hand
   and 150 ppi for a poster seen from two meters. Never promise detail that is not there.
   LightCraft's export does not enlarge at all. Making it smaller needs none of this: the export
   does it.
9. **The before/after board.** A result from PhotoCraft goes back into the library first
   (`app.save` it as `.tif` or `.png`, then `library.import` with `mode: "add"`). Then
   `export.contactSheet` with `path` (`<slug>_before-after.pdf`), `ids` of the `before` copy and
   the result, `columns: 2`, `rows: 1`, `landscape: true`, `captions: true`. For the chat, also
   look at both yourself: `beforeAfter.setBefore` with `source: "import"`, `view.beforeAfter`,
   `app_screenshot`. The after must be better at a glance and the same photo at a second look.
10. **Export for its use**, from LightCraft (`app.export` with `ids` and `path`, or `dir`):

    | Use | Export |
    |---|---|
    | Web page, shop, email | JPEG, sRGB, `longEdge` 2000 (or the size asked), `quality` 85, `sharpen: "screen"`; `limitKb` when the site has a limit |
    | Social | the platform's exact size (skill `social-formats`), JPEG, sRGB, `quality` 90 |
    | Print | TIFF 16-bit or JPEG `quality` 100, `longEdge: 0`, `ppi: 300`, the color space the printer asked for (sRGB when they did not say) |
    | Master to keep | TIFF 16-bit, `longEdge: 0`, next to the `.psd` |
    | Cut-out with transparency | PNG from PhotoCraft (`app.save` with a `.png` path) |

    Final JPEGs come from LightCraft, not PhotoCraft (its JPEG `quality` is 0–12 and 4:2:0).
11. **Check the files.** `image_info` on the folder of results: every file's `width` and `height`
    are the ones asked, `icc` names sRGB (or the printer's space), `ppi` for print, `bytes` under
    the limit, `alpha: true` only for the cut-out. Then open each final once and look at 100 %.

## Phases

When the session works in phases, the plan takes its phases from this table: each one stops with what the user reviews and waits for their answer. Leave out a phase the job does not need.

| Phase | Deliverable | The user reviews | Done when |
|---|---|---|---|
| `brief` | what is wrong with the photo, in order, and what will be done about each; where it will be used; nothing edited | the list beside the original | every fix is agreed, the use and sizes are known |
| `develop` | straightened, cropped, light and color set in LightCraft, each stage a named version | the before/after view | the photo looks like the scene did; the crop is the output's ratio |
| `retouch` | the pixel work in PhotoCraft on a layered `.psd` (retouch, removal, background, size), only when the photo needs it | the master at 100 % beside the developed photo | no halo, smear or repeated pattern; the subject unchanged |
| `finals` | the exports for each use, the before/after board, the master | the finals and the board | step 11 and the checklist pass |

## Names

`<slug>_<use>_<w>x<h>.<ext>`, e.g. `portrait-ana_web_2000x1333.jpg`, `portrait-ana_print_a4.tif`;
the master `<slug>_master-v<n>.psd`; the board `<slug>_before-after.pdf`. File names in ASCII.

## Checklist

- [ ] The original is unchanged and where it was; every result is in the session's folder.
- [ ] Horizon and verticals straight; the crop is the output's ratio; nothing cut at a joint.
- [ ] No clipped highlights or blocked shadows that the original did not have; neutral things neutral;
      skin tones natural.
- [ ] No halo, smear, repeated pattern or leftover background at 100 %; the retouch is on its own
      layer over a saved version.
- [ ] Nothing changed that was not asked: faces, bodies, products and labels as they were.
- [ ] Not enlarged past 200 %; what the size allows in print is stated.
- [ ] A named version before each stage (LightCraft versions, PhotoCraft snapshots and `-v<n>.psd`).
- [ ] The before/after board is in the folder; every final passed `image_info` (pixels, profile,
      ppi, bytes).

## At the end

Say what was wrong and what you did about each point, what you left alone and why, the files with
their sizes, the largest size the photo honestly gives, and which version to go back to for each
stage.
