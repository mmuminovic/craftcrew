# SolidCraft (fact sheet for CraftCrew)

Sources: `solidcraft/<path>@v0.30.1:<line>` is the shallow clone at tag `v0.30.1`
(`<scratchpad>/repos/solidcraft`). "checked with solidcraft-cli 0.30.1 …" means the CLI inside
`/Applications/SolidCraft.app/Contents/MacOS/solidcraft-cli` was run headless with `HOME`,
`TMPDIR`, `SOLIDCRAFT_SETTINGS_DIR`, `SOLIDCRAFT_RECOVERY_DIR`, `SOLIDCRAFT_CONTROL_DIR` and
`SOLIDCRAFT_CRASH_DIR` in `<scratchpad>/cli/solidcraft/home` (2026-11-07). The GUI was never launched.

## 1. Identity

- **What it is:** an open-source parametric 3D CAD app in Rust: sketches with constraints, a feature
  timeline (extrude, revolve, sweep, loft, fillet, shell, holes, threads, patterns), parameters,
  assemblies with joints and motion studies, sheet metal, STEP/IGES/mesh I/O, and a product render
  workspace (`solidcraft/README.md@v0.30.1:8-11`, `:72-78`; `solidcraft/docs/capabilities.md@v0.30.1:17-73`).
  Status: "early but usable for simple parts" (`solidcraft/docs/capabilities.md@v0.30.1:5`).
- **A community app, not storytold.** Publisher Tangency Labs (`solidcraft/README.md@v0.30.1:126-128`).
  Repo `tangency-labs/solidcraft` (GitHub Organization, not a fork, default branch `main`, homepage
  `https://solidcraft.io`; checked with the GitHub API 2026-11-07). The old URL
  `github.com/bherbruck/solidcraft` answers **301 → tangency-labs/solidcraft** (same repository id
  1409246014); `storytold/solidcraft` is **404** (checked with curl 2026-11-07).
- **Stable release:** `v0.30.1`, published **2026-11-02 17:21:52 UTC**, release *name* `v0.30.1`,
  `prerelease: false`, 49 assets, target `8e2b0cd60d14b4152b12b8f1fdb2bcfdcd8c52f4`
  (GitHub API `releases/latest`, 2026-11-07). `solidcraft/Cargo.toml@v0.30.1:8` (`version = "0.30.1"`).
- **HEAD at the tag:** `8e2b0cd60d14b4152b12b8f1fdb2bcfdcd8c52f4` (2026-11-02 11:11:46 -0500).
- Later tags `v0.40.0-rc.1` (2026-11-03 08:26 UTC) and `v0.40.0-rc.2` (2026-11-03 22:11 UTC) are
  `prerelease: true`, names `SolidCraft v0.40.0-rc.N`; `releases/latest` skips them (GitHub API).
- Installed: `/Applications/SolidCraft.app` 0.30.1 (`CFBundleShortVersionString` 0.30.1).
- Former names: **SolveCraft** up to 0.4 (`solidcraft/docs/compatibility.md@v0.30.1:1-5`);
  `SOLVECRAFT_*` env vars, `.solvecraft` files and a `solvecraft-cli` alias still work
  (`solidcraft/crates/geom/src/env.rs@v0.30.1:1-25`; `solidcraft/docs/compatibility.md@v0.30.1:96-101`).

## 2. CatalogEntry values

| field | value | source |
|---|---|---|
| bundle | `SolidCraft.app` | `/Applications/SolidCraft.app`; `solidcraft/packaging/macos/package.sh@v0.30.1:157-158` |
| `CFBundleIdentifier` | `io.tangencylabs.solidcraft` (was `ai.storyteller.solidcraft`, before 0.8 `ai.storyteller.solvecraft`) | `plutil -p …/Info.plist`; `solidcraft/packaging/macos/package.sh@v0.30.1:29`; `solidcraft/docs/compatibility.md@v0.30.1:132`, `:139-141` |
| executable | `Contents/MacOS/SolidCraft` | Info.plist `CFBundleExecutable`; `package.sh@v0.30.1:158` |
| CLI | `solidcraft-cli` (+ `solvecraft-cli` alias in the zip) | `package.sh@v0.30.1:4-7`, `:255-265` |
| CLI delivery | **inside the .app** (`Contents/MacOS/solidcraft-cli`, signing id `io.tangencylabs.solidcraft.cli`) **and** as `solidcraft-cli-<v>-macos-universal.zip` (folder `solidcraft-cli-0.30.1-macos-universal/` with `solidcraft-cli`, `solvecraft-cli`, licences). Same binary size (233 439 504 B) | `package.sh@v0.30.1:159-161`, `:174`; zip central directory read with curl range 2026-11-07 |
| port flag / env | `--control PORT` / `SOLIDCRAFT_CONTROL_PORT` (falls back to `SOLVECRAFT_CONTROL_PORT`); the flag wins | `solidcraft/apps/solidcraft/src/main.rs@v0.30.1:904`, `:913`; `solidcraft/docs/control-protocol.md@v0.30.1:40-42` |
| default port | **real built-in default 27878**, next free up to 27893 (16 tries), when no flag/env and the pref `agent_control` (default on) | `solidcraft/crates/engine/src/control_auth.rs@v0.30.1:18-21`, `:35-41`; `solidcraft/crates/ui-egui/src/prefs.rs@v0.30.1:1434`; `control-protocol.md@v0.30.1:43-44` |
| documented examples | `7878` in `--connect 127.0.0.1:7878`, `mcp setup --live` (**collides with PhotoCraft 7878**) | `solidcraft/docs/mcp.md@v0.30.1:33-34`, `:198-199`, `:238`; `control-protocol.md@v0.30.1:114` |
| suggested CraftCrew port | `7983` (free of 7979, 7878, 7980, 7981, 9877, 9876, 7982, 7801; not 27878, which a user's own SolidCraft takes by default) | — |
| token | **required on every connection**: random 256-bit hex per launch, or `SOLIDCRAFT_CONTROL_TOKEN` (≥ 32 chars after trim) given to the app; the **first request** of each connection carries a top-level `"token"`, later ones may (sending it every time is fine). A bad/missing token → `{"ok":false,"error":"unauthorized: …"}` **without `id`**, connection closed. Closest to `TokenStyle::EveryRequest`, `token_env = SOLIDCRAFT_CONTROL_TOKEN` (the CLI reads the same env) | `control_auth.rs@v0.30.1:12`, `:121-138`; `solidcraft/apps/solidcraft/src/control_server.rs@v0.30.1:58-61`, `:225-227`, `:603-617`; `control-protocol.md@v0.30.1:70-111` |
| token file | `~/Library/Application Support/SolidCraft/control/<PORT>.token` (0600, dir 0700), plus `<PORT>.pid` and discovery file `control/current.port`; folder moved by `SOLIDCRAFT_CONTROL_DIR`; removed at exit | `control_auth.rs@v0.30.1:58-87`; `control-protocol.md@v0.30.1:53-61`, `:75-89` |
| automation roots | **no launch flags/env**. Per request: any `params.allow_paths: [abs dirs]` (+ `design_folders`) confines that request's file access; without it the channel is unrestricted. `solidcraft-cli mcp` confines by default (`--allow-path DIR`…, `--allow-any-path`) and sends `allow_paths` on every bridged request. So `automation_roots: false`, `automation_root_env: None` | `control-protocol.md@v0.30.1:169-178`; `mcp.md@v0.30.1:86-152` |
| isolated profile | `SOLIDCRAFT_SETTINGS_DIR` (absolute dir, else the app **refuses to start**; holds `app.ron` prefs, `graphics.json`; no SOLVECRAFT fallback) | `main.rs@v0.30.1:730-733`, `:898-901`; `solidcraft/apps/solidcraft/src/startup.rs@v0.30.1:25-42` |
| other isolation env | `SOLIDCRAFT_RECOVERY_DIR` (autosaves), `SOLIDCRAFT_CONTROL_DIR` (tokens), `SOLIDCRAFT_CRASH_DIR`, `SOLIDCRAFT_UPDATE_CHECK=0` (no update checks), `SOLIDCRAFT_MANAGED_BY=<name>` (update window points to that launcher), `SOLIDCRAFT_SAFE_MODE`, `SOLIDCRAFT_RENDERER=cpu`, `SOLIDCRAFT_FONT_DIRS` / `CRAFT_FONTS_DIR`. The data dir `~/Library/Application Support/SolidCraft` (agent-chat work dir, `plugins/`, `ai-apps-connected.json`) follows only `HOME` | `solidcraft/crates/engine/src/recovery.rs@v0.30.1:30`, `:57-66`; `solidcraft/crates/engine/src/crash.rs@v0.30.1:138`; `solidcraft/crates/ui-egui/src/update.rs@v0.30.1:7-9`, `:290`, `:710-714`; `startup.rs@v0.30.1:18-20` |
| MCP to a running app | `solidcraft-cli mcp --connect HOST:PORT` (**HOST required**: a bare port is refused `--connect wants HOST:PORT`); token from `--token T`, else `SOLIDCRAFT_CONTROL_TOKEN`, else the token file. **Without args it auto-bridges** to the app in `current.port`; `--headless` forces headless. Closest to `McpMode::Connect`, but pass `127.0.0.1:<port>` | `solidcraft/apps/solidcraft-cli/src/main.rs@v0.30.1:729-770`; `control_auth.rs@v0.30.1:125-138`; `mcp.md@v0.30.1:18-35` |
| quit | method `app.quit` **asks** about unsaved designs (`{"quitting":false,"asking":true}`); `app.quit {force:true}` quits without asking. `Quit::Method` | `solidcraft/crates/ui-egui/src/control.rs@v0.30.1:1319-1330`; `solidcraft/crates/ui-egui/src/documents.rs@v0.30.1:638-663`; `control-protocol.md@v0.30.1:424` |
| jobs | no `jobs.list` / `wait:false`. Long requests: reply `{"ok":false,"running":true,"error":"timeout: …"}` after 60 s (3600 s `engine.batch`), then `control.pending` (per connection; other requests answer `busy:true` until it lands) and `control.running` (whole app). Renders are async jobs (`render.start/status/export`). `jobs: false` | `control-protocol.md@v0.30.1:118-161`, `:329-331` |
| `ui.screenshot` focus | no `focus` param, and it never raises the window; needs a presented frame (minimised/covered → `hidden:true` + error; use `ui.render`). `screenshot_focus: false` | `control-protocol.md@v0.30.1:405`; `control.rs@v0.30.1:1286-1289` |
| idle connections | before auth closed after **5 s** (blank lines don't extend it); after auth **never** closed. `closes_idle: false` | `control_server.rs@v0.30.1:25-28`; `control-protocol.md@v0.30.1:102-104` |
| limits | 16 connections (17th: `{"ok":false,"error":"too many connections"}`, closed); 16 MiB line (`request too large`, closed); 8 non-JSON lines (`bad JSON: …`, no id) close it; 64 requests/frame; deadline 60 s / 3600 s batch; MCP same 16 MiB | `control_server.rs@v0.30.1:19-21`, `:136-140`, `:692`, `:711`; `control-protocol.md@v0.30.1:118-127` |
| unknown options | app: any unknown argument (also `--control=7983`) is taken as **a file to open**; `--control abc` → no port (falls back to the default 27878 channel). Unknown method → ``unknown method `x` ``. `solidcraft-cli mcp` ignores unknown flags (checked: `mcp --bogus` started) | `main.rs@v0.30.1:910-941`; `control.rs@v0.30.1:1331` |

Other launch flags: `--sample`, `--theme-file PATH`, `--max-file-size SIZE`, `--safe-mode`,
`--crash-log`, `--version`, `--help` (`main.rs@v0.30.1:913-939`). A launch with `--control` or
`SOLIDCRAFT_CONTROL_PORT` keeps the start page hidden, never takes focus, does not reopen last
designs, and **does not edit the user's AI client configs** or start agent chat
(`main.rs@v0.30.1:198-213`, `:1192`, `:1244`; `mcp.md@v0.30.1:201-205`).

## 3. Control channel methods

Envelope: `{"id","method","params","token"?}` → `{"id","ok":true,"result"}` / `{"id","ok":false,"error"}`;
subscribed connections also get `{"event":"design.changed","params":{document_id,revision}}`
(`control-protocol.md@v0.30.1:63-68`, `:271-295`). Dispatch: `control_server.rs@v0.30.1:625-669`,
`control.rs@v0.30.1:601-1331`.

- **Server-level:** `control.pending`, `control.running`, `control.capabilities` (→ `{param_check:["off","warn","strict"]}`), `control.subscribe`.
- **Engine:** `engine.execute {command, params, param_check?, allow_paths?}` (alias `command`; never opens a dialog), `engine.batch {commands ≤10000, rollback?=true, timings?, profile?, coalesce_parameters?}` (refuses `doc.open`, `file.insert_step`, `file.insert_mesh` and tab switches), `engine.script {commands}`, `engine.commands`, `document.inspect {measure?}`, `document.revision`.
- **UI:** `ui.inspect`, `ui.set`, `ui.view {view, animate?}`, `ui.camera`, `ui.start {command, params?}`, `ui.editFeature {feature}`, `ui.click`, `ui.move`, `ui.drag`, `ui.scroll`, `ui.key`, `ui.text`, `ui.menu`, `ui.menuPick`, `ui.selectOther`, `ui.rename`, `ui.selection`, `ui.worldToScreen`, `ui.sketchToScreen`, `ui.triad`, `ui.dialogInput`, `ui.at`, `ui.pick`, `ui.handles {prefix?}`, `ui.browser`, `ui.screenshot {path?}`, `ui.render {path, width?=1280, height?=800, grid?, axes?}`, `ui.confirm {accept?}`, `ui.messages`, `ui.documents {action?: new|switch|close|quit, index?, force?, answer?: save|dont_save|cancel, open_elsewhere?, changed_on_disk?}`, `ui.file {path, insert?}`, `ui.home`, `ui.shortcut`, `ui.help {item?}`, `ui.prefs {…}`, `ui.capture`, `ui.window {action}`, `ui.agent_cursor`, `ui.agent_chat`, `ui.resize`, `ui.workspace {workspace?: design|render}`, `ui.palette`, `ui.blur`, `ui.status_fixture`, `ui.icon_audit`, `app.quit {force?}` (`control-protocol.md@v0.30.1:376-424`, `:587`, `:672`).

## 4. Headless command list

- `solidcraft-cli commands` prints a JSON array (it is JSON already; `--json` is ignored): **570**
  commands, each `{id, label, tab, panel, icon, shortcut, params (one-line doc string), enabled,
  disabled_reason}` (checked with solidcraft-cli 0.30.1 `commands`). Saved:
  `<scratchpad>/cli/solidcraft/commands.json`.
- MCP `tools/call list_commands {filter?}` returns the same 570-entry array as text (checked).
  Typed JSON Schemas per command: `describe_command {id}` / `engine.describe {command}`.
- Largest groups: sketch 126, render 60, view 40, solid 36, component 32, timeline 22, construct 20,
  inspect 19, surface 19, joint 18, file 16 (checked).
- `tools/list` saved as `<scratchpad>/cli/solidcraft/tools.json` (21 tools, `serverInfo`
  `{name:"solidcraft", version:"0.30.1"}`, protocol 2025-06-18).

## 5. Document commands (all via `engine.execute`; checked headless where marked)

| action | command and params | notes |
|---|---|---|
| new | `file.new {name?}` | replaces the active design (in the app: the active tab, no prompt; `ui.documents {action:"new"}` opens a tab) (`solidcraft/crates/engine/src/cmd/file.rs@v0.30.1:117-122`; `solidcraft/crates/ui-egui/src/lib.rs@v0.30.1:1433-1450`) |
| open | `doc.open {path, up?: z\|y, names?, read_only?}` | `.sc`/`.solidcraft`/`.solvecraft`; `.dxf`/`.svg` → new design with an XY sketch; `.step/.stp/.igs/.fcstd/.3dm/.3mf/.stl/.obj/.glb/.gltf` → new design with the file as a component; `.ply/.xyz/.pts` point cloud. In the app it loads off-thread into a tab (max 32 tabs) (`commands.json`; `solidcraft/crates/ui-egui/src/file_load.rs@v0.30.1:375-420`, `:460-467`). Checked: `open` of an STL |
| save | `file.save {path?, format?: container\|json, compression?, cache?, preview?, overwrite?}` | native `.sc`; a `.step`/`.stl`/`.dxf` name is refused ("write it with file.export", checked). `overwrite` only matters for the design's own file changed on disk (`file.rs@v0.30.1:503-531`) |
| save as | `file.save_as {path, …}` | **replaces an existing file silently, keeping `<file>.bak`** (checked: `b.sc` twice → `b.sc.bak`; `solidcraft/crates/io/src/safe_write.rs@v0.30.1:4-14`) |
| export | `file.export {path, format?: stl\|stla\|obj\|step\|3mf\|3mf-tagged\|urdf\|json, bodies?, quality?: standard\|fine\|finest, objects?: body\|component, mesh_prefix?, effort?, velocity?}`; also `file.export_step`, `file.export_stl`, `file.export_3mf`, `file.export_obj` (+ `.mtl`), `file.export_urdf`, `file.save_mesh {path, format?, ascii?, slicer?}` | **overwrites silently, no flag** (checked: STL twice). `png` refused: `unsupported format png (use stl, obj, step, 3mf, urdf or sc)` (checked). IGES export is listed in capabilities but has no id in the command list |
| 2D export | `sketch.export_dxf {sketch?, path?}` (checked), `file.export_view_dxf {camera (required), hidden?: omit\|dashed, path?}`, `sheet.export_dxf {body?, path?, curves?, text?, bend_notes?}`, `sheet.export_bend_table {format?: csv\|json, path?}` | DXF only; no PDF/SVG export |
| images | MCP `screenshot {view?, camera?, path?, width?, height?, source?}`; channel `ui.render {path,width,height}` / `ui.screenshot {path}`; render jobs `render.start {}` → `render.status {job}` → `render.export {job:{session,serial,generation}, path, format?: png\|exr, overwrite?: false}` | `render.export` **refuses an existing file** (`File exists (os error 17)`) unless `overwrite:true` (checked). CLI: `solidcraft-cli snapshot … --out shot.png`, `solidcraft-cli render … --out image.png [--overwrite]` |
| animation | `motion.export_animation {study\|joint\|view, path: .gif or folder of PNGs, samples?, width?, height?, camera?}` | GIF/PNG frames |
| data | `parameters.export {format?: csv\|json, path?}` (checked), `parameters.import {text\|path}`, `motion.export {study, path?: .json\|.csv}`, `timeline.export_script {path?}`, `assembly.bom`, `document.metadata(.set)` | |
| import/place | `file.insert_step {path (STEP/IGES/FCStd/3dm), up?, names?, matrix?}`, `file.insert_mesh {path (3mf/stl/obj/ply/glb/gltf), up?}`, `sketch.insert_svg {path\|text, at?, scale?\|width?\|height?, angle?}` (checked), `sketch.insert_dxf`, `canvas.insert {path\|data (PNG/JPEG), plane?, width?, opacity?}`, `canvas.decal {path\|data, face}`, `pointcloud.insert`, `component.insert_design`, `parts.insert {family, size, length?, at?}` | |

## 6. Risky actions

- **Quitting:** `app.quit {force:true}` (no prompt); `ui.documents {action:"quit"}`; `ui.window {action:"close"}` (asks). `app.quit` without `force` asks.
- **Discarding without saving:** `ui.documents {action:"close", force:true}`, `ui.documents {answer:"dont_save"}` ("Don't Save" keeps no recovery copy, `documents.rs@v0.30.1:660`); `file.new` (replaces the active design); `sketch.cancel`; `edit.restore_checkpoint`; `doc.recover {discard:true}`.
- **Writing over files:** `file.save_as` (keeps `.bak`), `file.save {path}`, `file.save {overwrite:true}`, every `file.export*`, `file.save_mesh`, `sketch.export_dxf`, `file.export_view_dxf`, `sheet.export_dxf`, `sheet.export_bend_table`, `parameters.export`, `motion.export`, `motion.export_animation`, `timeline.export_script`, `settings.profile.export`, `ui.render {path}`, `ui.screenshot {path}`. Refuse an existing file unless asked: `render.export {overwrite:true}`, `library.export {overwrite:true}`, CLI `render --overwrite`.
- **Deleting files:** `doc.recovery_discard {id|all:true}`, `doc.recover {discard:true}`, `diagnostics.crash_reports.clear`, `settings.profile.delete` (a preference entry).
- **Plug-ins / scripts / native code:** no plug-in runs in 0.30.1 (Preferences › Plugins only lists `{data}/plugins/<id>/plugin.json`; `solidcraft/crates/ui-egui/src/plugins.rs@v0.30.1:1-6`); `engine.script` runs command lists only. `diagnostics.crash_test {mode:"abort"}` ends the app (only with `SOLIDCRAFT_CRASH_TEST`).
- **Reaching outside:** `file.open_in_easyprint {consent:true}` **uploads the model to Printables**; `file.send_to_slicer` and `file.save_mesh {slicer}` **launch another program** (`file.slicers` lists them); `ui.agent_chat` (starts ACP agents such as `claude`/`codex`, or calls an OpenAI/Anthropic-compatible endpoint; keys in the system keychain; `docs/agent-chat.md@v0.30.1:3-11`); `ui.help {item:"updates"}` (GitHub request), `ui.help {item:"report"}` (opens a GitHub issue draft); `ui.prefs {nav_bridge_enabled:true}` opens a local port 8765; `ui.prefs {theme_follow|theme_import}` reads files.
- **Preferences:** `ui.prefs {…}` (incl. `agent_control`, `connect_ai_apps`, `check_updates`, `graphics_adapter`, `button:"defaults"`), `ui.shortcut`, `settings.profile.save|apply|import|rename|delete`, `view.layout`.
- **Even with `--control`:** at the 2nd frame the macOS app symlinks `solidcraft-cli` into `/opt/homebrew/bin` or `/usr/local/bin` when writable (`main.rs@v0.30.1:206-208`; `solidcraft/crates/ui-egui/src/cli_link.rs@v0.30.1:1-3`, `:46`). Without `--control` it also adds a `solidcraft` server to installed MCP clients (`~/.claude.json`, Codex, Cursor…; `solidcraft/crates/ui-egui/src/ai_connect.rs@v0.30.1:1-5`; `mcp.md@v0.30.1:201-205`).

## 7. `solidcraft-cli mcp`

- Flags: `[--headless] [--in design.sc|script.json] [--connect 127.0.0.1:PORT [--token T]]
  [--allow-path DIR]... [--allow-any-path] [--param-check off|warn|strict] [--render-gpu]`;
  `mcp setup|install [--dry-run] [--client …] [--live]` edits client configs (checked with
  `solidcraft-cli --help`). `--connect` + `--in` is an error; `--render-gpu` + `--connect` too
  (`apps/solidcraft-cli/src/main.rs@v0.30.1:703-731`).
- Headless by default only when no app is found: without `--headless` it bridges to the app named
  in `control/current.port`, and an `Auto` backend may switch to an app started later
  (`main.rs@v0.30.1:752-767`). **CraftCrew must pass `--headless`** (or set `SOLIDCRAFT_CONTROL_DIR`
  to an empty temp dir) so a headless session never lands in the user's open app.
- File scope: design folders under home (not hidden), the recovery folder, a private scratch
  `solidcraft-mcp-*` in TMPDIR, `--allow-path` dirs; `/tmp` outside them is refused (checked:
  `/tmp/outside.stl: outside the folders this agent may use …`).
- Bridged: starts even with no app (tools answer `no SolidCraft app is listening at HOST:PORT`);
  long calls poll `control.pending` up to 240 s more (a call can block ~300 s; client timeout ≥330 s)
  (`mcp.md@v0.30.1:53-61`, `:378-403`).
- Tools (21, same headless and bridged): `list_commands`, `describe_command`, `execute`, `batch`,
  `inspect_design`, `measure`, `body_topology`, `set_parameter`, `check_parameters`, `screenshot`,
  `compare_picture`, `export`, `crash_reports`, `running`, `pending`, `undo`, `redo`, `new_design`,
  `open`, `save`, `skill_reference` (checked with `tools/list`; `mcp.md@v0.30.1:288-331`).
  Resources `solidcraft://design`, `solidcraft://commands`. `execute`/`batch` take `expect
  {volume_mm3, tol, bodies, bbox}` to verify a stage (`mcp.md@v0.30.1:297-315`).
- The `initialize` instructions tell agents to call `skill_reference {"skill":"solidcraft-modeling"}`
  first, build in few `batch` calls with `verbose:false`, and verify with `measure` (checked).
- Other headless CLI: `run <script|design> --out FILE`, `eval`, `exec <command> [json]`,
  `snapshot`, `render`, `script`, `commands`, `crashes` (checked with `--help`).

## 8. Fonts and text

- `sketch.text {text|text_expression, at:[x,y], height?=5, angle?, font?, bold?, italic?, align?,
  letter_spacing?, line_spacing?, path?, reverse?}`, edited with `sketch.edit_text {link, …}`; the
  text becomes sketch curves to extrude/cut (`commands.json`).
- `font`: an installed family or full name, or a `.ttf/.otf` path; default built-in **Liberation
  Sans**; search = system and user font folders plus `SOLIDCRAFT_FONT_DIRS`
  (`solidcraft/crates/sketch/src/fonts.rs@v0.30.1:1-14`). Checked: `"Helvetica"` works, an unknown
  family fails `unknown font `NoSuchFont123`: not an installed font family, and not a .ttf/.otf file path`.
- **No font-list command**: `installed_families()` feeds only the UI picker
  (`solidcraft/crates/ui-egui/src/sketch_text.rs@v0.30.1:616`). Interface font: `ui.prefs {ui_font}`.

## 9. Delivery use (agency / product team)

- **Product hero render PNG** (packshot, e-commerce): `appearance.assign {bodies, color}` /
  `material.assign`, `render.camera.set`, `render.start` → poll `render.status {job}` →
  `render.export {job, path, overwrite?}` (checked); quick look: MCP `screenshot` or `ui.render`.
- **3D-print / prototype files** (STL, 3MF for slicers): `file.export {path, quality:"fine"}`,
  `file.save_mesh`. **Manufacturing hand-off STEP** (to a CNC/injection shop): `file.export_step`.
- **Laser-cut / sheet-metal flat pattern DXF + bend table CSV**: `sheet.export_dxf`,
  `sheet.export_bend_table`. **2D outline drawing DXF** of the current view: `file.export_view_dxf`.
- **Branded part**: logo SVG → `sketch.insert_svg` → `solid.extrude {operation:"cut"}`; engraved
  label `sketch.text`. Enclosure/packaging mock-up from parameters (`set_parameter`,
  `check_parameters`), **mechanism animation GIF** (`motion.export_animation`), **BOM**
  (`assembly.bom` JSON), parameter table CSV (`parameters.export`), URDF for robotics.
- Not possible: PDF, SVG, PPTX, glTF/USDZ export, technical drawings with dimensions.
- **Agent pitfalls:** camera angles are **radians** but `solid.move` angles degrees; bare sketch
  numbers are in the design's units; picks are world points that snap to the nearest edge/face, so
  a wrong point silently picks a neighbour; `ok:true` proves nothing (verify volume/bbox with
  `measure` or `expect`); render jobs are async and `render.export` needs the full `job` triple;
  `engine.batch` refuses `doc.open`/inserts (send alone); a 60 s timeout is not a failure (ask
  `control.pending`, never resend); the connection is `busy` meanwhile; exports overwrite silently;
  the first request must arrive within 5 s of connecting.

## 10. Gaps and uncertainties

- The app was not launched: channel behaviour (asking `app.quit`, `file.new` replacing the active tab
  without a prompt, the 5 s token window, `--control=PORT` taken as a file) is from source, not run.
- Bridged MCP tools were not exercised (no running app); the tool list is the headless one, which
  the docs say is the same.
- **Release feed facts for a checker:** query `https://api.github.com/repos/tangency-labs/solidcraft/releases/latest`
  (the app's own `LATEST_API`, `update.rs@v0.30.1:31-40`), not `storytold/...` (404). Release
  pages/assets may name either owner (`bherbruck/solidcraft` redirects; `RELEASE_PREFIXES`,
  `update.rs@v0.30.1:37-40`; `docs/releasing.md@v0.30.1:21`, `:228`, `:382` still say bherbruck).
  Stable release names are `v<v>` (no `SolidCraft ` prefix); rc names have it. Releases are drafts
  first, the tag is created on publish (`docs/releasing.md@v0.30.1:3-7`, `:105-113`).
- **Assets of v0.30.1 (49):** `SHA256SUMS.txt` (48 lines, includes the macOS DMG and CLI zip;
  **no `SHA256SUMS.txt.minisig`**); `solidcraft-0.30.1-macos-universal.dmg` and the **unversioned
  copy** `solidcraft-macos-universal.dmg` (same SHA-256 `dcf56b80…`); `solidcraft-cli-0.30.1-macos-universal.zip`
  (no unversioned CLI zip); Linux `x86_64`/`aarch64` `.tar.gz` (`solidcraft-<v>-linux-<arch>/bin/{solidcraft,solidcraft-cli}`,
  `share/`; `packaging/linux/package.sh@v0.30.1:42`, `:91-96`), AppImage(+zsync), deb, rpm, flatpak,
  snap, pkg.tar.zst, each also unversioned; **no Linux riscv64**; Windows `x64`/`x86`/`arm64` `.msi`
  and `-portable.zip` (each also unversioned) + `SolidCraft-0.30.1-windows-x64.exe`; FreeBSD x86_64
  tar.gz; `solidcraft-web-0.30.1.zip`; legacy `solvecraft-0.30.1-linux-*.AppImage.zsync`. v0.26.x had
  45 assets. A checker matching exact versioned names works; the in-app updater uses the unversioned
  DMG (`update.rs@v0.30.1:467`).
- **Signing:** app and CLI signed `Developer ID Application: Brennen Herbruck (G5QA5U5X2S)`, team
  **G5QA5U5X2S**, hardened runtime, notarized (`spctl`: accepted, Notarized Developer ID;
  `codesign -dvv` 2026-11-07). Entitlement `disable-library-validation` for 3Dconnexion
  (`docs/releasing.md@v0.30.1:283-303`). Windows builds unsigned (`docs/downloads.md@v0.30.1:19-28`).
- ArtCraft Launcher hook: the app treats itself as launcher-managed if `SOLIDCRAFT_MANAGED_BY` is set
  or `~/Library/Application Support/ArtCraft Launcher/installed.json` lists `solidcraft`
  (`update.rs@v0.30.1:284-300`, `:336-342`). Not verified what that file must contain.
- Homebrew cask `tangency-labs/tap/solidcraft` exists for macOS (`docs/releasing.md@v0.30.1:346-355`).
- Release cadence is fast (0.26.0 → 0.30.1 in 5 days); command ids may move between versions.
