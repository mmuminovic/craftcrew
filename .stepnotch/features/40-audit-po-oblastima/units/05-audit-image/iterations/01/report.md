---
schema_version: 1
iteration: 1
intent: initial
summary: Image jobs mostly work when an agent has a shell, but compositing in PhotoCraft is taught with a command the app refuses, batch and checks lean on sips/Python that Standard mode forbids, and the window cannot show or compare an image result.
created_at: 2026-12-07T23:58:00Z
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - Read the ArtCraft repos' docs when ~/Desktop/experiments exists again (it is missing on this machine)
  - Confirm on a live PhotoCraft 0.23.1 whether file.automate.batch / file.scripts.imageProcessor / file.automate.contactSheetII are refused under automation
  - Measure the chroma subsampling of a JPEG saved by PhotoCraft 0.23.1 with quality 12 (the skills still say 4:2:0)
  - Decide with the owner of unit 11 (ffmpeg and dependencies) whether image_info / images_batch use the official CLIs only or also sips / magick
---

# Audit: image editing from start to finish

## Summary

CraftCrew can finish most single-image and small-set jobs today, and the image skills are accurate. Of 83 dotted ids
named in the 12 skills read, the two template folders and the recipes, 53 are image-app commands and all 53 exist in
the stored lists (PhotoCraft 0.23.1, LightCraft 0.21.1, VectorCraft 0.24.1, DesignCraft 0.22.0, FigCraft 0.18.1);
the other 30 are JSON fields, channel methods or other apps' commands. The weak points are four product gaps.
First, **compositing**: the skills and the transfer adapter teach `file.placeEmbedded`, which PhotoCraft's automation
refuses every time; agents found `app.open` + `layer.copyToDocument` on their own and nothing in the repo says so.
Second, **files without an app**: the skills forbid other programs, yet 486 of 1,309 agent tasks ran `sips`,
Python/PIL or `magick` in the shell to read sizes, crop, resize and build contact sheets. That works only in Auto and
Dangerous mode, so in Standard mode (the default) the same skills cannot check "exact pixel size" at all.
Third, **batch**: there is no AI-free path for "convert or resize this folder", although the official CLIs CraftCrew
already installs have exactly that and only their `mcp` subcommand is used. Fourth, **the window**: an image result
is a file chip that opens Finder; thumbnails exist only for PNG screenshots, and there is no compare, no variant
pick and no "redo this one with a change". Versions, variants and before/after exist in the apps and no skill uses
them.

Evidence base: a read-only copy of `~/.craftcrew/craftcrew.db` (16,241 tasks, 129,392 events, 2026-10-13 to
2026-12-01), its `capabilities` table (the command and tool lists CraftCrew stored per installed version), the
installed CLIs' `--help`, and the repo. No app was started, no agent was prompted, `cargo` was not run.

## What works well

- **Command accuracy.** No image-app id named in the skills, templates or recipes is missing from the installed
  lists. Parameters spot-checked and matching: `image.crop {targetWidth,targetHeight}`, `image.imageSize
  {resample:"lanczos"}`, `edit.fill {contents:"contentAware"}`, `shape.create {kind:"line"}`, FigCraft `file.export
  {ids,format,path}`, `frame.create {preset|width,height}`, `file.exportFramesPdf {path}`, LightCraft `library.import
  {paths,mode}`, `export.contactSheet {path}`.
- **"Check with `app_commands` first"** is in every skill, and agents do it (1,176 `app_commands` calls).
- **`product-photo`** carries real lessons (series, reference photo, measured detail settings, crop arithmetic) and
  protects originals; LightCraft's `export` tool ran 61 times with 0 failures.
- **LightCraft as the resampler and JPEG writer** is a sound default: its export takes `dir`, `naming`, `longEdge`,
  `limitKb`, `ppi`, `colorSpace`, `metadata`, `watermark`, `conflict` in one call.
- **`command_batch`** is how PhotoCraft work really runs (614 calls, 1 failed): keep steering agents to it.
- **Templates** are honest about limits (no promised CMYK, "not decoded" for a QR code, MISSING/ASSUMPTION).
- **`logo-everywhere`** shows the right shape for an AI-free recipe; `better-of-two` already has headless sessions
  and a pick step.

## Job matrix

App commands are those of the installed versions. "Shell" means the agent's own Bash, which Standard mode removes
(`crates/agents/src/permissions.rs:111`).

| Job | How it is done today | What is missing or unreliable |
|---|---|---|
| Crop and resize one image | PhotoCraft `image.crop {targetWidth,targetHeight}`, `image.imageSize`; LightCraft `crop` + `export {width,height,fit}`; skill `product-photo` step 8 | No general photo skill (only product sets). Size is verified with `sips -g` in the shell (552 calls); no tool for it otherwise (IMG-02) |
| Retouch (dust, blemish, object removal) | PhotoCraft `paint.spotHealing`, `paint.healingBrush`, `paint.remove`, `edit.contentAwareFill`, `filter.liquify`; LightCraft `spot.*` | Skills say "remove dust, scratches" with no commands and no way to point at a spot from a screenshot; no portrait or general retouch how-to (IMG-11) |
| Remove background | PhotoCraft `layer.removeBackground`, or `select.subject` → `select.refineEdge` → `layer.layerMask.revealSelection`; `app.save` PNG | Works; `layer.removeBackground` is named only in `ai-commercial`. No batch form |
| Color correction | LightCraft `develop.set`, `develop.auto`, `develop.copy/paste/sync`, masks; PhotoCraft adjustment layers, `image.autoTone`, `filter.cameraRaw` | Works. "Measure" steps need pixel statistics; agents used PIL `ImageStat` in the shell |
| Develop RAW | LightCraft library + `export`; recipe `raw-to-pdf`; skill `product-photo` | Works. `lightcraft-cli render` (one file, no library) is unused: a one-off RAW costs a library and an agent |
| Composite (one image onto another) | PhotoCraft `app.open` the second file, `layer.copyToDocument {document, source, at}`, close it (found by agents) | Taught wrongly: `file.placeEmbedded`, `doc_place` and `transfer --as place` are refused or unsupported (IMG-01) |
| Text over an image | PhotoCraft `type.create`/`type.setStyle`; FigCraft, DesignCraft; skill `typography` | Works; font checks are thorough |
| Batch a folder | An agent loops per file through MCP, or LightCraft `export {dir, ids}` for photos | No recipe, no tool, no skill; one turn or more per file. `photocraft-cli batch --actions --in --out --naming` unused (IMG-03) |
| Convert format | PhotoCraft `app.save {path}` by extension (png, jpg, tiff, webp, avif, psd…; no HEIC out); LightCraft `export {format}` (jpeg, png, tiff, webp, avif, jxl, dng) | Per file through a window. `photocraft-cli convert <IN> <OUT> --quality` unused. JPEG quality is 0–12 in the window and 1–100 in the CLI; skills give 85/100 (IMG-05) |
| Upscale | PhotoCraft `image.imageSize {resample:"preserveDetails"}` | No skill step although print templates require "upscaled before it is placed"; no AI upscaler in any app; `product-photo` says LightCraft never upscales while its export has `dontEnlarge` (IMG-12) |
| Export per platform | Skill `social-formats` + recipe `resize-for-platforms` (FigCraft, an agent, one source) | Photo-only resize (no re-layout) has no AI-free path; VectorCraft `document.exportForScreens`, DesignCraft `file.exportBatch`, LightCraft `export.presets` unused by skills and recipes (IMG-09) |
| Variants | Skill `ad-variants` (FigCraft components, PhotoCraft layer groups); files `-v2`, `_b_` | The window cannot show variants side by side or pick one; `layerComp.*` and `photo.virtualCopy` unused (IMG-04, IMG-10) |
| Before / after | Template `09-static-social/18`; `product-photo` "A/B/C comparison" | No stated way to build the comparison image; agents used PIL (674 shell calls) and `montage` (83). LightCraft `beforeAfter.*` unused; no compare view in the window (IMG-04) |
| Go back to an earlier version | File naming (`-v1`, `-v2`), enforced by the overwrite approval | No "restore" in the window; app versions (LightCraft `version.create/restore`, FigCraft `file.saveVersion`/`version.restore`, PhotoCraft `history.newSnapshot`) unused (IMG-10) |
| Contact sheet | LightCraft `export.contactSheet {path, ids}` (library photos only) | For arbitrary result files: a FigCraft frame by hand, or the shell. PhotoCraft `file.automate.contactSheetII` not verified under automation |
| Metadata (EXIF, IPTC, ICC, ppi) | PhotoCraft `file.fileInfo`, LightCraft `photo.allMetadata`, export `metadata`, `ppi`, `colorSpace` | Reading a finished file's ppi/ICC needs the shell or re-opening it in an app |
| QR code on a print piece | Templates ask the user for `{{QR_FILE}}` | DesignCraft has `object.qrCode {type, content, rect}`; seven print templates do not know (IMG-08) |

## Findings

| ID | Severity | Type | Where | What is wrong | Suggested fix | Size |
|---|---|---|---|---|---|---|
| IMG-01 | critical | bug | `skills/product-scenes/SKILL.md:101`, `skills/ai-commercial/SKILL.md:116`, `skills/social-formats/SKILL.md:31-32`, `crates/craft/src/adapters.rs:255-259`, `crates/core/src/runner.rs:633-640`, `crates/core/src/transfer.rs:311-314`, `docs/GUIDE.md:297-299` | Placing an image into a PhotoCraft document is taught with `file.placeEmbedded`, which automation refuses: "automation command `file.placeEmbedded` uses ambient filesystem paths and is disabled". `photocraft__doc_place`: 67 calls, 67 failed; 3 direct calls refused; 14 guessed `app.place`/`document.place` "unknown method"; refusals as late as 2026-11-26, after 0.23.1 was installed. The adapter says "there is no other way; an agent does the placing", and the transfer's agent prompt repeats it. The way that works, `app.open` + `layer.copyToDocument` (220 recorded calls name it), is written nowhere in the repo | Put the recipe in `APP_NOTES`, the three skills and `craftcrew-basics`; make the PhotoCraft adapter's `import_or_place` do it (open, copy to the target index, close the source without saving) so `transfer --as place` works without AI | M |
| IMG-02 | high | gap | `skills/README.md:15-17`, `crates/agents/src/permissions.rs:107-116`, `skills/product-photo/SKILL.md:104-112` | Skills forbid other programs, but 486 of 1,309 agent tasks used `sips`, PIL or `magick` (821 `sips` calls, 552 of them `sips -g` to read a size; 674 PIL; 59 `magick`; 83 `montage`). 605 of the 631 non-read agent tasks ran in Dangerous mode, where the shell exists. In Standard mode (the default, `Bash` disallowed) "exact pixel size, sRGB, ppi" cannot be checked without re-opening each file in an app | A read-only hub tool `image_info {paths}` (size, format, mode, bit depth, ppi, ICC name, alpha, bytes) that works in every mode; then tell skills to use it | M |
| IMG-03 | high | gap | `crates/daemon/src/official.rs:185-213` (only `mcp` is ever run), `recipes/` | No AI-free batch: converting or resizing a folder costs agent turns per file. The official CLIs in `~/.craftcrew/bin/<app>/<ver>/` already do it headless: `photocraft-cli convert <IN> <OUT> [--format --quality]`, `batch --actions <FILE> --in <DIR> --out <DIR> [--naming --recursive --error-log]`, `run <FILE> --cmd <ID> --params <JSON> --out <FILE>`, `info <FILE>`; `lightcraft-cli render <IN> -o <OUT> --size N --quality Q --opt KEY=VALUE` | A hub tool `images_batch` (and a recipe form) that runs them over a folder inside the workspace, never over a file, with a result table | L |
| IMG-04 | high | ux | `crates/ui-egui/src/sessions_screen.rs:1311-1346`, `:2066-2097`, `crates/ui-egui/src/kit.rs:871-894`, `crates/ui-egui/src/thumbs.rs:96-110`, `crates/ui-egui/src/phases_view.rs:813-820` | An image the agent made is shown as a file chip or a type tile ("PNG", "JPG") whose only action is Show in Finder. Thumbnails and the zoom exist only for `AgentEvent::Screenshot` and phase previews, and decode PNG only, so a JPEG preview cannot be shown. No side-by-side compare, no variant pick, no "redo with a change" on a file | Thumbnails for result images (PNG, JPEG, WebP), a viewer with next/previous, compare two (side by side and a slider), "Use this one" and "Change this…" that prefill the composer with the file | L |
| IMG-05 | medium | docs | `skills/product-photo/SKILL.md:67`, `:127`, `skills/social-formats/reference.md:51`, `crates/core/src/runner.rs:633-640` | JPEG quality is given as 85/100, but PhotoCraft's `app.save` takes 0–12 ("`quality` must be a number from 0 to 12 … got 80", 9 failures), and `doc_save` refuses `quality`, `format`, `index` with a window (27 of 55 `doc_save` calls failed) | One "quality per app" table in `craftcrew-basics/reference.md` and a line in `APP_NOTES` | S |
| IMG-06 | medium | bug | `crates/core/src/hub.rs:346` (official tools offered as listed), `crates/daemon/src/official.rs:115-170` | The hub offers PhotoCraft's official tools that cannot work with a window: `doc_place` (67/67 failed), `doc_select` (21/21), `doc_close` (7/7), `doc_export_layers` (2/2), `doc_replace_smart_object` (2/2). Each failure costs a turn | Leave them out of `tools/list` for a window task (keep them headless), or answer with what to call instead | S |
| IMG-07 | medium | bug | hub write-path handling (owner: apps core) | Exports fail on a missing file or folder in up to 148 of 980 failed app-tool calls (`effectcraft__render_frame` 56, `figcraft__export` 38, `app_execute` 16, DesignCraft render/export 17…); the samples read are missing output folders. Agents then ran `mkdir` in 871 shell calls, which Standard mode does not have | The hub creates the parent folder of a write path that lies inside the workspace before it forwards the call | S |
| IMG-08 | medium | gap | `templates/08-print/{01,07,08,09,12,16,17}*.md` (`{{QR_FILE}}` "made by the user") | The templates hand QR codes to the user; DesignCraft 0.22 has `object.qrCode {type: url|text|sms|email|vcard, content, color, rect}` | Templates and `graphic-design` say: make it with `object.qrCode` when `{{URL}}` is given; keep the "not decoded" honesty | S |
| IMG-09 | medium | gap | `recipes/logo-everywhere.toml:38-45`, `skills/social-formats/SKILL.md:24-36`, `skills/brand-kit` | Multi-size export commands are unused: VectorCraft `document.exportForScreens {folder, artboards, assets, zip}`, DesignCraft `file.exportBatch`, LightCraft `export.presets` + `export {preset}`, FigCraft `file.export {size: "2x"|"512w"}` | Name them in `social-formats`, `brand-kit`, `app-store-assets`; one `exportForScreens` step can replace the `foreach` in `logo-everywhere` | S |
| IMG-10 | medium | gap | `skills/craftcrew-basics/SKILL.md:48-56`, all image skills | Versions and variants are only file names. No skill, template or recipe names: LightCraft `version.create/restore`, `photo.virtualCopy`, `beforeAfter.*`; FigCraft `file.saveVersion`, `version.restore`; PhotoCraft `history.newSnapshot`, `layerComp.new/apply` | A short "Versions and variants" part in `craftcrew-basics` (a named version before a risky edit; a layer comp or virtual copy per variant) | S |
| IMG-11 | medium | gap | `skills/` | No skill for the commonest request, "fix this photo": crop, straighten, exposure and color, retouch, background, sharpen, export. `product-photo` is about a product set and tells the agent to stop without product photos | A skill `photo-edit` (single photo and small sets, LightCraft first, PhotoCraft for pixels) and one for batch (`photo-batch`), with templates | M |
| IMG-12 | low | docs | `skills/product-photo/reference.md:38`, `templates/08-print/{01,02,04,19}*.md` | "LightCraft does not upscale" was written for 0.14; the 0.21.1 export has `dontEnlarge`, which implies it now can. Print templates demand upscaling and no skill says how (`image.imageSize {resample: "preserveDetails"}`) or how far | Re-check on the installed version and write the step into `graphic-design` | S |
| IMG-13 | low | docs | `docs/APPS.md:1052` ("refreshed for 0.15.1"), `AGENTS.md:30` ("VectorCraft 0.9.0, PhotoCraft 0.7.0") | The app reference is far behind the installed image apps (PhotoCraft 0.23.1 vs 0.15.1, LightCraft 0.21.1 vs 0.13.0, VectorCraft 0.24.1 vs 0.16.0, DesignCraft 0.22.0 vs 0.12.0, FigCraft 0.19.0 vs 0.10.0). `document.pixel` is in 0.23.1's engine command list; 8 calls to it as a channel method failed with "unknown method" | Refresh the image apps' "Since" parts from the stored lists (`craftcrew app <app> diff`) | M |
| IMG-14 | low | docs | LightCraft `engine.commands` 0.21.1 | 213 of 604 LightCraft commands carry no `params`, among them the `"ui": true` commands `app.export` and `app.newLibrary` that `product-photo` names, so `app_commands` cannot give their parameters | The skill points at the official tool `lightcraft__export` (full schema) for exports | S |
| IMG-15 | low | bug | `app.save` through `app_call` | 22 failures read only `PhotoCraft: app.save: null`: the agent cannot tell why | The hub should pass the app's error text, or say "no reason given; check the path and the document" | S |

Commands behind the numbers (`ok = 0` is a failed result; names without the `mcp__craftcrew__` prefix, so a call is
counted once):

    sqlite3 craftcrew.db "select count(*), sum(json_extract(payload_json,'$.ok')=0) from events
      where type='tool_result' and json_extract(payload_json,'$.name')='photocraft__doc_place'"   -> 67|67
    ... name='Bash' and json_extract(payload_json,'$.input.command') like '%sips -g%'             -> 552
    select count(distinct task_id) ... like '%sips %' or like '%PIL%' or like '%magick%'          -> 486
    select permission, agent, count(*) from tasks where kind='agent' group by 1,2
      -> read|claude|648, dangerous|claude|583, read|codex|30, dangerous|codex|22, auto|claude|18, standard|claude|8
    photocraft-cli --help  -> convert, info, run, batch, droplet, commands, mcp, serve

## What the apps offer that CraftCrew does not use

| App | Offered by the channel or the CLI | Used today |
|---|---|---|
| PhotoCraft | 1,009 commands, 26 official tools; headless `convert`, `batch`, `run`, `info`, `droplet`; `layerComp.*`, `history.*Snapshot`, `file.automate.*`, `file.scripts.imageProcessor`, `image.detectFaces`, `file.fileInfo` | `mcp --bridge` (window), and headless `mcp` only for headless tasks ("Both"); sessions are always window tasks (`crates/daemon/src/sessions.rs:552`), so `doc_place` and `doc_save {quality, format, index}` never work there |
| LightCraft | 604 commands, 409 tools; `lightcraft-cli render` and `run --import`, `merge hdr|panorama`; versions, virtual copies, before/after, compare, export presets, denoise models, metadata presets | develop, copy/paste, crop, export, contact sheet |
| VectorCraft | `document.exportForScreens`, `imageTrace.*`, `addon.document.batchTraceFolder {folder, destinationFolder, preset}`, `document.compare` | `document.export` per file |
| DesignCraft | `object.qrCode`, `file.exportBatch`, `place.contactSheet`, `preflight.run` | `preflight.run`, `file.exportPdf` (54 DesignCraft calls lost the reply after 55 s and 8 batches timed out on `file.exportPdf`: a transport matter for the apps-core audit, but it decides whether a print job finishes) |
| FigCraft | `file.saveVersion`, `version.*`, `image.adjust`, `image.crop`, `file.export {size}` | frames, `file.export`, `file.placeImage` |

## Other programs (`magick`, `sips`): should CraftCrew offer them?

- **What agents do now:** they use them whenever the mode gives a shell, for four things: read a file's size and
  format (`sips -g`), crop/resize/convert (`sips -c -Z -z -s`), build comparison and contact sheets (PIL `ImageDraw`,
  `montage`), and measure pixels (PIL `ImageStat`, `ImageChops`).
- **Why not just allow them:** `sips` is macOS-only and CraftCrew ships for Windows and Linux; `magick` is not
  installed by CraftCrew (here 7.1.2 from Homebrew); a free shell skips the permission policy, the overwrite approval
  and the audit log; and the skills README forbids naming programs.
- **Proposal, in this order:**
  1. `image_info` in the hub, in Rust, reading headers only (no new program): the one thing every image skill needs
     in every mode.
  2. `images_batch` in the hub, running the **official CLIs** already installed (`photocraft-cli convert|batch|run`,
     `lightcraft-cli render`): the same engines and color handling as the apps, cross-platform, inside the hard rule
     "only through the doors the apps already have". Inputs from the material folders, outputs only into the task or
     session folder, never over a file, one audit line per run, one approval for the whole batch.
  3. `image_sheet` (a contact or comparison sheet from N files with captions) through the same door.
  4. Only if (2) proves too slow for hundreds of files: an **optional** fast path that uses `magick` or `sips` when
     `craftcrew doctor` finds them, behind the same tool and policy, never as a skill instruction. This belongs with
     unit 11 (ffmpeg and dependencies), so one decision covers both.

## What the window needs for image work

1. **See results**: thumbnails of result images in the message and the Files panel (PNG, JPEG, WebP), a viewer with
   zoom to 100 % and next/previous over the message's files, the pixel size and file size under each.
2. **Compare**: pick two files (or a result and its source) and see them side by side or under a slider; "before"
   defaults to the material file with the same stem.
3. **Pick a variant**: files that differ only in the variant part of the name (`_a_`, `_b_`, `-v2`) grouped as one
   row; "Use this one" marks it and tells the next message which was chosen.
4. **Redo with a change**: "Change this…" on a file puts it into the composer as the material, with the session's
   settings, so the user types only the change.
5. **Go back**: per file, the earlier versions (`-v1`…) in a small list with "Show" and "Use this one".
6. **Batch at a glance**: for a batch run a table (input, output, size, state) instead of a wall of tool steps.

## Gaps toward the goal

- **Complete image editing:** the engines are there; missing are a general photo skill and a batch path, a correct
  compositing recipe, checks that work without a shell, and a window that shows pictures. With those five an ordinary
  user can go from a folder of photos to delivered files without Finder and without Dangerous mode.
- **Video editing:** out of this audit's scope; the two shared needs are the missing-folder failure (IMG-07, 56
  failed frame renders) and a viewer that also plays a clip.
- **AI creation of images (Claude, Codex, Antigravity):** today "takes" are files the user generates elsewhere and
  drops into the material folder (`product-scenes` steps 4-5). Whatever generates them later, the image side needs
  the same three things: judge takes side by side (IMG-04), composite the real product into a take (IMG-01), and
  upscale a take for print (IMG-12).
- **Agents other than Claude:** Codex and Gemini get the same skills; the shell habit differs per agent and mode, so
  tool-based checks (IMG-02) are what makes results equal across the three.

## Proposed tasks

Ordered by value. Sizes: S up to half a day, M a day or two, L several days.

### 1. Teach and automate placing into PhotoCraft (IMG-01, IMG-05, IMG-06) — M
- **Why:** the commonest composite step fails every time it is done the documented way.
- **What:** (a) `APP_NOTES` for PhotoCraft: placing = `app.open {path}` → `layer.copyToDocument {document: <target
  index>, source: <new index>, center|at}` → `file.close {document: <new index>, save: "discard"}`; JPEG `quality`
  0–12; which official tools need headless. (b) Replace `file.placeEmbedded` in `product-scenes`, `ai-commercial`,
  `social-formats`; add the recipe to `craftcrew-basics`. (c) `PhotoCraft::import_or_place` returns that plan (it
  needs the document indexes, so `Plan` gains a step that reads one) and `transfer --as place` into PhotoCraft works
  without AI. (d) Leave the window-broken official tools out of `tools/list` for window tasks.
- **Files:** `crates/core/src/runner.rs`, `crates/craft/src/adapters.rs`, `crates/core/src/transfer.rs`,
  `crates/core/src/hub.rs` or `crates/daemon/src/official.rs`, `crates/testkit/fixtures/craft/photocraft/`,
  `skills/{product-scenes,ai-commercial,social-formats,craftcrew-basics}`, `docs/GUIDE.md`, `docs/APPS.md`.
- **Acceptance:** a `fake-craft` test places a PNG into PhotoCraft's active document through `transfer` with no agent
  task; no built-in skill names `file.placeEmbedded`; a window task's `tools/list` has no `photocraft__doc_place`;
  `cargo xtask ci` passes; one manual check in `cargo xtask smoke`.
- **Depends on:** nothing. **Parallel with:** 2, 4, 5, 6. Touches the hub: agree with the apps-core tasks.

### 2. `image_info` hub tool (IMG-02) — M
- **Why:** every image skill ends with "exact size, sRGB, ppi", and only a shell can answer that today.
- **What:** `image_info {paths: [..]}` (files or a folder, at most 500) → per file `{width, height, format, mode,
  bits, ppi, icc, alpha, bytes}`, read from headers in Rust (PNG, JPEG, WebP, TIFF, GIF, PSD, AVIF/HEIC boxes),
  allowed in read mode, paths inside the workspace or the task's material folders. Skills' checklists name it.
- **Files:** `crates/core/src/hub.rs`, `crates/daemon/src/hub.rs`, a new `crates/core/src/image_info.rs`,
  `crates/core/src/skills.rs`, `skills/README.md`, the image skills' "check the files" steps, `docs/ARCHITECTURE.md`.
- **Acceptance:** unit tests on tiny fixture files of each format; refused outside the allowed folders; works in the
  `read` permission mode; the skills test accepts the tool name.
- **Depends on:** nothing. **Parallel with:** all; shares `hub.rs` with task 1(d) and task 3.

### 3. Batch without AI: `images_batch` and two recipes (IMG-03) — L
- **Why:** "resize these 200 photos" should take seconds and no subscription turns.
- **What:** a daemon job that runs the installed official CLI over a list: `convert` (format, quality), `resize`
  (long edge or exact box, fit or fill, never enlarge unless asked), `develop` (LightCraft `render` with a preset or
  settings file), `actions` (`photocraft-cli batch --actions`). Output only under the task or session folder,
  `<stem>_<w>x<h>.<ext>` naming, never over a file, an error log, progress events, one audit entry. Exposed as the hub
  tool `images_batch`, the CLI `craftcrew images …`, and recipes `convert-folder` and `resize-folder` (no agent
  step). Needs `<app>-cli` installed; otherwise it says how to install it.
- **Files:** new `crates/daemon/src/images.rs`, `crates/daemon/src/official.rs`, `crates/core/src/hub.rs`,
  `crates/proto/src/ipc.rs`, `crates/recipes/`, `recipes/`, `crates/testkit` (a fake CLI), `docs/ARCHITECTURE.md`,
  `docs/GUIDE.md`.
- **Acceptance:** with the fake CLI, 3 inputs give 3 outputs in the task folder and a table; an existing output name
  gets `-2`; a failing input does not stop the rest; a path outside the workspace is refused; nothing runs when the
  CLI is missing; `cargo xtask ci`.
- **Depends on:** the decision in unit 11 about optional `magick`/`sips`. **Parallel with:** 1, 4, 5.

### 4. Pictures in the window: thumbnails, viewer, compare, pick, redo (IMG-04) — L
- **Why:** the user judges images, and today must leave the app to see one.
- **What:** decode JPEG and WebP besides PNG in `thumbs.rs`; thumbnails on result chips and in the Files panel; the
  zoom modal becomes a viewer (next/previous, 100 %, size line); compare two files (side by side and slider); group
  variants by name; "Use this one" and "Change this…". Split into 4a (decode + thumbnails + viewer, M) and 4b
  (compare, variants, redo, M).
- **Files:** `crates/ui-egui/src/{thumbs,sessions_screen,phases_view,tasks_screen,kit,state}.rs`,
  `crates/ui-egui/Cargo.toml` (a JPEG and a WebP decoder), `crates/ui-egui/tests/`.
- **Acceptance:** `egui_kittest` tests: a JPEG result shows a thumbnail; the viewer steps through three files;
  compare shows two; "Change this…" fills the composer; a screenshot of each state through `ui.screenshot`.
- **Depends on:** nothing. **Parallel with:** 1-3, 5-7; coordinate with the UI audit's tasks on `sessions_screen.rs`.

### 5. Skills `photo-edit` and `photo-batch`, plus a template category (IMG-11, IMG-10, IMG-12) — M
- **Why:** the commonest image requests have no how-to; agents improvise.
- **What:** `photo-edit`: look, crop and straighten, exposure and color in LightCraft, pixels in PhotoCraft (retouch
  commands with how to locate a spot from a screenshot, background removal, upscaling limits), a named version before
  each destructive step, a before/after sheet, export per use. `photo-batch`: when to use `images_batch`, LightCraft
  sync + `export {dir}`, a sample of 3 reviewed before the full run. A "Versions and variants" part in
  `craftcrew-basics`. Templates `13-photo/` (single photo fix, web-shop batch, portrait retouch, background swap,
  restore an old photo). Both skills in `BUILTIN` and `COMPANIONS`.
- **Files:** `skills/photo-edit/`, `skills/photo-batch/`, `skills/craftcrew-basics/`, `crates/core/src/skills.rs`,
  `templates/13-photo/`, `templates/README.md`, `docs/GUIDE.md`.
- **Acceptance:** `every_built_in_skill_is_valid` passes; every command id exists in the installed lists; the
  `## Phases` table is valid; the template test passes.
- **Depends on:** 1 (the placing recipe); better after 2 and 3. **Parallel with:** 4, 6, 7.

### 6. Missing output folders (IMG-07) — S
- **Why:** up to 15 % of failed app-tool calls are a missing file or folder.
- **What:** before forwarding a call whose write target is inside the workspace, create its parent folder (after the
  policy allowed the call); log it as part of the call.
- **Files:** `crates/core/src/hub.rs` or `crates/core/src/policy.rs`, tests there.
- **Acceptance:** a test exports to `<task>/a/b/c.png` through `fake-craft` and the folder exists; a target outside
  the workspace behaves as before.
- **Depends on:** nothing; it is hub code, so it may belong to the apps-core tasks.

### 7. Use what the apps already have: QR, multi-size export, versions (IMG-08, IMG-09, IMG-14) — S
- **What:** `object.qrCode` in the seven print templates and `graphic-design`; `document.exportForScreens`,
  `file.exportBatch`, export presets in `social-formats`, `brand-kit`, `app-store-assets`; `logo-everywhere` uses one
  `exportForScreens` step; `product-photo` points at `lightcraft__export`.
- **Files:** `templates/08-print/*.md`, the four skills, `recipes/logo-everywhere.toml`.
- **Acceptance:** the skills and templates tests pass; the recipe check passes; ids exist in the installed lists.
- **Depends on:** nothing. **Parallel with:** all.

### 8. Refresh the image apps in `docs/APPS.md` (IMG-13) — M
- **What:** "Since" parts for PhotoCraft 0.23.1, LightCraft 0.21.1, VectorCraft 0.24.1, DesignCraft 0.22.0, FigCraft
  0.19.0 from the stored lists and the CLIs' help; fix `AGENTS.md:30`.
- **Acceptance:** each claim has a source; the versions in the summary match `/Applications`.
- **Depends on:** nothing; overlaps the apps-core audit.

## Not verified

- **The ArtCraft repos' documentation** (`~/Desktop/experiments/<app>/docs/`): the folder does not exist on this
  machine (`ls ~/Desktop/experiments` → "No such file or directory"). What the channels and MCP servers offer was read
  instead from the lists CraftCrew stored for the installed versions and from `photocraft-cli` / `lightcraft-cli
  --help`.
- **Whether PhotoCraft refuses `file.automate.batch`, `file.scripts.imageProcessor` and
  `file.automate.contactSheetII` under automation.** They take folder paths and the history has no call to them; the
  refusal of the other path-taking commands suggests it, but it was not run.
- **"PhotoCraft's JPEG is 4:2:0 even at quality 100"** (`skills/product-photo/SKILL.md:31`): 62 JPEG saves from after
  0.23.1 was installed are in the history, but none of the files is on disk any more, so the current version's
  subsampling could not be measured.
- **Whether LightCraft 0.21.1 upscales** (`dontEnlarge` in its export schema says it may): not run.
- **The reason behind `PhotoCraft: app.save: null`** (22 failures): the events hold only that text.
- **Speed of the official CLIs on hundreds of files:** no CLI was run beyond `--help`; step 4 of the proposal on
  other programs depends on it.
- **FigCraft 0.19.0:** the newest stored list is 0.18.1, so FigCraft ids were checked against 0.18.1.
- **How often individual PhotoCraft commands are used:** most run inside `command_batch`, whose steps were not
  counted, so "unused" in IMG-10 means "named by no skill, template or recipe", not "never called".
- **Quality of select-subject, content-aware fill and upscaling results:** judged only from the skills' own lessons
  and the call history, since no app was started.
- The counts are from this one user's work (mostly Dangerous mode, mostly Claude): they show what happens in practice
  here, not a general rate.
