---
schema_version: 1
iteration: 1
intent: initial
summary: CraftCrew has no dependency layer and no way for an agent to run a media program; design given for a dependency registry (deps.*), for running ffmpeg-skill through its own MCP server behind two compact hub tools, and for installing the skill as a pinned download
created_at: 2026-12-08T00:58:00+01:00
criteria_met: [1, 2, 3, 4, 5, 6]
follow_ups:
  - Check the Linux and Windows install recipes on real machines (only macOS arm64 was available)
  - Decide whether the first use of the tool pack may need the network (pinned download) or must work offline (tarball compiled in)
  - Measure whether agents do better with typed ffmpeg__<tool> schemas than with media_tools / media_run, once the engine exists
  - Confirm that every side file of the skill (--edl, --sheet, --audition, --cache, --audit-log) is held by FFMPEG_SKILL_ROOTS
---

# Audit: ffmpeg-skill and installing dependencies from CraftCrew

`SKILL/` below is `~/.claude/skills/ffmpeg-skill/` (version 4.40.11, MIT, read only). Scratch files of this audit are
in `/private/tmp/claude-501/s/181451958278/scratchpad/ffmpeg-deps/` (`doctor.json`, `contract.json`, filter lists).

## Summary

CraftCrew has nothing for this area yet: no dependency registry, no `deps.*` methods, no line in `doctor`, and no
tool through which an agent could run a media program. `ffmpeg` is named once in the whole product, as a thing skills
must not use (`skills/README.md:15`). The pieces to build on are good and close: an installer runner with a log and
a timeout, a plan-then-agree install with live progress and audit, a per-task MCP server process held to a folder,
and a tool classifier that already reads `readOnlyHint`. `ffmpeg-skill` itself is well suited to being hosted: 41
tools as Python 3 standard-library scripts, no shell and no network, a machine-readable contract, its own MCP server,
and a path fence (`FFMPEG_SKILL_ROOTS`). The user was right to ask for `ffmpeg-full` by name: with Homebrew's plain
`ffmpeg` 9.1 three tools (`caption`, `graphics`, `stabilize`) cannot run at all. Two things will break a naive
implementation: a daemon started from the Dock finds neither `ffmpeg`, `brew` nor a new enough `python3`, and
CraftCrew's MCP client gives up after 10 minutes and kills only the server, leaving `ffmpeg` running. I recommend:
a registry of seven dependencies with capability checks, the skill's own MCP server as the engine behind two compact
hub tools (`media_tools`, `media_run`), and the skill installed as a pinned, checksummed download into
`~/.craftcrew/tools/`, with a short CraftCrew-written skill that teaches the hub tools.

## What works well

- **Installer plumbing** (`crates/agents/src/install.rs:87-125`): `run_installer(program, args, env, log, timeout)`
  and `tail` are generic; `shell_path` (`:174-197`) asks the login shell for its `PATH`, which is exactly how a
  Dock-started daemon can find `brew`.
- **Plan, agree, apply** (`crates/daemon/src/install.rs:106-201`): `updates.prepare` lists steps and warnings,
  `updates.apply` does them, pushes `Push::Progress` (`:51`), writes `updates` and `audit`. This is the shape hard
  rule 4 needs for dependencies too.
- **Opening a terminal the user sees** (`crates/daemon/src/agent_install.rs:88-122`), for commands that need a
  password (`sudo apt`, Homebrew's own installer).
- **External programs behind overrides**: `CRAFTCREW_CURL`, `CRAFTCREW_GIT`, `CRAFTCREW_CARGO`
  (`crates/daemon/src/install.rs:34-39`) and tests with fake shell-script programs
  (`crates/daemon/src/fetch.rs`, `fake_curl`). The same pattern tests `ffmpeg`, `brew` and `python3` without having them.
- **MCP servers per task, held to a folder** (`crates/daemon/src/official.rs:226-241`, `Headless`), stopped when the
  task ends (`crates/daemon/src/runner.rs:430`); `classify_tool` reads `annotations.readOnlyHint`
  (`crates/craft/src/capabilities.rs:223-229`); the policy already checks `output` paths and `overwrite: true`
  (`crates/core/src/policy.rs:231-248`, `:476`, `:494`).
- **The skill's own safety**: argv lists only, no shell, no network, inputs never changed, an existing output refused
  without `overwrite` (`contract.json` › `execution`); read-only tools run with `FFMPEG_SKILL_READ_ONLY=1`
  (`SKILL/mcp/server.py`, `call_tool`); `doctor --json` says per tool whether it is usable.
- **This machine is ready**: `python3 -B SKILL/scripts/_contract.py doctor` → `python 3.15.2; ffmpeg 9.1; ffprobe 9.1
  … ok: 95 capabilities available, 0 required missing, 1 optional missing (external:parakeet)`.

## Findings

| ID | Severity | Type | Where | What is wrong | Suggested fix | Size |
|---|---|---|---|---|---|---|
| FFM-01 | high | gap | `crates/daemon/src/methods.rs` (no `deps.*` among its 90 methods); `crates/daemon/src/doctor.rs:23-31` | No dependency layer. `grep -rIl -i ffmpeg` outside `.stepnotch` gives one file, `skills/README.md`. `doctor` reports agents, apps, narrator, updates; nothing about FFmpeg or Python. | Registry + `deps.list/check/prepare/install` + `craftcrew deps` + a doctor section (tasks 1–3). | M+M |
| FFM-02 | high | gap | `crates/core/src/hub.rs:8-21`; `skills/README.md:15`; `crates/agents/src/permissions.rs:111` | No agent can run a media program in the default mode: the hub has no such tool, skills are forbidden programs, Claude gets `--disallowedTools Bash`, and a headless `agy` silently denies `run_command` (`docs/ARCHITECTURE.md:199`). | Media engine in the hub (task 5). | L |
| FFM-03 | high | bug | `crates/agents/src/auth.rs:56-57`; `SKILL/scripts/_common/runner.py:342-352` | A daemon started from the Dock would not find the tools. `env -i /bin/sh -c 'PATH=/usr/bin:/bin:/usr/sbin:/sbin; command -v ffmpeg; python3 --version; command -v brew'` → `ffmpeg: not found`, `Python 3.9.6`, `brew: not found`. `ffmpeg-full` is keg-only (never in `/opt/homebrew/bin`), the skill finds `ffmpeg` only on `PATH`, and CraftCrew's "usual folders" list exists only for agent CLIs. | Detection resolves absolute paths (overrides, `~/.craftcrew/tools`, `<brew prefix>/opt/ffmpeg-full/bin`, login-shell `PATH`); every media process gets a `PATH` built from them. | S |
| FFM-04 | high | gap | registry design | "Is ffmpeg installed" must be a capability check, not a name check. Homebrew `ffmpeg` 9.1 against the contract: `REQUIRED missing: filter:subtitles -> caption`, `filter:drawtext -> graphics`, `filter:vidstabdetect / vidstabtransform -> stabilize`; optional `zscale` (HDR to SDR), `ass` (karaoke), `libvorbis`, `hap`. 518 filters in the full build, 483 in the plain one. | The `ffmpeg` row lists required filters and encoders; state `incomplete` names what is lacking. | S |
| FFM-05 | medium | debt | `crates/mcp/src/client.rs:101-123`, `:141-153`, `:177-183`; `crates/daemon/src/official.rs:32`; `apps/craftcrew/src/lib.rs:1884`, `:1739` | Long work through an MCP server fails badly. One timeout for every request (10 min); the hub bridge gives up at 11 min; the skill's default is 1800 s per ffmpeg run. On timeout `Drop` closes stdin, waits 2 s and kills only the direct child, so server → script → `ffmpeg` leaves `ffmpeg` encoding. `ServerSpec` has no working folder. FilmCraft exports over 10 min have the same problem today. | Per-call timeout, `notifications/cancelled`, stop the whole process group, `cwd` in `ServerSpec` (task 4). | M |
| FFM-06 | medium | gap | `crates/core/src/skills.rs:35-36`, `:469`, `:505-540`; `crates/daemon/src/runner.rs:556-567` | The skill cannot enter as a skill folder. It has 93 files (limit 64 → "more than 64 files"), and a skill is copied whole into every working folder (3.6 MB per task, twice for Gemini), where the agent may edit the scripts the hub would then run. | Scripts live in `~/.craftcrew/tools/ffmpeg-skill/<version>/`, never in a working folder; agents get a short skill only. | S |
| FFM-07 | medium | debt | `crates/core/src/hub.rs:114-123`, `:481`, `:500`; `crates/proto/src/ipc.rs:97-105`, `:677-685`; `crates/core/src/migrations/001_initial.sql:64` | Permissions, approvals and install progress all need a `CraftApp`. Tools without an app (`narrate`, `fetch_file`) skip the policy with a hand-written "Read only?" check, so they cannot ask. A media tool that would write over a file, or an install offered from a running task, has no approval to use. | A tool subject beside the app in `Policy`, `ApprovalAsk` and `approvals` (task 6); a separate `Push::Dep`. | M |
| FFM-08 | medium | ux | `crates/daemon/src/agent_install.rs:28-64`; `crates/ui-egui/src/settings_screen.rs:692-694` | `agents.install` blocks with one spinner and no steps. That is fine for a 30 s installer; `ffmpeg-full` is 102 formulae and 0.8 GB. | `deps.install` pushes the installer's current line as the step (task 2). | S |
| FFM-09 | medium | gap | `SKILL/scripts/_common/asr.py:800-806`, `:909-921`; `SKILL/scripts/_contract.py:1450` | The skill's doctor says speech-to-text is ready when it is not. `speech_engines: {"whisper.cpp": {"checked": "cli_startup", "usable": true}}`, yet `ls ~/.cache/whisper.cpp` → `No such file or directory`, and a run needs `ggml-<model>.bin` on disk. `caption --transcribe` would fail here. | CraftCrew checks the model file itself and passes it with `FFMPEG_SKILL_ASR_MODEL` (task 8). | S |
| FFM-10 | medium | perf | `contract.json` (measured) | Advertising the skill's tools one by one is expensive: the input schemas of its 42 entries (41 tools and the `crop` alias) are 226 KB (about 57k tokens), the 12 core ones 91 KB (about 23k), in every task's `tools/list`. | Two compact hub tools; a schema is read per tool on demand. | – |
| FFM-11 | medium | debt | `SKILL/docs/contract.md` › Stability; package README › Updating | Upstream moves fast: 1.0.0 on 2026-09-11, 4.40.11 now, "releases are frequent (often several a week)", three breaking majors in three months. Only the 12 `stable` tools keep their arguments through 4.x. | Pin one version with its SHA-256; a snapshot test of the tool list guards a bump. | S |
| FFM-12 | low | security | `SKILL/scripts/_common/runner.py:1286-1312`; `crates/core/src/policy.rs:252-257` | `FFMPEG_SKILL_ROOTS` is one list for reading and writing, always allows the system temp folder and does not check fonts. CraftCrew's policy calls a relative path "unverifiable". | The hub resolves every path argument against the session folder and checks outputs itself; the variable stays as a second fence. | S |
| FFM-13 | low | gap | `crates/core/src/hub.rs:204-210` | A task without an ArtCraft app is offered only `apps_list` and `workspace_info`. A plain "cut this video" needs no app and would get no media tool. | `HubTask` says whether media tools are on; the filter keeps them. | S |
| FFM-14 | low | docs | `skills/README.md:15`; `docs/ARCHITECTURE.md` › Skills ("no scripts") | The written rule forbids exactly what the user asked for. | Reword: skills still carry no scripts; media programs run only through the hub's media tools. | S |
| FFM-15 | low | docs | `SKILL/SKILL.md` (Quick start); `~/.claude/skills/ffmpeg-usage/SKILL.md` | Neither text can be given to agents as it is. The first says "Run `python3 <skill-dir>/scripts/<name>.py`"; the second is raw `ffmpeg` shell recipes for "ffmpeg >= 4.0" with `brew install ffmpeg`, which the first forbids ("never run raw ffmpeg"). | A CraftCrew-written `video-editing` skill; `ffmpeg-usage` is not brought in. | S |

## Dependency registry

A dependency is a row in one static table (rules in `crates/core/src/deps.rs`, no I/O, as `core::fetch`; detection and
installing in `crates/daemon/src/deps.rs`, as `daemon::fetch`). Its state is `ok`, `missing`, `too_old`, `incomplete`
(found, but lacks a required capability; the row names it) or `unknown` (the listing could not be read: never
reported as missing, the rule the skill follows too).

| id | Needed for | How it is detected | macOS | Linux | Windows | Size, rights | Here |
|---|---|---|---|---|---|---|---|
| `ffmpeg` (with `ffprobe`), required | all 41 tools | First hit of: `CRAFTCREW_FFMPEG`; `~/.craftcrew/tools/ffmpeg/current/bin`; `<brew prefix>/opt/ffmpeg-full/bin`; login-shell `PATH`; `/opt/homebrew/bin`, `/usr/local/bin`. Version from `ffmpeg -version` ≥ 6.1 (`SKILL/scripts/_contract.py:1366`). Capabilities from `-filters` / `-encoders`: `drawtext`, `subtitles`, `vidstabdetect`, `vidstabtransform`, `loudnorm`, `xfade`, `libx264`, `aac` required; `zscale`, `ass`, `libx265`, `libsvtav1`, `libvpx-vp9`, `libmp3lame`, `libopus` wanted | `brew install ffmpeg-full` (homebrew/core, bottled, keg-only) | `sudo apt install ffmpeg` on Ubuntu ≥ 24.04 / Debian ≥ 13 (22.04 ships 4.4 and Debian 12 ships 5.1, both refused); otherwise a static GPL build into `~/.craftcrew/tools/ffmpeg/` | `winget install --id Gyan.FFmpeg -e`, or `scoop install ffmpeg` | 60 MB + up to 102 formulae, 764 MB installed (measured); no admin with Homebrew; `apt` needs sudo | ok: 9.1 at `/opt/homebrew/opt/ffmpeg-full/bin`; plain `ffmpeg` 9.1 also there |
| `python`, required | running the tool pack | `CRAFTCREW_PYTHON`; `python3.13` … `python3.11`, `python3` (Windows: `py -3`, `python`) in the same folders; `-c` prints `sys.version_info`; ≥ 3.10, 3.11+ preferred (3.10 goes in the skill's 5.0) | `brew install python@3.13` | the system `python3` (`sudo apt install python3`) | `winget install --id Python.Python.3.13 -e` | about 70–85 MB installed; no admin with Homebrew | ok: 3.15.2 at `/usr/local/bin`; `/usr/bin/python3` is 3.9.6, too old |
| `ffmpeg-skill` 4.40.11, required | the 41 tools themselves | `~/.craftcrew/tools/ffmpeg-skill/4.40.11/package.json` and CraftCrew's marker | download `https://registry.npmjs.org/ffmpeg-skill/-/ffmpeg-skill-4.40.11.tgz`, check SHA-256 `1c4d1d6813150b7ec678a292afab2ce3dd1378a755fe41451259ee4041cb5e30`, unpack with `tar` | same | same (`tar.exe`) | 1.27 MB download, 3.9 MB on disk; no admin | the user's own copy is in `~/.claude/skills`, byte-identical to the tarball |
| `whisper`, optional | captions from speech, cutting filler words (`caption --transcribe`, `silence --filler`) | `whisper-cli` or `whisper-cpp` answers `--help` | `brew install whisper-cpp` (comes with `ffmpeg-full`) | no common package: later | whisper.cpp's release zip: later | 6.5 MB | ok: 1.9.6 |
| `whisper-model`, optional | the same | the file `~/.craftcrew/tools/whisper/ggml-base.bin`, given to the skill as `FFMPEG_SKILL_ASR_MODEL` | download from the whisper.cpp model repository, SHA-256 pinned | same | same | about 148 MB; no admin | missing |
| `caption-font`, optional | captions and titles in the default face | `fc-match "DejaVu Sans"` answers DejaVu Sans (the skill's default, `SKILL/scripts/_common/decision.py:1564`) | `brew install --cask font-dejavu` (`fontconfig` comes with `ffmpeg-full`) | `sudo apt install fonts-dejavu-core fontconfig` | nothing: the skill reads the Windows Fonts folder and falls back to Arial | a few MB | ok |
| `homebrew`, macOS only | installing the rows above | `/opt/homebrew/bin/brew`, `/usr/local/bin/brew` | Homebrew's own installer, in a Terminal window the user sees (it asks for the password and the Xcode command line tools) | – | – | needs admin once | ok: 7.0.20 |

Left out on purpose, because no tool of the skill uses them: `yt-dlp` (the skill refuses URLs; `fetch_file` saves
files from the web), ImageMagick (the ArtCraft apps edit images), Node (only the skill's `npx` installer needs it,
replaced here by `curl` and `tar`), emoji picture sets and the Parakeet engines. The table is made to grow.

**Daemon.** `deps.list` → `[DepStatus {id, title, purpose, optional, state, path, version, lacking, recipe,
checked_at}]` from a cache; `deps.check {ids?, deep?}` detects again (`deep` also runs the skill's own
`doctor --json`, 3.8 s here, for per-tool usability and fonts); `deps.prepare {ids}` → `DepPlan {steps, commands,
size, needs_admin, opens_terminal, warnings}` and changes nothing; `deps.install {ids}` runs what the user agreed
to, in dependency order (`homebrew` → `ffmpeg`, `python` → `ffmpeg-skill` → the rest), pushes
`Push::Dep(DepProgress {id, step, done, total})`, writes `~/.craftcrew/logs/deps/<id>-install.log` and an audit row
`dep_install {id, command, success, log}`, then detects again. A recipe is one of four kinds: a package manager
command CraftCrew runs itself (Homebrew, winget, scoop), a command opened in a terminal (anything with `sudo`,
Homebrew's installer), a checksummed download unpacked under `~/.craftcrew/tools/`, or advice only.

**CLI.** `craftcrew deps` (the list), `deps check [ID…] [--json]`, `deps install <ID…|--missing> [--yes]` (shows
the plan, asks once, as `craftcrew install` does). `craftcrew doctor` gets a "Media tools" section from
`DoctorReport.deps` (`#[serde(default)]`, as `narration` was added).

**UI.** A "Media tools" group in Settings built with the existing `group` and `setting` helpers: one row per
dependency with what it is for, a state chip, version and path, and an Install button whose hover shows the exact
command and size; "Install all missing (N)" as the Subscriptions group has; a confirmation listing the commands; a
spinner with the current step; a failure as selectable text with the log path; "Check again". In a session: when a
message's skill or template needs something missing, `sessions.send` says so in its warnings before any agent runs
(no subscription use is wasted), with an Install action.

**No Homebrew.** The `ffmpeg`, `python`, `whisper` and font rows show "needs Homebrew" and one button that opens
Terminal with Homebrew's installer; nothing is installed silently. A static FFmpeg build for macOS under
`~/.craftcrew/tools/` is a later fallback, accepted only if the capability check passes.

**Tests without FFmpeg or a network.** Parsers (`ffmpeg -version`, `-filters`, `-encoders`, Python's version) are
pure functions tested on captured text of both builds. Detection and installing run against fake programs: shell
scripts named `ffmpeg`, `python3`, `brew` in a temporary folder, given through `CRAFTCREW_FFMPEG`,
`CRAFTCREW_PYTHON`, `CRAFTCREW_BREW`; the fake `brew` writes a fake `ffmpeg` and the test sees `missing` become
`ok`, the progress pushes and the audit row. Downloads use the fake `curl` the fetch tests already have. Windows
gets unit tests of candidate paths and command lines only, since the testkit is Unix-only.

## Three ways to run the skill

| | (a) A hub tool starts the scripts | (b) The skill's MCP server, bridged by the hub | (c) The agent's own shell |
|---|---|---|---|
| Claude, Codex, `agy` | all three, the same: they reach the hub as `mcp__craftcrew` | all three, the same | differs per agent |
| Read only | the hub allows `probe`, `check`, `cropdetect`, and `look` into `screenshots/` | same | Claude plans only; Codex cannot write; `agy` denies the shell |
| Standard | writes inside the session folders; over an existing file or outside `~/CraftCrew`: asks | same | Claude: `Bash` denied outright (`permissions.rs:111`); `agy`: denied silently; Codex: works inside its sandbox |
| Auto | same, the risky ones refused | same | decided by each CLI's own reviewer, not by CraftCrew |
| Dangerous | everything, no path fence, audited | same | works for all three today, with no audit and no check |
| Linux, Windows | CraftCrew passes the interpreter it found, so `python` / `python3` does not matter | same; the server stops its tool's tree itself on Windows | each agent needs `ffmpeg` and Python on its own `PATH`; Codex's Windows sandbox differs |
| Paths | CraftCrew builds the argv: it must re-implement the skill's mapping (positionals, `-o`, values starting with `-`) and set `FFMPEG_SKILL_READ_ONLY` itself; a mistake there is a way to write a file through a read-only tool, which the skill fixed once already (`server.py`, `build_argv` comments) | the skill maps arguments and marks read-only tools; CraftCrew sets `FFMPEG_SKILL_ROOTS` and checks outputs | whatever each sandbox allows |
| Timeout, cancel | CraftCrew owns the process: its group is stopped | needs task 4 (per-call timeout, cancel, group stop); the server then stops `ffmpeg` and removes the partial file | none from CraftCrew |
| Events and audit | yes | yes | none: the hub never sees the call |
| What must be built | argv mapping from the contract, a process runner, the policy | the client fixes of task 4 and the policy; `McpProcess`, per-task servers and `classify_tool` are reused | allow rules per agent and mode, which do not exist for `agy` |
| How it is tested | a fake interpreter script | a fake MCP server in the testkit, as `fake_craft/mcp.rs`; no Python needed | only with the real CLIs, which tests may not use |

**Recommendation: (b) as the engine, with two compact hub tools on top.** The skill's server already turns a typed
call into the right argv, marks which tools write, queues calls one at a time, reports progress and stops a
cancelled encode cleanly, and its tool names and arguments are under a written stability promise. CraftCrew already
runs MCP servers per task and held to a folder. Way (a) would copy that mapping into Rust, with its security
details; way (c) fails in the default mode for two of three agents and bypasses permissions, approvals and audit.

What the hub offers is not 41 `ffmpeg__…` definitions (FFM-10) but the shape agents already know from
`app_commands` and `app_execute`:

- `media_tools {tool?}`: without `tool`, every tool with one line, its role and whether it only reads; with it,
  that tool's input schema and examples.
- `media_run {tool, arguments}`: checked, decided by the policy, sent to the server's `tools/call`. The result is
  the tool's JSON; a PNG it wrote (`look`) is attached as an image, as `app_screenshot` does; each output is a
  `FileWritten` event and an audit row.

The server runs once per task, started on first use as `<python> <tool pack>/mcp/server.py` in the session folder,
with `PATH` (the found `ffmpeg` and Python first), `FFMPEG_SKILL_ROOTS` (the session and task folders, the material
folders, the workspace), `FFMPEG_SKILL_TIMEOUT`, the speech model, `PYTHONDONTWRITEBYTECODE=1`, and the same
key-free environment agents get. In Dangerous mode the path fence is left out, as that mode promises.

## How the skill enters CraftCrew

**Recommendation: a pinned download, as the registry row `ffmpeg-skill`, into
`~/.craftcrew/tools/ffmpeg-skill/<version>/`; not compiled in, and not in `~/.craftcrew/skills`.**

- `~/.craftcrew/skills` is the wrong place (FFM-06): its content is copied into every working folder.
- The version and its SHA-256 are constants in the registry. The tarball was fetched for this audit: 1,274,888
  bytes, SHA-1 `a4f1147c…` equal to the registry's `shasum`, 96 files; unpacked it is byte-identical to the user's
  copy except `bin/install.js` and two READMEs (`diff -rq`).
- An update is a one-line change of the pin in a CraftCrew release, guarded by a snapshot test of the tool names
  and required arguments of the 12 stable tools. Users never move by accident (FFM-11).
- Compiling it in would add 3.6 MB of someone else's Python to both programs and to the repository on every bump.
  The one thing it buys is a first use without the network; if that matters, the 1.27 MB tarball can be compiled in
  and unpacked the same way, with no other change to this design.
- Agents get a built-in skill written for CraftCrew, `video-editing`: when to use the media tools, the order
  (probe, plan, edit, check, look), what to ask, a `## Phases` table with a cheap preview before the finals, and the
  report format. It adapts the skill's workflow under MIT, credited in `skills/NOTICE.md`. A table `REQUIRES` beside
  `COMPANIONS` names the dependencies of a skill, for the warning before a run.
- `[media] skill_dir` in `config.toml` lets a user point at their own copy instead.

## Gaps toward the goal

- **Video editing** has no engine outside the apps: no cut, join, reframe, captions, loudness, platform export or
  delivery check unless FilmCraft and SoundCraft happen to offer it through their commands. The skill covers these
  with verification built in; none of it is reachable (FFM-02).
- **AI video and images** need glue around generated clips: a contact sheet so an agent can see a video (`look`),
  conform and join clips, add the narrator's WAV under a picture, export per platform. Today `narrate` ends with
  "put it under the video yourself" (`crates/core/src/hub.rs:195`), and the agent has nothing to do that with when
  FilmCraft is not in the task.
- **Speech to text** is missing entirely (captions, cutting by words): engine and model are optional rows above.
- **All three agents**: only a hub-side engine gives Claude, Codex and Antigravity the same abilities under the
  same four modes; anything shell-based splits them.
- **Long work**: a render of more than about ten minutes needs a background job and a way to ask for its state
  (task 9); nothing synchronous through the hub can outlast `APP_REQUEST_TIMEOUT`.
- **Linux and Windows**: recipes are written but unchecked; Windows needs `winget` or `scoop` present, and Linux
  needs either a new enough distribution or the static build.

## Proposed tasks

1. **Dependency registry, detection, `deps.list` / `deps.check`, CLI and doctor.** Size M.
   Why: everything else needs to know what is there and where (FFM-01, FFM-03, FFM-04).
   What: the table above as data; detection with overrides, candidate folders and the login-shell `PATH`; version
   and capability parsers; states; a cache; `craftcrew deps`, `deps check`; a "Media tools" section in `doctor`.
   Files: `crates/core/src/deps.rs` (new), `crates/daemon/src/deps.rs` (new), `crates/daemon/src/{methods,doctor}.rs`,
   `crates/proto/src/ipc.rs`, `apps/craftcrew/src/lib.rs` (+ `deps_cmd.rs`), `docs/ARCHITECTURE.md`.
   Accepted when: with fake programs a plain build reads `incomplete` naming `drawtext, subtitles, vidstabdetect`, a
   full build `ok`, a 5.1 build `too_old`, a Python 3.9 `too_old`; a daemon with `PATH=/usr/bin:/bin` still finds
   `ffmpeg-full` under a fake Homebrew prefix; `doctor --json` carries `deps`; an older daemon's answer still parses.
   Depends on: nothing. Parallel with 4 and 7.
2. **`deps.prepare` / `deps.install` with progress and audit.** Size M.
   Why: the user asked that CraftCrew installs what is missing (FFM-01, FFM-08).
   What: the four recipe kinds; dependency order; `Push::Dep`; log file; audit `dep_install`; timeout of 60 min;
   re-detection afterwards; `craftcrew deps install … [--yes]`; the pinned `ffmpeg-skill` download with its checksum.
   Files: `crates/daemon/src/deps.rs`, `crates/core/src/deps.rs`, `crates/proto/src/ipc.rs`,
   `crates/daemon/src/methods.rs`, `apps/craftcrew/src/deps_cmd.rs`, reuse of `crates/agents/src/install.rs`.
   Accepted when: a fake `brew` turns `ffmpeg` from `missing` to `ok` with at least two progress pushes and one audit
   row; a failing installer leaves the state unchanged and returns the log's last lines; a wrong checksum unpacks
   nothing; without Homebrew the plan says so and opens no installer by itself; nothing runs before `deps.install`.
   Depends on: 1. Parallel with 3 (after the types exist), 4.
3. **Settings › Media tools.** Size M.
   Why: installing must be one click, with nothing behind the user's back.
   What: the group, state chips, Install and "Install all missing", the confirmation, live steps, failures, "Check
   again"; demo data; the warning with an Install action above a session's chat.
   Files: `crates/ui-egui/src/{settings_screen,state,shell,lib,demo,sessions_screen}.rs`, `crates/ui-egui/tests/`.
   Accepted when: `egui_kittest` covers missing, installing with a step, installed and failed; a screenshot through
   `--control` shows the group; the crate still depends only on `craftcrew-proto` and `craftcrew-ipc`.
   Depends on: 1 (list), 2 (install). Parallel with 4, 5.
4. **MCP client: per-call timeout, cancel, whole-group stop, working folder.** Size M.
   Why: FFM-05; also fixes long exports of the official app servers.
   What: `ServerSpec.cwd`; `call_tool_with(timeout)`; `notifications/cancelled` when a call is given up or its task
   is cancelled; the server in its own process group, stopped as a group (Windows: `taskkill /T`); optionally the
   progress token, turned into task events.
   Files: `crates/mcp/src/client.rs`, `crates/daemon/src/official.rs`, `crates/testkit/src/fake_craft/mcp.rs`.
   Accepted when: a fake server that starts a sleeping child is stopped together with the child on timeout and on
   cancel; a call with a longer timeout outlasts the default; existing official-server tests pass unchanged.
   Depends on: nothing. Parallel with 1–3.
5. **Media engine: `media_tools` and `media_run` in the hub.** Size L.
   Why: FFM-02; this is what makes the skill usable by every agent in every mode.
   What: the two tools and the instructions' paragraph; one server per task with the environment above; the policy
   for a tool without an app (read tools in Read only, `look` into `screenshots/`, writes inside the session
   folders, over an existing file or outside the workspace risky, Dangerous unfenced); path arguments resolved and
   checked by the hub; `FileWritten` events and audit rows; media tools kept for a task without apps (FFM-13); a
   missing dependency answered with a plain sentence for the agent and a notice for the user; a
   `fake-ffmpeg-skill` MCP server in the testkit, given through `CRAFTCREW_MEDIA_SERVER`.
   Files: `crates/core/src/{hub,policy}.rs`, `crates/daemon/src/{hub,runner}.rs`, `crates/daemon/src/media.rs` (new),
   `crates/testkit/src/`, `docs/ARCHITECTURE.md`.
   Accepted when: with the fake server the same call is allowed, asked, refused and allowed across the four modes
   as the table says, for a Claude, a Codex and a Gemini fake agent; an output outside the session folder is
   refused before the server is called; the server ends with its task; no test needs Python or FFmpeg.
   Depends on: 1, 4. Parallel with 3.
6. **Approvals and policy for tools without an app.** Size M.
   Why: FFM-07; in Standard mode a risky media call should ask, not fail.
   What: a tool subject beside `CraftApp` in `Policy::decide`, `ApprovalAsk`, `ApprovalRequest` and the `approvals`
   table (a migration; old rows and old clients still read); `narrate` and `fetch_file` moved onto it.
   Files: `crates/core/src/{policy,hub}.rs`, `crates/core/src/migrations/`, `crates/core/src/repo/approvals.rs`,
   `crates/proto/src/ipc.rs`, `crates/daemon/src/approvals.rs`, the approval views in `crates/ui-egui`.
   Accepted when: `media_run` with `overwrite: true` on an existing file waits for the user in Standard, is refused
   in Auto and runs in Dangerous; app approvals behave as before.
   Depends on: 5. Parallel with 7, 8.
7. **Built-in skill `video-editing` and the reworded rule.** Size S.
   Why: FFM-14, FFM-15; agents need to know when and how to use the media tools.
   What: `skills/video-editing/SKILL.md` with phases; `BUILTIN`, `REQUIRES`; the MIT credit in `skills/NOTICE.md`;
   `skills/README.md` and ARCHITECTURE › Skills reworded; the built-in test also checks `media_…` names.
   Files: `skills/`, `crates/core/src/skills.rs`, `docs/ARCHITECTURE.md`.
   Accepted when: the built-in skills test passes; a session that chose the skill with `ffmpeg` missing gets the
   warning before any agent starts.
   Depends on: 5 for the tool names (the text can be drafted in parallel with 1).
8. **Speech to text as optional dependencies.** Size S.
   Why: FFM-09; captions from speech are a core video job.
   What: the `whisper` and `whisper-model` rows, the model download with its checksum, the engine and model given
   to the server's environment, `HF_HUB_OFFLINE=1`.
   Files: `crates/core/src/deps.rs`, `crates/daemon/src/{deps,media}.rs`.
   Accepted when: with a fake `whisper-cli` and no model the row reads `missing` although the CLI answers; after the
   fake download it reads `ok` and the server's environment names the file.
   Depends on: 2, 5. Parallel with 6, 7.
9. **Long renders as background jobs.** Size M.
   Why: a hub call cannot outlast eleven minutes.
   What: `media_run {background: true}` returns a job id; `media_job {id, wait_seconds}` reports progress and the
   result; jobs end with their task; progress as task events.
   Files: `crates/core/src/hub.rs`, `crates/daemon/src/media.rs`, `crates/proto/src/lib.rs`.
   Accepted when: a fake tool that runs for longer than the call timeout finishes and its result is read with
   `media_job`; cancelling the task stops it.
   Depends on: 4, 5.
10. **Linux and Windows recipes checked on real machines.** Size S.
    Why: only macOS could be checked here.
    What: run `deps check` and `deps install` on Ubuntu 22.04 and 24.04, Fedora, Windows 11; choose and pin the
    static Linux build; correct the table.
    Files: `crates/core/src/deps.rs`, `docs/ARCHITECTURE.md` › Platforms.
    Accepted when: each system ends with the skill's `doctor` reporting `ok`, or the row says plainly why not.
    Depends on: 2.

## Not verified

- **Linux and Windows recipes.** Package names, the versions distributions ship, whether Fedora's own `ffmpeg`
  package has `libx264`, `winget` without admin rights, and which static Linux build to pin come from the skill's
  own hints (`SKILL/scripts/_common/runner.py:21-36`, `:89-99`) and general knowledge, not from a machine.
- **The size of `ggml-base.bin`** (about 148 MB) and its address were not fetched.
- **Download size of `ffmpeg-full`**: only the installed size was measured (60 MB, plus 764 MB for all 102
  formulae it depends on, many of which a user may already have). `brew info --json` showed a bottle for this
  machine's platform only.
- **The skill's MCP server was not started with requests**: the brief allows only `--help`, `doctor` and
  `contract`. Its behaviour (queueing, cancel, progress, `structuredContent`) is read from `SKILL/mcp/server.py`.
  The schema sizes are computed from `contract --json`, not from a real `tools/list`.
- **Whether every side file is held by `FFMPEG_SKILL_ROOTS`** (`--edl`, `--sheet`, `--audition`, `--cache`,
  `--audit-log`, `--export-timeline`): the contract says inputs and outputs are; I read the guard, not each tool.
- **A Dock-started daemon's real `PATH`** was not observed (the real app may not be launched). The finding rests on
  macOS giving such processes `/usr/bin:/bin:/usr/sbin:/sbin`, on `launchctl getenv PATH` being empty here, and on
  the code comment that says the same (`crates/agents/src/auth.rs:91-92`).
- **Way (c) per agent** is judged from CraftCrew's flags and documents; no prompt was sent to `claude`, `codex` or
  `agy`. Whether Claude's allow rules could admit only `python3 <tool pack>/scripts/*` was not tried.
- **How Claude reaches `mcp__craftcrew` in Read only and Auto**, where `--allowedTools` does not list it
  (`crates/agents/src/permissions.rs:107-108`), belongs to the agents audit; way (b) assumes it works as it does
  for the app tools today.
- **No `cargo` was run**, so nothing here was compiled or tested; line numbers are of commit `b565207`.
