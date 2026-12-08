---
schema_version: 1
iteration: 1
intent: initial
summary: "Apps-core audit: 24 findings (4 high) — a permission bypass through command aliases, an unbounded tool list and unbounded results in the hub, no support for operations over 55 s (video), stale CLIs after outside updates; AniCraft is a suite app CraftCrew does not know"
created_at: 2026-12-07T23:50:00Z
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - "Implement the proposed tasks T1–T12 (T1–T4 first)"
  - "Re-check APP-01, APP-12, APP-14 and APP-20 with fake-craft tests once cargo may run (not run in this audit)"
  - "Read the apps' own sources for `ui.menu.invoke` / batch parameter shapes: ~/Desktop/experiments does not exist on this machine"
---

# Audit: ArtCraft integration layer (discovery, control, hub, policy, transfer, updates)

Scope: `crates/craft/src/*.rs`, `crates/core/src/{hub,policy,transfer,fetch}.rs`,
`crates/daemon/src/{hub,app_calls,transfer,updates,install,official,started,probe,commands,self_update,fetch}.rs`,
`crates/mcp/src/client.rs`, `docs/APPS.md`, `docs/ARCHITECTURE.md`. Method: code reading (no `cargo`), a read-only look at
`~/.craftcrew` (database opened `mode=ro&immutable=1`, `logs/daemon.log`), the `/Applications/*.app` bundles (`plutil`,
`strings`, `--help` of bundled CLIs only), and two anonymous `curl` calls to GitHub. No app was started or quit.

## Summary

The layer is carefully built and mostly correct: transport errors are never retried for edits, installs are checksummed and
reversible (112 of 115 recorded updates succeeded), and commands are classified in detail per app. The weak points are at the
edges the goal now leans on. (1) The permission policy only recognises a command passed as `engine.execute {command}`; the
apps also accept `{id}`, the method `command`, and `command.run {id}`, so in Standard and Auto a risky command sent that way
through `app_call` is allowed without approval. (2) The hub forwards every official MCP tool of every task app with no
budget: LightCraft alone is 409 tools / 242 KB of definitions, PdfCraft 208 / 257 KB, all 16 apps about 770 KB. (3) Results
are unbounded: screenshots go back full size (median 677 KB, largest 20.5 MB on this machine) and `app_call` / `app_inspect`
return pretty-printed JSON of any size, base64 included. (4) Every request has a 55 s reply deadline and only PhotoCraft's
jobs are followed, so a video export or render over 55 s ends as "may have been carried out", and `transfer` asks FilmCraft
and EffectCraft to `wait: true`. (5) Apps updated outside CraftCrew leave `<app>-cli` behind; the official tools then vanish
without the UI saying so (DesignCraft and FigCraft are in that state now). Of the four unknown apps, only AniCraft is a suite
app CraftCrew could and should drive (headless, through the `anicraft-cli` in its bundle); ArtCraft.app, Craft Anything and
ArtCraft Launcher have no control channel.

## What works well

- **Transport safety** (`crates/craft/src/control.rs:1-19`, `:148-181`, `:264-329`): `NotSent` vs `MaybeApplied`, one retry for reads only,
  idle-closed connections noticed before sending, late replies skipped by id. Do not loosen this.
- **Nothing behind the user's back**: restarting an app opened from the Dock goes through an approval
  (`crates/core/src/hub.rs:711-731`); quitting uses each app's asking path (`catalog::Quit`, `manage.rs:290-372`); `terminate`
  refuses pid 0 (`process.rs:192-193`).
- **Installs**: SHA256 against `SHA256SUMS.txt` before any change, staging next to the target, the old `.app` kept, the swap
  rolled back on failure (`crates/craft/src/install.rs:298-322`, `:369-405`, `:458-482`); the plan is re-made and compared at
  apply (`crates/daemon/src/install.rs:122-139`). Database: 115 updates, 112 ok, 3 failed, all three "did not quit within
  30 s … nothing was changed".
- **Capabilities per version**: read on connect, stored per (app, version), diffed, new suspicious commands held for review
  (`capabilities.rs`, `daemon/src/commands.rs`); `app_commands` answers ids first, detail for at most 60 (`hub.rs:831-881`).
- **Lazy start**: `tools/list`, `apps_list` and `app_commands` start no app (`hub.rs:389-398`, `official.rs:115-135`).
- **Policy details**: parameter rules per app, a symlink-resolved workspace check, batch steps decided one by one with the
  user's reviews (`policy.rs:145-180`, `:252-266`, `:334-467`).
- **Tokens**: a 0600 file in a 0700 folder, the token never on a command line (`process.rs:228`, `:241`; `manage.rs:205-230`).

## Findings

| ID | Severity | Type | Where | What is wrong | Suggested fix | Size |
|---|---|---|---|---|---|---|
| APP-01 | high | security | `crates/core/src/policy.rs:82-88`, `:160-167`; `crates/core/src/hub.rs:437-441` | `AppCall::command()` sees a command only as `engine.execute`/`ui.menu.invoke` with a `command` key. With `{"id": …}` it returns `None`, the call is classified by the method name (`classify(app, "engine.execute")` → unknown → modify) and allowed in Standard and Auto; the same for the method `command` and for `command.run {id}` (TextureCraft, MaterialCraft). The apps accept these: `docs/APPS.md:899`, `:1190`, `:1441`, `:1694`, `:2068`, `:2197`, `:2510`, `:2565`, `:2837`. Example: `app_call {app: photocraft, method: engine.execute, params: {id: "file.close"}}` closes without approval (PhotoCraft "does not ask through engine.execute", `capabilities.rs:288`). Read only still refuses it (modify). The user's reviews and `Risk::Unreviewed` are skipped the same way. No test covers an alias. | Normalise in one place before deciding and before sending: `id`→`command`, method `command`→`engine.execute`, `command.run {id}`→`engine.execute {command}`; refuse a command call without an id. Tests per alias and mode. | S |
| APP-02 | high | perf | `crates/core/src/hub.rs:343-352`; `crates/daemon/src/official.rs:115-123` | Every official tool of every task app goes into `tools/list`: no cap, no filter, no setting. Stored `capabilities.tools_json` of the installed versions: lightcraft 0.21.1 409 tools / 241 612 chars, pdfcraft 0.21.1 208 / 256 643, vectorcraft 33 / 43 438, solidcraft 23 / 34 827, photocraft 26 / 33 999 …; the 16 apps together ≈ 770 KB. A task with LightCraft or PdfCraft, or `all_apps`, spends most of its context on definitions. | A per-app budget: forward a short ranked set and reach the rest through two hub tools, `app_tools {app, filter}` and `app_tool {app, tool, arguments}`, on the same policy path. | M |
| APP-03 | high | perf | `crates/core/src/hub.rs:437-441`, `:533-553`, `:888-890`; `crates/daemon/src/app_calls.rs:271-298` | Results have no size limit. (a) `app_screenshot` returns the full PNG inline; the 197 screenshots under `~/CraftCrew`: median 677 345 B, p90 2 555 985 B, max 20 493 946 B (3024 × 1694). (b) `app_call`/`app_inspect` return `to_string_pretty` of whatever the app sent, base64 included (`ui.screenshot` without `path` → `{base64,…}`, `docs/APPS.md:1189`; FigCraft `file.save`/`file.export` without `path`, `policy.rs:434-436`). | Screenshot: keep the full file, return a copy scaled to ≤ 1568 px on the long edge (`png` is already in the workspace), with `scale`/`region` arguments. Text: compact JSON, a cap with the full reply written to the task folder and its path returned; long base64 strings saved as files. | M |
| APP-04 | high | gap | `crates/craft/src/control.rs:33`, `:45`; `catalog.rs` (`jobs: true` once, PhotoCraft); `crates/craft/src/adapters.rs:379-382`, `:429-432`; `crates/core/src/transfer.rs:29` | Every request waits 55 s (the apps answer `timeout` at 60 s, `docs/APPS.md:116-129`). Only PhotoCraft's `jobs.list` is followed. FilmCraft and EffectCraft have jobs and queues (`docs/APPS.md:174`), yet the adapters send `file.exportMedia {wait: true}` and `renderQueue.render {wait: true}`: an export over 55 s ends as `MaybeApplied` and the transfer fails while the app still renders. The hub has no tool to follow a job; `runner::APP_NOTES` has a note for PhotoCraft only (`runner.rs:633`). | A long-operation path: per-app "start and follow" descriptors in the catalog, adapters start without `wait`, the client polls until done; a hub tool `app_wait {app, job?, path?, timeout_s}`. | M |
| APP-05 | medium | gap | `crates/daemon/src/official.rs:43-62`; `crates/ui-egui/src/apps_screen.rs:588`; `crates/ui-egui/src/updates_screen.rs:287-291` | An app updated outside CraftCrew keeps the old `<app>-cli`; `cli()` returns `VersionMismatch` and the official tools are dropped. The UI offers "Install …-cli" only when no CLI exists and shows a stale one as fine. Now: `DesignCraft.app` 0.22.0 (changed 28 Nov) with `bin/designcraft/current → 0.20.1` (CraftCrew's last update of it: 13 Nov); `FigCraft.app` 0.19.0 with CLI 0.18.1; `capabilities` has no tools for designcraft 0.22.0. `daemon.log` has the warning 150 times (FigCraft 100, EffectCraft 40, FilmCraft 8, DesignCraft 2). | `AppStatus.cli_matches`, a badge on Apps and Updates with a one-click "Install matching CLI", optional `updates.keep_cli_matched`; log the warning once per (app, versions). | M |
| APP-06 | medium | bug | `crates/craft/src/probe.rs:123-126`; `crates/craft/src/manage.rs:254-283`; `crates/daemon/src/commands.rs:68-80` | `probe` counts any refusal as "responds", so `wait_for_channel` returns while the app still answers "is still starting; send the request again"; the command read right after start then fails and is not retried. `daemon.log`: "FilmCraft: commands were not read: … FilmCraft is still starting" 5 times, and once "the channel did not answer after the restart" during an install. An agent's first call can get the same error. | In `wait_for_channel` a "starting" refusal is not ready yet; retry `after_start` and the post-install check for a few seconds. | S |
| APP-07 | medium | bug | `crates/craft/src/releases.rs:59-76`; `crates/daemon/src/fetch.rs:89-97` | The friendly messages expect curl's exit code 22 for an HTTP error; this Mac's curl 8.7.1 exits 56: `curl -fsSL … /repos/storytold/this-repo-does-not-exist-xyz/releases/latest` → `curl: (56) The requested URL returned error: 404`, `exit=56`. The "GitHub allows 60 requests an hour" and "release not found" texts never show; the user reads "curl ended with code 56: …" (146 such lines in `daemon.log`). | Decide by the HTTP status (parsed from stderr or `-w '%{http_code}'`), whatever the exit code; test both codes. | S |
| APP-08 | medium | gap | `crates/daemon/src/updates.rs:21`, `:80-104`; `crates/craft/src/releases.rs:46-55` | Release checks are anonymous GitHub API calls (`x-ratelimit-limit: 60` an hour), 16 at once, one more per install and all 16 on every Refresh; a failure is retried after 15 min. `daemon.log`: 106 checks refused with 403. | Conditional requests (`If-None-Match` with the stored ETag: a 304 is not counted), wait until `x-ratelimit-reset`, fall back to the `github.com/<owner>/<app>/releases/latest` redirect for the tag. | M |
| APP-09 | medium | debt | `crates/craft/src/install.rs:516-546` (no pruning), `:484-494` (only `.app`s); `manage.rs:221-223` (app logs opened to append) | Old `<app>-cli` versions are never removed: `~/.craftcrew/bin` is 18 GB (11–13 versions per app; vectorcraft 2.7 GB, lightcraft 2.8 GB). `cache/downloads` 3.3 GB (the current version's packages stay), `old-versions` 5.7 GB. App logs only grow (`logs/apps/figcraft.log` 2.7 MB). | Prune CLI folders beyond `keep_old_versions` (never `current`), drop packages after a successful install, rotate app logs; `craftcrew cleanup` with a dry run. | S |
| APP-10 | medium | security | `crates/core/src/hub.rs:624-641`; `crates/craft/src/capabilities.rs:88` | Real input is always "modify": `ui.key` Cmd+Q or Cmd+W, and `ui.click` on "Don't Save", do what the policy treats as risky (quit, discard) when it comes as a command. Only `ui.dialog.set` and `ui.dialog.confirm` have parameter rules (`policy.rs:341`, `:374`). | Classify quit/close chords in `ui.key` as Quit/Discard; when `ui.inspect` shows an unsaved-changes dialog, ask before `ui.click`/`ui.key` as for Discard. | M |
| APP-11 | medium | security | `crates/core/src/policy.rs:252-266`, `:240-244`; `catalog.rs` (`automation_roots: false` for 13 of 16 apps) | Only writing over an existing file outside `~/CraftCrew` is risky. A new file anywhere is a plain change (`:262`), and 13 apps do not confine writes themselves, so in Standard and Auto an agent may save or export to e.g. `~/Library/LaunchAgents/x.plist` or a new dot-file (text formats: WordCraft, DesignCraft `exportText`, SVG, JSON). The path check reads top-level keys only (`write_targets`, `:508-527`). | Writes outside the task's folders (workspace, session, material folders, configured write roots) ask in Standard and are refused in Auto; look for path keys one level down too. | M |
| APP-12 | medium | bug | `crates/craft/src/scan.rs:184-197` | An app running without `--control` on its command line is probed on its configured port; whatever answers there makes it `RunningWithChannel`, with no check of who answers. The catalog itself notes shared documented ports (FigCraft and DesignCraft document 7979, VectorCraft's: `catalog.rs:164`, `:291`, `:371-373`; DeckCraft too, `:433-435`). FigCraft started by hand on 7979 plus VectorCraft opened from the Dock → VectorCraft's commands go to FigCraft. The warning at `:195-197` covers only an app that is not running. | Confirm the listener is the app: the pid listening on the port must be the app's (`lsof -nP -iTCP:<port> -sTCP:LISTEN -Fp`; Windows `Get-NetTCPConnection`), else `RunningWithoutChannel` with a problem text. | S |
| APP-13 | medium | gap | `crates/core/src/hub.rs:260`, `:601-621`; `crates/craft/src/adapters.rs:255-260` | The hub's `transfer` cannot start from a file (`file: None`), though the IPC and `transfer::run` can (`transfer.rs:371`): a fetched reference, a narration or a generated image cannot be placed in one step. Placing into PhotoCraft is always unsupported and goes to an agent. | Add `from_file` to the hub tool (inside the task's folders or the workspace); a PhotoCraft place through its official tool or open-and-copy. | M |
| APP-14 | medium | bug | `crates/core/src/transfer.rs:511-530` | An export counts as finished when the file has the same non-zero size on two looks 150 ms apart, at most 120 s are waited. An encoder that pauses longer between writes passes as done with an incomplete file; a long render fails at 120 s. | Finish on the app's own signal (job state, the export's reply); the size check only as a fallback with a longer quiet period for video and audio. | S |
| APP-15 | medium | perf | `crates/core/src/hub.rs:702-737`; `crates/daemon/src/hub.rs:97-98`; `crates/daemon/src/official.rs:45`, `:93`, `:125`, `:140` | Every app tool call first runs `status_of`: `ps`, `Info.plist`, and a new TCP connection with `ui.inspect` (the whole UI state) on the app's UI thread. An official tool call does it three to four times (`ready`, `official_tools` → `cli`, `call` → `cli`, `server`), and `backend.commands` re-parses the stored list (VectorCraft 739 KB) up to three times per `app_commands` (`hub.rs:393`, `:434`, `:748`, `:765`). | A 1–2 s per-app status cache in the daemon, dropped on a transport error; a lighter probe where the app has one; parse the list once per call. | S |
| APP-16 | low | perf | `crates/mcp/src/client.rs:80-88`; `crates/daemon/src/official.rs:32` | `initialize` and `tools/list` of an official server use the 10 min call timeout; a CLI that hangs at start holds the app's server lock and `hub.list` for 10 minutes. | 20 s for start and list (as `probe.rs:33`), the long one only for `tools/call`. | S |
| APP-17 | low | security | `crates/core/src/fetch.rs:46-70`; `crates/daemon/src/fetch.rs:38` | `fetch_file` refuses private addresses only when the URL's host is a literal IP or `localhost`; a name that resolves to 127.0.0.1 or a LAN address passes, and up to 5 redirects are followed unchecked. Only media types are kept, which limits it to local services serving such files. | Resolve the host first, refuse non-public addresses, pin with `--resolve`; follow redirects one by one with the same check. | S |
| APP-18 | low | bug | `crates/craft/src/discover.rs:347-354` | `version_key` makes `1.2.0-rc.1` newer than `1.2.0` (the longer key wins), unlike `releases::Version` (`releases.rs:220-232`); it picks the newest CLI and portable folder. | Use `releases::Version` for both. | S |
| APP-19 | low | security | `crates/daemon/src/self_update.rs:264-280` | CraftCrew's own update checks the SHA256 only "when the release has it"; without `SHA256SUMS.txt` the zip is installed unchecked. App installs refuse that case (`install.rs:300`). | Refuse a self-update without a matching checksum (offer the source command). | S |
| APP-20 | low | security | `crates/core/src/policy.rs:170-176`, `:532-542` | Batch steps are read one level deep and only from `commands`/`steps`; a step that is itself a batch is classified by its name. `action.batch` (VectorCraft, `docs/APPS.md:824`) and `engine.batch` (SolidCraft, `:2784`) are covered only if they use those keys (see Not verified). | Recurse into steps; add the other batch shapes from the apps' docs with tests. | S |
| APP-21 | medium | gap | `crates/proto/src/lib.rs` (`CraftApp`, 16 apps); `crates/craft/src/catalog.rs:202` | AniCraft 0.2.1 (`ai.storyteller.anicraft`, 2D animation; exports MP4/WebM/GIF/Lottie/sprite sheets) is installed and in ArtCraft Launcher's catalog (`storytold/anicraft`) but unknown to CraftCrew. Its window has no control channel; `anicraft-cli` in the bundle has `mcp`, `serve`, `exec`, `render`, `gif`. | Add it as a headless app (as PdfCraft) with `cli_in_bundle` (as SolidCraft); see T9. | M |
| APP-22 | low | ux | `crates/core/src/hub.rs:641`; `crates/craft/src/manage.rs:320` | `app_ui {action: menu}` sends `ui.menu.invoke {"command": …}`; CraftCrew's own quit sends `{"id": …}`, and `docs/APPS.md:1191`, `:2837` give `{id}` for PhotoCraft, TextureCraft and MaterialCraft. If those take `id` only, the menu action fails there. | Send the key each app takes (or both); part of APP-01's normalising. | S |
| APP-23 | low | ux | `crates/core/src/hub.rs:706`; `crates/craft/src/capabilities.rs:700-711`; `crates/daemon/src/transfer.rs:126` | "is not installed on this Mac" on every platform; the headless table in `capabilities.rs` names versions long gone; a transfer handed to an agent names the global exchange folder even inside a session, and `exchange clean` never reaches a session's `exchange/`. | Reword; drop the version numbers; pass the task's exchange folder. | S |
| APP-24 | low | security | `crates/craft/src/process.rs:247-262` | On Windows the control token comes from `RandomState` hashes, not from a system random source. | Use the OS generator. | S |

## The four other apps in /Applications

| Bundle | What it is (evidence) | Control channel / MCP | Can CraftCrew drive it |
|---|---|---|---|
| `AniCraft.app` 0.2.1, `ai.storyteller.anicraft` | The suite's 2D animation studio (timeline, tweens, symbols; `.anicraft`, `.fla`, `.xfl`; category graphics-design). `Contents/MacOS/` holds `AniCraft` and `anicraft-cli`. | Window: none (`strings`: 0 hits for `--control`, `CONTROL_PORT`, `engine.execute`, `ui.inspect`; its usage line has only `--screenshot`, `--open`, `--renderer`, …). CLI: `anicraft-cli mcp [file]` (tools `anicraft_commands`, `anicraft_document`, `anicraft_render`, `anicraft_run`, `anicraft_run_script`), `serve` (JSON lines on stdio), `exec`, `render`, `gif`, video export through ffmpeg. | Yes, headless only, through the CLI in its bundle. Not today: it is not in `CraftApp`. |
| `Craft Anything.app` 0.6.1, `ai.storyteller.craft-anything` | A reverse-engineering workbench (category developer-tools): `craft-anything-cli --help` lists `triage`, `report`, `rebuild` ("study a website, app or game and have a coding agent rebuild it"), `doctor`, `setup` (registers itself with coding-agent apps). | No control channel. Its own MCP server (`craft-anything-cli mcp`, `--restricted`, `--allow-run`). `ai` manages its own AI backends, API keys included. | Its MCP could be forwarded, but it should not be: it is not a media app, and its API backends conflict with hard rule 2. Leave it unmanaged. |
| `ArtCraft Launcher.app` 0.19.2, `ai.storyteller.artcraft-launcher` | The suite's installer, updater and launcher: its binary names every `storytold/<app>` repo plus `tangency-labs/solidcraft`, `storytold/craft-launcher`, `ARTCRAFT_LAUNCHER_FEED_URL`, `ARTCRAFT_LAUNCHER_GITHUB_TOKEN`. One executable, no CLI. | None (0 hits for control or MCP strings; its port is for single-instance only). | No. It matters as the other updater of the same bundles (APP-05). |
| `ArtCraft.app` 0.41.1, `ai.artcraft.app` | A different product: the Tauri desktop app from getartcraft.com for AI image and video generation through the user's own web sign-ins (`strings`: `sora.chatgpt.com`, `grok.com`, `midjourney.com`, `api.worldlabs.ai`, `fal.run`; model names Kling, Veo 3.1, Seedance, Flux; 209 `tauri` hits). One executable, no CLI. | None (0 hits for `--control`, `CONTROL_PORT`, `engine.execute`, `tools/list`, MCP protocol strings; no URL scheme in `Info.plist`). | No door exists: no channel, no CLI, no MCP. |

## Gaps toward the goal

- **Image editing**: the layer works; the costs are in the hub (APP-02, APP-03, APP-15) and in placing a file into PhotoCraft
  (APP-13). Without a file source for `transfer`, every reference or generated image takes several agent turns to land in a document.
- **Video editing**: no path for operations over 55 s (APP-04, APP-14), so exports and renders are the fragile step; no hub
  tool to wait for a job or a file; no per-app notes for FilmCraft, EffectCraft, SoundCraft.
- **AI creation of images and video**: the suite apps this layer drives have no generation models, and ArtCraft.app (the
  generator) has no door. This layer's part is intake: a file-source `transfer`, long-operation support, and AniCraft for
  animation made by commands. Generation itself belongs to the agents (other audits).
- **All three agents**: APP-02 costs every agent the same definitions; `agy` cannot isolate MCP servers, so short, clearly
  named hub tools matter most there.
- **Speed and safety for agents**: no batch tool at the hub (several commands, one policy pass, one result), no automatic
  "what changed" after an edit (a document summary or a small preview). The alias hole (APP-01) should be closed before more
  tools are built on the policy.

## Proposed tasks

Ordered by value. Sizes: S ≤ half a day, M ≈ 1–2 days, L more.

**T1 — Close the command-alias hole in the policy (APP-01, APP-20, APP-22).** Why: risky commands pass without approval in the
default mode. What: one `normalize(app, method, params)` in `craftcrew_core::policy`, used by the hub before deciding and
before sending (`id`→`command`, method `command`, `command.run {id}`, `ui.menu.invoke {id}`); refuse a command call without
an id; recurse into batch steps. Files: `crates/core/src/policy.rs`, `crates/core/src/hub.rs`, `docs/APPS.md` § permission
policy. Accept: tests show each alias gets the same decision as `engine.execute {command}` in all four modes, for a
documented risky command, an unreviewed one and a nested batch; fake-craft receives the normalised request. Size S. Depends
on nothing; parallel with all.

**T2 — Bounded results from the hub (APP-03).** Why: one screenshot or `ui.inspect` can cost more than the rest of the turn.
What: a scaled screenshot copy (≤ 1568 px, `scale`/`region` arguments, the full file kept), compact JSON with a size cap and
the full reply saved in the task folder, base64 fields written to files. Files: `crates/core/src/hub.rs`,
`crates/daemon/src/app_calls.rs`, `crates/daemon/Cargo.toml` (`png`). Accept: a 3024 × 1694 fake screenshot returns an image
under 400 KB and the full file on disk; a 1 MB reply returns ≤ 30 000 chars plus a path; tests. Size M. Parallel with T1, T3.

**T3 — A budget for official tools (APP-02, APP-16).** Why: 770 KB of definitions cannot fit a context. What: per app, forward
a ranked short set (configurable; default ≤ 12 tools or ≤ 16 KB); add `app_tools {app, filter}` and `app_tool {app, tool,
arguments}`; a short start/list timeout for official servers. Files: `crates/core/src/hub.rs`, `crates/daemon/src/official.rs`,
`crates/mcp/src/client.rs`, `crates/core/src/config.rs`. Accept: `hub.list` for a LightCraft task is under 40 KB; every
official tool is still callable and goes through `allowed`; tests with a fake server of 400 tools. Size M. Parallel with T1, T2.

**T4 — Long operations: start, follow, wait (APP-04, APP-14).** Why: export and render are the core of the video goal. What:
catalog descriptors for jobs per app, `ControlClient` follows them (as PhotoCraft's), adapters stop sending `wait: true`, a hub
tool `app_wait {app, job?, path?, timeout_s}`, `wait_for_file` driven by the job state. Files:
`crates/craft/src/{catalog,control,adapters}.rs`, `crates/core/src/{hub,transfer}.rs`, `crates/testkit` (fake-craft jobs),
`docs/APPS.md`. Accept: a fake export of 90 s ends as done through `transfer` and through `app_execute` + `app_wait`; a
cancelled job is an error; no request is sent twice. Size M–L. After T1.

**T5 — Keep `<app>-cli` matched to the app (APP-05).** Why: the richer tools silently disappear after outside updates. What:
`AppStatus.cli_matches`, a badge and a one-click "Install matching CLI" on Apps and Updates, the warning logged once. Files:
`crates/proto/src/ipc.rs`, `crates/craft/src/scan.rs`, `crates/daemon/src/official.rs`,
`crates/ui-egui/src/{apps_screen,updates_screen}.rs`. Accept: with app 0.22.0 and CLI 0.20.1 the Apps card says so and offers
the install; after it `apps_list` shows the tools; an `egui_kittest` test. Size M. Parallel with T1–T4.

**T6 — Starting and identity (APP-06, APP-12, APP-15).** Why: first calls fail on slow starts, and a wrong app can be driven.
What: "starting" is not ready; the listener's pid must be the app's; a 1–2 s status cache. Files:
`crates/craft/src/{probe,manage,scan}.rs`, `crates/daemon/src/{app_calls,commands,official}.rs`. Accept: a fake-craft that
says "still starting" for 3 s yields a read command list and no failed first call; a foreign listener on the port gives
`RunningWithoutChannel`; one `ps` per hub call. Size M. Parallel with T1–T5.

**T7 — `transfer` from a file, and placing into PhotoCraft (APP-13).** Why: the intake path for fetched and generated media.
What: `from_file` in the hub tool with a folder check; a PhotoCraft place through its official tool or open-and-copy. Files:
`crates/core/src/{hub,transfer}.rs`, `crates/craft/src/adapters.rs`. Accept: a PNG in `assets/references/` is placed into
VectorCraft and FigCraft in one call; PhotoCraft either places it or says exactly which step an agent must do. Size M. After T1.

**T8 — Release checks that survive the rate limit (APP-07, APP-08).** What: error texts by HTTP status, ETag conditional
requests, waiting until the reset time. Files: `crates/craft/src/releases.rs`, `crates/daemon/src/{updates,self_update,fetch}.rs`,
`crates/core/src/repo` (an ETag column). Accept: exit code 56 with 403 gives the rate-limit text; a second check sends
`If-None-Match`; tests with a fake curl. Size M. Parallel with all.

**T9 — AniCraft as a headless app (APP-21).** What: `CraftApp::AniCraft`, a catalog entry (`cli_in_bundle`, no channel),
headless arguments (`mcp [file]`), the command list from `anicraft_commands`, risky rules for `confirm: true`. Files:
`crates/proto/src/lib.rs`, `crates/craft/src/{catalog,capabilities,adapters}.rs`, `crates/daemon/src/official.rs`, the UI's
app lists, `docs/APPS.md`. Accept: `craftcrew apps` lists it; a headless task runs a command and renders a frame with a fake
CLI. Size M–L. After T3.

**T10 — Writes outside the task's folders ask first (APP-11, APP-10).** What: an "outside the workspace" decision for new
files; quit/close chords and clicks on an unsaved-changes dialog treated as risky. Files: `crates/core/src/policy.rs`,
`crates/craft/src/capabilities.rs`, `docs/ARCHITECTURE.md` § Permission modes. Accept: tests for a new file in `~/Library`, in
a material folder (allowed) and Cmd+Q, in each mode. Size M. After T1.

**T11 — Disk hygiene (APP-09).** What: prune CLI versions, downloaded packages and app logs; `craftcrew cleanup [--dry-run]`.
Files: `crates/craft/src/install.rs`, `crates/daemon/src/install.rs`, the CLI. Accept: after an update at most
`keep_old_versions + 1` CLI folders remain; the dry run lists sizes. Size S. Parallel with all.

**T12 — Small fixes (APP-17, APP-18, APP-19, APP-23, APP-24).** Size S each; parallel with all.

## Not verified

- **No test was run** (`cargo` is not allowed in this unit): APP-01, APP-12, APP-14 and APP-20 follow from reading the code
  paths cited; none was reproduced against fake-craft or a real app.
- **The apps' own sources** (`~/Desktop/experiments/*craft`) do not exist on this machine, so what the apps accept is taken
  from `docs/APPS.md`: whether PhotoCraft's `ui.menu.invoke` takes `command` (APP-22), the parameter shapes of `action.batch`
  and `engine.batch`, and whether any app runs a nested batch (APP-20).
- **APP-02's effect per agent**: the sizes are measured from the stored tool lists; how Claude Code, Codex and `agy` each
  load or defer them was not measured (no prompt may be sent).
- **APP-03**: how each MCP host treats a 20 MB image result (error, downscale, cut) was not observed.
- **APP-05's cause**: that ArtCraft Launcher (bundle created 12 Nov) or the apps' own updater made the outside updates is an
  inference; the version drift itself and the missing update records are measured.
- **Windows and Linux paths** (`windows.rs`, `source.rs`, MSI and portable installs, `wmctrl`/`taskkill` quits) were read only
  in passing; nothing there was checked.
- **A transfer started from the UI while an agent works in the same app**: the transfer job starts at once
  (`crates/daemon/src/transfer.rs:109`, `runner.rs:364-372`); whether it can change the agent's active document mid-task was not traced.
- **AniCraft's `mcp`** was read from `--help` and `strings`; the server was not started, so its tool schemas and file
  confinement are unconfirmed.
