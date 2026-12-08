---
name: craftcrew-basics
description: For any task that opens, edits, exports or moves files in the ArtCraft apps (VectorCraft, PhotoCraft, FilmCraft, FigCraft and the others) - how to work through the CraftCrew tools, which app makes which deliverable, and how to get better material from the user or the web.
---

# Working through CraftCrew

You drive the user's ArtCraft apps only through the `craftcrew` MCP tools. Do not start the apps
yourself and do not use other programs in their place.

## Steps

1. `apps_list`: which apps this task may use and whether they run. It starts nothing; an app
   starts the first time a tool names it, so touch only the apps the task needs.
2. `app_commands` for each app you work in. Without `filter` you get the ids; then ask for the
   parameters of the ones you need with `filter` (several words at once, e.g. `"export save"`).
   Commands differ from app to app and from version to version.
3. `app_execute` runs a command. Always give file paths: a command without a path may open a
   dialog. Use `app_ui` only when no command does the job.
4. `app_inspect` and `app_screenshot` after every important change: check that the result looks
   right, fix it if not, and look again.
5. `transfer` moves a file from one app to another in one call (export, then open or place); with
   `from_file` it places or opens a file you already have.
6. `workspace_info` says where files go: the task's or session's folder, and the exchange folder.

## Which app for what

| deliverable | app | native file | hand over as |
|---|---|---|---|
| logo, icon, illustration, vector graphic | VectorCraft | `.vectorcraft` | SVG, PDF, PNG |
| photo retouch, composite, ad image | PhotoCraft | `.psd` | PNG, JPEG, PSD |
| photo grading of many shots | LightCraft | library | JPEG, TIFF |
| brochure, flyer, magazine page, print layout | DesignCraft | `.designcraft` | PDF (print), PNG |
| UI screens, prototype, app-store frames | FigCraft | `.figcraft` | PNG, SVG, PDF |
| motion graphics, animated ad | EffectCraft | project | MP4, GIF, Lottie |
| video edit, captions | FilmCraft | project | MP4, a poster frame PNG |
| music, sound, voice mix | SoundCraft | `.scraft` | WAV, FLAC |
| presentation, pitch deck, slides | DeckCraft | `.deckcraft` | PPTX, PDF, PNG per slide |
| spreadsheet, data, budget, chart data | GridCraft | `.xlsx` | XLSX, CSV, PDF |
| proposal, brief, report, letter, one-pager text | WordCraft | `.docx` | DOCX, PDF |
| final PDF: combine, order pages, protect, check | PdfCraft (no window: works on files in the task folder) | `.pdf` | PDF |
| technical drawing, floor plan, dieline | CADCraft | `.dxf` | PDF, DXF, DWG, SVG |
| 3D model of a product or part | SolidCraft | `.sc` | STEP, STL, 3MF, OBJ, renders |
| paint textures and labels on a 3D model | TextureCraft | `.tcraft` | GLB, USDZ, OBJ, texture maps |
| procedural material (metal, wood, fabric) | MaterialCraft | `.sbs` | texture maps, `.mcmat` |

What each app reads and writes, and the usual way between apps: [reference.md](reference.md).

## Files

- Save every file you make in the task's or session's folder. Keep versions as `-v1`, `-v2`
  instead of writing over a file: writing over one needs the user's approval.
- Name files after what they are and where they go: `<project>_<what>_<size>.<ext>`.
- Always give a path to save, export and open commands: without one many apps open a file dialog
  that blocks the app until a person closes it.
- An app that works without its window (PdfCraft) sees only the task folder: export or copy the
  files there first. `transfer` does not reach it; export a file and open it with the app's tools.
- Check every image you export with `image_info {paths: [<the files or their folder>]}`: per file
  the exact `width` and `height` in pixels, `format`, `mode` (rgb, gray, cmyk…), `bits`, `ppi`,
  `icc` (the embedded color profile; `null` means none), `alpha` and `bytes`, read from the file
  itself. It works in every permission mode and on the user's material too. A screenshot shows
  how a file looks, not what it is; a shell tool is not needed for this.

## Versions and variants

A version is an earlier state of the same work to go back to; a variant is another take of it to
choose from. Make a version before every step that cannot be taken back (flattening, resampling,
a crop that deletes pixels, a removal or a fill, a background cut away, text turned into outlines,
a color or style replaced everywhere), and name it after the state it holds ("v1 light and
color"), not after the time. Check the commands with `app_commands` first.

| App | A version | A variant |
|---|---|---|
| Every app | a saved copy `…-v<n>.<ext>`; the work goes on in the next one | `…_a.<ext>`, `…_b.<ext>` |
| LightCraft | `version.create` with `name`; back with `version.restore` with `index` (`history.list` shows them) | `photo.virtualCopy` with `name`: the same file with settings of its own |
| PhotoCraft | `history.newSnapshot` with `name`, back with `history.selectSnapshot`; a snapshot lives only while the document is open, so save `-v<n>.psd` too | `layerComp.new` with `name`, shown with `layerComp.apply`: which layers show, where and how, kept in the document |
| FigCraft | `file.saveVersion` with `name`; `version.list`, back with `version.restore` | the frame or page duplicated beside the original |

- Before a risky step both exist: the saved file and the version.
- Variants go to the user side by side, named; keep the ones not chosen until they say otherwise.
- Say in the summary which version holds which state.

## Placing an image into PhotoCraft

With its window, PhotoCraft refuses the Place commands (File › Place Embedded, Place Linked) and
its official `doc_place` tool, because they read a path. One call does it: `transfer` with
`from_file` (the image), `to_app: "photocraft"` and `as: "place"` puts it into the active document,
centred, as a new layer. By hand, when you need another place or several images at once:

1. `app_call` with the method `app.open` and `path`: the image opens as a document of its own.
2. `app_inspect`: the indexes of the open documents (the target and the one just opened).
3. `app_execute` `layer.copyToDocument` with `document` (the target's index), `source` (the opened
   image's index) and `center: true`, or `at: [x, y]` for the point its centre lands on; `name`
   names the new layer.
4. Close the opened image: `file.close` with `document` (its index) and `save: "discard"`. The
   file itself is untouched; closing may ask for the user's approval.
5. Scale, rotate and mask the new layer in the target (`edit.transform`), then `app_screenshot`.

Several images: open them all, copy each over, close them at the end. JPEG from PhotoCraft:
`app.save` takes `quality` 0–12 (12 the best), not 0–100.

## Material, references and quick questions

Real material beats invention: a design built on the user's product photo, logo or footage, or on
a good reference, is many times better than one drawn from nothing. Before you start, ask
yourself: what would make this result much better, and is it in the material folders?

1. **The user's own material first**: the folders under `## Material` in your instructions and
   the session's folder (earlier results, `brand.json`). Use what is there.
2. **Missing and it matters a lot** (the real product, the logo, the app's screens, footage, a
   voice the brand uses, an example the user likes): when this message may ask (your
   instructions say so), ask in the quick quiz as a `files` question with a one-line `why` ("With
   a photo of the real bottle the ad shows your product, not a generic one"). The same quiz takes
   a `choice` question when the work can go two or three clearly different ways (a playful or a
   premium look, a face or a demo). Each skill names what is worth asking for in its domain. Ask
   only about what changes the result; never about what you can decide or find yourself.
3. **Not given, or the user said to go on without it:** find a reference, template, mock-up,
   stock photo, footage, sound or font on the web and work from it rather than from nothing:
   - search for free-to-use sources: Unsplash, Pexels, Pixabay (photos, video), Openverse and
     Wikimedia Commons (photos, illustrations, sounds), Freesound (sounds; check each sound's
     license), Google Fonts (fonts);
   - read the license on the source page: prefer CC0 or "free for commercial use"; CC BY means
     the author is credited in the hand-over; no "editorial use only" in an ad;
   - download with `fetch_file` (`url`, a `name`, `source` = the page it was on, `license`); it
     goes to the references folder with a line in `SOURCES.md`;
   - edit it in the apps (crop, retouch, recolor, place into the layout, re-time a clip) so the
     result is the user's, not the stock file;
   - a reference you only look at (a layout, a pace, a style) is described in your notes, never
     copied.
4. **Never:** a watermarked or preview image, another brand's logo, product or campaign, a real
   person's face for an ad without a model release, fonts or music without a license that covers
   the use, or stock standing in for the user's own product as if it were the real thing.
5. **Say it in the answer:** what came from the user, what from the web (source and license, from
   `SOURCES.md`), and which material would make the next version better.

## When something is refused

Risky actions (quitting, closing without saving, writing over a file, deleting) may need the
user's approval or be denied. If one is denied, do not look for a way around it: say what you
need and why.

Feedback on a file you delivered ("make it pop", "the logo is too small"): use the skill `revision-notes` before you change anything.

## At the end

A short summary: what you made, in which apps, the paths of the results, and what did not work.
