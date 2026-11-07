# WordCraft — fact sheet for CraftCrew (v0.16.0)

Sources: `wordcraft/<path>@v0.16.0:<line>` is the file in the shallow clone at tag `v0.16.0`
(`<scratchpad>/repos/wordcraft`, only read). "checked with wordcraft-cli …" means the official
`wordcraft-cli` 0.16.0 from the release zip, run headless with `HOME`, `WORDCRAFT_PROFILE_DIR`
and `WORDCRAFT_NO_PREFS=1` set to a temp folder under `<scratchpad>/cli/wordcraft/home`
(2026-11-07). The GUI app was not launched; it is **not installed** in `/Applications`.

## 1. Identity

- A word processor (a Microsoft Word clone): ribbon, styles, tables, track changes, references, mail merge; reads and writes .docx (`wordcraft/README.md@v0.16.0:16-23`; MCP `initialize` instructions: "WordCraft is a word processor (a Microsoft Word clone)", checked with wordcraft-cli mcp). Status **alpha**: "about 60% ready for real work"; beta still needs "keeping charts and SmartArt through a round trip, closer pagination fidelity … native printing" (`wordcraft/README.md@v0.16.0:223-228`).
- Release `v0.16.0` "WordCraft v0.16.0", published **2026-11-06T20:22:22Z**, `target_commitish` = HEAD = **`02a802cbafe45b5c8fecc00490c8f6b78c5ba251`** (commit 2026-11-06 20:32:38 +0100) (`api.github.com/repos/storytold/wordcraft/releases/tags/v0.16.0`; `git log -1` in the clone). Workspace version `0.16.0` (`wordcraft/Cargo.toml@v0.16.0:7`).
- `wordcraft-cli --version` → `wordcraft-cli 0.16.0` (checked). The app prints `wordcraft 0.16.0 (<sha8>)` (`wordcraft/apps/wordcraft/src/main.rs@v0.16.0:474-477`).

## 2. CatalogEntry values

| field | value | source |
|---|---|---|
| bundle | `WordCraft.app` | `wordcraft/packaging/macos/package.sh@v0.16.0:151` |
| bundle_id | `ai.storyteller.wordcraft` | `wordcraft/packaging/macos/Info.plist.in@v0.16.0:15-16` |
| executable | `WordCraft` (`Contents/MacOS/WordCraft`) | `Info.plist.in@v0.16.0:13-14` |
| cli | `wordcraft-cli`, **separate zip** `wordcraft-cli-<v>-macos-universal.zip` (folder `wordcraft-cli-<v>-macos-universal/` via `ditto --keepParent`; not in the .app) | `wordcraft/packaging/macos/package.sh@v0.16.0:4-5`, `:44`, `:223-230`; zip unpacked 2026-11-07 |
| port flag / env | `--control <port>` / `WORDCRAFT_CONTROL_PORT` (flag wins); `--control` with a missing/invalid port (not 1–65535) prints an error and **exits 2** | `wordcraft/docs/control-protocol.md@v0.16.0:3-4`; `wordcraft/apps/wordcraft/src/main.rs@v0.16.0:455`, `:466-472`, `:486-491` |
| documented_port | **7981**, no built-in default (no channel without the flag/env) | `control-protocol.md@v0.16.0:3`, `:29`; `wordcraft/docs/mcp.md@v0.16.0:8-9` |
| default_port (proposal) | **7983**: 7981 **collides with DesignCraft** (CraftCrew's 7981). 7983 is not in {7979, 7878, 7980, 7981, 9877, 9876, 7982, 7801} | — |
| token | **yes, a key the app generates** (new style, neither `AuthFirst` nor `EveryRequest` exactly): 256-bit random hex written by the app to `<settings>/control-key.local-<port>` (mode 0600, removed when the window closes, new on every start). Send it as top-level `"key"` on every request, **or** once per connection `{"method":"auth","key":"…"}` → `{"ok":true,"result":{}}`. Missing/wrong key → `{"ok":false,"error":"unauthorized"}` and the connection is closed | `control-protocol.md@v0.16.0:17-42`; `wordcraft/apps/wordcraft/src/control_server.rs@v0.16.0:39-99`, `:205-236`; `wordcraft/crates/control-key/src/lib.rs@v0.16.0:39-50` |
| token_file_env | none: the file location is `<settings>` + port; `<settings>` = `WORDCRAFT_PROFILE_DIR` if set, else `~/Library/Application Support/WordCraft` (macOS), `%APPDATA%\WordCraft`, `$XDG_CONFIG_HOME/wordcraft`; in Flatpak the file is `control-key.<instance-id>` | `wordcraft/crates/control-key/src/lib.rs@v0.16.0:7-25`, `:41-50` |
| token_env | `WORDCRAFT_CONTROL_KEY` — **read only by `wordcraft-cli mcp --connect`** (else it reads the key file; re-read on every new connection); the app does not read it | `control-protocol.md@v0.16.0:44-51`; `wordcraft/crates/mcp/src/backend.rs@v0.16.0:45-62` |
| automation_roots | **false** on the channel: "WordCraft's desktop app has no equivalent flags yet, so a running app is not confined" | `mcp.md@v0.16.0:100-102` |
| automation_root_env | none (only headless `mcp` flags `--automation-read-root`/`--automation-write-root`, each once, folders must exist, no env) | `mcp.md@v0.16.0:54-98`; `wordcraft/apps/wordcraft-cli/src/main.rs@v0.16.0:46-53` |
| profile_env | `WORDCRAFT_PROFILE_DIR`: whole profile — `ui.json` prefs, logs, control-key files, `recovery/`, user `fonts/`, `Templates/`, user dictionary | `control-key/src/lib.rs@v0.16.0:10-14`; `wordcraft/apps/wordcraft/src/main.rs@v0.16.0:203`, `:213`, `:249`, `:344`, `:580-585`; `wordcraft/docs/recovery.md@v0.16.0:40-43` |
| other isolation envs | `WORDCRAFT_NO_PREFS` (no prefs read/written, no recovery, log to stderr only; the key file **is still written**, `main.rs@v0.16.0:226-228`, `:596-597`); `WORDCRAFT_REGION=en-US` (paper/units fixed; CLI help, checked); **not** covered by the profile: the suite font store with `language-packs/` (`wordcraft/docs/spelling-dictionaries.md@v0.16.0:52`) and the macOS `~/Library/Application Support/WordCraft/dictionaries` search folder (`:111`) → also set `HOME` | as given |
| mcp | `--connect HOST:PORT` (**host required**: `--connect 7981` → "needs HOST:PORT with a numeric port", exit 1). Exact: `wordcraft-cli mcp --connect 127.0.0.1:<port>`. Not running yet → serves anyway, "will retry on each call" (#4078). Roots + `--connect` and `--author` + `--connect` are errors. No `--bridge`/`--attach` | `wordcraft/apps/wordcraft-cli/src/main.rs@v0.16.0:603-640`; `mcp.md@v0.16.0:14-19`; checked with wordcraft-cli mcp --connect 7981 |
| quit | method `app.quit` **refuses** while any document is unsaved (`a document has unsaved changes: save it first, or pass {"force": true} …`); `{"force": true}` discards and quits. macOS Quit (Apple event) asks Save/Don't Save/Cancel per document. → `Quit::MethodIfClean` fits (or: method first, on refusal `osascript … quit`) | `control-protocol.md@v0.16.0:176-178`; `wordcraft/crates/ui-egui/src/control/handler.rs@v0.16.0:123-134`, `:395-403`; `wordcraft/apps/wordcraft/src/apple_events.rs@v0.16.0:37-61` |
| jobs | **false**: no `jobs.*`, no `wait:false`. Background work is polled per command: `proof.installPack` → `{"started":true}`, poll `proof.packs`; `ui.printSubmit` → poll `ui.printSettings` until `busy:false`; `file.recover {restore}` loads asynchronously | `control-protocol.md@v0.16.0:85-91`, `:180-189`; commands.json |
| screenshot_focus | **false**: `ui.screenshot {path?}` has no `focus`; it shoots the active window and does not activate it; fails at once if the window is minimized or fully occluded | `handler.rs@v0.16.0:363`; `wordcraft/crates/ui-egui/src/control/geometry.rs@v0.16.0:90-98`; `control-protocol.md@v0.16.0:69`, `:125-128` |
| closes_idle | after the first authorised request **no idle close**; but a connection that sends no authorised request within **30 s of accept** is closed (one overall deadline; blank lines/bad JSON don't extend it). Safe choice: `true` (or auth at once) | `control-protocol.md@v0.16.0:40-42`; `control_server.rs@v0.16.0:21-22`, `:178-183`, `:229-232` |

**Connection limits** (`control_server.rs@v0.16.0`): no max connection count (a thread per accepted connection, `:106-115`); max request line **1 MiB** → `{"ok":false,"error":"line too long"}` + close (`:18-19`, `:145-153`, `:186-194`); bad JSON → `bad JSON: …; closing the connection` + close (`:198-206`; doc `:13-15`); reply deadline **60 s** → `{"ok":false,"error":"timeout"}` (`:245`); the request stays queued and still runs later (no expiry in `ControlRequest`, `wordcraft/crates/ui-egui/src/control.rs@v0.16.0:42-53`). Requests run on the UI thread between frames.

**Unknown options**: app — an unknown `--foo` is taken as a **file to open** (`_ => files.push(a)`, `main.rs@v0.16.0:483`); the open fails with a status-bar message, the app keeps running (`wordcraft/crates/ui-egui/src/app/frame.rs@v0.16.0:11-16`); `--control=7983` is not understood (becomes a file name). macOS `-psn_…`/`-NS…`/`-Apple…` args are dropped (`main.rs@v0.16.0:403-420`). CLI — unknown option → `mcp: unknown option --bogus`, exit 1; unknown subcommand → usage, exit 1 (checked). Unknown **command params** are ignored (`format.bold {"nonsense":1}` succeeded, checked with wordcraft-cli mcp); unknown CharProps/ParaProps fields too (`mcp.md@v0.16.0:201-202`).

Packages (v0.16.0 assets, GitHub API 2026-11-07): `wordcraft-0.16.0-macos-universal.dmg`, `wordcraft-cli-0.16.0-macos-universal.zip` (sha256 `090bfde5…8be99d`, matches `SHA256SUMS.txt`), `SHA256SUMS.txt` + `.asc`, `release-signing-key.asc`; Linux x86_64/aarch64/riscv64 `.tar.gz` (tree `bin/`, `share/`, `wordcraft/packaging/linux/package.sh@v0.16.0:8`, `:58-59`, `:80-84`), deb, rpm, AppImage (no riscv64), flatpak, pkg.tar.zst; Windows x64/x86/arm64 `.msi` and `-portable.zip` (`wordcraft.exe` + `wordcraft-cli.exe`, `wordcraft/packaging/windows/package.ps1@v0.16.0:10`); FreeBSD x86_64/aarch64; `wordcraft-web-0.16.0.zip`.

## 3. Control channel methods (`control-protocol.md@v0.16.0:53-75`; `handler.rs@v0.16.0:226-414`)

Request `{"id", "key", "method", "params"}` → `{"id", "ok", "result"|"error"}` (text errors). `doc` (an open document id) is taken by `engine.execute`, `command`, `document.inspect`, `ui.render` (`handler.rs@v0.16.0:139-140`).

| method | params |
|---|---|
| `auth` | top-level `key` (or `params.key`) |
| `engine.execute` (alias `command`) | `{command (or id), params?, doc?}` |
| `engine.commands` | `{search?}` (case-insensitive over id/label/location/params) → `[{id,label,location,shortcut,params,enabled}]` + 4 app-owned print commands (`handler.rs@v0.16.0:250-265`; `wordcraft/crates/ui-egui/src/printing.rs@v0.16.0:9-22`). **No `mutates`** here (the headless list has it) |
| `document.inspect` | `{text?, doc?}` → blocks, parts, sections, selection, pages |
| `ui.inspect` | — → UI state, dialog, window size, page rects, caret, balloons, `document`, `documents[{id,title,path,dirty,active}]` |
| `ui.click` | `{x, y, button?: right, count?, shift?, cmd?, alt?}` → `{queued:true}` |
| `ui.clickText` | `{page (0-based), x, y (pt), count?}` |
| `ui.move` / `ui.drag` | `{x,y}` / `{x,y,toX,toY,steps?: 1–100}` |
| `ui.press` / `ui.release` | `{x,y}` + modifiers |
| `ui.wheel` | `{x,y,dy,dx?,unit?: point/line/page, phase?}` |
| `ui.key` | `{key, shift?, alt?, cmd?}`; `ui.text {text}` (both `{queued:true}`, applied next frames) |
| `ui.screenshot` | `{path?}` (no path → base64 `png`) |
| `ui.render` | `{path?, page? (1-based, default 1), scale? (default 2), doc?}`; with `path` = `file.exportPng` |
| `ui.parity`, `ui.resize {width,height}`, `ui.focus`, `app.quit {force?}` | |
| any other name | run as a command id (`{"method":"format.bold"}`), same unsaved-close guard (`handler.rs@v0.16.0:404-413`) |

`file.new`/`file.open` open **another document in a new native window** (each document has its own window; `ui.*` act on the active window only; `view.switchWindows {id}` activates) (`control-protocol.md@v0.16.0:93-128`). App-only UI commands through `engine.execute` (not in the headless list): `ui.tab`, `ui.dialog`, `ui.backstage`, `ui.language`, `ui.theme`, `ui.interfaceSize`, `ui.paneDock`, `ui.saveChanges {answer}`, `ui.openFileDialog`, `ui.fileBrowser`, `ui.printSettings`, `ui.printSubmit`/`ui.print`, `ui.printCancel`, `ui.checkForUpdates`, `ui.discord`, `ui.makeDefaultApp` (always refused), `ui.recoveryDiscard`, `ui.zotero.*` … (`control-protocol.md@v0.16.0:57-58`; `wordcraft/crates/ui-egui/src/app/commands.rs@v0.16.0:505-790`).

## 4. Headless command list

- **`wordcraft-cli commands --json`** → a JSON **array** of `{id, label, location, mutates, params, shortcut}`; `location` is a ribbon path with ` › ` separators ("Insert › Text"), `params` a text description; **656 commands** (408 `mutates:true`), no duplicates (checked). Saved: `<scratchpad>/cli/wordcraft/commands.json`.
- The same list from MCP tool **`list_commands`** (`{query?}`): `content[0].text` is the same JSON array, same 656 ids (checked). `tools/list` saved: `<scratchpad>/cli/wordcraft/tools.json`; raw call `<scratchpad>/cli/wordcraft/list_commands.raw.json`. Resources `wordcraft://document`, `wordcraft://commands`.
- Either works for `capabilities::headless_list`: `HeadlessList::Tool("list_commands")` or `Cli(&["commands","--json"])`. Note for `menu_path`: the field is `location`, not `menu`, and it splits on ` › `, not `/`.
- Largest groups: para 50, table 48, insert 44, format 41, view 41, review 36, edit 31, file 30. `mcp.md` still says "over 270" (`mcp.md@v0.16.0:151`), out of date.

## 5. Document commands (all through `engine.execute`; params from commands.json, code in `wordcraft/crates/engine/src/cmd/file.rs@v0.16.0`)

| action | exists | command and params |
|---|---|---|
| new | yes | `file.new {template?: blank\|sample\|letter\|resume\|report}` → selection + `id` (new window) (`file.rs@v0.16.0:90`, `:217-227`); `file.newFromTemplate {path}` (.dotx/.dotm) |
| open | yes | `file.open {path, data?: base64, password?}` → `id`, `alreadyOpen`; replaces an untouched blank doc. Opens docx/docm/dotx/dotm, doc/dot (binary, read only), Word XML (Flat OPC, Word 2003), rtf, odt/ott/fodt, html/htm/xhtml, mht, md, tex, txt (any text), json (`wordcraft/crates/engine/src/io.rs@v0.16.0:405-436`; `wordcraft/crates/formats/src/lib.rs@v0.16.0:40-46`). **No PDF open** |
| save | yes | `file.save {path?, password?, markup?, format?: wordml2003\|flatopc}`; without `path` on an untitled doc the app **opens the Save As dialog** and returns `{"saved":false}` (`file.rs@v0.16.0:336-343`) |
| save as | yes | `file.saveAs {path, password?, markup?, format?}` — native **`.docx`** (also docm/dotx/dotm, odt/ott/fodt, rtf, json, xml become the document's file); md/txt/html/tex/pdf/png saves are **copies** (path and dirty unchanged) unless over the doc's own file (`file.rs@v0.16.0:383-391`, `:407-413`) |
| export PDF | yes | `file.exportPdf {path, markup?}` (adds `.pdf` if missing) (`file.rs@v0.16.0:105-118`); `file.printPdf {path, pagesPerSheet?: 1\|2\|4\|6\|9\|16\|booklet\|bookletReverse, range?, pages?: "1-3,5", parity?, copies?, collate?, paper?}` |
| export PNG | yes | `file.exportPng {path, page? (1-based), scale? (px/pt), markup?}` (one page); `ui.render {path?, page?, scale?}`; `file.save` to `.png` = page 1 at scale 2 (`wordcraft/crates/engine/src/io_ext.rs@v0.16.0:58`) |
| export other | yes | by extension in `file.saveAs`/`file.save`: docx, odt, rtf, html, md, tex, txt, json, xml (`io_ext.rs@v0.16.0:50-73`; `formats/src/lib.rs@v0.16.0:73-85`). **No** EPUB/PPTX/XLSX/SVG/JPEG: `.epub`/`.pptx` → "can't save as `.epub`" (checked with wordcraft-cli mcp) |
| import / place | yes | `insert.picture {path\|data, width? (pt), alt?}`: PNG, JPEG, GIF, WebP, BMP, TIFF (decodable ones), WMF, EMF; **no SVG**; ≤ 200 MB (`wordcraft/crates/engine/src/cmd/insert/objects.rs@v0.16.0:91-136`); `insert.textFromFile {path}` / `insert.object {path}` (= textFromFile): inserts another document's content (`wordcraft/crates/engine/src/cmd/insert.rs@v0.16.0:134-145`; `wordcraft/crates/engine/src/cmd/tools/specs.rs@v0.16.0:216-219`); `insert.spreadsheet {csv?}`; `mailings.recipients {path}` (csv/tsv/txt/xlsx/xlsm/xls/ods) |
| close | yes | `file.close {force?}`, `file.closeDocument {id?, force?}` |

Headless check (wordcraft-cli mcp, write root = temp folder): `new_document` → `type_text` → `format.set {props:{font:"Georgia",size:28,bold:true}}` → `insert.chart` → `save_document out.docx` (twice: **overwrote silently**) → `file.exportPdf` → `file.exportPng {page:1, scale:1}` (612×792 = Letter) → `file.saveAs out.odt` all succeeded; `/tmp/outside.docx` → `automation path rejected: outside the write root …`.

Suggested adapter row: new `file.new {template:"blank"}` | open `file.open {path}` | export `file.exportPdf {path}` / `file.exportPng {path, page, scale}` / `file.saveAs {path}` for docx/odt/rtf/html/md/txt | import `insert.picture {path}` | save as `file.saveAs {path}` (`.docx`).

## 6. Risky actions

- **Quitting**: method `app.quit {force:true}` (discards all unsaved docs); `app.quit` without force is refused while unsaved (`handler.rs@v0.16.0:123-134`, `:395-403`). `app.quit` is not a command in the headless list (`unknown command app.quit`, checked).
- **Closing/discarding without saving**: `file.close {force:true}`, `file.closeDocument {force:true}` (without force: refused, also for a comment being typed) (`handler.rs@v0.16.0:81-121`; `control-protocol.md@v0.16.0:146-174`); `ui.saveChanges {answer:"dontSave"}` on the Save Changes prompt (`commands.rs@v0.16.0:722-727`); `file.recover {discard}` / `ui.recoveryDiscard` delete a recovery copy; `document.setText {text}` replaces the whole text; `file.versions {restore}`.
- **Writing over existing files** — no `overwrite`/`replace` flag anywhere; saves replace atomically (`safe_save::write`, `io.rs@v0.16.0:817-821`, `:844-848`): `file.save {path}`, `file.saveAs`, `file.exportPdf`, `file.exportPng`, `file.printPdf`, `file.saveTemplate {path}`, `mailings.finish {path}`, `ui.render {path}`, `ui.screenshot {path}`; `file.autosave {value:true}` then writes a saved doc ~2.5 s after each change (`wordcraft/crates/ui-egui/src/app/files.rs@v0.16.0:409-424`). `file.save {password}`/`file.encrypt {password}` encrypt the file (lock-out risk).
- **Deleting / moving files**: `file.rename {name}` renames the file on disk (refuses an existing destination via hard link, then removes the old name) (`file.rs@v0.16.0:44-80`; `io.rs@v0.16.0:783-799`); `font.remove {family}` (user font folder), `proof.removePack {locale}` (shared font store); `file.recover {discard}`.
- **Plug-ins / scripts / macros / native code**: no plug-ins. `tools.macros {define|run|delete}` / `tools.recordMacro` are recorded command lists (not code). `font.add {path|data}` installs a font file into the user font folder.
- **Reaching outside**: `proof.installPack` / `proof.packs {refresh:true}` download (only while the person turned downloading on; an agent can't turn it on) (`mcp.md@v0.16.0:126-135`); `ui.checkForUpdates` (network), and the desktop app **checks for updates at start** (`main.rs@v0.16.0:567`); `ui.discord` opens `https://discord.gg/artcraft` in the browser (`commands.rs@v0.16.0:766-768`); Cmd+click on a link opens http/https/mailto (`wordcraft/crates/ui-egui/src/canvas/input.rs@v0.16.0:328-341`); **printing**: `ui.printSubmit`/`ui.print` (physical printer), `file.print`, `mailings.printDocuments`; **speech**: `readAloud.playPause`, `review.readAloud` run macOS `say` (`wordcraft/crates/engine/src/speech.rs@v0.16.0:17-19`); `ui.zotero.*` / `references.*` Zotero talk to a local Zotero on port 23116 (`wordcraft/docs/zotero.md@v0.16.0:94`); `references.researcher` is a stub (offline, `wordcraft/crates/engine/src/cmd/citations.rs@v0.16.0:89-93`); `file.share` only opens Save As (`specs.rs@v0.16.0:161-164`). No microphone/camera (`tools.dictate` is in the catalog but not a command).
- **Preference changes**: `file.options {…}` (author, region, dictionariesFolder, userTemplatesFolder, addWords…), `file.setAuthor`, `review.language {default:true}`, `review.language.preferred`, `tools.autocorrect`, `tools.customizeKeyboard`, `tools.customizeRibbon`, `ui.language`, `ui.theme`, `ui.interfaceSize`, `ui.paneDock`, `ui.startScreen`, `ui.displayServer`, `file.privacyOptions`, `file.printMarkup`. `ui.makeDefaultApp` is always refused for agents (`commands.rs@v0.16.0:756-765`).

## 7. `wordcraft-cli mcp`

- `mcp [--connect HOST:PORT | --author NAME] [--automation-read-root DIR] [--automation-write-root DIR]` (checked `--help`). Headless by default (in-process session, starts with one blank document); `--connect` bridges to the app (key from `WORDCRAFT_CONTROL_KEY` or `<settings>/control-key.local-<port>`, so give the CLI the **same `WORDCRAFT_PROFILE_DIR`** as the app). It sends the key only to `127.0.0.1` (`localhost` → 127.0.0.1) (`control-protocol.md@v0.16.0:44-51`).
- After a transport failure the bridge **sends the request once more on a new connection** (not after an unreadable reply); on `unauthorized` it re-reads the key once (`wordcraft/crates/mcp/src/backend.rs@v0.16.0:200-260`).
- 17 tools, headless and connected alike (checked `tools/list`): `list_commands`, `execute {command, params?, doc?}`, `batch {commands, keepGoing?, doc?}`, `new_document {template}`, `open_document {path, password?}`, `save_document {path?, doc?}`, `type_text {text, paragraphs?, doc?}`, `select_text {text, occurrence?, doc?}`, `get_text`, `inspect_document`, `render_page {page?, scale? (default 1), doc?}`, `list_documents`, `parity`, and app-only `screenshot`, `click`, `key`, `ui_inspect` (headless: "`ui.screenshot` needs the desktop app …", checked).
- Other subcommands: `convert <in> <out>`, `info`, `text`, `inspect`, `render <file> <out.png> [--page N] [--scale S]`, `run [--file|--template] [--script FILE|-] --cmd 'id={json}' [--save OUT…] [--print] [--author]`, `commands [--json]`, `parity`, `zotero` (checked `--help`). `run` saves several outputs (docx + pdf) in one call (`mcp.md@v0.16.0:21-43`).

## 8. Fonts and text

- Text: `text.insert {text, raw?, paragraphs?}` (≤ 10 000 lines), `text.newParagraph`, `edit.paste {text|html|rtf}`, `document.setText`, `edit.replaceAll {text, with}`, `select.text`/`select_text`, `select.all`.
- Fonts: `format.font {name, eastAsia?}`, `format.size {size}`, `format.set {props: CharProps}` (`font`, `size`, `bold`, `color`, `fontCs`, `fontEa`…), `styles.modify {style, chr?, para?}`, `para.style {style}`, `styles.apply` (`mcp.md@v0.16.0:196-273`).
- **Font list**: `font.list {all:true}` → `{families: [...], folder, fonts}` — 1956 families on this Mac incl. hidden `.`-prefixed ones (checked with wordcraft-cli run); `font.list {}` → only added fonts. `font.missing` → fonts the view substitutes (`shownAs`, `metricCompatible`). `font.add {path|data}`, `font.remove {family}`, `font.loadSystem`. An unknown font name in `format.font` is accepted silently (checked: `Inter`).

## 9. Delivery use (agency / product team)

- **Proposal / SOW / contract**: `.docx` + `.pdf` — `file.new` or `file.newFromTemplate`, `insert.coverPage {title, subtitle, author}`, `para.style`, `references.toc`, `insert.header`/`insert.footer`/`insert.pageNumber`, `design.watermark {text:"DRAFT"}`, `file.saveAs .docx` + `file.exportPdf`.
- **One-pager / case study / press release PDF**: `styles.modify` for brand fonts/colours, `insert.picture {path, width}`, `insert.textBox`, `insert.shape`, `layout.pageSetup`, `file.exportPdf`; preview PNG via `file.exportPng {page, scale}`.
- **Pricing table + chart**: `insert.table {rows, cols, style}` or `insert.spreadsheet {csv}`, `insert.chart {type, data, title}` → PDF/DOCX (no XLSX/PNG-chart export on its own).
- **Redlines / copy-edit**: `file.setAuthor {name:"Claude (copyedit)"}`, `review.trackChanges {value:true}`, `review.newComment`, `review.compare {path, original}` → DOCX with tracked changes, PDF with `markup:true`.
- **Mail merge**: letters, labels, envelopes — `mailings.start {kind}`, `mailings.recipients {path: .csv|.xlsx}`, `mailings.insertField`, `mailings.finish {path}`; `mailings.labels`, `mailings.envelopes`.
- **Fillable forms**: `developer.*` content controls + `file.protect {mode}`/`review.restrict {mode:"forms"}`.
- **Format conversion**: Markdown/HTML/ODT/RTF → DOCX/PDF (`wordcraft-cli convert`, or `file.open` + `file.saveAs`); booklet print PDF `file.printPdf {pagesPerSheet:"booklet"}`.

**Pitfalls for an agent**
- Every channel request needs the key; the key file vanishes on quit and changes on each start; a wrong key **closes** the connection; connect and authorise within 30 s.
- Port 7981 is DesignCraft's in CraftCrew; pass `--control 7983` (separate arg, not `--control=`).
- `file.save`/`file.exportPdf`/`file.exportPng` **without `path`** open a dialog in the app instead of failing (`{"saved":false}` / `{"exported":false}`); always pass `path`. Saves overwrite without asking.
- Saving to pdf/png/md/txt/html is a copy: the doc stays dirty, so `app.quit`/`file.close` are then refused.
- `file.new`/`file.open` open new windows; screenshots/clicks hit only the active window; use `doc` ids.
- Paper follows the system region (Letter here): set `WORDCRAFT_REGION` or `layout.pageSetup` for A4.
- Unknown params and CharProps fields are ignored, not errors: read back with `inspect_document`/`document.inspect`.
- `review.trackChanges` without `value` toggles (turns tracking off in a doc saved with it on) (`mcp.md@v0.16.0:45-52`).
- `ui.key`/`ui.text` return `{queued:true}` before the edit happens (`control-protocol.md@v0.16.0:142-144`).
- Charts and SmartArt may not survive a DOCX round trip; PDF export can drop fonts/pictures it can't embed (`README.md@v0.16.0:192`, `:225-227`). Alpha software.
- No SVG import, no SVG/EPUB/PPTX/XLSX export.

## 10. Gaps / uncertainties

- The GUI app was not run: the key flow, `app.quit` refusal and screenshot failures are from code and docs only.
- Whether the startup update check (`main.rs@v0.16.0:567`, external `craft_update` crate) shows a modal on launch, and whether any env var turns it off: not visible in this repo.
- Where the shared font store (language packs, downloaded fonts) lives on macOS and which env var moves it: in the external `craft-font-catalog` crate (`wordcraft/crates/engine/src/packs/store.rs@v0.16.0:7`, `:30`); not confirmed.
- No explicit connection cap: many simultaneous connections are accepted (one thread each); behaviour under load unknown.
- `engine.commands` of the running app = the 656 headless commands (with `enabled`, without `mutates`) + 4 print commands; app-only `ui.*` commands are **not** listed there, so a capabilities diff will not see them.
- DMG volume name and the exact Linux tar.gz top folder name (`$BASENAME`) not checked beyond `package.sh`.
