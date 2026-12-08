---
name: product-photo
description: Turn product photos into a consistent set for a web shop, social media and ads - develop and match them in LightCraft (also a RAW shoot where the user tuned one reference photo per color and the rest of each series must match it), clean or white backgrounds, shadow, retouch and crops per channel - without touching the originals. Use it when the user gives product photos or a RAW shoot to edit, asks for e-commerce or catalog images, packshots, web layouts like 1600 x 2000, or a matching photo set.
---

# Product photos

The set must look like one shoot: same light, same color, same framing, the product's true color.
What went wrong before and the exact settings are in [reference.md](reference.md): read it before
the first export.

## Material

This skill edits the user's own photos; it never makes a product photo from nothing. With no
photos in the material and this message may ask (your instructions say so), ask for them in the
quick quiz as a `files` question (`why`: "the set can only show your real product in its true
color"), together with what decides the look when it is open: white background or a lifestyle
scene, the channels it is for. A lifestyle background or a prop may come from free stock (skill
`craftcrew-basics` › Material, references and quick questions); the product never does. Without
photos: say so, and offer the skill `product-3d` (a 3D packshot from its measures) instead.

## Rules that hold for every set

- **The product's color is the user's.** When the user tuned a photo looking at the real product,
  that photo is the truth: copy its settings, never change its color to your taste. Correct another
  photo only to make it match; if a series splits into two looks, show both and ask (step 5).
- **Everything from the original.** With RAW files (`.ARW`, `.CR3`, `.NEF`, …) develop and export from
  the RAW; a camera JPG next to it is only a color reference, never edited or exported.
- **Resample once, in LightCraft.** The final size comes from LightCraft's export (`width`, `height`,
  output sharpening for the screen), not from scaling in PhotoCraft (reference › Quality).
- **Final JPEGs from LightCraft**, not from PhotoCraft (its JPEG is 4:2:0 even at quality 100).
- **Measure, then look.** "Matches", "centered", "quality 100" are checked (step 10) before you say so.
- The originals are never changed, moved or renamed. Results go to the session's folder, never next
  to the originals (a camera JPG has the same name as its export).

## Steps

Check every command and its parameters with `app_commands` for the installed version first (the
names below are examples; they change between versions).

1. **Look at the set.** Open the photos in LightCraft. A new set: a library in the session's folder
   (`app.newLibrary` with `path`, then `library.import` with `paths` and `mode: "copy"`). A shoot
   the user already edits in their own library: work in that library; photos not in it are added
   where they are (`mode: "add"`, only the RAW files), never moved. List the photos (id, file, time,
   ISO, edited) and make a contact sheet (`export.contactSheet`) and look at it. Note the exposure,
   white balance and background of each.
2. **Find the series and the references.** A series is one product in one color, from its reference
   to the next product or color change; later re-shoots of the same color belong to it too. Confirm
   the boundaries by eye, not only by file numbers. The reference is the photo the user tuned (ask
   for its number, the product code and the color name if not given; ask once for everything
   missing), else the one that looks most right: fix its exposure and white balance so the product's
   color is true (a white or grey part is neutral).
3. **Match the series (LightCraft).** Copy the reference's settings to the rest of its series (find
   the commands with `app_commands`, filter `"copy paste sync settings"`; crop and masks are not
   copied). Set the detail settings on every photo (reference › Settings: noise reduction, sharpening
   and its masking; grain 0). Keep any change the user made to a single photo after that.
4. **Brightness inside each series.** Compare the backdrop of every photo with the reference's
   (export small previews, measure or look side by side with `app_screenshot`). ISO jumps in a
   manual shoot are usually compensated already: look before changing exposure. The only exposure
   change you make on your own is a small nudge so a re-shoot matches its series; report it.
5. **Color inside each series.** Compare every photo with the reference (and with its camera JPG if
   there is one). The same settings can render the same fabric in another hue on some frames
   (reference › Color). A box, a black base or a close-up also changes the numbers: confirm by eye.
   If the series splits into two looks, make an A/B/C comparison (the reference as the user set it,
   your correction, an unaffected frame), put it in the session's folder and ask which is the real
   color. Then match the off frames to the chosen look with Color Grading midtones, per photo.
6. **Export the developed photos.** Full size: `app.export` with `ids`, quality 100, sRGB, `dir` in
   the session's folder (a folder per series, `<product>-<color>`). For retouching: `format: "tiff"`
   or `"png"`. LightCraft's command list shows `app.export` without its parameters: they are those
   of the official `lightcraft__export` tool, which lists every one (`longEdge`, `width`, `height`,
   `fit`, `quality`, `limitKb`, `ppi`, `colorSpace`, `sharpen`, `naming`, `conflict`, `preset`);
   use that tool when it is offered. Without any size the export is 3000 px on the long edge:
   pass `longEdge: 0` for full size. `export.presets` lists the saved export settings and
   `export.savePreset` keeps yours for the next series.
7. **Background and retouch (PhotoCraft)**, when the set needs it. For each photo (`app.open` with
   `path`):
   - select the product (filter `"select subject object mask"`); check the selection: Select Subject
     can take a box or the backdrop's edge at the side of the frame — then select the object inside
     the middle of the frame instead; refine the edge (hair, glass, shadow);
   - background: pure white `#FFFFFF` for shops, the brand background (`brand.json`, skill
     `brand-kit`) for social, or keep the scene for lifestyle shots;
   - a soft contact shadow under the product so it does not float;
   - remove dust, scratches and stray reflections; never change the product's shape, label or
     color;
   - save the layered master: `app.save` with `path` (`<product>_master_<nn>.psd`).
8. **Crops per channel.** On a studio backdrop (nothing to retouch): crop and export in LightCraft
   from the RAW (exact crop, `width`/`height`, screen sharpening low), then reset the crop. From a
   retouched master: PhotoCraft (`image.imageSize` with Lanczos if it must resample), saved as PNG,
   then the final JPEG from LightCraft or as the channel allows. Framing rules in reference ›
   Framing.

   | Channel | Size | Framing |
   |---|---|---|
   | Web shop | 2000 × 2000, white | product centered, about 85% of the frame, same margin on every photo |
   | Web shop portrait | 1600 × 2000 (4:5), white | whole product inside 100 px margins (1400 × 1800), centered, never upscaled; a close-up fills the frame |
   | Social feed | 1080 × 1350 | the brand background or the scene; room for text if an ad |
   | Story / reel cover | 1080 × 1920 | product in the safe area (skill `social-formats`) |
   | Marketplace thumbnail | 1000 × 1000, white | product fills it, nothing else |

   A centered crop that runs past the photo's edge (a wide or reclined product): export the part
   that exists and extend the backdrop with content-aware fill in PhotoCraft; never move the product
   off center and never let the crop shrink.
9. **Fonts**, only when a crop gets text (an ad, a price, a badge), before that text. Follow the
   skill `typography`: fonts from `brand.json` (the name in `fonts.<role>.apps.<app>`), else a
   pair from its reference; check the font in this app with the list command from `docs/APPS.md`
   › Fonts (`typography`, reference › Per app). In PhotoCraft take the style from
   `type.fonts {family}`. Never put text on the web shop and marketplace crops.
10. **Check the files and look at the whole set together.** `image_info` on the results folder
    answers for every file its pixels, `icc`, `ppi` and `bytes`. Every file: the exact size, quality,
    sRGB, the resolution the user's documents use (LightCraft writes 240 ppi; reference › Files),
    no photo left with a crop in LightCraft, and no export older than a later change of its
    photo's settings (export it again). Then a contact sheet of every result (LightCraft
    `export.contactSheet` with `path`, or a FigCraft frame with all of them): same size of the
    product, same color, same shadow. Photos with text: no font warning in the `type.*` results and
    when saving (PhotoCraft; FigCraft `text.missingFonts {}`), then a zoomed `app_screenshot` of the
    text (`typography`, step 7). A fallback font is an error: fix it before handing over.

## Phases

When the session works in phases, the plan takes its phases from this table: each one stops with what the user reviews and waits for their answer. Leave out a phase the job does not need.

| Phase | Deliverable | The user reviews | Done when |
|---|---|---|---|
| `brief` | the series, their reference photos and the channels, from a contact sheet of the set; no photo edited | the contact sheet with the series and references | every photo is in a series with a reference; questions asked once |
| `match` | every series matched to its reference (settings, detail, brightness, color), small previews exported | a contact sheet of the matched previews, and an A/B/C sheet when a series splits | the user chose the color where a series split |
| `retouch` | background, shadow and retouch on layered masters (`.psd`), only when the set needs it | a few masters at 100 % and the set at a glance | no halo, the product unchanged |
| `finals` | every crop per channel at its exact size, the final JPEGs from LightCraft, a contact sheet of the results | the final contact sheet | step 10 and the checklist pass |

## Names

`<product>_<channel>_<nn>.<ext>`, e.g. `mug-blue_shop_01.jpg`, `mug-blue_feed_01.jpg`; or the
user's own scheme (e.g. `<CODE>-<color>-<nn>.jpg` in a folder `<CODE>-<color>`). Color names in
file names in ASCII (no accents). JPG (sRGB) for photos: quality 100 for finals the user hands on,
~85 where the shop needs files under ~500 KB; PNG where a transparent background is asked for.

## Checklist

- [ ] Every series matches its reference; the user's reference colors unchanged (or changed only
      after they chose).
- [ ] The product's color matches across the set (and the real product, if the user gave a reference).
- [ ] No halo or leftover background at the edges; the shadow is soft and consistent.
- [ ] Same framing and margin per channel; exact pixel sizes (no 1599 × 1999), sRGB and the file
      size each channel asks for, read with `image_info`; products centered.
- [ ] Sharp at 100%, no grain, no stair-stepped edges or moiré; no retouch that changes the product.
- [ ] No fallback font: every text is in the planned font (checked in the app and on the export).
- [ ] Type hierarchy readable at phone size (sizes from `typography`, reference › Hierarchy for
      images).
- [ ] Originals untouched; every result in the session's folder; no crop left on a photo.

## At the end

A table: product (series), channel, file, size, fonts (family, style; only photos with text); any
font you replaced with another; the reference photo of each series and the settings you matched
to; what you adjusted on your own (an exposure nudge, a color correction) with the numbers; any
photo that could not be matched well (e.g. too dark to save) and why; what waits for the user's
decision. If files the user may already have sent on changed, say so.
