---
schema_version: 1
iteration: 1
intent: initial
summary: The print templates and graphic-design generate QR codes with DesignCraft's object.qrCode, the format skills export sets in one call and use the apps' export presets, product-photo points at the lightcraft__export tool, and the recipe logo-everywhere is one document.exportForScreens step.
created_at: 2026-12-08T01:10:00Z
criteria_met: [1, 2, 3]
follow_ups:
  - Nothing here was run in the real apps (launching them is not allowed in this round). The parameters of document.exportForScreens, object.qrCode, file.exportBatch, file.exportLayers and export.add are taken from the parameter text of the installed versions' command lists. One `cargo xtask smoke` run of `craftcrew recipe run logo-everywhere` against the real VectorCraft would confirm the file names the `name` pattern and the row suffixes give.
  - The recipe lost its variable `sizes` (a recipe fills templates into strings only, and the rows of `formats` are a list); PNG is now fixed at 1x, 2x and 3x. `--var sizes=…` now answers "has no variable `sizes`". If a variable number of sizes matters, recipes need list-valued templates (recipes area).
  - crates/ui-egui/src/demo.rs mirrors the recipe (one variable, two steps); the UI area should know its demo data changed.
  - There is still no way to decode a QR code from a render; the templates keep "not decoded" for a code the user supplied and use the command's reply for a generated one.
---

## What was done

- **QR codes.** `skills/graphic-design/SKILL.md` › Build: a QR code is generated with DesignCraft `object.qrCode`
  (`type: "url"`, `content`, `rect`), the reply's `content` is compared with the link, the size and quiet-zone
  rules, and how the code gets into a layout of another app (a small DesignCraft document, exported as PDF and
  placed; a PNG of at least 1200 px where only images are placed). Also a DesignCraft line in the app list.
  In `templates/08-print/`: `{{QR_FILE}}` is now the user's own code and optional; without it the code is generated.
  Each template got a craft rule naming `object.qrCode`, its hand-off line no longer asks the user to make the code
  (it asks for the phone scan from the proof), and its check compares the generated code's `content` with the link.
  The brief says seven templates; eight use `{{QR_FILE}}` (01, 07, 08, 09, 12, 14, 16, 17), and all eight are
  changed so none still asks for a placeholder. 16 is built in VectorCraft: the code is made in DesignCraft,
  exported as PDF and placed with `file.place`; without DesignCraft in the session the sign goes without it and
  `handoff.md` says so. 12 and 16 had no QR check and got one.
- **Sets in one call and presets.** `social-formats` step 7: FigCraft `export.add` + `file.exportLayers {dir}`,
  VectorCraft `document.exportForScreens {folder, formats}` with `document.exportPresets.list` / `exportPreset`,
  DesignCraft `file.exportBatch {dir, job}` with `file.exportPresets` / `preset` and `dryRun`; then `image_info` on
  the folder. `app-store-assets` step 5: the whole set through `export.add` + `file.exportLayers`. `brand-kit`
  step 2: the logo files in one `document.exportForScreens` call (`exportPreset: "Logo Package"` or own rows).
- **product-photo** step 6: the parameters of `app.export` are those of the official `lightcraft__export` tool
  (named), use that tool when offered; without a size the export is 3000 px on the long edge, so full size needs
  `longEdge: 0` (the step said "full size" and did not say this); `export.presets` and `export.savePreset`.
- **Recipe.** `recipes/logo-everywhere.toml`: one app step `files` with `document.exportForScreens` (`folder`,
  `name`, `formats`: svg, pdf, png at 1x, 2x, 3x with the suffixes `@1x`, `@2x`, `@3x`, so the file names stay as
  before), then the preview transfer. The variable `sizes` is gone (see follow-ups).
- **So that the recipe's step knows its files:** `crates/daemon/src/recipes.rs` (`app_command`) records every
  existing path of a reply's `files` list as a file of the step, next to the single `path` it already recorded.
- **Tests.** `crates/testkit/src/fake_craft/server.rs`: the fake app writes the files of a batch export (`folder` +
  `formats`) and answers `{files}`. `apps/craftcrew/tests/recipes.rs`: the fake VectorCraft bundle gets
  `document.exportForScreens` through `set_fake_bundle_commands` (the shared fixture list is unchanged: adding to it
  shifts the counts and column widths other tests assert); `a_logo_in_every_format_without_ai` now checks the dry
  run, the five files, one task, the step's files, the one command's params and that the only `document.export` is
  the transfer's; `a_logo_with_nothing_open_stops_with_a_message` follows the new step id.
- `crates/ui-egui/src/demo.rs`: the demo copy of the recipe follows it.

## Files

- skills/graphic-design/SKILL.md, skills/social-formats/SKILL.md, skills/brand-kit/SKILL.md,
  skills/app-store-assets/SKILL.md, skills/product-photo/SKILL.md
- templates/08-print/01, 07, 08, 09, 12, 14, 16, 17
- recipes/logo-everywhere.toml
- crates/daemon/src/recipes.rs, crates/testkit/src/fake_craft/server.rs, crates/ui-egui/src/demo.rs
- apps/craftcrew/tests/recipes.rs

## How it was verified

- Ids: `check_ids.py` (as in unit 03) over the eight templates, the five skills and product-photo's reference: 34
  distinct command ids found in the stored command lists of the installed PhotoCraft 0.23.1, LightCraft 0.21.1,
  VectorCraft 0.24.1, DesignCraft 0.22.0 and FigCraft 0.19.0, among them every id this unit added (`object.qrCode`,
  `document.exportForScreens`, `document.exportPresets.list`, `file.exportBatch`, `file.exportPresets`,
  `export.add`, `file.exportLayers`, `file.place`, `export.presets`, `export.savePreset`). The script also lists
  seven backticked words it does not know, all there before this unit and none of them an image-app command: three
  commands of the video apps in social-formats (`comp.new`, `file.newSequence`, `file.exportMedia`) and four keys of
  `brand.json` in brand-kit. The parameters of `lightcraft__export` named in product-photo were read from the
  stored tool list of LightCraft 0.21.1 (the `longEdge` default of 3000 and `0` for full size are its own text).
- `cargo fmt --all -- --check`: clean. `cargo clippy -p craftcrew-testkit -p craftcrew-daemon -p craftcrew-recipes
  -p craftcrew-core -p craftcrew-ui-egui -p craftcrew --all-targets -- -D warnings`: clean.
- `cargo test -p craftcrew-core`: 158 + 5 passed (the skill and template tests among them).
- `cargo test -p craftcrew-testkit -p craftcrew-recipes`: all passed. `cargo test -p craftcrew-daemon`: 29 + 8.
- `cargo test -p craftcrew --test recipes`: 11 passed (the two logo tests, the list and dry-run tests of every
  built-in recipe). `--test skills --test templates --test commands --test transfer`: 3, 2, 5, 6 passed.
- `cargo test -p craftcrew-ui-egui --test recipes_screen --test recipe_run`: 2 + 2 passed.
- `cargo xtask layers`: OK, 14 crates. `cargo xtask no-api`: OK.
- `craftcrew recipe show logo-everywhere` with `CRAFTCREW_HOME` and `CRAFTCREW_WORKSPACE` in a temp folder: the
  variable, the two steps and the command with its params, no warning; no daemon was left running.

## Not done

- No run against the real apps (see follow-ups); the recipe is proven only against the fake app.
