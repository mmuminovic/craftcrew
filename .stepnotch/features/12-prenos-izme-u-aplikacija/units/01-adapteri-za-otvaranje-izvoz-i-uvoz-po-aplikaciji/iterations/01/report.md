---
schema_version: 1
iteration: 1
intent: initial
summary: "orkestar-craft::adapters: trait CraftAdapter (new_doc, open, export po formatima, import_or_place, save_as) sa adapterom za svih 6 aplikacija po docs/APLIKACIJE.md; svaka engine komanda se pri radu proverava u engine.commands instalirane verzije (check/support), metode kanala prema zbirnoj tabeli, a nedostajuće daju Plan::Unsupported sa razlogom; tabelarni test protiv fake-craft za svih 6 aplikacija"
created_at: 2026-10-12T19:36:19Z
criteria_met: [1, 2, 3]
follow_ups:
  - "Nepodržano po dokumentaciji (ne zavisi od verzije): PhotoCraft uvezi/postavi (automatizacija odbija file.placeEmbedded, file.placeLinked i file.import.*) i LightCraft sačuvaj kao (nema čuvanja, izmene se upisuju odmah). Tada prenos radi agent (sledeći unit)."
  - "Neke radnje idu preko metoda kanala, ne engine komandi: PhotoCraft app.open i app.save (file.open, file.saveAs i file.export.* su filtrirani), DesignCraft app.export (PNG/JPEG). Metode nisu u engine.commands, pa se proveravaju prema zbirnoj tabeli „Zajednički protokol“ (adapters::METHODS)."
  - "fake-craft sada razume metode app.open, app.save i app.export za aplikacije koje ih imaju (VC/PC/DC, app.export VC/DC): otvara, piše fajl i beleži zahtev. LightCraft fixture je dopunjen komandom app.newLibrary (izvor lightcraft/crates/ui-egui/src/menus.rs:193, README fixture-a ažuriran)."
  - "Parametri su po docs/APLIKACIJE.md; protiv pravih aplikacija nisu provereni (samo fake-craft). VectorCraft i PhotoCraft mogu da se probaju u sledećem smoke-u."
  - "CLI i UI za prenos su van opsega ovog unit-a."
---

## Šta je urađeno

### `orkestar-craft::adapters`
- **Tipovi:** `Operation` (NewDoc, Open, Export, ImportOrPlace, SaveAs), `Call` (`Command {id, params}` = `engine.execute`; `Method {name, params}` = metoda kanala) i `Plan` (`Calls(Vec<Call>)` ili `Unsupported(razlog)`).
- **Trait `CraftAdapter`:** `app`, `export_formats`, `new_doc(NewDoc{name, width, height, folder})`, `open`, `export(path, format)`, `import_or_place`, `save_as`, `plan(op, path, format)`. `adapter(app)` daje adapter aplikacije.
- **Po aplikaciji** (komande i parametri iz „Komande za dokumente“):
  - VectorCraft: `file.new`, `document.open`, `document.export {path, format}` (svg, pdf, png, jpg, webp, tiff, eps, dxf, psd…), `file.place`, `file.saveAs`;
  - PhotoCraft: `file.new`, metoda `app.open`, metoda `app.save {path.ext}` (format po ekstenziji: png, jpg, tiff, psd…), uvoz nepodržan, `app.save {path}` kao Save As;
  - LightCraft: `app.newLibrary {path}` (biblioteka u praznom folderu), `app.openLibrary`, `app.export {path, format}` (jpg → jpeg), `library.import {mode: copy}`, čuvanje nepodržano;
  - DesignCraft: `file.new`, `file.open`, `file.exportPdf` / `exportEpub` / `exportIdml` / `exportHtml` / `exportText`, metoda `app.export` za PNG/JPEG, `file.place`, `file.saveAs`;
  - EffectCraft: `file.newProject` + `comp.new`, `file.open`, `comp.saveFrameAs` / `AsPsd` / `AsExr`, `renderQueue.add` + `renderQueue.render {wait}` za video, `file.exportLottie`, `file.import`, `file.saveAs`;
  - FilmCraft: `file.newProject`, `file.open`, `file.exportFrame` (png, jpeg, tiff, bmp), `file.exportMedia {range: entire, wait: true}` (h264, prores, wav…), `file.import`, `file.saveAs`.
- **Ekstenzije:** izvoz daje putanju sa ekstenzijom formata (h264 → .mp4, prores → .mov…). Format koji aplikacija ne izvozi daje razlog sa spiskom formata.
- **Pri radu:**
  - `check(app, plan, commands)` traži svaku engine komandu u `engine.commands` instalirane verzije, a svaku metodu u `METHODS`. Nedostajuća daje `Unsupported` („DesignCraft u ovoj verziji nema komandu `file.exportEpub`“), bez pada.
  - `support(app, commands)` daje tabelu podrške za svaku radnju i svaki format izvoza.
  - `run(client, plan)` izvršava pozive redom i vraća odgovore. Nepodržano se ne šalje, već vraća `AdapterError::Unsupported`.

## Provera
- **`crates/craft/tests/adapters.rs`** (fake-craft, svih 6 aplikacija):
  - tabela od 39 redova pokriva svih 5 radnji po aplikaciji i više formata izvoza;
  - za svaki red: provera prema `engine.commands` fake-a (fixture aplikacije), izvršavanje preko kanala, tačan redosled primljenih komandi i metoda, i napisan fajl gde ga radnja piše;
  - nepodržano tamo gde fixture nema komandu (DesignCraft EPUB, EffectCraft PSD frejm) i gde dokument kaže da ne postoji (PhotoCraft postavljanje, LightCraft čuvanje).
- **Drugi test:** VectorCraft bez `document.export` gubi samo izvoz, a metoda koju aplikacija nema je nepodržana.
- **Unit testovi:** nedostajuća komanda i metoda, formati i ekstenzije, LightCraft bez foldera.
- `cargo xtask ci`: sve provere su prošle.
