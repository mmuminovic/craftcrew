---
schema_version: 1
iteration: 1
intent: initial
summary: New built-in skill `web-images` (SKILL.md, reference.md) for site images, the link preview, the icon set and alt text; every app command it names was checked against the stored installed command lists. Commit fb7d59d on crew/ext-skills-marketing.
created_at: 2026-12-08T00:34:37Z
criteria_met: [1, 2, 3]
follow_ups:
  - "`image_info` is named by its contract name (image area, wave 1). It is not a hub tool on this branch, and the skills test only checks backticked words that start with `app_` or `apps_`, so it passes here; after the merge the tool must exist under exactly that name. Its brief lists PNG, JPEG, WebP, TIFF, GIF, PSD and AVIF/HEIC, so the skill tells the agent to open SVG and ICO files in their app instead."
  - "PhotoCraft `app.save` is a method of the control channel, not a command of `engine.commands`, so it is not in the stored list: it is taken from `docs/APPS.md` (lines 1070 and 1211) and from the existing skill `product-photo`. The same lines are the only source for `.avif` and `.ico` by extension; the installed list confirms `ico` and `webp` only as Export As preset formats."
  - "LightCraft's `app.export` is in the installed list without parameters (a UI command): its formats (`webp`, `avif`, `jxl`) and `fit`, `sharpen`, `sharpenAmount` come from `docs/APPS.md` (line 1470, 1347) and `skills/product-photo/reference.md`. I did not find the parameter names for the color space and the metadata, so the skill sends the agent to `export.presets` to read them."
  - "The stored FigCraft list is for 0.18.1 while the installed bundle is 0.19.0 (no list stored for it yet)."
  - "Not checked on real files: whether PhotoCraft writes several sizes into one `.ico`, and the weights the suggested quality numbers give. The skill says to judge by the measured file."
---

## What was done

- **`skills/web-images/SKILL.md`**: ten steps. List the images with the width each is shown at; start from the
  master and never upscale; choose the format per image; two sizes, `@1x` and `@2x`; export in the app that holds
  the master, in sRGB, without camera data; the link preview `og.jpg` at 1200 × 630 as a design of its own; the
  icon set; measure every file with `image_info`; look at each at the shown size; write `alt.md`. Then the file
  layout (`web/<name>@1x|2x.<ext>`, `og.jpg`, `icons/…`, `alt.md`), the naming rule, a checklist and the summary.
- **`skills/web-images/reference.md`**: formats (WebP, AVIF, JPEG, PNG, SVG, ICO; what each is for and not for) and
  the order of choosing; starting quality; sizes per place; weight targets per place; the link preview (safe middle
  square, text size); the six icon files with sizes and the maskable safe zone; export commands for LightCraft,
  PhotoCraft, FigCraft and VectorCraft; alt text rules and the `alt.md` format; what the page's markup needs.
- It names no program, service or key. Converting outside the apps is forbidden in so many words; an app that
  cannot write a format delivers the nearest one and the summary says so.
- `crates/core/src/skills.rs`: the `web-images` entry in `BUILTIN`, after `copywriting` (my block after
  `ad-creative`). No companion: it sets no text.
- `skills/NOTICE.md` (my section): `web-images`, marketingskills `image` and claude-seo `seo-images`, with
  `Copyright (c) 2026 agricidaniel` from the plugin's LICENSE file.
- `skills/ui-screens/website.md`: two lines pointing to the skill. `docs/GUIDE.md`: one bullet and the attribution.

## How formats and commands were checked (criterion 1)

- **Installed lists.** CraftCrew stores each installed version's command list in the `capabilities` table of
  `~/.craftcrew/craftcrew.db`. I opened the database read-only (`mode=ro&immutable=1`), copied the newest list of
  each app to my scratch folder and changed nothing. Versions: PhotoCraft 0.23.1, VectorCraft 0.24.1, LightCraft
  0.21.1, FigCraft 0.18.1, DesignCraft 0.22.0. No app and no `<app>-cli` was started.
- **A script** (`/private/tmp/claude-501/s/181451958278/scratchpad/ext-skills-marketing/w1/check_commands.py`)
  takes every backticked `a.b` command from the two files and looks it up: all 13 distinct commands exist
  (`image.imageSize`, `image.duplicate`, `edit.convertToProfile` in PhotoCraft; `app.export`, `export.presets` in
  LightCraft; `file.export`, `file.exportSvg`, `export.add`, `file.exportLayers` in FigCraft; `document.export`,
  `document.exportForScreens`, `document.exportForWeb.preview` in VectorCraft). `app.save` matched only
  DesignCraft's list; for PhotoCraft see the follow-up.
- **Parameters read from those lists**: PhotoCraft `image.imageSize` (`resample` has `lanczos`),
  `edit.convertToProfile` (`profile` has `srgb`); FigCraft `file.export` (`format` png, jpg, svg, pdf, webp;
  `size` as `2x` or `{by, value}`; `quality` for JPG 1–100; `colorProfile` with `srgb`) and `file.exportSvg`
  (text as outlines by default); VectorCraft `document.export` (`format` with svg, png, png8, jpg, webp; `scale` in
  pixels per point; `background`; SVG options `outlineText`, `minify`; "lossy WebP isn't available yet: written
  lossless"), `document.exportForScreens` (`folder`, `formats` rows with `format`, `scale`, `width`, `suffix`).
- **`docs/APPS.md`**: line 922 (VectorCraft export formats), 1070 and 1211–1212 (PhotoCraft `app.save`, `quality`
  0–12, formats by extension incl. `webp`, `ico`, `avif`), 1470 (LightCraft `app.export` formats), 2392 (FigCraft
  `file.export`).
- JPEG XL, which the brief's context mentions, is left out on purpose: browsers do not show it by default.

## Files

- `skills/web-images/SKILL.md`, `skills/web-images/reference.md` (new)
- `crates/core/src/skills.rs`, `skills/NOTICE.md`, `skills/ui-screens/website.md`, `docs/GUIDE.md`

## How it was verified

In the worktree, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`:

- `cargo fmt --all -- --check`: clean. `cargo clippy -p craftcrew-core --all-targets -- -D warnings`: no warnings.
- `cargo test -p craftcrew-core`: 144 unit tests and 5 policy tests passed, among them
  `every_built_in_skill_is_valid` (frontmatter, name, the file it links to, hub tools that exist).
- `cargo xtask layers`: OK, 14 crates. `cargo xtask no-api`: OK, 513 packages.
- The description is 289 characters, the trigger first.

## Not done

- No export was made in a real app (the apps are not to be driven outside the smoke run), so the commands are
  checked by name and parameters, not by result.
- The full `cargo xtask ci` was not run (the manager runs it after the merge).
