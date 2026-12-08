---
schema_version: 1
iteration: 1
intent: initial
summary: "The layers check now needs a line for every workspace crate (L0 to L7, test, tool) and enforces the order, the test kit as a dev-dependency only and nothing on xtask; no-api knows 33 hosts (model providers and services that make pictures, video and speech) and refuses HTTP client crates; craftcrew --version and craftcrew-app --version print the version with the commit and dirty."
created_at: 2026-12-08T02:20:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "clippy::indexing_slicing stays off: 231 warnings in shipped targets at the audit (107 in apps/craftcrew, 38 in ui-egui). Turning it on is the user's decision (out of scope here)."
  - "Both checks were run on the tree as it is now: wave 1 of eleven areas (449a930) plus this branch. The work of ffmpeg-deps and apps-core and all of wave 2 was not in the tree; the checks run again in every cargo xtask ci after each merge."
  - "Decision: there is no About screen in the window, so 'the About text' is --version of both programs. The macOS About panel reads Info.plist, which xtask bundle writes (not in this unit's files): it still shows the version only."
  - "After a commit or a change to the programs' sources, the next build compiles apps/craftcrew and apps/craftcrew-app again (the commit is in them). A docs or test change alone does not."
  - "Decision: the narrator's two services (ElevenLabs with the user's own key, Edge TTS) are not on the forbidden list; they are the documented exception."
---

## What was done

**Layers** (`xtask/src/layers.rs`)

- `LAYERS` is a table of every workspace crate: `craftcrew-proto` L0; `craft`, `agents`, `ipc`,
  `mcp`, `tts` L1; `core` L2; `recipes` L3; `daemon` L4; `ui-egui` L5; `craftcrew` L6;
  `craftcrew-app` L7; `craftcrew-testkit` test; `xtask` tool.
- New violations: a workspace crate without a line (`NoLayer`, the message says where to add it);
  a shipped crate with a normal or build dependency on a crate that is not of a lower layer
  (`NotBelow`); a shipped crate that names the test kit as anything but a dev-dependency
  (`TestOnly`); any crate that depends on the tool (`OnTool`). Dev-dependencies among shipped
  crates are not ordered. The UI rules are unchanged.
- `cargo xtask layers` prints the layer beside each crate.

**No API** (`xtask/src/no_api.rs`)

- `forbidden_hosts()` now returns 33 hosts with the reason for each: 13 of model providers (the
  four from before, then Azure OpenAI, Mistral, Groq, DeepSeek, xAI, Cohere, Together, OpenRouter,
  Hugging Face inference) and 20 of services that make pictures and video (Replicate, fal,
  Stability, Runway, Luma, Kling, Black Forest Labs, Ideogram, Leonardo, MiniMax) or speech and
  transcripts (Deepgram, AssemblyAI, PlayHT, Cartesia, Google's and Azure's speech APIs). They are
  looked for in every code file, tests included, as before.
- `HTTP_CLIENT_CRATES` (16 exact names: reqwest, ureq, hyper, isahc, surf, curl, …) and
  `http_client_violations`: such a package anywhere in the resolved graph fails the check. `http`
  and `httparse` (used by tungstenite) are not clients and are not listed.

**Build identity**

- `apps/craftcrew/build.rs` (new) sets `CRAFTCREW_VERSION_LONG`: `0.9.0 (4ac43e4)`,
  `0.9.0 (4ac43e4, dirty)` when the programs' sources differ from the commit, plain `0.9.0` outside
  a git checkout. It watches those sources and the checked-out commit's files (found through git,
  so it works in a worktree), takes no git lock and does not rewrite the index.
- `apps/craftcrew/src/lib.rs`: `pub const VERSION_LONG` and `version = VERSION_LONG` on the command
  (nothing else touched). The version is still the second word, which the Windows self-update reads.
- `apps/craftcrew-app/src/main.rs`: `--version` / `-V` print `craftcrew-app <the same text>`; the
  usage text names it. The first comment line and the package description of the app no longer say
  "Claude Code and Codex" without Gemini (the two leftover lines from wave 1).

**Docs** (`docs/ARCHITECTURE.md`): the layer of both programs, the test kit and xtask in the tree;
the rules of the table; the generation services and the HTTP client rule under hard rule 2; a
paragraph "Which build this is"; a stale duplicate of the quality-check line (left by a merge) removed.

## Files

`xtask/src/layers.rs`, `xtask/src/no_api.rs`, `xtask/src/main.rs`, `apps/craftcrew/build.rs` (new),
`apps/craftcrew/src/lib.rs`, `apps/craftcrew/tests/cli.rs`, `apps/craftcrew-app/src/main.rs`,
`apps/craftcrew-app/Cargo.toml` (description), `docs/ARCHITECTURE.md`.
Commit `4ac43e4` on `crew/quality`.

## How it was verified

In the worktree, `CARGO_BUILD_JOBS=3`.

- Criterion 1: `a_crate_that_is_not_in_the_table_fails` (a workspace crate `craftcrew-media`
  without a line gives exactly `NoLayer`); also `a_shipped_crate_depends_only_on_lower_layers`,
  `the_test_kit_is_a_dev_dependency_only_and_nothing_depends_on_a_tool`,
  `the_table_has_each_crate_once_and_knows_its_kinds`.
- Criterion 2: `a_generation_service_host_fails_also_in_a_test_file` (a file under
  `crates/daemon/tests/` with Replicate's host gives the violation with its line; every listed host
  is found in a shell script too); `http_client_crates_are_found_by_their_exact_name`.
  `cargo test -p xtask`: 42 passed (29 before).
- Criterion 3: after the commit, `cargo build -p craftcrew -p craftcrew-app` and then
  `craftcrew --version` printed `craftcrew 0.9.0 (4ac43e4)` and `craftcrew-app --version`
  `craftcrew-app 0.9.0 (4ac43e4)`; before the commit both said `(5884117, dirty)`. The test
  `version_prints_the_version_and_the_commit` (`apps/craftcrew/tests/cli.rs`) compares with
  `git rev-parse --short HEAD`; `cargo test -p craftcrew --test cli`: 3 passed;
  `cargo test -p craftcrew-app`: 12 passed (one new).
- The build script does not run again when nothing of the programs changed: a second build, one
  after `git status`, and one after touching `docs/GUIDE.md` and a test file all ended in under
  0.2 s without compiling.
- Part 3, both checks on the tree: `cargo xtask layers`: "OK: 14 crates, no layer violations" (the
  table printed with every crate's layer); `cargo xtask no-api`: "OK: 516 packages and 409 code
  files, no API dependencies". Nothing found: no HTTP client crate in the graph (tungstenite and
  native-tls are the only network crates), no listed host in any code file.
- Criterion 4: `cargo fmt --all -- --check` clean; `cargo clippy -p xtask -p craftcrew
  -p craftcrew-app --all-targets -- -D warnings` clean.

## Not done

- The lint `clippy::indexing_slicing` (out of scope, see follow_ups).
- The commit in the macOS About panel (Info.plist) and in `craftcrew daemon --status`.
- `cargo xtask check-windows` was not run for this unit.
- The checks on the state after wave 2: that state does not exist yet.
