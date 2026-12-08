---
schema_version: 1
iteration: 1
intent: initial
summary: PhotoCraft's agent note, four skills and the guide now teach placing with app.open + layer.copyToDocument + file.close and say that JPEG quality is 0-12; no built-in skill names file.placeEmbedded.
created_at: 2026-12-08T00:40:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - The recipe was not run against a real PhotoCraft in this unit; it is the sequence agents used in the task history (layer.copyToDocument with document, source, at) plus file.close from the 0.23.1 command list. One manual run in cargo xtask smoke would confirm the close step.
  - file.close is a risky (Discard) command in the policy, so in Standard mode each placing asks for one approval; apps-core could treat closing a document that was only opened and never changed as safe.
---

## What was done

- `APP_NOTES` (PhotoCraft only): the refused list now names `file.placeEmbedded` and `file.placeLinked`; the placing
  recipe (`app.open` → `layer.copyToDocument {document, source, center | at}` → `file.close {document, save:
  "discard"}`, indexes from `app_inspect`); JPEG `quality` 0–12, not 0–100; the official tools that work only in a
  headless task (`doc_place`, `doc_select`, `doc_close`, `doc_export_layers`, `doc_replace_smart_object`, and
  `format` / `quality` / `index` of `doc_save` / `doc_export`).
- A new test `runner::tests::the_photocraft_note` holds the recipe, the quality range and the tool list in place.
- `product-scenes`, `ai-commercial`, `social-formats`: `file.placeEmbedded` replaced with the working way and a
  pointer to `craftcrew-basics`; `product-scenes` also says `opacity` is 0–1.
- `craftcrew-basics`: a new section "Placing an image into PhotoCraft" (five steps, several images, JPEG quality).
- `docs/GUIDE.md` § 6.6 Transfers: the same recipe in one paragraph.

## Files

- `crates/core/src/runner.rs` (the PhotoCraft entry of `APP_NOTES`, one test)
- `skills/product-scenes/SKILL.md`, `skills/ai-commercial/SKILL.md`, `skills/social-formats/SKILL.md`,
  `skills/craftcrew-basics/SKILL.md`
- `docs/GUIDE.md`

## How it was verified

In the worktree, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`:

- `grep -rn "placeEmbedded" skills | wc -l` → 0
- `cargo fmt --all -- --check` → clean
- `cargo clippy -p craftcrew-core --all-targets -- -D warnings` → finished, no warnings
- `cargo test -p craftcrew-core` → 144 passed (unit), 5 passed (policy); among them `runner::tests::the_photocraft_note`,
  `runner::tests::the_instructions`, `skills::tests::every_built_in_skill_is_valid`
- `cargo xtask layers` → OK: 14 crates, no layer violations
- `cargo xtask no-api` → OK: 513 packages and 359 code files, no API dependencies

## Not done

- The adapter (`import_or_place`) and hiding the window-broken official tools from `tools/list`: apps-core, wave 2,
  as the brief says. `crates/craft/src/adapters.rs:255-259` and the transfer's agent prompt still say "there is no
  other way"; the agent now gets the right way from the note.
- No run against the real PhotoCraft (not allowed outside `cargo xtask smoke`).
