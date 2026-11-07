# DeckCraft 0.16.0: facts for CraftCrew

Paths are `deckcraft/<path>@v0.16.0:<line>`, meaning the shallow clone at tag `v0.16.0` (`<scratchpad>/repos/deckcraft`). "checked with deckcraft-cli …" means the official CLI 0.16.0 from the release zip, run headless with `HOME`, `DECKCRAFT_NO_PREFS=1` and `DECKCRAFT_NO_RECOVERY=1` pointing into `<scratchpad>/cli/deckcraft/home`. The repo was only read. No `cargo` was run and the GUI app was not launched. `git status --porcelain` in the clone is empty.

## 1. Identity

- **What it is:** presentations and slide shows. It is a clean-room PowerPoint clone: themes, layouts, shapes, pictures, tables, charts, SmartArt, transitions and animations. It opens and saves `.pptx` and presents full screen. It is **alpha**, with about 55% "ready for real work" (`deckcraft/README.md@v0.16.0:18-24`, `:166-168`; `deckcraft/ROADMAP.md@v0.16.0:3`). The target app is PowerPoint for Mac 16.113 (`ROADMAP.md@v0.16.0:14`).
- **Repo and release:** repo `storytold/deckcraft`, release `v0.16.0` ("DeckCraft v0.16.0"), published 2026-11-06T20:21:27Z. The tag's commit is `a3e2254d3de32ed1718f156f070b54a34b949b54` (2026-11-06 20:31 +0100), which equals the release's `target_commitish`. Both read from `api.github.com/repos/storytold/deckcraft/releases/tags/v0.16.0` and `git log -1` in the clone.
- **Version:** `version = "0.16.0"` (`deckcraft/Cargo.toml@v0.16.0:7`). `deckcraft --version` prints `deckcraft 0.16.0` (`apps/deckcraft/src/main.rs@v0.16.0:220`). `deckcraft-cli --version` prints `deckcraft-cli 0.16.0` (checked with deckcraft-cli --version).
- **Release assets** (API listing): `deckcraft-0.16.0-macos-universal.dmg`, `deckcraft-cli-0.16.0-macos-universal.zip` (sha256 `b9103783…cf08e8`, matches `SHA256SUMS.txt`), `SHA256SUMS.txt(.asc)`, `release-signing-key.asc`.
  - Linux `x86_64`/`aarch64`/`riscv64` `.tar.gz` (plus AppImage, deb, rpm, flatpak, pkg.tar.zst).
  - Windows `x64`/`x86`/`arm64` `.msi` and `-portable.zip`.
  - FreeBSD `x86_64`/`aarch64` tar.gz, and `deckcraft-web-0.16.0.zip`.
  - The Linux tar.gz is a plain `bin/` + `share/` tree containing `deckcraft` and `deckcraft-cli` (`packaging/linux/package.sh@v0.16.0:8`, `:65`). The Windows portable zip holds `deckcraft.exe` and `deckcraft-cli.exe` (`packaging/windows/package.ps1@v0.16.0:8`).
  - The release workflow calls `storytold/craft-common-actions/.github/workflows/release.yml@main` (`.github/workflows/release.yml@v0.16.0:31`).

## 2. CatalogEntry values

| field | value | source |
|---|---|---|
| `bundle` | `DeckCraft.app` | `packaging/macos/package.sh@v0.16.0:4`, `:42` |
| `bundle_id` | `ai.storyteller.deckcraft` | `packaging/macos/Info.plist.in@v0.16.0:15-16`; `apps/deckcraft/src/main.rs@v0.16.0:154` |
| `executable` | `DeckCraft` (`Contents/MacOS/DeckCraft`) | `Info.plist.in@v0.16.0:13-14`; `package.sh@v0.16.0:119` |
| `cli` | `deckcraft-cli`, a **separate zip** `deckcraft-cli-<v>-macos-universal.zip` with folder `deckcraft-cli-<v>-macos-universal/` (holding `deckcraft-cli`, licences, README); **not** inside the `.app` | `package.sh@v0.16.0:5`, `:44`, `:170-181`; the zip as unpacked |
| `port_env` | `DECKCRAFT_CONTROL_PORT`. Flag `--control PORT` (space form only) | `apps/deckcraft/src/main.rs@v0.16.0:7`, `:182`, `:214` |
| `documented_port` | **7979** (`deckcraft_mcp::DEFAULT_PORT`, the default of `deckcraft-cli app` and the "needs the desktop app" hint). README and `docs/mcp.md` use **7990** in their examples | `crates/mcp/src/lib.rs@v0.16.0:28-29`; `crates/mcp/src/headless.rs@v0.16.0:24-25`; `README.md@v0.16.0:162`; `docs/mcp.md@v0.16.0:25` |
| `default_port` (proposal) | **7983**. 7979 is VectorCraft's, and 7990 is **CraftCrew's own control port** (`crates/core/src/config.rs:221`, `AGENTS.md:19`). 7983 is used by no app and not in CraftCrew (grep) | — |
| `token` | **none** (no `auth`, no token field) | `apps/deckcraft/src/control_server.rs@v0.16.0:178-204` |
| `automation_roots` | **false**: the app has no root flags, so a running app is not confined | `docs/mcp.md@v0.16.0:67-70`; `main.rs@v0.16.0:156-166` |
| `automation_root_env` | none. The roots are only in headless `deckcraft-cli mcp` (`--automation-read-root DIR` / `--automation-write-root DIR`, repeatable, `=DIR` form accepted, roots must exist, flags only) | `docs/mcp.md@v0.16.0:30-65`; `apps/deckcraft-cli/src/automation_args.rs@v0.16.0:17-23`; checked with deckcraft-cli mcp --automation-read-root <missing> (exit 1) |
| `profile_env` | **none exists.** Settings (`ui.json`, `prefs.json`, `logs/`) live in `$HOME/Library/Application Support/DeckCraft` (macOS), `%APPDATA%\DeckCraft`, or `$XDG_CONFIG_HOME/deckcraft`. Recovery is in `…/DeckCraft/Recovery`, the user dictionary in `…/DeckCraft/Dictionaries/user.dic`. Only another `HOME` isolates it (as FigCraft). Use a placeholder `DECKCRAFT_CONFIG_DIR` that nothing reads, like FigCraft's entry | `main.rs@v0.16.0:69-81`; `crates/engine/src/recovery.rs@v0.16.0:26-35`; `crates/engine/src/spell.rs@v0.16.0:600-617` |
| other isolation envs | `DECKCRAFT_NO_PREFS` (reads and writes no settings). `DECKCRAFT_NO_RECOVERY` (no AutoRecover: neither reopening nor autosave). `DECKCRAFT_NO_AUDIO` (silent media). `DECKCRAFT_DICTIONARIES` (dictionary search path). `DECKCRAFT_WAYLAND` (Linux) | `main.rs@v0.16.0:84`, `:98`, `:139-141`, `:299-306`; `spell.rs@v0.16.0:498-500`; `apps/deckcraft/src/display.rs@v0.16.0:51` |
| `mcp` | **`McpMode::Connect`**: `deckcraft-cli mcp --connect PORT\|HOST:PORT` (a bare number becomes `127.0.0.1:PORT`). Roots plus `--connect` is an error. If the app is not listening it **fails at once** (`can't reach the app at …`, exit 1); there is no fallback to headless | `apps/deckcraft-cli/src/main.rs@v0.16.0:690-718`; `crates/mcp/src/lib.rs@v0.16.0:31-34`; checked with deckcraft-cli mcp --connect 1 |
| `quit` | **`Quit::Os`**. The method `app.quit` never asks: it sets `quit_confirmed` and closes, dropping unsaved changes. `{"save": true}` first saves every changed deck, which opens the native Save panel for an untitled one. The macOS quit Apple event sends `ViewportCommand::Close`, and closing with a dirty deck shows the Save / Don't Save / Cancel "quit" dialog. `MethodIfClean` would also work: `ui.inspect` → `documents[].dirty` | `crates/ui-egui/src/control.rs@v0.16.0:367-375`; `apps/deckcraft/src/apple_events.rs@v0.16.0:50`; `crates/ui-egui/src/app.rs@v0.16.0:241-248`; `crates/ui-egui/src/dialogs/body.rs@v0.16.0:288-318`; `control.rs@v0.16.0:110` |
| `jobs` | **false**: no `jobs.*`, no `wait:false`. Every method runs synchronously on the UI thread | `control.rs@v0.16.0:140-377` |
| `screenshot_focus` | **false**: `ui.screenshot {path?}` has no `focus` and does not raise the window (it captures the window as drawn, even hidden or occluded) | `control.rs@v0.16.0:305`; `crates/ui-egui/src/capture.rs@v0.16.0:1-29` |
| `closes_idle` | **true** (recommended): a connection is closed after **10 min** with no incoming byte (`idle_timeout: 600 s`, closed silently). CraftCrew's 25 s `IDLE_RECONNECT` is harmless here | `control_server.rs@v0.16.0:29-30`, `:44`, `:245` |

**Connection limits** (`control_server.rs@v0.16.0:37-48`):
- 16 connections. The 17th gets `{"ok":false,"error":"busy: too many control connections"}` with no `id` and is closed.
- A request line may be **256 MiB** in the code. `docs/control-protocol.md:16` says 16 MiB; the code wins. A longer line gets an error and the connection is closed.
- 64 queued requests; more get `busy: too many queued requests`.
- A reply write may block for 30 s, then the connection is closed.
- The reply deadline is 60 s. A request still queued is then abandoned and never runs (`"timeout"`); one already started gets `"timeout: the app had already started the request, so it may still run; its outcome is unknown"` (`:276-289`).

**Bad lines:** a line that is not a JSON object with a string `method` (an HTTP request line, invalid UTF-8, bad JSON) gets one error without `id`, and **the connection is closed** (`:178-204`, `:263-269`). Blank lines are skipped.

**Screenshots:** at most 4 at once, an 8 s deadline, 120 ms settle, 128 MiB per image and 256 MiB for all of them (`capture.rs@v0.16.0:40-52`; `control.rs@v0.16.0:416-456`).

**Start-up options:**
- **Unknown options are not rejected: every other argument is opened as a file.** `--control=7983` is "a file" that fails to open (logged), and the app runs **without** a channel.
- A non-numeric `--control` value also disables the channel, even when the env var is set.
- The only flags are `--sample`, `--show`, `--help`, `--version`, and `-psn_…` is ignored (`main.rs@v0.16.0:175-193`).
- If the bind fails, the app runs without the channel and logs it (`control_server.rs@v0.16.0:51-61`).
- At start the app checks for updates (network, through craft-update) and reopens AutoRecover files unless `DECKCRAFT_NO_RECOVERY` is set (`main.rs@v0.16.0:297-306`; `crates/ui-egui/src/dialogs/updates_ui.rs@v0.16.0:38-45`).

## 3. Control channel methods

Every method gets `{id, method, params}` and answers `{id, ok, result|error}`. Coordinates are in slide points (16:9 is 960×540). There is no `window` param. The source is `crates/ui-egui/src/control.rs@v0.16.0:140-377`.

| method | params | notes |
|---|---|---|
| `engine.execute` = `ui.menu.invoke` = `command` | `{command` (or `id`)`, params?}` | All three are aliases. Engine commands and UI commands run through `SlideApp::run` (`:141-145`; `crates/ui-egui/src/app/commands.rs@v0.16.0:18-27`) |
| `engine.commands` | — | 331 engine and 52 UI commands. UI entries carry `"ui": true` and no `menu` (`:81-87`; `crates/ui-egui/src/lib.rs@v0.16.0:98-161`) |
| `document.inspect` | — | slides, sections, layouts, shapes, selection |
| `ui.inspect` | — | `ui`, `tool`, `window`, `canvasRect`, `slideRect`, `canvasScale`, `dialog`, `home`, `backstage`, `showing`, `animPreview`, `documents[{title, dirty, path}]`, `status`, `perf` (`:89-114`) |
| `ui.pointer` | `{events:[{kind: down\|drag\|up\|move\|doubleclick\|tripleclick\|contextclick, x, y, mods?, pressure?}], mods?}` | slide points |
| `ui.key` | `{key, shift?, alt?, cmd?\|ctrl?}` | also drives a running show; Esc stops the animation preview |
| `ui.text` | `{text}` | |
| `ui.ime` | `{preedit, active?:[s,e]}` \| `{commit}` | |
| `ui.tool.select` | `{tool: select\|text\|textBox\|shape\|pen\|highlighter\|eraser\|<preset>, preset?}` | |
| `ui.move` / `ui.click` / `ui.drag` | `{x, y}`; click `{button?: right, count?: 1-3}`; drag `{toX, toY, steps?}` | window points |
| `ui.set` | `{tab?, pane?, view?: normal\|sorter\|outline\|notesPage, zoom?, dark?, notes?, ribbonCollapsed?, formatTab?}` | answers the UI state |
| `ui.dialog.open` / `ui.dialog.close` | `{id, fields?}` / — | |
| `ui.screenshot` | `{path?}` | base64 PNG when there is no path |
| `ui.render` | `{slide?, scale?: 1, edit?, path?}` | `{path, width, height}` or `{png, width, height, slide}` |
| `ui.resize` / `ui.focus` | `{width, height}` / — | |
| `show.start` / `show.end` | `{from?, custom?, reading?}` / — | |
| `app.open` | `{path}` | runs `file.open` and notes it in Recent |
| `app.save` | `file.save` params | |
| `app.export` | `file.export` params | |
| `app.quit` | `{save?: bool}` | **does not ask** |

**Where the docs disagree with the code:**
- `docs/control-protocol.md@v0.16.0:35` lists **`slide.actions`** as a method, but it is an engine command (`crates/engine/src/cmd/inspect.rs@v0.16.0:15`). As a method it gets `unknown method`.
- The table repeats the `ui.inspect`, `ui.pointer` and `ui.key` rows (`:36-44`).
- The module doc's `show.key` (`control.rs:15`) does not exist.

**Unknown keys:** an unknown key in a command's `params` is **ignored**. The MCP *tools* are strict (`additionalProperties:false`, `unknown argument "…"`; `crates/mcp/src/tools.rs@v0.16.0:327-329`). Checked with deckcraft-cli run --cmd 'slide.new={"title":"x","bogusKey":1}': it succeeded.

## 4. Headless command list

- **How:** MCP tool **`list_commands`** (args `{filter?}`) on `deckcraft-cli mcp`, i.e. `HeadlessList::Tool("list_commands")`. The text content is a pure JSON **array**. The CLI's `commands [FILTER]` prints one line per command; there is **no `--json`** (`--json` is taken as a filter and prints nothing). Checked with deckcraft-cli commands --json.
- **Shape:** `[{"id","label","menu":["File"],"params":"<summary string>","shortcut":"Cmd+N"|null,"enabled":bool,"disabled_reason"?:string}]`. `menu` is already a list, and 310 of the 331 entries carry `disabled_reason` because no deck is open.
- **Count:** **331** engine commands. The 52 UI commands (`view.*`, `app.*`, `show.start`/`end`/`presenter`/`keepCursor`, `animation.preview`, `review.thesaurusPane`) appear only in the running app's `engine.commands`. Checked with deckcraft-cli mcp tools/call list_commands {}.
- **Saved:** `<scratchpad>/cli/deckcraft/commands.json` (raw `list_commands` text), `<scratchpad>/cli/deckcraft/tools.json` (`tools/list` result, 25 tools), `<scratchpad>/cli/deckcraft/commands.txt` (`deckcraft-cli commands`).
- **Prefixes:** format 47, shape 37, slide 22, table 21, file 19, insert 18, text 17, arrange 15, design 14, smartArt 13, edit 12, picture 12, review 12, animation 11, media 9, comment 7, master 6, transition 6, plus others.
- `deckcraft-cli describe COMMAND` prints one command's parameters (checked with deckcraft-cli describe file.export). The `commands.list {filter?}` engine command also exists.

## 5. Document commands (AI-free transfers)

| action | command and params | notes / source |
|---|---|---|
| new | `file.new {theme?: DeckCraft\|Harbor\|Ember\|Meadow\|Nocturne\|Paper\|Coral Reef\|Slate, template?: Briefing\|Lesson\|Pitch\|Field Notes\|Quarterly\|Evening Talk\|…, size?: [w,h] pt, blank?}` → `{document, slides}` | `theme` and `template` together is an error. There is no `name`: the title is "Untitled N"; set it with `file.properties {title}` (`crates/engine/src/cmd/file.rs@v0.16.0:102-128`; checked with deckcraft-cli run --cmd file.templates) |
| open | `file.open {path}` (or method `app.open {path}`) → `{document, slides, missingFonts, damagedMedia, lostSlides}` | Reads `.deckcraft` (a zip of JSON and media) and `.pptx`/`.potx`/`.ppsx` by sniffing. `.txt`/`.md`/`.rtf` open as an **untitled** outline deck. A password-protected file is refused. A damaged file opens as an untitled "(Repaired)" copy. Each open adds a new document (tab) (`file.rs@v0.16.0:151-186`, `:254-287`) |
| save | `file.save {path?, format?: deckcraft\|pptx}`; `file.saveAs {path, format?}`; `file.saveTemplate {path}` | The format comes from the extension: `.pptx`, `.potx`, `.ppsx`, `.pdf`, `.gif`, `.txt`/`.md`, `.rtf`, **anything else → `.deckcraft`**. `.png`/`.jpg` is refused (#1698). The saved path becomes the deck's path (`file.rs@v0.16.0:348-358`, `:455-477`, `:501-520`) |
| export | `file.export {path, format?: png\|jpeg\|pptx\|deckcraft\|outline\|rtf\|pdf\|gif (else by path; potx, ppsx, txt, jpg are also accepted), …}` | The deck keeps its own path. Options are listed below the table (`file.rs@v0.16.0:592-664`) |
| render | `file.render {slide?, scale?, edit?, transparentBackground?}` → base64 PNG | method `ui.render {slide?, scale?, path?}` |
| bytes | `file.openBytes {name, data}`, `file.saveBytes {format?}` → `{data}` | no file on disk |
| import / place | `insert.picture {path\|data, name?, rect?}` | PNG, JPEG, GIF, WebP, BMP, TIFF, SVG. Copied into the deck (`crates/engine/src/cmd/insert/picture.rs@v0.16.0:20-36`, `:67`, `:90-97`) |
| | `insert.audio`, `insert.video {path\|data, name?, rect?}` | wav, mp3, m4a, aac, flac, ogg, opus, aiff, caf, wma, mka / mp4, m4v, mov, webm, mkv, wmv (`main.rs@v0.16.0:117-122`) |
| | `slide.reuse {path\|data, slides?, keepFormatting?, at?}` | slides from another `.pptx`/`.deckcraft`; `slide.reuseList` lists them |
| | `design.browseTheme {path}` | `.thmx`/`.pptx`/`.potx` theme |
| | `slide.fromOutline {text, markdown?}`; `insert.photoAlbum {pictures:[{path\|data}]}`; `font.add {data}` | |
| close | `file.close` | **does not ask** (`file.rs@v0.16.0:688-693`); UI `app.closePresentation` asks when dirty (`crates/ui-egui/src/app/files.rs@v0.16.0:167-177`) |

**`file.export` options:**
- **Images:** `slide?`, `all?`, `scale?: px per pt (2)`, `transparentBackground?` (PNG only). A multi-slide image export writes `<stem>1.png`, `<stem>2.png`… and answers `{files}`.
- **PDF:** `layout?: slides|notes|handouts`, `perPage?: 1|2|3|4|6|9`, `paper?: letter|a4|legal|a3`, `orientation?`, `dpi? (36-600, default 200)`, `slides?: [i]|"1-3,5"`, `includeHidden?`, `textLayer?`, `frame?`.
- **GIF:** `width?: 16-3840|small|medium|large|extraLarge`, `secondsPerSlide?: 0.1-600 (5)`, `loop?`.

**Checked headless:** `file.export` to `.pdf`, `.png` (`all`) and `.pptx` wrote the files, and a second `.pdf` export overwrote the first without a word (deckcraft-cli run). `file.save` without a path answered `{"needsPath":true}`. There is **no** DOCX, XLSX, SVG, video (MP4) or ODP export.

**Proposed adapter:**

| step | call |
|---|---|
| new | `file.new {size:[w,h]}` (+ `file.properties {title: name}`) |
| open | `file.open {path}` |
| export | `file.export {path, format}`; formats `pdf`, `pptx`, `png`, `jpeg`, `gif`, `outline`(txt), `rtf`, `deckcraft` |
| import_or_place | `insert.picture {path}` (pictures); `insert.video`/`insert.audio` by extension; `slide.reuse {path}` for `.pptx`/`.deckcraft` |
| save_as | `file.saveAs {path}` with a `.deckcraft` path |

## 6. Risky actions

- **Quitting:**
  - The method `app.quit` drops unsaved changes and never asks (it does not discard AutoRecover files either, so up to the last autosave, about 1 min by default, may reopen next launch).
  - `app.quit {save:true}` opens a native Save panel for untitled decks.
  - Quit through macOS (`osascript … quit`): the "quit" dialog asks (`control.rs@v0.16.0:367-375`; `body.rs@v0.16.0:288-318`; `crates/engine/src/lib.rs@v0.16.0:386`).
- **Closing or discarding without saving:**
  - `file.close` (no prompt) and `file.revert` (back to the saved state, history cleared; `file.rs@v0.16.0:720-726`).
  - `file.recovery.discard {uid?}` (deletes AutoRecover files).
  - `review.accept {all:true}` and `slide.delete` are ordinary undoable edits. `file.new` and `file.open` add tabs and do not replace anything.
- **Writing over files** (no `overwrite`/`replace` flag anywhere; written atomically through a `.deckcraft.<pid>.<n>.saving` temp file and a rename, `crates/engine/src/io.rs@v0.16.0:33-63`):
  - `file.save {path}`, `file.saveAs`, `file.saveTemplate`, `file.export {path}` (every format, every slide), `app.save`, `app.export`.
  - `ui.screenshot {path}` and `ui.render {path}`: these use plain `std::fs::write` in the app (`main.rs@v0.16.0:134`; `control.rs@v0.16.0:318-323`, `:449-451`).
  - `review.addToDictionary {word}` (appends to `user.dic`), `file.recovery.save`.
  - `file.save` with a `.pdf`/`.gif`/`.txt` path **re-points the deck's path to that file**, and an unknown extension is saved as native zip bytes.
- **Deleting files:** only `file.recovery.discard`. No other command deletes files.
- **Plug-ins, scripts, macros, native code:** **none**. `shape.action {action:"program", path}` only stores a PowerPoint "Run program" action; the show never runs it (`crates/engine/src/cmd/insert/links.rs@v0.16.0:64`; `crates/anim/src/show.rs@v0.16.0:382`). `font.add {data}` loads a font for the session (parsing untrusted font bytes).
- **Reaching outside:**
  - `app.checkUpdates` and the automatic update check at start reach the network (`updates_ui.rs@v0.16.0:31-45`).
  - `app.print` writes a PDF to the temp folder and **opens it in the system PDF viewer**, i.e. launches another app (`files.rs@v0.16.0:259-290`).
  - Clicking a link or URL action in a running show (`ui.click` / `ui.key` during `show.start`) **opens the browser** (`crates/ui-egui/src/show/ui.rs@v0.16.0:255`, `:290`).
  - The Slide Show ribbon's app-page button and the File › Info folder link call `open_url` (UI only).
  - `show.presenter` opens a second window. `media.play` and a show play audio on the speakers (`DECKCRAFT_NO_AUDIO` silences them).
  - No microphone, camera, mail or sharing.
- **Native dialogs that block the channel:**
  - `file.save` / `file.saveAs` **without** `path` push a Save-As picker: the native `rfd` panel blocks the UI thread, so the request ends after 60 s with "outcome unknown" (`files.rs@v0.16.0:450-456`, `:597-601`).
  - The same happens with `app.openDialog`, `app.insertPictureDialog`, `app.insertAudioDialog`, `app.insertVideoDialog`, `app.changePictureDialog`, `app.smartArtPictureDialog`, `app.reuseSlidesDialog`, `app.saveAsDialog` and `app.browseThemeDialog`.
- **Preference changes** (saved to `prefs.json`/`ui.json` on exit unless `DECKCRAFT_NO_PREFS`):
  - `app.preferences` (dialog), `view.gridOptions {spacing, snap, smartGuides}`, `text.autocorrect {…, add, remove}`, `app.qat {add|remove|reset}`, `view.dark`, `ui.set` (`commands.rs@v0.16.0:67-105`; `main.rs@v0.16.0:52-53`, `:97-104`).
  - `show.setup` is stored in the deck, not in the preferences.

## 7. `deckcraft-cli mcp`

- **Usage:** `deckcraft-cli mcp [--connect PORT] [--sample] [--automation-read-root DIR]... [--automation-write-root DIR]...`. An unknown option gives `unknown mcp option` and exit 1. Checked with deckcraft-cli help mcp and mcp --bogus.
- **Headless by default:** an in-process engine with no deck open. `new_presentation` or `open_presentation` comes first, or `--sample`. In headless mode `ui.*`/`app.*` methods fail with "needs the desktop app" (`crates/mcp/src/headless.rs@v0.16.0:149-176`).
- **Roots:** they confine every thread of the process. Read: `open_presentation`, `file.open`, `insert_picture`, `insert.picture`, `picture.change`, `insert.audio`, `insert.video`. Write: `save_presentation`, `export`, `file.save*`, `file.export`, `render_slide {path}` and the `.saving` temp file. A refused path is an ordinary tool error: `automation path rejected: outside the write root …` (`docs/mcp.md@v0.16.0:41-80`).
- **`--connect`:** gives up after 800 ms if it cannot connect, reads replies for up to 90 s, and accepts replies of at most 16 MiB. It never replays a request after an invalid reply (`crates/mcp/src/backend.rs@v0.16.0:11`, `:43-51`; `docs/mcp.md@v0.16.0:10-16`).
- **Tools (25, the same list headless and connected):** `list_commands`, `run_command`, `batch {commands, keepGoing?}`, `new_presentation {blank?, theme?}`, `open_presentation {path}`, `save_presentation {path?}`, `export {path, format?, all, scale, slide, slides, layout, perPage, paper, orientation, dpi, frame, includeHidden, textLayer, width, secondsPerSlide, loop}` (no `transparentBackground`; use `run_command file.export`), `inspect_document`, `inspect_slide {index?}`, `render_slide {slide?, scale?, edit?}`, `add_slide {layout, title, body}`, `go_to_slide`, `add_shape`, `add_text_box`, `set_text`, `insert_picture`, `insert_table`, `insert_chart`, `select`, `pointer`, `select_tool`, `key`, `type_text`, and the connected-only `screenshot` and `call_app {method, params}`. Checked with deckcraft-cli mcp tools/list.
- **Resources:** `resources/list` offers the document and the commands as JSON (`crates/mcp/src/server.rs@v0.16.0:165-170`).
- **`deckcraft-cli app [--port PORT] COMMAND [PARAMS] | --method METHOD [PARAMS]`** sends one request. The default port is 7979 (`apps/deckcraft-cli/src/main.rs@v0.16.0:655-685`).
- **AI-free path without the app:** `deckcraft-cli convert IN OUT` (`.deckcraft`/`.pptx` → `.deckcraft`/`.pptx`/`.pdf`/`.txt`/`.md`/`.png`/`.jpg`/`.gif`), `render`, `run --in FILE --cmd … --save/--export` (checked with deckcraft-cli help convert/run/render).

## 8. Fonts and text

- **Text:**
  - `text.set {id?, text, cell?:[r,c]}` replaces the whole text and keeps the first run's formatting.
  - `text.insert {text}` types at the caret; `\n` starts a new paragraph.
  - `text.edit {id?, at?}`, `text.select`, `text.get {id?}`, `text.find`/`text.replace`; MCP `set_text`/`add_text_box`.
  - `slide.new {layout, title, body}` fills placeholders.
  - `format.*` acts on the selected text or shapes: `format.font {family}`, `format.size {size}`, `format.bold`/`italic`/`underline`, `format.color {color: #RRGGBB|accent1..6|tx1}`, `format.fontDialog {family, size, bold, italic, underline, strike, baseline, caps, spacing}`, `format.align`, `format.paragraph`, `format.lineSpacing`, `format.bullets`, `format.numbering`, `format.autofit {mode}`, `format.columns`, `format.textWarp`, and `format.state` (the effective formatting).
  - Theme fonts: `design.fonts {name}|{major, minor}`.
  - Source: checked with deckcraft-cli commands.
- **Font commands:** there is **no command that lists installed or available families**. `font.used` returns the families in the deck, `font.replace {from, to}`, `font.add {data: base64 TTF/OTF/TTC}` (session only), `font.rescan` → `{faces, families}` (counts only). `design.themes` lists the font schemes (Inter; Classic Merriweather/Open Sans; Geometric Montserrat/Lato; Editorial Playfair Display/Lato; …). Checked with deckcraft-cli run --cmd design.themes.
- **Bundled fonts** (licences in the CLI zip): Inter, Lato, Montserrat, Poppins, Nunito Sans, Open Sans, Roboto, Source Sans 3, Source Serif 4, Merriweather, Playfair Display, Carlito, Caladea, Liberation Sans/Serif/Mono, the Noto Sans scripts, and CJK (Noto Sans CJK SC, BIZ UD, Shippori Mincho, LXGW WenKai, Nanum Gothic).
- **Office font substitutes:** Calibri → Carlito, Cambria → Caladea, Arial/Helvetica → Liberation Sans, Aptos/Segoe → Inter, Century Gothic/Avenir/Futura → Montserrat/Poppins (`crates/fonts/src/fontdb.rs@v0.16.0:32-55`). `file.open` reports `missingFonts`.

## 9. Delivery use

**Deliverables:**
- **Pitch or sales deck as PPTX + PDF.** `file.new {template:"Pitch"}` or `{theme}` → `slide.new {layout, title, body}` × N → `insert.picture {path, rect}` (logos, product shots from PhotoCraft/VectorCraft exports) → `insert.chart {type, categories, series}` → `design.theme`/`design.colors {colors:{accent1…}}` for brand colours → `transition.set`/`animation.add` → `file.export {path:"deck.pptx"}` and `{path:"deck.pdf"}`.
- **Leave-behind handout PDF:** `file.export {path, layout:"handouts", perPage:3, paper:"a4"}`. **Speaker-notes PDF:** `slide.notes {text}` + `{layout:"notes"}`.
- **Social or ad carousel PNGs** (square or 4:5 via `design.slideSize {w,h}` or `file.new {size}`): `file.export {path:"card.png", all:true, scale:2}`; transparent overlays with `transparentBackground:true`.
- **Animated GIF teaser** of a deck (`file.export {path:"teaser.gif", width:"large", secondsPerSlide:2}`).
- **Quarterly or KPI report deck:** `insert.table {rows, cols}` + `table.*`; `insert.chart` + `chart.data`/`chart.options {dataLabels, legend, textColor}`; `insert.smartArt {kind: process|cycle|hierarchy|pyramid|matrix, items}` for roadmaps and org charts.
- **Restyle a client's PPTX:** `file.open` → `design.browseTheme {path: brand.potx}` or `font.replace {from:"Calibri", to:"Inter"}` → `review.spelling`/`review.accessibility` → `file.saveAs {path:".pptx"}`. Also `review.compare {path}` for change lists and `slide.fromOutline {text, markdown:true}` to turn a Markdown brief into slides.
- **Event or kiosk loop:** `show.setup {type:"kiosk", loop:true}` + `transition.set {duration}`, saved as `.ppsx` (opening a `.ppsx` from Finder starts the show).

**Pitfalls for an agent:**
1. Start a deck first. Headless MCP has no document, and most commands are disabled until `new_presentation`/`open_presentation`.
2. Shape ids are per current slide. Use `slide.go {index}` before editing, and `slide.new` inserts *after* the current slide.
3. `format.*` acts on the **selection**. An inserted shape is selected; `edit.select {ids}` selects others.
4. Unknown params are silently ignored (a typo does nothing). Read back with `inspect_slide`/`render_slide`.
5. Never call `file.save`/`file.saveAs` without `path` through the channel: a native panel blocks the app. Never save to `.pdf`: use `file.export`, or the deck's path moves.
6. Exports overwrite silently, and multi-slide PNG names are `<stem>1.png`….
7. Fonts are not listed. PowerPoint fonts render with substitutes, so check `missingFonts`/`font.used`, prefer bundled families, and embed brand fonts with `font.add` (session only).
8. Screenshots inline as base64 can exceed the connected MCP's 16 MiB reply cap. Pass `path`, or use `ui.render`/`render_slide` with a small `scale`.
9. PPTX fidelity is alpha-grade (`ROADMAP.md`: ~55% ready). Always render the exported PPTX's slides to check.
10. Ports: the docs' 7979 clashes with VectorCraft, and the README's 7990 clashes with CraftCrew itself.

## 10. Gaps and uncertainties

- **Not run:** the GUI app was not launched, so the in-app `engine.commands` count (331 + 52 = 383 by reading the code) and the actual quit-dialog behaviour under `osascript quit` are inferred from source, not observed.
- **Update check:** whether the start-up check can be turned off by a preference or env lives in the external `craft-update` crate (`craft-libs` rev `c5a1cbfb`, `Cargo.toml@v0.16.0:65`) and was not read. There is no `DECKCRAFT_*` switch for it in the repo.
- **AutoRecover after `app.quit`:** how much unsaved work survives depends on the last autosave (default every 1 min, minimum 10 s); this was not tested.
- **`.md` output:** `file.export` with an `.md` path writes the plain outline (`slides_to_outline`), not Markdown with headings. This was not verified byte for byte.
- **Packaging:** the Windows/Linux executable names (`deckcraft.exe`, `bin/deckcraft`) come from the packaging scripts, not from unpacked archives.
