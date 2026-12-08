---
schema_version: 1
iteration: 1
intent: initial
summary: The hub has image_info {paths}; it reads pixel size, format, mode, bits, ppi, ICC profile, alpha and bytes of PNG, JPEG, WebP, TIFF, GIF, PSD/PSB, AVIF and HEIC from their headers in Rust, in every permission mode, only inside the workspace and the task's material folders.
created_at: 2026-12-08T00:52:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - HubBackend has a new method material_folders() with a default (no folders); DaemonHub answers runner::material_dirs(material_folders(task)). Agents-isolation (unit 43/02) changes how material is given to agents and should keep this in step.
  - A task without apps (a session's coordinator, a talk) still gets only apps_list and workspace_info, so no image_info there; say if a conversation-only task should have it.
  - Not read on purpose - camera RAW (refused by extension, the header holds a preview), BigTIFF, JPEG XL, SVG, PDF, EXR. HEIC/AVIF mirror (imir) is not reported, only the turn (irot).
  - The UI could use craftcrew_core::image_info for the size line under a result's thumbnail (unit 07 media-viewer, wave 2), through the daemon since the UI crate may not depend on core.
---

## What was done

- New `crates/core/src/image_info.rs` (no new dependency): `read(path) -> ImageInfo` and `answer(paths, base, roots)`.
  Per file `{path, width, height, format, mode, bits, ppi, icc, alpha, bytes}`; a JPEG also `subsampling`; `orientation`
  (the EXIF number) only when a viewer turns the picture. Width and height are the stored pixels.
  - PNG: `IHDR`, `pHYs` (per metre, snapped: 11811 is 300), `iCCP` (the profile is inflated by a small built-in
    inflater so its own description is read, e.g. "Display P3", not the chunk name), `sRGB` ("sRGB (tagged, no
    profile)"), `tRNS`.
  - JPEG: every frame marker (baseline, progressive, …), JFIF density, EXIF (orientation, resolution, unit), the ICC
    segments in order, chroma subsampling; 4 components is CMYK.
  - WebP: `VP8 `, `VP8L` (with its alpha bit), `VP8X` (canvas, alpha flag, `ICCP`).
  - TIFF: both byte orders, first directory (size, bits, photometric, extra samples, resolution and unit, orientation,
    ICC tag); BigTIFF is refused with a clear message.
  - GIF: logical screen, transparency from the first graphic control extension.
  - PSD/PSB: header (mode, depth, channels → alpha), resources 1005 (resolution) and 1039 (ICC).
  - AVIF/HEIC: the primary item's properties through `pitm` + `ipma` (`ispe`, `clap`, `irot`, `pixi`, `colr` profile or
    code points), alpha from any `auxC`; a grid picture gives its full size.
  - A camera RAW extension is refused (its header is a preview's). Nothing is decoded, reads are bounded (16 MB per
    block, 4 MB per profile), every index goes through `.get()`; no `unwrap`, no `unsafe`.
- Paths: files or folders (name order, subfolders to depth 8, hidden names and links skipped), at most 500 files with
  a note when there are more; each path is canonicalized and must be inside the workspace or a material folder,
  otherwise the whole call is refused before anything is read. A file that is not an image is an entry with `error`.
- `crates/core/src/hub.rs`: the definition (`readOnlyHint: true`), `HubCall::ImageInfo`, the parse and run branches,
  all right after `fetch_file`; a row in the module's table; one sentence in `INSTRUCTIONS`; new
  `HubBackend::material_folders()` with a default. No mode check: the tool answers in `read` mode, starts no app and
  asks no approval. `HubTask` is unchanged.
- `crates/daemon/src/hub.rs`: `DaemonHub::material_folders()`.
- `crates/core/src/prompts/agent.md` step 4, `skills/README.md` (tool list), `docs/ARCHITECTURE.md` (new section
  "Reading image files" after "References from the web").
- Skills that name it in their file checks: `craftcrew-basics` (Files), `product-photo` (step 10 and checklist),
  `social-formats`, `app-store-assets`, `product-scenes`, `ad-variants`, `carousel` (checklists).

## Files

- crates/core/src/image_info.rs (new), crates/core/src/lib.rs, crates/core/src/hub.rs, crates/core/src/prompts/agent.md
- crates/core/tests/fixtures/image_info/ (21 files, 84 KB on disk, 14 KB of data: made with ImageMagick, sips, heif-enc,
  and one PNG written by hand)
- crates/daemon/src/hub.rs
- apps/craftcrew/tests/hub.rs (tool list, new end-to-end test)
- docs/ARCHITECTURE.md, skills/README.md, skills/{craftcrew-basics,product-photo,social-formats,app-store-assets,product-scenes,ad-variants,carousel}/SKILL.md

## How it was verified

- `cargo fmt --all -- --check`: clean.
- `cargo clippy -p craftcrew-core -p craftcrew-daemon -p craftcrew --all-targets -- -D warnings`: clean.
- `cargo test -p craftcrew-core`: 158 + 5 passed. New: 13 tests in `image_info::tests` (every format from fixture
  files, EXIF orientation and ppi, truncated files of every format, not-an-image, RAW, folders and roots including
  `..` and a symlink, the 500 cap, the inflater) and
  `hub::tests::image_info_reads_in_every_mode_inside_the_tasks_folders_and_starts_no_app` (read mode answers, no app
  touched, refused outside in read / standard / dangerous, a non-material folder refused, argument errors).
  On the first run `repo::events::tests::ten_thousand_events_in_one_transaction_under_a_second` failed (a timing
  test, the machine was building in other worktrees); it passed on the next two runs.
- `cargo test -p craftcrew-daemon`: 29 + 8 passed.
- `cargo test -p craftcrew --no-fail-fast`: 39 test binaries passed, among them `--test hub` with `image_info` in
  `tools/list` and the new `image_info_reads_files_in_a_read_only_task` (real daemon, `craftcrew mcp --task`, a read
  only task with a material folder: answers, refuses outside, no app request, no approval, three tool events). One
  earlier run stopped at the known flaky `--test phases` (`improve_decline_and_a_failed_phase_in_an_app_lane`); it
  passed on the two reruns.
- `cargo xtask layers`: OK, 14 crates. `cargo xtask no-api`: OK, 513 packages and 360 code files.
- Outside the test suite (a temporary test, removed before the commit; reading only): the reader over the first 500
  images of `~/CraftCrew` (394 PNG, 68 JPEG, 36 PSD, 1 GIF, 1 WebP) and 29 system TIFF and HEIC files compared with
  `sips -g`: pixel size, bits, mode and alpha agreed for all; ppi and profile differed only where `sips` assumes a
  default (72 ppi, sRGB) for a file that holds none, checked against `magick identify`. That run found and fixed three
  bugs before the commit (TIFF bits stored at an offset, a HEIC with a clean aperture, unspecified color code points).

## Not done

- Nothing from the acceptance list. The tool is offered to tasks with apps only (as every hub tool but `apps_list`
  and `workspace_info`), see follow-ups.
