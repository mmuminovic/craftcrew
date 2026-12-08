# Fixtures for `fake-craft`

`<app>/commands.json` is the answer to `engine.commands` that `fake-craft --app <app>` returns: about ten real commands of that app, opening and exporting included. The shape is as in the real apps: `{id, label, menu, shortcut, params, enabled}`, and the commands from the UI table also have `"ui": true` (`vectorcraft/crates/engine/src/cmd/mod.rs:115-124`; `vectorcraft/crates/ui-egui/src/control.rs:73-79`).

The source of each command (paths relative to `~/Desktop/experiments/`, state as in `docs/APPS.md`). Where the UI command table has no description of the parameters, `params` is taken from `docs/APPS.md`.

## vectorcraft

| id | source |
|---|---|
| `file.new` | `vectorcraft/crates/engine/src/cmd/edit.rs:16` |
| `document.open` | `vectorcraft/crates/engine/src/cmd/fileio/mod.rs:81` |
| `document.save` | `vectorcraft/crates/engine/src/cmd/fileio/save.rs:594` |
| `file.saveAs` | `vectorcraft/crates/engine/src/cmd/fileio/save.rs:603` |
| `document.export` | `vectorcraft/crates/engine/src/cmd/fileio/mod.rs:108` |
| `document.exportPdf` | `vectorcraft/crates/engine/src/cmd/fileio/pdf.rs:107` |
| `file.place` | `vectorcraft/crates/engine/src/cmd/place/mod.rs:55` |
| `file.close` | `vectorcraft/crates/engine/src/cmd/edit.rs:25` |
| `edit.undo` | `vectorcraft/crates/engine/src/cmd/edit.rs:40` |
| `shape.rectangle` | `vectorcraft/crates/engine/src/cmd/create.rs:12` |
| `file.revert` | `vectorcraft/crates/engine/src/cmd/fileio/save.rs:639` |

## photocraft

| id | source |
|---|---|
| `file.new` | `photocraft/crates/engine/src/commands.rs:342` |
| `file.open` | `photocraft/crates/ui-egui/src/menus.rs:35` |
| `file.save` | `photocraft/crates/ui-egui/src/menus.rs:36` |
| `file.saveAs` | `photocraft/crates/ui-egui/src/menus.rs:37` |
| `file.saveACopy` | `photocraft/crates/engine/src/file_cmds.rs:1358` |
| `file.close` | `photocraft/crates/engine/src/commands.rs:387` |
| `file.closeAll` | `photocraft/crates/engine/src/file_cmds.rs:1330` |
| `file.closeOthers` | `photocraft/crates/engine/src/file_cmds.rs:1331` |
| `file.placeEmbedded` | `photocraft/crates/engine/src/file_cmds.rs:1376` |
| `file.openAs` | `photocraft/crates/engine/src/file_cmds.rs:1367` |
| `file.export.layersToFiles` | `photocraft/crates/engine/src/file_cmds.rs:1458` |
| `layer.duplicate` | `photocraft/crates/engine/src/commands.rs:532` |

## lightcraft

| id | source |
|---|---|
| `library.import` | `lightcraft/crates/engine/src/cmd/library.rs:1367` |
| `library.importPreview` | `lightcraft/crates/engine/src/cmd/library.rs:1350` |
| `library.browse` | `lightcraft/crates/engine/src/cmd/browse.rs:218` |
| `photo.rate` | `lightcraft/crates/engine/src/cmd/library.rs:645` |
| `photo.delete` | `lightcraft/crates/engine/src/cmd/library.rs:756` |
| `photo.saveMetadataToFile` | `lightcraft/crates/engine/src/cmd/xmp.rs:79` |
| `export.contactSheet` | `lightcraft/crates/engine/src/cmd/export.rs:151` |
| `edit.undo` | `lightcraft/crates/engine/src/cmd/edit.rs:7` |
| `library.compact` | `lightcraft/crates/engine/src/cmd/library.rs:1447` |
| `activity.list` | `lightcraft/crates/engine/src/cmd/activity.rs:9` |
| `app.newLibrary` | `lightcraft/crates/ui-egui/src/menus.rs:193 (params: `docs/APPS.md` § LightCraft › Document commands)` |
| `app.openLibrary` | `lightcraft/crates/ui-egui/src/menus.rs:194 (params: `docs/APPS.md` § LightCraft › Document commands)` |
| `app.export` | `lightcraft/crates/ui-egui/src/menus.rs:213 (params: `docs/APPS.md` § LightCraft › Document commands)` |

## designcraft

| id | source |
|---|---|
| `file.new` | `designcraft/crates/engine/src/cmd/file.rs:15` |
| `file.open` | `designcraft/crates/engine/src/cmd/file.rs:20` |
| `file.save` | `designcraft/crates/engine/src/cmd/file.rs:24` |
| `file.saveAs` | `designcraft/crates/engine/src/cmd/file.rs:25` |
| `file.close` | `designcraft/crates/engine/src/cmd/file.rs:53` |
| `file.exportPdf` | `designcraft/crates/engine/src/cmd/export.rs:11` |
| `file.exportIdml` | `designcraft/crates/engine/src/cmd/interchange.rs:12` |
| `file.place` | `designcraft/crates/engine/src/cmd/file.rs:98` |
| `frame.create` | `designcraft/crates/engine/src/cmd/object.rs:30` |
| `file.revert` | `designcraft/crates/engine/src/cmd/file.rs:33` |

## effectcraft

| id | source |
|---|---|
| `file.newProject` | `effectcraft/crates/engine/src/commands/file.rs:710` |
| `file.open` | `effectcraft/crates/engine/src/commands/file.rs:712` |
| `file.save` | `effectcraft/crates/engine/src/commands/file.rs:713` |
| `file.saveAs` | `effectcraft/crates/engine/src/commands/file.rs:714` |
| `file.import` | `effectcraft/crates/engine/src/commands/file.rs:717` |
| `comp.new` | `effectcraft/crates/engine/src/commands/comp.rs:281` |
| `renderQueue.add` | `effectcraft/crates/engine/src/commands/render_queue.rs:997` |
| `renderQueue.render` | `effectcraft/crates/engine/src/commands/render_queue.rs:1048` |
| `file.closeProject` | `effectcraft/crates/engine/src/commands/file_more.rs:936` |
| `comp.saveFrameAs` | `effectcraft/crates/engine/src/commands/comp_more.rs:171` |

## filmcraft

| id | source |
|---|---|
| `file.newProject` | `filmcraft/crates/engine/src/commands.rs:844` |
| `file.open` | `filmcraft/crates/engine/src/commands.rs:1200` |
| `file.save` | `filmcraft/crates/engine/src/commands.rs:1178` |
| `file.saveAs` | `filmcraft/crates/engine/src/commands.rs:1182` |
| `file.import` | `filmcraft/crates/engine/src/commands.rs:1017` |
| `file.newSequence` | `filmcraft/crates/engine/src/commands.rs:873` |
| `file.exportMedia` | `filmcraft/crates/engine/src/commands.rs:1283` |
| `file.exportFrame` | `filmcraft/crates/engine/src/keyboard.rs:798` |
| `file.closeProject` | `filmcraft/crates/engine/src/clip_ops.rs:80` |
| `sequence.addEdit` | `filmcraft/crates/engine/src/commands.rs:1683` |

## figcraft

From the official repo (`storytold/figcraft`, release 0.6.0); `params` as the command's own
description says, shortened.

| id | source |
|---|---|
| `file.new` | `figcraft/crates/engine/src/cmd/file.rs:16` |
| `file.open` | `figcraft/crates/engine/src/cmd/file.rs:29` |
| `file.save` | `figcraft/crates/engine/src/cmd/file.rs:43` |
| `file.saveAs` | `figcraft/crates/engine/src/cmd/file.rs:44` |
| `file.export` | `figcraft/crates/engine/src/cmd/file.rs:45` |
| `file.exportFramesPdf` | `figcraft/crates/engine/src/cmd/file.rs:66` |
| `file.import` | `figcraft/crates/engine/src/cmd/file.rs:73` |
| `file.placeImage` | `figcraft/crates/engine/src/cmd/file.rs:80` |
| `file.close` | `figcraft/crates/engine/src/cmd/file.rs:81` |
| `file.revert` | `figcraft/crates/engine/src/catalog.rs:50` |
| `frame.create` | `figcraft/docs/control-protocol.md` (example session) |
| `shape.rectangle` | `figcraft/docs/control-protocol.md` (`engine.execute`) |
| `node.set` | `figcraft/docs/control-protocol.md` (`engine.execute`) |
| `edit.undo` | `figcraft/crates/engine/src/catalog.rs` |

## soundcraft

From the official repo (`storytold/soundcraft`, release 0.7.0, HEAD `f3a1948`); `params` as the
command's own description says, shortened.

| id | source |
|---|---|
| `session.new` | `soundcraft/crates/engine/src/cmd/file.rs:11` |
| `session.open` | `soundcraft/crates/engine/src/cmd/file.rs:12` |
| `session.save` | `soundcraft/crates/engine/src/cmd/file.rs:18` |
| `session.save_as` | `soundcraft/crates/engine/src/cmd/file.rs` |
| `file.import_audio` | `soundcraft/crates/engine/src/cmd/file.rs:62` |
| `file.bounce_mix` | `soundcraft/crates/engine/src/cmd/file.rs:87` |
| `file.bounce_stems` | `soundcraft/crates/engine/src/cmd/file.rs:88` |
| `track.new` | `soundcraft/crates/engine/src/cmd/track.rs` |
| `mix.instrument` | `soundcraft/crates/engine/src/cmd/instrument.rs:13` |
| `midi.note_add` | `soundcraft/crates/engine/src/cmd/midi.rs` |
| `mix.record_arm` | `soundcraft/crates/engine/src/cmd/mix.rs:43` |
| `transport.record` | `soundcraft/crates/engine/src/cmd/transport.rs:19` |
| `edit.undo` | `soundcraft/crates/engine/src/cmd/edit.rs` |

## `headless-commands.json`

What each app's real `<app>-cli` gives headless as its command list, the way
`craftcrew_craft::capabilities::headless_list` reads it: the first three commands and one save of
the real answer (releases of 2026-10-24, read with `HOME` and the profile variables in a scratch
folder), in its exact shape. The text of the `command_list` / `list_commands` tool of `<app>-cli
mcp` (headless), and for FigCraft the output of `figcraft-cli commands --json`. `fake-craft`
answers with it as `mcp` (headless) and as `commands --json`.

| app | from | shape |
|---|---|---|
| vectorcraft 0.16.0 | `command_list` | array, with `disabled_reason`, `host` |
| photocraft 0.15.1 | `command_list` | array, with `disabledReason`, `needsDocument`, `keywords` |
| lightcraft 0.13.0 | `command_list` | array, with `disabled_reason` |
| designcraft 0.12.0 | `list_commands` | `{"commands": [...]}` |
| effectcraft 0.16.0 | `list_commands` | array, `params` only where there are some, `why` |
| filmcraft 0.12.0 | `command_list` | array, with `defaultShortcut`, `shortcuts` |
| figcraft 0.10.0 | `figcraft-cli commands --json` | array, `menu` a string or null, `undoable` |
| soundcraft 0.12.1 | `list_commands` | array, with `disabled_reason` |

## deckcraft

From the headless list of `deckcraft-cli` 0.16.0 (`.stepnotch/research/deckcraft/commands.json`, read 2026-11-07); `headless-commands.json` keeps the CLI's own shape.

| id | label |
|---|---|
| `file.new` | New Presentation |
| `file.open` | Open… |
| `file.save` | Save |
| `file.saveAs` | Save As… |
| `file.export` | Export… |
| `file.close` | Close |
| `file.revert` | Revert |
| `file.properties` | Properties |
| `insert.picture` | Picture from File… |
| `insert.video` | Video from File… |
| `insert.audio` | Audio from File… |
| `slide.reuse` | Reuse Slides… |
| `slide.new` | New Slide |
| `insert.textBox` | Text Box |
| `insert.chart` | Chart… |
| `text.insert` | Type Text |
| `edit.undo` | Undo |
| `file.saveTemplate` | Save as Template… |
| `file.recovery.discard` | Discard Recovered Presentations |
| `font.add` | Add Font |

## gridcraft

From the headless list of `gridcraft-cli` 0.17.0 (`.stepnotch/research/gridcraft/commands.json`, read 2026-11-07); `headless-commands.json` keeps the CLI's own shape.

| id | label |
|---|---|
| `file.new` | New Workbook |
| `file.open` | Open… |
| `file.save` | Save |
| `file.saveAs` | Save As… |
| `file.exportPdf` | Export as PDF |
| `file.exportCsv` | Export as CSV |
| `file.exportHtml` | Save as Web Page |
| `file.close` | Close |
| `window.close` | Close Window |
| `insert.picture` | Picture |
| `data.getData` | Get Data |
| `insert.chart` | Insert Chart |
| `cell.set` | Enter Cell |
| `range.setValues` | Set Values |
| `home.fontName` | Font |
| `edit.undo` | Undo |
| `macro.run` | Run Macro |
| `automate.runScript` | Run Script |
| `file.print` | Print… |
| `home.deleteSheet` | Delete Sheet |

## wordcraft

From the headless list of `wordcraft-cli` 0.16.0 (`.stepnotch/research/wordcraft/commands.json`, read 2026-11-07); `headless-commands.json` keeps the CLI's own shape.

| id | label |
|---|---|
| `file.new` | New |
| `file.open` | Open |
| `file.save` | Save |
| `file.saveAs` | Save As |
| `file.exportPdf` | Export PDF |
| `file.exportPng` | Export Page as PNG |
| `file.printPdf` | Print to PDF |
| `file.close` | Close |
| `file.closeDocument` | Close Document |
| `file.rename` | Rename Document |
| `file.saveTemplate` | Save as Template |
| `insert.picture` | Pictures |
| `insert.textFromFile` | Text from File |
| `insert.chart` | Chart |
| `insert.table` | Table |
| `format.set` | Set Character Formatting |
| `text.insert` | Type Text |
| `edit.undo` | Undo |
| `font.add` | Add Font… |
| `proof.installPack` | Install Language Pack |

## pdfcraft

From the headless list of `pdfcraft-cli` 0.19.0 (`.stepnotch/research/pdfcraft/commands.json`, read 2026-11-07); `headless-commands.json` keeps the CLI's own shape.

| id | label |
|---|---|
| `file.open` | Open… |
| `file.save` | Save |
| `file.close` | Close file |
| `page.combine` | Combine files… |
| `page.insert` | Insert pages from file… |
| `page.delete` | Delete pages |
| `edit.image` | Add image… |
| `export.image` | Export to image… |
| `export.text` | Export to text… |
| `export.docx` | Export to Word… |
| `create.multiple` | Create PDF from multiple files… |
| `protect.password` | Protect using password… |
| `redact.apply` | Apply redactions… |
| `redact.sanitize` | Sanitize document… |
| `tools.js_console` | JavaScript console… |
| `print.dialog` | Print… |
| `help.check_updates` | Check for updates… |
| `measure.export` | Export measurements as CSV |

## cadcraft

From the headless list of `cadcraft-cli` 0.18.0 (`.stepnotch/research/cadcraft/commands.json`, read 2026-11-07); `headless-commands.json` keeps the CLI's own shape.

| id | label |
|---|---|
| `new` | New Drawing... |
| `open` | Open... |
| `qsave` | Save |
| `saveas` | Save As... |
| `export` | Export... |
| `exportpdf` | Export to PDF... |
| `plot` | Print... |
| `publish` | Batch Publish... |
| `import` | Import... |
| `insert` | Block... |
| `imageattach` | Raster Image Reference... |
| `close` | Close |
| `closeall` | Close All |
| `line` | Line |
| `circle` | Circle |
| `text` | Single Line Text |
| `undo` | Undo |
| `lisp` | Evaluate LISP |
| `appload` | Load Application... |
| `script` | Run Script... |

## solidcraft

From the headless list of `solidcraft-cli` 0.30.1 (`.stepnotch/research/solidcraft/commands.json`, read 2026-11-07); `headless-commands.json` keeps the CLI's own shape.

| id | label |
|---|---|
| `file.new` | New Design |
| `doc.open` | Open |
| `file.save` | Save |
| `file.save_as` | Save As |
| `file.export` | Export |
| `file.export_stl` | Export STL |
| `file.export_step` | Export STEP |
| `file.export_3mf` | Export 3MF |
| `file.insert_step` | Insert STEP |
| `file.insert_mesh` | Insert Mesh |
| `sketch.insert_svg` | Insert SVG |
| `sketch.create` | Create Sketch |
| `sketch.line` | Line |
| `sketch.text` | Text |
| `render.start` | Render Image |
| `render.status` | Render Progress |
| `render.export` | Export Render Image |
| `file.open_in_easyprint` | Open with EasyPrint |
| `file.send_to_slicer` | Send to Slicer |
| `edit.undo` | Undo |

## texturecraft

From the headless list of `texturecraft-cli` 0.4.0 (`.stepnotch/research/texturecraft/commands.json`, read 2026-11-07); `headless-commands.json` keeps the CLI's own shape.

| id | label |
|---|---|
| `project.new` | New project from a built-in mesh |
| `project.sample` | Open sample project |
| `file.new` | New project from a mesh file |
| `file.open` | Open... |
| `file.save` | Save |
| `file.saveAs` | Save as... |
| `file.close` | Close |
| `file.exportTextures` | Export textures |
| `file.exportMesh` | Export Mesh... |
| `resource.import` | Import resources |
| `material.load` | Add smart material from file |
| `material.link.cook` | Re-cook MaterialCraft material |
| `export.preset.remove` | Remove a user export preset |
| `layer.add.fill` | Add fill layer |
| `layer.add.paint` | Add paint layer |
| `bake.run` | Bake mesh maps |
| `text.fonts` | List fonts |
| `edit.undo` | Undo |
| `layer.add.image` | Add fill layer from image |

## materialcraft

From the headless list of `materialcraft-cli` 0.2.0 (`.stepnotch/research/materialcraft/commands.json`, read 2026-11-07); `headless-commands.json` keeps the CLI's own shape.

| id | label |
|---|---|
| `file.new` | Graph... |
| `file.newPackage` | Empty package |
| `file.open` | Open... |
| `file.save` | Save |
| `file.saveAs` | Save as... |
| `file.export` | Export outputs... |
| `file.importBitmap` | Import bitmap... |
| `file.exportMaterial` | Export material... |
| `file.sendToTextureCraft` | Send to TextureCraft |
| `graph.node.add` | Add node |
| `graph.node.param` | Set parameter |
| `graph.connect` | Connect |
| `graph.delete` | Delete graph |
| `graph.preset.save` | Save preset |
| `graph.preset.delete` | Delete preset |
| `graph.cook` | Compute graph |
| `view.3d.loadMesh` | Load mesh... |
| `edit.undo` | Undo |
| `session.inspect` | Inspect |
| `library.list` | Library |

## anicraft

From AniCraft's source at `v0.2.1` (`github.com/storytold/anicraft`, read 2026-12-08): `headless-commands.json` is what `anicraft_commands` (and `anicraft-cli commands`) gives, `CommandSpec::to_json` → `{id, label, menu (a string), shortcut, params (a text), mutates}` (`crates/engine/src/lib.rs:110`). 0.2 has no window channel, so `commands.json` is the same commands in the `engine.commands` shape, only for the fake.

| id | source |
|---|---|
| `file.new`, `file.open`, `file.save`, `file.save_as`, `file.export_png`, `file.export_gif`, `file.export_video`, `file.export_png_sequence`, `edit.undo`, `doc.info` | `crates/engine/src/cmds_file.rs:14-106` |
| `file.discard_recovery` | `crates/engine/src/cmds_recovery.rs:33` |
| `draw.rect`, `draw.ellipse` | `crates/engine/src/cmds_draw.rs:13-14` |
| `timeline.insert_keyframe`, `timeline.create_tween`, `timeline.clear_keyframe` | `crates/engine/src/cmds_timeline.rs:14-19` |
| `plugin.install`, `plugin.run` | `crates/engine/src/cmds_plugin.rs:18-20` |
