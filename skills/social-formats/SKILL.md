---
name: social-formats
description: For social media posts, stories, reels, thumbnails or covers, or "all formats" of a visual - sizes, safe zones and export settings for Instagram, TikTok, YouTube, Facebook, LinkedIn, X and Pinterest, every format from one master, and a check of each file before the user publishes.
---

# Social formats

The sizes, safe zones and export settings are in [reference.md](reference.md) (as of 2026-10;
platforms change them, so say in the summary which ones you used, and if the user names a newer
spec, theirs wins).

## Steps

1. **Which formats.** The platforms the user named, else ask yourself what the campaign needs and
   say what you chose. One file per format; do not stretch one into another. TV, a screen in a
   public place or a website's hero video: reference › Broadcast, public screens and web heroes.
2. **Brand and concept.** If `brand.json` is in the session's folder (skill `brand-kit`), use its
   colors, fonts and logo. What the visual says and which layout it follows come from the skill
   `ad-creative` (`concepts.md`); how it is laid out, sized and checked from the skill
   `graphic-design`, for every format.
3. **Fonts**, before any text. Follow the skill `typography`: fonts from
   `brand.json` (the name in `fonts.<role>.apps.<app>`), else a pair from its reference; check
   the font in this app with the list command from `docs/APPS.md` › Fonts (`typography`, reference
   › Per app). Every format uses the same fonts and styles; a smaller
   format gets smaller sizes from that reference (› Hierarchy for images), never another font.
4. **One master, then the formats.** Design the master once, in the tallest format you need
   (usually 9:16) or the one the user cares most about. Then make each other format as its own
   frame or document and *re-lay out* it: move and resize the parts, do not just scale or crop.
   - **Stills, layouts:** FigCraft — one frame per format (`frame.create` with `width`/`height` or
     a `preset`; check with `app_commands`, filter `"frame"`), auto layout so the parts move, then
     `file.export` per frame (`ids`, `format`, `path`). VectorCraft works the same with artboards.
     Many frames or sizes go out in one call instead (step 7).
   - **Photos:** PhotoCraft — a document per format (`file.new` with `width`, `height`), the photo
     brought in (`app.open` it, then `layer.copyToDocument` into the new document; skill
     `craftcrew-basics` › Placing an image into PhotoCraft) and cropped for that format.
   - **Video:** EffectCraft — a composition per format (`comp.new` with `width`, `height`), then
     the render queue; or FilmCraft — a sequence per format (`file.newSequence` with `width`,
     `height`, `fps`), then `file.exportMedia`. The skill `promo-video` has the rest.
   Check every command and its parameters with `app_commands` for the installed version first.
5. **Safe zones.** In every vertical format keep text, logo, faces and the CTA inside the safe
   area from the reference: the platform's buttons, captions and profile name cover the rest. A
   background may run under them.
6. **Look at each one.** `app_screenshot` (or open the export) for every format: is the text
   readable at phone size, is anything important cut or covered, is the logo there? Then the fonts:
   the app's missing-fonts check (FigCraft and VectorCraft `text.missingFonts {}`, PhotoCraft the
   `warnings` of `type.*` and of saving) and a zoomed `app_screenshot` of the text (`typography`,
   step 7). A fallback font is an error: fix it before handing over.
7. **Export** with the reference's settings and names:
   `<campaign>_<platform>-<placement>_<w>x<h>.<ext>`, e.g. `spring_instagram-reel_1080x1920.mp4`,
   `spring_youtube-thumbnail_1280x720.jpg`. New versions get `-v2`, never over an older file.
   A set of stills goes out in one call, named after its frames, artboards or layouts, so name
   those as the files first:
   - **FigCraft:** give each frame its export setting once (`export.add` with `ids` and `setting`:
     `format`, `size` such as `"2x"` or `"1080w"`, `suffix`, `colorProfile: "srgb"`), then
     `file.exportLayers` with `dir` writes every frame in every setting.
   - **VectorCraft:** `document.exportForScreens` with `folder` and `formats` (rows of `format`,
     `scale` or `width`, `suffix`, `quality`) writes every artboard in every row;
     `document.exportPresets.list` shows the ready sets and `exportPreset` uses one.
   - **DesignCraft:** `file.exportBatch` with `dir` and a `job` (`versions`: rows of `name`,
     `format`, `ppi`, `quality`) writes every layout in every version; `file.exportPresets` lists
     the ready ones and `preset` uses one; `dryRun: true` lists the files first.
   Then `image_info` on the folder: every file is there at its exact size.
8. **Before the user publishes**, when the files go straight to the platforms (asked for "ready
   to post", captions or an upload sheet, or the last step of a campaign):
   [publishing.md](publishing.md). Every file is measured against its platform's limits (video
   with the hub's media tools, images with `image_info`), each platform gets its own title and
   text, and `publish.md` holds what the user copies and the choices that are theirs. CraftCrew
   never uploads or posts.

## Checklist

- [ ] Every requested format, exact pixel size (`image_info` on the folder of the exports reads
      each image's pixels, color profile and bytes).
- [ ] Nothing important outside the safe area; nothing cut at the edges.
- [ ] No fallback font: every text is in the planned font (checked in the app and on the export).
- [ ] Type hierarchy readable at phone size (sizes from `typography`, reference › Hierarchy for
      images).
- [ ] Each format re-laid out and checked at phone size (`graphic-design` › Look, fix, look again).
- [ ] Contrast: text readable on its background (the brand's text/background pair).
- [ ] Logo and CTA visible in every format.
- [ ] Files named as above, in the session's folder.
- [ ] Going straight to the platforms: `publish.md` written, no file failing its platform's
      limits (publishing.md › Checks).

## At the end

A table: format, size, file, fonts (family, style per role), and anything you had to change
between formats (e.g. "headline on two lines in 1:1"). Then every font you replaced with another
and why.

The safe band and the note on sounds are adapted from marketingskills by Corey Haines (MIT; the
license is in NOTICE.md next to this file); the sources of the ready-to-publish check are named at
the end of publishing.md.
