---
schema_version: 1
iteration: 1
intent: initial
summary: "CraftCrew installs missing media dependencies after a plan the user agrees to: deps.prepare, deps.install with progress pushes, logs and audit, the pinned ffmpeg-skill and whisper model downloads, [media] skill_dir, and craftcrew deps install. Nothing was installed on this machine. Commit c29237a on crew/ffmpeg-deps."
created_at: 2026-12-08T00:00:00Z
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - "No real install was run: every recipe ran only against stand-in brew, curl and terminal programs. The first real `craftcrew deps install ffmpeg-skill` (1.3 MB) is worth doing by hand before unit 07 puts a button on it."
  - "The whisper model's SHA-256 is the one its repository publishes (Git LFS pointer and x-linked-etag); the 148 MB file itself was not downloaded and hashed here."
  - "Push has a new variant Push::Dep(DepProgress). crates/ui-egui/src/state.rs has an empty arm for it; unit 07 (Settings > Media tools) fills it."
  - "Linux (apt, dnf, pacman in a terminal) and Windows (winget, scoop) recipes are written and tested as data only; they were never run on those systems."
  - "deps.install does not ask anything itself, as updates.apply does not: the client shows the plan from deps.prepare and asks. The desktop app must do the same in unit 07."
---
## What was done

- **The plan** (`craftcrew_core::deps::plan`, no I/O): for the wanted rows in a fixed order (`homebrew`, `ffmpeg`, `python`,
  `ffmpeg-skill`, `whisper`, `whisper-model`, `caption-font`) it gives the steps to run and `DepPlan {ids, steps, commands,
  size, needs_admin, opens_terminal, warnings}`. A row that is `ok` is left alone; a row with only advice is never a step;
  a row that needs Homebrew is not a step while Homebrew is missing, and the plan says so in a warning. Homebrew's installer
  is never added by the plan: it is a step only when `homebrew` is asked for by name, and then it only opens a terminal.
- **`deps.prepare {ids}`** detects every row again and returns the plan. Nothing else runs.
- **`deps.install {ids}`** (`crates/daemon/src/deps/install.rs`) plans again on the daemon, then runs the steps, one install at
  a time. The four kinds of recipe:
  - package manager command run by CraftCrew (Homebrew with `NONINTERACTIVE=1`, winget, scoop), through `run_installer` of
    `crates/agents/src/install.rs`, with the installer's current line pushed while it runs;
  - command opened in a terminal the user sees (`sudo …`, Homebrew's installer), through `agent_install::open_terminal`
    (made `pub(crate)`); CraftCrew does not wait for the window. `CRAFTCREW_TERMINAL=<program>` is started instead;
  - download with `curl` (`--proto =https`, `--max-filesize` a little over the pinned size), SHA-256 checked with
    `craftcrew_craft::install::sha256` before anything is unpacked; an archive is unpacked beside its place and swapped in
    whole; a file that differs is deleted;
  - advice: never run.
  Each step pushes `Push::Dep(DepProgress {id, step, done, total})`, writes `~/.craftcrew/logs/deps/<id>-install.log` and one
  audit row `dep_install {id, kind, command, success, opened_terminal, log}`, may take 60 minutes, and ends with the row
  detected again. A step that ended well while the row is still not `ok` is reported as an error. A failed step does not
  stop the ones after it. Result: `DepInstallDone {installed: [DepInstalled {id, ran, opened_terminal, log, error, status}]}`.
- **Pinned downloads**: `ffmpeg-skill` 4.40.11 from the npm registry, SHA-256 `1c4d1d68…5e30`, into
  `~/.craftcrew/tools/ffmpeg-skill/4.40.11/`; whisper.cpp's `ggml-base.bin`, 147,951,465 bytes, SHA-256 `60ed5bc3…2efe`, from a
  commit-pinned address of its repository, into `~/.craftcrew/tools/whisper/ggml-base.bin`. The size is in the plan before
  the question ("148 MB download").
- **`[media] skill_dir`** in `config.toml` (`craftcrew config set media.skill_dir ~/.claude/skills/ffmpeg-skill`): the user's
  own copy is used instead of the pinned one and only read. A folder without `mcp/server.py` reads `missing`.
- **`craftcrew deps install <ID…|--missing> [--yes] [--json]`**: prints the plan, asks once ("Continue?"), prints the steps
  as they happen (a second subscription to the daemon's pushes) and one line per row at the end; exit code 1 when a step
  failed or when nothing can be installed for a row that is still missing. `--json` without `--yes` prints the plan only.
- **Docs**: the section "Media tools: the dependency registry" in `docs/ARCHITECTURE.md` now covers installing and
  `[media] skill_dir`.

Where this differs from the brief: the limit of 60 minutes is per step, not for the whole install (a plan can hold a
cold `brew install ffmpeg-full` and a 148 MB download); the CLI waits 61 minutes per step.

## Files

New: `crates/daemon/src/deps/install.rs`. Changed: `crates/core/src/deps.rs` (plan, model pin), `crates/core/src/config.rs`
(`[media] skill_dir`: struct, default file text, key), `crates/daemon/src/deps.rs` (config lookup, install lock),
`crates/daemon/src/agent_install.rs` (`open_terminal` is `pub(crate)`), `crates/daemon/src/methods.rs` (`deps.prepare`,
`deps.install`), `crates/daemon/tests/daemon.rs` (method list), `crates/proto/src/ipc.rs` (`Push::Dep`),
`crates/testkit/src/fake_media.rs` (`fake_brew`), `crates/ui-egui/src/state.rs` (one empty match arm),
`apps/craftcrew/src/{deps_cmd,lib}.rs`, `apps/craftcrew/tests/deps.rs`, `docs/ARCHITECTURE.md`.

## How it was verified

In the worktree, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`, all in the foreground:

- `cargo fmt --all -- --check`: clean.
- `cargo clippy -p craftcrew-proto -p craftcrew-core -p craftcrew-daemon -p craftcrew-testkit -p craftcrew -p craftcrew-ui-egui -p craftcrew-app --all-targets -- -D warnings`: clean.
- `cargo test -p craftcrew-proto` 46 passed; `-p craftcrew-core` 155 + 5; `-p craftcrew-testkit` all; `-p craftcrew-daemon` 42 + 8.
- `cargo test -p craftcrew --no-fail-fast`, in five parts so each stays in the foreground: 205 passed, 1 failed
  (`--test phases`, `improve_decline_and_a_failed_phase_in_an_app_lane`, the known unstable one; alone it passed, 14 of 14).
- `cargo test -p craftcrew-ui-egui --no-fail-fast`: 89 passed, 1 failed (`settings_screen`,
  `each_agent_s_default_model_and_effort`, the known unstable one: it failed once more alone, then passed three times in a row).
- `cargo xtask layers`: OK, 14 crates. `cargo xtask no-api`: OK.

Criterion by criterion:

1. Fake `brew`, `missing` to `ok`, at least two pushes, one audit row:
   `apps/craftcrew/tests/deps.rs::a_fake_brew_installs_ffmpeg_after_the_plan_is_agreed_to` (through the CLI and a subscribed
   client: the pushes, `craftcrew audit --json`, the log file, `brew.log` = `install ffmpeg-full`) and
   `craftcrew_daemon::deps::install::tests::a_fake_brew_takes_ffmpeg_from_missing_to_ok`.
2. Failing installer and wrong checksum: `a_failed_installer_changes_nothing_and_gives_its_last_lines` (the error ends with the
   installer's last line; the row stays `missing`), `a_wrong_checksum_unpacks_nothing` and, through the CLI,
   `a_download_with_the_wrong_checksum_unpacks_nothing` (`~/.craftcrew/tools` does not exist afterwards; the download is
   deleted). `a_checked_archive_is_unpacked_whole` covers the good case with a tarball laid out as npm's.
3. No Homebrew: `craftcrew_core::deps::tests::without_homebrew_the_plan_says_so_and_adds_no_installer` and, through the CLI,
   `without_homebrew_the_plan_says_so_and_opens_nothing` (the stand-in terminal's log does not exist after
   `deps install ffmpeg --yes`; it holds one line, Homebrew's installer, only after `deps install homebrew --yes`). Nothing
   runs before `deps.install`: in the fake-brew test `brew.log` is empty and the audit has no row after `deps`,
   `deps install ffmpeg` (no answer) and `deps install ffmpeg --json`.
4. Fake `whisper-cli` without a model: `the_speech_model_goes_from_missing_to_ok_with_a_fake_download` (`whisper` is `ok`,
   `whisper-model` `missing` with a download recipe of "148 MB download"; after a download whose checksum matches, `ok`,
   version `base`). The test runs the same code with a pin made for its own file, since the real pin cannot match a fake body.
5. Checks above; commit `c29237a`.

On this machine, with a temporary `CRAFTCREW_HOME` and a Dock `PATH`, the plan only (no answer was given, so nothing ran;
the folder held no `tools/` afterwards and the temporary daemon was stopped):

```
$ craftcrew deps install --missing < /dev/null
Media tools: what will be done
  1. Download Media tool pack (ffmpeg-skill) from https://registry.npmjs.org/ffmpeg-skill/-/ffmpeg-skill-4.40.11.tgz (1.3 MB download, 3.9 MB on disk), check its SHA-256 (1c4d1d681315…) and unpack it into ~/.craftcrew/tools/ffmpeg-skill/4.40.11
  2. Download Speech model from https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1/ggml-base.bin (148 MB download), check its SHA-256 (60ed5bc3dd14…) and save it as ~/.craftcrew/tools/whisper/ggml-base.bin
  Size: 1.3 MB download, 3.9 MB on disk + 148 MB download
error: Continue?
confirmation needed: run it in a terminal or add --yes
```

The model's checksum was confirmed from two answers of its repository before it was written into the code:
`https://huggingface.co/ggerganov/whisper.cpp/raw/main/ggml-base.bin` (the Git LFS pointer: `oid sha256:60ed5bc3…2efe`,
`size 147951465`) and the headers of the file's own address (`x-linked-etag` the same hash, `x-linked-size` the same size,
`x-repo-commit 5359861c…58b1`, the commit the address is pinned to).

## Not done

- No real install, on purpose (the brief forbids it here): the real `brew`, `curl` against npm or Hugging Face, and the real
  Terminal were never run by `deps.install`. So the following is not proven: that the real npm tarball matches the pin when
  fetched by this code (the audit downloaded it by hand and it matched), that `tar` unpacks it into the layout detection
  expects, and that a real `brew install` reports progress lines the way the stand-in does.
- The 148 MB model was not downloaded, so its hash was not computed here (see above for what was confirmed instead).
- Linux and Windows recipes: not run on those systems. `cargo xtask check-windows` was not run for this unit.
- No window for any of this: Settings > Media tools is unit 07.
