---
name: product-photo
description: Turn product photos into a consistent set for a web shop, social media and ads - develop and match them in LightCraft, clean or white backgrounds, shadow, retouch and crops per channel in PhotoCraft - without touching the originals. Use it when the user gives product photos to edit, asks for e-commerce or catalog images, packshots, or a matching photo set.
---

# Product photos

The set must look like one shoot: same light, same color, same framing, the product's true color.

## Steps

Check every command and its parameters with `app_commands` for the installed version first. The
originals are never changed: work on copies, write results to the session's folder.

1. **Look at the set.** Open the photos (LightCraft: a library in the session's folder,
   `app.newLibrary` with `path`, then `library.import` with `paths` and `mode: "copy"`). Note the
   exposure, white balance and background of each, and which photo looks the most right: that is
   the reference.
2. **Match them (LightCraft).** Fix exposure and white balance on the reference so the product's
   color is true (a white or grey part of the product or background is neutral). Copy those
   settings to the others (find the commands with `app_commands`, filter `"sync copy settings
   preset"`), then correct the ones that still differ. Look at them side by side with
   `app_screenshot`.
3. **Export the developed photos** (`app.export` with `ids`, `format: "tiff"` or `"png"`, `dir` in
   the session's folder) for retouching.
4. **Background and retouch (PhotoCraft).** For each photo (`app.open` with `path`):
   - select the product (filter `"select subject mask"`), refine the edge (hair, glass, shadow);
   - background: pure white `#FFFFFF` for shops, the brand background (`brand.json`, skill
     `brand-kit`) for social, or keep the scene for lifestyle shots;
   - a soft contact shadow under the product so it does not float;
   - remove dust, scratches and stray reflections; never change the product's shape, label or
     color;
   - save the layered master: `app.save` with `path` (`<product>_master_<nn>.psd`).
5. **Crops per channel**, from the master (new documents or exports with `app.save`):

   | Channel | Size | Framing |
   |---|---|---|
   | Web shop | 2000 × 2000, white | product centered, about 85% of the frame, same margin on every photo |
   | Social feed | 1080 × 1350 | the brand background or the scene; room for text if an ad |
   | Story / reel cover | 1080 × 1920 | product in the safe area (skill `social-formats`) |
   | Marketplace thumbnail | 1000 × 1000, white | product fills it, nothing else |

6. **Fonts**, only when a crop gets text (an ad, a price, a badge), before that text. Follow the
   skill `typography`: fonts from `brand.json` (the name in `fonts.<role>.apps.<app>`), else a
   pair from its reference; check the font in this app with the list command from `docs/APPS.md`
   › Fonts (`typography`, reference › Per app). In PhotoCraft take the style from
   `type.fonts {family}`. Never put text on the web shop and marketplace crops.
7. **Look at the whole set together** (a contact sheet: LightCraft `export.contactSheet` with `path`,
   or a FigCraft frame with all of them): same size of the product, same color, same shadow.
   Photos with text: no font warning in the `type.*` results and when saving (PhotoCraft;
   FigCraft `text.missingFonts {}`), then a zoomed `app_screenshot` of the text (`typography`,
   step 7). A fallback font is an error: fix it before handing over.

## Names

`<product>_<channel>_<nn>.<ext>`, e.g. `mug-blue_shop_01.jpg`, `mug-blue_feed_01.jpg`; JPG
(quality ~85, sRGB) for photos, PNG where a transparent background is asked for. Web shop files
under ~500 KB where the shop needs it.

## Checklist

- [ ] The product's color matches across the set (and the real product, if the user gave a reference).
- [ ] No halo or leftover background at the edges; the shadow is soft and consistent.
- [ ] Same framing and margin per channel.
- [ ] Sharp at 100%; no retouch that changes the product.
- [ ] No fallback font: every text is in the planned font (checked in the app and on the export).
- [ ] Type hierarchy readable at phone size (sizes from `typography`, reference › Hierarchy for
      images).
- [ ] Originals untouched; every result in the session's folder.

## At the end

A table: product, channel, file, size, fonts (family, style; only photos with text); any font
you replaced with another; the reference photo and the settings you matched to; any
photo that could not be matched well (e.g. too dark to save) and why.
