---
schema_version: 1
iteration: 1
intent: initial
summary: "The hub's transfer takes a file (from_file), placing into PhotoCraft works without AI by opening, copying over and closing, and PhotoCraft's headless-only official tools are not offered to window tasks; the manager's wave-2 decisions for apps-core are in a commit of their own."
created_at: 2026-12-08
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "The placing plan was run only against fake-craft. Against a real PhotoCraft three things are taken from its own command list (0.23.1) and the task history, not from a run: that `ui.inspect` gives `session.documents` with `session.active` as the zero-based tab index, that `file.close {document: <index>}` closes a tab that is not the active one, and that `document.activate {document: <index>}` takes that index. One manual run in `cargo xtask smoke` would confirm them."
  - "When a step fails after `app.open` (the copy is refused, say), the opened file stays open as a document of its own; the error names the step. Nothing closes it automatically."
  - "Skills that describe the three calls by hand (product-scenes, ai-commercial, social-formats) were left as they are; only craftcrew-basics and PhotoCraft's agent note now name `transfer` with `from_file` first. The image and skills areas may shorten theirs."
  - "The window's tool list is filtered only for PhotoCraft; other apps' bridge-only failures were not looked for."
---
## What was done

### The unit (commit `78ce5b5`… see Files for the hash)

1. **`from_file` in the hub tool `transfer`** (APP-13). Schema: `from_app` or `from_file` (one of them), `format` only with `from_app`; required are `to_app` and `as`. A relative path is taken from the task folder. Before anything is copied the hub checks that the file exists, is a file, and lies inside the workspace or one of the task's material folders, with links resolved (`transfer_source`); a read-only task is refused there too. The file is copied into `exchange/` as `<name>-<time>.<ext>` and placed or opened (the daemon's `transfer {file}` already did the rest).
2. **Placing into PhotoCraft without AI** (IMG-01). `craftcrew_craft::adapters`: `Call` got three kinds of step: `Documents {keep, file}` (a `ui.inspect` read for the open documents; the active one's index is kept), `Own {id, params}` (a command on the document the plan itself opened: decided as a change, not by the risky table) and `Optional {id, params}` (sent only when the version has the command). `Doc::{Target, Opened}` stand for indexes in params (`Doc::param()`), `Docs` keeps and fills them (`Call::request_with`). `PhotoCraft::import_or_place` is now: look (target = the active document), `app.open {path}`, look again (the active one must be that file, the count one more; a tab that landed before the target moves the target up), `layer.copyToDocument {document, source, center: true}`, `document.activate {document: target}` where the version has it, `file.close {document: source, save: "discard"}`. When the file did not open as a document of its own, or another document is active than the one just opened, nothing is copied and nothing closed (so a document the user switched to is never closed with `discard`). `check` makes the plan unsupported without `layer.copyToDocument` or `file.close` (an agent then does it, as before). `core::transfer::run_plan` and `adapters::run` carry the indexes.
3. **Headless-only official tools** (IMG-06). `craftcrew_craft::capabilities::tools_for_window` and `headless_only_tool`: for PhotoCraft `doc_place`, `doc_select`, `doc_close`, `doc_export_layers`, `doc_replace_smart_object` are left out, and `doc_save` / `doc_export` lose `format`, `quality`, `tiffLayers`, `dpxBits`, `index`. The daemon applies it in `official::known_tools` (window tasks only; a headless task and the stored list keep everything). Called anyway, the hub sends nothing and says what works instead.
4. **fake-craft**: PhotoCraft has tabs (`ui.inspect` › `session {active, documents}`), `app.open` opens one, and `file.new`, `layer.copyToDocument`, `document.activate`, `file.close {document}` work on them; its fixture has `layer.copyToDocument` and `document.activate` (14 commands). Its official server lists the document tools; with the window `doc_place` is refused with the real app's words.
5. **Words**: the agent prompt, PhotoCraft's agent note, `skills/craftcrew-basics/SKILL.md`, the hub tool's description and `craftcrew transfer --help` say that `transfer` with `from_file` places a file; `docs/ARCHITECTURE.md` (Transfer between apps), `docs/GUIDE.md` (6.6), `docs/APPS.md` (`photocraft-cli mcp`).

### The manager's decisions for apps-core (commit `6eea957`)

- **Risky commands added** (`capabilities.rs`): VectorCraft `script.run`, `ui.runScript`, `ui.runInstalledScript` (Code); EffectCraft `library.install`, `library.update`, `library.preview`, `effect.plugins.install`, `effect.helpers.load`, `effect.helpers.scan`, `file.runStartupScripts`, `file.runShutdownScripts` (Code), `library.refresh` (Outside); LightCraft `lens.downloadDatabase` and FigCraft `font.download` (Profile); DesignCraft `layout.alternate.delete` (Discard) and `links.unembed` (Overwrite: its `dir` is checked). LightCraft `app.export {conflict: "overwrite"}` and FigCraft `file.save {overwrite}` needed no entry: the path rules decide them (test rows prove it). A test holds that no server is started with `--allow-plugin-grants`.
- **An EffectCraft render by where its queue writes** (`Hub::render_in_the_task`): in Standard and Auto the hub reads `renderQueue.list` before `renderQueue.render`; when the queue has items, each names its output, and every output is inside the task's own folders (links resolved), it is decided as a change. Otherwise as before (asked in Standard, refused in Auto).
- **VectorCraft picture exports say their size**: the adapter sends `scale: 1` with `document.export` for png, jpg, webp, gif, tiff, bmp, psd (transfers and a recipe's transfer step go through it). No recipe calls `document.export` itself; `logo-everywhere` uses `document.exportForScreens` with explicit scales.
- **`long_jobs` tests**: the job is 12 s and the fake's reply deadline 4 s (it was 75 s and 60 s); the four tests take 18 s together instead of about 90. The two render tests now run in Standard mode with the output in the task folder, which also covers the render decision end to end.

### Decisions

- `from_file` reads only the workspace and the task's material, as `image_info` does; a file elsewhere is refused with "copy it into the task folder first".
- The close of the opened document is not asked about in Standard: the transfer opened it from a file and did not change it. An agent's own `file.close` is still risky.
- The opened document is recognised by being active, by the document count, and by its `path` or name; a mismatch stops the plan before the copy. This is stricter than the three calls an agent makes by hand.
- Decision by the manager's note on EffectCraft: `Auto` is treated as Standard for a render inside the task's folders (it would otherwise refuse a risky command outright).
- `lens.downloadDatabase` and `font.download` are Profile (they change the app's own data), not Code.

## Files

`crates/craft/src/{adapters,capabilities}.rs`, `crates/craft/tests/adapters.rs`, `crates/core/src/{hub,transfer,runner}.rs`, `crates/core/src/prompts/agent.md`, `crates/core/tests/policy.rs`, `crates/daemon/src/official.rs`, `crates/testkit/src/fake_craft/{server,mcp}.rs`, `crates/testkit/fixtures/craft/photocraft/commands.json`, `apps/craftcrew/src/lib.rs` (help text), `apps/craftcrew/tests/{transfer,official_mcp,commands,long_jobs}.rs`, `skills/craftcrew-basics/SKILL.md`, `docs/{APPS,ARCHITECTURE,GUIDE}.md`. Commits on `crew/apps-core`: `6eea957` (the manager's decisions), then the unit's.

## How it was verified

In the worktree, `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`.

- Criterion 1: `cargo test -p craftcrew --test transfer a_file_of_the_task_is_placed_in_one_call`: a PNG in the task's `assets/references/` goes into VectorCraft (`file.place`) and FigCraft (`file.import`) with one `transfer` call each, and into PhotoCraft by a path relative to the task folder; a file outside, a missing one, a folder, a link that leads outside, both sources, no source and a read-only task are refused and copy nothing.
- Criterion 2: `a_picture_is_placed_into_the_active_photocraft_document_without_an_agent`: `craftcrew transfer vectorcraft photocraft --format png --as place` is one transfer task, Done, no agent's; the apps got `document.export {scale: 1}`, `app.open`, `layer.copyToDocument {document: 0, source: 1, center: true}`, `document.activate`, `file.close {document: 1, save: "discard"}`; no approval was asked in Standard; a file through the daemon's `transfer {file}` lands as a layer and its document is closed again. `cargo test -p craftcrew-craft --test adapters`: 3 passed (`placing_into_photocraft_opens_copies_and_closes` with three documents open, a version without `document.activate`, one without the copy, and what `Docs` refuses).
- Criterion 3: `cargo test -p craftcrew --test official_mcp tools_that_work_only_headless_are_not_offered_with_the_window`: `tools/list` and `app_tools` of a window task have none of the five, `doc_save` has only `path`, a call of `photocraft__doc_place` (directly and through `app_tool`) answers "works only in a headless task … `transfer` with `from_file`", the stored list is whole, and a headless task has `doc_place`.
- The manager's decisions: `cargo test -p craftcrew-core --test policy` (9 passed, `newer_commands_that_run_code_download_or_delete`), `--lib a_render_into_the_tasks_folders_is_not_asked_about`, `cargo test -p craftcrew --test long_jobs` (4 passed in 18 s).
- `cargo test -p craftcrew-craft -p craftcrew-core -p craftcrew-testkit -p craftcrew-daemon -p craftcrew-recipes`: exit 0, 591 passed. `cargo test -p craftcrew` (all CLI tests): exit 0, 272 passed.
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`: clean. `cargo xtask layers`, `cargo xtask no-api`: OK.

## Not done

- Nothing was run against a real PhotoCraft (see the first follow-up).
- Batch image processing is out of scope (the image area).
