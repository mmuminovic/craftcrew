# Product photos: settings and lessons

From a real shoot (2026-10, RAW strollers and car seats, LightCraft 0.14 and PhotoCraft 0.16): what
went wrong and what to do instead. Command and setting names are examples from those versions —
check them with `app_commands` for the installed one.

## Settings

| What | Value | Why |
|---|---|---|
| Noise reduction (luminance) | 25 | the defaults (0) leave sensor noise in lifted shadows and on the backdrop; 40 makes fabric look plastic |
| Sharpening amount | 30 | the default (40) with masking 0 sharpens the noise too |
| Sharpening masking | 50 | sharpens edges, not flat areas; measured −27% noise on dark fabric, −48% on the backdrop |
| Grain | 0 | — |
| Output sharpening of a downsized export | for the screen, low | without it the layout is ~20% softer than a Lanczos resize; with it, as detailed with less noise |
| Final JPEG | quality 100, sRGB, 4:4:4 | from LightCraft's export |

In LightCraft 0.14 these were `develop.set` with `values` such as `detail.nrLuminance`,
`detail.sharpenAmount`, `detail.sharpenMasking`; copying a reference: `library.select` (`ids`,
`active`), `develop.copy`, then `develop.paste` with the other `ids`; an export at a size:
`app.export` with `width`, `height`, `fit: "widthHeight"`, `sharpen: "screen"`, `sharpenAmount: "low"`.

## Quality

- **Scaling in PhotoCraft with Free Transform** gave stair-stepped edges and moiré on fabric (it
  point-samples). Downscale in LightCraft's export from the RAW; if PhotoCraft must resample, use
  `image.imageSize` with `resample: "lanczos"` (Bicubic Sharper and Automatic alias like Free
  Transform).
- **PhotoCraft's JPEG is 4:2:0 even at quality 100**, and its `doc_export` through the bridge
  ignored the quality (came out ~q90). Final JPEGs come from LightCraft; from PhotoCraft save PNG.
- **"Pixelated" or grainy exports** were not grain (it was 0) but sensor noise lifted by exposure
  and shadows, then sharpened with masking 0: the detail settings above fix it.

## Framing

- **A crop must be exactly the output's aspect ratio in whole source pixels** (4:5: 4k × 5k), or the
  export comes out one pixel short (1599 × 1999).
- **LightCraft does not upscale.** A product that needs a scale just above 1.0 comes out a few
  pixels small: cap the scale at 1.0; the product then ends a few pixels inside the margin, which is
  fine.
- **A centered crop taller (or wider) than the photo** (wide or reclined products): LightCraft
  silently shrank the crop, so the product came out too big and cut; moving the crop instead put
  products up to 385 px off center. Do this: export the part of the photo that exists, place it
  centered on the full canvas in PhotoCraft and fill the missing backdrop with content-aware fill
  (seamless on a studio sweep).
- **Select Subject took cardboard boxes at the frame's edge or the backdrop's edge** on about one
  photo in ten. Select the object inside the middle of the frame instead (`select.object` with a
  `rect`), and look at every box before cropping.
- **Close-ups** (the product cut by the photo's edge) fill the whole frame; keep the margin only on
  a side where the product is not cut, if the crop allows. A close-up inside the margins on white
  looks wrong.

## Color

- **Same settings, different hue.** On a beige fabric LightCraft rendered 4 of 13 frames olive
  (Lab hue ~65°) and 9 pink-taupe (~41°), with identical settings and EXIF, while the camera JPGs
  agreed. White balance was not the cause; tint fixed the fabric but turned the white backdrop pink;
  the HSL mixer barely moves a low-chroma fabric. **Color Grading midtones** (hue ~330, saturation
  22–31, balance −17…−40, tuned per photo) matched them.
- **The user's reference was among the off frames.** It was "fixed" without asking, and the user
  then chose the other look. Show A/B/C and ask before changing a reference's color.
- Differences also come from content (boxes, black bases, close-ups) and from a camera JPG that is
  itself off: confirm by eye before correcting.
- A re-shoot of the same color later in the day came out brighter; a small exposure nudge (until
  the backdrop's level equals the series') matched it.
- The user may tweak a photo after the sync: keep the tweak, and export again what was exported
  before it.

## Files

- Camera JPGs share names with the exports: never export into the shoot's folder.
- LightCraft writes 240 ppi and no ICC profile into a JPEG; set the resolution the user's documents
  use (e.g. 300 ppi) and sRGB when the user needs them, without changing the pixels.
- Photos the user moved to LightCraft's Recently Deleted keep their settings and can still be
  selected, edited and exported by id.
- A zip or folder the user made from earlier exports goes stale after a later fix: tell them, do
  not touch it.
- Comparison and scratch files go to the session's `work/`; remove nothing of the user's.
