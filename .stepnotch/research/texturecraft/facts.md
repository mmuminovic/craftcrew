# TextureCraft: facts for CraftCrew

Sources are `texturecraft/<path>@v0.4.0:<line>` (shallow clone of `storytold/texturecraft` at tag
`v0.4.0`) or "checked with texturecraft-cli 0.4.0 …" (the official macOS CLI zip, run headless on
2026-11-07 with `HOME` and `TMPDIR` set to `<scratchpad>/cli/texturecraft/home`).

## 1. Identity

- 3D texture painting (a Substance-Painter-style app): paint every PBR channel on a mesh, layers
  with masks, filters, generators and smart materials, bake mesh maps (GPU or CPU), path-traced
  Rendering mode, export texture sets with engine presets and the mesh as OBJ/GLB/USD
  (`texturecraft/docs/features.md@v0.4.0:5-115`). About 93% of a texture artist's daily workflow
  self-assessed (`texturecraft/README.md@v0.4.0:193-196`).
- Version `0.4.0` (`texturecraft/Cargo.toml@v0.4.0:8`); release "TextureCraft v0.4.0", published
  2026-11-06T20:22:12Z (GitHub API `releases/tags/v0.4.0`).
- HEAD at the tag: `16e9d21516434a63ac457f49ffd09005f649c02f` (2026-11-06 20:32 +0100), the same
  commit as `TextureCraftBuildCommit` in the installed app's Info.plist (checked with `plutil -p`).
- Installed: `/Applications/TextureCraft.app` 0.4.0 (`CFBundleShortVersionString` 0.4.0).

## 2. CatalogEntry values

| field | value | source |
|---|---|---|
| bundle | `TextureCraft.app` | `texturecraft/packaging/macos/package.sh@v0.4.0:42` |
| `CFBundleIdentifier` | `ai.storyteller.texturecraft` | `texturecraft/packaging/macos/Info.plist.in@v0.4.0:15-16`; installed Info.plist |
| executable | `Contents/MacOS/TextureCraft` (the only file there) | `Info.plist.in@v0.4.0:13-14`; `ls Contents/MacOS` |
| CLI | `texturecraft-cli`, a **separate zip** `texturecraft-cli-0.4.0-macos-universal.zip` with folder `texturecraft-cli-0.4.0-macos-universal/`; **not** in the `.app` (Resources has only docs, licences, icns). Signed as `ai.storyteller.texturecraft-cli` | `package.sh@v0.4.0:44`, `:165-171`; unzip of the release zip (sha256 `9d5a694b…c1d56d`, matches `SHA256SUMS.txt`) |
| control flag | `--control <port>` only. **No env var for the port** (no `TEXTURECRAFT_CONTROL_PORT`), no `--control=PORT` form | `texturecraft/apps/texturecraft/src/main.rs@v0.4.0:60-63`; `git grep` of `env::var` in `apps/`, `crates/` finds only the token, `TEXTURECRAFT_NO_PREFS`, `WGPU_*`, `MATERIALCRAFT*` |
| documented port | `7878`, **the same as PhotoCraft** (`texturecraft/docs/control-protocol.md@v0.4.0:63`, `:125`, `:200`). No built-in default (no `--control`, no channel; `main.rs@v0.4.0:212-214`). Collides with PhotoCraft 7878; free of 7979/7980/7981/9877/9876/7982/7801. CraftCrew needs its own (e.g. 7983, unused in `crates/craft/src`) | — |
| token | **auth-first**: the first request of every connection must be `{"method":"auth","params":{"token":…}}` within 10 s; one attempt; anything else or a wrong token closes the connection. Token = env `TEXTURECRAFT_CONTROL_TOKEN` (16–1024 printable ASCII, trimmed), else a fresh 64-hex token written owner-only (0600, `O_EXCL`) to `$TMPDIR/texturecraft-control-<port>.token`. **No token-file flag/env** (the path is fixed); no `--control-token` flag | `control-protocol.md@v0.4.0:71-86`; `crates/automation/src/security.rs@v0.4.0:15`, `:23`, `:28-38`, `:63-76`; `apps/texturecraft/src/control_server.rs@v0.4.0:33-44`, `:110-121` |
| automation roots | **none on the channel**: the app reads/writes any path the user can. Roots exist only in headless `texturecraft-cli mcp`/`serve` (`--read-root`/`--write-root` = `--automation-read-root`/`--automation-write-root`, flags only, no env); ignored silently with `--bridge` | `control-protocol.md@v0.4.0:143-153`; `apps/texturecraft-cli/src/main.rs@v0.4.0:380-387`, `:395-401` |
| isolated profile | **no config-dir env**. `TEXTURECRAFT_NO_PREFS` (any value): UI layout/settings neither read nor written, kept in `$TMPDIR/texturecraft-noprefs-<pid>.ron`. Settings otherwise in `eframe::storage_dir("TextureCraft")` (`app.ron`, `errors.log`; on macOS presumably `~/Library/Application Support/TextureCraft`). The **data folder** (autosave every 10 min, smart-material `library/`, `templates/`, `export-presets/`, `brushes/`, `layouts/`, `export/`) is `$HOME/Documents/TextureCraft` unless Settings › Folders names an absolute one, so only another `HOME` isolates it (NO_PREFS alone still uses the real `~/Documents/TextureCraft`) | `apps/texturecraft/src/main.rs@v0.4.0:182-185`, `:229-232`; `crates/ui-egui/src/lib.rs@v0.4.0:183-188`, `:417`, `:568-590`; `crates/ui-egui/src/state.rs@v0.4.0:119-134` |
| other isolation | `--empty` (start on an empty material ball instead of the 2048 sample project); `--gpu <name>`/`WGPU_ADAPTER_NAME`, `--power-pref`/`WGPU_POWER_PREF`. With `--control` the start window is skipped | `main.rs@v0.4.0:55`, `:87-99`, `:197-199`; `apps/texturecraft/src/gpu.rs@v0.4.0:22-25` |
| `-cli mcp` → app | `texturecraft-cli mcp --bridge <port>` (also `127.0.0.1:<port>`/`localhost:<port>`), token from `--token`, `TEXTURECRAFT_CONTROL_TOKEN` or the app's token file (which must be a regular file owned by the user, mode without group/other bits). **No** `--connect`/`--attach` → `McpMode::Bridge` | `cli/main.rs@v0.4.0:63`, `:388-401`; `security.rs@v0.4.0:48-61`, `:104-120`; `control-protocol.md@v0.4.0:150-153` |
| quit | **no `app.quit` method**. `ui.menu.invoke {"id":"ui.quit"}` sends a window close; a modified project then shows "Save the changes to … before closing?" (Save / Don't save / Cancel). macOS quit asks the same way (close request → same dialog). Either is safe; neither drops work | `crates/ui-egui/src/control.rs@v0.4.0:75-157` (no quit arm); `menus.rs@v0.4.0:53`, `:149`; `windows.rs@v0.4.0:30-46`, `:93-96` |
| long jobs | **no jobs, no `wait:false`**. `command.run bake.run` bakes synchronously on the UI thread; only the UI's Bake button uses a worker (progress in `ui.inspect.baking`) | `control.rs@v0.4.0:94-101`; `crates/ui-egui/src/lib.rs@v0.4.0:224-229`, `:371-377`; `bake_mode/mod.rs@v0.4.0:206` |
| `ui.screenshot` focus | **no params at all** (no `focus`, no `path`): replies `{width, height, png}` base64 after the next frame | `control.rs@v0.4.0:47-60`; `control-protocol.md@v0.4.0:103` |
| idle connections | **closed after 600 s** without input (socket read timeout, closed without an error line); unauthenticated ones after 10 s → `closes_idle: true` | `control_server.rs@v0.4.0:19-20`, `:78-79`, `:91` |
| limits | 16 connections (17th: `{"id":null,"ok":false,"error":"too many connections"}` then closed); request line ≤ 8 MiB (`request too large`, then closed); reply deadline **120 s** (`timeout`; the request is not cancelled); requests per connection one at a time | `security.rs@v0.4.0:17-19`; `control_server.rs@v0.4.0:55-57`, `:87-90`, `:128` |
| bad lines | bad JSON before `auth` closes; after `auth` gets `bad JSON: …` (`id: null`) and stays open. Unknown method: `unknown method \`x\``, stays open | `control_server.rs@v0.4.0:96-105`; `control.rs@v0.4.0:156` |
| unknown option (app) | **exits 2** (`texturecraft: unknown option \`--x\``); a bad port exits 2 too | `main.rs@v0.4.0:61-62`, `:74`, `:165-171` |
| unknown option (CLI) | exits 2 with usage (checked with `texturecraft-cli mcp --bogus`, `commands --json`) | `cli/main.rs@v0.4.0:103-105`, `:147-150` |
| bind failure | prints `control server failed to bind …` to stderr and runs without channel; token-file failure: `control server disabled: …` | `control_server.rs@v0.4.0:26-31`, `:40-43` |

Mapping onto the existing enums: `token: Some(AuthFirst)` but with `token_env:
Some("TEXTURECRAFT_CONTROL_TOKEN")` and `token_file_env: None` (CraftCrew should generate a token and
set the env for both the app and `texturecraft-cli`); `automation_roots: false`,
`automation_root_env: None`; `profile_env`: none exists (best fit `TEXTURECRAFT_NO_PREFS` plus a
private `HOME`); `mcp: Bridge`; `quit`: closest is `Method`, but via `ui.menu.invoke {id:"ui.quit"}`,
not an `app.quit` method (or `Os`); `jobs: false`; `screenshot_focus: false`; `closes_idle: true`.
`port_env` cannot be filled: a Dock-launched app (`launchctl setenv`) gets no channel.

## 3. Control channel methods (desktop app)

Envelope as the others (`{id, method, params}` → `{id, ok, result|error}`, 127.0.0.1 only), but the
**names differ**: `command.run`/`command.list`, not `engine.execute`/`engine.commands`
(`control-protocol.md@v0.4.0:67-69`, `:92-106`; `control.rs@v0.4.0:75-157`).

| method | params | result |
|---|---|---|
| `auth` | `{token}` | `{"ok":true}`; must be first |
| `ping` | — | `"pong"` |
| `command.run` | `{id, params?}` (programmatic, never a dialog) | the command's JSON |
| `command.list` | `{filter?}` | `[{id, label, menu, shortcut, params, enabled}]` |
| `session.inspect` | — | project, `path`, `modified`, mesh, texture sets, layer stack, tool, camera, display, history (`crates/engine/src/inspect.rs@v0.4.0:164-175`) |
| `ui.inspect` | — | `{state, viewport, fps, uiMs, titleBar, baking, toasts}` |
| `ui.menu.list` | — | `[{menu, submenu, label, id, shortcut, implemented, enabled}]` |
| `ui.menu.invoke` | `{id}` | `null`; like a click: may open a native file dialog or the unsaved prompt |
| `ui.set` | partial UI state: `layout`, `dock`, `prefs` (`language`, `brightness`, `accent`, `system_title_bar`, `data_folder`, `autosave_minutes`, …), `keymap` | `null` |
| `viewport.screenshot` | `{view?: "3d"\|"2d"}` | `{width, height, png}` |
| `ui.screenshot` | — | `{width, height, png}` of the window |
| `ui.resize` | `{width, height}` (points, clamped 640–7680) | `null` |
| `debug.paintTest` | `{from, to, frames?}` | `null` |
| `debug.frames` | — | frame timings |

No `app.quit`, `app.open`, `app.save`, `app.export`, `document.inspect`, `ui.click`, `ui.key`,
`jobs.*`, `window.*`. Unknown keys inside a command's `params` are **ignored** (checked with
`command_run layer.add.fill {"color":"#336699","bogus":1}` → `{"layer":3}`).

## 4. Headless command list

- **`texturecraft-cli commands --json` does not exist** (exit 2, `unknown option \`--json\``);
  plain `commands` prints a 172-line text table (checked with texturecraft-cli 0.4.0).
- JSON: MCP tool **`command_list`** (`{filter?}`), headless: `texturecraft-cli mcp` →
  `initialize`, `notifications/initialized`, `tools/call {"name":"command_list","arguments":{}}`.
  The result's `content[0].text` is a JSON **array** of
  `{"enabled": bool, "id", "label", "menu": [..strings..], "params": "<doc string>", "shortcut": string|null}`
  (all 172 have exactly these 6 keys; 42 have a shortcut; 165 enabled in the default session).
  → `HeadlessList::Tool("command_list")`, already parsed by `headless_commands`.
- **Count: 172 commands** (172 unique ids). Saved: `<scratchpad>/cli/texturecraft/commands.json`;
  `tools/list`: `<scratchpad>/cli/texturecraft/tools.json` (22 tools). Server info
  `{"name":"texturecraft","version":"0.4.0"}`, protocol `2025-06-18`.
- Also `texturecraft-cli serve` (stdin JSON lines, method `command.list`) gives the same list.

## 5. Document commands (through `command.run`)

Formats: project `.tcraft` (single file: mesh, layers, baked maps, images); meshes in: glb, gltf,
fbx, dae, usd/usda/usdc/usdz, abc, obj, ply, stl (`crates/engine/src/file_cmds.rs@v0.4.0:17-56`).

| action | command and params | notes |
|---|---|---|
| new | `project.new {mesh?: material_ball\|sphere\|cube\|rounded_cube\|cylinder\|torus\|plane\|crate\|udim_plane, resolution?: 1024, name?, uvTiles?, template?}`; from a mesh file `file.new {mesh: <path>, resolution?: 2048, name?, uvTiles?, template?}` | both replace the session **without asking** |
| open | `file.open {path}` (`.tcraft` or a mesh file) | replaces the session without asking (`file_cmds.rs@v0.4.0:388-393`, `session.rs@v0.4.0:415-420`) |
| save | `file.save {path?}` (no path: the project's own file, else error `the project has no file yet`); `file.saveAs {path}`; `file.saveCopy {path}` (does not adopt); `.tcraft` appended when missing | `file_cmds.rs@v0.4.0:396-416`, `:355-364` |
| export textures | `file.exportTextures {dir, preset?, ts?: index\|"all", format?: png\|jpg\|tga\|tif\|bmp\|webp\|exr\|hdr, bitDepth?: 8\|16\|32, padding?: none\|dilation\|dilationDefault\|infinite, dilation?, size?, normalFormat?: openGl\|directX, colorSpace?, materialX?: bool}` → `{files, warnings}`; dir created. Presets: `Document channels + Normal + AO` (CLI default), `glTF PBR Metal Roughness`, `Unreal Engine (Packed)`, `Unity HDRP (Mask Map)`, `Unity Standard (Metallic Smoothness)`, `Blender (Principled BSDF)`, `Godot 4 (ORM)`, `OpenPBR (separate maps)`, `Separate maps`, `Mesh maps` (checked with `command_run export.presets`). `export.plan` lists the files first | `file_cmds.rs@v0.4.0:40-48`, `:458-473` |
| export mesh | `file.exportMesh {path, format?: obj\|glb\|usda\|usdc\|usdz}` → `{path, textures?}`: textured GLB, USDZ, OBJ+MTL+maps | `file_cmds.rs@v0.4.0:49-57`, `:526-543` |
| export image | **no command**; a PNG comes from `viewport.screenshot` (channel, base64), headless `viewport_render {width, height, yaw, pitch, samples?}` (MCP) or `texturecraft-cli render <in> <out.png> --size WxH --camera <name> --samples N` | `control-protocol.md@v0.4.0:179`, `:306-307` |
| import/place | `resource.import {path}` (png, jpg, tga, tif, bmp, webp, exr, hdr) → `{name}`, then `layer.add.image {name, channel?, projection?}`, `layer.add.decal {image: <name>, x?, y? …}` or `tool.stencil {image}`; `material.load {path}` (`.tcmat`, `.mcmat`, `.mcraft`); `file.importMaterialX {path: .mtlx}`; `bake.highPoly.add {path}`, `bake.cage.set {path}`; `file.reimportMesh {path?, preserveStrokes?}` | command list |
| close | `file.close {}`: a new untitled material ball, **no question** | `file_cmds.rs@v0.4.0:604-608` |

All of these exist. For CraftCrew's five transfers: new `project.new {name, mesh:"material_ball"}`
(or `file.new {mesh}`), open `file.open {path}`, export `file.exportTextures {dir, preset, format}`
(a folder of maps, not one file) plus `file.exportMesh {path, format: glb|usdz|obj|usda|usdc}`,
import `resource.import {path}` (image resource; a 3D file is `file.new`/`file.reimportMesh`), save
as `file.saveAs {path}` (`.tcraft`). Through MCP `command_run` every `file.*` (except `file.close`,
`file.removeUnused`, path-less `file.reimportMesh`) and any command with `path`/`dir` is refused in
**both** modes; the workspace tools are used instead (`crates/automation/src/workspace.rs@v0.4.0:129-149`;
checked: `command_run file.open` → `… with host paths is disabled for automation`).

## 6. Risky actions

- **Quitting**: `ui.menu.invoke {"id":"ui.quit"}` (asks when modified). No method that quits
  without asking.
- **Dropping unsaved work without a question** (`command.run` bypasses the UI's
  `ask_to_save`, which only guards `ui.menu.invoke` of `ui.newProject`, `file.open`, `file.close`,
  `project.sample`; `menus.rs@v0.4.0:136-141`): `file.close`, `file.open`, `file.new`,
  `project.new`, `project.sample`, `file.reimportMesh` (replaces the mesh; undoable?—not checked).
  `session.inspect.modified` tells whether there is unsaved work.
- **Writing over existing files, no `overwrite` flag, silently** (atomic replace): `file.save`,
  `file.saveAs`, `file.saveCopy`, `file.exportTextures {dir}` (and `materialX: true` `.mtlx`),
  `file.exportMesh {path}` (+ `.mtl`/textures beside it), `material.save {path}`,
  `material.link.saveSource {path}`, `brush.preset.save {path}`; in the data folder:
  `project.template.save {name}` (replaces a user template of that name), `export.preset.save`
  (`rename` replaces). Checked: `project_save a.tcraft` and `textures_export` twice both succeed.
  (`file_cmds.rs@v0.4.0:355-364`; `crates/formats/src/lib.rs@v0.4.0:108-115`;
  `brush_preset_cmds.rs@v0.4.0:55`; `material_lib.rs@v0.4.0:151`; `template_cmds.rs@v0.4.0:242`)
- **Deleting files**: `export.preset.remove {name}` deletes the user preset's JSON
  (`preset_cmds.rs@v0.4.0:99`, `:186-196`). `resource.remove`, `file.removeUnused`,
  `layer.remove`, `bake.highPoly.remove` only change the project.
- **Plug-ins / scripts / native code**: none. **Launching other programs**: `material.link.set`,
  `material.link.preset`, `material.link.cook` and `material.load` of a `.mcraft` run
  `materialcraft-cli run …` (`$MATERIALCRAFT_CLI`, beside the executable, or `PATH`); the UI's
  *Open in MaterialCraft* starts `materialcraft` (`$MATERIALCRAFT`)
  (`crates/engine/src/link_cmds.rs@v0.4.0:207-262`; `control-protocol.md@v0.4.0:284-286`).
- **Reaching outside**: `ui.menu.invoke` of `ui.help.docs`, `ui.help.website`, `ui.help.discord`,
  `ui.help.bug` open the browser (`menus.rs@v0.4.0:167-170`). No network, printing, mail,
  microphone or camera.
- **Preferences**: `ui.set {prefs: …}` (language, theme, `data_folder` — moves autosaves and
  libraries on next start, `autosave_minutes`, `system_title_bar`), `ui.set {keymap}`,
  `ui.set {dock}`; `ui.menu.invoke ui.layout.save`/`ui.layout.load` (file dialog);
  `ui.resetUi`. With `TEXTURECRAFT_NO_PREFS` they are not persisted.
- **Blocking dialogs**: `ui.menu.invoke` of `file.open`, `file.save` (untitled), `file.saveAs`,
  `file.saveCopy`, `resource.import`, `material.load`, `file.importMaterialX`, `ui.layout.*` opens a
  synchronous native `rfd` file dialog on the UI thread, which stalls the channel until a human
  closes it (`windows.rs@v0.4.0:748-800`).

## 7. `texturecraft-cli mcp`

- `mcp [--bridge <port>] [--token <token>] [--read-root <dir>] [--write-root <dir>]`
  (`--automation-read-root`/`--automation-write-root` aliases; `=` form works; one value each, the
  last wins) (`cli/main.rs@v0.4.0:41-44`, `:63`, `:88-99`; checked with `--help`).
- **Headless** (default): in-process session on the material ball (1024); files only below the
  roots as forward-slash relative paths; without roots no file access; `..`/absolute refused
  (checked: `project_save ../escape.tcraft` → `path rejected …`). `viewport_render` works without a
  window (checked: 256×256 PNG).
- **Bridge**: `--bridge <port>` forwards to the app; path tools refused (`… works in headless mode
  only`), `project_save` without path = `ui.menu.invoke file.save` (a dialog when untitled);
  `ui_*` / `viewport_screenshot` only here. A dropped connection is retried once, so a command may
  be sent twice; 150 s per call, replies ≤ 64 MiB (`crates/automation/src/server.rs@v0.4.0:315-357`;
  `bridge.rs@v0.4.0:54-77`; `budgets.rs@v0.4.0:8-16`).
- Tools (22, checked with `tools/list`): `bake`, `bake_mesh_add`, `command_batch` (≤ 256 steps),
  `command_list`, `command_run`, `material_load`, `material_save`, `mesh_export`, `mesh_import`,
  `mesh_reimport`, `paint_stroke`, `project_new`, `project_open`, `project_save`,
  `resource_import`, `session_inspect`, `textures_export`, `ui_inspect`, `ui_menu_invoke`,
  `ui_screenshot`, `viewport_render`, `viewport_screenshot`. Replies ≤ 8 MiB JSON, ≤ 5 MiB per PNG.
- Also `texturecraft-cli serve [--port]` (JSON lines; with `--port` the same `auth`/token rules)
  and one-shot `new`, `run`, `batch`, `bake`, `export`, `render`, `info`
  (`control-protocol.md@v0.4.0:228-257`, `:293-326`).

## 8. Fonts / text

- `text.fonts {}` → `{builtIn: ["Ubuntu Light","Hack"], installed: [{family, styles}]}` (377
  families here; scans `/System/Library/Fonts`, `/Library/Fonts`, `$HOME/Library/Fonts`, ≤ 20 000
  files) (`crates/engine/src/text_cmds.rs@v0.4.0:12`; `crates/formats/src/fonts.rs@v0.4.0:19`,
  `:35-49`; checked with `texturecraft-cli run builtin:cube text.fonts`).
- `resource.text {text, font?, style?, size?: 8..1024, color?, name?}` draws text into an image
  resource → `{name, width, height}` (checked: `Text_HELLO.png`, 445×124); then
  `layer.add.decal {image: "<that name>"}` places it on the surface, or `tool.brush {alpha:
  {image}}` stamps it (`text_cmds.rs@v0.4.0:14-18`). A wrong family errors `no font family …`.

## 9. Delivery use

- **Game/real-time PBR texture sets** for a client asset: `file.new {mesh}` → `bake.run` →
  `material.apply`/`mask.smart.apply`/`effect.add.generator` → `file.exportTextures {preset:
  "Unreal Engine (Packed)" | "Unity HDRP (Mask Map)" | "glTF PBR Metal Roughness" | "Godot 4 (ORM)"}`.
- **Web/AR product model**: textured `file.exportMesh {format: "glb"}` for a web viewer,
  `"usdz"` for Apple Quick Look AR on a product page.
- **Product hero render PNG** (packshot, ad visual, e-commerce tile): `camera.add {name}`,
  `display.set {environment, dof, bloom}`, then `texturecraft-cli render … --camera Hero --samples
  2048` (path traced) or `viewport.screenshot`.
- **Branded merchandise / packaging mock-up**: `resource.import {logo.png}` or `resource.text`
  (slogan in a brand font) → `layer.add.decal` on a mug, bottle, crate → render PNG + GLB.
- **Material swatches / look-dev sheets**: material ball + `material.apply` per material → PNGs.
- **MaterialX hand-off** to a VFX/CGI team: `file.exportTextures {preset: "OpenPBR (separate maps)",
  materialX: true}`.
- **Pitfalls for an agent**: generators and smart materials need baked mesh maps first; `bake.run`
  at 4K over the channel can pass the 120 s deadline and freezes the window meanwhile;
  `ui.screenshot`/`viewport.screenshot` return base64 only (CraftCrew must write the file);
  `paint_stroke`/`tool.stroke` points are viewport pixels (headless 1280×800); resources are
  addressed by the returned `name` (e.g. `Text_HELLO.png`), not the text; export writes one file
  per map and set (`export.plan` predicts names); silent overwrites; unknown params ignored so typos
  pass; `file.open`/`project.new` via `command.run` drop unsaved work; MaterialCraft layers need
  `materialcraft-cli` installed; the app opens the 2048 sample project unless a file or `--empty`
  is given; the port 7878 clash with PhotoCraft.

## 10. Gaps / uncertainties

- The desktop app was not launched: channel behaviour is from source and docs, not observed
  (bridge mode, `ui.quit` with the dialog, screenshots while minimised/hidden — the screenshot
  callback may never fire and hit the 120 s timeout).
- Exact macOS settings path of `eframe::storage_dir("TextureCraft")` inferred, not checked.
- Whether `$TMPDIR` of an app started through LaunchServices (`open`) equals the one CraftCrew's
  CLI sees (both per-user `/var/folders/…` normally); setting `TEXTURECRAFT_CONTROL_TOKEN` avoids
  depending on it, but env reaches the app only when CraftCrew launches the executable directly.
- Whether `command.run file.open` in the app refreshes every GPU/UI cache like the menu path does.
- Whether `file.reimportMesh` and session replacements are undoable (not checked).
- Linux/Windows packages: release has `texturecraft-0.4.0-linux-{x86_64,aarch64,riscv64}.tar.gz`,
  `-windows-{x64,arm64,x86}.msi` and `-portable.zip`, `.dmg`, CLI zip, `SHA256SUMS.txt` (GitHub
  API); whether the tar.gz/zip contain `bin/texturecraft-cli` was not checked.
