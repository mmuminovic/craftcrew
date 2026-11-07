# PdfCraft (formerly PrintCraft): facts for CraftCrew

Sources: `pdfcraft/<path>@v0.19.0:<line>` is the shallow clone at tag `v0.19.0`
(`<scratchpad>/repos/pdfcraft`). "checked with …" means the official `pdfcraft-cli` 0.19.0 from the
release zip, run headless with `HOME=<scratchpad>/cli/pdfcraft/home`. The GUI app was not launched,
and it is not installed (`/Applications/PdfCraft.app` does not exist, checked 2026-11-07).

**In short: PdfCraft does not fit CraftCrew's current model.** Its channel takes a **control file,
not a port**. It uses **JSON-RPC 2.0** framing. It has **no `engine.execute`**: commands run by id
only, with no parameters. Its MCP server is **headless only**. Details follow.

## 1. Identity

- "The PDF workbench; an open-source, modern PDF reader and editor, built in pure Rust": read,
  organize, combine, split, secure, comment, fill/author forms, redact, sign, OCR, export
  (`pdfcraft/README.md@v0.19.0:18-20`). Platforms: macOS, Windows, Linux, FreeBSD and the web.
- Release `v0.19.0` "PdfCraft v0.19.0", published 2026-11-06T20:21:58Z. The tag commit is
  `8c572792d6760bdc903d6f9a032e3e38e8f71cb8` (2026-11-06 20:37:44 +0100, `git log -1` in the clone; the release
  JSON's `target_commitish` is the same, from `api.github.com/repos/storytold/pdfcraft/releases/tags/v0.19.0`).
  Workspace version `0.19.0` (`pdfcraft/Cargo.toml@v0.19.0:8`).
- Renamed from PrintCraft on 2026-10-07: repo, crates and binaries became `pdfcraft*` and the bundle
  id became `ai.storyteller.pdfcraft`. On first launch the app moves the old PrintCraft settings and
  recovery folders (`pdfcraft/ROADMAP.md@v0.19.0:703`; `pdfcraft/apps/pdfcraft/src/main.rs@v0.19.0:86-89`,
  `:111-137`).

## 2. CatalogEntry values

| field | value | source |
|---|---|---|
| bundle | `PdfCraft.app` | `pdfcraft/packaging/macos/package.sh@v0.19.0:42`, `:154` |
| `CFBundleIdentifier` | `ai.storyteller.pdfcraft` | `pdfcraft/packaging/macos/Info.plist.in@v0.19.0:15-16` |
| executable | `PdfCraft` (`Contents/MacOS/PdfCraft`) | `Info.plist.in@v0.19.0:13-14`; `package.sh@v0.19.0:119` |
| CLI | `pdfcraft-cli`, a **separate zip** `pdfcraft-cli-<v>-macos-universal.zip` holding the folder `pdfcraft-cli-<v>-macos-universal/` (`pdfcraft-cli`, README, licences). It is not in the `.app` | `package.sh@v0.19.0:5`, `:44`, `:203-207`; checked by unzipping the 0.19.0 zip (SHA-256 `633d78de…3262` matches `SHA256SUMS.txt`) |
| control flag | **`--control <file>`** (not a port). The app binds `127.0.0.1:0` (a **random port**) and writes `{"port","token","pid"}` to `<file>` with mode 600, through a temp file and a rename. If it can't, **the app doesn't start**. `--control=<file>` is not understood: it becomes an unknown view option | `pdfcraft/apps/pdfcraft/src/main.rs@v0.19.0:19-22`, `:72`, `:434-437`, `:495-561`; `pdfcraft/apps/pdfcraft/src/startup.rs@v0.19.0:34`, `:42-45`; `pdfcraft/crates/ui-egui/src/control/transport.rs@v0.19.0:151-153` |
| port env | **none** (no `PDFCRAFT_CONTROL_PORT`; the repo has no `*_CONTROL_*` env at all) | `git grep -ohE 'PDFCRAFT_[A-Z_]+'` over the repo |
| default / documented port | **none**. The port is random on every launch, so it never collides with 7979/7878/7980/7981/9877/9876/7982/7801. CraftCrew must read the port from the control file instead of choosing one | `transport.rs@v0.19.0:151` |
| token | **auth-first**. The first request on each connection must be `{"method":"auth","params":{"token":…}}`. Anything else gets error `-32001` and the connection closes. The token is 128 random bits as hex, made fresh on every launch, and lives **only in the control file**: there is no token env and no token-file flag (the control file is both). This is not PhotoCraft's `--control-token-file`, since the app chooses the token | `transport.rs@v0.19.0:124-131`, `:216-230`, `:305-312`; `pdfcraft/README.md@v0.19.0:332-334` |
| automation roots | **not on the channel**: the desktop app is not confined. Only headless `pdfcraft-cli mcp --automation-read-root DIR --automation-write-root DIR` takes them (flags only, each once, `=` form OK; a missing folder stops the server), plus `--root DIR` | `pdfcraft/docs/mcp.md@v0.19.0:58-107`; `pdfcraft/apps/pdfcraft-cli/src/automation_args.rs@v0.19.0:20-46` |
| isolated profile env | **none**. macOS: settings via `eframe::storage_dir("PdfCraft")`; recovery `$HOME/Library/Application Support/PdfCraft/Recovery`, also `Dictionary/` and `logs/`. Only another `HOME` isolates it. Linux/FreeBSD: `XDG_CONFIG_HOME/pdfcraft/app.ron`, `XDG_DATA_HOME/pdfcraft/{recovery,logs}`. Portable: `portable.txt` or `PdfCraft.portable` beside the executable gives `PdfCraftData/` | `main.rs@v0.19.0:89-109`; `pdfcraft/crates/ui-egui/src/persist/recovery.rs@v0.19.0:166-181`, `:193-200`; `pdfcraft/crates/ui-egui/src/platform/portable.rs@v0.19.0:1-16`; `pdfcraft/docs/development.md@v0.19.0:73-78`, `:129-149` |
| other isolation env | `PDFCRAFT_SYSTEM_FONTS=0` (no installed-font fallback, display only); `PDFCRAFT_RENDERER=gl\|wgpu`; `PDFCRAFT_MODELS` (OCR models dir); `PDFCRAFT_TESSERACT` (tesseract path); `RUST_LOG` | `development.md@v0.19.0:141-160`; `pdfcraft/crates/ocr/src/ocrs.rs@v0.19.0:59-68`; `pdfcraft/crates/engine/src/ocr.rs@v0.19.0:500` |
| `<app>-cli mcp` reaches app | **it can't**. "`pdfcraft-cli mcp` always runs the session in its own process (there is no flag to connect it to a running app)". `--connect` is refused (`mcp: unknown option --connect`, exit 1). The running app is driven only by `pdfcraft-cli ui --control FILE <method> [k=v…] [--out shot.png]`, one request per process | `docs/mcp.md@v0.19.0:106-107`; `pdfcraft/apps/pdfcraft-cli/src/main.rs@v0.19.0:95-96`; `pdfcraft/apps/pdfcraft-cli/src/options.rs@v0.19.0:122-126`; checked with pdfcraft-cli mcp --connect 7990 |
| quit | the method is **`ui.quit {}`** (there is no `app.quit`). It **asks**: with unsaved edits or typing it opens the Save / Don't save / Cancel prompt and returns `{"quitting":false,"needs_confirmation":true}`. It has no discard parameter. macOS quit (`osascript … quit`, Apple event Quit) becomes a viewport Close, which `guard_quit` cancels and turns into the same prompt. ⌘Q asks too | `pdfcraft/crates/ui-egui/src/control/requests.rs@v0.19.0:51-58`; `pdfcraft/crates/ui-egui/src/editing/close.rs@v0.19.0:138-185`; `pdfcraft/apps/pdfcraft/src/apple_events.rs@v0.19.0:40-41`; `pdfcraft/crates/ui-egui/src/app.rs@v0.19.0:568`; `README.md@v0.19.0:358` |
| long jobs | **none**: no `jobs.*` and no `wait:false`. `ui.state` has `progress {label, fraction}` and `pending_opens`. In MCP, exports run synchronously and `progressToken` / cancellation are ignored | `pdfcraft/crates/ui-egui/src/control/host.rs@v0.19.0:70-71`, `:151`; `docs/mcp.md@v0.19.0:148-149` |
| `ui.screenshot` focus | **no `focus` param** and **no `path` param**. It takes only `region? [x0,y0,x1,y1]` and returns `{png_base64,width,height,pixels_per_point}`. `pdfcraft-cli ui … screenshot --out F` writes the PNG. If the window isn't drawn within 5 s (hidden, minimized or covered) the request fails with "bring it to the front and retry" | `requests.rs@v0.19.0:82-89`; `pdfcraft/crates/ui-egui/src/control/screenshot.rs@v0.19.0:201-206`; `pdfcraft/crates/ui-egui/src/control.rs@v0.19.0:83-94`; `pdfcraft/apps/pdfcraft-cli/src/ui.rs@v0.19.0:40-45` |
| idle connections | **not closed after `auth`** (the read timeout is removed). **Before `auth`, 10 s** absolute deadline (`-32004 not authenticated within 10 s`), then the connection closes | `transport.rs@v0.19.0:34-40`, `:184-195`, `:219-223` |
| limits | at most **8 connections waiting to authenticate** (then `-32003`, closed); authenticated connections are **unlimited**; a line is **4 KiB before auth**, **unlimited after**; write timeout 30 s; **reply deadline 30 s** (`-32002 the app did not answer within 30 s`; the CLI client waits 40 s); input and screenshots wait at most 5 s for a drawn frame; screenshot ≤128 MiB raw, ≤4 pending. MCP stdio line ≤16 MiB | `transport.rs@v0.19.0:34-40`, `:160-166`, `:233-236`, `:260`; `ui.rs@v0.19.0:26`; `screenshot.rs@v0.19.0:4-17`; `pdfcraft/crates/automation/src/mcp.rs@v0.19.0:30` |
| bad lines | before auth, not JSON (`-32700`) or not `auth` (`-32001`) or too long (`-32600`) closes the connection after the reply; invalid UTF-8 closes silently. **After auth, a non-JSON line gets `-32700` with `id:null` and the connection stays open** | `transport.rs@v0.19.0:196-215`; `transport.rs@v0.19.0:611-613` (test) |
| unknown option (app) | every `--x` that isn't a known flag is taken as a **view option and swallows the next argument as its value** (`--foo file.pdf` loses `file.pdf`). `set_option` rejects it with `unknown option foo`, which is only logged (`--foo v: …`); the app starts normally | `startup.rs@v0.19.0:42-45`; `main.rs@v0.19.0:475-480`; `pdfcraft/crates/ui-egui/src/app/control.rs@v0.19.0:434` |
| unknown option (CLI) | every CLI subcommand refuses an unknown option (`<cmd>: unknown option --x`, exit 1) | `options.rs@v0.19.0:36-56`; checked with pdfcraft-cli mcp --bogus |
| single instance | on Windows, Linux and the BSDs, a launch that names **only files** hands them to the running PdfCraft and exits. `--control` (any option) prevents that. macOS uses Apple events | `pdfcraft/apps/pdfcraft/src/single_instance.rs@v0.19.0:1-20`; `startup.rs@v0.19.0:17-19` |

### Wire format (differs from every other Craft app)
```text
→ {"jsonrpc":"2.0","id":1,"method":"auth","params":{"token":"<32 hex>"}}
← {"jsonrpc":"2.0","id":1,"result":{"ok":true}}
→ {"jsonrpc":"2.0","id":2,"method":"ui.state","params":{}}
← {"jsonrpc":"2.0","id":2,"result":{…}}          // or "error":{"code":-32000,"message":"…"}
```
There is no `ok` field. Handler errors are `-32000` with a text `message`
(`transport.rs@v0.19.0:216-237`, `:296-298`; `ui.rs@v0.19.0:28-37`). The `jsonrpc` key is not checked on
requests. Requests run on the UI thread at the start of a frame (`control.rs@v0.19.0:11-12`).

## 3. Control channel methods (complete list)

From the dispatcher. An unknown method lists these 15 (`requests.rs@v0.19.0:9-92`; doc
`control.rs@v0.19.0:14-51`):

| method | params | notes |
|---|---|---|
| `auth` | `{token}` | first request only (transport) |
| `ui.state` | — | documents `[{tab, doc, name, path, pages, dirty, active}]`, `pending_opens`, `active {doc, page, zoom_percent, layout, selected_pages, pages_on_screen, viewport, page_errors,…}`, `combine`, `quick_tool`, `home`, `mode`, `dialog`, `palette_open`, `theme`, `language`, `notice`, `progress`, `password_prompt`, `close_prompt`, `window {width,height,pixels_per_point}` (`host.rs@v0.19.0:58-155`) |
| `ui.inspect` | `{query?, role?, focused?, limit?}` | AccessKit widgets: `id` (string), role, label, value, rect, enabled, toggled, selected, clickable, focusable, focused, depth |
| `ui.click` | `{id}` \| `{label}` \| `{x, y, button?}` | button: primary/secondary/middle |
| `ui.focus` | `{id}` \| `{label}` (exactly one) | |
| `ui.resize` | `{width, height}` 320–8192 pt | native only |
| `ui.quit` | `{}` (no other keys) | asks, see § 2 |
| `ui.move` | `{x, y}` | |
| `ui.drag` | `{from:[x,y], to:[x,y], steps?, modifiers?, button?}` | |
| `ui.type` | `{text}` | to the focused widget |
| `ui.key` | `{key, modifiers?: [command\|shift\|alt\|ctrl\|mac_cmd]}` | egui key names |
| `ui.command` | `{id}` (no params, except `{"id":"ui.panel","params":{…}}`) | runs a registry command **as the menu would** (`self.execute(id)`). It may open a dialog or a **native file panel**. Disabled gives `"<id> is disabled right now"`; it returns `{"ran": id}` (`host.rs@v0.19.0:157-164`) |
| `ui.commands` | — | `{commands:[{id,label,menu,enabled,shortcut}]}`: the 216 registry commands + `ui.panel` (`host.rs@v0.19.0:166-173`) |
| `ui.panel`, `ui.dock.reset` | `{panel: tools\|side, open?, width?}` | `README.md@v0.19.0:348-354` |
| `ui.set` | `{key, value}` | view options and **persistent preferences**: `theme`, `language`, `default-mode`, `default-layout`, `default-zoom`, `recent-files`, `hotbar-*`, `comment-tool-pinned`, `author`, `date-format`, `ui-scale`, `system-title-bar`, `flatten-fill-sign`, `dialog`, `tool`, `page`, `zoom`, `select`… (`app/control.rs@v0.19.0:16-434`) |
| `ui.open` | `{path}` | open a file. `{"opened"}`, `{"focused":true}` if already open, `{"pending":true}` while loading. Only a failure is an error (`host.rs@v0.19.0:180-187`) |
| `ui.screenshot` | `{region?}` | base64 PNG |

Not present: `engine.execute`, `engine.commands`, `ui.menu.invoke`, `app.open`/`app.save`/`app.export`,
`document.inspect`, `ui.render`, `jobs.*`, `app.quit`.

## 4. Headless command list

- No `commands` subcommand (`unknown command 'commands'`, checked with pdfcraft-cli commands --json).
- **MCP tool `command_list`** (args `doc?`, `filter?`, `enabled_only?`) → `{"commands":[{id, label, menu:
  "File"|null, shortcut: "⌘S"|null, enabled, tool: "<mcp tool>"|null, params: <JSON Schema of tool>|null}]}`
  (`pdfcraft/crates/automation/src/pages.rs@v0.19.0:290-320`; `docs/mcp.md@v0.19.0:124`). `menu` is a single string.
  **216 commands**, 73 with a headless `tool`, 143 without. Saved to `<scratchpad>/cli/pdfcraft/commands.json`
  (checked with pdfcraft-cli mcp, tools/call command_list {}). Without a document most commands report
  `enabled:false`.
- Same JSON without MCP: `pdfcraft-cli run command_list` (byte-identical after sorting, checked).
  Also the resource `pdfcraft://commands`.
- `tools/list`: **195 tools** (190 task tools + `command_list`, `command_run`, `command_batch`, `doc_inspect`,
  `render_preview`), each with `title` and the 4 annotation hints. Saved to
  `<scratchpad>/cli/pdfcraft/tools.json`. `pdfcraft-cli tools` prints the same table
  (`[{name, description, input_schema, read_only, command}]`). `--compact` lists 15 core tools +
  `tool_search`/`tool_call` (`mcp.rs@v0.19.0:46-66`).
- **Two id spaces**: registry ids (`file.save`, `page.rotate`, `export.docx`) are what the app's `ui.command` and
  `command_run {id, params}` take. Tool names (`doc_save`, `page_rotate`) are what MCP calls take. A command
  without a tool can't run headless: `command "file.save_as" has no headless tool; see command_list`
  (`pdfcraft/crates/automation/src/conventions.rs@v0.19.0:11-24`; checked).
- `docs/architecture.md@v0.19.0:89-91` still says 184 commands / 141 tools, which is out of date.

## 5. Document commands (AI-free transfers)

**On the desktop channel only `ui.open {path}` takes a path.** Save As, export, combine and so on open
an in-app dialog and then an `rfd::AsyncFileDialog` native panel, which `ui.*` can't fill (the panel isn't
part of the egui tree) (`pdfcraft/crates/ui-egui/src/editing/save.rs@v0.19.0:56-67`; `pdfcraft/crates/ui-egui/src/commands.rs@v0.19.0:189-252`).
So programmatic transfers need **headless `pdfcraft-cli`** on files (MCP or `run --script`), not the
running app.

| action | desktop channel | headless (MCP tool / `command_run` id) | exists? |
|---|---|---|---|
| new document | `ui.command {id:"create.blank"}` (1 page of the Preferences paper size, "Untitled.pdf", unsaved) | `doc_create {from:"blank", pages?, width?, height? (pt)}`, `{from:"images", paths, dpi?}` (PNG/JPEG/TIFF/GIF/BMP), `{from:"text", path\|text}` (WinAnsi only) → `{doc, …}` | yes |
| open | `ui.open {path}` | `doc_open {path, password?}` (`file.open`) | yes |
| save | `ui.command file.save`: in place if the doc has a path, else the native panel | `doc_save {doc, path?, full?, flatten_fill_sign?}` (`file.save`). Without `path` it saves in place (incremental) | yes |
| save as `{path}` | **no** (native panel) | `doc_save {doc, path:"x.pdf"}`, a full rewrite. Native extension `.pdf`; the extension is not checked (saving to `a.txt` wrote PDF bytes, checked) | headless only |
| export images | dialog only | `doc_export_images {doc, folder, format: png\|jpeg\|tiff, dpi 18–1200 (150), pages?, quality?}` → `<name>_page_<n>.<ext>` (`export.image`); `page_render {doc,page,dpi≤600}` / `render_preview {max_side≤4096}` return PNG; `pdfcraft-cli render f.pdf --page N --dpi D --out x.png\|.jpg\|.tif\|.pam` | headless only |
| export office/text | dialog only | `doc_export_office {doc, path, html_mode?}`, format by extension: **.docx, .pptx (a slide per page), .html, .rtf, .md** (`export.docx`; `export.pptx/html/rtf` have no tool id but use the same tool). `.xlsx` is refused: `unsupported extension "xlsx" (docx, pptx, html, rtf or md)` (checked); `doc_export_text {doc, path, pages?}` .txt | headless only |
| other exports | — | `doc_export_all_images {doc, folder, min_size?}`; `doc_export_data {doc, path, what?}` → .xfdf/.fdf/.xml/.csv/.txt/.xdp (form data or comments); `form_merge_data` → CSV; `measure_export` → CSV; `bookmark_export {out}` JSON; `doc_print {doc, path}` print-ready PDF; `doc_reduce {doc,path}`, `doc_optimize {doc,path,preset}`; `pdfa_convert {doc, level}` then save; `doc_split {doc,out_dir,…}`; `page_extract {doc,pages,out\|out_dir}` | headless only |
| import / place | — (`ui.open` of an image opens it) | `page_insert_file {doc, path (PDF), at, pages?}` (`page.insert`); `doc_combine {paths, out?}` (PDF + PNG/JPEG/TIFF/GIF/BMP/JPEG 2000 + .txt); `doc_create_multiple`; `page_add_image {doc, page, path, rect?}` (PNG/JPEG/TIFF/GIF/BMP; `edit.image`); `stamp_custom {doc,page,path,at\|rect}` (a PDF page as vector or an image); `doc_watermark {file}`, `doc_background`; `model_add` (U3D/PRC 3D); `attachment_add` | headless only |
| convertible inputs | — | `png jpg jpeg tif tiff gif bmp jp2 j2k jpx pcx txt text`. **No DOCX/PPTX/HTML → PDF** | `pdfcraft/crates/create/src/lib.rs@v0.19.0:749` |

There is no SVG, XLSX, CSV-to-PDF, STL/OBJ/glTF or EPUB export. `doc_create_multiple {mode:"separate"}` never overwrites
(`tools.rs@v0.19.0:309`). Headless MCP session (checked): `doc_create blank` → `page_add_text` → `doc_save
{path:"a.pdf"}` → `doc_export_office a.docx / a.pptx` → `doc_export_images` → `doc_export_text`.

**Suggested CraftCrew adapter**: new `doc_create {from:"blank"}`, open `doc_open {path}`, export
`doc_export_images {format:"png"}` / `doc_export_office {path:"x.docx"|".pptx"}`, import `page_insert_file
{path, at}` (PDF) or `page_add_image {path}` (image), save as `doc_save {path}`. All of these are headless
MCP calls, not channel calls.

## 6. Risky actions (exact ids)

Desktop = `ui.command {id}` / `ui.*`. Headless = MCP tool (or `command_run` registry id).

- **Quitting**: `ui.quit` (asks). On the desktop, `file.close` and `file.close_all` ask for a dirty tab
  (`close.rs@v0.19.0:18-39`).
- **Discarding without saving**: headless `doc_close {discard_changes:true}` (without it: "the document has
  unsaved changes: save it with doc_save, or pass discard_changes: true", checked). Desktop `file.revert` opens a confirm
  dialog (`commands.rs@v0.19.0:201`); `ui.click` on "Don't save" in the close prompt discards. Undo:
  `edit_undo` (tools), `edit.undo`.
- **Writing over files** (no `overwrite`/`replace` flag; writes are atomic temp + rename over the target,
  `pdfcraft/crates/automation/src/paths.rs@v0.19.0:151-185`): `doc_save {path}` replaces any existing file of
  any type (checked: `a.txt` became a PDF); `doc_save` without path rewrites the source in place, and desktop
  `file.save` does the same; `doc_export_images` replaces same-named pages (checked); `doc_export_office`,
  `doc_export_text`, `doc_export_all_images`, `doc_export_data`, `image_save`, `bookmark_export {out}` ("out is
  overwritten"), `measure_export`, `comments_summarize`, `form_merge_data`, `doc_reduce`, `doc_optimize`,
  `doc_split`, `page_extract`, `doc_combine {out}`, `doc_print {path}`, `sign_document {out}`,
  `sign_id_create {path}`, `accessibility_review_save/html`, `doc_compare_report`, `action_run {folder}`.
  Refuse existing files: `doc_batch` (numbered names), `doc_create_multiple separate`, `ocr_recognize
  {output_mode:"editable", out}`, `doc_bates_multi` (`pdfcraft/crates/automation/src/bates.rs@v0.19.0:63`;
  `pdfcraft/crates/automation/src/a11y/ocr.rs@v0.19.0:249`, `:460`).
- **Destroying content** (destructiveHint=true): `redact_apply`, `doc_remove_hidden` (Sanitize),
  `doc_flatten`, `doc_unprotect`, `attachment_delete`, `doc_export_data`, `doc_save`, `image_save`,
  `command_run`, plus `page_delete`, `page_extract {delete:true}`, `form_delete_field`, `comment_delete`,
  `content_delete`, `link_delete`, `bookmark_delete` (tools.json annotations).
- **Deleting files**: none found. Sources are never deleted (`docs/cli-batch.md@v0.19.0:45-47`).
  Desktop `file.clear_recent` clears the recent list; `sign.fill.signature.remove` /
  `sign.fill.initials.remove` drop saved signatures.
- **Scripts / code**: `js_run {doc, script}` (Acrobat JavaScript, sandboxed boa), `js_set_document_script`
  (adds document JS that runs on open), `form_set_script`, `form_set_actions`, `js_enabled {enabled}` (a
  preference); desktop `tools.js_console`, `tools.document_js`. No plug-ins or native code.
  `action_run` runs Action Wizard sequences over files.
- **Reaching outside**: **printing** with `doc_print {printer:"default"|name, copies,…}` (CUPS) and desktop
  `print.dialog`; `printers` / `printer_options` read the spooler. **Browser**: desktop `help.discord`,
  `help.app_page`, `help.github`, `help.website` open URLs (`commands.rs@v0.19.0:220-224`); document links
  ask first. **Network**: `help.check_updates`; the app also checks for updates at launch
  (`main.rs@v0.19.0:418`; `pdfcraft/crates/ui-egui/src/platform/updates.rs@v0.19.0:49-70`). **Keychain / cert store**:
  `sign_keychain_ids`, `sign_windows_ids`, `sign_document {id:"keychain:…"}` (the OS may prompt).
  `sign_trust {paths|clear}` changes the trusted certificate list. `link_open {allow_absolute}`
  opens other local PDFs. `create.clipboard` reads the clipboard. No mail, microphone or camera
  (`ocr.enhance_camera` works on a photo file).
- **Preferences**: `ui.set` with persistent keys (§ 3), `app.preferences`, `view.theme*`, `js_enabled`,
  `fill_sign_date_format`, `sign_trust`.

## 7. `pdfcraft-cli mcp`

- `pdfcraft-cli mcp [--root DIR] [--compact] [--automation-read-root DIR] [--automation-write-root DIR]`: JSON
  lines on stdio, protocol `2025-06-18`, stops on EOF, opens no port (`docs/mcp.md@v0.19.0:3-9`; checked
  `initialize`). There is **no `--connect`, `--bridge` or `--attach`**: it is headless only. Capabilities: tools and
  resources (`pdfcraft://document`, `pdfcraft://commands`, per-doc info/text/page image).
- Tools: 195 (§ 4). Unknown top-level argument keys give `-32602` (checked: `doc_open: unknown argument
  "bogus"`). In `command_run`, unknown param keys are dropped with warnings. Failures come back as `isError:true`
  (`docs/mcp.md@v0.19.0:143-146`). `command_batch {steps:[{id, params}], stop_on_error?}` takes at most 1000 steps
  (`conventions.rs@v0.19.0:9`).
- A path outside a root is an ordinary error: `automation path rejected: outside the write root …` (checked).
  `doc_save` without a path still checks the write root.
- Other headless CLI entries: `info`, `render`, `text`, `edit`, `combine`, `extract`, `split`, `check`, `audit`,
  `batch --steps convert,ocr,optimize`, `tools`, `run <tool> k=v…`, `run --script steps.json [--report]`
  (one session) (`pdfcraft-cli --help`, checked).

## 8. Fonts and text

- `page_add_text {doc, page, text, at|rect, width?, font: helvetica|times|courier, size 1–500, bold, italic,
  color, align, aligns, char_spacing}`: only the **3 standard families**. Text must be **WinAnsi**
  (Western European); Arabic, Hebrew and Thai work only when the build has their faces. Otherwise:
  `the standard fonts can't draw "ć" (U+0107); only Western European characters can be added as text for now`
  (checked). `content_update` restyles text it added. `doc_header_footer {font: Helvetica|Times|Courier,
  font_size, header_*/footer_* with <<1 of n>> tokens}`; `doc_watermark {text, font_size, color, opacity,
  rotation}`; `comment_add {type:"freetext", font_size}`; `fill_sign_add {text, font_size}`.
- Editing existing text: `text_paragraphs` / `text_lines` → `text_edit {paragraph|line, text, font, size, color,
  align, …, font_resource}`. **Font lists**: `text_fonts {doc, page}` (embedded faces on a page),
  `text_font_files {directories?}` (finds openly licensed, embeddable TTF/OTF; with roots set it scans the read root;
  it returned `[]` in an empty root, checked) → `text_font_import {doc, page, path}` → a `font_resource` for `text_edit`.
  There is no general system font list.
- The installed-font UI fallback is **display only** (`PDFCRAFT_SYSTEM_FONTS`). Exports, printing and automation never
  use it (`pdfcraft/AGENTS.md@v0.19.0:125-126`).

## 9. Delivery use (agency / product team)

PdfCraft is a **PDF finishing and conversion tool, not a layout tool**. Make the design in
DesignCraft/VectorCraft/FigCraft, then:

- **Client-ready PDF pack**: `doc_combine {paths:[cover.pdf, deck.pdf, pricing.pdf], out}` (bookmark per file)
  → `doc_header_footer {footer_center:"<<Page 1 of n>>"}` → `doc_set_info {title, author}` →
  `doc_reduce`/`doc_optimize {preset:"mobile"}` for email → `doc_save`.
- **Draft / confidential review copy**: `doc_watermark {text:"DRAFT"}` or `comment_add {type:"stamp",
  stamp:"confidential"}`; `doc_protect {open_password}`.
- **Print/press handoff**: `print_readiness` (image ppi, bleed, unembedded fonts), `page_set_box`
  (trim/bleed), `pdfa_convert {level:"2b"}` → archive PDF/A. PDF/X is not checked.
- **Editable formats from a PDF**: `doc_export_office` → **DOCX** (copy edits), **PPTX** (one slide per page, a
  "deck from PDF"), **HTML/MD** (web copy); `doc_export_images {format:"png", dpi:144}` for social or preview
  thumbnails; `doc_export_all_images` to get assets back out.
- **Forms / lead sheets**: `form_detect_fields`, `form_add_field`, `form_fill {values}`, `form_merge_data` →
  **CSV** of responses; `fill_sign_add` + `sign_document` for contracts.
- **Redacted / sanitized public versions**: `redact_mark` + `redact_apply`, `doc_remove_hidden`,
  `doc_audit_redactions`.
- **Version compare**: `doc_compare` + `doc_compare_report` (HTML).
- **Scans → searchable PDF**: `doc_batch {steps:["convert","ocr","optimize"]}` or `ocr_recognize` (needs the
  app's OCR models; the CLI zip has none, see § 10).

**Pitfalls for an agent**
1. The running app can't save, export or combine to a path. Use headless MCP. Opening the result in the app
   (`ui.open`) is the only bridge, and the app doesn't see the headless session's unsaved edits.
2. `doc_save {path}` silently replaces **any** existing file, whatever its extension.
3. New text is limited to WinAnsi with Helvetica/Times/Courier: non-Latin copy (e.g. "ć", Cyrillic, CJK) fails.
   Use a design app for typography.
4. The port and token change on every launch. The control file must be owner-only (mode 600, not a symlink, not
   in `/tmp`), or `pdfcraft-cli ui` refuses it (`ui.rs@v0.19.0:56-101`). A stale file from an earlier run points to a dead port.
5. `ui.command` takes no parameters and may leave a modal dialog or native panel open, which blocks later input.
   Check `ui.state.dialog` / `close_prompt`.
6. `ui.screenshot` fails when the window is hidden or minimized (5 s), and there is no `focus:false`.
7. Unknown app launch options eat the next argument (a file).
8. Ids differ by surface: `export.docx` (registry) vs `doc_export_office` (tool). Most registry
   commands have no tool.
9. Page coordinates are points from the **top-left** of the displayed page (`pdfcraft/crates/automation/src/tools.rs@v0.19.0:49-51`).

## 10. Gaps / uncertainties

- The GUI was not run: channel behaviour comes from source only (`ui.quit` prompt, the 5 s/30 s deadlines,
  the unlimited authenticated connections). Whether `osascript -e 'quit app "PdfCraft"'` reaches the
  `fmv-macos-events` Quit handler was not verified at runtime (it is code-read via `apple_events.rs`).
- The `ui.commands` count is 216 registry + `ui.panel`, by code reading (`host.rs@v0.19.0:166-173`), not
  observed. In-app `enabled` values depend on state.
- Whether `eframe::storage_dir("PdfCraft")` follows a changed `HOME` on macOS (it uses the `directories`
  crate) was not checked. Recovery, logs and the dictionary use `HOME` explicitly.
- `doc_print` to a printer and signing were not exercised. **The macOS CLI zip has no OCR models**: `ocr_status` gives `available:false` ("the text recognition models are not installed … set PDFCRAFT_MODELS"; tesseract not found), so headless `ocr_*` and `doc_batch ocr` need `PDFCRAFT_MODELS` pointed at `PdfCraft.app/Contents/Resources/models` (checked with pdfcraft-cli run ocr_status; `pdfcraft/packaging/macos/package.sh@v0.19.0:127`).
- Release assets: macOS DMG + CLI zip, `SHA256SUMS.txt` (+ `.asc`), Linux x86_64/aarch64/riscv64 tar.gz,
  Windows x64/x86/arm64 MSI + portable zip, FreeBSD x86_64/aarch64, standalone Linux CLI tarballs,
  `pdfcraft-web-0.19.0.zip` (release JSON, 2026-11-07). The Linux riscv64 package has **no AppImage/flatpak**.
- CraftCrew needs new model variants for this app: a control *file* (no port), JSON-RPC 2.0 replies, `ui.*`-only
  methods, a headless-only MCP (no `McpMode` fits), and `ui.quit` instead of `app.quit`.
