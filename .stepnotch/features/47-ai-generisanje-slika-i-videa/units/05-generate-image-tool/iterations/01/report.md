---
schema_version: 1
iteration: 1
intent: initial
summary: "Hub tool generate_image with Codex as the generator: one run per picture with only the image tool, picture checked and copied into assets/generated with a prompt log, audit row and events; per-message limit with approval; the image tool off in every ordinary Codex run. Built on the audit's facts, not yet confirmed by a real run."
created_at: 2026-12-08T02:18:22Z
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - "The real Codex has never been asked for a picture by this code. What the run prints and where it saves are assumptions kept in craftcrew_agents::codex::image_output and image_command; cargo xtask smoke --generate codex now runs exactly that command and prints what image_output reads, so one run by the manager confirms or corrects them."
  - "Open until that run: whether the image tool is offered under --sandbox read-only with --ephemeral and --ignore-user-config, and whether -i files reach the tool as references."
  - "When the output names no file, the newest file that was not in CODEX_HOME/generated_images before the run is taken; a picture another Codex conversation of the user saved in the same minute would be taken instead."
  - "No migration 025 was used: the session's image options are in SessionSettings JSON (generate_images, images_per_message) and the defaults in config [images]."
  - "A task without an app gets no generate_image (like every hub tool); the approval past the limit is carried by the task's first app."
  - "agy (Antigravity) is not a generator yet, as the brief says."
  - "The CLI has no flag for the session's image options; sessions.send takes generate_images and images_per_message, and unit 7 adds them to the window."
  - "apps/craftcrew/tests/codex_isolation.rs (agents area) and the adapter's isolation unit test now filter features.plugins instead of features., because every Codex run carries features.image_generation=false."
  - "A Codex whose image_generation feature is listed but off in the user's settings now counts as a generator (the picture's run turns it on); CODEX_IMAGES_OFF is gone, CODEX_IMAGES_OFF_IN_SETTINGS is part of how."
---
## What was done

**The tool** (`crates/core/src/hub.rs`, `crates/core/src/generate.rs`). `generate_image {prompt, references?, size?, name?}` is listed right after `render_html`. Checked before anything starts: the mode (refused in Read only), the switch, the prompt (1 to 4000 characters), `size` (`auto`, `square`, `landscape`, `portrait`, a ratio such as `16:9`, or pixels such as `1536x1024`; only the shape goes on, as words in the generator's prompt), `name` (a file name without extension, default `image`) and up to 4 references (PNG, JPEG or WebP of at most 20 MB, inside the task's folders or its material, resolved through links). `HubBackend` got `image_budget()` and `generate_image()` with refusing defaults.

**The limit per message.** `ImageBudget {allowed, made, max}`: `allowed` and `max` from the session (`SessionSettings.generate_images`, `images_per_message`, also parameters of `sessions.send`), else from the settings (`[images] generate = true`, `max_per_message = 8`, both known keys of `config set`). `made` is the number of `generate_image` audit rows of the task and of the tasks with its `batch_id` (`repo::count_message_audit`). Past the limit: Standard asks the user (`ApprovalAsk`, action `generate_image`, in the task's first app; "always for this task" lifts the limit for the task), Auto is refused without asking, "Dangerously skip permissions" is never asked. A limit of 0 asks for every picture.

**The generator** (`crates/daemon/src/generate.rs`, `crates/agents/src/codex.rs`). Codex must be installed, signed in with a ChatGPT account and list the `image_generation` feature; each one missing is its own "No picture generator is available on this computer: ..." with what to do instead. One run per picture, one at a time in the daemon: `codex -c forced_login_method="chatgpt" exec [-i <reference>]... --json --skip-git-repo-check --ephemeral --ignore-user-config --ignore-rules -C <scratch> --sandbox read-only -c features.image_generation=true -c features.plugins=false -c model_reasoning_effort="low" -`, the prompt on stdin, through `spawn_agent_process` (cleaned environment, no API key), in `cache/generate/<id>/` (removed afterwards), 300 s at most (`CRAFTCREW_GENERATE_TIMEOUT_MS`), stopped at once when the task that asked ended. New `spawn::run_to_end` runs a CLI to its end with a time limit and a stop check.

**The picture.** Must be a PNG, JPEG or WebP by its own bytes (`image_info`) and at most 50 MB. Copied (Codex's own copy stays) to `<assets>/generated/<name>.<ext>` (`layout::GENERATED`, `generated_dir`; `-2`, ... when taken). `GENERATED.md` beside it gets an entry (file, size, generator and version, time, seconds, references, prompt, rewritten prompt), the audit a row `generate_image`, the task the events `Generated {path, prompt, generator, width, height, n, max, seconds}` (new in `AgentEvent`) and `FileWritten`. The answer carries path, size, count and the picture itself up to 3 MB.

**Errors, each its own**: no generator; turned off; read only; the limit (denied, not answered, refused in Auto); the plan's limit (`detect_limit`, with when it resets; not recorded as the agent's own limit); `CANNOT:`; the run failed; out of time; no file; not a picture. None leaves a file, a log entry, an audit row or an event.

**Ordinary Codex runs** carry `-c features.image_generation=false` (`IMAGES_OFF`), new and resumed, in every mode: the setting `--disable image_generation` writes, as a key because Codex refuses to start for a feature flag it does not know and ignores an unknown key (same reason as `features.plugins=false`).

**Unconfirmed facts in one place.** `codex::image_output(stdout, codex_home)` holds everything no real run has confirmed (item `image_generation` with `saved_path` and `revised_prompt`; folder `$CODEX_HOME/generated_images`) and says so in its comment; `image_command` holds the command. The picture is looked for in this order so that neither fact is relied on alone: the tool's item, a picture path in the agent's answer, a picture path in any event, then the newest file that was not in the folder before the run.

**Smoke.** `cargo xtask smoke --generate codex` now starts `image_command` itself (same flags as the hub) and its section has a line with what `image_output` read. Not run.

**Tests' stand-in.** `craftcrew_testkit::fake_image`: the fake `codex` started with `features.image_generation=true` writes a media fixture to `$CODEX_HOME|~/.codex/generated_images/<thread>/ig_<n>.<ext>` and prints the expected events; `FAKE_IMAGE[_CODEX]` = `png`, `jpeg`, `webp`, `unnamed`, `answer`, `text`, `none`, `limit`, `fail`, `hang`, or a file holding one of these words.

## Decisions

- No migration (see follow-ups): migrations 021 to 024 are not in this branch and the numbering test allows no gap.
- `--sandbox read-only` for the picture's run: the tool is Codex's own and nothing else is to be written.
- The limit counts pictures that were made, not attempts.
- A stopped, failed or `CANNOT:` run never yields a picture, whatever is on disk.
- A feature listed but off counts as a generator.
- The generator's prompt names no tool of one CLI and asks for the path only if the tool told it (else `DONE`), so a model that does not know the path does not answer `CANNOT:`.

## Files

New: `crates/core/src/generate.rs`, `crates/daemon/src/generate.rs`, `crates/testkit/src/fake_image.rs`, `apps/craftcrew/tests/generate_image.rs`.
Changed: `crates/core/src/{hub,layout,config,lib}.rs`, `crates/core/src/repo/{audit,mod}.rs`, `crates/daemon/src/{hub,lib,sessions}.rs`, `crates/agents/src/{codex,spawn,capabilities}.rs`, `crates/agents/tests/capabilities.rs`, `crates/proto/src/{lib,ipc,text}.rs`, `crates/testkit/src/{fake_agent_run,lib}.rs`, `apps/craftcrew/src/run.rs`, `apps/craftcrew/tests/{hub,agents_capabilities,codex_isolation}.rs`, `xtask/src/generate.rs`, `docs/ARCHITECTURE.md` (AI generation), `docs/SMOKE.md`, `docs/GUIDE.md` (two rows in the settings table).

## How it was verified

All in the worktree, `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`:

- `cargo fmt --all -- --check`: clean.
- `cargo clippy -p <crate> --all-targets -- -D warnings` for craftcrew-proto, craftcrew-core, craftcrew-agents, craftcrew-testkit, craftcrew-daemon, craftcrew, craftcrew-ui-egui, xtask: clean.
- `cargo test -p` craftcrew-proto, craftcrew-core, craftcrew-agents, craftcrew-testkit, craftcrew-daemon, xtask, craftcrew-ui-egui: all pass.
- `cargo test -p craftcrew --no-fail-fast`: 48 test binaries passed and 1 failed (`codex_isolation`, which compared every `features.` setting); after the fix `codex_isolation`, `agents_capabilities`, `generate_image` and `hub` were run again and pass. The whole CLI suite was not run a second time after that fix.
- `cargo xtask layers`, `cargo xtask no-api`, `cargo check --workspace --all-targets`: pass.

By criterion:
1. `apps/craftcrew/tests/generate_image.rs` `claudes_call_gives_a_picture_in_the_sessions_assets_with_its_log_audit_row_and_event`: the stand-in Claude calls the tool in a session; PNG in `assets/generated/hero.png`, entry in `GENERATED.md`, audit row, `generated` and `file_written` events, and the generator's arguments (no hub, no API variable, scratch folder removed).
2. Same file: `no_generator_says_which_part_is_missing` (too old, not installed, API key), `the_plan_limit_a_file_that_is_not_a_picture_and_a_run_that_fails_are_each_their_own_error`, `read_mode_refuses_before_anything_is_started`, `turned_off_in_the_settings_and_a_limit_of_the_sessions_own`; core `hub::tests::generate_image_*`; daemon `generate::tests::*`.
3. `the_ninth_picture_of_a_message_asks_for_approval`: eight without a question, the ninth waits and is made after `craftcrew approve`, the tenth is denied.
4. `crates/agents/src/codex.rs` `a_tasks_run_has_the_image_tool_off` (new, resumed, every mode) and the exact argument lists; end to end in the first CLI test.
5. Commit `39122da` on `crew/ai-generation`.

## Not done

- Nothing was generated for real and the smoke was not run (the manager runs it); see the first three follow-ups.
- `agy` as a generator.
- The window (card, Options, Settings rows): unit 7. Skill and note texts: unit 6.
