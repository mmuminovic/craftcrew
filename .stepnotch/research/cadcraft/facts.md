# CADCraft 0.18.0: facts for CraftCrew

Sources: `cadcraft/<path>@v0.18.0:<line>` = the shallow clone at tag `v0.18.0`
(`<scratchpad>/repos/cadcraft`). "checked with cadcraft-cli …" = the official
`cadcraft-cli-0.18.0-macos-universal.zip` (SHA-256 `323d276a…9a03e3e`, matches `SHA256SUMS.txt`),
run headless with `HOME` and `CADCRAFT_CONFIG_DIR` in `<scratchpad>/cli/cadcraft/home`
on 2026-11-07. The GUI app was not launched; nothing was built.

## 1. Identity

- 2D CAD and drafting with AutoCAD-style commands, aliases and a command line. It reads and
  writes DXF/DWG and runs AutoLISP and `.scr` scripts. Headless MCP `instructions` describe it as
  "a 2D/3D CAD drafting app (an AutoCAD clone)" (checked with cadcraft-cli mcp `initialize`).
- Version `0.18.0` (`cadcraft/Cargo.toml@v0.18.0:7`). Release "CADCraft v0.18.0", tag `v0.18.0`,
  published 2026-11-06T20:21:13Z, not a draft or prerelease (api.github.com releases/tags/v0.18.0).
- Repo `storytold/cadcraft`, HEAD at the tag `32238e83c2c8bf643994132883e94bc96961f649`
  (2026-11-06 20:30 +0100). `cadcraft-cli --version` prints `cadcraft-cli 0.18.0 (32238e83…)`.

## 2. CatalogEntry values

| field | value | source |
|---|---|---|
| bundle | `CADCraft.app` (**all caps "CAD"**, not `Cadcraft`) | `cadcraft/packaging/macos/package.sh@v0.18.0:42` |
| `CFBundleIdentifier` | `ai.storyteller.cadcraft` (lowercase) | `cadcraft/packaging/macos/Info.plist.in@v0.18.0:15-16` |
| executable | `Contents/MacOS/CADCraft` (`CFBundleExecutable` = `CADCraft`) | `Info.plist.in@v0.18.0:13-14`; `package.sh@v0.18.0:119` |
| CLI | `cadcraft-cli` (lowercase) | `package.sh@v0.18.0:173-180` |
| CLI delivery | **separate zip** `cadcraft-cli-<v>-macos-universal.zip` with folder `cadcraft-cli-<v>-macos-universal/` (the binary, licences, OFL font notices). It is not in the `.app` | `package.sh@v0.18.0:5`, `:44`, `:173-180`; release asset list |
| DMG | `cadcraft-<v>-macos-universal.dmg`, volume name `CADCraft` | `package.sh@v0.18.0:43`, `:159` |
| control flag / env | `--control PORT` / `CADCRAFT_CONTROL_PORT`; the flag wins | `cadcraft/apps/cadcraft/src/launch_args.rs@v0.18.0:20-23`; `cadcraft/docs/control-protocol.md@v0.18.0:3-5` |
| default port | **none** built in. The docs and the MCP example use `7979`, the **same as VectorCraft**. Proposal: CraftCrew uses `7983` (free among 7979/7878/7980/7981/9877/9876/7982/7801) | `cadcraft/docs/mcp.md@v0.18.0:12-13`; `--connect` help says "e.g. 127.0.0.1:7979" (checked with cadcraft-cli help mcp) |
| token | **required on every request**, as a top-level `"token"` field. The **app generates it** (256-bit, 64 lowercase hex) and writes it to an owner-only (0600) file `cadcraft-control-<port>.token` in `$XDG_RUNTIME_DIR`, else `$HOME/.cache`, else the temp dir (Windows: `%LOCALAPPDATA%`). **No env sets or names it.** The file is replaced at each start and never deleted (`revoke` is only called in tests) | `control-protocol.md@v0.18.0:12-18`; `cadcraft/crates/mcp/src/control_token.rs@v0.18.0:14-36`, `:61-66`, `:118-128`; `cadcraft/apps/cadcraft/src/control_server.rs@v0.18.0:62-75`; `git grep control_token::` |
| automation roots | **none** on the channel, the app or headless `mcp`. Files are read and written wherever the user can | no `automation`/`root` flag in `launch_args.rs` or `cadcraft-cli help mcp` (checked) |
| isolated profile | `CADCRAFT_CONFIG_DIR`: settings folder (workspace.json, logs, autosave, plotters, LISP `support/`). Empty = no folder (no autosave, **no update check**, no support folder). Default `~/Library/Application Support/CADCraft`. **Not covered:** eframe storage (`app.ron`: Options profile, prefs, autosave prefs, window state) under app id `ai.storyteller.cadcraft`, which only another `HOME` isolates (inferred from eframe, not checked) | `control-protocol.md@v0.18.0:121-129`; `cadcraft/apps/cadcraft/src/env.rs@v0.18.0:11-30`, `:69-73`; `cadcraft/apps/cadcraft/src/main.rs@v0.18.0:132-136`, `:207`, `:239`, `:376-387` |
| other envs (app) | `CADCRAFT_LOCALE`, `CADCRAFT_VSYNC`, `CADCRAFT_WAYLAND`, `CADCRAFT_NO_NATIVE_MENU`, `CADCRAFT_SYSTEM_CURSOR`, `CADCRAFT_FONTALT`, `CADCRAFT_FONTFALLBACK`; `CADCRAFT_SHXPATH` (SHX lookup) | `env.rs@v0.18.0:11-30`; `cadcraft/docs/gaps.md@v0.18.0:83` |
| `mcp` to a running app | `cadcraft-cli mcp --connect HOST:PORT` (**HOST:PORT required**; a bare `7979` is a usage error, exit 2); `--lazy`, `--launch` (macOS `open -a CADCraft --args --control <port>`). No `--bridge`/`--attach`, no env fallback. The token is read from the token file for that port | checked with cadcraft-cli mcp --connect 7979 → "expected HOST:PORT"; `cadcraft/docs/mcp.md@v0.18.0:16-27`; `cadcraft/docs/cli.md@v0.18.0:44-46`; `cadcraft/crates/mcp/src/backend.rs@v0.18.0:76-85`, `:184-186` |
| quit | method `app.quit` **does not ask**: it sets `quit_confirmed` and drops unsaved changes. The UI command `engine.execute {"command":"ui.quit"}` (Cmd+Q) **asks** through the normal close path, as does a macOS quit | `cadcraft/crates/ui-egui/src/control.rs@v0.18.0:220`, `:524-530`; `cadcraft/crates/ui-egui/src/menus.rs@v0.18.0:139`, `:541-544`; `cadcraft/apps/cadcraft/src/main.rs@v0.18.0:108-110`; `cadcraft/crates/ui-egui/src/lib.rs@v0.18.0:700`; `cadcraft/crates/ui-egui/src/closing.rs@v0.18.0:67-80` |
| long jobs | **no** `jobs.list`, no `wait:false`. Requests run on the UI thread; after 60 s the reply is `timeout` with `state: not-run` (cancelled) or `may-have-run` | `control-protocol.md@v0.18.0:32-39` |
| `ui.screenshot` focus | **no `focus` param** (`{path?}` only). It is cancelled when OS focus, size, minimisation or occlusion changes. Without `path` it writes a PNG into a private temp dir that the caller must delete | `control-protocol.md@v0.18.0:63`; `control.rs@v0.18.0:216`, `:474` |
| idle connections | **closed after 10 min** without a byte, silently. A reply write blocked for 30 s also closes | `control_server.rs@v0.18.0:41-52`, `:286-289` |
| limits | 16 connections (the 17th gets `{"ok":false,"error":"too many control connections"}` and is closed), 256 MiB line, 512 MiB buffered in total, 64 queued (`busy: too many queued requests`, `state: not-run`), 60 s reply deadline | `control_server.rs@v0.18.0:41-52`, `:115-120`, `:315` |
| bad input | a non-JSON, non-object, method-less, HTTP or non-UTF-8 line gets one error and the **connection closes**. A missing or wrong token gets `{"id":…, "ok":false, "error":"unauthorized: missing or invalid control token", "state":"not-run"}` (**with `id`**) and the connection closes | `control-protocol.md@v0.18.0:23-25`; `control_server.rs@v0.18.0:295-306` |
| unknown launch option | **usage error, exit 2** (clap), also for a repeated flag, a missing value or a bad port (from the flag or the env). `-psn_…` is dropped. `--control=PORT` works (clap) | `launch_args.rs@v0.18.0:1-6`, `:37-48`, `:87-103` |
| unknown command param | **ignored** (`circle {…, "bogus":1}` succeeded) | checked with cadcraft-cli mcp `execute` |

Desktop launch: `cadcraft [--control PORT] [--sample] [files…]` (`main.rs@v0.18.0:3`).
`control-protocol.md@v0.18.0:5` says "a bare `--control` keeps the variable's port", but the
parser makes a bare `--control` a usage error (`launch_args.rs@v0.18.0:98`). Trust the code.

## 3. Control channel methods

Request `{"id", "method", "params", "token"}` → `{"id", "ok", "result" | "error"}`. Errors are
text. `control.methods` returns `{method, params, description}` for each method
(`control.rs@v0.18.0:196-222`; `control-protocol.md@v0.18.0:44-67`):

| method | params |
|---|---|
| `cmdline.input` | `{text}`: types like a user. Spaces act as Enter; `""` = Enter. A refused line still returns `ok:true` with `error` |
| `cmdline.script` | `{text}` (multi-line, `.scr`-like) |
| `cmdline.key` | `{key: "enter"\|"escape"}` |
| `cmdline.state` | none → `{prompt, running, keywords, accept, buffer, history, historyExpanded}` |
| `engine.execute` (alias `command`) | `{command, params}`; never opens a dialog. `params` missing or null becomes `{}` (`control.rs@v0.18.0:296-301`) |
| `engine.commands` | none → engine catalog plus 59 UI commands (`"ui": true`) (`control.rs@v0.18.0:229-235`; `menus.rs@v0.18.0:79-140`) |
| `drawing.inspect` (alias `document.inspect`) | `{entities?, limit?}` |
| `ui.inspect` | none → `{ui, theme, animations, focus, canvasRect, window, view, cursor, snap, session: {documents: [{index,title,path,dirty,entities,active,revision,blockEditor}], prompt, running, selection, settings}, closePrompt, perf}` (`control.rs@v0.18.0:260-277`; `cadcraft/crates/engine/src/lib.rs@v0.18.0:316-336`) |
| `ui.elements` | `{label?, role?, focused?}` |
| `ui.menu.list` / `ui.menu.invoke` | none / `{command}` (like a click: may open a dialog or the close prompt) |
| `ui.pointer` | `{x, y, space?: world\|screen, button?, action?: click\|move}` |
| `ui.click` / `ui.move` / `ui.drag` | `{x, y, button?, shift?, ctrl?}` / `{x, y}` / `{x, y, to:[x,y], button?}` |
| `ui.key` / `ui.text` | `{key, cmd?, shift?, alt?}` / `{text}` |
| `ui.set` | UiState fields (`theme`, `animations`, `saveFormat`, `saveVersion`, `interfaceLanguage`, palettes…) |
| `ui.resize` / `ui.focus` | `{width, height}` / none |
| `ui.screenshot` | `{path?}` |
| `ui.render` | `{path?, width?, height? (16–8192, default 1600), fit?, window?: [[x0,y0],[x1,y1]], background?: dark\|white\|paper\|#rrggbb, plot_style?}` → `{pngBase64, width, height, bytes, path?}` |
| `app.open` | `{path}` (`"missing path"` without one) → command `open` |
| `app.save` | `{path?}` → `saveas` with a path, else `qsave` (`control.rs@v0.18.0:523`) |
| `app.quit` | none: quits **without** the prompt |
| `control.methods`, `ping` | none (`ping` → `"pong"`) |

## 4. Headless command list

- `cadcraft-cli commands` prints a JSON **array** (there is no `--json` flag: "unexpected argument
  '--json'"; `--compact` gives one line; an optional `[FILTER]`). The MCP tool
  `list_commands {filter?}` returns the same array as text. Both give **457** commands, and the two
  outputs are identical (checked with cadcraft-cli commands and mcp `tools/call list_commands`).
- Entry shape: `{"id","label","menu":[…],"shortcut","aliases":[…],"params": "<doc string>","enabled","interactive"}`.
  275 have `interactive: true` (they can prompt when typed). The headless list has **no `ui.*`
  commands**. The desktop `engine.commands` adds 59 `ui.*` entries (about 516; not checked live).
- Saved: `<scratchpad>/cli/cadcraft/commands.json` (MCP), `commands-cli.json` (CLI) and
  `tools.json` (`tools/list`, 12 tools).
- MCP resources `cadcraft://drawing` and `cadcraft://commands` (checked with `resources/list`).

## 5. Document commands (`engine.execute`; all checked headless unless noted)

| action | id and params | notes |
|---|---|---|
| new | `new {metric?: bool, template?: .dwt/.dxf}` (alias `qnew`); MCP `new_drawing {metric?}` | **imperial by default** (MEASUREINIT); opens a new tab → `{index, title}` |
| open | `open {path}` \| `{data: base64, name}` → `{index, entities, warnings}`; `app.open {path}` | reads DXF, DWG, **SVG/SVGZ** (checked: `.svg` opened as 10 entities); new tab |
| save | `qsave {path?}` (alias `save`) | needs a path the first time |
| save as | `saveas {path, version?: 2000\|2004\|2007\|2010\|2013\|2018, binary?, portableFonts?}` | native `.dxf` (default R2018 ASCII) or `.dwg`; `.dwt` too (`cli help convert`) |
| export | `export {path?, format?: dxf\|dwg\|svg\|png\|pdf}` → `{format, bytes, path}` or base64 `data` | **no JPEG** (refused); PNG is a fixed 2400×1600 of model space; MCP `save {path}` with `.svg`/`.png`/`.pdf` exports and leaves the drawing's name alone |
| PDF / print | `exportpdf {path?, layout?, paper?, landscape?, fit?, scale?, center?, plotArea?, window?, lineweights?, …}` → `{pages, bytes, path}`; `plot {…, device?: "CADCraft PDF"\|"CADCraft PNG"\|"CADCraft SVG"\|plotter}` | **no physical printer**: devices write files; `paper: "A4"` checked |
| multi-sheet | `publish {path?: NAME.pdf, layouts?}` → `NAME-<sheet>.pdf` for each sheet; `pdfbook {path, names?, frameHeight?, unit?}` | not run |
| bytes | `document.bytes {format?: dxf, version?, binary?}` → base64 | no file |
| raster image | `ui.render {path, width, height, background:"white", plot_style:"monochrome.ctb"}` (app), MCP `render {…}` (image block) | best way to get a sized PNG |
| import / place | `import {path\|data, at?, scale?}` (DXF/DWG objects merged); `insert {name, file: DXF/DWG, at, scale?, rotation?, attribs?}` (as a block); `xattach {path, …}` (live xref); `imageattach {path: PNG/JPEG/BMP/TIFF, at?, width?\|scale?, rotation?}` (linked raster; checked); `datalink {handle, path: .csv/.tsv}` (table from CSV) | `attach` handles images only ("other file types are not available yet") |
| close | `close {index?}`, `closeall` | **JSON calls close without asking** (checked: `closeall` dropped a changed drawing); typed or from the menu, they ask (`menus.rs@v0.18.0:346-357`) |

CraftCrew's AI-free transfers: new `new {metric:true}`; open `open {path}`; save as
`saveas {path: x.dxf}` (or `.dwg`); export `exportpdf {path: x.pdf, paper:"A4"}` or
`export {path: x.svg|x.png}`; import `import {path: other.dxf}` or `imageattach {path: x.png}`.

## 6. Risky actions

- **Quitting:** method `app.quit` (drops unsaved work without asking). Use `ui.quit` through
  `engine.execute`, or a macOS quit: both ask. Catalog: like FilmCraft's `Quit::Command`, but
  with the id `ui.quit`. `ui.inspect` → `session.documents[].dirty` and `closePrompt` show the state.
- **Discarding without saving:** `close`, `closeall` (JSON params), `new`/`open` do not touch
  others; `drawingrecovery {action:"discard", path}` removes an autosave file; `bclose {save:false}`,
  `refclose {option:"discard"}`; `-wblock` (erases the objects it writes); `laydel` (deletes layers
  **and their objects**), `laymrg`, `purge`, `erase`.
- **Writing over files (no `overwrite` flag, silent):** `qsave`, `saveas`, `export`, `exportpdf`,
  `plot`, `publish`, `pdfbook`, `document.bytes` (no file), `wblock`, `layout.saveas`,
  `tableexport {path}`, `dataextraction`/`eattext {file}`, `plottermanager {action:save, path}`,
  `stylesmanager {action:save, path}`, `ui.render {path}`, `ui.screenshot {path}`, `aliasedit {file}`
  (not checked). Checked: a second `saveas` onto `a.dxf` replaced it and kept `a.dxf.bak` (ISAVEBAK,
  `cadcraft/crates/engine/src/cmd/file.rs@v0.18.0:620-642`); a second PNG export replaced it without `.bak`.
- **Deleting files:** `drawingrecovery {action:"discard"}`; `plottermanager {action:"delete"}` /
  `stylesmanager {action:"delete"}` (settings files; not checked whether files are removed).
- **Code:** `lisp {code}`, `appload {path\|data}`, `script {path\|data}`, `cmdline.script`, `reinit`;
  LISP `open`/`write-line` read and write any file, `load` loads any `.lsp`
  (`cadcraft/docs/autolisp.md@v0.18.0:8-25`, `:73-74`); startup `acad.lsp`/`acaddoc.lsp` run from
  `<config>/support` (`autolisp.md@v0.18.0:30-42`). No native plug-ins and no shell/startapp builtin.
- **Reaching outside:** `ui.updates.check` (network; a startup update check also runs when a
  settings folder exists, `main.rs@v0.18.0:376-379`); `share` is "not available yet"; `--launch`
  in `mcp` opens the app. No mail, camera or microphone. `xattach`/`imageattach` keep links to outside files.
- **Preferences:** `options {…, reset?}`, `setvar` (profile vars), `ui.set`, `ui.theme`,
  `ui.language`, `ui.saveformat`, `ui.saveversion`, `ui.dock*`, `aliasedit`, `plottermanager`
  (`new/set/delete/load`), `stylesmanager`, `ui.toggle.*`.

## 7. `cadcraft-cli mcp`

- Flags: `--connect <HOST:PORT>`, `--lazy`, `--launch`; Settings `--config-dir`/`CADCRAFT_CONFIG_DIR`,
  `--fontalt`/`CADCRAFT_FONTALT`, `--fontfallback`/`CADCRAFT_FONTFALLBACK`. Unknown args exit 2
  (checked with cadcraft-cli help mcp, `mcp --bogus`). Without `--connect` it is headless (one
  untitled imperial drawing, `Drawing1`). An unreachable `--connect` fails at startup
  ("cannot connect to 127.0.0.1:1: Connection refused").
- Tools, headless (12): `command_line`, `script`, `execute`, `list_commands`, `inspect_drawing`,
  `query_entities`, `render`, `find_text`, `new_drawing`, `open`, `save`, `cancel`. Connected, it
  adds `screenshot` (`ui.screenshot`), `ui_inspect`, `ui_click` (`ui.pointer`)
  (`cadcraft/crates/mcp/src/tools.rs@v0.18.0:11-44`, `:137-141`). Bad arguments → JSON-RPC
  `-32602`; a failed command → `isError: true` (`mcp.md@v0.18.0:57-60`).
- Headless `execute` serves only engine commands: `control.methods` → "unknown command".
- Other subcommands: `info`, `convert IN OUT` (dxf/dwg/dwt/svg/png/pdf), `run [FILE…] --cmd
  'id {json}' --script … --save/--export`, `sample`, `roundtrip`, `perf`. They refuse an OUT
  that is an input unless `--in-place` (`cli.md@v0.18.0:16-21`).

## 8. Fonts and text

- Text: `text {at, text, height?, rotation?, justify?}`, `mtext {at, text, height?, width?, style?,
  attach?, align?, columns?…}` (inline `\fFamily;`), `textedit {handle, text}`,
  `find {find, replace?}`, `table {at, rows, cols, cells?, title?, header?}`, `tablestyle.cellstyle`,
  `mleader`, dimensions. Read back with `texts` / MCP `find_text`.
- Fonts come from a text style: `style {name, font?: family or file, bigFont?, height?,
  widthFactor?, oblique?, current?}`, plus `style.list`, `style.current`. The default `Standard` is
  `"CADCraft Stroke"` (single-stroke) (checked). System `.ttf/.otf/.ttc` are scanned once at start
  (`cadcraft/README.md@v0.18.0:145-170`). SHX fonts are read since 2026-11-03 (`gaps.md@v0.18.0:154`).
- **No font list command** (no `font*` id among 457; `execute fonts` → unknown command).
  **A missing font is accepted silently**: `style {font:"NoSuchFontXYZ"}` succeeded with
  `trueType:false`, and text then draws with FONTALT or the stroke font. Check `trueType` in the
  `style` reply. FONTALT/FONTFALLBACK: `setvar` or env.

## 9. Delivery use (agency / product team)

- **Floor plan / office layout / event or booth plan PDF** (A3/A4, to scale): `line`/`pline`/
  `rectang`, `layer.new`, `dimlinear`, `hatch`, `mtext`; then `pagesetup` + `exportpdf {paper:"A3",
  scale:"1:50"}` or a layout + `mview` + `plot`; `publish` for a sheet set.
- **Packaging dieline / laser-cut or CNC file**: cut and fold lines on separate layers and
  linetypes → `saveas x.dxf` (a cutter's input), `export x.svg` (into VectorCraft/FigCraft), `exportpdf`
  for print approval. Check closed outlines with `shapes`/`loops` (area, perimeter, self-intersections).
- **Dimensioned product technical drawing PNG/PDF** for a spec sheet or a one-pager:
  `ui.render {background:"white", plot_style:"monochrome.ctb", width:3000}` / MCP `render`.
- **Signage, shelf or fixture schedule**: blocks with attributes (`attdef`, `insert {attribs}`),
  `dataextraction {file: x.csv}` / `counttable` / `tableexport {path: x.csv}` → a BOM CSV.
- **DWG for an architect or contractor**: `saveas {path: x.dwg, version: "2013"}`.
- Pitfalls:
  - The **token file** must be read after each app start, per port, from `$HOME/.cache` on macOS;
    an app started with another `HOME`/`XDG_RUNTIME_DIR` writes it elsewhere.
  - `--control 0` would name the file `…-0.token` without reporting the port. Use a fixed port.
  - New drawings are **imperial** unless `metric:true`.
  - Renders default to a **dark background** (colour 7 drawn white), so pass `background:"white"`.
  - `export` PNG is a fixed 2400×1600; use `ui.render`/`plot` for sizes.
  - There is no JPEG.
  - Overwrites are silent.
  - Unknown params and missing fonts are silently accepted.
  - `cmdline.input` returns `ok:true` with `error` for a refused line.
  - Interactive commands typed at the command line wait for prompts. Prefer `engine.execute` JSON.
  - `ui.menu.invoke` may open a dialog that blocks the UI thread.
  - Timeouts with `may-have-run` need `drawing.inspect` before a retry.
  - Connections idle for more than 10 min are closed, so CraftCrew must reconnect (`closes_idle: true`).

## 10. Gaps and uncertainties

- The desktop app was not run. The desktop `engine.commands` count (457 + 59 UI) and the
  live behaviour of `app.quit` and `ui.quit` come from source, not from a run.
- The eframe storage location (`~/Library/Application Support/ai.storyteller.cadcraft`?) is inferred
  from `eframe::storage_dir(APP_ID)`, not checked. CADCRAFT_CONFIG_DIR does not cover it.
- `control-protocol.md` and the parser disagree on whether a bare `--control` works (the code wins: error).
- I did not check whether `plottermanager`/`stylesmanager` `delete` removes files, what
  `aliasedit {file}` writes, or how `publish`/`pdfbook` behave with real output.
- I did not find out how the startup update check can be disabled other than by an empty
  `CADCRAFT_CONFIG_DIR`, which also disables autosave (`craft-update` is an external crate).
- The v0.18.0 notes say "DWG reader and writer run in a child process (E7)". Headless DWG save
  and import worked; how this behaves inside the `.app` was not checked.
- There are no automation roots, so CraftCrew's permission policy must check every `path`/`file`/`dir`
  param itself.
