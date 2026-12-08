---
name: web-images
description: For images that go on a website (a hero, content pictures, a link preview or OG image at 1200 x 630, a favicon and app icon set) - the format per image (WebP, AVIF, JPEG, PNG, SVG), the display size with a 2x file, weight targets, names and alt text, in web/ with og.jpg, the icons and alt.md.
---

# Web images

An image on a page is paid for on every visit: its weight slows the page and its missing text
hides it from search and from people who cannot see it. The work is to hand over each image at
the size it is shown, in the lightest format that still looks right, with a name and a
description. Formats, sizes, weights, the icon set and each app's export commands are in
[reference.md](reference.md).

Only the apps make and export the files. Check every command and its parameters with
`app_commands` for the installed version first (filter `"export"`, `"size"`, `"save"`): the
formats an app writes change between versions.

## Steps

1. **List the images** before exporting anything, one row each: the name, where it sits on the
   page (hero, content, thumbnail, logo, link preview, icon), **the width it is shown at** in CSS
   pixels, what it is (a photo, a graphic with text, a screenshot, a logo or icon, something with
   a transparent background) and its master file. The shown width comes from the design (skill
   `ui-screens`, the frame's size) or the user; without either, take the sizes in the reference
   and say so. When this message may ask (your instructions say so), the quick quiz (skill
   `craftcrew-basics` › Material, references and quick questions) asks for the page or its design
   and the site's content width, and as `files` for the masters and the logo as a vector.
2. **Start from the master**: the raw photo, the layered document, the vector logo. Never from a
   file that was already compressed, and **never upscale**: when the master is smaller than the
   2x size, the 2x file is the master's own size and the summary says which images need a larger
   original.
3. **The format** for each image (reference › Formats): a photo is WebP, with AVIF beside it when
   the app writes it; a screenshot or a graphic with text is PNG or lossless WebP; a logo, an icon
   or a flat illustration is SVG; a link preview is JPEG or PNG, never anything newer. Add a JPEG
   or PNG beside a WebP only when the place needs it: email, a link preview, a system the user
   names.
4. **Two sizes**: `@1x` at the shown width and `@2x` at twice that, the same crop. A full-width
   hero is cut for its widest layout (reference › Sizes). The crop keeps the subject where the
   layout expects it, and leaves calm space where text will sit over the picture.
5. **Export in the app that holds the master** (reference › Export, per app), into `web/` in the
   session's folder, in sRGB, without camera and location metadata:
   - a photo from LightCraft, at the size, with screen sharpening (skill `product-photo` has the
     settings);
   - a retouched or composed picture from PhotoCraft, resized on a **duplicate** of the document
     with `image.imageSize` and `resample: "lanczos"`, saved under the new name; the master stays
     as it was;
   - a design from FigCraft or VectorCraft: the frame or artboard at 1x and 2x;
   - a logo or icon as SVG, with its text as outlines and no picture embedded inside it.
6. **The link preview**, `og.jpg`, 1200 × 630: the page's promise in a few large words, the logo,
   one picture; everything that matters inside the middle (reference › Link preview), because
   some places crop it to a square. One per page that will be shared; a page without its own gets
   the site's default. It is a design of its own (skills `graphic-design` and `copywriting`), not
   the hero cut down.
7. **The icons** from the logo's simplest form, in `web/icons/` (reference › Icons): a small
   favicon redrawn for 16 and 32 pixels (no fine lines, no wordmark), the vector icon, the touch
   icon on an opaque background, and the two app icons, one of them with its shape kept inside
   the safe zone for masks.
8. **Measure every file** with `image_info`, all paths in one call: the width and height are
   exactly the planned ones, the format is the planned one, the file has no alpha where none is
   wanted, the profile is sRGB, and the bytes are within the target for its place (reference ›
   Weights). A file it does not read (an SVG, an ICO) is opened in its app and checked there. Too
   heavy: lower the quality one step, or change the format, and export again; never shrink the
   size below the plan to hit a weight.
9. **Look at each one** at the size it is shown, with `app_screenshot` or by opening the export:
   bands in a gradient or a sky, halos around text and edges, blocks in a face, a soft logo. A
   visible defect is fixed by raising the quality or changing the format, even when the weight
   then misses its target; say so.
10. **Write `alt.md`** in `web/` (reference › Alt text and `alt.md`): one row per image with its
    files, the shown size, the weight, the alt text, and whether it loads at once (the hero) or
    lazily. The alt text is in the page's language and describes what the picture shows and does
    there; a picture that only decorates gets an empty alt and the note "decorative".

## Files

```text
web/
  <name>@1x.webp   <name>@2x.webp      one pair per image, each format it is given in
  og.jpg                               1200 × 630; og-<page>.jpg when pages have their own
  icons/favicon.ico  icons/icon.svg  icons/apple-touch-icon.png
  icons/icon-192.png  icons/icon-512.png  icons/icon-maskable-512.png
  alt.md
```

Names in lowercase ASCII, words joined by hyphens, saying what the picture shows
(`oak-desk-side-view@2x.webp`, not `IMG_4032.webp` or `hero-final-new.webp`). Never write over a
delivered file: a changed image is exported again under the same name only in a new folder
`web-v2/`, with `alt.md` updated.

## Checklist

- [ ] Every image has a row in `alt.md`: files, shown size, weight, alt text, loading.
- [ ] `@1x` is the shown size and `@2x` twice it; nothing was upscaled (or the summary names it).
- [ ] The format fits the content: no photo as PNG, no text screenshot as a low-quality JPEG, no
      logo as a raster where a vector exists.
- [ ] Width, height, format, alpha and bytes of every file read back with `image_info`.
- [ ] Every file within its weight target, or the reason it is not.
- [ ] sRGB; no camera or location data in the files.
- [ ] `og.jpg` is 1200 × 630, readable as a small thumbnail, its text and logo in the middle.
- [ ] The whole icon set is there, the favicon readable at 16 pixels, the maskable icon inside
      its safe zone, the touch icon opaque.
- [ ] Alt text in the page's language, without "image of", not a list of keywords; decorative
      pictures marked.
- [ ] Each export looked at, at the size it is shown: no bands, halos or blocks.

## At the end

The table from `alt.md` (file, shown size, format, weight against its target), the folder, what
the page's markup needs for them (reference › For whoever builds the page), every image that
could not reach 2x or its weight and why, and which format an app could not write.

Adapted from the `image` skill of marketingskills by Corey Haines and the image checklist of
claude-seo by AgriciDaniel (MIT; the licenses are in NOTICE.md next to this file).
