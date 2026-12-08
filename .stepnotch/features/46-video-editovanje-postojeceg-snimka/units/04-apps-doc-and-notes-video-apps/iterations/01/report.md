---
schema_version: 1
iteration: 1
intent: initial
summary: "docs/APPS.md has a sourced refresh subsection for FilmCraft 0.20.1, EffectCraft 0.25.1 and SoundCraft 0.20.1, and APP_NOTES tells agents how each app's long work is followed without wait true (commit ddfe63c on crew/video)."
created_at: 2026-12-08T03:00:00Z
criteria_met: [1, 2, 3]
follow_ups:
  - "The notes name the hub tool app_wait (apps-core, wave 1), which does not exist on crew/video alone. Nothing in the tests checks tool names in the notes."
  - "EffectCraft's renderQueue.render waits by default (wait defaults to true) and the control channel ends a request after 60 s (effectcraft/docs/control-protocol.md@v0.25.1:63-81). The note tells the agent to send wait false. If apps-core's hub adds wait false itself, the sentence can go; if it only strips wait true, a render would still block."
  - "New risky EffectCraft commands are not in crates/core/src/policy.rs (apps-core): library.install, library.update, library.preview (download and load plug-in code), library.refresh (fetches a URL), effect.plugins.install, effect.helpers.load, effect.helpers.scan, file.runStartupScripts, file.runShutdownScripts."
  - "rustfmt lays a table of several notes out differently from a table of one, so the first two lines of the PhotoCraft entry in APP_NOTES are re-indented (no text changed). The image agent edits that entry: expect a small conflict there."
  - "docs/APPS.md, the version table: I changed only the last cell of the EffectCraft, FilmCraft and SoundCraft rows; the rows of other apps are next to them."
  - "Not tried with the real apps (the rules forbid launching them): wait true over FilmCraft's control channel on a long export, and a SoundCraft bounce longer than 90 s. Both are marked as not tried in the document."
  - "The fonts chapter of docs/APPS.md still says FilmCraft captions always draw SemiBold; since captions.setStyle takes fontStyle that is only the default. I noted it in the FilmCraft subsection and did not edit the fonts chapter (not one of the three sections)."
  - "The latest official releases are newer than the installed ones (FilmCraft 0.21.1, EffectCraft 0.26.0, SoundCraft 0.21.0); the document describes the installed ones."
  - "The UI crate's tests were last run in unit 01; units 02 to 04 changed nothing it tests (the workspace clippy, which builds its tests, is clean)."
---

## What was done

### `docs/APPS.md`

A new subsection in each of the three sections, right after the older refresh note and before
"Package (macOS)":

- **EffectCraft › Since 0.16.0 (refreshed for 0.25.1, 2026-12-08)**
- **FilmCraft › Since 0.12.0 (refreshed for 0.20.1, 2026-12-08)**
- **SoundCraft › Since 0.12.1 (refreshed for 0.20.1, 2026-12-08)**

Each names the installed version and how it was read, the releases in between with dates and the
tag's commit, the latest official release, and then, each claim with its source:

- **Control channel**: FilmCraft's token since 0.13.0 and its new limits (two minutes without
  progress closes the connection, 60 s for a UI reply); EffectCraft's rules while a render is
  awaited and its 60 s request timeout; SoundCraft's `--control 0`, the meaning of an empty
  `SOUNDCRAFT_CONFIG_DIR`, the screenshot deadline and the input queue limit.
- **Document commands**: the counts (FilmCraft 701 → 718, EffectCraft 731 → 766, SoundCraft 480 → 483,
  none removed), every new command and group by name (`colors.*`; `library.*`, `journal.export`,
  `timeline.revealMask`, `file.importAep` / `file.exportAep`…; `clip.auto_rename`,
  `edit.strip_silence_preview`…), the changed parameters that matter to an agent, and for FilmCraft
  the groups for editing existing footage with their sizes (`transcript.*` 14, `essentialSound.*` 9,
  `captions.*` 23, `markers.*` 33, `lumetri.*` 8, `media.*` 17…), which the section did not name.
- **Long operations (jobs)**: which commands take `wait` (16 in FilmCraft, 33 in EffectCraft, none
  in SoundCraft), what a command answers without it, where progress is read (`jobs.list` with
  `progress`, `etaSeconds`, `finished`, `result`; `renderQueue.list`; the per-feature status
  commands), how a job is stopped, what happens to partial files, and that a SoundCraft bounce has
  neither a job nor progress.
- **Risky actions** new in EffectCraft, **`<app>-cli mcp`** (the tool lists are unchanged: 17, 27, 17;
  MCP progress and cancellation), and **Releases** (the macOS packages of the installed tag).

The version table at the top: the "installed" cell of the three rows now also names the installed
version, its tag, commit, time and the subsection.

A finding that differs from the unit's premise: the command lists grew little between the documented
and the installed versions. What the document lacked was not new groups but any mention of the
editing groups and of how long work behaves; both are now there.

### `crates/core/src/runner.rs`

`APP_NOTES` has three more entries (after PhotoCraft's, which is unchanged in text):

- **FilmCraft**: exports, renders, proxies, scene detection and model downloads are jobs, never
  `wait: true`; `file.exportMedia` answers with `{job, path}`; `app_wait` with the job or the path;
  progress in `jobs.list`; `export.queue.list` shows only the queue; when the wait ends first the job
  still runs, wait again and never start the export twice; `jobs.cancel`; a file that exists is not
  finished until its job is; numbered files of an image sequence.
- **EffectCraft**: `renderQueue.render` waits by default and a request ends after 60 s, so send
  `wait: false`, never `wait: true`; `app_wait` with the output path; progress in `renderQueue.list`,
  other work in `jobs.list` and the status commands; a second render is refused and later edits are
  not in the running one; `renderQueue.stop`.
- **SoundCraft**: no jobs and no `wait`; a bounce answers when the file is written, with peak and
  LUFS; a long bounce can come back as a timeout while it runs, so do not bounce again and wait for
  the file with `app_wait`; bounce the exact range, a new mix to a new name.

Test `runner::tests::notes_for_the_video_and_sound_apps`: one note per app; each names `app_wait` with
its app and says what to do when the wait ends first; `wait: true` appears only after "never send" /
"never with"; no double spaces from the source's line breaks; FilmCraft's names `jobs.list` and
`jobs.cancel`, EffectCraft's `wait: false`, `renderQueue.list` and `renderQueue.stop`, SoundCraft's
"no jobs and no `wait`"; a task with FilmCraft and SoundCraft gets those two notes and not the
others; a task with EffectCraft gets only its own.

`docs/ARCHITECTURE.md`: the line on `runner::APP_NOTES` names the new notes.

## Files

- `docs/APPS.md`, `crates/core/src/runner.rs`, `docs/ARCHITECTURE.md`. Commit `ddfe63c` on `crew/video`.

## How it was verified

Sources, all read on 2026-12-08 without launching any app:

- `plutil -extract CFBundleShortVersionString raw /Applications/<App>.app/Contents/Info.plist`:
  FilmCraft 0.20.1, EffectCraft 0.25.1, SoundCraft 0.20.1.
- The CLIs CraftCrew keeps in `~/.craftcrew/bin/<app>/<version>/`, run headless with
  `<APP>_CONFIG_DIR` in a temporary folder: `commands` of FilmCraft 0.7.2 / 0.12.0 / 0.20.1,
  EffectCraft 0.9.2 / 0.16.0 / 0.25.1 and SoundCraft 0.7.0 / 0.12.1 / 0.20.1, compared by id and by
  parameter text with a script; and `mcp` `initialize` + `tools/list` of the documented and the
  installed version of each (17 = 17, 27 = 27, 17 = 17 tools, same names).
- From GitHub, without sign-in: `docs/control-protocol.md`, `docs/agents.md` and `docs/mcp.md` at
  the installed tags (FilmCraft has no `docs/mcp.md`, SoundCraft no `docs/agents.md`: 404), and
  `https://api.github.com/repos/storytold/<app>/releases` for dates, commits, notes and files.
- Every command id named in the three notes and in the new subsections was looked up in the
  installed command lists.

Checks in `/Users/muhamedmuminovic/Desktop/mms/craftcrew-wt/video`, `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`,
all in the foreground:

- `cargo fmt --all -- --check`: clean. `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test -p craftcrew-core`: 149 + 5 passed (the new test among them).
- `cargo test -p craftcrew-daemon`: 42 passed, 1 ignored; 8 passed.
- `cargo test -p craftcrew --no-fail-fast`, in four runs that together name the library, the
  binaries and all 37 test files: every one ok, no failure. This also covers units 02 and 03.
- `cargo xtask layers`: OK, 14 crates. `cargo xtask no-api`: OK.

## Not done

- The job-following code and the policy for `export.queue.add`: apps-core.
- The sections were not rewritten from 0.6.0 / 0.8.0 / 0.7.0 up; as with the refresh of 2026-10-24,
  the older text stands and the new subsection says what changed and what no longer holds.
- Nothing was tried against a running app.
