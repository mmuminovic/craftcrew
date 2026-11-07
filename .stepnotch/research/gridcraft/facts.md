# GridCraft 0.17.0: facts for CraftCrew

Sources: `gridcraft/<path>@v0.17.0:<line>` is the shallow clone at tag `v0.17.0`
(`https://raw.githubusercontent.com/storytold/gridcraft/v0.17.0/<path>`). "checked with …" means the
official `gridcraft-cli` 0.17.0 (from the release zip) ran headless, with `HOME` set to a scratch folder
and `GRIDCRAFT_NO_PREFS=1`. The GUI app was never launched. The repo was only read (cat, sed, grep, git grep).
The raw outputs are in `<scratchpad>/cli/gridcraft/{commands.json,tools.json,commands-cli.json}`.

## 1. Identity

- **What it is:** a spreadsheet app, "an Excel clone": formulas (500+ functions, dynamic arrays, LAMBDA),
  tables, charts, PivotTables, Solver, macros, xlsx/csv/ods/xlsb import. "Every ribbon button, menu
  item, dialog, keystroke and mouse gesture is a command that agents can run over a JSON control channel,
  an MCP server, or the CLI" (`gridcraft/README.md@v0.17.0:98-105`). The MCP server's own instructions say
  "GridCraft is a spreadsheet app (an Excel clone)" (checked with gridcraft-cli mcp `initialize`).
- **Version:** `0.17.0` (`gridcraft/Cargo.toml@v0.17.0:7`). Release `GridCraft v0.17.0`, tag `v0.17.0`,
  published **2026-11-06T20:21:45Z**, `target_commitish` = **`a6a6a49a0415087474251b08e887a3581fab9e14`**
  (`api.github.com/repos/storytold/gridcraft/releases/tags/v0.17.0`, read 2026-11-07). Clone HEAD is the
  same commit (`git log -1`: 2026-11-06 20:31:38 +0100).
- **Release assets** (same API): `gridcraft-0.17.0-macos-universal.dmg`, `gridcraft-cli-0.17.0-macos-universal.zip`,
  `SHA256SUMS.txt` (+ `.asc`, `release-signing-key.asc`), Linux `x86_64`/`aarch64`/`riscv64` `.tar.gz`
  (+ deb/rpm; AppImage/flatpak/pkg.tar.zst for x86_64 and aarch64 only), Windows `x64`/`x86`/`arm64` `.msi` and
  `-portable.zip`, FreeBSD `x86_64`/`aarch64` tar.gz, `gridcraft-web-0.17.0.zip`. The CLI zip's SHA-256 matched
  `SHA256SUMS.txt` (d7926158…). So every package CraftCrew's `releases.rs` pattern expects exists.

## 2. CatalogEntry values

| field | value | source |
|---|---|---|
| bundle | `GridCraft.app` | `gridcraft/packaging/macos/package.sh@v0.17.0:116-118`, `:148` |
| bundle_id | `ai.storyteller.gridcraft` | `gridcraft/packaging/macos/Info.plist.in@v0.17.0:39-40` |
| executable | `GridCraft` (`Contents/MacOS/GridCraft`) | `Info.plist.in@v0.17.0:37-38`; `package.sh@v0.17.0:118` |
| cli | `gridcraft-cli`, **separate zip** `gridcraft-cli-<v>-macos-universal.zip` holding the folder `gridcraft-cli-<v>-macos-universal/` (binary + licence files + README). It is not in the `.app` | `package.sh@v0.17.0:5`, `:44`, `:172-179`; checked by unzipping the 0.17.0 zip |
| port flag / env | `--control <port>` / `GRIDCRAFT_CONTROL_PORT`. The flag wins because it is parsed after the env. A port that does not parse gives no channel | `gridcraft/apps/gridcraft/src/main.rs@v0.17.0:274`, `:281-284` |
| documented port | **7979** (`gridcraft --control 7979`), **the same as VectorCraft**. The app has no built-in default. The MCP/CLI docs also use 7979 | `gridcraft/docs/control-protocol.md@v0.17.0:6`; `gridcraft/docs/mcp.md@v0.17.0:12`, `:19` |
| default_port (proposal) | **7983**. It is free among 7979/7878/7980/7981/9877/9876/7982/7801, and `grep 798[3-9]` finds nothing in CraftCrew `crates/` or `docs/` | — |
| token | **required, auth-first, cannot be turned off.** The first line on every connection must be `{"id":…,"method":"auth","params":{"token":"…"}}` → `{"id":…,"ok":true,"result":{"authenticated":true}}`. Anything else (a wrong token, another method, non-JSON, no line within **10 s**, a line over **4 KiB**) gets `{"ok":false,"error":"authentication required"}` **without `id`**, and the connection closes | `control-protocol.md@v0.17.0:9-30`; `gridcraft/apps/gridcraft/src/control_server.rs@v0.17.0:24-29`, `:113-126`; `gridcraft/crates/mcp/src/control_auth.rs@v0.17.0:15-21`, `:56-69` |
| token source | (a) **env `GRIDCRAFT_CONTROL_TOKEN`** (preferred) or flag `--control-token <t>` (visible in `ps`), at least 16 chars after trim. A shorter one makes the channel fail to start (logged only). With a chosen token, **no file is written**. (b) Otherwise the app makes 256 random bits (64 hex) and writes `control-<port>.token` (mode 0600, folder 0700) to `$XDG_RUNTIME_DIR/gridcraft/`, else **`$HOME/.cache/gridcraft/`** (this is the macOS case), on Windows `%USERPROFILE%\.gridcraft\`. The path is printed on stderr. **There is no `--control-token-file` flag and no token-file env.** | `control_server.rs@v0.17.0:57-73`; `control_auth.rs@v0.17.0:71-82`, `:107-140`; `main.rs@v0.17.0:3`, `:275`, `:285-288` |
| client token lookup | `gridcraft-cli send` / `mcp --connect` use `GRIDCRAFT_CONTROL_TOKEN` if set, else the token file **for that port under the client's own `HOME`/`XDG_RUNTIME_DIR`** | `control_auth.rs@v0.17.0:89-104`; `control-protocol.md@v0.17.0:28-30` |
| automation roots | **none**: not on the channel, not in `mcp`, no env. `git grep -i 'automation.root\|AUTOMATION_\|read_root'` finds nothing. The only file guard is the macro/script sandbox (§6) | repo-wide grep at v0.17.0 |
| profile env | **none.** Settings (`ui.json`) and `logs/` go to `$HOME/Library/Application Support/GridCraft` (macOS), `%APPDATA%\GridCraft`, `$XDG_CONFIG_HOME/gridcraft`. Only another `HOME` moves them. `GRIDCRAFT_NO_PREFS` (any value) reads and writes no preferences and keeps no log file (it logs to stderr) | `main.rs@v0.17.0:80-97`, `:298-312`; `README.md@v0.17.0:160-166` |
| other envs | `GRIDCRAFT_NO_NATIVE_MENU` (no macOS menu bar), `GRIDCRAFT_WAYLAND` (Linux), `GRIDCRAFT_PROFILE` (timing logs), `RUST_LOG` | `main.rs@v0.17.0:37`, `:353-357`; `gridcraft/crates/calc/src/recalc.rs@v0.17.0:308` |
| mcp mode | `gridcraft-cli mcp --connect <PORT\|HOST:PORT>` (a bare number means `127.0.0.1:N`) → `McpMode::Connect`. There is no `--bridge` or `--attach` | `gridcraft/apps/gridcraft-cli/src/main.rs@v0.17.0:527-551`; `gridcraft/crates/mcp/src/lib.rs@v0.17.0:32-34` |
| quit | method **`app.quit` does not ask**: it sets `allow_close` and closes, and unsaved work is lost ("Programmatic calls never open dialogs: quitting from here doesn't ask about unsaved work"). There is no engine command `app.quit`. **A macOS quit (Apple Quit event, i.e. `osascript … quit`) asks** about each unsaved workbook in its window (`request_quit` → `saveChanges`). → **`Quit::MethodIfClean`**: `ui.inspect` gives `documents[].dirty` and `window.list` gives `[].dirty` | `gridcraft/crates/ui-egui/src/control.rs@v0.17.0:494-499`, `:157`; `gridcraft/apps/gridcraft/src/apple_events.rs@v0.17.0:48-54`; `gridcraft/crates/ui-egui/src/app/quit.rs@v0.17.0:6-52`, `:88` |
| jobs | **false.** No `jobs.*` and no `wait:false`. The only polled work is printer discovery/submission (`ui.printSettings` → `discovering`/`busy`) and `ui.screenshot`, which replies asynchronously with a `request` token | `control-protocol.md@v0.17.0:41-44`, `:150-161` |
| screenshot_focus | **false**: `ui.screenshot {path?}` has no `focus`. It captures a hidden or occluded window. A minimized one stays queued until restored, else it fails after the 8 s timeout. Without `path` the reply is base64 | `control-protocol.md@v0.17.0:71`; `control.rs@v0.17.0:477` |
| closes_idle | **false**. After `auth` the read timeout is cleared (`set_read_timeout(None)`), so an authenticated connection is never closed for idling | `control_server.rs@v0.17.0:124`, `:222-272` |
| connection limits | No cap on authenticated connections. At most **16 connections waiting to authenticate**; past that a new one is closed before anything is read. Request line ≤ **64 MiB**. Reply deadline **60 s**: a request not yet started is abandoned and never runs (`timed out waiting for the UI (is the window minimised?)`); a started one "may still finish" (#1914). A line that is not a JSON object with a string `method` (HTTP, bad UTF-8, too long) gets one error line **without `id`** and the connection closes. Blank lines are skipped | `control_server.rs@v0.17.0:23-29`, `:88-107`, `:187-219`, `:233-271`; `control-protocol.md@v0.17.0:46-48` |
| unknown CLI option (app) | **Treated as a file to open**: every argument other than `--control`, `--control-token`, `--sample`, `-psn_*` and `--version`/`-V` goes to `files` and is opened like File › Open, with an error shown in the window. `--control=PORT` is not understood (it becomes a "file") | `main.rs@v0.17.0:270-296`, `:330-333` |
| unknown option (cli) | `gridcraft-cli … --bogus` → `unknown option --bogus`, exit 1 (checked with gridcraft-cli mcp --bogus) | `gridcraft-cli/src/main.rs@v0.17.0:101-128` |
| unknown command params | **Ignored**: `home.bold {"range":"A1:B1","bogus":1}` ran (checked with gridcraft-cli run). Unknown keys are checked only inside some nested objects, e.g. a shape's `style` | `gridcraft/crates/engine/src/cmd/insert.rs@v0.17.0:1523-1532` |
| unknown method / command | `unknown method \`x\``; `engine.execute` with a bad id → `unknown command \`x\`` | `control.rs@v0.17.0:501-502`; checked with gridcraft-cli run --cmd nonexistent.cmd |

**What the code needs (not in the current enums):** GridCraft is auth-first like PhotoCraft, but it takes
the token **only from `GRIDCRAFT_CONTROL_TOKEN` (or `--control-token`)**. Today `manage.rs` passes
`--control-token-file <path>` for `TokenStyle::AuthFirst` (`crates/craft/src/manage.rs:199-201`), and GridCraft
would try to **open that path as a workbook**, then make its own token. Set `token_env:
Some("GRIDCRAFT_CONTROL_TOKEN")`, `token_file_env: None`, and use a new style (e.g. `AuthFirstEnv`) or a
per-app branch that **sets the env** for the app and for `gridcraft-cli mcp --connect` instead of the flag.
CraftCrew's auth line `{"id":"auth","method":"auth",…}` is accepted, because the id is echoed back
(`control_auth.rs@v0.17.0:64-65`). A refusal comes back without `id`.

## 3. Control channel methods

Dispatch is in `gridcraft/crates/ui-egui/src/control.rs@v0.17.0:246-505`; the table is in `control-protocol.md@v0.17.0:50-74`.

| method | params | notes |
|---|---|---|
| `auth` | `{token}` | must be the first line (§2) |
| `engine.execute` (aliases `command`, `ui.menu.invoke`) | `{command` (or `id`)`, params, window?, doc?}` | `:250-258`. `ui.menu.invoke` is **the same path**, not a menu click. A command that queues a UI request still opens it in the GUI (§9 pitfalls) |
| `engine.commands` | `{search?}` | the engine list plus **18 UI-only commands** (`ui.ribbonTab`, `app.checkForUpdates`, `view.collapseRibbon`, `view.expandFormulaBar`, `ui.pythonMode`, `view.darkMode`, `view.theme`, `view.animations`, `options.autoComplete`, `options.highlightActiveRow`, `view.interfaceScale`, `ui.dialog`, `ui.backstage`, `ui.printSettings`, `ui.printSubmit`, `app.language.set`, `app.language.english`, `app.language.japanese`), each marked `"ui": true` (`:259-297`) |
| `engine.journal` | — | replayable command log (passwords left out; ≤10,000 entries / 64 MB) |
| `document.inspect`, `sheet.read {range?, sheet?, formulas?, formatted?}`, `cell.get {cell?}`, `selection.stats` | | read-only; they run directly in the engine (`:299`) |
| `window.list` | — | an engine command that can be called as a method: `[{window, doc, index, title, dirty, active, hidden}]` |
| `ui.inspect` | — | ribbon, editor, `dialog {name,title,values,tab}`, `backstage`, `message`, `selectedObject`, `documents [{title, dirty}]`, `activeDocument`, `windows`, `activeWindow`, `perf` (`:141-162`) |
| `ui.ribbon {tab}`, `ui.set {dark?, formulaBar?, ribbonCollapsed?, animations?}` | | `ui.set` changes saved UI preferences |
| `ui.dialog {name,…}`, `ui.dialog.set {field, value}`, `ui.dialog.confirm`, `ui.dialog.cancel`, `ui.message.dismiss` | | in-app (egui) dialogs, not native ones |
| `ui.object.select {id?, kind?}` | | `kind`: chart, image, shape, equation, slicer, control |
| `ui.edit.begin {text?}`, `ui.edit.text {text}`, `ui.edit.commit {move?}`, `ui.edit.cancel` | | cell editor |
| `ui.key {key, shift?, cmd?, alt?, ctrl?}`, `ui.text {text}` (≤1 MiB), `ui.click`/`ui.move {x, y, button?, count?, …}`, `ui.drag {x, y, toX, toY, steps?}`, `ui.cell.click {cell}`, `ui.cell.drag {from, to}` | | synthetic input. All share a budget of 10,000 queued events / 8 MiB |
| `ui.resize {width, height}`, `ui.focus` | | window |
| `ui.screenshot {path?}` | | PNG. At most 4 outstanding; 8 s deadline; every reply carries `request` |
| `app.open {path, password?}` | | `file.open` plus UI follow-up. It never opens a dialog, and a password-protected file without `password` is an error |
| `app.save {path?}` | | `file.save {path}` (§9: without a path the native Save panel may open) |
| `app.quit` | — | does not ask (§2) |
| *any command id* (e.g. `home.bold`) | its params `+ window?/doc?` | runs that command (`:501`) |
| via `engine.execute` only | `ui.pythonMode {on?}`, `ui.backstage {page?}`, `view.theme {mode}`, `app.language.set {language}` | `control-protocol.md@v0.17.0:69-70`, `:121-136` |

Headless (`gridcraft-cli mcp` without `--connect`), every `ui.*` method answers "no UI in headless mode…"
(`gridcraft/crates/mcp/src/headless.rs@v0.17.0:9`, `:72`).

## 4. Headless command list

- **Use the MCP tool `list_commands`** (`tools/call`, `arguments: {}` or `{search}`). The result is one text
  block holding a **JSON array** of `{id, label, menu: [string…], params: string, shortcut: string|null,
  shortcut_mac: string|null, enabled: bool, disabled_reason: string|null}`. **Got 385 commands**, 6 of them
  disabled in a blank book (`edit.undo`, `edit.redo`, `edit.pasteSpecial`, `home.insertCopiedCells`,
  `review.previousComment`, `review.nextComment`). Checked with gridcraft-cli mcp, saved to `cli/gridcraft/commands.json`.
- Alternative: **`gridcraft-cli commands --json`** gives the same 385 ids as a JSON array of `{id, label, menu,
  params, shortcut}` (no `enabled`) (checked; saved as `cli/gridcraft/commands-cli.json`;
  `gridcraft-cli/src/main.rs@v0.17.0:465-486`). Without `--json` it prints a text table.
- → `headless_list(GridCraft) = HeadlessList::Tool("list_commands")`. `menu` is already a list.
- The running app's `engine.commands` should give 385 + 18 UI commands = **403** (derived from the code, not
  checked against a live app).
- By prefix: home 64, data 41, formulas 32, view 30, edit 26, pivot 22, review 21, insert 20, pageLayout 16,
  table 14, file 13, chart 12, sheet 10, macro 9, selection 8, automate 7, arrange 6, control 5, draw 5, slicer 4,
  window 3, cell 3, range 3, object 3, python 2, and 1 each of shape, link, equation, document, history, app.
- `tools/list` → 22 tools, saved to `cli/gridcraft/tools.json` (§7). `resources/list`: `gridcraft://workbook`,
  `gridcraft://commands`, `gridcraft://functions`. `prompts/list` is empty (`mcp.md@v0.17.0:69-75`).

## 5. Document commands (through `engine.execute`)

| action | id and params | exists? |
|---|---|---|
| new | `file.new {sample?: budget\|sales\|grades}` → `{index, title}` (a new workbook "BookN") | yes (`gridcraft/crates/engine/src/cmd/file.rs@v0.17.0:10`, `:34-44`) |
| open | `file.open {path}` \| `{name, base64}`, `+ password?`, `csvAsText?`. Reads xlsx, xlsm, xls (import), xlsb and ods (data import only: saved values, no formatting), csv, tsv, txt, json, html (first table). Imports and decrypted books get **no save path**. A path that is already open is only switched to, not reloaded | yes (`file.rs@v0.17.0:11`, `:46-94`; `gridcraft/docs/cli.md@v0.17.0:6-17`) |
| save | `file.save {path?}`: xlsx by default; `.csv/.tsv/.json/.html/.pdf` by extension. Only **xlsx and json** become the document's file and clear `dirty` | yes (`file.rs@v0.17.0:12`, `:109-145`) |
| save as | `file.saveAs {path}` (`.xlsx`, `.csv`, `.tsv`, `.json`, `.html`, or `.pdf` = the active sheet). The native format is **`.xlsx`** (GridCraft JSON `.json` is also lossless). `.docx` etc. → `unknown file format. Save as .xlsx, .csv, .tsv, .json or .html.` | yes (`file.rs@v0.17.0:13`, `:147-153`; checked with gridcraft-cli run) |
| export PDF | `file.exportPdf {path?, sheets?: active\|all, range?: "A1:F40", fitToPage?: bool}` → `{pages, bytes, path}`, or base64 without `path`. It follows Page Setup (`pageLayout.*`, `printArea`, `printTitles`) | yes (checked: 2 pages for a sheet with a chart) |
| export CSV | `file.exportCsv {path, sheet?, values?: bool}` (displayed text; `values:true` gives raw, full-precision, ISO dates). `.csv` is appended when missing | yes (`file.rs@v0.17.0:16`, `:186-200`) |
| export HTML | `file.exportHtml {path}` (charts and pictures inline as SVG at their anchors) | yes (`file.rs@v0.17.0:17`; `gridcraft/docs/file-format-parity.md@v0.17.0:3`) |
| export TSV / JSON | `file.saveAs {path: "x.tsv" \| "x.json"}` | yes (checked) |
| bytes | `file.saveBytes {format?: xlsx\|csv\|tsv\|json\|html}` → base64, writes nothing | yes |
| print to PDF | `file.print {path?, sheets?, range?, fitToPage?}` → PDF base64 (and a file with `path`). It does not spool | yes (`gridcraft/crates/engine/src/cmd/print.rs@v0.17.0:194-202`) |
| **PNG/JPEG/SVG export** | **none.** No command renders a sheet or chart to an image. The only image is `ui.screenshot` of the whole window (desktop only) | no |
| XLSX→ODS/XLS/XLSB/DOCX/PPTX | **none** (ODS/XLS/XLSB are import-only) | no |
| import data | `data.getData {path \| text}` (CSV/TSV/JSON array of objects → table on a new sheet); `data.fromTextCsv {path \| text, delimiter?, sheet?}` | yes |
| place a picture | `insert.picture {path? \| base64?, mime?, at?: "B2", width?, height?, alt?, mode?, placement?: cell\|overCells}` → `{image}`. **PNG and JPEG** (the UI picker offers only these; cell pictures check PNG/JPEG). A floating picture is **not validated**: an SVG was accepted and labelled `image/jpeg`. ≤64 MB floating, ≤16 MiB in-cell | yes (`insert.rs@v0.17.0:1103-1150`; `gridcraft/apps/gridcraft/src/main.rs@v0.17.0:182-187`; checked) |
| other objects | `insert.chart {range, type, subtype?, title?, at?, width?, height?}`, `insert.table`, `insert.sparkline`, `insert.shape`, `insert.textBox`, `insert.icons`, `insert.equation {latex}`, `insert.pivotTable`, `insert.pivotChart`, `insert.slicer`, `pageLayout.background {path}` | yes |
| close | `file.close {force?, document?}`; `window.close {window?, doc?, force?}` | yes |
| quit | method `app.quit` (does not ask) | method |

**Adapter proposal:** new `file.new`; open `file.open {path}` (or method `app.open`); export
`file.exportPdf {path, sheets:"all"}`, or `file.saveAs {path}` with `.csv/.html/.json/.tsv`; import
`insert.picture {path, at}` (PNG/JPEG) or `data.getData {path}` (CSV/JSON); save as `file.saveAs {path}` (`.xlsx`).
Methods `app.open`/`app.save` exist, but `app.export` does not.

## 6. Risky actions

- **Quitting:** method `app.quit` (drops unsaved work, keeps no recovery copy). `ui.key` Cmd+Q or Cmd+W go through the
  guarded path and ask (`quit.rs@v0.17.0:6-33`).
- **Closing without saving:** `file.close {force:true}` (with `document:true`: every window of the workbook);
  `window.close {force:true}`. Without `force`, a dirty workbook gets `{closed:false, dirty:true}` and **the
  Save Changes dialog opens in the GUI** (`file.rs@v0.17.0:166-182`, `:262`). `automate.stopAction` rolls back a
  running action. `edit.undo` with `steps` is plain history.
- **Writing over files: no `overwrite` flag anywhere; every write replaces the file silently** (atomic temp
  file + rename, `gridcraft/crates/engine/src/io.rs@v0.17.0:937-970`). A second `file.saveAs` over `p.xlsx`
  replaced it with an empty book (checked). The commands that write: `file.save {path}`, `file.saveAs`,
  `file.exportPdf {path}`, `file.exportCsv`, `file.exportHtml`, `file.print {path}`, methods `app.save {path}`
  and `ui.screenshot {path}`, plus `macro.run`/`control.press`/`automate.runScript` when they run approved file steps.
  (`overwrite`/`replace` flags exist only for cells and objects inside the workbook: `range.move {overwrite}`,
  `macro.save {replace}`, `macro.run {overwrite, onConflict}`, `data.solverSaveModel {overwrite}`, `pivot.* {replace}`.)
- **Deleting files:** **no command deletes files.** Destructive inside the book: `home.deleteSheet`,
  `home.deleteRows/Columns/Cells`, `edit.clear*`, `object.delete`, `chart.delete`, `pivot.delete`, `macro.delete`,
  `automate.deleteScript`, `formulas.deleteName {force}` (also GridCraft's hidden `_gc_`/`_sc_` names),
  `formulas.calculationOptions {precisionAsDisplayed:true}` (rounds every constant permanently).
- **Reading files:** `file.open`, `app.open`, `data.getData {path}`, `data.fromTextCsv {path}`, `insert.picture {path}`,
  `pageLayout.background {path}` (the only callers of `io::read_file`, `git grep 'read_file('` at v0.17.0).
- **Macros/scripts/code:** `macro.run`, `macro.debug`, `macro.save`/`record`, `control.press`, `insert.button
  {macro|command}`, `automate.runScript {trusted?}`, `automate.trustScripts`, `automate.newScript`/`recordActions`.
  Macros are declarative command lists, not native code. File steps need the command in the macro's
  `permissions`, and a macro that touches files or came with a file needs `approve: true`. Other steps run in a file
  sandbox (`gridcraft/docs/macros.md@v0.17.0:5-11`, `:109-123`). Scripts refuse steps that reach outside
  the book (`file.*`, `link.*`, any `path`) (`automate.runScript` params, commands.json). **VBA in .xlsm is kept and
  never run** (`macros.md@v0.17.0:372`). **Python cells never run** in this build (`python.set` stores
  code, and the cell shows `#BLOCKED!`) (`gridcraft/crates/engine/src/cmd/python.rs@v0.17.0:1-3`).
- **Reaching outside:**
  - `ui.printSubmit` sends the print-ready PDF to a **real printer** without a dialog;
  - `ui.printSettings {refresh:true}` discovers printers (`control-protocol.md@v0.17.0:148-161`);
  - `app.checkForUpdates` makes a network check (api.github.com);
  - **a background update check runs at every start** (`main.rs@v0.17.0:320`; craft-libs `crates/update/src/updater.rs@c5a1cbf:129-131`, `source.rs:86-88`). No env var turns it off (see §10);
  - `link.open {url}` with http/https/mailto **is refused programmatically** (`LinkPolicy::Confirm` is the default; the user must click and confirm). Other schemes are always refused (`gridcraft/crates/engine/src/links.rs@v0.17.0:20-28`; `insert.rs@v0.17.0:1372-1379`);
  - `insert.link` only stores a link;
  - no mail, microphone or camera;
  - opening another app happens only through confirmed link clicks (`open`/`xdg-open`, `main.rs@v0.17.0:211-229`).
- **Preferences** (saved in `ui.json` unless `GRIDCRAFT_NO_PREFS`): `ui.set`, `view.theme`, `view.darkMode`,
  `view.animations`, `view.interfaceScale`, `view.ruler`, `options.autoComplete`, `options.highlightActiveRow`,
  `app.language.set/english/japanese`, `view.collapseRibbon`. **AutoSave** (saves a dirty `.xlsx` with a path every
  ~2 s) is a UI preference toggled only by a click (title bar / Options); no command turns it on
  (`gridcraft/crates/ui-egui/src/app/files.rs@v0.17.0:104-127`).
- **Protection / secrets:** `review.protectSheet/protectWorkbook/allowEditRanges {password}`, and `file.open {password}`
  (left out of the journal).

## 7. `gridcraft-cli mcp`

- `gridcraft-cli mcp [--connect PORT] [--in FILE | --sample NAME]`. No other flags: no roots, no headless
  switch, no `--bridge`/`--attach` (checked with gridcraft-cli --help; `gridcraft-cli/src/main.rs@v0.17.0:527-556`).
  JSON-RPC 2.0 over stdio, protocol `2025-06-18` (older versions are answered in their own) (`mcp.md@v0.17.0:3-5`).
- **Headless** (default): an in-process engine with one blank book (or `--in`/`--sample`). UI requests are
  dropped. There is **no file sandbox** (it reads and writes wherever the user can).
- **Connected**: `--connect` makes `Remote::connect`, which **needs the app running and the token at start**,
  else the server exits with `cannot connect to the GridCraft app at …`. Client socket timeout **30 s**. After a
  transport error it **retries the call once on a fresh connection**, so a call that timed out after 30 s
  (while the app's own deadline is 60 s) may run twice (`gridcraft/crates/mcp/src/backend.rs@v0.17.0:20-23`, `:33-46`, `:112-125`).
- **Tools (22):** `execute_command`, `list_windows`, `list_commands`, `inspect_workbook`, `read_range`, `write_range`,
  `set_cell`, `get_cell`, `evaluate_formula`, `select`, `format_range`, `insert_chart`, `create_table`,
  `sort_range`, `filter`, `open_workbook`, `save_workbook`, `new_workbook`, `undo`, `redo`, `screenshot` (listed
  headless too, but works only connected), `list_functions`. Checked with gridcraft-cli mcp tools/list; `mcp.md@v0.17.0:40-59`.
  The tools that act on a book take `window`/`doc`.
- Other CLI subcommands useful headless: `run [--in|--sample] --cmd 'id={json}'… --script f.jsonl --out FILE --print R`
  (the first failing step exits non-zero, and an unknown key in a script line is an error), `convert <in> <out>`
  (xlsx/csv/tsv/json/html/pdf), `info`, `cat`, `eval`, `check`, `functions --json`, `send <port> <method> [json]`
  (`gridcraft/docs/cli.md@v0.17.0:23-58`).

## 8. Fonts and text

- Cell text: `cell.set {cell, input}`, `range.setValues {range, values, parse?}`, `range.fill`, `edit.replace`.
  Objects: `insert.textBox {text}`, `shape.setText {id, text}`, `insert.shape {text}`, `chart.set {title}`,
  `insert.equation {latex}`, header/footer via `pageLayout.*`.
- Font: `home.fontName {range?, name}`, `home.fontSize {range?, size}`, `home.fontColor`, `home.bold/italic/underline/
  strikethrough/superscript/subscript`, `home.formatCells {style:{font…}}`, theme fonts
  `pageLayout.themeFonts {major, minor}` / `pageLayout.theme {majorFont?, minorFont?}`; MCP `format_range {fontName, fontSize, …}`.
- **There is no font-list command** (none in the 385, and none among the UI commands). The desktop font box
  scans installed fonts (`gridcraft/crates/ui-egui/src/fonts.rs@v0.17.0:1-11`) and otherwise offers a fixed list
  (`Aptos`, `Arial`, `Calibri`, `Cambria`, `Consolas`, `Courier New`, `Georgia`, `Helvetica`, `Segoe UI`, …;
  `gridcraft/crates/ui-egui/src/ribbon/home.rs@v0.17.0:587`). `home.fontName` accepts any name.
- **PDF export uses only the PDF base-14 fonts** (Helvetica/Times/Courier families + Symbol, not embedded); other
  scripts use a non-embedded Adobe-GB1 CID font (`gridcraft/crates/pdf/src/lib.rs@v0.17.0:3-7`, `:55-100`). So a
  "Georgia" or brand font in a cell **is not in the PDF**: it comes out as a sans/serif/mono stand-in.

## 9. Delivery use (agency / product team)

- **Pricing table / rate card XLSX + PDF:** `range.setValues`, `home.formatCells`/`numberFormat`, `insert.table`,
  `home.conditionalFormat`, then `file.saveAs {x.xlsx}` + `file.exportPdf {path, fitToPage:true}`.
- **KPI / campaign report workbook:** data from `data.getData {path: export.csv}`, then `insert.pivotTable`,
  `insert.pivotChart`, `insert.chart`, `insert.sparkline`, `insert.slicer`. Deliver as `.xlsx`, a PDF one-pager
  (`file.exportPdf {range, fitToPage}`), or a web-embeddable **HTML table with inline-SVG charts** (`file.exportHtml`).
- **Media plan / budget / ROI calculator:** formulas, `data.goalSeek`, `data.solver`, `data.scenarioAdd`, form controls
  (`insert.slider`/`spinButton`/`button`), `review.protectSheet`. Deliver `.xlsx`.
- **Forecast sheet** (`data.forecastSheet`), **A/B test / survey stats** (`data.analysisToolPak {tool: tTestUnequal|regression…}`).
- **Content calendar / launch checklist XLSX** (`insert.checkbox`, data validation, conditional formats).
- **Clean data feeds:** `file.exportCsv {values:true}` and `file.saveAs .json/.tsv` for other apps. CraftCrew
  transfers: CSV/HTML to DesignCraft/FigCraft, a chart via `ui.screenshot` (window crop) to PhotoCraft.
- **Pitfalls for an agent:**
  - **Port 7979 collides with VectorCraft.**
  - **Token:** a CraftCrew-isolated `HOME` puts the token file under that `HOME/.cache/gridcraft/`; a client with another `HOME` won't find it. Set `GRIDCRAFT_CONTROL_TOKEN` for both sides.
  - **No PNG/SVG export of charts or ranges;** only a whole-window `ui.screenshot`.
  - **PDF fonts** are base-14 stand-ins (§8). Brand fonts need the xlsx or HTML.
  - **Saves overwrite silently;** always pick a new path.
  - **`file.save`/`app.save` without a path** on an unsaved book, `file.saveAs {}` and `file.open {}` open the **native** Save/Open panel (rfd, synchronous), which blocks the UI thread and thus the whole channel until a human answers. Later requests time out after 60 s (`file.rs@v0.17.0:57`, `:113`, `:150`; `gridcraft/crates/ui-egui/src/app/commands.rs@v0.17.0:372-397`; `main.rs@v0.17.0:171-201`). Always pass `path`.
  - **`file.close` on a dirty book without `force`** opens the in-app Save Changes dialog.
  - `file.save` to `.csv/.html/.pdf` **leaves the book dirty** (only xlsx/json clear it), so a later macOS quit asks.
  - Imported `.ods/.xls/.xlsb` keep **values, not formulas or formatting**, and have no save path.
  - **Unknown params are ignored**, so a typo silently uses the default.
  - `range.setValues` parses strings by **en-US rules** (`05.04.2026` becomes a date); use `parse:false` for literal text.
  - `file.open` on a path that is already open **does not reload** it.
  - `insert.picture` accepts non-PNG/JPEG bytes **mislabelled** as JPEG.
  - **Python cells show `#BLOCKED!`;** VBA never runs.
  - A minimized window makes requests time out, and screenshots queue.
  - On macOS, closing the last book leaves the app running without a window (`gridcraft/crates/ui-egui/src/doc_windows.rs@v0.17.0:48-50`, `:139-147`).
  - The `mcp --connect` retry may double-run a slow command.
  - **The app starts with an update check (network)** and may show an update prompt.

## 10. Gaps / uncertainties

- The GUI was not launched: the desktop `engine.commands` count (403), the screenshot behaviour, and that a macOS
  `osascript quit` reaches `Event::Quit` (→ asks) are read from the code, not observed.
- The startup update check comes from the external `storytold/craft-libs` crate (`rev c5a1cbf`). `begin()` skips the check
  when `read_choice()` finds a stored choice (a pins file the launcher may write). I did not find an env var that
  disables it, and the pins-file location was not traced.
- Whether a `GRIDCRAFT_CONTROL_TOKEN` that fails the 16-char check is reported anywhere besides the log was not checked
  (the channel just doesn't start: `main.rs@v0.17.0:394-397`).
- An in-app dialog opened by a programmatic command (Save Changes, Sort, Format Cells…) does not block the channel,
  but whether such a dialog makes later commands refuse until `ui.dialog.cancel` was not tested.
- `file.print` / `ui.printSubmit` on the desktop: the doc says engine `file.print` "returns the PDF without spooling".
  I did not confirm that `engine.execute file.print` can never reach the Backstage/printer path (only
  `run_or_alert` does, `commands.rs@v0.17.0:101-108`).
- No published "Since" history: this is the first CraftCrew read of GridCraft (0.17.0 only).
