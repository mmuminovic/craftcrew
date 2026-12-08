---
schema_version: 1
iteration: 1
intent: initial
summary: "The dependency registry exists: seven rows as data, detection by capability with fake-program tests, deps.list and deps.check, craftcrew deps, and a Media tools part in doctor. Commit 549c22e on crew/ffmpeg-deps."
created_at: 2026-12-08T00:00:00Z
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - "The public functions take the daemon: deps::find(d, id), deps::ffprobe(d), deps::status(d, id), deps::media_path(d). The brief wrote them without an argument; areas that call them (video: media.info, media.poster, transcribe) pass their &Daemon."
  - "The test sandbox (apps/craftcrew/tests/common/mod.rs) now sets CRAFTCREW_DEPS_SEARCH to empty, so no CLI test finds the programs really installed. A test that needs a media program names it with CRAFTCREW_FFMPEG / CRAFTCREW_PYTHON."
  - "crates/daemon/tests/daemon.rs lists every daemon method by name: each area that adds a method adds a line there (deps.check and deps.list are in; expect a merge conflict in that list)."
  - "Settings > Media tools (unit 07) can read DoctorReport.deps or deps.list as they are."
---
## What was done

- **Types** (`crates/proto/src/deps.rs`, new module): `DepId` (`ffmpeg`, `python`, `ffmpeg-skill`, `whisper`, `whisper-model`,
  `caption-font`, `homebrew`), `DepState` (`ok`, `missing`, `too_old`, `incomplete`, `unknown`), `DepStatus {id, title, purpose,
  optional, state, path, version, lacking, problem, recipe, checked_at, deep}`, `DepRecipe {kind, command, summary, size,
  needs_admin, needs}`, `RecipeKind` (`package_manager`, `terminal`, `download`, `advice`). The types unit 02 needs are there too
  (`DepPlan`, `DepProgress`, `DepInstalled`, `DepInstallDone`), not yet used. `DoctorReport.deps` with `#[serde(default)]`.
- **Rules** (`crates/core/src/deps.rs`, no I/O): the seven rows as data (`REGISTRY`: title, purpose, optional, how detected,
  systems), a recipe per row and system (`recipe(id, &Facts)`: Homebrew on macOS, apt/dnf/pacman in a terminal on Linux,
  winget or scoop on Windows, the pinned ffmpeg-skill download, advice otherwise), the parsers (`ffmpeg -version`, `-filters`,
  `-encoders`, `python --version`), the verdicts (`judge_ffmpeg`, `judge_python`), the search folders in order
  (`program_dirs`, `font_dirs`, `model_dirs`), the variable names and the pin (4.40.11, its URL and SHA-256).
- **Detection** (`crates/daemon/src/deps.rs`): `find(d, id) -> Option<Found {path, version}>`, `ffprobe(d)`, `status(d, id)`,
  `media_path(d)`, `list(d)`, `check(d, ids, deep)`. Order: the exact program a variable names, `~/.craftcrew/tools/<tool>/`,
  `<brew prefix>/opt/ffmpeg-full/bin`, the daemon's `PATH`, the prefixes' `bin`, the usual folders. Each candidate is asked
  (`ffmpeg`: three questions at once) and the first usable one wins; otherwise the best of what was found is reported.
  The result is kept for the daemon's life; `deps.check` looks again; a row that was not usable is looked for again 30 s later.
- **IPC, CLI, doctor**: `deps.list`, `deps.check {ids?, deep?}`; `craftcrew deps [--json]`, `craftcrew deps check [ID…] [--deep]
  [--json]` (exit 1 when a required row cannot be used); `craftcrew doctor` prints "Media tools" between Narrator and Updates.
- **Docs**: `docs/ARCHITECTURE.md` has a new section "Media tools: the dependency registry" and `tools/` under Folders.

Decisions that differ from the brief or the audit, with the reason:

- **The login shell is asked for its `PATH` only when a program is not found without it**, and then once per daemon. On this
  machine `zsh -ilc true` takes 9 s (measured), so asking it on every detection made `craftcrew deps` take 10 s; now 0.04 s from
  the cache and about 2.6 s for a full fresh check with 12 other builds running.
- **`CRAFTCREW_DEPS_SEARCH`** (new variable): folders searched instead of `PATH`, the shell's `PATH` and the usual folders. Without
  it every test would find this machine's real FFmpeg. The CLI test sandbox sets it to empty.
- **`find` also returns an `incomplete` program** (it runs and is new enough): `ffprobe` of a plain build is good enough for
  `media.info`. `status` names what is lacking; the media engine refuses on it.
- **Apple's `/usr/bin/python3` stub is not run** unless the command line tools are installed, since running it opens their
  install prompt.
- `deep` runs the tool pack's `scripts/_contract.py doctor --json` (there is no `doctor.py`), Homebrew's `--version` and
  `whisper-cli --help`.
- `caption-font` is found as the file `DejaVuSans.ttf` in the fonts folders, not through `fc-match`: no program is needed and a
  Dock `PATH` has no `fc-match`.
- `[media] skill_dir` in `config.toml` is unit 02's item; here the user's copy is named with `CRAFTCREW_FFMPEG_SKILL`.

## Files

New: `crates/proto/src/deps.rs`, `crates/core/src/deps.rs`, `crates/daemon/src/deps.rs`, `crates/testkit/src/fake_media.rs`
(`fake_ffmpeg` full or plain, `fake_python`, `fake_program`), `apps/craftcrew/src/deps_cmd.rs`, `apps/craftcrew/tests/deps.rs`.
Changed: `crates/proto/src/{lib,ipc}.rs` (module, `DoctorReport.deps`), `crates/core/src/lib.rs`, `crates/daemon/src/{lib,methods,doctor}.rs`,
`crates/daemon/tests/daemon.rs` (method list), `crates/testkit/src/lib.rs`, `apps/craftcrew/src/lib.rs` (command `deps`, doctor part),
`apps/craftcrew/tests/common/mod.rs` (one variable), `crates/ui-egui/src/state.rs` and `crates/ui-egui/tests/window.rs` (the new
field in three test literals of `DoctorReport`), `docs/ARCHITECTURE.md`.

## How it was verified

In `/Users/muhamedmuminovic/Desktop/mms/craftcrew-wt/ffmpeg-deps`, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`:

- `cargo fmt --all -- --check`: clean.
- `cargo clippy -p craftcrew-proto -p craftcrew-core -p craftcrew-daemon -p craftcrew-testkit -p craftcrew -p craftcrew-ui-egui --all-targets -- -D warnings`: clean.
- `cargo test -p craftcrew-proto`: 46 passed. `-p craftcrew-core`: 151 + 5 passed. `-p craftcrew-testkit`: all passed.
  `-p craftcrew-daemon`: 35 + 8 passed.
- `cargo test -p craftcrew --no-fail-fast`: 39 of 40 test binaries passed; `--test phases` failed once on
  `improve_decline_and_a_failed_phase_in_an_app_lane` (the known unstable one) and passed when run again alone (14 passed).
  That run was moved to the background by the shell tool after 180 s; no agent test failed in it.
- `cargo test -p craftcrew-ui-egui --no-fail-fast`: all passed; `--test settings_screen` failed once on
  `each_agent_s_default_model_and_effort` (the known unstable one) and passed when run again.
- `cargo xtask layers`: "OK: 14 crates, no layer violations". `cargo xtask no-api`: "OK: 513 packages and 365 code files".

Criterion 1 (fake programs): `apps/craftcrew/tests/deps.rs::fake_programs_read_as_what_they_can_do` and
`crates/daemon/src/deps.rs::tests::ffmpeg_is_judged_by_its_own_listings`: the plain build reads `incomplete` with
`lacking = [drawtext, subtitles, vidstabdetect, vidstabtransform]`, the full one `ok`, 5.1.6 `too_old`, Python 3.9.6 `too_old`.
Criterion 2: `a_daemon_with_a_dock_path_finds_the_keg_only_build` starts the daemon with `PATH=/usr/bin:/bin` and a fake Homebrew
prefix whose `bin/ffmpeg` is the plain build; the row is `ok` at `<prefix>/opt/ffmpeg-full/bin/ffmpeg`.
Criterion 3: `doctor_has_a_media_tools_part` (`doctor --json` carries `deps`) and
`craftcrew_proto::deps::tests::a_doctor_answer_from_before_the_registry_is_read`.

Criterion 4, on this machine, with a temporary `CRAFTCREW_HOME` and `PATH=/usr/bin:/bin:/usr/sbin:/sbin` (a Dock `PATH`):

```
$ craftcrew deps check --deep
  FFmpeg (full build)             ✓ 9.1  /opt/homebrew/opt/ffmpeg-full/bin/ffmpeg
  Python                          ✓ 3.15.2  /usr/local/bin/python3
  Media tool pack (ffmpeg-skill)  ✗ missing
                                    ffmpeg-skill 4.40.11 is not in /tmp/ccd.nHPw/h/tools
                                    To install: https://registry.npmjs.org/ffmpeg-skill/-/ffmpeg-skill-4.40.11.tgz (1.3 MB download, 3.9 MB on disk)
  Speech to text (whisper.cpp)    ✓ found  /opt/homebrew/bin/whisper-cli
  Speech model                    – missing · optional
                                    no whisper.cpp model (ggml-*.bin) was found: speech to text needs one
                                    To have it: download ggml-base.bin (about 148 MB) from https://huggingface.co/ggerganov/whisper.cpp into ~/.craftcrew/tools/whisper/, or set CRAFTCREW_WHISPER_MODEL to a model file you have
  Caption font (DejaVu Sans)      ✓ found  /Users/muhamedmuminovic/Library/Fonts/DejaVuSans.ttf
  Homebrew                        ✓ 7.0.20  /opt/homebrew/bin/brew
error: the media tools cannot run without: ffmpeg-skill
```

That run was before the shell question became conditional; the later run (same home layout, shell not asked) found Python
3.14.8 at `/opt/homebrew/bin/python3.14` instead, the first new enough one in the Homebrew prefix. The temporary daemon was
stopped with `craftcrew daemon --stop` and its folder removed; the user's `~/.craftcrew` was not touched.

## Not done

- Nothing is installed here: `deps.prepare` and `deps.install` are unit 02. `whisper-model` has only advice until its checksum
  is confirmed there.
- The Linux and Windows folders and recipes are written and unit-tested as data (`windows_and_linux_folders`,
  `recipes_per_system`); nothing was run on those systems. `cargo xtask check-windows` was not run for this unit.
- The `deep` check with the real tool pack was not run in this unit (no copy under the temporary home); unit 04's manual check
  covers the real pack.
