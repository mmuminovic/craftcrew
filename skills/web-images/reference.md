# Web images reference

Sizes are in pixels. Platform sizes and browser support are as of 2026-12; they change.

## Formats

| Format | For | Not for | Notes |
|---|---|---|---|
| **WebP** | the default for photos and for pictures with gradients; lossless for screenshots and graphics | email; link previews | read by every current browser |
| **AVIF** | photos and large heroes, beside the WebP, when the app writes it | pictures with small text or sharp line art (it smears them at low quality); email; link previews | the smallest file for a photo; slower to make |
| **JPEG** | the fallback for a photo: email, link previews, old systems | transparency; text and line art (halos) | progressive for anything over ~10 KB |
| **PNG** | screenshots, interface, text, flat graphics, anything with a transparent background that cannot be vector | photos (several times heavier than WebP) | an indexed PNG (256 colors or fewer) for flat graphics is far lighter |
| **SVG** | logos, icons, flat illustrations, simple charts | photos; art with thousands of points or effects | sharp at every size; text as outlines; no picture embedded inside |
| **ICO** | `favicon.ico` only | anything else | |

JPEG XL is not delivered for the web: browsers do not show it by default.

Choosing, in order:

1. Can it be vector (a logo, an icon, a flat illustration that exists as vector)? **SVG.** An SVG
   heavier than its PNG, or over ~50 KB for an icon, is exported as PNG or lossless WebP instead.
2. Is it a photo, or does it have photographic parts and gradients? **WebP**, lossy; **AVIF**
   beside it for a hero or a gallery when the app writes it.
3. Is it a screenshot, text, or a flat graphic? **PNG**, or **lossless WebP** when the place
   takes it.
4. Does the place need an old format (email, a link preview, a marketplace upload)? **JPEG** for
   photos, **PNG** for graphics.

Quality, where an app takes a number from 1 to 100: start at 80 for WebP and JPEG photos (75–85
is the usual range; a hero with a face or a product may need 85–90), lower for AVIF (start near
60 and compare); lossless for screenshots. Each app has its own scale (PhotoCraft's JPEG quality
runs 0–12), so judge by the file: its weight from `image_info` and its look at the shown size.

## Sizes

`@1x` is the width the image is shown at; `@2x` is twice that. Heights follow the crop.

| Place | Shown at | `@1x` | `@2x` | Crop |
|---|---|---|---|---|
| Hero, full width | the widest layout | 1600 or 1920 wide | 2560–3200 wide, when the master has it | 16:9, 21:9, or the design's own; a separate portrait crop (4:5, 800 wide @1x) for phones when the subject would be lost |
| Hero, inside the content column | 1200–1280 | 1200–1280 | 2400–2560 | the design's |
| Content image (article, feature) | 640–800 | 800 | 1600 | 3:2 or 16:9 |
| Card or thumbnail | 320–400 | 400 | 800 | 1:1, 4:3 or 3:2, the same for every card |
| Avatar, small logo | 48–96 | as shown | twice that | 1:1 |
| Article header that is also the link preview | 1200 × 630 | 1200 × 630 | 2400 × 1260 | 1.91:1 |

A background picture behind text is cut like a hero and may be compressed harder, because the
overlay hides the loss.

## Weights

| Place | Target | Too heavy |
|---|---|---|
| Thumbnail, card, avatar | under 50 KB | over 100 KB |
| Content image | under 100 KB | over 200 KB |
| Hero | under 200 KB (`@2x` under 400 KB) | over 700 KB |
| Link preview | under 300 KB | over 1 MB |
| Icon PNGs | under 20 KB each | over 50 KB |
| SVG logo or icon | under 10 KB | over 50 KB |

The targets are for the file as delivered. A page's first screen should carry one large image,
not three.

## Link preview

`og.jpg`: **1200 × 630** (1.91:1), JPEG for a photo or PNG for a flat graphic with text, sRGB,
under 300 KB. Every network and messenger reads this size.

- Text and logo inside the middle **630 × 630** square, at least 60 px from every edge: some
  places crop the picture to a square or round its corners.
- A few words only (the page's promise, at most ~8), at 64 px or larger: it is seen as a
  thumbnail a few centimeters wide.
- No small print, no screenshot of the page, no text near the bottom edge where a title bar is
  drawn over it.
- A page with its own preview: `og-<page>.jpg`. The site's default: `og.jpg`.

## Icons

Drawn from the logo's symbol, never the wordmark. All square.

| File | Size | Notes |
|---|---|---|
| `favicon.ico` | 32 × 32 (16 × 16 too, when the app writes several sizes into one file) | redrawn for the small grid: thick shapes, one or two colors, no fine lines |
| `icon.svg` | vector | the same symbol; the modern favicon; text as outlines |
| `apple-touch-icon.png` | 180 × 180 | **opaque** background (a transparent one turns black), no rounded corners (the system rounds them), the symbol at about 70% of the side |
| `icon-192.png` | 192 × 192 | for the web app manifest; may be transparent |
| `icon-512.png` | 512 × 512 | the same |
| `icon-maskable-512.png` | 512 × 512 | opaque, full-bleed background; the symbol inside the middle circle of **80%** of the side (410 px), because the system cuts it to a circle, a squircle or a rounded square |

Check the favicon at 16 × 16 on a light and on a dark tab: it must still read as the brand.

## Export, per app

Examples from `docs/APPS.md` and the apps' command lists; check each with `app_commands` first.
Paths are in the session's folder.

**LightCraft** (photos from the library):

- `app.export` with `ids`, `format` (`"webp"`, `"avif"`, `"jpeg"`, `"png"`), `quality`, `width`,
  `height`, `fit: "widthHeight"`, `sharpen: "screen"`, `sharpenAmount: "low"`, and `dir` (or
  `path` for one photo). `export.presets` lists the presets with their parameters: read the names
  of the color space and metadata options there.
- An exact `path` replaces a file of that name; with `dir` the default is a new name.
- A flat picture made elsewhere can be imported and exported from here when its own app cannot
  write the format or the quality that is needed.

**PhotoCraft** (retouched and composed pictures):

- `image.duplicate` first, and work on the copy: `edit.convertToProfile` with `profile: "srgb"`
  when the document is in another profile, then `image.imageSize` with `width`, `height` and
  `resample: "lanczos"` (the other methods alias fine patterns).
- `app.save` with `path`: the format follows the extension (`.png`, `.jpg`, `.webp`, `.avif`,
  `.ico`); `quality` (0–12) is for JPEG only.
- Its JPEG is 4:2:0 at every quality: a photo that needs a clean JPEG or a chosen WebP quality is
  saved as PNG here and exported from LightCraft.
- `favicon.ico`: a 32 × 32 document saved with the `.ico` extension.

**FigCraft** (designs, screens, the link preview, icons):

- `file.export` with `ids`, `format` (`"png"`, `"jpg"`, `"webp"`, `"svg"`), `path`, and the size
  as `scale` or `size` (`"2x"`, or `{by: "width", value: 1600}`); `quality` (1–100) is for JPG;
  `colorProfile: "srgb"`.
- `file.exportSvg` with `ids` and `path` for a logo or icon (text is written as outlines by
  default).
- `export.add` on a frame adds export settings (a size, a suffix such as `@2x`, a format), and
  `file.exportLayers` with `dir` then writes every layer that has them in one call.

**VectorCraft** (logos, icons, illustrations):

- `document.export` with `path`, `format` (`"svg"`, `"png"`, `"png8"`, `"jpg"`), `artboard`,
  `scale` (pixels per point: 1 and 2), `background`; for SVG the options `outlineText` and
  `minify`.
- `document.exportForScreens` with `folder` and `formats`, one row per file
  (`{format: "png", scale: "2x", suffix: "@2x"}`, or `width` in pixels), writes every artboard at
  every size in one call.
- `document.exportForWeb.preview` returns the bytes and the size a setting would give, without
  writing a file.
- Its WebP is lossless only: right for flat art, far too heavy for anything photographic.

An app that refuses a format (AVIF, ICO) or has no quality for it: deliver the nearest format it
does write, and say so. Never use a program outside the apps to convert.

## Alt text and `alt.md`

- Say what the picture shows and what it does on the page, as you would to someone on the phone:
  "A walnut desk seen from the side, with the cable tray open".
- 10–125 characters; the page's language; a keyword only where it is the natural word.
- No "image of", "picture of", no file name, no list of keywords.
- A picture of text: the alt is that text. A chart: its conclusion ("Churn fell from 6% to 3.5%
  after March").
- A linked picture or an icon button: the alt names where it goes or what it does ("Open the
  menu").
- Decoration (a pattern, a divider, a picture that repeats the text beside it): empty alt.

```markdown
# Web images: <site or page> · <language>

| Image | Files | Shown at | Weight (1x / 2x) | Alt text | Loads |
|---|---|---|---|---|---|
| Hero | `hero-oak-desk@1x.webp`, `@2x.webp`, `@1x.avif`, `@2x.avif` | 1600 × 900 | 148 KB / 362 KB | A walnut desk seen from the side, with the cable tray open | at once |
| Divider | `wave-divider.svg` | 1600 × 80 | 2 KB | (decorative) | lazily |

Link preview: `og.jpg` (1200 × 630, 212 KB)
Icons: `icons/` (favicon.ico, icon.svg, apple-touch-icon.png, icon-192.png, icon-512.png, icon-maskable-512.png)

Notes: <what could not reach 2x or its weight, and why>
```

## For whoever builds the page

Hand this over with the files; it is what makes them work:

- Every `<img>` has `width` and `height` (the `@1x` numbers) so the page does not jump while it
  loads, and its `alt`.
- The two sizes go in `srcset` (`<name>@1x.webp 1x, <name>@2x.webp 2x`); the formats in a
  `<picture>` with the newest first (AVIF, then WebP) and the JPEG or PNG as the `<img>` inside.
- The hero loads at once, with `fetchpriority="high"` and no lazy loading; every image below the
  first screen has `loading="lazy"` and `decoding="async"`.
- The link preview: `og:image` with the full address of `og.jpg`, `og:image:width` 1200,
  `og:image:height` 630, `og:image:alt`, and `twitter:card` set to `summary_large_image`.
- The icons: `<link rel="icon" href="/favicon.ico" sizes="32x32">`, `<link rel="icon"
  href="/icon.svg" type="image/svg+xml">`, `<link rel="apple-touch-icon"
  href="/apple-touch-icon.png">`, and the 192 and 512 icons in the web app manifest, the maskable
  one with `"purpose": "maskable"`.

Adapted from the `image` skill of marketingskills by Corey Haines and the image checklist of
claude-seo by AgriciDaniel (MIT; the licenses are in NOTICE.md next to this file).
