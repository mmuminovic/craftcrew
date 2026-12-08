---
schema_version: 1
iteration: 1
intent: initial
summary: "Every spelling of a command is normalized to one form before the policy decides and before it is sent; batches are followed into batches; FilmCraft's export queue and quick export are checked as writes"
created_at: 2026-12-08T01:10:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "The exact step shape of SolidCraft's `engine.batch` and PdfCraft's `doc_batch` / `action_run` is not documented in docs/APPS.md; they are read with the general step shapes (`commands` / `steps` / `calls`, `{command|id}` or `{method, params}`)"
  - "CADCraft's official `command_line {text}` and SoundCraft's `menu_invoke {path}` run commands from free text or a menu path and are still classified by the tool's name"
  - "Whether `export.quick` without `path` can write over a file is not documented; it stays risky (asks in Standard)"
---

## What was done

- `craftcrew_core::policy::normalize(app, method, params)`: `engine.execute {command}`, `{id}`, `{command_id}`, the method
  `command` and `command.run {id}` all become `engine.execute {command, params}`; `ui.menu.invoke {id}` becomes
  `ui.menu.invoke {command}` (still a menu choice). A command call with no id, a non-string `command`, or two different
  ids is an error ("… nothing was sent"). Other methods pass unchanged.
- `Policy::decide_with` normalizes by itself, so no caller can decide one spelling and send another; an error is `Deny`.
  Dangerous still returns `Allow` first.
- The hub (`HubCall::Channel`) normalizes before the classification lookup, the decision and the send. In Dangerous a call
  that cannot be normalized goes as the agent wrote it. `Hub::allowed` names the approval after the normalized command.
- A method no name rule knows is looked up in the app's command list (GridCraft takes any command id as a method), so the
  user's reviews and "not reviewed yet" count there too.
- Batches: `batch_steps` now reads `commands`, `steps` and `calls`, steps as `{command|id|command_id, params}`,
  `{method, params}` or a bare id, and follows a batch inside a batch (eight deep). A batch (`*.batch`, the official batch
  tools) with a step that names no command is refused.
- Official tools (the same hole on the `<app>__<tool>` side, found while reading the installed CLIs' tool lists):
  `execute`, `execute_command` and `ui_menu_invoke` are now decided as the command they run (before: by the tool's name,
  i.e. an edit), `control_call` (PhotoCraft) as a channel method; a command tool without an id is refused.
- Wire: `ui.menu.invoke {command}` also carries `id` (`craftcrew_craft::control::wire`), the key PhotoCraft, TextureCraft
  and MaterialCraft document (APP-22).
- `capabilities`: FilmCraft `export.queue.add`, `export.quick` (Overwrite); also `graphics.template.thumbnail`,
  `lumetri.presetThumbnails`, `tts.preview` (`path`) and `clip.extractAudio` (`dir`), risky only with the path (parameter
  rules in `policy.rs`); EffectCraft `renderQueue.setOutput`. Taken from the installed versions' `engine.commands`
  (FilmCraft 0.20.1, EffectCraft 0.25.1), read from `~/.craftcrew/craftcrew.db` read-only.
- `docs/APPS.md`: § "How the permission policy looks at parameters" (one form, batches, official tool names) and the
  Risky actions of FilmCraft and EffectCraft.

## Files

- `crates/core/src/policy.rs` (normalize, batches, parameter rules, unit tests; the private path helper `normalize` is now `lexical`)
- `crates/core/src/hub.rs` (Channel branch, `allowed`, `COMMAND_TOOLS` / `CHANNEL_TOOLS`, three tests with a recording backend)
- `crates/core/tests/policy.rs` (table rows; `every_alias_is_decided_as_the_command`)
- `crates/craft/src/capabilities.rs`, `crates/craft/src/control.rs`, `crates/craft/tests/dialect.rs`
- `apps/craftcrew/tests/hub.rs` (`an_alias_of_a_command_goes_through_the_policy_and_is_sent_in_one_form`, against fake-craft)
- `docs/APPS.md`

## How it was verified

In the worktree, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`:

- `cargo fmt --all -- --check`: clean.
- `cargo clippy -p craftcrew-core -p craftcrew-craft -p craftcrew-daemon -p craftcrew --all-targets -- -D warnings`: clean.
- `cargo test -p craftcrew-core`: 148 unit + 6 policy tests pass. Criterion 1: `every_alias_is_decided_as_the_command`
  (8 spellings × 7 commands × 4 modes, among them a documented risky command, one waiting for review and a batch inside a
  batch) and `hub::tests::an_alias_of_a_command_gets_the_commands_decision`. Criterion 3: the row
  `export.queue.add {path: <existing file outside>}` → read D, standard N, auto D, dangerous A in `the_table`.
- `cargo test -p craftcrew-craft`: all pass (dialect: the menu request carries both keys).
- `cargo test -p craftcrew-daemon`: 29 + 8 pass.
- `cargo test -p craftcrew --test hub` (5 pass; criterion 2: fake-craft's request log holds only
  `engine.execute {command: "file.new", params}` for the three spellings, no `command` / `command.run` request, and
  `ui.menu.invoke {command, id}`), and `--test approvals`, `permissions`, `official_mcp`, `transfer`, `headless_app`,
  `mcp_control`, `reviews`, `commands`: all pass.
- `cargo xtask layers`: OK. `cargo xtask no-api`: OK.

## Not done

- Not run against the real apps: that every app accepts `ui.menu.invoke` with both `command` and `id` is from
  `docs/APPS.md` (most take either); no real app was started.
- The full `cargo xtask ci` and the UI crate's tests were not run (no public type changed).
