# MaterialCraft (fact sheet for CraftCrew)

Sources: `materialcraft/<path>@v0.2.0:<line>` is the shallow clone at tag `v0.2.0`
(`scratchpad/repos/materialcraft`, only read). "checked with materialcraft-cli 0.2.0 …" = the
official CLI from the release zip, run headless with `HOME`/`TMPDIR` in
`scratchpad/cli/materialcraft/home` and `MATERIALCRAFT_NO_PREFS=1`. The GUI app was never launched
(it is not installed in `/Applications` either).

## 1. Identity

- Node-based procedural material designer (clean-room take on a Substance-Designer-style workflow):
  build PBR materials from primitives/functions in a graph, preview live in 2D and on a 3D mesh,
  export the maps; native project format is **SBS XML** (`materialcraft/README.md@v0.2.0:17-23`,
  `:109-131`; `materialcraft/docs/atomic-workflow.md@v0.2.0:48-53`).
- Release `v0.2.0`, published 2026-11-06T20:21:54Z, `target_commitish`/HEAD
  `a1bbd4a83f62365d90f085e5f1ad61410f9cf11c` (commit 2026-11-06 20:31 +0100; `api.github.com/repos/storytold/materialcraft/releases/tags/v0.2.0`, read 2026-11-07). Previous: v0.1.2.
- Version `0.2.0` (`materialcraft/Cargo.toml@v0.2.0:38`); `materialcraft-cli --version` →
  `materialcraft-cli 0.2.0 (a1bbd4a 2026-11-06)` (checked with materialcraft-cli 0.2.0 --version).
- Status: "in active development"; the old Rust procedural library was removed in this line — the
  catalog is now 30 main-graph entries (26 primitives + 4 graph items), 85 function ops, 4 FX-Map
  node kinds (`materialcraft/docs/atomic-workflow.md@v0.2.0:36-42`; `materialcraft/README.md@v0.2.0:177-182`;
  `nodes` lists 30, checked with materialcraft-cli 0.2.0 nodes).

## 2. CatalogEntry values

| field | value | source |
|---|---|---|
| bundle | `MaterialCraft.app` | `materialcraft/packaging/macos/package.sh@v0.2.0:42` |
| `CFBundleIdentifier` | `ai.storyteller.materialcraft` (CLI signed as `ai.storyteller.materialcraft-cli`) | `materialcraft/packaging/macos/Info.plist.in@v0.2.0:15-16`; `package.sh@v0.2.0:157` |
| executable | `Contents/MacOS/MaterialCraft` | `Info.plist.in@v0.2.0:13-14`; `package.sh@v0.2.0:102-104` |
| CLI | `materialcraft-cli`, **separate zip** `materialcraft-cli-<v>-macos-universal.zip` with folder `materialcraft-cli-<v>-macos-universal/` (not in the `.app`) | `package.sh@v0.2.0:4-5`, `:44`, `:151-160`; zip unpacked 2026-11-07 (SHA-256 `a852ee3c…9058` matches `SHA256SUMS.txt`) |
| control port flag | `--control <port>` only (space-separated; `--control=PORT` is an unknown option) | `materialcraft/apps/materialcraft/src/main.rs@v0.2.0:44-47`, `:50-51` |
| control port env (`port_env`) | **none** — no `MATERIALCRAFT_CONTROL_PORT` exists (the only `MATERIALCRAFT_*` runtime envs are `CONTROL_TOKEN` and `NO_PREFS`) | `git grep MATERIALCRAFT_` over the tag; `main.rs@v0.2.0:26-55` |
| default port | **none** built in; docs/README use **7878 = PhotoCraft's port (collision)**. Suggest CraftCrew port **7983** (free among 7979/7878/7980/7981/9877/9876/7982/7801; coordinate with other apps being added) | `README.md@v0.2.0:142`, `:164-167`; `main.rs@v0.2.0:28` (`Option<u16>`) |
| token | **AuthFirst**: first request on every connection must be `{"method":"auth","params":{"token":"…"}}`; one attempt, within 10 s; failure, any other first request, or bad JSON before auth closes the connection | `materialcraft/apps/materialcraft/src/control_server.rs@v0.2.0:98-151`; `materialcraft/crates/automation/src/security.rs@v0.2.0:23`; `docs/control-protocol.md@v0.2.0:14-23` |
| token env | `MATERIALCRAFT_CONTROL_TOKEN` (16..1024 printable ASCII), read by app **and** `materialcraft-cli mcp --bridge` | `security.rs@v0.2.0:15`, `:32-39`, `:48-77` |
| token file env | **none**. No `--control-token-file` flag (it would be an unknown option → exit 2). Without the env the app writes a fresh 64-hex token to `$TMPDIR/materialcraft-control-<port>.token` (0600, `O_EXCL`, after bind); the CLI finds it at the same path only if it has the same `TMPDIR`. CraftCrew should set `MATERIALCRAFT_CONTROL_TOKEN` for both | `security.rs@v0.2.0:27-30`, `:63-96`, `:98-127`; checked with materialcraft-cli 0.2.0 mcp --bridge 7983 (error names `$TMPDIR/materialcraft-control-7983.token`) |
| automation roots | **not on the app/channel** (raw `command.run` has full host file access); only `materialcraft-cli mcp`/`serve` headless: `--read-root`/`--write-root` = `--automation-read-root`/`--automation-write-root` (flags only, last one wins, one dir each) | `control.rs@v0.2.0:242-257` (no check); `materialcraft/apps/materialcraft-cli/src/main.rs@v0.2.0:61-67`, `:305-313`; `docs/control-protocol.md@v0.2.0:7-9`, `:22-23` |
| automation root env | none | same |
| profile env | **none**. `MATERIALCRAFT_NO_PREFS=1` (any value) puts the eframe UI state in `$TMPDIR/materialcraft-noprefs-<pid>.ron` instead of the user's; autosave still writes `$HOME/Documents/MaterialCraft/autosave/<package>.sbs` every 5 min while modified, and `file.sendToTextureCraft` writes `$HOME/Documents/TextureCraft/library/` → isolate with a temp `HOME` too | `main.rs@v0.2.0:94-97`; `materialcraft/crates/ui-egui/src/material_craft_app.rs@v0.2.0:179-206`; `materialcraft/crates/ui-egui/src/user_directory.rs@v0.2.0:1-6`; `materialcraft/crates/ui-egui/src/state/prefs.rs@v0.2.0:17-18`, `:38`; `materialcraft/crates/engine/src/material_cmds.rs@v0.2.0:178-197` |
| `mcp` mode | **`--bridge <port>` — a bare number**; `--bridge 127.0.0.1:7983` fails (`is not a valid number`); optional `--token <t>`. No `--connect`/`--attach` (unknown option, exit 1). Roots given with `--bridge` are silently ignored | cli `main.rs@v0.2.0:61`, `:270-280`; checked with materialcraft-cli 0.2.0 mcp --bridge 127.0.0.1:7983 / --connect / --attach |
| quit | **no `app.quit` method**. `ui.menu.invoke {"id":"ui.quit"}` sends a window close; with unsaved changes (`session.inspect` → `package.modified`) the close is cancelled and the in-window Save/Discard/Cancel dialog shows → behaves like `Quit::Method` but via `ui.menu.invoke`. macOS `osascript quit`: unverified (winit fork) — see §10 | `control.rs@v0.2.0:228-341` (method list); `materialcraft/crates/ui-egui/src/menus.rs@v0.2.0:43`, `:149`; `materialcraft/crates/ui-egui/src/unsaved.rs@v0.2.0:3-6`, `:89-98` |
| jobs | **none** (no `jobs.list`, no `wait:false`). Cooking runs on a worker; `ui.inspect.cooking` is a bool; `graph.cook`, `file.export`, `file.exportMaterial` run synchronously | `control.rs@v0.2.0:284-292`; `materialcraft/crates/engine/src/file_cmds.rs@v0.2.0:279-293` |
| `screenshot_focus` | false — `ui.screenshot` takes **no params** (no `path`, no `focus`); returns `{width,height,png(base64)}` after the next frame; sends `RequestPaintWhileHidden` | `control.rs@v0.2.0:56-61`, `:69-87` |
| `closes_idle` | **true**: an authenticated connection is closed after **600 s** without input (read timeout; no error line); an unauthenticated one after 10 s | `control_server.rs@v0.2.0:27-28`, `:101-102`, `:122` |
| limits | 16 connections (17th gets `{"id":null,"ok":false,"error":"too many connections"}` and is closed); request line ≤ 8 MiB (`request too large`, then close); reply deadline **120 s** (`timeout`, request not cancelled); one request at a time per connection; non-UTF-8 line gets an error and (after auth) the connection stays open; bad JSON after auth: error, stays open | `security.rs@v0.2.0:17-19`; `control_server.rs@v0.2.0:76-78`, `:108-136`, `:158` |
| unknown option | app: `materialcraft: unknown option `X``, **exit 2**; a non-`-` arg is a package to open; `--empty` accepted (no-op); `--help`/`--version` | `main.rs@v0.2.0:31-55`, `:75-82` |
| unknown param keys | ignored (`command.run`-level: `graph.seed {"seed":3,"bogus":2}` succeeds) | checked with materialcraft-cli 0.2.0 run sample graph.seed '{"seed":3,"bogus":2}' |
| bind failure | prints `control server failed to bind …` on stderr, app runs without channel; token-file failure disables the channel | `control_server.rs@v0.2.0:32-41`, `:52-63` |

**Shape difference that matters for CraftCrew's generic code:** there is **no `engine.execute`
and no `engine.commands`**. Commands run as `command.run {"id": "<cmd>", "params": {…}}` and are
listed with `command.list {"filter"?}`; an unknown method answers ``unknown method `X` ``
(`control.rs@v0.2.0:242-258`, `:341`). Envelope is the usual `{id, method, params}` →
`{id, ok, result|error}` (`control_server.rs@v0.2.0:90-96`).

Packages (release asset list, 2026-11-07): `materialcraft-0.2.0-macos-universal.dmg`,
`materialcraft-cli-0.2.0-macos-universal.zip`, Linux `x86_64`/`aarch64`/`riscv64` `.tar.gz` (tree
`<base>/bin/{materialcraft,materialcraft-cli}`, `share/`; `materialcraft/packaging/linux/package.sh@v0.2.0:54-55`, `:76-81`),
Windows `x64`/`arm64`/`x86` `.msi` and `-portable.zip` (both contain `materialcraft-cli.exe`;
`materialcraft/packaging/windows/package.ps1@v0.2.0:8`, `materialcraft.wxs@v0.2.0:72`), FreeBSD
x86_64 **and aarch64**, AppImage/deb/rpm/flatpak/pkg.tar.zst, `materialcraft-web-0.2.0.zip`,
`SHA256SUMS.txt` (+ `.asc`, `release-signing-key.asc`).

## 3. Control channel methods (desktop app)

All from `materialcraft/crates/ui-egui/src/control.rs@v0.2.0:5-15`, `:228-341`, plus `auth` in
`control_server.rs@v0.2.0:141-151`.

| method | params | result |
|---|---|---|
| `auth` | `{token}` — first request only | `{ok:true}` |
| `ping` | — | `"pong"` |
| `command.list` | `{filter?}` | `[{id,label,menu:[..]|null,params:"doc string",shortcut,enabled}]` |
| `command.run` | `{id, params?}` — never opens a dialog, never asks about unsaved changes | command result |
| `session.inspect` | — (cooks if dirty) | package (`name,path,modified,warnings,resources`), graphs, open graph nodes/wires, views, history, `material3d`, log |
| `ui.inspect` | — | `state` (whole UI state incl. `prefs`, `windows.unsaved`), `graphView`, `selection`, `subgraph`, `frames`, `comments`, `nodes[{id,rect}]`, `ports[{node,port,label,output,pos}]`, `fps`, `cooking`, `toasts` |
| `ui.menu.list` | — | `[{menu,submenu,label,id,shortcut,implemented,enabled}]` (`menus.rs@v0.2.0:316-328`) |
| `ui.menu.invoke` | `{id}` — like a click; may open a window or a **native file dialog** | `null` |
| `ui.set` | any partial UI state, merged recursively (cannot change `windows.unsaved`) | `null` |
| `ui.input` | `{events:[{type: move|down|up|click|doubleClick|drag|scroll|key|text, …}]}` | `{frames}` |
| `view.screenshot` | `{view?: "3d"|"2d"}` | `{width,height,png}` base64 |
| `ui.screenshot` | — | `{width,height,png}` base64 (full size; the MCP bridge downscales to ≤2048) |
| `ui.resize` | `{width,height}` points, clamped 640..7680 | `null` |

Headless-only methods (on `materialcraft-cli serve` / inside `mcp`, **not** in the app):
`command.batch {steps}` (≤256), `package.open {path}`, `package.save {path?}`,
`bitmap.import {path,name?}`, `outputs.export {dir,format?,pattern?,depth?,size?,graph?}`,
`material.export {path,graph?,size?,values?}`, `render {view?,width?,height?,yaw?,pitch?,scene?,node?,port?,full?,tiling?,hq?,displacement?}`
(`materialcraft/crates/automation/src/rpc.rs@v0.2.0:63-99`; `docs/control-protocol.md@v0.2.0:28-46`).
`serve --port P` is a separate token-protected TCP server around a headless session (`cli main.rs@v0.2.0:282-297`).

## 4. Headless command list

- **MCP tool `command_list`** (args `{filter?}`) → one text content holding a JSON **array** of
  `{id, label, menu: [..] | null, params: "<doc string>", shortcut, enabled}`; **86 commands**.
  Saved: `scratchpad/cli/materialcraft/commands.json`; `tools/list`: `scratchpad/cli/materialcraft/tools.json`
  (checked with materialcraft-cli 0.2.0 mcp --read-root … --write-root …, `tools/call command_list`).
- Same list from **`materialcraft-cli commands [--filter <t>]`** — prints that JSON array already
  (identical, compared); **`commands --json` is an error** (`unknown option `--json``), so for
  `capabilities::headless_list` use `Tool("command_list")` (or `Cli(&["commands"])`).
  `headless_commands()` parses it as is (menu is already a list).
- Headless MCP starts on the **atomic sample** session, not an empty one
  (`materialcraft/crates/automation/src/headless.rs@v0.2.0:43-45`); MCP `instructions` describe the workflow.
- Node library: `library.list` command / `library_list` tool / `materialcraft-cli nodes` (30 defs).

## 5. Document commands (raw channel: `command.run {id, params}`)

One package (session) per app window; a package holds several graphs; output nodes carry a usage.

| action | command and params | notes / source |
|---|---|---|
| new | `file.newPackage {name?}` (replaces the session, **no prompt**) then `file.new {name?, kind?: material|function, template?: empty|pbr|atomics, size?: px pow2 16..8192 (default 1024)}` (adds a graph, opens it) | `file_cmds.rs@v0.2.0:13-23`, `:57-70`; templates `materialcraft/crates/engine/src/samples.rs@v0.2.0:4` (docs list stale names: `docs/control-protocol.md@v0.2.0:72`) |
| open | `file.open {path}` — native `.sbs` (or a `.mcmat`'s source); returns `{name, graphs, path, warnings}`; `path` is **null** when unsupported content requires Save As; **replaces the session without asking** | `file_cmds.rs@v0.2.0:24-32`, `:189-195`; `docs/control-protocol.md@v0.2.0:204` |
| save / save as | `file.save {path?}`, `file.saveAs {path}` (same handler) — native SBS; `.sbs` appended when missing; atomic tmp+rename; **overwrites silently**, no `overwrite` flag; without a path and no package file → error | `file_cmds.rs@v0.2.0:33-34`, `:201-215`; `materialcraft/crates/formats/src/file.rs@v0.2.0:17-26` |
| export (maps) | `file.export {dir, format?: png|jpg|tga|tif|bmp|webp|exr|hdr (default png), pattern? ("$(graph)_$(identifier)"; also `$(usage)`), depth?: 8|16|32, size?: px of larger side (pow2, 16..8192), graph?}` → `{files:[…]}`; writes **one file per connected output node** into `dir` (creates it), overwrites, refuses duplicate names; error when no connected outputs | `file_cmds.rs@v0.2.0:35-43`, `:222-293`; `materialcraft/crates/formats/src/lib.rs@v0.2.0:26-27`; `formats/src/file.rs@v0.2.0:12-15` |
| export (portable material) | `file.exportMaterial {path, graph?, size?, values?{input:value}, inputs?{identifier: image path}}` → `.mcmat` zip (`material.json` + `maps/<usage>.png` + `source.sbs`) | `material_cmds.rs@v0.2.0:25-30`; `docs/control-protocol.md@v0.2.0:168-201` |
| export (preview image) | no render-to-file on the app channel: `view.screenshot {view:"3d"|"2d"}` / `ui.screenshot` return base64 only. Headless: tool `view_render` (≤2048 px) or `materialcraft-cli render <in.sbs> <out.png> --scene sphere --full --hq` (≤4096) | `budgets.rs@v0.2.0:12-14`; CLI `--help` |
| import / place | `file.importBitmap {path, name?}` embeds an image as a resource → `{name, use: graph.node.add {def:"bitmap", params:{resource}}}`; formats PNG, JPEG, TGA, TIFF, BMP, WEBP, EXR, HDR, and **SVG** (sniffed `<svg`, for the `svg` node); max side 8192 px (`materialcraft/crates/image/src/lib.rs@v0.2.0:15`). Also `graph.input.bind {identifier, resource?|path?, linear?}`, `view.3d.loadMesh {path}` (OBJ, glTF, GLB; preview only) | `file_cmds.rs@v0.2.0:44-52`, `:320-327`; `formats/src/image.rs@v0.2.0:7-10`; `formats/src/lib.rs@v0.2.0:28`; `Cargo.toml@v0.2.0:66`; `materialcraft/crates/engine/src/view_cmds.rs@v0.2.0:36`, `:170-171` |
| close | no close-document command; `ui.closeAll` (menu, asks when modified) / `file.newPackage` | `menus.rs@v0.2.0:35`, `:154` |

Headless MCP equivalents (paths **relative** to the roots; absolute/`..`/backslash rejected):
`graph_new`, `package_open`, `package_save {path?}`, `outputs_export`, `material_export`,
`bitmap_import`, `view_render`. Any `command_run` of a `file.*` id other than
`file.new`/`file.newPackage`/`file.newAtomicSample`, or with a `path`/`dir` key, is refused
(`materialcraft/crates/automation/src/workspace.rs@v0.2.0:92-144`). Verified end to end:
`graph_new pbr` → `package_save mat.sbs` (twice, overwrote) → `outputs_export out png` (6 PNGs
`Mat_basecolor/normal/roughness/metallic/height/ambientocclusion.png`) → `material_export mat.mcmat`
→ `view_render` (image) → `package_open` → `bitmap_import` (checked with materialcraft-cli 0.2.0 mcp,
2026-11-07). `file.export`, `file.save`, `view.3d.loadMesh`, `file.sendToTextureCraft` via
`command_run` all refused with "`… with host paths is disabled for automation`".

**Suggested adapter (raw channel):** new `file.newPackage` + `file.new {template:"pbr"}`; open
`file.open {path}`; export `file.export {dir, format, pattern}` (a folder of maps; to hit one name
use `pattern` and a graph with one output); import `file.importBitmap {path}` (+ `graph.node.add`);
save as `file.saveAs {path}` (`.sbs`). All via `command.run`, not `engine.execute`.

## 6. Risky actions (exact ids)

- **Quitting:** `ui.menu.invoke {"id":"ui.quit"}` (asks when modified, in-window dialog). No quit method/command.
- **Dropping unsaved work without asking (via `command.run`):** `file.newPackage`, `file.open`
  (engine commands never ask; only UI paths do: `unsaved.rs@v0.2.0:3-6`); `graph.delete {graph?}`
  (removes a graph; undoable) (`materialcraft/crates/engine/src/graph_cmds.rs@v0.2.0:14`). UI paths
  that ask: `ui.closeAll`, `file.newPackage` from the menu, `ui.quit` (`menus.rs@v0.2.0:154`).
- **Writing over files (no overwrite flag anywhere):** `file.save`/`file.saveAs {path}`,
  `file.export {dir}` (every output), `file.exportMaterial {path}`, `file.sendToTextureCraft`
  (writes `~/Documents/TextureCraft/library/<graph>.mcmat`, outside any chosen folder); headless
  `package_save`, `outputs_export`, `material_export` (replace inside the write root,
  `workspace.rs@v0.2.0:44-63`). Background: autosave into `~/Documents/MaterialCraft/autosave/`.
- **Reading host files:** `file.open`, `file.importBitmap`, `graph.input.bind {path}`,
  `view.3d.loadMesh {path}`, `file.exportMaterial {inputs}`; SBS open also reads linked bitmaps next to the package.
- **Deleting files:** no command deletes files. In-document deletes: `graph.delete`,
  `graph.preset.delete`, `graph.exposed.delete`, `graph.frame.delete`, `graph.comment.delete`,
  `graph.pin.delete`, `edit.delete`.
- **Plug-ins / scripts / native code:** none (no plug-in or script commands in the 86).
  Function graphs/pixel processors are sandboxed engine ops with budgets
  (`docs/atomic-workflow.md@v0.2.0:55-57`).
- **Reaching outside:** `ui.help.discord`, `ui.help.website`, `ui.help.docs`, `ui.help.bug` open
  the browser (`menus.rs@v0.2.0:164-167`); `file.sendToTextureCraft` hands a file to another app's
  library. No network, printing, mail, mic/camera.
- **Dialog that blocks the channel:** `ui.menu.invoke` of `file.open`, `file.save` (no package
  path yet), `file.saveAs`, `file.exportMaterial`, `file.importBitmap` opens a synchronous native
  `rfd` dialog on the UI thread (`materialcraft/crates/ui-egui/src/windows.rs@v0.2.0:520-560`).
- **Preferences:** `ui.set {"prefs": {...}}` (language, theme, uiScale, previewSize,
  `autosaveMinutes`, thumbnails, snapToGrid, showHome, camera) — persisted unless `MATERIALCRAFT_NO_PREFS`
  (`prefs.rs@v0.2.0:6-28`); `ui.preferences` opens the window; `ui.resetLayout`; `view.previewSize`.

## 7. `materialcraft-cli mcp`

- `mcp [--bridge <port>] [--token <t>] [--read-root <dir>] [--write-root <dir>]`
  (`--automation-read-root`/`--automation-write-root` aliases). No `--help` per subcommand
  (`unknown option `--help` for `mcp``). Headless without roots = **no file access**
  (`Filesystem::Denied`); a root that doesn't exist exits 1 (checked with materialcraft-cli 0.2.0).
  Other subcommands (`run`, `batch`, `export`, `render`, `new`, `cook`, `info`) use
  **unrestricted local file access** (`cli main.rs@v0.2.0:120-127`).
- 20 tools (checked with materialcraft-cli 0.2.0 mcp tools/list): headless+bridge `session_inspect`,
  `command_list`, `command_run`, `command_batch` (≤256), `library_list`, `graph_new`, `node_add`,
  `node_connect`, `node_param`; headless-only with paths `package_open`, `package_save`,
  `bitmap_import`, `outputs_export`, `material_export`, `view_render`; bridge-only `view_screenshot`,
  `ui_screenshot`, `ui_inspect`, `ui_menu_invoke`, `ui_input` (headless they return an error
  telling to use `--bridge`).
- **Bridged, no file transfer at all:** `command_run` still applies the `file.*`/path refusal, and
  `package_open`/`package_save {path}`/`outputs_export`/`material_export`/`bitmap_import`/`view_render`
  answer "works in headless mode only"; `package_save` without path → `ui.menu.invoke file.save`
  (`materialcraft/crates/automation/src/server/material_craft_mcp.rs@v0.2.0:97-108`). CraftCrew's own
  transfers must use the raw channel.
- Bridge client: one connection, auth on connect (5 s), 150 s per call, **retries once on a
  transport failure** (a request may run twice if the app dropped mid-call), reply ≤ 64 MiB
  (`materialcraft/crates/automation/src/bridge.rs@v0.2.0:35-75`; `budgets.rs@v0.2.0:17-18`).

## 8. Fonts / text

- Text is a graph node: `graph.node.add {def:"text", params:{text, fontsize (0..1), position [x,y],
  alignment (0 Left,1 Center,2 Right), matrix, background, color_mode}}`, edits with
  `graph.node.param {id, param:"text", value:"…"}`; `\n` = new line (`materialcraft-cli nodes`, def `text`).
- Only a **built-in single-stroke font** (A–Z, a–z, 0–9, punctuation); `fontdata` (font reference)
  → explicit error. **No font list command**; system fonts are used only for UI fallbacks
  (Arabic/CJK) (`docs/atomic-workflow.md@v0.2.0:64-65`; `materialcraft/crates/ui-egui/src/fonts.rs@v0.2.0:1-25`).
- SVG resources render geometry only, no external images/fonts (`docs/atomic-workflow.md@v0.2.0:65`).

## 9. Delivery use

What an agency / product team makes with it through CraftCrew:
- **Tileable PBR texture set** for a game/3D/AR team: PNG 8/16-bit or EXR 32-bit base color,
  normal (OpenGL), roughness, metallic, height, AO — `file.new {template:"pbr", size:2048}` → node
  edits → `file.export {dir, format:"png", depth:16}`; `file.save {path:"x.sbs"}` as the editable source.
- **Material swatch / lookdev render PNG** for a pitch deck or product page: headless
  `materialcraft-cli render x.sbs swatch.png --scene sphere|material_ball --full --hq --size 2048x2048`
  or `view_render`; in the app `view.screenshot {view:"3d"}` (base64).
- **Seamless background pattern** for ads/packaging/web (base color map exported as PNG/JPEG, then
  placed in PhotoCraft/DesignCraft/VectorCraft).
- **Material variants** (color/wear) from exposed inputs: `graph.exposed.set`, `graph.preset.apply`,
  CLI `export … --set wear=0.7`; **`.mcmat`** for TextureCraft (`file.exportMaterial`).
- Product mockup materials (wood/fabric/metal finish) for a 3D product render in another app
  (`view.3d.loadMesh` previews the customer's OBJ/glTF only; it doesn't export renders on it).

Pitfalls for an agent:
- No `engine.execute`; method names differ (`command.run`/`command.list`); `--bridge` takes a bare port.
- Templates are only `empty`, `pbr`, `atomics` in 0.2.0 (old material templates gone); results don't
  match the reference renderer numerically; SBS library nodes in foreign SBS files become placeholders
  (`package.warnings`) (`docs/atomic-workflow.md@v0.2.0:59-68`).
- `file.export` exports only **connected** output nodes, one file each; duplicate identifiers fail.
- Big exports (8K, EXR) run synchronously on the UI thread: the 120 s channel deadline can hit
  (`timeout`, work continues); the whole channel is blocked meanwhile.
- `command.run file.open`/`file.newPackage` silently discard unsaved edits.
- After opening a file with unsupported content `path` is null → `file.save` without path fails; give one.
- Headless MCP starts on the atomic sample (graph 0); `graph_new` adds graph 1 and opens it.
- Normal maps are OpenGL (Y+); 3D preview `normalYFlip` only affects the preview.
- Home screen opens on start (`prefs.showHome`), and `ui.menu.invoke` on file items opens native dialogs.

## 10. Gaps / uncertainties

- **macOS `osascript quit`**: whether the storytold winit fork routes an Apple-Event quit through
  `close_requested` (so the Save/Discard dialog appears) was not verified; GUI never launched.
  `ui.menu.invoke ui.quit` → `ViewportCommand::Close` → the guarded close path is what the code shows.
- eframe's own storage location without `MATERIALCRAFT_NO_PREFS` (likely `~/Library/Application
  Support/MaterialCraft/`) is eframe's default, not stated in the repo.
- Whether a request that hit the 120 s `timeout` still completes later was inferred (the UI thread
  keeps the request; the reply is dropped), not tested.
- `docs/control-protocol.md` is partly stale: template names (`:72`) and the README port 7878; the
  code (`samples.rs@v0.2.0:4`, `main.rs`) wins.
- Linux/Windows behaviour (token file in `%TEMP%`, no Unix permission check on Windows:
  `security.rs@v0.2.0:122-123`) read only, not run.
