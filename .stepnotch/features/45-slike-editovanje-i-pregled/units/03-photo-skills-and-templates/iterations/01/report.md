---
schema_version: 1
iteration: 1
intent: initial
summary: Two new built-in skills (photo-edit, photo-batch), a "Versions and variants" section in craftcrew-basics and the template category 13-photo with six templates; every command id they name exists in the installed command lists.
created_at: 2026-12-08T01:02:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - photo-batch names the wave-2 tool images_batch only as "when the tool list has it (its description says what it takes)"; once unit 06 lands, give the skill the real parameters.
  - The skills were not run by an agent against the real apps (that spends the subscription). The command ids and parameters come from the stored engine.commands lists of PhotoCraft 0.23.1 and LightCraft 0.21.1; one cargo xtask smoke run of the photo-edit chain would confirm the recipes.
  - LightCraft's app.export carries no parameter doc in engine.commands (a UI command); its parameters in the skills (longEdge, limitKb, naming, conflict, preset, ppi, sharpen) are those of the official lightcraft__export tool, as product-photo already uses them. Unit 04 points product-photo at that tool.
  - docs/GUIDE.md 6.9 now says "thirteen categories"; the video and media-skills areas add categories 14 to 17 and will touch the same sentence.
  - While checking I ran `craftcrew templates list` once without CRAFTCREW_HOME, which started a daemon from my worktree on the user's real ~/.craftcrew (see "How it was verified"). It was stopped after about two minutes and did nothing; a stale craftcrew.sock and craftcrew.lock are left there, which the next start removes.
---

## What was done

- `skills/photo-edit/SKILL.md` (new): one photo from start to finish. Look (`image_info`, LightCraft library with
  `library.import {mode: "add"}`), keep the before (`photo.virtualCopy`, `version.create`), straighten and crop,
  light and color in order (white balance, exposure, highlights and shadows, contrast, color; masks for one part),
  small spots in LightCraft, then PhotoCraft only for pixels: how to find a place from a screenshot and prove it
  before painting (`select.rect` + screenshot, or `document.sampleColor`), retouch on its own layer
  (`paint.spotHealing`, `paint.remove`), removing an object (`select.object`, `edit.contentAwareFill`), removing the
  background (`layer.removeBackground`, the edge checked at 200 % on a contrasting layer, `select.refineEdge`), a new
  background made into one picture, a snapshot and a `-v<n>.psd` before each job; enlargement limits (200 %, 150 %
  for a weak photo, print size = pixels / ppi); the before/after board (`export.contactSheet` of the before copy and
  the result, plus the Before/After view for the chat); an export table by use (web, social, print, master, cut-out);
  the check with `image_info`. A `## Phases` table (brief, develop, retouch, finals), names, checklist.
- `skills/photo-batch/SKILL.md` (new): which way for which job (`images_batch` when the tool list has it, LightCraft
  develop + sync + `app.export {dir}`, or photo-edit photo by photo), the rules (source folder read only, three
  samples first, never over a file, one failure does not stop the rest, count in = count out), the steps (read the
  folder with `image_info`, import, three samples that differ most through the whole chain and checked,
  `export.savePreset`, the full pass, the check, the manifest `batch.md`). A `## Phases` table (brief, sample, finals).
- `skills/craftcrew-basics/SKILL.md`: new section "Versions and variants" after "Files": when to make a version, and
  per app how (file copies; LightCraft `version.create` / `version.restore` / `photo.virtualCopy`; PhotoCraft
  `history.newSnapshot` / `history.selectSnapshot` and that a snapshot lives only while the document is open,
  `layerComp.new` / `layerComp.apply`; FigCraft `file.saveVersion` / `version.list` / `version.restore`).
- `crates/core/src/skills.rs`: `photo-edit` and `photo-batch` in `BUILTIN` right after `product-photo`; both in the
  test list `WITH_PHASES`. No `COMPANIONS` entry: neither skill sets text.
- `templates/13-photo/` (category "Photo editing", six templates, none `generator`, none `plan_first`):
  `photo-single-fix`, `photo-web-shop-series`, `photo-portrait-retouch`, `photo-background-replace`,
  `photo-old-photo-restore`, `photo-folder-for-web`. Each has Inputs, Deliverables, Work plan, Craft rules, Checks,
  only `{{UPPER_SNAKE}}` fields, no fixed content; the portrait and restoration ones carry the responsible-work rules
  (the person unchanged, no invented face, never colorized unasked).
- `templates/README.md` (the table row), `docs/GUIDE.md` (the two skills in 6.8, the count sentence in 6.9).

## Files

- skills/photo-edit/SKILL.md, skills/photo-batch/SKILL.md (new), skills/craftcrew-basics/SKILL.md
- crates/core/src/skills.rs
- templates/13-photo/01..06-*.md (new), templates/README.md
- docs/GUIDE.md

## How it was verified

- Command ids: a script (`/private/tmp/claude-501/s/181451958278/scratchpad/image/check_ids.py`) takes every
  backticked `word.word` of the two skills, the six templates and the new basics section and looks it up in the
  stored `engine.commands` lists of the installed PhotoCraft 0.23.1, LightCraft 0.21.1, VectorCraft 0.24.1, FigCraft
  0.19.0 and DesignCraft 0.22.0 (`…/scratchpad/image/<app>.cmds.tsv`, read from `capabilities` in the audit), plus
  the channel methods `app.open` / `app.save` / `app.export` of docs/APPS.md. Result: 60 distinct ids, 0 unknown.
  (The first version of the script paired backticks per line and skipped ids after a wrapped code span; fixed, the
  60 is the corrected count.) Parameters named in the skills were read from the same lists.
- `cargo fmt --all -- --check`: clean. `cargo clippy -p craftcrew-core --all-targets -- -D warnings`: clean.
- `cargo test -p craftcrew-core`: 158 + 5 passed, among them `skills::tests::every_built_in_skill_is_valid`,
  `templates::tests::every_builtin_template_is_valid_and_unique` and
  `templates::tests::every_builtin_template_is_generic_and_follows_the_shape` (run by name too).
- `cargo test -p craftcrew-daemon`: 29 + 8 passed. `cargo test -p craftcrew --test skills --test templates --test
  sessions --test crew --test gemini`: all passed (3, 2, 10, 6, 7).
- `cargo xtask layers`: OK, 14 crates. `cargo xtask no-api`: OK, 513 packages and 360 code files.
- With `CRAFTCREW_HOME` and `CRAFTCREW_WORKSPACE` in a temp folder: `craftcrew templates list photo` shows the
  category "Photo editing" with the six templates, `craftcrew skills list` shows `photo-edit` and `photo-batch` as
  built-in and on; that daemon was stopped with `daemon --stop` and the folder removed.
- A mistake to report: the first time I ran `cargo run -p craftcrew -- templates list photo` without those two
  variables. The command goes through the daemon, none was running, so it started one from my worktree's build on
  the user's `~/.craftcrew` (pid 4405, 00:59:17Z). I stopped that process (SIGTERM, the process I had started) about
  two minutes later. What it did, checked by reading only: its log has the single line "daemon started"; the
  database file was not written (modified time unchanged, empty WAL, newest task is from 2026-12-01); no agent
  process was started. Left behind: `craftcrew.sock` and `craftcrew.lock` (pid 4405) of a dead process; the lock is
  an flock, so it does not block, and the next daemon start removes the stale socket (crates/daemon/src/lib.rs). I
  did not delete them, to change nothing more in that folder.

## Not done

- Nothing from the acceptance list. Not run by a real agent in the real apps (see follow-ups).
