# Zvanične ArtCraft aplikacije

Kako se svaka od šest zvaničnih ArtCraft aplikacija pakuje, pokreće sa kontrolnim kanalom, izoluje od korisnikovog profila i vodi kroz kanal i kroz `<app>-cli mcp`. Iz ovog dokumenta rade pokretanje aplikacija, klijent kontrolnog kanala, politika dozvola, Orkestar MCP hub, prenos fajlova i `fake-craft`.

## Kako čitati izvore

- Dokument opisuje stanje repoa na HEAD-u iz tabele ispod. Repoi su u `~/Desktop/experiments/<app>/` i samo su čitani; nijedan nije menjan (vidi [Provera](#provera)).
- Svaka tvrdnja ima izvor: putanju relativnu na `~/Desktop/experiments/` sa redom (`vectorcraft/apps/vectorcraft/src/main.rs:597`), opsegom (`:598-600`) ili odeljkom (`lightcraft/docs/control-protocol.md` § When the library can't be saved).
- `:123` bez putanje znači isti fajl kao poslednja putanja u istoj stavci, a u tabeli fajl iz zaglavlja kolone.
- Kad se dokumentacija i kod razlikuju, važi kod. Razlike su navedene u „Napomenama“ svake aplikacije.
- **Instalirane verzije mogu biti starije od HEAD-a.** Orkestar zato u radu ne zavisi od ovog dokumenta za spisak komandi: pri povezivanju čita `engine.commands` iz pokrenute aplikacije (`docs/ARHITEKTURA.md` § Kako Orkestar razgovara sa ArtCraft aplikacijama).

| aplikacija | HEAD | verzija u repou | instalirano u `/Applications` |
|---|---|---|---|
| VectorCraft | `2ac3ba2b` (2026-10-12) | 0.9.0 (`vectorcraft/Cargo.toml:6-7`) | 0.9.0 (`/Applications/VectorCraft.app/Contents/Info.plist`, `CFBundleShortVersionString`) |
| PhotoCraft | `308ef632` (2026-10-11) | 0.7.0 (`photocraft/Cargo.toml:6-7`) | 0.7.0 (`/Applications/PhotoCraft.app/Contents/Info.plist`, `CFBundleShortVersionString`) |
| LightCraft | `76b53778` (2026-10-11) | 0.6.0 (`lightcraft/Cargo.toml:5-6`) | nije instaliran |
| DesignCraft | `835edae` (2026-10-11) | 0.6.0 (`designcraft/Cargo.toml:6-7`) | nije instaliran |
| EffectCraft | `0b2d85b8` (2026-10-12) | 0.8.0 (`effectcraft/Cargo.toml:6-7`) | nije instaliran |
| FilmCraft | `0800a8b0` (2026-10-11) | 0.6.0 (`filmcraft/Cargo.toml:7`) | nije instaliran |

Instalirane aplikacije su samo pročitane: `plutil -p` nad `Info.plist` i spisak `Contents/MacOS`. Nijedna nije pokretana.

## Zbirna tabela

| aplikacija | kontrolni kanal | podrazumevani port | token | automation roots | izolovan profil | `<app>-cli mcp` | izvori |
|---|---|---|---|---|---|---|---|
| VectorCraft | `--control <port>` / `VECTORCRAFT_CONTROL_PORT` | **nema**; MCP klijent podrazumeva `127.0.0.1:7979` | nema | **da**, na kanalu: `--automation-read-root`, `--automation-write-root` / `VECTORCRAFT_AUTOMATION_READ_ROOT`, `VECTORCRAFT_AUTOMATION_WRITE_ROOT`; u `mcp` samo headless | `VECTORCRAFT_CONFIG_DIR` | headless; `--connect ADDR`; bez flaga probava 7979 pa tiho prelazi na headless. **Nema** `--bridge` | `vectorcraft/apps/vectorcraft/src/main.rs:597`, `:614`; `vectorcraft/crates/mcp/src/lib.rs:33`; `vectorcraft/docs/control-protocol.md:18-19`; `vectorcraft/apps/vectorcraft/src/automation_args.rs:18-46`; `vectorcraft/apps/vectorcraft/src/profile.rs:10-14`; `vectorcraft/apps/vectorcraft-cli/src/main.rs:151-200` |
| PhotoCraft | `--control <port>` / `PHOTOCRAFT_CONTROL_PORT` | **nema**; u dokumentaciji `7878` | **da**: `--control-token`, `--control-token-file` / `PHOTOCRAFT_CONTROL_TOKEN`, `PHOTOCRAFT_CONTROL_TOKEN_FILE`; prvi zahtev na svakoj vezi je `auth` | **da**, na kanalu i **obavezno**, jer bez korena sav pristup fajlovima je zatvoren: flagovi + `PHOTOCRAFT_AUTOMATION_*_ROOT` (desktop), samo flagovi (`mcp` headless) | `PHOTOCRAFT_CONFIG_DIR` | headless; `--bridge ADDR` uz token. **Nema** `--connect` | `photocraft/apps/photocraft/src/main.rs:142-153`, `:239`, `:263-265`; `photocraft/docs/control-protocol.md:14`; `photocraft/crates/automation/src/security.rs:104-171`, `:234-238`; `photocraft/crates/automation/src/workspace.rs:38-43`; `photocraft/apps/photocraft/src/app_dirs.rs:4-11`; `photocraft/apps/photocraft-cli/src/lib.rs:117-120`, `:533-541` |
| LightCraft | `--control PORT` / `LIGHTCRAFT_CONTROL_PORT` | **nema**; dokumentacija i CLI `7980` | nema | **nema**; samo zaštita originala iz kataloga | `LIGHTCRAFT_CONFIG_DIR` **i** `--library DIR` (biblioteka je odvojena) | headless; `--connect [ADDR]` (podrazumevano `127.0.0.1:7980`); `--headless`. **Nema** `--bridge` | `lightcraft/apps/lightcraft/src/main.rs:722`, `:730`, `:858-861`; `lightcraft/crates/mcp/src/lib.rs:31`; `lightcraft/docs/control-protocol.md:21`, `:32-33`; `lightcraft/crates/engine/src/originals.rs:86-95`; `lightcraft/apps/lightcraft-cli/src/main.rs:305-316`, `:341-361` |
| DesignCraft | `--control <port>` / `DESIGNCRAFT_CONTROL_PORT` | **nema**; po konvenciji `7979`, **isto kao VectorCraft** | nema | **nema** | `DESIGNCRAFT_CONFIG_DIR` | headless; `--connect PORT\|HOST:PORT`. **Nema** `--bridge` ni `--headless` | `designcraft/apps/designcraft/src/main.rs:222`, `:228`, `:226-236`, `:306-309`; `designcraft/crates/mcp/src/lib.rs:28-29`; `designcraft/docs/control-protocol.md:24-25`; `designcraft/apps/designcraft/src/profile.rs:10-14`; `designcraft/apps/designcraft-cli/src/main.rs:136-157` |
| EffectCraft | `--control <port>` / `EFFECTCRAFT_CONTROL_PORT` | **nema**; u dokumentaciji `9877` | nema | samo u `mcp` (`--automation-read-root`, `--automation-write-root`); **sirov kanal ih zaobilazi** | `EFFECTCRAFT_CONFIG_DIR` | headless; `--bridge PORT\|host:port`. **Nema** `--connect` | `effectcraft/apps/effectcraft/src/main.rs:63-71`, `:75-80`; `effectcraft/docs/control-protocol.md:22-23`; `effectcraft/apps/effectcraft-cli/src/main.rs:324-361`, `:609-613`; `effectcraft/crates/automation/src/backend.rs:62-76`; `effectcraft/crates/host/src/lib.rs:98-113` |
| FilmCraft | `--control <port>` / `FILMCRAFT_CONTROL_PORT` | **nema**; u dokumentaciji `9876` | nema | **nema** | `FILMCRAFT_DATA_DIR` (potpuno) ili `--data-dir` (bez modela) | headless; `--bridge ADDR`. **Nema** `--connect` | `filmcraft/apps/filmcraft/src/args.rs:8-9`, `:16-17`, `:155-156`; `filmcraft/docs/control-protocol.md:16-17`; `filmcraft/docs/agents.md:17-19`; `filmcraft/crates/engine/src/transcript.rs:34`; `filmcraft/apps/filmcraft-cli/src/main.rs:466-480` |

**Zajedničko za svih šest:**
- kanal sluša samo na `127.0.0.1`;
- kad bind ne uspe, aplikacija radi bez kanala i to javlja samo na stderr (`vectorcraft/apps/vectorcraft/src/control_server.rs:28-35`; `photocraft/apps/photocraft/src/control_server.rs:20-25`; `lightcraft/apps/lightcraft/src/control_server.rs:28-34`; `designcraft/apps/designcraft/src/control_server.rs:28-33`; `effectcraft/apps/effectcraft/src/control_server.rs:28-33`; `filmcraft/apps/filmcraft/src/control_server.rs:27-33`);
- `-cli` nije u `.app`-u, nego dolazi kao poseban zip u istom izdanju (vidi tabelu paketa).

### Paketi i izdanja

| aplikacija | `.app` → izvršni fajl | bundle id | DMG | CLI zip | izvori |
|---|---|---|---|---|---|
| VectorCraft | `VectorCraft.app` → `Contents/MacOS/VectorCraft` | `ai.storyteller.vectorcraft` | `vectorcraft-<v>-macos-universal.dmg` | `vectorcraft-cli-<v>-macos-universal.zip` | `vectorcraft/packaging/macos/Info.plist.in:13-16`; `vectorcraft/packaging/macos/package.sh:4-5`, `:43-44` |
| PhotoCraft | `PhotoCraft.app` → `Contents/MacOS/PhotoCraft` | `ai.storyteller.photocraft` | `photocraft-<v>-macos-universal.dmg` | `photocraft-cli-<v>-macos-universal.zip` | `photocraft/packaging/macos/Info.plist.in:13-16`; `photocraft/packaging/macos/package.sh:4-5`, `:43-44`; `photocraft/docs/releasing.md:51` |
| LightCraft | `LightCraft.app` → `Contents/MacOS/LightCraft` | `ai.storyteller.lightcraft` | `lightcraft-<v>-macos-universal.dmg` | `lightcraft-cli-<v>-macos-universal.zip` | `lightcraft/packaging/macos/Info.plist.in:13-16`; `lightcraft/packaging/macos/package.sh:4-5`, `:43-44` |
| DesignCraft | `DesignCraft.app` → `Contents/MacOS/DesignCraft` | `ai.storyteller.designcraft` | `designcraft-<v>-macos-universal.dmg` | `designcraft-cli-<v>-macos-universal.zip` | `designcraft/packaging/macos/Info.plist.in:13-16`; `designcraft/packaging/macos/package.sh:4-5`, `:43-44`; `designcraft/README.md:201-206` |
| EffectCraft | `EffectCraft.app` → `Contents/MacOS/EffectCraft` | `ai.storyteller.effectcraft` | `effectcraft-<v>-macos-universal.dmg` | `effectcraft-cli-<v>-macos-universal.zip` | `effectcraft/packaging/macos/Info.plist.in:13-16`; `effectcraft/packaging/macos/package.sh:4-5`, `:43-44`; `effectcraft/docs/releasing.md:55` |
| FilmCraft | `FilmCraft.app` → `Contents/MacOS/FilmCraft` | `ai.storyteller.filmcraft` | `filmcraft-<v>-macos-universal.dmg` | `filmcraft-cli-<v>-macos-universal.zip` | `filmcraft/packaging/macos/Info.plist.in:13-16`; `filmcraft/packaging/macos/package.sh:4-5`, `:43-44`; `filmcraft/docs/releasing.md:26`, `:47` |

**Šta važi za izdanja**
- Svako izdanje ima `SHA256SUMS.txt`.
- Draft izdanje `<App> v<v>` sa tagom `v<v>` (tag nastaje kad se draft objavi) potvrđeno je za VectorCraft, PhotoCraft, LightCraft, EffectCraft i FilmCraft (`filmcraft/docs/releasing.md:5-6`, `:29`). Za DesignCraft to se ne vidi iz repoa.
- U CLI zip-u je folder `<app>-cli-<v>-macos-<arch>/` sa izvršnim fajlom `<app>-cli`, upakovan uz `ditto --keepParent` (npr. `vectorcraft/packaging/macos/package.sh:180-187`).
- DMG volumen nosi samo ime aplikacije, bez verzije (npr. `vectorcraft/packaging/macos/package.sh:158`; `lightcraft/packaging/macos/package.sh:161`).
- Izvori po aplikaciji su u odeljku „Izdanja“.

**Gde se imena mogu proveriti**
- Samo VectorCraft i LightCraft imaju ceo release workflow u repou (`vectorcraft/.github/workflows/release.yml:104`, `:483`; `lightcraft/.github/workflows/release.yml:461-464`).
- Ostala četiri pozivaju spoljni `storytold/craft-common-actions/.github/workflows/release.yml@main` (`photocraft/.github/workflows/release.yml:21-28`; `designcraft/.github/workflows/release.yml:23-28`; `effectcraft/.github/workflows/release.yml:23`; `filmcraft/.github/workflows/release.yml:23`). Za njih su imena iz `releasing.md`, README-a i `package.sh`.

### Ograničenja veze

| aplikacija | maks. veza | neaktivna veza | rok za odgovor | maks. linija zahteva | izvori |
|---|---|---|---|---|---|
| VectorCraft | 16 | ne zatvara se | 60 s, pa `timeout`; zahtev se ipak izvrši kasnije | 4 MiB; odgovor nije ograničen | `vectorcraft/apps/vectorcraft/src/control_server.rs:20-24`, `:59-66`; `vectorcraft/crates/ui-egui/src/lib.rs:681-694` |
| PhotoCraft | 16 | **zatvara se posle 30 s**, i pre `auth` | 60 s; zahtev koji je još u redu se odbija, započet posao se ne prekida | 1 MiB; odgovor najviše 8 MiB | `photocraft/crates/automation/src/security.rs:16-23`; `photocraft/crates/automation/src/budgets.rs:13`; `photocraft/crates/ui-egui/src/control.rs:46-57` |
| LightCraft | 16 | ne zatvara se | 60 s; zahtev ostaje u redu | 4 MiB | `lightcraft/apps/lightcraft/src/control_server.rs:20-24`, `:58-66`, `:64` |
| DesignCraft | 16 | ne zatvara se | 60 s; `ui.screenshot` ima i rok od 8 s | 4 MiB | `designcraft/apps/designcraft/src/control_server.rs:20-24`, `:58-66`, `:64`; `designcraft/crates/ui-egui/src/lib.rs:1003-1008` |
| EffectCraft | 16 | ne zatvara se | 60 s; zahtev se ne otkazuje | 4 MiB | `effectcraft/apps/effectcraft/src/control_server.rs:19-23`, `:57-65`, `:63` |
| FilmCraft | 16 | ne zatvara se | 60 s; zahtev se može izvršiti naknadno | 4 MiB | `filmcraft/apps/filmcraft/src/control_server.rs:19-23`, `:71-79`, `:77` |

**Šta se dešava pri prekoračenju**
- Sedamnaesta veza dobija grešku (`too many control connections`; kod PhotoCraft-a `connection limit reached`) i zatvara se.
- Neispravna linija:
  - Kod pet aplikacija veza se zatvara i za liniju koja nije ispravan zahtev: nije JSON, nema string `method`, neispravan je UTF-8 ili je predugačka. Ova provera štiti od HTTP krijumčarenja.
  - PhotoCraft na loš JSON odgovara `bad JSON: …` sa `id: null` i ostavlja vezu otvorenu (`photocraft/apps/photocraft/src/control_server.rs:101`). Zatvara je samo za predugu liniju i neispravan UTF-8.
- Izvori su u odeljku „Ograničenja veze“ svake aplikacije.

## Zajednički protokol

Svih šest kanala koristi isti oblik: TCP na `127.0.0.1`, jedan JSON objekat po liniji u oba smera (`vectorcraft/docs/control-protocol.md:3-4`; `photocraft/docs/control-protocol.md:26-37`; `lightcraft/docs/control-protocol.md:3-10`; `designcraft/docs/control-protocol.md:3-4`; `effectcraft/docs/control-protocol.md:9-13`; `filmcraft/docs/control-protocol.md:9-11`):

```text
→ {"id": 1, "method": "engine.execute", "params": {"command": "<id komande>", "params": {…}}}
← {"id": 1, "ok": true, "result": …}
← {"id": 1, "ok": false, "error": "<tekst>"}
```

**Zahtev i odgovor**
- `id` je proizvoljan JSON i vraća se nepromenjen; `params` je podrazumevano `{}`.
- **Numeričkih kodova grešaka nema**, `error` je uvek tekst. Kodove ima samo MCP strana: JSON-RPC, npr. `-32602` (`photocraft/docs/mcp.md:29-33`; `designcraft/crates/mcp/src/server.rs:11-19`; `filmcraft/crates/automation/src/server.rs:234`).
- Na jednoj vezi odgovori stižu redom.

**Obrada na UI niti**
- Zahtevi sa svih veza idu na UI nit i izvršavaju se između frejmova (npr. `vectorcraft/crates/ui-egui/src/lib.rs:681-708`; `designcraft/crates/ui-egui/src/lib.rs:996-1011`).
- Duga sinhrona komanda ili nativni dijalog zato blokiraju ceo kanal.

**Metode koje postoje u svih šest**

| metoda | VC | PC | LC | DC | EC | FC |
|---|---|---|---|---|---|---|
| `engine.commands` | da | da | da | da | da | da |
| `engine.execute` | da | da | da | da | da | da |
| `ui.menu.invoke` | da | da | da (alias `engine.execute`) | da | da | da |
| `ui.inspect` | da | da | da | da | da | da |
| `ui.screenshot` | da | da | da | da | da | da |
| `ui.click`, `ui.key` | da | da | da | da | da | da |
| `app.quit` | da | da | da | da | da | da |
| `document.inspect` | da | — | — | da | — | — |
| `ui.render` | da | — | da | da | — (`render.frame`) | — |
| `app.open`, `app.save` | da | da | — | da | — | — |
| `app.export` | da | — | UI komanda | da | — | — |
| poslovi | — (`background` u `ui.inspect`) | metode `jobs.list`, `jobs.cancel` | `activity.list`, `activity.cancel` (komande) | — | `jobs.*`, `renderQueue.*` (komande) | `jobs.*`, `export.queue.*` (komande) |
| `auth` | — | **prvi zahtev** | — | — | — | — |

Izvori su u tabeli „Metode“ svake aplikacije.

**Razlika između `engine.execute` i `ui.menu.invoke`.** `engine.execute` pokreće komandu programski, kod većine bez dijaloga i bez pitanja za nesačuvano. `ui.menu.invoke` radi kao klik u meniju i može da otvori dijalog. Izuzeci:
- LightCraft: `ui.menu.invoke` je samo alias za `engine.execute` (`lightcraft/crates/ui-egui/src/control.rs:177-183`).
- FilmCraft: obe metode idu kroz `menus::invoke`, pa komanda **bez parametara** otvara dijalog (`filmcraft/crates/ui-egui/src/control.rs:103-106`).

## Rizične radnje

Ovo je zbir tačnih komandi za politiku dozvola (`docs/ARHITEKTURA.md` § Režimi dozvola). Pune liste sa izvorima su u odeljku „Rizične radnje“ svake aplikacije.

| aplikacija | gašenje | zatvaranje bez čuvanja | pisanje preko postojećeg fajla | brisanje fajlova | plug-in-ovi i kod |
|---|---|---|---|---|---|
| VectorCraft | `app.quit` (pita: `saveChanges`) | `ui.dialog.set {field:"discard",value:true}` + `ui.dialog.confirm`; engine `file.close`/`file.closeAll` u headless režimu i u `command.batch`; `file.revert {confirmed:true}` | svaki save/export sa `path` (nema `overwrite`) | `library.delete`, `file.recovery.discard`, `flattener.presets.delete`, `pdf.preset.delete`, `print.presets.delete`, `perspective.presets.delete` | `plugin.install`, `ui.installPlugin`, otvaranje `.wasm`, `plugin.remove`, `plugin.run`; `file.print` |
| PhotoCraft | `app.quit` (**ne pita**) | `engine.execute` sa `file.close`, `file.closeAll`, `file.closeOthers` (ne pitaju) | `app.save {path}`, `ui.screenshot {path}` | nema komande | `plugin.install {data}`, `plugin.remove`, `plugin.run`; `prefs.set`, `prefs.reset` |
| LightCraft | `app.quit` (`quitPrompt`) → `button:quitAnyway` | `button:quitAnyway`, `button:libraryTemporary` | `app.export {path}`, `conflict:"overwrite"`, `ui.screenshot`/`ui.render {path}`, `export.contactSheet` | `library.import {mode:"move"}`, `photo.moveToFolder`, `folder.move`/`rename`/`create`, `photo.rename`, `profile.deleteImported`, `faces.models.remove`, `denoise.models.remove`, `denoise.clear` | nema plug-in-ova; `*.models.download`, `segment.model.download`; `photo.editInPhotoCraft`/`photo.editInExternal` **pokreću drugu aplikaciju** |
| DesignCraft | `app.quit` (**ne pita**) | `engine.execute file.close` (ne pita); `file.revert` | `file.save`, `file.saveAs`, `file.saveACopy`, svi `file.export*`, `file.package` | nema komande | nema plug-in-ova; `script.run`, `file.print`, `book.paginate`, `book.syncStyles`, `links.copyTo` |
| EffectCraft | `app.quit {force:true}` (bez `force` pita) | `engine.execute` sa `file.open`, `file.newProject`, `file.closeProject`, `file.revert`, `file.openDemoProject` (ne pitaju) | `file.save`, `file.saveAs`, `file.saveCopy`, render izlazi, `templates.saveAs` (`overwrite` podrazumevano true) | `roto.model.remove`, `face.model.remove`, `file.uninstallScript`, `templates.delete`, `renderQueue.deleteTemplate`, `edit.purge` | `effect.plugins.load`, `file.installScript`, `file.installScriptUIPanel`, `*.model.install`/`download`; `script.run`, `file.runScript`, `file.executeFile` |
| FilmCraft | metoda `app.quit` (**ne pita**); komanda `app.quit` pita | `file.closeProject {force:true}`, `file.closeAllProjects {force:true}`; bez provere `file.open`, `file.newProject`, `file.openDemoProject`, `file.import {replace:true}`, `file.revert` | `file.save`, `file.saveAs`, `file.exportMedia`, `file.exportFrame {path}` | `media.makeOffline {deleteFiles:true}`, `mediaCache.clean`, `file.discardRecovery`, `presets.delete`, `export.presets.delete`, `graphics.template.remove`, `lut.remove`, `transcript.delete` | nema plug-in-ova; `graphics.template.install`, `transcript.downloadModel`, `tts.downloadVoices` |

## Gde se kod razlikuje od `ARHITEKTURA.md`

Ovo pokazuje kod na HEAD-u i treba ga uzeti u obzir u taskovima koji slede:

1. **Nijedna aplikacija nema ugrađen podrazumevani port.**
   - Bez `--control`/env-a kanal se ne pokreće.
   - Brojevi iz arhitekture (7979, 7980, 7878, 9876, 9877) su konvencije iz dokumentacije ili podrazumevane vrednosti MCP klijenta (zbirna tabela).
   - Orkestar zato **uvek** sam zadaje port. DesignCraft mora dobiti drugi broj, jer je 7979 i VectorCraft-ov.
2. **„Neki zatvaraju neaktivnu vezu posle 30 s“ važi samo za PhotoCraft.** Ostalih pet drže neaktivne veze otvorene i primaju najviše 16, pa Orkestar mora da zatvara veze koje ne koristi.
3. **`<app>-cli mcp --connect` / `--bridge` zavisi od aplikacije.**
   - `--connect` imaju VectorCraft, LightCraft i DesignCraft.
   - `--bridge` imaju PhotoCraft, EffectCraft i FilmCraft.
   - VectorCraft bez `--connect` tiho prelazi na headless.
4. **Ograničavanje fajlova postoji samo u VectorCraft-u i PhotoCraft-u** (na kanalu) i u EffectCraft `mcp` (sirov kanal ga zaobilazi). Za LightCraft, DesignCraft i FilmCraft putanje mora da proverava Orkestar MCP hub.
5. **Neuspeo bind se ne vidi u izlaznom kodu.** Posle pokretanja Orkestar mora da se poveže i pozove `ui.inspect` (kod PhotoCraft-a prvo `auth`) pre nego što aplikaciju proglasi spremnom.
6. **Rok od 60 s ne poništava zahtev** (osim kod PhotoCraft-a, za zahtev koji još čeka u redu). Izmene se zato ne ponavljaju automatski posle `timeout`-a.
   - VectorCraft i LightCraft MCP klijenti posle greške u čitanju šalju isti zahtev još jednom (`vectorcraft/crates/mcp/src/backend.rs:81-90`; `lightcraft/crates/mcp/src/backend.rs:91-100`), pa je dvostruko izvršenje moguće.
7. **Uvek slati putanje.** Komande bez `path` otvaraju dijaloge za fajlove:
   - DesignCraft i FilmCraft otvaraju sinhroni nativni dijalog koji **blokira UI nit**, pa svi sledeći zahtevi isteknu (`designcraft/crates/ui-egui/src/menus.rs:1508-1513`; `filmcraft/crates/ui-egui/src/menus.rs:548-559`).
   - VectorCraft i LightCraft odmah vraćaju `"cancelled"` odnosno `null`, a dijalog ostaje otvoren i čeka korisnika (`vectorcraft/docs/control-protocol.md:83`; `lightcraft/crates/ui-egui/src/pick.rs:1-11`).
   - EffectCraft kroz `ui.menu.invoke` otvara sheet koji čeka korisnika (`effectcraft/docs/control-protocol.md:36`).
8. **`ui.screenshot` uzima fokus i traži vidljiv prozor.**
   - Kod VectorCraft-a, PhotoCraft-a i DesignCraft-a `focus` je podrazumevano `true` (`vectorcraft/crates/ui-egui/src/control.rs:318-320`; `photocraft/crates/ui-egui/src/control.rs:1089-1105`; `designcraft/crates/ui-egui/src/control.rs:319-325`), pa Orkestar šalje `"focus": false`.
   - Kad je prozor pokriven ili sakriven, snimak ne uspeva:
     - EffectCraft odmah vraća grešku (`effectcraft/crates/ui-egui/src/lib.rs:1455-1457`);
     - DesignCraft vraća grešku posle 8 s i upućuje na `ui.render` (`designcraft/crates/ui-egui/src/lib.rs:1054-1058`);
     - PhotoCraft obrađuje zahteve samo dok crta frejmove, pa tada isteknu svi zahtevi (`photocraft/crates/ui-egui/src/control.rs:52-57`).
9. **Izolovan profil po aplikaciji.**
   - Pri pokretanju se zadaje env iz zbirne tabele, kod LightCraft-a i `--library` + `--no-demo`.
   - Bez toga se otvara korisnikov profil i oporavak: DesignCraft sam otvara dokumente iz Recovery, a LightCraft može otvoriti korisnikovu biblioteku.
## Kako Orkestar pokreće i zatvara aplikacije

Ovo je ono što radi `ork apps start|stop|restart|always-on` (`crates/craft/src/manage.rs`).

### Pokretanje

- **Komanda:** `<App>.app/Contents/MacOS/<exe> --control <port>`. Pokreće se u novoj grupi procesa, a izlaz ide u `~/.orkestar/logs/apps/<app>.log`. Orkestar zatim čeka najviše 20 s da kanal odgovori na `ui.inspect` (zbirna tabela; § Zajednički protokol).
- **Port:**
  - Uzima se iz `apps.<app>.control_port`, a ako ga nema, iz kataloga: vectorcraft 7979, photocraft 7878, lightcraft 7980, designcraft **7981**, effectcraft 9877, filmcraft 9876. Nijedna aplikacija nema svoj podrazumevani port (§ Gde se kod razlikuje); DesignCraft-ov dokumentovani 7979 je i VectorCraft-ov.
  - Ako je port zauzet ili pripada drugoj aplikaciji, uzima se sledeći slobodan i upisuje u config.
- **Okruženje:** iz okruženja se uklanjaju `<APP>_CONTROL_PORT`, `PHOTOCRAFT_CONTROL_TOKEN`/`_FILE` i `<APP>_AUTOMATION_*_ROOT`, da ne protivreče flagovima. PhotoCraft odbija token i token fajl zajedno (§ PhotoCraft › Napomene).
- **PhotoCraft:**
  - dobija `--control-token-file ~/.orkestar/tokens/photocraft.token`; Orkestar sam pravi fajl (0600, 64 heks znaka iz `/dev/urandom`) ako ne postoji;
  - prvi zahtev na svakoj vezi je `auth` (§ PhotoCraft › Kontrolni kanal).
- **Automation roots:**
  - VectorCraft i PhotoCraft dobijaju `--automation-read-root` i `--automation-write-root`. Vrednosti su prvi koren iz `apps.<app>.automation_*_roots`, a podrazumevano `~` za čitanje i `~/Orkestar` za pisanje. Kad radni prostor nije u domu (`ORKESTAR_WORKSPACE` negde drugde), koren za čitanje je sam radni prostor, jer aplikacija mora da pročita fajl iz `razmena/` koji je druga upravo izvezla.
  - Uzima se po jedan koren, jer VectorCraft odbija ponovljen flag.
  - Koreni moraju postojati, inače VectorCraft ne startuje, pa ih Orkestar pravi (§ VectorCraft › Kontrolni kanal).
- **Aplikacija koja već radi:**
  - sa kanalom: Orkestar se samo prikači; port čita iz `--control <port>` na komandnoj liniji procesa ako ga ima, inače iz config-a;
  - bez kanala: Orkestar samo javi stanje. Tek `ork apps restart` je zatvara regularno i pokreće sa kanalom, uz potvrdu (`--yes` za skripte).

### Regularno zatvaranje

Orkestar bira način koji korisniku ostavlja mogućnost da sačuva izmene. SIGTERM šalje samo uz `--force`. Posle zahteva čeka najviše 30 s; ako aplikacija i dalje radi (pita korisnika), javlja to i ništa ne prekida.

| aplikacija | kako | zašto | izvor |
|---|---|---|---|
| VectorCraft | metoda `app.quit` | za izmenjen dokument otvara `saveChanges` i čeka | `vectorcraft/crates/ui-egui/src/unsaved.rs:37-50` |
| PhotoCraft | macOS (`osascript … quit`) | metoda `app.quit` zatvara **bez pitanja** (`allow_close = true`); zatvaranje prozora iz OS-a ide kroz `guard_window_close`, koji pita | `photocraft/crates/ui-egui/src/control.rs:1152-1156`; `photocraft/crates/ui-egui/src/discard_ui.rs:111-136` |
| LightCraft | metoda `app.quit` | prolazi kroz `may_close` i, ako treba, `quitPrompt` | `lightcraft/crates/ui-egui/src/panels/notices.rs:20-57` |
| DesignCraft | metoda `app.quit` ako nijedan dokument nije izmenjen (`ui.inspect` → `documents[].dirty`), inače macOS | ne pita ni na jedan način; nesačuvano se upisuje u Recovery (najviše 30 s unazad) i vraća pri sledećem startu | `designcraft/crates/ui-egui/src/control.rs:355-358`; `designcraft/crates/ui-egui/src/lib.rs:975`; `designcraft/apps/designcraft/src/main.rs:293-303` |
| EffectCraft | metoda `app.quit` (bez `force`) | za izmenjen projekat pita Save / Don't Save / Cancel | `effectcraft/crates/ui-egui/src/control.rs:438-445` |
| FilmCraft | `engine.execute {"command": "app.quit"}` | metoda `app.quit` zatvara bez pitanja, a komanda iz menija pita (`quit.save`/`quit.dontSave`/`quit.cancel`) | `filmcraft/crates/ui-egui/src/control.rs:463-468`; `filmcraft/crates/ui-egui/src/panels/keyboard.rs:216-219` |

- **Bez kanala** (otvorena iz Dock-a) svaka aplikacija se zatvara preko macOS-a:
  `osascript -e 'if application "<putanja .app>" is running then' -e 'ignoring application responses' -e 'tell application "<putanja .app>" to quit' -e 'end ignoring' -e 'end if'`
  - Aplikacija se adresira putanjom, pa ne može da se pogodi neka druga kopija.
  - `ignoring application responses` je potreban jer aplikacija može da čeka korisnika.
  - `is running` sprečava da se ugašena aplikacija pokrene.
  - Provereno sa VectorCraft-om 0.9.0 (`docs/SMOKE.md` § 2026-10-12, korak 2).
- **Neprovereno:** ponašanje PhotoCraft-a pri zatvaranju preko macOS-a je izvedeno iz koda, ne iz provere.

### Kanal i kad se aplikacija otvori iz Dock-a (`launchctl setenv`)

**Provereno 2026-10-12** (macOS 27.0.1, VectorCraft 0.9.0; `docs/SMOKE.md` § 2026-10-12, korak 3): `launchctl setenv VECTORCRAFT_CONTROL_PORT 7979` uključuje kanal i kad se aplikacija otvori preko LaunchServices. Primer je `open -a`, kao Dock i Finder: proces nema argumente, a kanal na 7979 odgovara posle oko 2 s. Sve aplikacije čitaju port i iz `<APP>_CONTROL_PORT` (zbirna tabela).

- **Komanda:** `ork apps always-on <app>` postavlja:
  - `<APP>_CONTROL_PORT=<port>`;
  - za PhotoCraft i `PHOTOCRAFT_CONTROL_TOKEN_FILE`;
  - za VectorCraft i PhotoCraft i `<APP>_AUTOMATION_READ_ROOT` / `_WRITE_ROOT`.

  Upisuje i `apps.<app>.always_on = true`. `--off` radi `launchctl unsetenv`.
- **Trajanje:** promenljive važe za aplikacije pokrenute posle `setenv`, sve do odjave ili restarta računara. Aplikacija koja već radi mora da se ponovo pokrene. Zato daemon pri svakom startu ponovo primenjuje `always_on`.
- **Opseg:** promenljive vide svi procesi koje u toj sesiji pokreće launchd, ali `<APP>_*` čita samo ta aplikacija.

## Kako Orkestar šalje zahteve

Ovo radi `ork app <app> call|inspect|screenshot` preko daemon-a (`crates/craft/src/control.rs`, `crates/daemon/src/app_calls.rs`).

- **Veza:**
  - daemon drži jednu vezu po aplikaciji, a zahtevi jednoj aplikaciji idu jedan po jedan;
  - pre slanja proverava, bez čekanja, da li je aplikacija zatvorila vezu;
  - PhotoCraft-ovu vezu koja miruje 25 s zamenjuje novom, jer je PhotoCraft zatvara posle 30 s (§ Ograničenja veze);
  - na svakoj novoj PhotoCraft vezi prvi zahtev je `auth`.
- **Rok za odgovor:** 55 s, pre isteka aplikacijinih 60 s.
- **Greške u prenosu** (§ Rizične radnje, tačka 6):
  - **„zahtev nije poslat“** znači da zahtev nije stigao do aplikacije:
    - nema veze;
    - aplikacija je odbila vezu (`too many control connections`) ili token;
    - aplikacija je prekinula vezu resetom pre ikakvog odgovora. Aplikacija koja je pročitala celu liniju zatvara vezu uredno, pa reset znači da zahtev nije pročitan.
    - Napomena za limit veza: aplikacija upiše liniju greške i zatvori vezu ne čitajući zahtev (`vectorcraft/apps/vectorcraft/src/control_server.rs:43-47`). Ako je zahtev već poslat, macOS odgovara resetom, koji često obriše i tu liniju.
    - Takav zahtev daemon ponovi jednom na novoj vezi, sa portom iz trenutnog stanja aplikacije (možda je ponovo pokrenuta na drugom portu).
  - **„operacija je možda izvršena — proveri dokument“**: veza je pukla posle slanja ili odgovor nije stigao za 55 s. Izmena se tada nikad ne šalje ponovo. Metoda za čitanje (`ui.inspect`, snimak, `call --read`) dobija još jedan pokušaj.
  - Odgovor koji stigne kasnije prepoznaje se po `id` i preskače.
- **Dugi poslovi:**
  - PhotoCraft za `engine.execute`, `ui.menu.invoke`, `ui.dialog.confirm` i `app.save` dobija `"wait": false`, osim ako pozivalac sam zada `wait`;
  - posao se prati kroz `jobs.list` najviše 10 min;
  - ostale aplikacije nemaju API za poslove.
- **Snimak (`ork app <app> screenshot [--out FAJL] [--focus]`):**
  - aplikacija piše PNG u `~/Orkestar/snimci/<app>-<GGGGMMDD-ččmmss>.png` (UTC), što je pod write korenom; uz `--out` fajl se zatim premešta;
  - VectorCraft, PhotoCraft i DesignCraft dobijaju `"focus": false`, pa prozor ne izlazi ispred korisnikovog rada;
  - `--focus` šalje `"focus": true`; ostalim aplikacijama pre snimka šalje `ui.focus`;
  - ako aplikacija odbije putanju (npr. drugi write koren u config-u), snimak se traži kao base64 (za VectorCraft uz `data: true`);
  - pokriven ili minimizovan prozor ne daje snimak (tačka 8).
  - **Provereno 2026-10-12** (`docs/SMOKE.md`): dok je ispred bila igra preko celog ekrana, VectorCraft nije dao snimak ni uz `focus: true` ni posle `tell application … to activate`. `ui.render` je i tada napravio PNG.
- **Zapis:**
  - svaki poziv je zadatak `app_command`, ili deo zadatka zadatog kao `task_id`;
  - poziv beleži događaje `tool_call` i `tool_result`, a uspešan snimak i `screenshot`;
  - daemon događaje šalje i pretplatnicima;
  - aplikacija bez kanala odbija se pre toga, bez zapisa.

## Kako Orkestar zna šta koja verzija ume

Ovo radi `ork app <app> commands|diff` (`crates/craft/src/capabilities.rs`, `crates/daemon/src/commands.rs`).

- **Spisak daje aplikacija.** Orkestar čita `engine.commands`:
  - posle `ork apps start|restart`;
  - pri svakoj novoj vezi sa aplikacijom, ako za instaliranu verziju spisak još nije sačuvan. Tako se primeti ažuriranje i kad je aplikacija ponovo otvorena mimo Orkestra.
- **Čuvanje:** spisak se čuva po (aplikacija, verzija) u tabeli `capabilities`, pa se vidi i kad aplikacija ne radi. Verzija je `CFBundleShortVersionString` instaliranog paketa. `--refresh` čita spisak ponovo iz pokrenute aplikacije.
- **Oblik:** svih šest aplikacija vraća niz `{id, label, menu, shortcut, params, enabled}`, a neke i `ui: true` za UI komande (fixture-i u `crates/testkit/fixtures/craft/`).
- **Razvrstavanje** za politiku dozvola: čitanje, izmena ili rizično, a za rizične i razlog. Razlozi prate kolone § Rizične radnje: gašenje, odbacivanje izmena, pisanje preko fajla, brisanje ili premeštanje fajlova, kod, trajna podešavanja i izlazak van aplikacije. Prvo važi prvo pravilo koje se poklopi:
  1. **Komande koje ovaj dokument navodi** u odeljku „Rizične radnje“ svake aplikacije, sa uslovom iz dokumenta (npr. „uz `force: true`“). One se prepisuju u `capabilities.rs`, a test proverava da je svaka navedena u odeljku svoje aplikacije. Tu su i komande koje dokument opisuje kao bezopasne iako im ime zvuči opasno (LightCraft `photo.deletePermanently` briše samo iz kataloga).
  2. **Pravila po imenu:**
     - čitanje: poslednji deo počinje sa `inspect`, `list`, `get`, `info`, `query`, `describe`, `count`, `stats`, `status`, `commands` ili `screenshot`, ili se završava na `List`;
     - rizično:
       - `*.quit`;
       - `file|document|project|app.close*` i `.discard*`;
       - `*.revert`;
       - `*.save*` i `*.export*`, osim u `ui`, `clipboard`, `select`, `view` i `object` i osim `*Settings`;
       - brisanje sačuvanih stvari (`<preset|model|librar|template|profile|cache|recovery|script|lut|transcript|font|workspace>….delete|remove`);
       - `*.uninstall*`, a `clean`/`purge` samo nad sačuvanim stvarima;
       - `plugin.*`, `script.*`, `*.install*`, `*.download*`, `*.runScript`, `*.executeFile`;
       - `prefs.set|reset`, `shortcuts.set|reset|import` i uvoz preseta;
       - `*.print`, `*.reveal`, `*.openUrl`, `*.editIn*`;
     - otvaranje dijaloga (`*.dialog`, `*Dialog`) nije rizično, rizična je potvrda.
  3. **Sve ostalo je izmena.** Brisanje sloja, oblika ili swatch-a je izmena dokumenta koja se može poništiti.
- **Statično razvrstavanje:** ne gleda parametre. Komanda rizična samo uz neke parametre (`force`, `path` van `~/Orkestar`) vodi se kao rizična, a uslov je u napomeni. Proveru parametara radi politika dozvola.
- **Šta je novo:** `ork app <app> diff <stara> <nova>` poredi dve sačuvane verzije: nove, uklonjene i promenjene komande (parametri, naziv, razvrstavanje). `enabled` se ne poredi, jer zavisi od otvorenog dokumenta.
- **Provereno 2026-10-12** (`docs/SMOKE.md`): VectorCraft 0.9.0 ima 1007 komandi, od toga 54 za čitanje, 877 izmena i 76 rizičnih. Svih 25 komandi koje ovaj dokument navodi za VectorCraft postoji u 0.9.0.

## Kako politika dozvola gleda parametre

Ovo radi `crates/core/src/policy.rs`; tabela režima je u `docs/ARHITEKTURA.md` § Režimi dozvola.

- **Uslovi iz odeljaka „Rizične radnje“:** komanda rizična samo uz parametar bez njega je izmena:
  - VectorCraft: `file.revert {confirmed:true}`;
  - PhotoCraft: `edit.keyboardShortcuts {reset:true}`;
  - LightCraft: `library.import {mode:"move"}`, `library.xmpPreferences {autoWrite}`;
  - FilmCraft: `file.closeProject`/`file.closeAllProjects`/`file.newProjectFromTemplate {force:true}`, `file.import {replace:true}`, `media.makeOffline {deleteFiles:true}`, `file.projectManager {overwrite:true}`, `file.exportFrame {path}`.

  PhotoCraft i LightCraft `ui.screenshot` (i LightCraft `ui.render`) bez `path` ostaju čitanje.
- **Pozivi koji su rizični samo zbog parametara:** VectorCraft `ui.dialog.set {field:"discard", value:true}`, LightCraft `ui.clickWidget {id:"button:quitAnyway"|"button:libraryTemporary"}`.
- **Putanje:**
  - ključevi `path`, `file`, `filePath`, `filename`, `out`, `output`, `outPath`, `outputPath`, `outFile`, `outputFile`, `dest`, `destination`, `destPath`, `saveTo`, `dir`, `directory`, `folder`, `outDir`, `outputDir` (velika i mala slova svejedno; lista putanja daje svaku);
  - kod pisanja (rizik „pisanje preko fajla“, ili save/export/screenshot/render/write/package/copyTo po imenu) gledaju se svi, a kod ostalih komandi samo izlazni (`out…`, `dest…`, `saveTo`), pa `file.open {path}` ostaje izmena;
  - postojeći fajl van `~/Orkestar` je rizično pisanje preko fajla. Putanja se proverava posle `..` i simboličkih linkova;
  - folder van `~/Orkestar` je rizičan samo uz `conflict:"overwrite"` ili `overwrite:true`;
  - u `~/Orkestar` ili nov fajl bilo gde: izmena;
  - bez putanje, sa relativnom putanjom ili sa referencom tipa `$1.path` ne može se proveriti, pa komanda ostaje rizična kakva je razvrstana (npr. `file.save` u mestu).
- **Batch** (`command.batch {commands:[{command, params}]}`, `steps:[{id, params}]`): svaki korak se odlučuje posebno, važi najstroža odluka. VectorCraft koraci batch-a idu direktno u engine i zatvaraju bez pitanja.
- **Klik po koordinatama** (`ui.click {x, y}`) politika ne može da proveri: to je izmena.

## Kako Orkestar prosleđuje zvanični MCP

Ovo radi Orkestar MCP hub (`crates/daemon/src/official.rs`, `crates/core/src/hub.rs`).

- `<app>-cli` se koristi samo ako je iz istog izdanja kao instalirana aplikacija. Inače hub kaže agentu i u logu „nije iz izdanja aplikacije“ i predlaže `ork install-cli <app>`.
- Pokretanje: `<app>-cli mcp --connect 127.0.0.1:<port>` (VectorCraft, LightCraft, DesignCraft) ili `--bridge 127.0.0.1:<port>` (EffectCraft, FilmCraft, a PhotoCraft i sa `--control-token-file`), ka aplikaciji koja radi sa Orkestrovim kanalom.
- Jedan proces po aplikaciji, zajednički za sve njene zadatke; posle pada se ponovo pokreće pre sledećeg poziva. Poziv tokom kog je proces pao se ne ponavlja.
- Alati se nude kao `<app>__<alat>` i čuvaju po verziji u `capabilities.tools_json`, sa razvrstavanjem:
  - rizična reč u imenu (quit, close, delete, save, export, plugin, script, install, print…) daje rizično; save/export politika proverava i po putanji;
  - `readOnlyHint` ili alat sa liste za čitanje (`command_list`, `doc_inspect`, `render_preview`, `ui_inspect`, `ui_screenshot`, …) daje čitanje;
  - sve ostalo je izmena. CLI-jevi označavaju skoro sve kao `destructive` (i `ui_click`), pa sam `destructiveHint` ne znači rizično;
  - `command_run`/`run_command`/`invoke_menu` se odlučuju kao komanda koju pokreću, `command_batch` korak po korak, `ui_control` kao metoda kanala.
- **Provereno 2026-10-12:** pravi `vectorcraft-cli` 0.9.0 daje 32 alata (isto kao tabela gore), svi su u `tools/list` hub-a, a `doc_inspect` stiže do aplikacije.

## Kako Orkestar proverava zvanična izdanja

Ovo radi `ork updates [--refresh] [--json]` (`crates/craft/src/releases.rs`, `crates/daemon/src/updates.rs`).

- **Upit:** `curl -fsSL --max-time 20 -H "User-Agent: orkestar" <updates.release_url>`, sa sistemskim `curl`-om (bez TLS crate-ova).
  - Podrazumevani `release_url` je `https://api.github.com/repos/storytold/{app}/releases/latest`; `{app}` je ime aplikacije.
  - Testovi umesto toga koriste lokalne `file://` fixture-e (`crates/testkit/fixtures/releases/`, pravi odgovori od 2026-10-11, skraćeni).
  - Svih šest aplikacija se proverava istovremeno.
- **Iz odgovora:**
  - čitaju se `tag_name` (verzija je tag bez `v`), `name`, `published_at`, `html_url` i `assets[].name`/`browser_download_url`/`size`;
  - fajlovi se prepoznaju po tačnom imenu (§ Paketi i izdanja): `<app>-<v>-macos-universal.dmg`, `<app>-cli-<v>-macos-universal.zip` i `SHA256SUMS.txt`;
  - CLI zip druge verzije se ne računa, jer aplikacija i CLI uvek dolaze iz istog izdanja.
- **Poređenje:** semver (`0.9.0 < 0.10.0`; pre-release je pre izdanja; `+build` se ne gleda). Stanja su:
  - „najnovija“;
  - „dostupno ažuriranje“;
  - „dostupna, nije instalirana“;
  - „instalirana je novija od zvanične“;
  - „nepoznato“, kad izdanje nije poznato ili se verzije ne mogu porediti.
- **Keš** (tabela `releases`):
  - GitHub bez prijave dozvoljava 60 upita na sat, pa se izdanje ponovo čita tek posle `updates.check_every_hours` sati (podrazumevano 6) ili kad se promeni `release_url`;
  - `--refresh` čita odmah;
  - kad provera ne uspe (nema mreže, 403 zbog ograničenja, nema izdanja), prikazuje se poslednje poznato izdanje uz grešku na srpskom, a nova provera ide tek posle 15 minuta, osim uz `--refresh`.
- **Provereno 2026-10-12** sa pravim GitHub-om (`docs/SMOKE.md`):

  | aplikacija | tag | objavljeno (UTC) |
  |---|---|---|
  | VectorCraft | `v0.9.0` | 2026-10-11 00:56 |
  | PhotoCraft | `v0.7.0` | 2026-10-11 02:12 |
  | LightCraft | `v0.6.0` | 2026-10-11 00:54 |
  | DesignCraft | `v0.6.0` | 2026-10-11 00:51 |
  | EffectCraft | `v0.8.0` | 2026-10-11 02:10 |
  | FilmCraft | `v0.6.0` | 2026-10-11 00:28 |

  - Svako izdanje ima 24 fajla, među njima DMG, CLI zip i `SHA256SUMS.txt` za macOS, kao i pakete za Linux, Windows, FreeBSD i web.
  - Ime izdanja je `<App> v<v>`, što za DesignCraft potvrđuje ono što se iz repoa nije videlo (§ Paketi i izdanja).

## Kako Orkestar instalira, ažurira i vraća verziju

Ovo radi `ork install <app>`, `ork update <app>|--all`, `ork install-cli <app>` i `ork rollback <app>`, uvek uz `--yes` ili potvrdu u terminalu (`crates/craft/src/install.rs`, `crates/daemon/src/install.rs`).

1. **Preuzimanje i provera, pre bilo kakve izmene:**
   - `install` i `update` uzimaju najnovije izdanje, pitano odmah;
   - `install-cli` uzima izdanje instalirane verzije (`updates.release_tag_url`, podrazumevano `…/releases/tags/v{version}`), pa su aplikacija i CLI uvek iz istog izdanja;
   - fajlovi idu u `~/.orkestar/cache/downloads/<app>-<v>/` (`curl -fL`) i proveravaju se sa `shasum -a 256` prema `SHA256SUMS.txt` istog izdanja;
   - fajl koji se ne slaže briše se, a sve se prekida bez izmena; fajl koga nema u `SHA256SUMS.txt` se ne instalira;
   - zatim se prikazuju fajlovi, njihovi SHA256 i numerisani koraci;
   - posle potvrde Orkestar ponovo pravi plan iz istih fajlova (ponovo ih proverava) i radi samo ako su verzije iste kao u prikazanom planu.
2. **Aplikacija koja radi** zatvara se regularno (§ Regularno zatvaranje), pa korisnik može da sačuva izmene.
   - Ako se ne zatvori za 30 s, sve se prekida bez izmena; SIGTERM se ne šalje.
   - Posle zamene se ponovo pokreće sa kanalom, a daemon čita komande nove verzije.
3. **`.app` iz DMG-a:**
   - `hdiutil attach -nobrowse -readonly -noautoopen -mountpoint <naš folder>`;
   - `ditto <App>.app` u skriveni folder `.orkestar-<app>-<v>` pored odredišta;
   - `hdiutil detach`, i kad nešto ne uspe (uz `-force` ako treba);
   - provera da je kopija baš ta aplikacija i verzija (`Info.plist`).
   - **Zamena:**
     - stara `.app` ide u `~/.orkestar/stare-verzije/<App>-<v>.app`, a nova na njeno mesto;
     - ako nova ne može da se postavi, stara se vraća;
     - čuva se najnovijih `updates.keep_old_versions` (podrazumevano 2), starije se brišu.
   - Odredište je mesto instalirane aplikacije, a za novu instalaciju `install_dir` (podrazumevano `/Applications`; treba da bude i u `app_dirs`).
4. **Gatekeeper:**
   - `spctl -a -vv` nove `.app` je samo informacija;
   - kad je odbije, korisnik dobija upozorenje, a Orkestar ne menja podešavanja Gatekeeper-a;
   - preuzimanje preko `curl`-a ne dodaje `com.apple.quarantine`, pa macOS pri prvom otvaranju ne pita kao za fajl iz browser-a. Zato Orkestar sam pita `spctl`.
5. **CLI:**
   - `ditto -x -k` u privremeni folder;
   - sadržaj foldera `<app>-cli-<v>-macos-universal/` (izvršni fajl i licence) postaje `~/.orkestar/bin/<app>/<v>/`;
   - `~/.orkestar/bin/<app>/current` pokazuje na verziju u upotrebi (`ork apps status` je prikazuje), a starije verzije CLI-ja ostaju.
6. **Vraćanje:**
   - `ork rollback` vraća najnoviju sačuvanu verziju iz `stare-verzije`, a trenutna odlazi tamo;
   - `current` za CLI se vraća na tu verziju ako je sačuvana.
7. **Prava:** ništa ne ide preko `sudo`-a. Kad Orkestar nema prava za pisanje u folder, poruka predlaže `install_dir` u koji sme da piše (npr. `~/Applications`) ili ručnu instalaciju iz DMG-a.
8. **Zapis:**
   - svaka promena je red u `updates` (`started` → `ok`/`failed`) i zapis u `audit` (`install`, `update`, `install_cli`, `rollback`);
   - red u `apps` se osvežava;
   - posle uspešne promene brišu se preuzimanja drugih verzija te aplikacije (svako izdanje ima nekoliko stotina MB).
- **Provereno 2026-10-12** sa pravim izdanjima (`docs/SMOKE.md`):
  - `vectorcraft-cli` 0.9.0 je instaliran i `--version` radi;
  - LightCraft 0.6.0 je instaliran iz pravog DMG-a u privremeni `install_dir`: `LightCraft.app` je u korenu DMG-a, a `spctl` kaže „accepted, source=Notarized Developer ID“;
  - CLI zip sadrži izvršni fajl, `README.md` i licence.

## VectorCraft

Repo `vectorcraft` HEAD `2ac3ba2b` (2026-10-12), verzija `0.9.0` (`vectorcraft/Cargo.toml:6-7`). Instaliran je `/Applications/VectorCraft.app` 0.9.0, ista verzija kao HEAD.

### Paket (macOS)

- `.app`: `VectorCraft.app` (`vectorcraft/packaging/macos/package.sh:42`). Izvršni fajl je `Contents/MacOS/VectorCraft`: `CFBundleExecutable` = `VectorCraft` (`vectorcraft/packaging/macos/Info.plist.in:13-14`; `vectorcraft/packaging/macos/package.sh:103-104`). `CFBundleName` i `CFBundleDisplayName` su `VectorCraft` (`vectorcraft/packaging/macos/Info.plist.in:9-12`).
- Bundle id: `ai.storyteller.vectorcraft` (`vectorcraft/packaging/macos/Info.plist.in:15-16`).
- `-cli` u `.app`-u: **nema**; u `.app` ide samo desktop binar (`vectorcraft/packaging/macos/package.sh:115`). CLI je poseban zip (`vectorcraft/docs/mcp.md:43`; `vectorcraft/packaging/macos/package.sh:178-187`).
- Verzije: `vectorcraft --version` ispisuje `vectorcraft <ver>` (`vectorcraft/apps/vectorcraft/src/main.rs:616-618`), a `vectorcraft-cli --version` ispisuje `vectorcraft-cli <ver>` (`vectorcraft/apps/vectorcraft-cli/src/main.rs:136-139`).

### Kontrolni kanal

**Uključivanje**
- Flag `--control <port>` ili env `VECTORCRAFT_CONTROL_PORT`; flag ima prednost (`vectorcraft/apps/vectorcraft/src/main.rs:597`, `:614`). Env nije opisan u `docs/control-protocol.md`, postoji samo u kodu (`vectorcraft/apps/vectorcraft/src/main.rs:9`).
- **Podrazumevanog porta nema.** `7979` je podrazumevana adresa samo za MCP klijent (`DEFAULT_ADDR = "127.0.0.1:7979"`, `vectorcraft/crates/mcp/src/lib.rs:33`).
- Sluša samo na `127.0.0.1:<port>` (`vectorcraft/apps/vectorcraft/src/control_server.rs:28`; `vectorcraft/docs/control-protocol.md:3`).
- Ako port ne može da se zauzme, poruka ide na stderr i aplikacija radi **bez** kanala (`vectorcraft/apps/vectorcraft/src/control_server.rs:28-35`).
- `--control=PORT` **ne radi**: tretira se kao fajl za otvaranje. Neispravna vrednost tiho isključuje kanal (`vectorcraft/apps/vectorcraft/src/main.rs:613-620`).

**Token**
- **Nema**: „The port has no authentication“ (`vectorcraft/docs/control-protocol.md:18-19`).
- Linija koja nije JSON objekat sa string `method`-om dobija grešku i zatvara vezu, kao zaštita od HTTP krijumčarenja (`vectorcraft/apps/vectorcraft/src/control_server.rs:81-104`, `:155-157`).

**Automation roots**
- Zadaju se flagovima `--automation-read-root <dir>` i `--automation-write-root <dir>` (radi i oblik `--flag=<dir>`) ili env-om `VECTORCRAFT_AUTOMATION_READ_ROOT` i `VECTORCRAFT_AUTOMATION_WRITE_ROOT`. Prazan env se ne računa, a flag poništava env (`vectorcraft/apps/vectorcraft/src/main.rs:598-600`; `vectorcraft/apps/vectorcraft/src/automation_args.rs:18-46`; `vectorcraft/docs/control-protocol.md:27-29`, `:39-42`).
- Neispravan flag zaustavlja aplikaciju, i bez `--control`: nedostaje ili je prazna vrednost, umesto vrednosti je druga opcija, ili je flag naveden dvaput (`vectorcraft/apps/vectorcraft/src/main.rs:604-611`).
- Uz `--control` koreni moraju biti postojeći folderi, inače aplikacija ne startuje; bez `--control` se ignorišu (`vectorcraft/apps/vectorcraft/src/main.rs:648-663`; `vectorcraft/docs/control-protocol.md:35-36`).
- Ograničavaju sve čitanje (open, place, relink, biblioteke, plug-in-ovi…) i sve pisanje (save, export, package, snimci…). To važi za zahteve kanala, ubrizgani ulaz (`ui.click`, `ui.key`…), pozadinske save/export poslove i snimke prozora (`vectorcraft/docs/control-protocol.md:30-31`, `:44-46`).
- Izostavljen koren ne daje nikakav pristup (`vectorcraft/docs/control-protocol.md:35`).
- Ograničenje važi za ceo proces, uključujući radne niti (`vectorcraft/apps/vectorcraft/src/main.rs:805-810`).
- Nisu ograničeni korisnik za tastaturom i sopstveni folderi aplikacije: prefs, Data Recovery, biblioteke, Fonts (`vectorcraft/docs/control-protocol.md:46-50`).
- Tekstovi grešaka: `automation path rejected: outside the write root …` i `automation filesystem access is not granted: write authority is absent: …` (`vectorcraft/crates/engine/src/file_access.rs:97-107`).

**Izolovan profil**
- `VECTORCRAFT_CONFIG_DIR=<dir>`: podešavanja idu u `<dir>/ui.json`, bez uvoza iz DrawCraft profila (`vectorcraft/apps/vectorcraft/src/profile.rs:10-14`).
- Isti koren obuhvata:
  - `logs` (`vectorcraft/apps/vectorcraft/src/main.rs:191-194`);
  - `Swatches`, `Graphic Styles`, `Libraries` i `Data Recovery` (`vectorcraft/apps/vectorcraft/src/main.rs:759-775`);
  - `Fonts` (`vectorcraft/apps/vectorcraft/src/prefs_dir.rs:21-25`).
- Prazna vrednost isključuje sve te putanje (`vectorcraft/apps/vectorcraft/src/profile.rs:13`; `vectorcraft/docs/control-protocol.md:6-9`).
- `VECTORCRAFT_NO_PREFS` isključuje prefs, log fajl (log ide samo na stderr), podrazumevani folder za oporavak i folder biblioteka (`vectorcraft/apps/vectorcraft/src/main.rs:196-199`, `:638-646`, `:766-775`).

**Format**
- Zahtev `{"id":1,"method":"ui.inspect","params":{}}`, odgovor `{"id":1,"ok":true,"result":{…}}`, greška `{"id":1,"ok":false,"error":"…"}` (`vectorcraft/docs/control-protocol.md:3-4`; `vectorcraft/crates/ui-egui/src/control.rs:60-71`).
- `id` i `params` su opcioni (`null` / `{}`), prazne linije se preskaču (`vectorcraft/apps/vectorcraft/src/control_server.rs:85-103`).
- Numeričkih kodova nema, greška je samo tekst (`vectorcraft/apps/vectorcraft/src/control_server.rs:46`, `:65`; `vectorcraft/crates/ui-egui/src/control.rs:141`, `:296`, `:361`; `vectorcraft/crates/ui-egui/src/lib.rs:690`). Tipični tekstovi: `"timeout"`, `"too many control connections"`, ``"unknown method `…`"``, ``"missing `command`"``, `"no dialog open"`, `"internal error: … (please report this bug)"`.
- Otvoreni dijalog nije greška; rezultat je tada `{"pending":"<vrsta dijaloga>"}` (`vectorcraft/crates/ui-egui/src/unsaved.rs:62-68`).

**Ograničenja veze**
- Najviše 16 istovremenih veza; sledeća dobija liniju greške i zatvara se (`vectorcraft/apps/vectorcraft/src/control_server.rs:23-24`, `:43-47`).
- Neaktivna veza se **ne zatvara** (`vectorcraft/apps/vectorcraft/src/control_server.rs:59-66`, `:272-273`).
- Rok za odgovor je 60 s, posle čega stiže `{"ok":false,"error":"timeout"}`, a veza ostaje otvorena (`vectorcraft/apps/vectorcraft/src/control_server.rs:65`). UI nit ipak kasnije izvrši zahtev (`vectorcraft/crates/ui-egui/src/lib.rs:681-694`).
- Linija najviše 4 MiB; duža daje grešku i zatvara vezu. Veličina odgovora nije ograničena (`vectorcraft/apps/vectorcraft/src/control_server.rs:20-22`, `:123-124`).
- Svi zahtevi sa svih veza idu u jedan kanal i obrađuju se po frejmu na UI niti (`vectorcraft/crates/ui-egui/src/lib.rs:681-708`).

**Metode**

| metoda | grupa | opis | izvor (`vectorcraft/crates/ui-egui/src/control.rs`) |
|---|---|---|---|
| `engine.commands` | čitanje | sve engine i UI komande (label, shortcut, params, enabled, `ui`) | `:73-79`, `:146` |
| `document.inspect {depth?, childLimit?}` | čitanje | stablo, selekcija, istorija | `:147` |
| `ui.inspect` | čitanje | alat, UI, `documents[{title,dirty}]`, `activeDocument`, `background`, `fileDialog`… | `:81-111`, `:148` |
| `ui.menu.list`, `ui.contextMenu.list`, `ui.tool.list` | čitanje | meniji, kontekstni meni, alati | `:149-152` |
| `ui.render {path?, scale?, artboard?, data?}` | čitanje | PNG artborda bez prozora | `:324-350` |
| `engine.execute`, `ui.menu.invoke`, `command` `{command\|id, params}` | izmena | bilo koja komanda; `command` je nedokumentovan alias | `:140-145` |
| `app.open {path}` | izmena | UI `file.open` | `:351` |
| `app.save {path?, svg?…}` | izmena | `file.save` | `:352` |
| `app.export` | izmena | sa `path` piše fajl; bez njega vraća `{dataBase64, format, bytes}` | `:353-357` |
| `ui.tool.select {tool}` | UI | izbor alata | `:151` |
| `ui.pointer {events:[{kind,x,y,space?,mods?,pressure?,holdMs?}]}` | UI | gest; vraća selekciju, `key` i alat | `:153-187` |
| `ui.key`, `ui.text` | UI | sintetička tastatura | `:188-199`, `:246-250` |
| `ui.move`, `ui.click`, `ui.drag`, `ui.wheel` | UI | egui ulaz u ekranskim tačkama (`ui.move` nije u tabeli u dokumentaciji) | `:200-245` |
| `ui.set {brightness?, panel?, rulers?, outline?, grid?, smartGuides?, boundingBox?, controlBar?}` | UI | i nedokumentovani `status` i `closePanel` | `:251-289` |
| `ui.dialog.set`, `.confirm`, `.cancel` | UI | otvoreni dijalog | `:290-302` |
| `ui.resize`, `ui.focus` | UI | prozor | `:303-312` |
| `ui.screenshot {path?, data?, focus?=true}` | UI / async | odgovor tek posle prikazanog frejma, greška posle ~8 s | `:313-323`; `vectorcraft/crates/ui-egui/src/lib.rs:695-704` |
| — | poslovi | API za poslove **nema**. Pozadinski save/export odmah vraća `{path, background:true, status}`, a tekući poslovi su u `ui.inspect` → `background` | `vectorcraft/docs/control-protocol.md:83-84`; `:106-109` |
| `app.quit` | ostalo | gašenje (vidi Rizične radnje) | `:358-360` |

### Komande za dokumente

| radnja | ID / metoda i glavni parametri | izvor |
|---|---|---|
| otvaranje | `app.open {path}` (UI `file.open`; bez `path` otvara dijalog) → `{index,title,format,warnings,…}` ili `null`. Engine: `document.open {path}` ili `{name,dataBase64}`, plus `pages?`, `cropTo?`, `password?`, `textAs?`, `layers?`, `colorMode?`, `dxf?` | `vectorcraft/crates/ui-egui/src/menus.rs:61-66`, `:933-936`; `vectorcraft/crates/engine/src/cmd/fileio/mod.rs:82-89` |
| otvaranje (ostalo) | `file.newFromTemplate {path}`, `file.openRecent1`…`file.openRecent30`, `file.list {path}` (lista foldera, u okviru read korena) | `vectorcraft/crates/engine/src/cmd/fileio/save.rs:631-637`; `vectorcraft/crates/ui-egui/src/menus.rs:79-88`; `vectorcraft/crates/engine/src/cmd/fileio/mod.rs:91-97` |
| formati za čitanje | `vectorcraft`, `drawcraft`, `svg`, `svgz`, `pdf`, `ai`, `ait`, `png`, `jpg`, `jpeg`, `gif`, `webp`, `tif`, `tiff`, `bmp`, `psd`, `psb`, `vctemplate`, `dxf`, `emf`, `wmf`, `eps`, `af`, `afdesign`, `afpub` | `vectorcraft/crates/engine/src/cmd/fileio/mod.rs:588-614` |
| novi dokument | `file.new {preset?, name?, width?, height?, units?, orientation?, artboards?, colorMode?, …}` → `{index, previewMode}`; `file.newDialog {}` otvara dijalog | `vectorcraft/crates/engine/src/cmd/edit.rs:17-24`; `vectorcraft/crates/ui-egui/src/menus.rs:168` |
| izvoz | `app.export` / `document.export {path?, format?, artboard?, artboards?, range?, useArtboards?, scale?/ppi?, selectedOnly?, …}`. Formati: `svg`, `svgz`, `pdf`, `png`, `jpg`, `webp`, `gif`, `png8`, `txt`, `dxf`, `eps`, `emf`, `wmf`, `tiff`, `bmp`, `tga`, `psd`, `vectorcraft`, `template`. Dokument zadržava svoju putanju | `vectorcraft/crates/engine/src/cmd/fileio/mod.rs:109-115`; `vectorcraft/docs/control-protocol.md:71-81` |
| izvoz (posebni) | `document.exportPdf`, `document.exportDxf`, `document.exportEps`, `document.exportSelection`, `document.exportForScreens`, `document.exportForOffice`, `document.exportForWeb` | `vectorcraft/crates/engine/src/cmd/fileio/pdf.rs:108`; `vectorcraft/crates/engine/src/cmd/fileio/dxf.rs:20`; `vectorcraft/crates/engine/src/cmd/fileio/eps.rs:27`; `vectorcraft/crates/engine/src/cmd/fileio/mod.rs:118`, `:127`, `:163`; `vectorcraft/crates/engine/src/cmd/webexport.rs:31` |
| izvoz (dijalozi) | `file.exportAs`, `file.export.svg`, `file.export.png`, `file.export.pdf`, `file.exportForScreens`, `file.saveForWeb`, `file.exportSelection`; bez params otvaraju dijalog | `vectorcraft/crates/ui-egui/src/menus.rs:155`, `:160`, `:162`, `:362`, `:594`, `:688`, `:700` |
| uvoz / place | `file.place {path \| name+dataBase64, link?, text?, page?, …}`; UI oblik `{path?\|paths?}` bez putanje otvara dijalog `place` | `vectorcraft/crates/engine/src/cmd/place/mod.rs:56-62`; `vectorcraft/crates/ui-egui/src/menus.rs:73-78`; `vectorcraft/docs/control-protocol.md:77` |
| čuvanje | `app.save` → `file.save`; engine `document.save {path?, format?: vectorcraft\|template\|pdf\|svg\|svgz\|ai, options?, svg?, acknowledgeLoss?}` | `vectorcraft/crates/ui-egui/src/menus.rs:67-72`, `:939`; `vectorcraft/crates/engine/src/cmd/fileio/save.rs:23`, `:595-601` |
| save as, kopija, šablon | `file.saveAs`, `file.saveCopy`, `file.saveAsTemplate` `{path?, format?, options?}` | `vectorcraft/crates/engine/src/cmd/fileio/save.rs:604-628` |
| zatvaranje | `file.close {index?}`, `file.closeAll {}` | `vectorcraft/crates/engine/src/cmd/edit.rs:25`; `vectorcraft/crates/engine/src/cmd/docmenu.rs:212`; `vectorcraft/crates/ui-egui/src/menus.rs:1259-1264` |
| vraćanje na sačuvano | `file.revert {confirmed?}` | `vectorcraft/crates/engine/src/cmd/fileio/save.rs:640-645` |
| gašenje | `app.quit` (metoda i UI komanda, Cmd+Q) | `vectorcraft/crates/ui-egui/src/menus.rs:369`, `:1265`; `vectorcraft/crates/ui-egui/src/control.rs:360` |

### Rizične radnje

**Gašenje**
- `app.quit` za svaki izmenjen dokument otvara dijalog `saveChanges` i vraća `{"pending":"saveChanges"}` (`vectorcraft/crates/ui-egui/src/unsaved.rs:37-50`). Odgovori (`vectorcraft/docs/control-protocol.md:71`):
  - `ui.dialog.confirm` čuva;
  - `ui.dialog.set {field:"discard", value:true}` pa `ui.dialog.confirm` odbacuje izmene;
  - `ui.dialog.cancel` prekida gašenje.
- Bez izmena vraća `null`, briše kopije za oporavak i zatvara prozor (`vectorcraft/crates/ui-egui/src/unsaved.rs:44-50`; `vectorcraft/apps/vectorcraft/src/main.rs:136-138`).
- Dok je fajl dijalog otvoren, odbija se porukom `"A file dialog is open: choose there first"` (`vectorcraft/crates/ui-egui/src/picks.rs:131-133`; `vectorcraft/docs/control-protocol.md:83`).
- Zatvaranje prozora iz OS-a pita isto (`vectorcraft/crates/ui-egui/src/lib.rs:985-994`).
- U headless MCP režimu `app.quit` ne radi ništa (`vectorcraft/crates/mcp/src/headless.rs:320`).

**Zatvaranje bez čuvanja**
- U aplikaciji `file.close` i `file.closeAll` pitaju isto kao gašenje; odbacivanje ide preko `discard` (`vectorcraft/crates/ui-egui/src/unsaved.rs:1-8`, `:92`).
- **Engine** `file.close` i `file.closeAll` zatvaraju bez pitanja (`vectorcraft/crates/engine/src/cmd/edit.rs:120-126`; `vectorcraft/crates/engine/src/cmd/docmenu.rs:672-678`). Tako rade u headless režimu i unutar `command.batch`, čiji koraci idu direktno u engine (`vectorcraft/crates/engine/src/cmd/fileio/batch.rs:71`; `vectorcraft/crates/engine/src/lib.rs:1177-1184`; `vectorcraft/crates/engine/src/cmd/fileio/mod.rs:136-142`).
- `file.revert` odbacuje izmene. Aplikacija pita, osim uz `confirmed: true` (`vectorcraft/crates/ui-egui/src/menus.rs:948`).

**Pisanje preko postojećeg fajla**
- Save i export sa `path` pišu odmah, atomski (privremeni fajl, pa preimenovanje), bez pitanja; parametar `overwrite` **ne postoji** (`vectorcraft/crates/format/src/atomic.rs:1-13`; `vectorcraft/apps/vectorcraft/src/main.rs:396-399`).
- Izuzetak: pisanje preko fajla iz kog je dokument otvoren, kad je otvaranje nešto izgubilo.
  - Engine tada odbija bez `acknowledgeLoss: true` (`vectorcraft/crates/engine/src/cmd/fileio/load.rs:434-452`).
  - Aplikacija pita „Replace “…”, the file this document was opened from?“ (`vectorcraft/crates/ui-egui/src/io.rs:356-370`).
  - CLI `convert` odbija OUT = IN pri gubitku bez `--replace-lossy` (`vectorcraft/apps/vectorcraft-cli/src/main.rs:92-94`).

**Brisanje**
- Opšte komande za brisanje fajlova **nema**; nema ni `remove_file` u engine, ui-egui i app kodu.
- Brišu sledeće komande:
  - `library.delete` briše fajl biblioteke, bez undo-a (`vectorcraft/crates/engine/src/cmd/library.rs:487-493`);
  - `file.recovery.discard` briše kopije za oporavak (`vectorcraft/crates/engine/src/cmd/recovery.rs:927-933`);
  - `flattener.presets.delete`, `pdf.preset.delete`, `print.presets.delete` i `perspective.presets.delete` brišu presete (`vectorcraft/docs/control-protocol.md:323`, `:331`, `:604-605`, `:688`).

**Plug-in-ovi**
- `plugin.install {path | dataBase64, replace?}` instalira samo za ovu sesiju (`vectorcraft/crates/engine/src/cmd/plugin.rs:224-230`; `vectorcraft/docs/mcp.md:2792`).
- Instaliraju i `ui.installPlugin {path?}` i otvaranje ili prevlačenje `.wasm` fajla (`vectorcraft/crates/ui-egui/src/menus.rs:749-752`; `vectorcraft/docs/control-protocol.md:77`).
- `plugin.remove {id}` uklanja plug-in (`vectorcraft/crates/engine/src/cmd/plugin.rs:232`), a `plugin.run` može da briše objekte (`vectorcraft/crates/engine/src/cmd/plugin.rs:215`).
- Trajna instalacija ide preko prefs `pluginsFolder`, koji automatizacija sme da usmeri samo unutar korena (`vectorcraft/docs/mcp.md:87-88`).

**Ostalo**
- `file.print {settings?, printer?, toFile?, path?}` štampa na pravi štampač bez dijaloga (`vectorcraft/docs/control-protocol.md:593-594`).
- `prefs.set` i `prefs.reset` trajno menjaju podešavanja (`vectorcraft/crates/engine/src/cmd/prefscmds.rs:568`, `:576`).
- `text.addFontFiles` kopira fontove u Fonts folder aplikacije (`vectorcraft/crates/engine/src/cmd/fontfiles.rs:87-93`).
- `file.package` piše folder (`vectorcraft/crates/engine/src/cmd/package.rs:23`).
- Spoljne aplikacije pokreću:
  - `file.reveal` (`vectorcraft/crates/ui-egui/src/menus.rs:643`);
  - `links.editOriginal` i `links.reveal` (`vectorcraft/docs/control-protocol.md:514-515`);
  - `attributes.openUrl` (`vectorcraft/docs/control-protocol.md:350`) i `file.saveForWeb.browser` (`:576`);
  - `print.printerSetup` (`vectorcraft/docs/control-protocol.md:594`) i `openLocation` u Export for Screens (`:85`).

### `vectorcraft-cli mcp`

**Režimi** (`vectorcraft/apps/vectorcraft-cli/src/main.rs:151-200`; `vectorcraft/docs/mcp.md:9-14`, `:94-98`)
- `--connect ADDR` se povezuje na pokrenutu aplikaciju i glasno pada ako je nema.
- `--headless` pokreće sesiju u procesu.
- Bez flaga probava `127.0.0.1:7979` i **tiho** prelazi na headless; režim se vidi samo na stderr-u (`vectorcraft/apps/vectorcraft-cli/src/main.rs:194-200`).
- `--automation-read-root` i `--automation-write-root` (i oblik `=DIR`) podrazumevaju headless; uz `--connect` su greška.
- `--bridge` **ne postoji**; svaka druga opcija daje ``unknown mcp option `…` `` (`vectorcraft/apps/vectorcraft-cli/src/main.rs:172`).
- Remote veza: rok 800 ms za povezivanje i 90 s za čitanje, uz jedan ponovni pokušaj na novoj vezi (`vectorcraft/crates/mcp/src/backend.rs:43-47`, `:81-90`). Taj pokušaj ponovo šalje istu liniju, pa je moguće dvostruko izvršenje.

**Ostale podkomande** (sve headless, bez korena; `vectorcraft/apps/vectorcraft-cli/src/main.rs:3-11`, `:67-108`, `:124-141`)
- `run [--in F] [--cmd ID [--params JSON]]… [--export F]… [--scale N]`
- `convert IN OUT [--scale] [--artboard|--range] [--outline-text] [--replace-lossy]`
- `commands`, `info FILE`, `bench FILE`, `perf`, `help`

**Alati** (32)

| alat | opis | izvor (`vectorcraft/crates/mcp/src/tools.rs`) |
|---|---|---|
| `command_list`, `list_commands` | katalog komandi (`filter`, `enabled_only`/`enabledOnly`) | `:83`, `:132` |
| `command_run`, `run_command`, `invoke_menu` | pokretanje komande po id-u | `:90`, `:142`, `:284`, `:748` |
| `command_batch` | koraci redom, `atomic`, reference `$N.path` | `:97` |
| `doc_inspect`, `inspect_document` | pregled dokumenta | `:107`, `:152` |
| `render_preview` | PNG artborda | `:114` |
| `ui_inspect`, `inspect_ui`, `ui_screenshot` | stanje UI-ja i snimak prozora (samo remote) | `:123`, `:125`, `:165` |
| `select_tool`, `pointer_gesture`, `press_key`, `type_text`, `open_panel` | alati i UI | `:172`, `:179`, `:267`, `:277`, `:291` |
| `draw_path`, `draw_shape`, `set_paint`, `add_text`, `apply_effect`, `pathfinder`, `transform`, `create_graph`, `text_wrap` | crtanje i izmene | `:204`, `:221`, `:252`, `:352`, `:374`, `:388`, `:401`, `:423`, `:443` |
| `screenshot` | PNG artborda ili prozora (`window: true`), `path?` | `:298` |
| `open_file` | `app.open` | `:313`, `:824` |
| `save_file` | `app.save {path?}` | `:323`, `:825` |
| `export` | `document.export`, svi formati za pisanje | `:333` |
| `undo`, `redo` | `edit.undo`, `edit.redo` | `:457-458` |

Server nudi i 5 promptova, 3 resursa i 4 šablona resursa (`vectorcraft/docs/mcp.md:113-152`).

### Izdanja

- macOS: `vectorcraft-<v>-macos-universal.dmg` i `vectorcraft-cli-<v>-macos-universal.zip` (`vectorcraft/packaging/macos/package.sh:4-5`, `:43-44`; `vectorcraft/.github/workflows/release.yml:104`; `vectorcraft/docs/releasing.md:47`).
- DMG volumen se zove `VectorCraft`, bez verzije (`vectorcraft/packaging/macos/package.sh:158`).
- `SHA256SUMS.txt` pokriva sve asset-e (`vectorcraft/.github/workflows/release.yml:483`).
- Tag je `v<ver>`, naslov `VectorCraft v<ver>`, izdanje je draft (`vectorcraft/.github/workflows/release.yml:487-488`).
- Ostale platforme (msi, portable zip, AppImage, deb, rpm, tar.gz, flatpak, web zip): `vectorcraft/docs/releasing.md:44-57`.
- Za razliku od ostalih, ovde se ceo release workflow nalazi u repou.

### Napomene

**Port i režim MCP-a**
- Neuspelo zauzimanje porta ispisuje se samo na stderr (`vectorcraft/apps/vectorcraft/src/control_server.rs:31`). Orkestar zato dodeljuje jedinstven port i proverava vezu pozivom `ui.inspect`.
- `vectorcraft/AGENTS.md:51` kaže da sve Craft aplikacije po konvenciji koriste isti port 7979.
- Orkestar uvek eksplicitno prosleđuje `--connect 127.0.0.1:<port>`, jer bez njega MCP tiho prelazi na headless.

**Timeout i fokus**
- Timeout ne poništava komandu. Posle 60 s klijent dobija `timeout`, a UI nit kasnije ipak izvrši zahtev (`vectorcraft/crates/ui-egui/src/lib.rs:681-694`).
- `ui.screenshot` podrazumevano uzima fokus (`focus=true`), što nije dokumentovano (`vectorcraft/crates/ui-egui/src/control.rs:318-320`).
- Na macOS-u komanda bez `path` odmah vraća `"cancelled"` i ostavlja otvoren sheet. Zato `path` uvek treba proslediti (`vectorcraft/docs/control-protocol.md:83`).

**Razlike između dokumentacije i koda** (važi kod)
- `vectorcraft/apps/vectorcraft/src/control_server.rs:2` pominje `vectorcraft mcp --connect`, ali desktop binar nema `mcp` (`vectorcraft/apps/vectorcraft/src/main.rs:613-621`). Ispravno je `vectorcraft-cli mcp`.
- `dockTab` iz komentara na `vectorcraft/crates/ui-egui/src/control.rs:15` kod ne obrađuje.
- `vectorcraft/docs/releasing.md:47` navodi runner `macos-15`, a workflow koristi `macos-15-xlarge` (`vectorcraft/.github/workflows/release.yml:68`).
- Kanal aplikacije nema `document.node` ni `document.json`; one idu kroz `engine.execute`, a headless ih ima direktno (`vectorcraft/crates/mcp/src/headless.rs:310-311`).

**Oporavak i više instanci**
- Posle pada se pri startu otvara dijalog `recovery` (`vectorcraft/docs/control-protocol.md:543-548`).
- Izolovan `VECTORCRAFT_CONFIG_DIR` izbegava taj dijalog i migraciju iz DrawCraft profila (`vectorcraft/apps/vectorcraft/src/profile.rs:11-15`).
- Može raditi više instanci; kopije za oporavak koje drži druga pokrenuta instanca se ne nude (`vectorcraft/docs/control-protocol.md:543-544`).
## PhotoCraft

Repo `photocraft` HEAD `308ef632` (2026-10-11), verzija `0.7.0` (`photocraft/Cargo.toml:6-7`). Instaliran je `/Applications/PhotoCraft.app` 0.7.0, ista verzija kao HEAD.

### Paket (macOS)

- `.app`: `PhotoCraft.app` (`photocraft/packaging/macos/package.sh:42`). Izvršni fajl je `Contents/MacOS/PhotoCraft`: `CFBundleExecutable` = `PhotoCraft` (`photocraft/packaging/macos/Info.plist.in:13-14`), u koji se kopira binar `photocraft` (`photocraft/packaging/macos/package.sh:102-104`). `CFBundleName` i `CFBundleDisplayName` su `PhotoCraft` (`photocraft/packaging/macos/Info.plist.in:9-12`), a najmanji macOS je 11.0 (`:37-38`).
- Bundle id: `ai.storyteller.photocraft` (`photocraft/packaging/macos/Info.plist.in:15-16`; isti `APP_ID` u `photocraft/apps/photocraft/src/main.rs:55`).
- Verzija u bundle-u: `CFBundleShortVersionString`, `PhotoCraftVersion` i `PhotoCraftBuildCommit` (`photocraft/packaging/macos/Info.plist.in:23-30`). `photocraft --version` ispisuje `photocraft <verzija>` (`photocraft/apps/photocraft/src/main.rs:181-184`).
- `-cli` u `.app`-u: **nema**; „the only nested code is the main executable“ (`photocraft/packaging/macos/package.sh:102-105`, `:117-118`).
  - CLI je poseban zip sa folderom `photocraft-cli-<ver>-macos-<arch>/` u kome su `photocraft-cli` i README/LICENSE (`photocraft/packaging/macos/package.sh:157-168`; `photocraft/packaging/env.sh:48-54`).
  - CLI je potpisan kao `ai.storyteller.photocraft-cli` (`photocraft/packaging/macos/package.sh:165`).

### Kontrolni kanal

**Uključivanje**
- Flag `--control <port>` ili env `PHOTOCRAFT_CONTROL_PORT`; flag ima prednost (`photocraft/apps/photocraft/src/main.rs:142-149`, `:161-170`).
- **Podrazumevanog porta nema**: bez flaga i env-a server se ne pokreće (`photocraft/apps/photocraft/src/main.rs:239`, `:263-265`). `7878` je samo primer u dokumentaciji (`photocraft/docs/control-protocol.md:14`).
- Sluša samo na `127.0.0.1:<port>` (`photocraft/apps/photocraft/src/control_server.rs:20`; `photocraft/docs/control-protocol.md:11`).
- Neispravan port: poruka na stderr i izlazni kod 2 (`photocraft/apps/photocraft/src/main.rs:96-107`, `:192-200`).
- Ako bind ne uspe (npr. port zauzet), aplikacija se pokreće **bez** kanala i na stderr ispiše `photocraft: control server failed to bind 127.0.0.1:<port>: …` (`photocraft/apps/photocraft/src/control_server.rs:20-25`).
- Spremnost se javlja na stderr: `photocraft: control server listening on 127.0.0.1:<port>` (`photocraft/apps/photocraft/src/control_server.rs:27`).
- Port `0` se prihvata, ali log tada ispiše `:0`, a ne stvarni port (`photocraft/apps/photocraft/src/main.rs:124`).
- Ostali flagovi: `--control-token`, `--control-token-file`, `--automation-read-root`, `--automation-write-root`, `--safe-gpu`, `--in-window-menus`, `--version` i pozicioni fajlovi (`photocraft/apps/photocraft/src/main.rs:1-16`, `:161-190`).

**Token** (jedina aplikacija koja ga traži)
- Izvori:
  - flagovi `--control-token <64 hex>` i `--control-token-file <putanja>`;
  - env `PHOTOCRAFT_CONTROL_TOKEN` i `PHOTOCRAFT_CONTROL_TOKEN_FILE`.

  Za istu vrstu flag ima prednost nad env-om (`photocraft/crates/automation/src/security.rs:234-238`; `photocraft/apps/photocraft/src/main.rs:171-176`, `:240`).
- Token i fajl zajedno su greška, uključujući mešavinu env-a i flaga: `use either a control token or a control token file, not both`, izlazni kod 2 (`photocraft/crates/automation/src/security.rs:146-148`; `photocraft/apps/photocraft/src/main.rs:241-247`).
- Format: tačno 64 heks znaka, 256 bita (`photocraft/crates/automation/src/security.rs:25-26`, `:88-93`).
- Fajl (`photocraft/crates/automation/src/security.rs:121-171`; `photocraft/docs/control-protocol.md:18`):
  - sadržaj se `trim()`-uje, pa je završni `\n` u redu;
  - ako fajl ne postoji, aplikacija ga **sama pravi** (`create_dir_all` za folder, `create_new`, mod `0600`) i upisuje `<token>\n`;
  - postojeći fajl se ponovo koristi;
  - neispravan sadržaj daje `cannot configure control authentication`, izlazni kod 2 (`photocraft/apps/photocraft/src/main.rs:241-247`).
- Bez tokena i bez fajla generiše se nov token i **ispisuje se na stderr u čistom tekstu**: `photocraft: control token: <token>`. Sa fajlom se ispisuje samo putanja (`photocraft/apps/photocraft/src/main.rs:248-254`).
- Prvi zahtev na **svakoj** vezi mora biti `{"id":"auth","method":"auth","params":{"token":"<64 hex>"}}`. Odgovor je `{"id":"auth","ok":true,"result":{"authenticated":true}}` (`photocraft/crates/automation/src/security.rs:14-15`, `:104-119`; `photocraft/docs/control-protocol.md:20-24`).
- Bez auth-a, sa pogrešnim tokenom ili pogrešnom metodom stiže `{"id":<id ili null>,"ok":false,"error":"authentication required"}` i server zatvara vezu (`photocraft/apps/photocraft/src/control_server.rs:74-81`).
- Token se šalje **malim slovima**: server ga svodi na mala slova i poredi bajt po bajt (`photocraft/crates/automation/src/security.rs:96-101`, `:151`, `:158`). MCP bridge to sam radi (`photocraft/crates/automation/src/bridge.rs:58`).

**Automation roots**
- Zadaju se flagovima `--automation-read-root <dir>` i `--automation-write-root <dir>` ili env-om `PHOTOCRAFT_AUTOMATION_READ_ROOT` i `PHOTOCRAFT_AUTOMATION_WRITE_ROOT`. Env važi samo za desktop, ne za `photocraft-cli mcp`/`serve` (`photocraft/apps/photocraft/src/main.rs:152-153`, `:177-178`; `photocraft/apps/photocraft-cli/src/lib.rs:231-234`; `photocraft/docs/control-protocol.md:281-286`).
- Bez korena sav pristup fajlovima je **zatvoren** („fails closed“, `photocraft/crates/automation/src/workspace.rs:38-43`).
- Koren mora postojati; inače `photocraft: cannot configure automation workspace: …` i izlazni kod 2 (`photocraft/crates/automation/src/workspace.rs:111-122`; `photocraft/apps/photocraft/src/main.rs:255-261`).
- `app.open` čita samo ispod read korena, a `app.save` i `ui.screenshot {path}` pišu samo ispod write korena (`photocraft/crates/ui-egui/src/control.rs:1129-1131`, `:1254-1257`; `photocraft/crates/ui-egui/src/lib.rs:1381-1384`).
- Putanje:
  - prihvata se relativna putanja sa `/` ili apsolutna koja **tekstualno** počinje korenom; symlinkovi se ne razrešavaju (`photocraft/crates/automation/src/workspace.rs:118-145`);
  - odbijaju se prazne putanje, `\`, `:`, `.`, `..`, prazne komponente, komponente koje se završavaju tačkom ili razmakom i Windows imena uređaja (`photocraft/crates/automation/src/workspace.rs:147-185`);
  - folder izlaznog fajla mora postojati (`photocraft/crates/automation/src/workspace.rs:78-80`).
- Filter komandi je uvek uključen uz kontrolni kanal (`authorize_desktop_engine_command`, `photocraft/apps/photocraft/src/services.rs:341-347`); vidi Rizične radnje.

**Izolovan profil**
- Env `PHOTOCRAFT_CONFIG_DIR`, bez flaga. Prazna vrednost se ne računa, a postavljena ima prednost nad portable režimom i sistemskim folderom (`photocraft/apps/photocraft/src/app_dirs.rs:4-11`, `:64-67`).
- Folder obuhvata `preferences.json` (sa listom skorašnjih fajlova `fileHandling.recentFiles`, `photocraft/crates/ui-egui/src/lib.rs:1018`), `ui.ron`, `Presets/` (četkice, `actions.json`), `Recovery/` (autosave i oporavak), `logs/photocraft.log` i GPU marker (`photocraft/apps/photocraft/src/services.rs:161-180`; `photocraft/apps/photocraft/src/main.rs:91`, `:204-205`, `:302-305`; `photocraft/docs/control-protocol.md:196-216`).
- Podrazumevano je `~/Library/Application Support/Photocraft` (`photocraft/apps/photocraft/src/app_dirs.rs:87-88`).

**Format**
- JSON linije sa istim `id` u odgovoru (`photocraft/docs/control-protocol.md:26-37`; `photocraft/crates/ui-egui/src/control.rs:133-138`; `photocraft/apps/photocraft/src/control_server.rs:82-99`):
  - zahtev `{"id":1,"method":"ui.inspect","params":{}}`;
  - uspeh `{"id":1,"ok":true,"result":{…}}`;
  - greška `{"id":2,"ok":false,"error":"<tekst>"}`.
- `params` je podrazumevano `{}`.
- Numeričkih kodova nema, greška je samo tekst. Tipične poruke:
  - `authentication required` (`photocraft/crates/automation/src/security.rs:108`, `:117`);
  - `connection limit reached`, `request exceeds 1048576 bytes` i `bad JSON: …`; za loš JSON `id` je `null`, a veza ostaje otvorena (`photocraft/apps/photocraft/src/control_server.rs:34`, `:61-70`, `:101`);
  - ``unknown method `x` `` (`photocraft/crates/ui-egui/src/control.rs:1157`);
  - `timeout: no reply in 60s — …` (`photocraft/crates/ui-egui/src/control.rs:52-57`);
  - `response exceeds 8388608 bytes; operation may have completed` (`photocraft/crates/automation/src/budgets.rs:88`);
  - ``automation command `…` uses ambient filesystem paths and is disabled; …`` (`photocraft/crates/automation/src/workspace.rs:356-358`);
  - `automation path rejected: <razlog>: …` (`photocraft/crates/automation/src/workspace.rs:187-189`);
  - `menu command is unavailable while a modal dialog is open` (`photocraft/crates/ui-egui/src/control.rs:361`).

**Ograničenja veze**

| ograničenje | vrednost i posledica | izvor |
|---|---|---|
| konekcije | 16; sedamnaesta dobija `{"id":null,"ok":false,"error":"connection limit reached"}` i zatvara se | `photocraft/crates/automation/src/security.rs:18-19`; `photocraft/apps/photocraft/src/control_server.rs:29-36` |
| neaktivna veza | **30 s** read/write timeout na socketu, i pre auth-a; zatim se veza zatvara bez poruke | `photocraft/crates/automation/src/security.rs:22-23`, `:227-231`; `photocraft/apps/photocraft/src/control_server.rs:50`, `:59-60`; `photocraft/docs/control-protocol.md:244`, `:340` |
| rok za odgovor | 60 s. Zahtev koji je još u redu posle roka odbija se pre izvršenja; započet posao se ne prekida; veza ostaje otvorena | `photocraft/crates/ui-egui/src/control.rs:46-57`; `photocraft/crates/ui-egui/src/lib.rs:1389-1396`; `photocraft/apps/photocraft/src/control_server.rs:87-95`; `photocraft/docs/control-protocol.md:39` |
| linija zahteva | 1 MiB sa `\n`. Veća linija dobija grešku i zatvara vezu, kao i neispravan UTF-8 | `photocraft/crates/automation/src/security.rs:16-17`, `:41-55`; `photocraft/apps/photocraft/src/control_server.rs:59-70` |
| odgovor | 8 MiB. Veći postaje greška sa istim `id` („operation may have completed“), a veza radi dalje | `photocraft/crates/automation/src/budgets.rs:13`, `:81-90` |
| ostalo | `ui.click` `count` najviše 256; batch u headless/MCP režimu najviše 256 koraka | `photocraft/docs/control-protocol.md:68`; `photocraft/crates/automation/src/security.rs:20-21` |

**Metode** (desktop; dispečer: `photocraft/crates/ui-egui/src/control.rs:325-1158`)

| metoda | grupa | opis | izvor |
|---|---|---|---|
| `ui.inspect` | čitanje | celo stanje UI-ja: `dialogs`, `jobs`, `notices`, `session`, `document`, `kysOffer`… | `photocraft/crates/ui-egui/src/control.rs:398`, `:1162-1230`; `photocraft/docs/control-protocol.md:47` |
| `ui.menu.list` | čitanje | stablo menija | `photocraft/crates/ui-egui/src/control.rs:397` |
| `engine.commands` | čitanje | registar komandi sa `enabled` | `photocraft/crates/ui-egui/src/control.rs:376` |
| `ui.screenshot {path?, focus?}` | čitanje | PNG glavnog prozora. Bez `path` vraća `{base64,mime,width,height}`; `path` mora biti pod write korenom; `focus` je podrazumevano `true` i podiže prozor | `photocraft/crates/ui-egui/src/control.rs:1089-1105`, `:1233-1262` |
| `engine.execute {command\|id, params?, wait?}` | izmena | komanda programski, bez dijaloga; `id` je alias | `photocraft/crates/ui-egui/src/control.rs:347-375`; `photocraft/docs/control-protocol.md:45` |
| `ui.menu.invoke {id, params?, wait?}` | izmena / UI | kao klik u meniju: može otvoriti dijalog i prompt za nesačuvano | `photocraft/crates/ui-egui/src/control.rs:347-375`; `photocraft/crates/ui-egui/src/menus.rs:145-160` |
| `app.open {path}` | izmena | otvara fajl pod read korenom → `{path,name,warnings}` | `photocraft/crates/ui-egui/src/control.rs:1106-1144` |
| `app.save {path?, tgaBits?, wait?}` | izmena | čuva ili izvozi aktivni dokument pod write korenom, format po ekstenziji | `photocraft/crates/ui-egui/src/control.rs:1145-1151`; `photocraft/crates/ui-egui/src/lib.rs:1359-1387` |
| `ui.set {…}` | UI | 33 dozvoljena polja; nepoznato polje je greška | `photocraft/crates/ui-egui/src/control.rs:92-126`, `:399` |
| `ui.dialog.open`, `.set`, `.confirm`, `.apply`, `.cancel` | UI | dijalozi | `photocraft/crates/ui-egui/src/control.rs:711`, `:810`, `:821`, `:841`; `photocraft/docs/control-protocol.md:57-64` |
| `ui.window.open {document?}`, `ui.window.close {window}` | UI | dodatni prozori dokumenta | `photocraft/crates/ui-egui/src/control.rs:848`, `:856` |
| `ui.pointer`, `ui.click`, `ui.move`, `ui.key`, `ui.type`, `ui.context.choose {id}` | UI | sintetički ulaz | `photocraft/crates/ui-egui/src/control.rs:331`, `:862`, `:1004`, `:1035`, `:1053` |
| `ui.resize`, `ui.focus`, `ui.gpu.simulateLoss` | UI | prozor, fokus, test gubitka GPU-a | `photocraft/crates/ui-egui/src/control.rs:1059`, `:1064`, `:1082` |
| `jobs.list`, `jobs.cancel {job?}` | poslovi | pozadinski poslovi. `wait: false` na `engine.execute`, `ui.menu.invoke`, `ui.dialog.confirm` i `app.save` odmah vraća `{job, pending: true}` | `photocraft/crates/ui-egui/src/control.rs:263-280`, `:378-396`; `photocraft/docs/control-protocol.md:166` |
| `auth {token}` | ostalo | samo kao prvi zahtev | `photocraft/crates/automation/src/security.rs:14-15` |
| `app.quit` | ostalo | gasi aplikaciju (vidi Rizične radnje) | `photocraft/crates/ui-egui/src/control.rs:1152-1156` |

Desktop **nema** `methods`, `session.list`, `doc.*` ni `batch`; to su metode headless servera `photocraft-cli serve` (`photocraft/crates/automation/src/rpc.rs:33-48`).

### Komande za dokumente

| radnja | desktop kanal | headless `serve` / MCP | izvor |
|---|---|---|---|
| otvaranje | `app.open {path}`; `file.open` i `file.openAs` filter odbija | `doc.open {path}` / `doc_open` (bridge šalje `app.open`) | `photocraft/crates/ui-egui/src/control.rs:1106`; `photocraft/crates/automation/src/workspace.rs:217-235`; `photocraft/crates/automation/src/rpc.rs:94-97`; `photocraft/crates/automation/src/server.rs:510-520` |
| novi dokument | `engine.execute {"command":"file.new","params":{width,height,mode,depth,background,backgroundColor,resolution,name}}` → `{document:i}`, bez dijaloga. `ui.menu.invoke {id:"file.new"}` bez params otvara dijalog | `doc.new` / `doc_new` | `photocraft/crates/engine/src/commands.rs:342-386`; `photocraft/crates/ui-egui/src/menus.rs:282-286`; `photocraft/crates/automation/src/server.rs:522-544` |
| izvoz | `app.save {path:"x.<ext>"}`, format po ekstenziji; desktop nema `format` ni `quality` | `doc.save {path?,format?,quality?,index?,tiffLayers?,tgaBits?}` / `doc_save`; `doc_export` traži `path`. U bridge režimu su `format`, `quality`, `tiffLayers` i `index` greška | `photocraft/crates/automation/src/rpc.rs:99-110`; `photocraft/crates/automation/src/server.rs:546-558`, `:806-855` |
| formati izvoza | `pcraft`, `psd`, `psb`, `ora`, `png`/`apng`, `jpg`/`jpeg`/`jpe`/`jfif`, `tif`/`tiff`, `webp`, `gif`, `bmp`/`dib`, `tga`/`icb`/`vda`/`vst`, `ico`, `pnm`/`pbm`/`pgm`/`ppm`/`pam`/`pfm`, `qoi`, `exr`, `hdr`, `avif`. Ne rade `heic`/`heif` („encoding is not available“), `pdn` (samo uvoz) i Affinity | isto | `photocraft/crates/io/src/lib.rs:298-333`; `photocraft/crates/codecs/src/format.rs:127-142`; `photocraft/crates/codecs/src/lib.rs:200-209` |
| izvoz koji se odbija | `file.saveACopy`, svi `file.export.*` osim `file.export.exportPreferences`, `layer.exportAs {path}`, `layer.quickExportAsPng {path}` | — | `photocraft/crates/automation/src/workspace.rs:218-235`, `:289-307` |
| uvoz / place | `file.placeEmbedded {path,scale?,fit?,smartObject?,center?}` i `file.placeLinked {path,scale?,fit?,center?}` postoje, ali ih automatizacija **odbija**, kao i `file.import.*`. Zamena koja radi kroz korene **ne postoji** | — | `photocraft/crates/engine/src/file_cmds.rs:1376-1393`; `photocraft/crates/automation/src/workspace.rs:217-235`; `photocraft/docs/control-protocol.md:147` |
| čuvanje | `app.save {}` bez putanje piše samo nazad u sopstveni PSD/PSB/`.pcraft`, inače greška ``pass `path`…``. `app.save {path}` radi kao Save As. `file.save` i `file.saveAs` se odbijaju | `doc.save`: slojevit save daje `dirty:false`, flat izvoz ostavlja dokument izmenjenim | `photocraft/crates/ui-egui/src/lib.rs:1360-1365`; `photocraft/docs/control-protocol.md:78`, `:314` |
| zatvaranje | `engine.execute` sa `file.close {document?}`, `file.closeAll {}` ili `file.closeOthers {document?}`. Aktivacija: `document.activate {document}` ili `ui.menu.invoke {id:"window.document.<i>"}`. `file.revert` se odbija | `doc.close {index?}` / `doc_close` (samo headless, bez čuvanja) | `photocraft/crates/engine/src/commands.rs:387-391`, `:928-936`; `photocraft/crates/engine/src/file_cmds.rs:1330-1339`; `photocraft/crates/automation/src/server.rs:612-618` |
| gašenje | `app.quit`; `file.exit` filter odbija i kroz `engine.execute` i kroz `ui.menu.invoke` | — | `photocraft/crates/ui-egui/src/control.rs:363-367`, `:1152-1156`; `photocraft/crates/ui-egui/src/menus.rs:38`, `:305-308` |

### Rizične radnje

**Gašenje**
- `app.quit` gasi **bez pitanja** i gubi nesačuvane dokumente: postavlja `allow_close = true`, pa `guard_window_close` preskače prompt. Čeka samo snimanje koje je već u toku (`photocraft/crates/ui-egui/src/control.rs:1152-1156`; `photocraft/crates/ui-egui/src/discard_ui.rs:111-136`).
- Na macOS-u gasi preko AppKit-a (`photocraft/apps/photocraft/src/main.rs:440-441`).
- Dokumentacija ovo ne pominje (`photocraft/docs/control-protocol.md:79`).

**Zatvaranje bez čuvanja**
- `engine.execute` sa `file.close`, `file.closeAll` ili `file.closeOthers` zaobilazi prompt: izmenjeni dokumenti se zatvaraju odmah, a njihovi poslovi otkazuju (`photocraft/crates/ui-egui/src/control.rs:371-373`; `photocraft/crates/engine/src/lib.rs:487-505`).
- Iste komande preko `ui.menu.invoke` otvaraju modalni prompt Save / Don't Save / Cancel i vraćaju `ok` sa `result: null` (`photocraft/crates/ui-egui/src/menus.rs:12-17`, `:145-153`; `photocraft/crates/ui-egui/src/discard_ui.rs:38-45`, `:66-85`, `:255-290`):
  - prompt se **ne vidi** u `ui.inspect.dialogs` i ne može se voditi kroz `ui.dialog.*`; na macOS-u odgovara se tasterima S ili D preko `ui.key`;
  - dok je prompt otvoren, `ui.menu.invoke` vraća „menu command is unavailable while a modal dialog is open“.

**Pisanje preko postojećeg fajla**
- `app.save {path}`, `ui.screenshot {path}` i headless `doc.save` / `doc.render {path}` **tiho zamenjuju** postojeći fajl, atomski (privremeni fajl, fsync, preimenovanje), bez pitanja i bez `overwrite` (`photocraft/crates/automation/src/workspace.rs:73-108`; `photocraft/crates/ui-egui/src/lib.rs:1357-1358`; `photocraft/docs/mcp.md:26-27`).
- Izuzetak: headless `file.export.renderVideo` odbija postojeća imena (`photocraft/crates/automation/src/workspace.rs:377-389`).

**Brisanje**
- Komande za brisanje fajlova **nema**.
- Brišu se samo fajlovi prekinutog izvoza videa i privremeni fajl posle neuspelog upisa (`photocraft/crates/automation/src/workspace.rs:95-97`, `:395-413`).
- Snimanje ili zatvaranje dokumenta briše njegov autosave u `Recovery/` (`photocraft/apps/photocraft/src/services.rs:241-243`).

**Plug-in-ovi**
- `plugin.install {data:"<base64 wasm>", replace?=true}` je **dozvoljen**: sandboxovan WebAssembly, samo za taj proces (`photocraft/crates/engine/src/plugin_cmds.rs:143-163`, `:223-281`; `photocraft/docs/plugins.md` § Using plug-ins).
- `plugin.install {path}` i `plugin.reload` se odbijaju (`photocraft/crates/automation/src/workspace.rs:335-346`).
- `plugin.remove {id}` i `plugin.run` su dozvoljeni.

**Trajne izmene korisnikovog profila** (`photocraft/docs/control-protocol.md:113-121`, `:180-184`; `photocraft/crates/automation/src/workspace.rs:319-333`)
- `prefs.set`, osim celog prefs-a i sekcija `colorSettings`, `scriptEvents`, `historyLog`, `plugIns` i `scratchDisks`, koje odbija.
- `prefs.reset` (bez `path` resetuje sve), `edit.keyboardShortcuts {reset:true}`, `actions.delete` i `document.presets.delete`.
- `app.open` dodaje fajl u listu skorašnjih (`photocraft/crates/ui-egui/src/control.rs:1119`, `:1138`).

**Blokirano filterom**
- OK/Apply u dijalogu Preferences (`photocraft/docs/control-protocol.md:62`) i `image.mode.*` na desktopu (`photocraft/crates/automation/src/workspace.rs:270-276`).
- Sintetički ulaz (`ui.click`, `ui.key`) prolazi kroz isti filter (`photocraft/crates/ui-egui/src/menus.rs:145-150`; `photocraft/docs/control-protocol.md:156-158`).

### `photocraft-cli mcp`

**Režimi**
- Headless je podrazumevan: engine u procesu, bez prozora. Koreni se zadaju **samo flagovima** `--automation-read-root` i `--automation-write-root`; env se ne čita (`photocraft/apps/photocraft-cli/src/lib.rs:231-234`, `:533-541`; `photocraft/docs/development.md:182`, `:185`).
- Bridge: `--bridge <addr>`.
  - Vrednost je obavezna, podrazumevane adrese nema. Host mora biti `127.0.0.1`, `localhost`, `[::1]` ili `::1`; pošto desktop sluša samo na IPv4, koristi se `127.0.0.1:<port>` (`photocraft/apps/photocraft-cli/src/lib.rs:117-120`, `:534-539`; `photocraft/crates/automation/src/bridge.rs:46-54`).
  - Token se zadaje kao za desktop (`--control-token`, `--control-token-file`, `PHOTOCRAFT_CONTROL_TOKEN`, `PHOTOCRAFT_CONTROL_TOKEN_FILE`). Klijent nikad ne generiše token, pa fajl mora postojati (`photocraft/crates/automation/src/security.rs:174-190`).
  - Flagovi za korene se u bridge režimu prihvataju, ali ne važe; korene zadaje desktop proces (`photocraft/docs/control-protocol.md:285-286`).
  - Veza (`photocraft/crates/automation/src/bridge.rs:22-31`, `:120-187`):
    - jedna autentikovana veza, koja se ponovo otvara posle 25 s neaktivnosti;
    - rok 55 s za poziv i 5 s za povezivanje i auth;
    - samo alati za čitanje dobijaju jedan automatski ponovni pokušaj; izmene se nikad ne šalju dvaput.
- **`--connect` ne postoji**: `unknown flag --connect for mcp`, izlazni kod 2 (`photocraft/apps/photocraft-cli/src/lib.rs:86-91`, `:101-131`, `:189-192`).
- Transport je stdio (`photocraft/apps/photocraft-cli/src/lib.rs:542-543`).

**Ostale podkomande**
- `convert`, `info`, `run`, `batch`, `droplet`, `commands`, `serve` i `--version`/`help` (`photocraft/apps/photocraft-cli/src/lib.rs:14-53`, `:69-98`).
- `serve` je headless JSON-lines server na stdio-u, ili sa `--port` na 127.0.0.1 uz `auth`.
- Izlazni kodovi su 0, 1 i 2 (`photocraft/apps/photocraft-cli/src/lib.rs:161`).

**Alati** (21; `photocraft/crates/automation/src/server.rs:497-776`)

| alat | opis / u bridge režimu |
|---|---|
| `session_list` | otvoreni dokumenti (bridge: `ui.inspect`) |
| `doc_open {path}` | bridge: `app.open` |
| `doc_new {width,height,mode,depth,background,name}` | `file.new` |
| `doc_save {path?,format?,quality?,tiffLayers?,tgaBits?,index?}` | bridge: `app.save`, samo `path` i `tgaBits` |
| `doc_export` | kao `doc_save`, ali `path` je obavezan |
| `doc_inspect {index?}` | `document.inspect` |
| `doc_render_preview`, `render_preview {index?, max_side?}` | PNG; uz bridge snimak prozora, a `index` je greška |
| `doc_select {index}`, `doc_close {index?}` | samo headless |
| `command_list {filter?, enabled_only?}` | `engine.commands` |
| `command_run {id, params?, wait?}` | `engine.execute` |
| `command_batch {steps:[{id,params?,wait?}], stop_on_error?}` | najviše 256 koraka |
| `jobs_list`, `jobs_cancel {job?}` | `jobs.list`, `jobs.cancel` |
| `ui_inspect`, `ui_screenshot {max_side?}`, `ui_pointer`, `ui_menu_invoke {id}`, `ui_set {fields}`, `control_call {method, params?}` | samo bridge |

- Resursi: `photocraft://document` i `photocraft://commands` (`photocraft/crates/automation/src/server/conventions.rs:7-9`; `photocraft/docs/mcp.md:44-46`).
- „Read-only“ su `command_list`, `doc_inspect`, `session_list`, `render_preview`, `doc_render_preview`, `ui_inspect` i `ui_screenshot`. Ostali, osim `doc_new` i `doc_open`, označeni su kao destructive (`photocraft/crates/automation/src/server/conventions.rs:11-24`).
- Nepoznat argument daje `-32602` (`photocraft/crates/automation/src/server/conventions.rs:39-47`).

### Izdanja

- macOS: `photocraft-<v>-macos-universal.dmg` i `photocraft-cli-<v>-macos-universal.zip` (`photocraft/docs/releasing.md:51`; šablon `photocraft-$VERSION-macos-$ARCH.dmg` / `photocraft-cli-$VERSION-macos-$ARCH.zip` u `photocraft/packaging/macos/package.sh:4-5`, `:43-44`).
- DMG volumen se zove `PhotoCraft`, bez verzije (`photocraft/packaging/macos/package.sh:145`).
- Kontrolne sume su u `SHA256SUMS.txt`, u draft izdanju `PhotoCraft v<verzija>` sa tagom `v<verzija>` (`photocraft/docs/releasing.md:3-6`, `:24-26`).
- Ostale platforme: Windows `.msi` i `-portable.zip`; Linux `.AppImage`, `.AppImage.zsync`, `.deb`, `.rpm`, `.tar.gz`, `.flatpak`; riscv64 i FreeBSD `.tar.gz`; `photocraft-web-<v>.zip` (`photocraft/docs/releasing.md:52-58`).
- `<v>` dolazi iz `[workspace.package] version` ili iz `PHOTOCRAFT_VERSION` (`photocraft/packaging/env.sh:15-29`).
- Konačna imena i `SHA256SUMS.txt` pravi spoljni workflow `storytold/craft-common-actions/.github/workflows/release.yml@main`, koji nije u ovom repou (`photocraft/.github/workflows/release.yml:21-28`).

### Napomene

**Razlike između dokumentacije i koda** (važi kod)
- `photocraft/docs/control-protocol.md:78` kaže da se apsolutne putanje odbijaju, a kod ih prihvata ispod korena (`photocraft/crates/automation/src/workspace.rs:124-145`). Isto kažu i `photocraft/docs/control-protocol.md:287-289` i `photocraft/docs/mcp.md:9`.
- Komentar `photocraft/crates/ui-egui/src/control.rs:29` traži `app.save {path}`, a kod prima opcione `path`, `tgaBits` i `wait` (`:1145-1148`).
- `photocraft/docs/development.md:187-193` izostavlja alat `render_preview` (`photocraft/crates/automation/src/server.rs:599-602`).
- Dokumentacija ne kaže da `app.quit` i `engine.execute file.close*` preskaču prompt za nesačuvano.

**Za Orkestar**
- `ui.screenshot {path}` piše samo pod write korenom, koji se poredi tekstualno (`/tmp` nije isto što i `/private/tmp`). Sigurnije je slati relativne putanje ili tražiti snimak bez `path`, koji vraća base64.
- Uvek koristiti token **fajl** i `PHOTOCRAFT_CONFIG_DIR`:
  - bez fajla token završava na stderr-u;
  - bez izolacije `app.open` i `prefs.*` menjaju korisnikov profil.
- Ne ostavljati `PHOTOCRAFT_CONTROL_TOKEN` u okruženju uz `--control-token-file`; to je izlazni kod 2.
- Spremnost proveravati povezivanjem, jer neuspeo bind ne gasi aplikaciju.
- Zahtevi se obrađuju samo dok aplikacija crta frejmove. Kad ekran spava ili je prozor potpuno zaklonjen, svi isteknu (`photocraft/crates/ui-egui/src/control.rs:52-57`).
- `ui.screenshot` podrazumevano uzima fokus; `focus: false` to sprečava.
- Nema zaključavanja na jednu instancu; druga instanca vidi samo zauzet GPU marker (`photocraft/apps/photocraft/src/gpu_startup.rs:376-396`). Svakoj instanci treba svoj port i svoj folder podešavanja.
- Sa svežim profilom, ako je instaliran Photoshop, može iskočiti ponuda za uvoz prečica, vidljiva kao `kysOffer` u `ui.inspect` (`photocraft/docs/control-protocol.md:184`).
- `app.open` nikad ne prikazuje Camera Raw dijalog (`photocraft/docs/control-protocol.md:419`).
- `PHOTOCRAFT_INLINE_JOBS` sa bilo kojom vrednošću, pa i `0`, isključuje pozadinske poslove (`photocraft/apps/photocraft/src/main.rs:358`).
## LightCraft

Repo `lightcraft` HEAD `76b53778` (2026-10-11), verzija `0.6.0` (`lightcraft/Cargo.toml:5-6`). Paketski skriptovi je uzimaju odatle, a može je zameniti `LIGHTCRAFT_VERSION` (`lightcraft/packaging/env.sh:6`, `:24`). Nije instaliran.

### Paket (macOS)

- `.app`: `LightCraft.app` (`lightcraft/packaging/macos/package.sh:42`). Izvršni fajl je `Contents/MacOS/LightCraft`: `CFBundleExecutable` = `LightCraft` (`lightcraft/packaging/macos/Info.plist.in:13-14`), a kopira ga `lightcraft/packaging/macos/package.sh:104`. `CFBundleName` i `CFBundleDisplayName` su `LightCraft` (`lightcraft/packaging/macos/Info.plist.in:9-12`), a najmanji macOS je 11.0 (`:37-38`).
- Bundle id: `ai.storyteller.lightcraft` (`lightcraft/packaging/macos/Info.plist.in:15-16`).
- `-cli` u `.app`-u: **nema** (`lightcraft/packaging/macos/package.sh:100-105`). CLI je poseban zip (`lightcraft/packaging/macos/package.sh:208-219`); „the `.app` holds only the desktop app“ (`lightcraft/docs/mcp.md:93`).
- `lightcraft --version` ispisuje `lightcraft <ver>` (`lightcraft/apps/lightcraft/src/main.rs:734-737`).

### Kontrolni kanal

**Uključivanje**
- Flag `--control PORT` ili env `LIGHTCRAFT_CONTROL_PORT` (prazna vrednost se ne računa). Flag ima prednost (`lightcraft/apps/lightcraft/src/main.rs:722`, `:730`).
- **Podrazumevanog porta nema**: bez flaga i env-a server se ne pokreće (`lightcraft/apps/lightcraft/src/main.rs:858-861`). Dokumentacija koristi `7980`, a CLI/MCP klijent podrazumeva `127.0.0.1:7980` (`lightcraft/crates/mcp/src/lib.rs:31`).
- Sluša samo na `127.0.0.1:PORT` (`lightcraft/apps/lightcraft/src/control_server.rs:28`; `lightcraft/docs/control-protocol.md:3-4`).
- Vrednost koja nije port (npr. `nope`, `70000`) samo se zapiše kao upozorenje, a kanal se ne pokreće (`lightcraft/apps/lightcraft/src/main.rs:697-706`, `:1183-1189`).
- Ako bind ne uspe, greška ide samo u log, a aplikacija radi **bez** kanala (`lightcraft/apps/lightcraft/src/control_server.rs:28-34`).

**Token**
- **Nema**: „The port has no authentication“ (`lightcraft/docs/control-protocol.md:21`). U `lightcraft/apps/lightcraft/src/control_server.rs` nema provere.

**Automation roots**
- **Nema** flaga ni env-a koji ograničava gde se čita i piše. Pretraženo je `automation root`, `read_roots`, `write_roots`, `readRoots`, `allowed_dirs`, `LIGHTCRAFT_ALLOW*`, `LIGHTCRAFT_ROOT*` i sve `LIGHTCRAFT_*` promenljive.
- Jedina zaštita je `check_write_target`: odbija upis preko originala fotografije iz kataloga i njenog XMP-a, a sve ostalo dozvoljava (`lightcraft/crates/engine/src/originals.rs:86-95`). Primenjuje se na:
  - `ui.screenshot` i `ui.render` (`lightcraft/crates/ui-egui/src/control.rs:405-417`);
  - izvoz (`lightcraft/crates/engine/src/export.rs:2149-2152`);
  - `export.contactSheet` i `export.checkTarget` (`lightcraft/crates/engine/src/cmd/export.rs:151-160`, `:182-191`).
- `LIGHTCRAFT_DEVICE_ROOTS` **nije** koren za automatizaciju; to su folderi u kojima se traže fotoaparati i kartice (`lightcraft/crates/engine/src/devices.rs:29-32`).

**Izolovan profil**
- `LIGHTCRAFT_CONFIG_DIR=DIR` je ceo folder podešavanja (`lightcraft/docs/control-protocol.md:27-31`; `lightcraft/crates/engine/src/config.rs:21-38`; `lightcraft/apps/lightcraft/src/main.rs:113-120`, `:170-178`, `:689-695`, `:707-712`). Obuhvata:
  - `ui.json`: UI stanje, podešavanja i zapamćene biblioteke;
  - `logs/`, `lightcraft-panics.log` i `gpu-init.marker`;
  - profile fotoaparata i podrazumevane foldere modela.
- Prazna vrednost isključuje folder podešavanja (`lightcraft/crates/engine/src/config.rs:36-37`). Podrazumevano je `~/Library/Application Support/LightCraft` (`:40`).
- **Biblioteka (katalog) je odvojena od profila.** Bira se ovim redom (`lightcraft/apps/lightcraft/src/main.rs:5-7`, `:774-782`; `lightcraft/crates/engine/src/library.rs:61-68`):
  1. `--library DIR`;
  2. biblioteka zapamćena u `ui.json`, osim ako je postavljen `LIGHTCRAFT_LIBRARY`;
  3. `LIGHTCRAFT_LIBRARY`;
  4. `~/Pictures/LightCraft Library`.
- Dokumentacija zato traži **oba**: `LIGHTCRAFT_CONFIG_DIR` i `--library DIR` (`lightcraft/docs/control-protocol.md:32-33`).
- Biblioteka je folder sa `catalog.snap`, `catalog.log` i `catalog.lock` (`lightcraft/crates/engine/src/library.rs:36`), uz JSON za presete, prikaz i podešavanja (`:70-80`).
- U jednom trenutku biblioteku drži samo jedan program (`catalog.lock`; `lightcraft/docs/mcp.md:19-21`; `lightcraft/crates/engine/src/library.rs:296`, `:325`).
- Nova biblioteka se puni demo fotografijama, osim uz `--no-demo` ili kad su dati fajlovi (`lightcraft/apps/lightcraft/src/main.rs:8`, `:645`, `:732`).
- `--memory` (alias `--demo`) je sesija u memoriji: čita korisnikov `ui.json`, a ništa ne piše (`lightcraft/apps/lightcraft/src/main.rs:9-10`, `:187-188`, `:646`, `:733`).
- `LIGHTCRAFT_NO_PREFS` isključuje `ui.json`, logove, GPU marker i dijalog posle neuspelog starta (`lightcraft/apps/lightcraft/src/main.rs:107-120`, `:174-178`, `:689-695`, `:905-909`).
- Poseban folder za oporavak ne postoji; oporavak je žurnal kataloga u samoj biblioteci (`lightcraft/docs/control-protocol.md` § When the library can't be saved).

**Format**
- Jedna JSON linija tamo, jedna nazad, redom (`lightcraft/docs/control-protocol.md:3-10`):
  - `→ {"id":1,"method":"engine.execute","params":{"command":"photo.rate","params":{"rating":4}}}`
  - `← {"id":1,"ok":true,"result":null}`
  - ``← {"id":2,"ok":false,"error":"unknown command `nope`"}``
- `id` je proizvoljan JSON i vraća se nazad (podrazumevano `null`); `params` je podrazumevano `{}` (`lightcraft/apps/lightcraft/src/control_server.rs:98-102`, `:143-146`).
- Kodova grešaka nema, samo tekst u `error` (`lightcraft/crates/ui-egui/src/control.rs:46-48`). Tipične poruke:
  - ``unknown method `x` `` (`lightcraft/crates/ui-egui/src/control.rs:438`);
  - ``missing `command` `` (`lightcraft/crates/ui-egui/src/control.rs:178`);
  - iz engine-a: ``unknown command `x` ``, ``command `x` is not available right now: …``, ``invalid parameters for `x`: …``, `saved in memory but not written to disk: …; LightCraft will retry` (`lightcraft/crates/engine/src/lib.rs:79-101`).

**Ograničenja veze**
- Najviše 16 veza. Sedamnaesta dobija `{"ok":false,"error":"too many control connections"}` i zatvara se (`lightcraft/apps/lightcraft/src/control_server.rs:23-24`, `:43-46`; `lightcraft/docs/control-protocol.md:20`).
- Neaktivna veza se **ne zatvara** (nema read timeout-a, `lightcraft/apps/lightcraft/src/control_server.rs:58-66`, `:132-157`).
- Rok za odgovor je 60 s, posle čega stiže `{"ok":false,"error":"timeout"}` (`lightcraft/apps/lightcraft/src/control_server.rs:64`; `lightcraft/docs/control-protocol.md:12`).
  - Zahtev je već u redu UI niti, pa se može izvršiti i posle roka (zaključak iz `lightcraft/apps/lightcraft/src/control_server.rs:61-64`).
  - U okviru jedne veze zahtevi idu strogo jedan po jedan (`lightcraft/apps/lightcraft/src/control_server.rs:132-151`).
- Linija najviše 4 MiB; duža dobija `request line longer than 4194304 bytes; closing the connection` (`lightcraft/apps/lightcraft/src/control_server.rs:20-22`, `:107-127`).
- Linija koja nije JSON ili nije objekat, objekat bez string `method`-a i neispravan UTF-8 dobijaju „… closing the connection“ i veza se zatvara (`lightcraft/apps/lightcraft/src/control_server.rs:80-103`, `:153-155`; `lightcraft/docs/control-protocol.md:14-21`).
- Zahtevi se izvršavaju na UI niti između frejmova (`lightcraft/crates/ui-egui/src/lib.rs:789-812`). Duge sinhrone komande, kao veliki `library.import` ili `app.export` bez `background`, mogu da pređu 60 s (`lightcraft/crates/ui-egui/src/lib.rs:489-508`; `lightcraft/docs/control-protocol.md:76`).

**Metode** (`lightcraft/crates/ui-egui/src/control.rs`; tabela u `lightcraft/docs/control-protocol.md:55-80`)

| metoda | grupa | opis | izvor (`lightcraft/crates/ui-egui/src/control.rs`) |
|---|---|---|---|
| `engine.commands` | čitanje | sve engine i UI komande: id, label, menu, shortcut, params, enabled | `:184` |
| `ui.menu.list`, `ui.menu.tree` | čitanje | meni ravno / kao stablo | `:185-188` |
| `ui.inspect` | čitanje | stanje: `loupe`, `export`, `import`, `tasks`, `activity`, `fileDialogs`, `quitPrompt`, `unsaved`, `libraryProblem`, `notices`, `perf`, `memory` | `:81-123`, `:189` |
| `ui.widgets {filter?}` | čitanje | widget id → rect | `:190-195` |
| `ui.render {id?, size?, path?}` | čitanje (sa `path` piše PNG) | render fotografije → `{width,height}` | `:413-432` |
| `engine.execute` (aliasi `ui.menu.invoke` i `command`) `{command \| id, params?}` | izmena | bilo koja engine ili UI komanda | `:177-183` |
| `ui.set {…}` | izmena (UI) | spaja delimično stanje UI-ja | `:318-359` |
| `ui.dialog.confirm`, `ui.dialog.cancel` | izmena | otvoreni dijalog | `:360-380` |
| `ui.clickWidget`, `ui.dragWidget`, `ui.hoverWidget` | UI | egui ulaz na widget | `:196-221` |
| `ui.move`, `ui.click`, `ui.drag` | UI | pokazivač u ekranskim tačkama | `:222-243` |
| `ui.pointer {events}` | UI | gest u normalizovanim koordinatama slike | `:244-266` |
| `ui.key`, `ui.text`, `ui.clipboard`, `ui.scroll`, `ui.zoom` | UI | tastatura, tekst, clipboard, skrol, pinch | `:267-317` |
| `ui.resize`, `ui.zoomFactor` | UI | prozor; skala interfejsa 0.5–3 | `:381-404` |
| `ui.screenshot {path?, headless?}` | UI / async | odgovor posle rendera; posle 2 s prelazi na headless | `:405-412`; `lightcraft/crates/ui-egui/src/lib.rs:796-808`; `lightcraft/docs/control-protocol.md:35-38`, `:75` |
| `activity.list`, `activity.cancel {id \| all}` (kroz `engine.execute`) | poslovi | pozadinski poslovi i otkazivanje | `lightcraft/crates/engine/src/cmd/activity.rs:10`, `:19`; `lightcraft/docs/control-protocol.md:77-78` |
| `app.export {…, background: true}` (kroz `engine.execute`) | poslovi | odmah vraća `{background:true,total}`; tok u `ui.inspect` → `export` | `:499-501`; `lightcraft/docs/control-protocol.md:76` |
| `app.quit` | ostalo | zahtev za zatvaranje; može ga zaustaviti quit prompt | `:434-437` |

`ui.settle` postoji samo u `lightcraft-cli snapshot` (`lightcraft/apps/lightcraft-cli/src/main.rs:822`); aplikacija vraća `unknown method`.

### Komande za dokumente

LightCraft nema dokument-fajl; „dokument“ je **biblioteka** (folder kataloga).

| radnja | ID i glavni parametri | izvor |
|---|---|---|
| otvaranje | `app.openLibrary {path?}` (UI komanda) otvara **ili pravi** biblioteku; bez `path` otvara nativni dijalog. Lightroom katalog daje `{opened:false, lightroomCatalog, path}` | `lightcraft/crates/ui-egui/src/menus.rs:194`, `:640`; `lightcraft/crates/ui-egui/src/panels/settings.rs:889-940` |
| novi dokument | `app.newLibrary {path?, name?}`; folder mora biti prazan, bez parametara iskače prompt | `lightcraft/crates/ui-egui/src/menus.rs:193`, `:641`; `lightcraft/crates/ui-egui/src/panels/settings.rs:982-1050` |
| skorašnje biblioteke | `app.recentLibraries {clear?}`, `app.clearRecentLibraries` | `lightcraft/crates/ui-egui/src/menus.rs:195-196`, `:642-643`; `lightcraft/crates/ui-egui/src/panels/settings.rs:1066-1086` |
| uvoz (direktno) | `library.import {paths, mode?: add\|copy\|move, destination?, organize?, rename?, album?, albumName?, preset?, keywords?, dng?, local?, onDeleted?}` | `lightcraft/crates/engine/src/cmd/library.rs:1366-1395` |
| uvoz (pregled, ništa ne dodaje) | `library.importPreview {paths}` | `lightcraft/crates/engine/src/cmd/library.rs:1349-1364` |
| uvoz kroz UI | `file.addPhotos {paths?}` i `file.addFolder {path?}` otvaraju **dijalog za pregled**, ne uvoze odmah; `file.addFromDevice {path?}` podrazumevano kopira | `lightcraft/crates/ui-egui/src/menus.rs:175-178`, `:1292-1310`, `:1463-1496` |
| Lightroom | `library.inspectLightroom {path}` (samo čita); `library.importLightroom {path, updateExisting?}`; UI `file.importLightroom {path?}` | `lightcraft/crates/engine/src/cmd/library.rs:1331-1347`; `lightcraft/crates/ui-egui/src/menus.rs:177`, `:1312-1328` |
| pregled foldera bez dodavanja | `library.browse {path, subfolders?}`; `photo.addToLibrary {ids?}` | `lightcraft/crates/engine/src/cmd/browse.rs:219-236` |
| izvoz | `app.export` (UI komanda) sa parametrima izvoza, `preset`, `dir` \| `path`, `ids`, `background`. Formati: `jpeg`/`jpg`, `png`, `tiff`/`tif`, `psd`, `webp`, `avif`, `jxl`, `original` (kopija + XMP), `dng`. `conflict: unique\|overwrite\|skip`, podrazumevano `unique`. Podrazumevani folder je `~/Pictures/LightCraft Exports` | `lightcraft/crates/ui-egui/src/menus.rs:213`, `:1783`; `lightcraft/crates/ui-egui/src/control.rs:443-523`; `lightcraft/crates/engine/src/export.rs:16-46`, `:145-152`, `:699`, `:926` |
| izvoz (ostalo) | `app.exportPrevious`; `dialog.export` (samo dijalog); `export.contactSheet {path, …}` i `app.contactSheet`; `export.presets`, `export.savePreset`, `export.deletePreset`; `photo.editExternal` (`<ime>-Edit.tif` pored originala) | `lightcraft/crates/ui-egui/src/menus.rs:164-166`, `:219`, `:1172-1199`, `:1790-1793`; `lightcraft/crates/engine/src/cmd/export.rs:151-180`; `lightcraft/crates/engine/src/cmd/convert.rs:385-392` |
| čuvanje | eksplicitnog „save“ **nema**: svaka izmena se upisuje u žurnal (fsync) pre odgovora. `photo.saveMetadataToFile {ids?}` (Cmd+S) piše XMP pored originala; `library.compact` pravi snapshot; `file.backupLibrary` i `file.restoreLibrary` nisu dostupni na desktopu | `lightcraft/docs/control-protocol.md` § When the library can't be saved; `lightcraft/crates/engine/src/cmd/xmp.rs:78-86`; `lightcraft/crates/engine/src/cmd/library.rs:1447`; `lightcraft/apps/lightcraft/src/main.rs:588-589`; `lightcraft/crates/ui-egui/src/menus.rs:645-650` |
| zatvaranje | posebne komande **nema**; `app.openLibrary` ili `app.newLibrary` zatvaraju tekuću | `lightcraft/crates/ui-egui/src/panels/settings.rs:942-972` |
| undo / redo | `edit.undo`, `edit.redo` | `lightcraft/crates/engine/src/cmd/edit.rs:7`, `:11` |
| gašenje | metoda i UI komanda `app.quit` (Cmd+Q) | `lightcraft/crates/ui-egui/src/control.rs:434-437`; `lightcraft/crates/ui-egui/src/menus.rs:184`, `:1329-1332` |

### Rizične radnje

**Gašenje**
- `app.quit` prolazi kroz `may_close` (`lightcraft/crates/ui-egui/src/panels/notices.rs:20-57`).
- Ako radi posao koji može da se otkaže ili ima neupisanih izmena, pojavljuje se `quitPrompt` sa dugmadima `button:quitAnyway`, `button:quitCancel` i `button:quitRetry` (`lightcraft/crates/ui-egui/src/panels/notices.rs:104`, `:116-120`).
- `ok: true` stiže pre stvarnog gašenja.

**Zatvaranje bez čuvanja**
- `button:quitAnyway` u promptu za neupisane izmene gubi te izmene (`lightcraft/crates/ui-egui/src/panels/notices.rs:129-133`).
- `button:libraryTemporary` („Continue Without Saving“) ne piše ništa (`lightcraft/docs/control-protocol.md` § When the library can't be opened).
- `--memory` ništa ne čuva.

**Pisanje preko postojećeg fajla**
- `app.export` sa tačnim `path` (jedna fotografija) **bez pitanja** zamenjuje postojeći fajl (`lightcraft/crates/engine/src/export.rs:1734-1737`, `:2121-2122`).
- Sa `dir` važi `conflict`: `unique` (dodaje `-2`, `-3` …, podrazumevano), `overwrite` ili `skip` (`lightcraft/crates/engine/src/export.rs:2124-2146`).
- Original iz kataloga i njegov XMP se nikad ne prepisuju (`lightcraft/crates/engine/src/export.rs:2149-2152`).
- `ui.screenshot` i `ui.render` sa `path` prepisuju sve osim originala (`lightcraft/crates/ui-egui/src/control.rs:405-431`).
- `export.contactSheet` „replaces an existing output, never an original“ (`lightcraft/crates/engine/src/cmd/export.rs:151`).
- `photo.saveMetadataToFile` spaja u postojeći XMP; nečitljiv XMP prvo sačuva kao rezervu (`lightcraft/crates/engine/src/cmd/xmp.rs:80-86`).
- `photo.rename`, `photo.moveToFolder` i `folder.*` nikad ne prepisuju.

**Brisanje sa diska**
- Komande koja briše fotografije sa diska **nema**:
  - `photo.delete` premešta u Recently Deleted (`lightcraft/crates/engine/src/cmd/library.rs:756`);
  - `photo.deletePermanently` i `library.emptyRecentlyDeleted` brišu samo iz kataloga („files on disk stay“, `lightcraft/crates/engine/src/cmd/library.rs:767-791`);
  - `library.removeFolder`: „no file is touched“ (`lightcraft/crates/engine/src/cmd/library.rs:407-412`).
- Disk ipak menjaju:
  - `library.import {mode:"move"}` posle proverene kopije briše izvorne fajlove i njihove XMP (`lightcraft/crates/engine/src/cmd/library.rs:1372`);
  - `photo.moveToFolder`, `folder.move`, `folder.rename` i `folder.create` (`lightcraft/crates/engine/src/cmd/browse.rs:166-217`);
  - `photo.rename` (`lightcraft/crates/engine/src/cmd/manage.rs:163-175`);
  - `photo.convertToDng` i `photo.duplicate` (`lightcraft/crates/engine/src/cmd/convert.rs:112-119`, `:367-375`);
  - `denoise.clear` (`lightcraft/crates/engine/src/cmd/denoise.rs:658`);
  - `faces.models.remove` i `denoise.models.remove` (`lightcraft/crates/engine/src/cmd/face_models.rs:523`; `lightcraft/crates/engine/src/cmd/denoise.rs:642`);
  - `profile.deleteImported` briše LUT fajl (`lightcraft/crates/engine/src/cmd/lut_profiles.rs:152-160`).
- Samo katalog menjaju `album.delete` (`lightcraft/crates/engine/src/cmd/library.rs:1015`), `history.clear` (`lightcraft/crates/engine/src/cmd/develop.rs:1078`) i `keyword.purgeUnused` (`lightcraft/crates/engine/src/cmd/keywords.rs:400`).

**Plug-in-ovi**
- Sistema plug-in-ova **nema**; pretraga „plugin“ kroz `crates`, `apps` i `docs` ne nalazi ništa.
- Najbliže tome je preuzimanje modela:
  - `faces.models.install` i `faces.models.download {…, acknowledged:true}` (`lightcraft/crates/engine/src/cmd/face_models.rs:518-519`);
  - `denoise.models.install` i `denoise.models.download` (`lightcraft/crates/engine/src/cmd/denoise.rs:637-638`);
  - `segment.model.download`, oko 3,4 GB (`lightcraft/crates/engine/src/cmd/masks.rs:448`).
- I uvoz preseta i profila: `preset.import` (`lightcraft/crates/engine/src/cmd/preset_files.rs:82`) i `profile.import` (`lightcraft/crates/engine/src/cmd/lut_profiles.rs:144`).

**Ostalo**
- `photo.editInPhotoCraft` i `photo.editInExternal` renderuju kopiju pored originala i **pokreću drugu aplikaciju** (`open -a <app>`). Parametar `app` može biti bilo koja aplikacija (`lightcraft/crates/ui-egui/src/menus.rs:167-168`, `:1920-1965`; `lightcraft/apps/lightcraft/src/editors.rs:45-48`).
- `addToPhotos: true` i `export.addToPhotos` uvoze u korisnikovu Apple Photos biblioteku (`lightcraft/docs/mcp.md:272-287`).
- `library.xmpPreferences {autoWrite}` i `library.toggleAutoWriteXmp` uključuju automatsko pisanje XMP-a pored originala (`lightcraft/crates/engine/src/cmd/xmp.rs:93-110`).
- `library.autoImport {folder, copy}` uključuje praćenje foldera (`lightcraft/crates/engine/src/cmd/library.rs:1220-1244`).
- `ui.key {key:"delete"}` se mapira na Backspace (`lightcraft/crates/ui-egui/src/control.rs:143`), a to je prečica za `photo.delete`.

### `lightcraft-cli mcp`

**Režimi**
- Headless je podrazumevan: `lightcraft-cli mcp [--demo] [--library DIR] [--compact] [FILES/FOLDERS…]`. Bez `--library` sesija je u memoriji i **ne** otvara podrazumevanu biblioteku (`lightcraft/apps/lightcraft-cli/src/main.rs:341-361`; `lightcraft/crates/mcp/src/headless.rs:36-41`; `lightcraft/docs/mcp.md:11-24`).
- `--connect [ADDR]` (podrazumevano `127.0.0.1:7980`) ili `--connect=ADDR` (`lightcraft/apps/lightcraft-cli/src/main.rs:305-315`; `lightcraft/crates/mcp/src/lib.rs:31`):
  - `FILES`, `--demo` i `--library` su tada greška (`lightcraft/apps/lightcraft-cli/src/main.rs:327-329`);
  - ako aplikacija nije pokrenuta, server ipak startuje i povezuje se pri prvom pozivu (`lightcraft/apps/lightcraft-cli/src/main.rs:330-339`).
- `--headless` vraća headless režim; nije dokumentovan (`lightcraft/apps/lightcraft-cli/src/main.rs:316`).
- `--bridge` **ne postoji**.
- Transport je stdio, MCP `2025-06-18` (prihvata i `2025-03-26` i `2024-11-05`) (`lightcraft/crates/mcp/src/server.rs:16-18`). Logovi idu na stderr (`lightcraft/docs/mcp.md:26`).
- Connect ima rok 800 ms za povezivanje i 90 s za čitanje, uz **jedan ponovni pokušaj** na novoj vezi (`lightcraft/crates/mcp/src/backend.rs:53-57`, `:91-100`).

**Ostale podkomande** (`lightcraft/apps/lightcraft-cli/src/main.rs:28-112`, `:157-176`)
- `run`: lanac komandi sa `--demo`, `--library`, `--import`, `--connect`, `--script` i `--keep-going`.
- `render`, `snapshot` (headless UI), `merge`, `synth-merge`, `denoise-serve`, `commands`, `controls`, `calibrate` i `--version`.

**Alati** (`lightcraft/crates/mcp/src/tools.rs`; `lightcraft/docs/mcp.md:121-197`)

| alat | opis | izvor (`lightcraft/crates/mcp/src/tools.rs`) |
|---|---|---|
| `command_list`, `command_run`, `command_batch` | katalog, pokretanje, batch (`stop_on_error` podrazumevano true) | `:82`, `:92`, `:99` |
| `doc_inspect`, `render_preview` | stanje biblioteke i brojevi; slika bez menjanja selekcije | `:109`, `:116` |
| `list_commands`, `run_command` | stari ekvivalenti | `:127`, `:134` |
| `import` | `paths`, `album`, `mode`, `destination`, `organize`, `onDeleted`, `rename` | `:141` |
| `query_photos`, `select_photos` | lista i selekcija | `:156`, `:168` |
| `list_controls`, `get_develop`, `set_develop`, `apply_preset`, `crop` | develop | `:175`, `:182`, `:189`, `:201`, `:208` |
| `render_photo`, `export` | slika; izvoz sa svim opcijama | `:215`, `:227` |
| `ui_inspect`, `ui_screenshot`, `screenshot`, `inspect_ui`, `set_ui`, `list_widgets`, `click`, `press_key`, `type_text`, `clipboard`, `pointer_gesture` | samo uz `--connect`: UI | `:272-322` |
| `cmd_<id sa . zamenjenom _>` | po jedan alat za svaku komandu iz registra; izostaju uz `--compact` | `:14`, `:337-339`; `lightcraft/docs/mcp.md:189-197` |

Resursi: `lightcraft://document`, `lightcraft://commands`, `lightcraft://library`, `lightcraft://photos`, `lightcraft://photo/active`, `lightcraft://develop/active` i `lightcraft://controls` (`lightcraft/crates/mcp/src/server.rs:35-41`).

### Izdanja

- `lightcraft-<ver>-macos-universal.dmg` (`lightcraft/packaging/macos/package.sh:4`, `:43`; `lightcraft/README.md:481`).
- `lightcraft-cli-<ver>-macos-universal.zip` sa folderom `lightcraft-cli-<ver>-macos-universal/lightcraft-cli` (`ditto --keepParent`; `lightcraft/packaging/macos/package.sh:5`, `:44`, `:209-219`; `lightcraft/README.md:482`).
- `SHA256SUMS.txt` (`lightcraft/.github/workflows/release.yml:461-464`).
- Tag je `v<ver>`, naslov `LightCraft v<ver>`, izdanje je draft (`lightcraft/.github/workflows/release.yml:468-485`; `lightcraft/docs/releasing.md:16-18`).
- Ostale platforme: MSI i zip za Windows; AppImage, `.zsync`, deb, rpm, tar.gz i flatpak za Linux; `lightcraft-<ver>-freebsd-x86_64.tar.gz` i `lightcraft-web-<ver>.zip` (`lightcraft/docs/releasing.md:25-46`).

### Napomene

**Dijalozi i uvoz**
- Komande bez `path`/`paths` otvaraju **nativni dijalog** i odmah vraćaju `null`; komanda se ponovo izvrši kad se dijalog zatvori. Dijalozi na čekanju vide se u `ui.inspect` → `fileDialogs` (`lightcraft/crates/ui-egui/src/pick.rs:1-11`, `:93-118`). Zato putanje uvek treba slati.
- Za stvarni uvoz koristi se `library.import`; `file.addPhotos` samo otvara dijalog za pregled (`lightcraft/crates/ui-egui/src/menus.rs:1292-1310`).

**Izolacija biblioteke**
- Sa svežim `LIGHTCRAFT_CONFIG_DIR`, a bez `--library`, otvara se `~/Pictures/LightCraft Library`, što može biti **korisnikova prava biblioteka**. Zato uvek treba dati `--library` i `--no-demo` (`lightcraft/docs/control-protocol.md:32-33`; `lightcraft/apps/lightcraft/src/main.rs:774-782`).
- Ako korisnikova instanca drži istu biblioteku, druga prikazuje `libraryProblem` (`lightcraft/docs/control-protocol.md` § When the library can't be opened).

**Portovi i ulaz**
- Uputstvo repoa za agente: svaki agent uzima svoj port u opsegu 18000–19999 (nikad 7980) i nikad ne šalje sintetički ulaz na nivou OS-a (`lightcraft/AGENTS.md:100-102`, `:113`).
- Moguće je dvostruko izvršenje: MCP connect ponavlja zahtev posle greške u čitanju (`lightcraft/crates/mcp/src/backend.rs:91-100`), a zahtev se može izvršiti i posle isteka roka od 60 s.

**Razlike između dokumentacije i koda** (važi kod)
- Alias `command` i ključ `id` umesto `command` nisu dokumentovani (`lightcraft/crates/ui-egui/src/control.rs:177-178`).
- `ui.screenshot` bez `path` vraća samo `{width,height}` (`lightcraft/crates/ui-egui/src/control.rs:520-525`), a dokumentacija kaže `{path,width,height}` (`lightcraft/docs/control-protocol.md:75`).
- `lightcraft/docs/mcp.md:93` piše `macos-<arch>`, a CI pravi samo `universal` (`lightcraft/.github/workflows/release.yml:105`).

**Info.plist**
- `lightcraft/packaging/macos/Info.plist.in:52-75` izvozi tip `ai.storyteller.lightcraft.document` sa ekstenzijom `pcraft` i MIME `application/x-lightcraft`, iako LightCraft nema svoj dokument-fajl. Ekstenzija je ista kao kod PhotoCraft-a.

**Druge aplikacije i logovi**
- `photo.editInPhotoCraft` pokreće PhotoCraft (`open -a PhotoCraft`), dakle **dira drugu ArtCraft aplikaciju** (`lightcraft/apps/lightcraft/src/editors.rs:45-48`; `lightcraft/crates/ui-egui/src/state.rs:307`).
- Log je `<config>/logs/lightcraft.log`, uz `.1` i `.2` za prethodna pokretanja (`lightcraft/apps/lightcraft/src/main.rs:658-661`; `lightcraft/README.md:386-388`).
## DesignCraft

Repo `designcraft` HEAD `835edae` (2026-10-11), verzija `0.6.0` (`designcraft/Cargo.toml:6-7`). Nije instaliran.

### Paket (macOS)

- `.app`: `DesignCraft.app`. Izvršni fajl je `Contents/MacOS/DesignCraft`: `CFBundleExecutable` = `DesignCraft` (`designcraft/packaging/macos/Info.plist.in:13-14`), u koji se kopira binar `designcraft` (`designcraft/packaging/macos/package.sh:42`, `:102-104`). `CFBundleName` i `CFBundleDisplayName` su `DesignCraft` (`designcraft/packaging/macos/Info.plist.in:9-12`).
- `CFBundleShortVersionString` i `CFBundleVersion` sadrže samo X.Y.Z. Puna verzija (sa `-rc`) je u `DesignCraftVersion`, a commit u `DesignCraftBuildCommit` (`designcraft/packaging/macos/Info.plist.in:23-30`; `designcraft/packaging/macos/package.sh:40`, `:108-110`).
- Bundle id: `ai.storyteller.designcraft` (`designcraft/packaging/macos/Info.plist.in:15-16`; isti `APP_ID` u `designcraft/apps/designcraft/src/main.rs:195`).
- `-cli` u `.app`-u: **nema**, CLI je poseban zip (`designcraft/packaging/macos/package.sh:104`, `:154-163`; `designcraft/docs/mcp.md:35`).
- Verzije: `designcraft --version` ispisuje `designcraft <ver>` (`designcraft/apps/designcraft/src/main.rs:230-233`). `designcraft-cli --version`, `-V` i `version` ispisuju `designcraft-cli <ver>` (`designcraft/apps/designcraft-cli/src/main.rs:64-67`).

### Kontrolni kanal

**Uključivanje**
- Flag `--control <port>` ili env `DESIGNCRAFT_CONTROL_PORT`. Flag se čita posle env-a, pa ima prednost (`designcraft/apps/designcraft/src/main.rs:222`, `:228`).
- Vrednost koja nije u16 se upiše u log kao upozorenje, a kanal ostaje isključen (`designcraft/apps/designcraft/src/main.rs:207-216`, test `:336-338`).
- **Podrazumevanog porta nema**: bez flaga i env-a kanal se ne pokreće (`designcraft/apps/designcraft/src/main.rs:306-309`).
  - `7979` je samo konvencija iz dokumentacije (`designcraft/AGENTS.md:33-34`; `designcraft/docs/agents.md:10`; `designcraft/docs/mcp.md:17`) i podrazumevana vrednost CLI podkomande `app` (`designcraft/apps/designcraft-cli/src/main.rs:406`).
  - Konstanta `DEFAULT_PORT: u16 = 7979` postoji, ali se nigde ne koristi (`designcraft/crates/mcp/src/lib.rs:28-29`).
  - To je **isti port kao VectorCraft-ov** MCP klijent (`vectorcraft/crates/mcp/src/lib.rs:33`).
- Sluša samo na `127.0.0.1:<port>` (`designcraft/apps/designcraft/src/control_server.rs:28`). Kad uspe, na stderr piše `designcraft: control server listening on 127.0.0.1:<port>` (`:35`).
- Ako bind ne uspe (npr. port drži VectorCraft), na stderr piše `designcraft: control server failed to bind …`, a aplikacija radi **bez** kanala (`designcraft/apps/designcraft/src/control_server.rs:28-33`).
- Ostali argumenti: `--sample` (otvara uzorak), `--version` i pozicioni fajlovi. **Svaki nepoznat argument, pa i nepoznat `--flag`, tretira se kao putanja fajla** (`designcraft/apps/designcraft/src/main.rs:229`, `:234`, `:310-317`).

**Token**
- **Nema**: „The port has no authentication, so only enable it while you use it.“ (`designcraft/docs/control-protocol.md:24-25`). Ni u kodu nema provere (`designcraft/apps/designcraft/src/control_server.rs:58-66`).

**Automation roots**
- **Nema** flaga ni env-a za read/write korene. `git grep -i "automation|read_root|write_root|allowed_root|sandbox"` po `crates/` i `apps/` ne nalazi ništa relevantno, a parser prepoznaje samo `--control`, `--sample` i `--version` (`designcraft/apps/designcraft/src/main.rs:226-236`).
- Komande čitaju i pišu proizvoljne putanje direktno preko `std::fs` (`designcraft/crates/engine/src/cmd/file.rs:165`, `:250`; `designcraft/crates/engine/src/cmd/export.rs:47`).
- Jedine provere:
  - `file.package` odbija izlazni folder preusmeren symlink-om (`designcraft/crates/engine/src/cmd/package.rs:40-62`);
  - folder za oporavak se validira (`designcraft/crates/engine/src/recovery.rs:39-43`).

**Izolovan profil**
- `DESIGNCRAFT_CONFIG_DIR=<dir>`: podešavanja (`ui.json`, `prefs.json`, `gpu.json`, `logs/`) idu u `<dir>`, a oporavak u `<dir>/Recovery` (`designcraft/apps/designcraft/src/profile.rs:10-14`, `:24-33`; `designcraft/apps/designcraft/src/main.rs:76-78`, `:91`, `:239-240`, `:263`, `:294`; `designcraft/docs/control-protocol.md:6-9`).
- Prazna vrednost isključuje i profil i oporavak (`designcraft/apps/designcraft/src/profile.rs:12-13`, `:30`, test `:58-61`).
- Podrazumevano je `~/Library/Application Support/DesignCraft`, a oporavak `…/DesignCraft/Recovery` (`designcraft/apps/designcraft/src/profile.rs:16`; `designcraft/crates/engine/src/recovery.rs:23-27`).
- `DESIGNCRAFT_NO_PREFS` gasi samo `ui.json`, `prefs.json` i `gpu.json`; oporavak i log ostaju (`designcraft/apps/designcraft/src/main.rs:71-74`, `:80-82`, `:99-102`, `:239`, `:263`).
- **Pri startu aplikacija sama otvara nesačuvane dokumente iz foldera Recovery** (`designcraft/apps/designcraft/src/main.rs:293-303`).
- Ostale promenljive: `DESIGNCRAFT_NO_NATIVE_MENU` (`designcraft/apps/designcraft/src/main.rs:47`) i `WGPU_BACKEND` (`:9-10`).

**Format**
- JSON linije, jedan zahtev i jedan odgovor po liniji (`designcraft/docs/control-protocol.md:3-4`).
- Zahtev je objekat sa string poljem `method`. `id` (podrazumevano `null`) se vraća nepromenjen, `params` je podrazumevano `{}`, prazne linije se preskaču (`designcraft/apps/designcraft/src/control_server.rs:80-103`, `:143-146`).
- Primer (`designcraft/docs/control-protocol.md:27-30`):
  ```
  {"id": 1, "method": "engine.execute", "params": {"command": "frame.create", "params": {"rect": [36, 36, 300, 200], "content": "text"}}}
  {"id": 1, "ok": true, "result": {"id": 10, "story": 11}}
  ```
- Greška je `{"id":…, "ok": false, "error": "<tekst>"}`, bez kodova (`designcraft/crates/ui-egui/src/control.rs:53-55`).
- Linija koja nije zahtev (nije JSON, niz je ili broj, nema string `method`, neispravan UTF-8, duža od 4 MiB) dobija `{"ok": false, "error": "… closing the connection"}` bez `id` i **veza se zatvara** (`designcraft/docs/control-protocol.md:17-23`; `designcraft/apps/designcraft/src/control_server.rs:80-97`, `:122-124`, `:153-155`).
- Nepoznata metoda vraća ``unknown method `x` ``, a veza ostaje otvorena (`designcraft/crates/ui-egui/src/control.rs:359`).

**Ograničenja veze**
- Najviše 16 veza. Sedamnaesta dobija `{"ok": false, "error": "too many control connections"}` i zatvara se (`designcraft/apps/designcraft/src/control_server.rs:23-24`, `:43-47`; `designcraft/docs/control-protocol.md:23-24`).
- Neaktivne veze se **ne zatvaraju** i svaka zauzima jedno od 16 mesta (`designcraft/apps/designcraft/src/control_server.rs:58-66`; test `:270-271`).
- Rok za odgovor je 60 s, posle čega stiže `{"ok": false, "error": "timeout"}` (`designcraft/apps/designcraft/src/control_server.rs:64`). Zahtev ostaje u redu i UI nit ga može izvršiti kasnije (`:61-64`; `designcraft/crates/ui-egui/src/lib.rs:996-1011`).
- `ui.screenshot` ima i rok od 8 s, posle kog vraća `no frame was presented (screen locked or window hidden); use ui.render` (`designcraft/crates/ui-egui/src/lib.rs:1003-1008`, `:1054-1058`).
- Linija najviše 4 MiB (`MAX_LINE`); duža dobija grešku i zatvara vezu (`designcraft/apps/designcraft/src/control_server.rs:20-22`, `:107-127`).
- Svi zahtevi sa svih veza idu kroz jedan kanal u UI nit i izvršavaju se jedan po jedan. Na jednoj vezi uvek važi: zahtev, pa odgovor (`designcraft/apps/designcraft/src/control_server.rs:60-64`, `:132-157`; `designcraft/crates/ui-egui/src/lib.rs:786`, `:996-1011`).

**Metode** (rutiranje: `designcraft/crates/ui-egui/src/control.rs:103-360`; spisak i u `designcraft/docs/control-protocol.md:32-49`)

| metoda | grupa | opis | izvor (`designcraft/crates/ui-egui/src/control.rs`) |
|---|---|---|---|
| `engine.commands` | čitanje | sve engine i UI komande (id, label, meni, prečica, params, enabled; UI imaju `"ui": true`) | `:63-69`, `:119` |
| `document.inspect` | čitanje | stranice, spreadovi, objekti, story-ji (overset), stilovi, swatch-evi, selekcija | `:120` |
| `ui.inspect` | čitanje | alat, UI stanje, view, `canvasRect`, `documents[{title,dirty}]`, `activeDocument`, dijalog, perf | `:71-85`, `:121` |
| `ui.menu.list`, `ui.tool.list` | čitanje | stablo menija, grupe alata | `:122`, `:124` |
| `ui.render {path?, page?, scale?, bleed?}` | čitanje | PNG stranice bez prozora (bez `path` vraća base64); `page` počinje od 0 | `:326-351`, `:380-389` |
| `engine.execute`, `ui.menu.invoke`, `command` `{command\|id, params}` | izmena | bilo koja engine ili UI komanda; `command` je nedokumentovan alias. `ui.menu.invoke` **bez** `params` radi kao izbor u meniju (otvara dijalog) | `:107-118` |
| `ui.pointer {events[], mods?}` | izmena | aktivni alat (down/drag/up/move/doubleclick), vraća selekciju | `:125-157` |
| `ui.text {text}` | izmena | `text.insert` na zadati caret ili kucanje u polje sa fokusom | `:219-233` |
| `app.open {path}` | izmena | `file.open` | `:352` |
| `app.save {path?}` | izmena | `file.save` | `:353` |
| `app.export {path?, page?, scale?}` | izmena | PNG/JPEG kroz `app.exportPng` (`scale` podrazumevano 2.0); bez `path` otvara sistemski dijalog | `:354`; `designcraft/crates/ui-egui/src/menus.rs:1492-1520` |
| `ui.tool.select {tool}` | UI | izbor alata | `:123` |
| `ui.key {key, shift?, alt?, cmd?, ctrl?, text?}` | UI | sintetički taster | `:158-175` |
| `ui.move`, `ui.click`, `ui.drag` | UI | egui pokazivač u ekranskim tačkama (`button`, `count`, `steps` do 10 000) | `:176-218` |
| `ui.set {…}` | UI | brightness, panel, rulers, guides, frameEdges, baselineGrid, textThreads, screenMode, zoom, page (od 1), fit, status, controlBar, closePanel, dockExpanded | `:234-287` |
| `ui.dialog.open {id, fields?}`, `.set {field, value}`, `.confirm`, `.cancel` | UI | dijalozi | `:288-308` |
| `ui.resize {width, height}`, `ui.focus` | UI | prozor | `:309-318` |
| `ui.screenshot {path?, focus?=true}` | UI | PNG celog prozora; **podrazumevano fokusira prozor** | `:319-325` |
| — | poslovi | **nema**; sve je sinhrono, samo snimak čeka sledeći frejm | `:103-360` |
| `app.quit` | ostalo | `ViewportCommand::Close`, bez pitanja | `:355-358` |

### Komande za dokumente (kroz `engine.execute {command, params}`; UI komande `app.*` rade samo u pokrenutoj aplikaciji)

| radnja | ID i glavni parametri | izvor |
|---|---|---|
| novi dokument | `file.new {preset?, width?, height?, pages?, facingPages?, columns?, gutter?, margins?, bleed?, title?}`; `file.newSample {}`, `file.presets {}` | `designcraft/crates/engine/src/cmd/file.rs:15-19` |
| otvaranje | `file.open {path}` (`.designcraft` ili `.idml`) → `{index, documentFonts, warnings}`; `file.openBytes {name, base64}`; `file.openIdml {path\|base64, name?}` | `designcraft/crates/engine/src/cmd/file.rs:20-23`; `designcraft/crates/engine/src/cmd/interchange.rs:15-17` |
| čuvanje | `file.save {path?}` (bez `path` za nikad sačuvan dokument je greška); `file.saveAs {path}`; `file.saveACopy {path}` | `designcraft/crates/engine/src/cmd/file.rs:24-32`, `:234-260` |
| zatvaranje | `file.close {index?}`; `file.activate {index}`; `document.list` → `[{index,title,dirty,active}]` | `designcraft/crates/engine/src/cmd/file.rs:53-61`; `designcraft/crates/engine/src/cmd/inspect.rs:14-16` |
| izvoz PDF | `file.exportPdf {path?, pages?, spreads?, bleed?, marks?, standard?: none\|x4\|a2b, flatten?, tagged?, …}`; bez `path` vraća base64 | `designcraft/crates/engine/src/cmd/export.rs:11-13` |
| izvoz EPUB | `file.exportEpub` i `file.exportFixedEpub` `{path?, title?, author?, language?, cover?}` | `designcraft/crates/engine/src/cmd/export.rs:14-21` |
| izvoz HTML i teksta | `file.exportHtml {path?, …}`; `file.exportText {path?, format?: txt\|rtf\|tagged}` | `designcraft/crates/engine/src/cmd/export.rs:25-30` |
| izvoz booklet PDF | `file.printBooklet {path?, type?}` | `designcraft/crates/engine/src/cmd/export.rs:22-24` |
| izvoz IDML i XML | `file.exportIdml {path?, embedImages?}`; `file.exportXml {path?}` | `designcraft/crates/engine/src/cmd/interchange.rs:12-14`; `designcraft/crates/engine/src/cmd/xml.rs:303` |
| izvoz PNG/JPEG | metoda `app.export {path, page?, scale?}`; UI `app.exportPng` | `designcraft/crates/ui-egui/src/control.rs:354`; `designcraft/crates/ui-egui/src/menus.rs:18`, `:1492` |
| izvoz (UI) | `app.exportPdf`, `app.exportIdml`, `app.exportEpub`, `app.exportInteractivePdf`, `app.exportFixedEpub`, `app.exportHtml`, `app.exportXml`, `app.exportText` `{path?}`; bez `path` otvaraju dijalog | `designcraft/crates/ui-egui/src/menus.rs:19-30`, `:52-53`, `:779-796` |
| paket, knjiga | `file.package {dir, idml?, pdf?, instructions?}`; `book.exportPdf {path?}` | `designcraft/crates/engine/src/cmd/package.rs:195-203`; `designcraft/crates/engine/src/cmd/book.rs:195` |
| uvoz / place | `file.place {path?\|base64?, name?, frame?, spread?, x?, y?, width?, pdfPage?, autoflow?, styleMap?, …}` za slike, PDF, docx/rtf/txt/md, xlsx, IDML i `.designcraft` | `designcraft/crates/engine/src/cmd/file.rs:98-106` |
| uvoz (ostalo) | `place.load` i `place.drop`, `snippet.place`, `file.importXml {path\|text}`, `data.source.select`, `library.place` | `designcraft/crates/engine/src/cmd/file.rs:79-97`; `designcraft/crates/engine/src/cmd/xml.rs:370-377`; `designcraft/crates/engine/src/cmd/datamerge/mod.rs:31-37`; `designcraft/crates/engine/src/cmd/library.rs:95` |
| gašenje | metoda `app.quit`. Engine komanda za gašenje **ne postoji**; macOS meni ima sistemsku stavku Quit | `designcraft/crates/ui-egui/src/control.rs:355-358`; `designcraft/apps/designcraft/src/native_menu.rs:53` |

### Rizične radnje

**Gašenje**
- `app.quit` zatvara prozor **bez pitanja** za nesačuvane dokumente:
  - obrada `close_requested` postoji samo za drugi prozor (`designcraft/crates/ui-egui/src/lib.rs:975`);
  - `on_exit` samo snima podešavanja (`designcraft/apps/designcraft/src/main.rs:62-68`).
- Gubi se sve posle poslednjeg upisa u Recovery. Upis ide na `recovery_minutes`: podrazumevano 0,5 min, najmanje 5 s (`designcraft/crates/engine/src/lib.rs:242`; `designcraft/crates/ui-egui/src/lib.rs:771-779`). Upisano se vraća pri sledećem startu.

**Zatvaranje bez čuvanja**
- `engine.execute file.close` **nikad ne pita** i briše recovery kopiju dokumenta (`designcraft/crates/ui-egui/src/menus.rs:1817-1819`: „Scripts and agents use `file.close`, which never asks“; `designcraft/crates/engine/src/lib.rs:372-384`).
- Indeks van opsega vraća uspeh, a ništa se ne desi.
- `ui.menu.invoke {command:"file.close"}` bez `params` otvara dijalog `closeDocument` sa poljem `discard` (`designcraft/crates/ui-egui/src/menus.rs:1820-1838`; `designcraft/crates/ui-egui/src/dialogs.rs:2078-2095`).

**Pisanje preko postojećeg fajla**
- `file.save`, `file.saveAs`, `file.saveACopy` i svi `file.export*` pišu preko `std::fs::write`: prepisuju bez pitanja, a parametra `overwrite` nema (`designcraft/crates/engine/src/cmd/file.rs:30`, `:250`; `designcraft/crates/engine/src/cmd/export.rs:47`, `:62`, `:94`, `:163`; `designcraft/crates/engine/src/cmd/xml.rs:303-311`).
- `file.package` prepisuje postojeće fajlove, ali odbija preusmerene foldere (`designcraft/crates/engine/src/cmd/package.rs:40-70`).

**Brisanje**
- Nijedna komanda ne briše korisničke fajlove; brišu se samo recovery unosi pri save i close (`designcraft/crates/engine/src/recovery.rs:39-47`).

**Plug-in-ovi**
- **Nema**; `git grep -i "plug-?in"` po `crates` i `apps` ne nalazi ništa.

**Ostalo destruktivno**
- `file.revert` se ne može poništiti (`designcraft/crates/engine/src/cmd/file.rs:33`).
- `book.paginate` i `book.syncStyles` prepisuju fajlove dokumenata iz knjige (`designcraft/crates/engine/src/cmd/book.rs:151-193`).
- `links.copyTo` piše fajlove i prevezuje linkove (`designcraft/crates/engine/src/cmd/package.rs:204-212`). `links.relink`, `links.relinkFolder` i `links.embed` menjaju linkove (`designcraft/crates/engine/src/cmd/links.rs:21-55`).
- `file.recovery.save`, `file.recovery.open` i `file.recovery.list {dir?}` primaju proizvoljan folder (`designcraft/crates/engine/src/cmd/file.rs:34-45`).
- `file.print` **stvarno štampa**; postoji `dryRun` (`designcraft/crates/engine/src/cmd/print.rs:15-23`).
- `help.*` otvaraju browser (`designcraft/crates/ui-egui/src/menus.rs:161-166`).
- `script.run {text}` izvršava niz komandi (`designcraft/crates/engine/src/cmd/scripts.rs:28-37`).
- `prefs.set` se trajno upisuje u `prefs.json` pri izlazu (`designcraft/crates/engine/src/cmd/prefs.rs:47`; `designcraft/apps/designcraft/src/main.rs:99-111`).

### `designcraft-cli mcp`

**Režimi**
- Headless je podrazumevan: engine u procesu sa praznim Letter dokumentom; `--sample` otvara uzorak (`designcraft/apps/designcraft-cli/src/main.rs:139`, `:151-157`; `designcraft/crates/mcp/src/headless.rs:88-95`).
- `--connect PORT|HOST:PORT`; sam port se dopuni na `127.0.0.1:PORT`. Podrazumevane adrese **nema**, vrednost je obavezna (`designcraft/apps/designcraft-cli/src/main.rs:138`, `:143-150`; `designcraft/crates/mcp/src/lib.rs:31-34`).
- **`--bridge` i `--headless` ne postoje**; nepoznata opcija je greška (`designcraft/apps/designcraft-cli/src/main.rs:136-141`).
- Veza:
  - rok 800 ms za povezivanje i 90 s za čitanje (`designcraft/crates/mcp/src/backend.rs:39-56`);
  - neuspeli poziv se **ne ponavlja** („operation may have completed; inspect state before retrying“), a sledeći poziv se ponovo povezuje (`designcraft/crates/mcp/src/backend.rs:57-61`, `:79-86`; `designcraft/docs/mcp.md:53-55`).
- Headless podržava samo deo metoda (`designcraft/crates/mcp/src/headless.rs:233-252`):
  - `engine.execute`, `ui.menu.invoke` i `command`; `engine.commands` i `document.inspect`;
  - `ui.tool.*`, `ui.pointer`, `ui.key`, `ui.text`, `ui.render`;
  - `app.open`, `app.save` i `app.export`, dok je `app.quit` no-op.

  UI komande (`app.*`, `view.*`, `window.*`) javljaju grešku (`designcraft/crates/mcp/src/headless.rs:97-104`; `designcraft/docs/mcp.md:51`).
- Protokol je JSON-RPC 2.0 preko stdio, verzije `2025-06-18`, `2025-03-26` i `2024-11-05` (`designcraft/crates/mcp/src/server.rs:11-19`, `:29-30`, `:154-168`):
  - kodovi grešaka: -32700, -32600, -32601, -32602, -32603 i -32002;
  - resursi: `designcraft://document` i `designcraft://commands`.

**Ostale podkomande** (`designcraft/apps/designcraft-cli/src/main.rs:3-17`, `:61-106`, `:403-431`)
- `run` (headless izgradnja i izvoz), `commands [FILTER]`, `describe ID`.
- `script [FILE|-] [--in|--sample] [--connect PORT] [--save] [--export] [--keep-going]`.
- `app [--port|--connect PORT] COMMAND [JSON]` (port podrazumevano 7979) i `app --method METHOD [JSON]`.
- `perf`, `bench`, `validate-pdf`, `links` i `--help`.

**Alati** (definicije: `designcraft/crates/mcp/src/tools.rs:83-391`; rutiranje: `:523-605`; opisi: `designcraft/docs/mcp.md:72-94`)

| alat | opis / metoda kanala | samo čitanje | izvor (`designcraft/crates/mcp/src/tools.rs`) |
|---|---|---|---|
| `list_commands` | `engine.commands` + `filter`/`enabledOnly` | da | `:89`, `:526-530` |
| `execute` | `{command, params}` kroz `engine.execute` | ne | `:104`, `:531-535` |
| `batch` | `commands[]` ili `script`, reference `$N.path`, staje na prvoj grešci | ne | `:115`, `:536` |
| `inspect_document` | `document.inspect` | da | `:138`, `:537` |
| `get_story`, `set_story_text` | `story.get`, `story.setText` | da / ne | `:147`, `:156`, `:538-544` |
| `new_document` | `file.new` ili `file.newSample` | ne | `:164`, `:545-552` |
| `open_document` | metoda `app.open` | ne | `:187`, `:553` |
| `save_document` | `file.save {path?}` | ne | `:194`, `:554` |
| `place_image` | `file.place` | ne | `:201`, `:555-560` |
| `render_page` | `ui.render` → slika | da | `:222`, `:561` |
| `export_png` | metoda `app.export` (`path` obavezan) | ne | `:238`, `:562-565` |
| `screenshot` | `ui.screenshot` u privremeni fajl (samo `--connect`) | da | `:248`, `:487-501` |
| `select_tool`, `pointer`, `key`, `type_text` | `ui.tool.select`, `ui.pointer`, `ui.key`, `ui.text` | ne | `:256`, `:264`, `:291`, `:306`, `:567-573` |
| `click`, `drag` | `ui.click`, `ui.drag` (samo `--connect`) | ne | `:314`, `:332`, `:574-578` |
| `menu_list`, `ui_inspect`, `ui_set` | `ui.menu.list`, `ui.inspect`, `ui.set` (samo `--connect`) | da / da / ne | `:347`, `:354`, `:361`, `:579-590` |
| `dialog_set`, `dialog_confirm`, `dialog_cancel` | `ui.dialog.*` (samo `--connect`) | ne | `:382`, `:388`, `:389`, `:591-602` |

### Izdanja

- macOS: `designcraft-<ver>-macos-universal.dmg` i `designcraft-cli-<ver>-macos-universal.zip` (`designcraft/README.md:201-206`; šablon `designcraft-$VERSION-macos-$ARCH.dmg` / `designcraft-cli-$VERSION-macos-$ARCH.zip` u `designcraft/packaging/macos/package.sh:4-5`, `:43-44`).
- DMG ima `DesignCraft.app` i prečicu na `Applications`; volumen se zove `DesignCraft` (`designcraft/packaging/macos/package.sh:132-142`).
- Zip sadrži folder `designcraft-cli-<ver>-macos-<arch>/` sa `designcraft-cli`, README-om i licencama (`designcraft/packaging/macos/package.sh:156-163`).
- Kontrolne sume su u `SHA256SUMS.txt` (`designcraft/README.md:197`).
- Ostale platforme: Windows `.msi` i `-portable.zip`; Linux `.AppImage`, `.flatpak`, `.deb`, `.rpm`, `.tar.gz` i `linux-riscv64.tar.gz`; `freebsd-x86_64.tar.gz`; `designcraft-web-<ver>.zip` (`designcraft/README.md:199-237`).
- Release se pokreće push-om na granu `release` ili ručno. Workflow poziva spoljni `storytold/craft-common-actions/.github/workflows/release.yml@main` (`app-name: designcraft`), pa upload i kontrolne sume nisu u ovom repou (`designcraft/.github/workflows/release.yml:3-11`, `:23-28`).

### Napomene

**Sukob porta sa VectorCraft-om**
- Obe aplikacije po konvenciji koriste 7979. DesignCraft pri zauzetom portu radi dalje bez kanala i javlja to samo na stderr (`designcraft/apps/designcraft/src/control_server.rs:28-33`).
- Orkestar zato dodeljuje različite portove i posle starta proverava vezu.

**Dijalozi blokiraju UI nit, pa svi zahtevi isteknu posle 60 s.** Dijalog otvaraju:
- `file.place` bez `path`/`base64` (`designcraft/crates/engine/src/cmd/file.rs:272-274` → `designcraft/crates/ui-egui/src/lib.rs:608-611` → `designcraft/apps/designcraft/src/main.rs:180-186`);
- metoda `app.export` bez `path` (`designcraft/crates/ui-egui/src/menus.rs:1508-1513`);
- UI komanda `app.save` za dokument koji nikad nije sačuvan (`designcraft/crates/ui-egui/src/menus.rs:759-770`);
- sve `app.*Dialog` komande.

Zato `path` uvek treba slati. Metoda `app.save` (`designcraft/crates/ui-egui/src/control.rs:353`) nije isto što i UI komanda `app.save` (`designcraft/crates/ui-egui/src/menus.rs:13`): metoda bez `path` vraća grešku ``missing `path` (document has never been saved)`` (`designcraft/crates/engine/src/cmd/file.rs:236-239`).

**Ostalo za Orkestar**
- `ui.screenshot` krade fokus ako se ne pošalje `"focus": false` (`designcraft/crates/ui-egui/src/control.rs:320-322`).
- Pre gašenja ili zatvaranja treba proveriti `document.list` ili `ui.inspect` → `documents[].dirty`.
- Log je `<config>/logs/designcraft.log`, a prethodno pokretanje ostaje u `designcraft.1.log` (`designcraft/README.md:128-134`; `designcraft/apps/designcraft/src/main.rs:239-245`).

**Razlike između dokumentacije i koda** (važi kod)
- `space` je u dokumentaciji `"screen"|"canvas"` (`designcraft/docs/control-protocol.md:40`), a u kodu je sve osim `"screen"` prostor spreada (`designcraft/crates/ui-egui/src/control.rs:9`, `:141-148`).
- `ui.set` u kodu prima i `status`, `controlBar`, `closePanel` i `dockExpanded` (`designcraft/crates/ui-egui/src/control.rs:242-285`). Komentar na `:15` pominje `dockTab?` i `outline?`, koje kod ne obrađuje.
- Metode `app.*` su u dokumentaciji bez parametara (`designcraft/docs/control-protocol.md:49`). Alias `command` i parametri `ctrl`/`text` za `ui.key` nisu dokumentovani.
- `ui.render` i `app.export` broje stranice od 0, a `ui.set page` od 1 (`designcraft/crates/ui-egui/src/control.rs:271-273`, `:380-389`).
- `designcraft/apps/designcraft/src/control_server.rs:2` piše `designcraft mcp --connect`; ispravno je `designcraft-cli mcp --connect`.

**Ekstenzija u paketu**
- Info.plist deklariše tip dokumenta sa ekstenzijom **`pcraft`** (`designcraft/packaging/macos/Info.plist.in:48-70`), istom kao PhotoCraft (`photocraft/packaging/macos/Info.plist.in:66`). Isto je i za Windows (`designcraft/packaging/windows/designcraft.wxs:7`).
- Pravi format je `.designcraft` (`designcraft/apps/designcraft/src/main.rs:171-173`; `designcraft/crates/ui-egui/src/lib.rs:1066`).
## EffectCraft

Repo `effectcraft` HEAD `0b2d85b8` (2026-10-12), verzija `0.8.0` (`effectcraft/Cargo.toml:6-7`; jedini izvor verzije: `effectcraft/packaging/env.sh:15-24`). Nije instaliran.

### Paket (macOS)

- `.app`: `EffectCraft.app` (`effectcraft/packaging/macos/package.sh:42`, `:130`). Izvršni fajl je `Contents/MacOS/EffectCraft`: `CFBundleExecutable` = `EffectCraft` (`effectcraft/packaging/macos/Info.plist.in:13-14`), u koji se kopira cargo binar `effectcraft` (`effectcraft/packaging/macos/package.sh:103-104`). `CFBundleName` i `CFBundleDisplayName` su `EffectCraft` (`effectcraft/packaging/macos/Info.plist.in:9-12`).
- Bundle id: `ai.storyteller.effectcraft` (`effectcraft/packaging/macos/Info.plist.in:15-16`). Dokument je `ai.storyteller.effectcraft.document`, sa ekstenzijama `ecproj` i `ecprojx` (`effectcraft/packaging/macos/Info.plist.in:60-85`).
- `-cli` u `.app`-u: **nema**, u `.app` ide samo desktop binar (`effectcraft/packaging/macos/package.sh:102-104`). CLI je poseban zip (`effectcraft/packaging/macos/package.sh:157-166`; `effectcraft/docs/agents.md:54`: „the `.app` holds only the desktop app“).

### Kontrolni kanal

**Uključivanje**
- Flag `--control <port>` ili env `EFFECTCRAFT_CONTROL_PORT`; flag ima prednost (`effectcraft/apps/effectcraft/src/main.rs:8-9`, `:75-80`, `:95`; `effectcraft/docs/control-protocol.md:5-7`).
- Port koji ne može da se parsira tiho isključuje kanal (`--control abc` → `None`, `effectcraft/apps/effectcraft/src/main.rs:76`, `:80`).
- **Podrazumevanog porta nema**: `control_port: Option<u16>`, `Default` je `None` (`effectcraft/apps/effectcraft/src/main.rs:63-71`). `9877` je samo u primerima (`effectcraft/docs/control-protocol.md:6`; `effectcraft/.mcp.json`).
- Sluša samo na `127.0.0.1:<port>` (`effectcraft/apps/effectcraft/src/control_server.rs:27`; `effectcraft/docs/control-protocol.md:9`).
- Ako bind ne uspe, aplikacija radi **bez** kanala i to javi samo na stderr (`effectcraft/apps/effectcraft/src/control_server.rs:28-33`).
- Uz `--control` aplikacija ne uzima fokus, isključuje App Nap, ne nudi oporavak posle pada, ne prikazuje Home ekran i ne prikazuje dijalog o izgubljenom GPU-u (`effectcraft/apps/effectcraft/src/main.rs:115-116`, `:177`, `:192`, `:219`, `:259-262`, `:382-408`).

**Token**
- **Nema**: „The port has no authentication, so only enable it while you use it.“ (`effectcraft/docs/control-protocol.md:22-23`). U `effectcraft/apps/effectcraft/src/control_server.rs` nema provere tokena.

**Automation roots**
- Desktop aplikacija i kontrolni kanal ih **nemaju**; parser zna samo `--control`, `--demo`, `--empty`, `--home` i `--version` (`effectcraft/apps/effectcraft/src/main.rs:78-86`).
- Postoje samo u `effectcraft-cli mcp`: `--automation-read-root DIR` i `--automation-write-root DIR`, oba ponovljiva (`effectcraft/apps/effectcraft-cli/src/main.rs:120-122`, `:609-613`; `effectcraft/docs/mcp.md` § Confining file access).
- Pravila:
  - čitanje samo ispod read ili write korena, pisanje samo ispod write korena; bez write korena ništa se ne piše;
  - putanje moraju biti apsolutne i bez `..`, symlinkovi se razrešavaju (`effectcraft/crates/automation/src/confine.rs:111-133`);
  - koreni moraju postojati (`canonicalize`, `effectcraft/crates/automation/src/confine.rs:104-109`).
- Proverava se:
  - imenovani parametri sa putanjom (`effectcraft/crates/automation/src/confine.rs:46-87`);
  - svaka druga apsolutna putanja u parametrima (`effectcraft/crates/automation/src/confine.rs:181-186`);
  - implicitna pisanja `file.save`, `file.incrementAndSave`, `renderQueue.render`, `render.preRender` (`effectcraft/crates/automation/src/confine.rs:90`, `:191-193`);
  - `renderQueue.*` i `prefs.set`, koji se tretiraju kao pisanje (`effectcraft/crates/automation/src/confine.rs:159`).
- Dok su koreni zadati, odbija se:
  - komande `script.run`, `file.runScript`, `file.installScript`, `file.installScriptUIPanel`, `file.uninstallScript`, `file.executeFile`, `file.revealInFinder`, `layer.openSource`, `help.revealLogFile`, `file.autoSave` (`effectcraft/crates/automation/src/confine.rs:32-43`);
  - MCP alati `control`, `ui_click`, `ui_drag`, `ui_key`, `ui_type`, `ui_set`, `script_ui` (`effectcraft/crates/automation/src/tools.rs:105-118`).
- Provera radi samo u `Backend::exec` CLI procesa (`effectcraft/crates/automation/src/backend.rs:62-76`); **sirov TCP klijent je zaobilazi**.

**Izolovan profil**
- Env `EFFECTCRAFT_CONFIG_DIR` menja ceo konfiguracioni folder. Podrazumevano je `~/Library/Application Support/EffectCraft` (`effectcraft/crates/host/src/lib.rs:98-113`; `effectcraft/docs/agents.md:79`). Flag za to nema (`effectcraft/apps/effectcraft/src/main.rs:78-86`).
- Folder obuhvata:
  - `prefs.json` (`effectcraft/docs/preferences.md:12-17`), `workspaces.json` (`effectcraft/docs/control-protocol.md:73-77`), `window.json` (`effectcraft/apps/effectcraft/src/window.rs:3`, `:10`);
  - `session.lock` za oporavak, koji se uz `--control` ne piše (`effectcraft/docs/preferences.md:213-215`; `effectcraft/apps/effectcraft/src/main.rs:177`), i `launch-pending` (`effectcraft/docs/preferences.md:41`);
  - `Plug-ins/`, koji se učitava pri pokretanju (`effectcraft/apps/effectcraft/src/main.rs:165-171`), i `models/` (`effectcraft/crates/host/src/lib.rs:84`);
  - `Scripts/`, `Scripts/ScriptUI Panels/` i `script_settings.json` (`effectcraft/docs/plugins.md:15`, `:19`, `:22`);
  - `EffectCraft Auto-Save` za neimenovane projekte i `…/MCP/` za `mcp --autosave` (`effectcraft/docs/preferences.md:210`, `:219-223`; `effectcraft/docs/agents.md:75-79`).

**Format**
- TCP, jedan JSON objekat po liniji u oba smera; odgovori na jednoj vezi stižu redom (`effectcraft/docs/control-protocol.md:9-13`).
- Zahtev: `{"id":1,"method":"engine.execute","params":{"command":"comp.new","params":{"name":"A"}}}` (`effectcraft/docs/control-protocol.md:28`). `id` se vraća nazad (podrazumevano `null`), `params` je podrazumevano `{}` (`effectcraft/apps/effectcraft/src/control_server.rs:97`).
- Uspeh: `{"id":1,"ok":true,"result":…}`; greška: `{"id":1,"ok":false,"error":"message"}`. Greška je samo tekst, bez numeričkih kodova (`effectcraft/docs/control-protocol.md:13`; `effectcraft/crates/ui-egui/src/control.rs:141-146`).
- Posebne greške:
  - nepoznata metoda: ``"unknown method `x`"`` (`effectcraft/crates/ui-egui/src/control.rs:446`);
  - istek roka: `{"ok":false,"error":"timeout"}` (`effectcraft/apps/effectcraft/src/control_server.rs:63`);
  - linija koja nije zahtev (nije JSON, nije objekat, nema `method`, loš UTF-8): jedan odgovor **bez `id`** sa „…; closing the connection“, pa se veza zatvara (`effectcraft/apps/effectcraft/src/control_server.rs:79-98`, `:149-150`).

**Ograničenja veze**
- Najviše 16 istovremenih veza. Sledeća dobija `{"ok":false,"error":"too many control connections"}` i odmah se zatvara (`effectcraft/apps/effectcraft/src/control_server.rs:22-23`, `:42-46`).
- Linija najviše 4 MiB, duža daje grešku i zatvara vezu (`effectcraft/apps/effectcraft/src/control_server.rs:19-21`, `:117-118`).
- Neaktivna veza se **ne zatvara** (nema read timeout-a; `effectcraft/apps/effectcraft/src/control_server.rs:57-65`, test `:265-266`). Zato 16 zaboravljenih veza blokira kanal.
- Rok za odgovor je 60 s, ali zahtev se ne otkazuje (`effectcraft/apps/effectcraft/src/control_server.rs:63`; `effectcraft/docs/control-protocol.md:16`).
- Elementi kojih još nema pokušavaju se ponovo do 3 s (`effectcraft/crates/ui-egui/src/lib.rs:1431`, `:1439-1445`).
- Snimak ekrana:
  - čeka 0,35 s i ima rok od 4 s (`effectcraft/crates/ui-egui/src/lib.rs:50`, `:1461-1463`);
  - kad je prozor pokriven ili minimizovan, odmah vraća grešku (`effectcraft/crates/ui-egui/src/lib.rs:1455-1457`).

**Metode** (dispečer: `effectcraft/crates/ui-egui/src/control.rs:167-447`)

| metoda | grupa | opis | izvor |
|---|---|---|---|
| `engine.commands` `{filter?, enabledOnly?}` | čitanje | katalog komandi | `effectcraft/crates/ui-egui/src/control.rs:190`; `effectcraft/docs/control-protocol.md:38` |
| `ui.menu.list` | čitanje | stablo menija sa omogućenošću | `effectcraft/crates/ui-egui/src/control.rs:194` |
| `ui.inspect` | čitanje | stanje UI-ja, `keyboardFocus`, `windowFocused`, `workspaceStorageError` | `effectcraft/crates/ui-egui/src/control.rs:195`; `effectcraft/docs/control-protocol.md:56` |
| `ui.elements` `{prefix?}` | čitanje | `[{id,label,rect}]` | `effectcraft/crates/ui-egui/src/control.rs:196` |
| `ui.viewer.locate`, `ui.viewer.hit`, `ui.timeline.locate` | čitanje | pretvaranje koordinata | `effectcraft/crates/ui-egui/src/control.rs:381-406` |
| `ui.screenshot` `{path?, panel?, id?}` | čitanje (piše PNG) | snimak prozora, panela ili elementa | `effectcraft/crates/ui-egui/src/control.rs:419-425` |
| `render.frame` `{comp?, time?, max_side?, path?, base64?, transparent?}` | čitanje (piše PNG) | renderuje kadar | `effectcraft/crates/ui-egui/src/control.rs:426`, `:450-470` |
| `engine.execute` `{command, params?}` | izmena | bilo koja engine komanda, kao headless, bez dijaloga | `effectcraft/crates/ui-egui/src/control.rs:171-189`; `effectcraft/docs/control-protocol.md:35` |
| `ui.menu.invoke` `{id, params?}` | izmena / UI | kao klik u meniju, može otvoriti dijalog | `effectcraft/crates/ui-egui/src/control.rs:171-181`; `effectcraft/docs/control-protocol.md:36` |
| `ui.set` | UI | alat, workspace, tema, viewer, timeline… | `effectcraft/crates/ui-egui/src/control.rs:200` |
| `ui.panel.show`, `ui.panel.close` `{panel}` | UI | paneli | `effectcraft/crates/ui-egui/src/control.rs:295` |
| `ui.click`, `ui.move`, `ui.drag`, `ui.scroll`, `ui.key`, `ui.type` | UI | sintetički ulaz; odgovor stiže posle obrade | `effectcraft/crates/ui-egui/src/control.rs:304-380`; `effectcraft/docs/control-protocol.md:91-98` |
| `ui.playback` `{action: play\|stop\|toggle\|status}` | UI / čitanje | reprodukcija | `effectcraft/crates/ui-egui/src/control.rs:407-418` |
| `ui.resize`, `ui.focus` | UI | veličina prozora, uzimanje fokusa | `effectcraft/crates/ui-egui/src/control.rs:427-437` |
| — | poslovi | posebnih metoda **nema**; ide se preko `engine.execute`: `jobs.list`, `jobs.wait`, `renderQueue.render {wait?}`, `renderQueue.list`, `renderQueue.stop`, `footage.check {wait?}` | `effectcraft/crates/engine/src/commands/panels_cmds.rs:230-232`; `effectcraft/crates/engine/src/commands/render_queue.rs:1048-1050`; `effectcraft/crates/engine/src/commands/file_more.rs:972-980` |
| `app.quit` `{force?}` | ostalo | gasi aplikaciju | `effectcraft/crates/ui-egui/src/control.rs:438-445` |

### Komande za dokumente

| radnja | ID i glavni parametri | izvor |
|---|---|---|
| otvaranje | `file.open {path}` (`.ecproj` JSON ili `.ecprojx` XML) → `{path, savedBy, repaired}`; `file.openRecent {index?\|path?}`; `file.openDemoProject {}` | `effectcraft/crates/engine/src/commands/file.rs:712`, `:40-72`, `:711`; `effectcraft/crates/engine/src/commands/settings.rs:219-220` |
| novi dokument | `file.newProject {}` (može učitati šablon iz podešavanja); `file.newFromTemplate` (otvara Home → Templates); `comp.new {name?, width?, height?, frameRate?, duration?, background?, …}` | `effectcraft/crates/engine/src/commands/file.rs:710`, `:15-27`; `effectcraft/crates/engine/src/templates.rs:935`; `effectcraft/crates/engine/src/commands/comp.rs:282-288` |
| uvoz | `file.import {paths, sequence?, frameRate?, importAs?, addToComp?, …}`, `file.importMultiple {paths}`, `file.importPlaceholder`, `file.importSolid`, `file.importLottie {path}`, `file.importTimeline {path, format?}`, `file.replaceFootage {path}` | `effectcraft/crates/engine/src/commands/file.rs:717-725`; `effectcraft/crates/engine/src/commands/file_more.rs:938-949`, `:1036`; `effectcraft/crates/engine/src/commands/lottie.rs:65`; `effectcraft/crates/engine/src/commands/timeline.rs:210` |
| čuvanje | `file.save {path?}`; `file.saveAs {path}` (putanja `.ecprojx`/`.xml` daje XML); `file.incrementAndSave {}`; `file.saveCopy {path}`; `file.saveCopyAsXml {path}`; `file.revert {}` | `effectcraft/crates/engine/src/commands/file.rs:713-716`, `:96-133`; `effectcraft/crates/engine/src/commands/file_more.rs:937`; `effectcraft/crates/engine/src/commands/app_more.rs:590` |
| izvoz (render) | `renderQueue.add {comp?, format, output?, skipExisting?, …}` sa formatima `h264`, `hevc`, `av1`, `prores`, `uncompressed`, `webm`, `png`, `jpeg`, `tiff`, `exr`, `gif`, `wav`, `aiff`, pa `renderQueue.render {wait?}` (podrazumevano `true`). Uz to: `renderQueue.list`, `renderQueue.stop`, `renderQueue.setOutput {path}`, `renderQueue.setOutputModule`, `render.addOutputModule`, `render.preRender {output?}`, `render.saveCurrentPreview {path}` | `effectcraft/crates/engine/src/commands/render_queue.rs:997-1050` |
| izvoz (ostalo) | `comp.saveFrameAs {path}` (PNG), `comp.saveFrameAsPsd {path}`, `comp.saveFrameAsExr {path}`, `file.exportLottie {comp?, path}`, `file.exportTimeline {comp?, path, format?, prerender?}`, `essential.exportTemplate {path}`, `file.collectFiles {folder}` | `effectcraft/crates/engine/src/commands/comp_more.rs:172`; `effectcraft/crates/engine/src/commands/frame_export.rs:222`, `:231`; `effectcraft/crates/engine/src/commands/lottie.rs:57`; `effectcraft/crates/engine/src/commands/timeline.rs:219`; `effectcraft/crates/automation/src/confine.rs:84`; `effectcraft/crates/engine/src/commands/file_more.rs:959` |
| zatvaranje | `file.closeProject {}` (zamenjuje praznim projektom); `file.close {comp?}` i `comp.close {comp?}` zatvaraju samo kompoziciju | `effectcraft/crates/engine/src/commands/file_more.rs:74-77`, `:935-936`; `effectcraft/crates/engine/src/commands/comp.rs:302` |
| gašenje | kontrolna metoda `app.quit {force?}`; menijska komanda `app.quit` (Cmd+Q) | `effectcraft/crates/ui-egui/src/control.rs:438-445`; `effectcraft/crates/engine/src/commands/frontend.rs:35` |

### Rizične radnje

**Gašenje**
- `app.quit {"force": true}` gasi aplikaciju bez pitanja i gubi nesačuvano (`effectcraft/crates/ui-egui/src/control.rs:439-443`; `effectcraft/docs/control-protocol.md:63`).
- Bez `force`, a sa izmenama, otvara se dijalog Save / Don't Save / Cancel (`dialog.unsaved.save`, `dialog.unsaved.dontSave`, `dialog.unsaved.cancel`).
- `ok` stiže **odmah**, pre nego što se prozor zatvori (`effectcraft/crates/ui-egui/src/control.rs:443-444`).

**Zatvaranje bez čuvanja**
- Preko `engine.execute` komande `file.open`, `file.newProject`, `file.closeProject`, `file.revert` i `file.openDemoProject` **nikad ne pitaju**: izmenjen projekat se tiho odbacuje (`effectcraft/docs/agents.md:296-300`; `effectcraft/crates/ui-egui/src/panels/unsaved.rs:5`; `effectcraft/crates/engine/src/commands/file_more.rs:74-77`).
- Isto važi za MCP alat `open_project` (`effectcraft/docs/agents.md:86-87`).
- Kroz `ui.menu.invoke` iste komande pitaju.

**Pisanje preko postojećeg fajla**
- `file.save`, `file.saveAs` i `file.saveCopy` pišu bez provere i nemaju `overwrite` (`effectcraft/crates/engine/src/commands/file.rs:104-122`; `effectcraft/crates/engine/src/commands/file_more.rs:79-82`). Upis je atomski: privremeni fajl, pa preimenovanje (`effectcraft/docs/preferences.md:211-212`).
- Ni render izlazi se ne proveravaju; `skipExisting` samo preskače postojeće kadrove sekvence (`effectcraft/crates/engine/src/commands/render_queue.rs:1002`; `effectcraft/crates/export/src/lib.rs:267`).
- `file.incrementAndSave` sam traži slobodno ime (`effectcraft/crates/engine/src/commands/file.rs:124-128`).
- `templates.saveAs` ima `overwrite`, podrazumevano `true` (`effectcraft/crates/engine/src/templates.rs:820-822`, `:930`).

**Brisanje**
- `roto.model.remove {id}` i `face.model.remove {id}` brišu fajl modela (`effectcraft/crates/engine/src/models.rs:395`, `:432`, `:461`).
- `file.uninstallScript {name}` (`effectcraft/crates/engine/src/commands/scripts.rs:357`).
- `templates.delete {id}` (`effectcraft/crates/engine/src/templates.rs:934`) i `renderQueue.deleteTemplate` (`effectcraft/crates/engine/src/commands/render_queue.rs:1061`).
- `edit.purge` sa vrednošću `what` koja dira disk (`effectcraft/crates/engine/src/commands/edit.rs:877`).
- Otkazan render briše delimične izlaze (`effectcraft/docs/mcp.md:76-78`).

**Instalacija plug-in-ova i koda**
- `effect.plugins.load {path|folder}` učitava WASM (`effectcraft/crates/engine/src/commands/effect.rs:508-516`). `<config>/Plug-ins` se učitava automatski pri pokretanju (`effectcraft/apps/effectcraft/src/main.rs:166-170`).
- `file.installScript` i `file.installScriptUIPanel` kopiraju u `Scripts/` (`effectcraft/crates/engine/src/commands/scripts.rs:339-356`).
- `roto.model.install`, `roto.model.download`, `face.model.install` i `face.model.download`; download koristi sistemski `curl` (`effectcraft/crates/engine/src/models.rs:414-457`).

**Ostalo**
- Izvršavanje koda:
  - `file.runScript` i `script.run` (`effectcraft/crates/engine/src/commands/file_more.rs:990-1000`);
  - `file.executeFile {path, confirmed?}`, koji traži dozvolu u podešavanjima i potvrdu (`effectcraft/crates/engine/src/commands/app_more.rs:182-200`, `:592`).
- `prefs.set` i `prefs.reset` trajno menjaju `prefs.json` (`effectcraft/docs/preferences.md:22-28`).
- `renderQueue.render` sa podrazumevanim `wait: true` **blokira UI nit** do kraja rendera (`effectcraft/crates/engine/src/render_queue.rs:510-512`):
  - posle 60 s kanal vraća `timeout`, a render se nastavlja;
  - može da pokrene auto-save (`effectcraft/crates/engine/src/commands/render_queue.rs:671-680`).

### `effectcraft-cli mcp`

**Režimi**
- Headless je podrazumevan, sa **praznim** projektom (`effectcraft/apps/effectcraft-cli/src/main.rs:29`, `:608`). Može se dodati `--demo`, `--project F.ecproj`, `--empty` ili `--gpu` (`effectcraft/apps/effectcraft-cli/src/main.rs:324-361`; `effectcraft/docs/agents.md:38-42`).
- `--bridge PORT` ili `--bridge host:port`, samo loopback (`127.0.0.1`, `localhost`, `[::1]`; `effectcraft/crates/automation/src/bridge.rs:22-28`). Podrazumevane adrese nema; `.mcp.json` koristi `9877`.
- `--bridge` uz `--project` ili `--demo` je greška upotrebe (`effectcraft/apps/effectcraft-cli/src/main.rs:325-329`).
- `--autosave` radi samo headless (`effectcraft/apps/effectcraft-cli/src/main.rs:605-607`, `:615-619`).
- `--automation-read-root` i `--automation-write-root` (`effectcraft/apps/effectcraft-cli/src/main.rs:609-613`).
- `--connect` **nema**; `git grep -- --connect` nalazi samo `curl --connect-timeout`.
- Transport je JSON-RPC preko stdio, verzije `2025-06-18`, `2025-03-26` i `2024-11-05` (`effectcraft/crates/automation/src/server.rs:14`).
- Bridge klijent ima rok 5 s za konekciju i 65 s za čitanje, i jedan ponovni pokušaj samo ako je veza mrtva (`effectcraft/crates/automation/src/bridge.rs:13`, `:43-45`, `:54-97`).

**Ostale podkomande**
- `info`, `commands`, `exec`, `run`, `props`, `get`, `set`, `render-frame`, `render` (uključujući `--queue` i `--template`), `script`, `bench` i `--version` (`effectcraft/apps/effectcraft-cli/src/main.rs:92-124`, `:268`).
- Izlazni kod je 1 za grešku i 2 za grešku upotrebe (`effectcraft/docs/agents.md:596-597`).

**Alati**
- Definicije su u `effectcraft/crates/automation/src/tools.rs:544-975`.
- Bridge-only alati su skriveni u headless režimu (`effectcraft/crates/automation/src/tools.rs:101-104`, `:113-115`).
- Resursi: `effectcraft://document` i `effectcraft://commands` (`effectcraft/crates/automation/src/server.rs:224-237`).

| alat | opis | izvor (`effectcraft/crates/automation/src/tools.rs`) |
|---|---|---|
| `list_commands`, `command_list` | katalog komandi | `:544`, `:913` |
| `describe_command` | jedna komanda sa JSON šemom | `:560` |
| `execute_command`, `command_run` | pokretanje komande | `:572`, `:929` |
| `batch` (atomski), `command_batch` (korak po korak) | više komandi | `:897`, `:961` |
| `run_script` | JS skripta u stilu AE | `:588` |
| `get_project`, `get_comp`, `get_layer`, `get_property`, `get_state`, `doc_inspect` | čitanje | `:603-634`, `:721`, `:973` |
| `set_property`, `add_keyframe`, `add_effect` | izmene | `:646-682` |
| `list_effects`, `list_fonts` | katalozi | `:698`, `:705` |
| `render_frame` (sa `path` piše fajl), `render_preview` | PNG kadra | `:728`, `:944` |
| `open_project {path\|demo\|new}`, `save_project {path?}` | otvaranje (`file.open`, `file.openDemoProject`, `file.newProject`) i čuvanje (`file.saveAs`, `file.save`) | `:747`, `:756`, `:411-431` |
| `undo`, `redo`, `history` | istorija | `:763-777` |
| `script_ui` | ScriptUI prozori | `:784` |
| `screenshot`, `ui_inspect`, `ui_elements`, `ui_click`, `ui_drag`, `ui_key`, `ui_type`, `ui_set`, `control` | samo uz `--bridge`: živi prozor | `:802-890` |

### Izdanja

- macOS: `effectcraft-<v>-macos-universal.dmg` i `effectcraft-cli-<v>-macos-universal.zip` (`effectcraft/docs/releasing.md:55`; `effectcraft/packaging/macos/package.sh:4-5`, `:43-44`). Za 0.8.0 to su `effectcraft-0.8.0-macos-universal.dmg` i `effectcraft-cli-0.8.0-macos-universal.zip`.
- DMG ima volumen `EffectCraft` sa `EffectCraft.app` i prečicom na `/Applications` (`effectcraft/packaging/macos/package.sh:130-131`, `:145`).
- Zip sadrži folder `effectcraft-cli-<v>-macos-<arch>/` sa `effectcraft-cli` i README/LICENSE (`effectcraft/packaging/macos/package.sh:159-166`).
- Kontrolne sume su u `SHA256SUMS.txt` (`effectcraft/docs/releasing.md:30-31`). Pravi ga deljeni workflow `storytold/craft-common-actions/.github/workflows/release.yml@main`, koji nije u ovom repou (`effectcraft/.github/workflows/release.yml:23`).
- Ostale platforme (`.msi`, `-portable.zip`, `.AppImage`, `.deb`, `.rpm`, `.tar.gz`, `.flatpak`, `.zsync`, `effectcraft-web-<v>.zip`): `effectcraft/docs/releasing.md:56-65`.
- Izdanje je draft `EffectCraft v<v>` sa tagom `v<v>` (`effectcraft/docs/releasing.md:6`, `:29`).

### Napomene

**Razlike između dokumentacije i koda** (važi kod)
- Dokumentacija kaže da se zahtevi ponavljaju „a few frames“ (`effectcraft/docs/control-protocol.md:15-16`), a kod pokušava do 3 s (`effectcraft/crates/ui-egui/src/lib.rs:1431`, `:1440`).
- `render.frame` prima i nedokumentovane `transparent`, `seconds` i `maxSide` (`effectcraft/crates/ui-egui/src/control.rs:459-461`).
- `engine.execute` i `ui.menu.invoke` prihvataju i `command` i `id` (`effectcraft/crates/ui-egui/src/control.rs:172`).
- Nepoznata `ui.playback` akcija radi kao toggle (`effectcraft/crates/ui-egui/src/control.rs:409-414`).
- USAGE za `mcp` navodi samo `--autosave | --bridge` (`effectcraft/apps/effectcraft-cli/src/main.rs:119`), a rade i `--demo`, `--project`, `--empty` i `--gpu` (`:608`, `:324-361`).
- `EFFECTCRAFT_CONFIG_DIR` je opisan samo u `effectcraft/docs/agents.md:79`.

**Pokretanje**
- Nepoznati argumenti se tretiraju kao fajlovi za uvoz (`effectcraft/apps/effectcraft/src/main.rs:85`, `:186-191`).
- `--version` ispisuje `effectcraft <ver>` (`effectcraft/apps/effectcraft/src/main.rs:95-97`).
- Neuspeo bind se javlja samo na stderr, pa Orkestar mora sam da proveri da je port otvoren.

**Ograničavanje fajlova**
- Kontrolni kanal nema ni token ni automation roots. Orkestar mora sam da ograniči putanje ili da ide preko `effectcraft-cli mcp --bridge … --automation-*-root`.

**Pozadinski rad**
- Desktop auto-save piše folder `EffectCraft Auto-Save` pored korisnikovog projekta (`effectcraft/docs/preferences.md:207-210`).
- Posle `file.open` desktop u pozadini pokreće `footage.check`, koji se vidi u `jobs.list` (`effectcraft/apps/effectcraft/src/main.rs:161`; `effectcraft/docs/agents.md:185-186`).

**Snimci ekrana i dijalozi**
- `ui.screenshot` ne radi dok je prozor pokriven ili minimizovan, a `ui.focus` korisniku uzima fokus. Za piksele kompozicije bolji je `render.frame`.
- `ui.menu.invoke` može otvoriti nativni dijalog za fajl (sheet), koji čeka korisnika (`effectcraft/apps/effectcraft/src/main.rs:251-255`; `effectcraft/docs/control-protocol.md:36`).

**Dugi renderi**
- Koristiti `renderQueue.render {"wait": false}` i pratiti ih preko `renderQueue.list` i `renderQueue.stop` (`effectcraft/docs/mcp.md:82-85`).
## FilmCraft

Repo `filmcraft` HEAD `0800a8b0` (2026-10-11), verzija `0.6.0` (`filmcraft/Cargo.toml:7`; jedino mesto za verziju po `filmcraft/docs/releasing.md:13-14`). Nije instaliran.

### Paket (macOS)

- `.app`: `FilmCraft.app` (`filmcraft/packaging/macos/package.sh:42`). Izvršni fajl je `Contents/MacOS/FilmCraft`: `CFBundleExecutable` = `FilmCraft` (`filmcraft/packaging/macos/Info.plist.in:13-14`), u koji se kopira binar `filmcraft` (`filmcraft/packaging/macos/package.sh:104`). `CFBundleName` i `CFBundleDisplayName` su `FilmCraft` (`filmcraft/packaging/macos/Info.plist.in:9-12`).
- Bundle id: `ai.storyteller.filmcraft` (`filmcraft/packaging/macos/Info.plist.in:15-16`; isti `APP_ID` u `filmcraft/apps/filmcraft/src/main.rs:49`). Projekat je UTI `ai.storyteller.filmcraft.project`, ekstenzija `fcproj` (`filmcraft/packaging/macos/Info.plist.in:57`, `:70`).
- `-cli` u `.app`-u: **nema**, CLI je poseban zip (`filmcraft/docs/agents.md:48`; `filmcraft/packaging/macos/package.sh:154-163`).
- `filmcraft --version` ispisuje `filmcraft 0.6.0` (`filmcraft/apps/filmcraft/src/main.rs:89-91`), a postoji i `filmcraft-cli --version` (`filmcraft/apps/filmcraft-cli/src/main.rs:264-266`).

### Kontrolni kanal

**Uključivanje**
- Flag `--control <port>` ili env `FILMCRAFT_CONTROL_PORT` (`filmcraft/apps/filmcraft/src/args.rs:8-9`, `:59-62`, `:83-87`).
- Flag ima prednost, a prazan env se ne računa (`filmcraft/apps/filmcraft/src/args.rs:44-45`, `:150-158`).
- **Podrazumevanog porta nema**: bez flaga i env-a server se ne pokreće (`filmcraft/apps/filmcraft/src/args.rs:155-156`). `9876` je samo primer u dokumentaciji (`filmcraft/docs/control-protocol.md:4`).
- Sluša samo na `127.0.0.1:<port>` (`filmcraft/apps/filmcraft/src/control_server.rs:27`).
- Port koji nije broj, nepoznata opcija ili loš env završavaju se greškom i izlaznim kodom 2 (`filmcraft/apps/filmcraft/src/args.rs:47-50`, `:73`, `:86`; `filmcraft/apps/filmcraft/src/main.rs:93-96`).
- Ako bind ne uspe (npr. port je zauzet), aplikacija to upiše na stderr i radi **bez** kanala (`filmcraft/apps/filmcraft/src/control_server.rs:27-33`).
- `--control-input-only` prima unos u widgete samo sa kanala; traži `--control` (`filmcraft/apps/filmcraft/src/args.rs:10-11`, `:88-90`; `filmcraft/docs/control-protocol.md:67-72`).
- Uz `--control` prozor se otvara bez aktivacije i ne uzima fokus tastature, a App Nap je isključen (`filmcraft/apps/filmcraft/src/main.rs:112`, `:131-132`, `:136`, `:368-380`; `filmcraft/docs/control-protocol.md:5-7`, `:54-58`).

**Token**
- **Nema**: „The port has no authentication“ (`filmcraft/docs/control-protocol.md:16-17`). Nema ni provere u kodu (`filmcraft/apps/filmcraft/src/control_server.rs:71-79`).

**Automation roots**
- **Nema**, ni za kanal ni za MCP: „there are no folder-confinement flags such as `--automation-read-root`, so the server can read and write wherever the user can“ (`filmcraft/docs/agents.md:17-19`).
- Takav flag u `mcp` daje grešku upotrebe (`filmcraft/apps/filmcraft-cli/src/main.rs:467-469`; test `filmcraft/apps/filmcraft-cli/src/args.rs:163`). Desktop ga ne poznaje (`filmcraft/apps/filmcraft/src/args.rs:4-20`).
- Putanje u komandama nisu ograničene, a `~/` se proširuje (`filmcraft/crates/engine/src/export_tools.rs:376-380`).

**Izolovan profil**
- `--data-dir <dir>` ili env `FILMCRAFT_DATA_DIR` (`filmcraft/apps/filmcraft/src/args.rs:16-17`, `:68`; `filmcraft/apps/filmcraft/src/main.rs:14-16`).
- Redosled: flag, env, `portable.txt` pored izvršnog fajla, pa `~/Library/Application Support/FilmCraft` (`filmcraft/apps/filmcraft/src/main.rs:98`, `:151`; `filmcraft/crates/engine/src/autosave.rs:494-509`; `filmcraft/docs/project-files.md:161-166`).
- Folder obuhvata:
  - `preferences.json`, prečice, presete efekata i izvoza (`filmcraft/crates/engine/src/lib.rs:539-547`);
  - `Auto-Save/` za nesačuvane projekte i `Recovery/` žurnal (`filmcraft/docs/project-files.md:127-129`, `:140-143`);
  - `Logs/filmcraft.log` i logove padova (`filmcraft/apps/filmcraft/src/main.rs:20-21`, `:98`, `:115-117`);
  - `workspaces.json` (`filmcraft/crates/ui-egui/src/dock.rs:182-183`) i podrazumevani `Media Cache` (`filmcraft/docs/project-files.md:229`).
- **Samo flag ne pokriva modele za govor i TTS**: `models_dir()` čita env, ne `--data-dir` (`filmcraft/crates/engine/src/transcript.rs:34`; `filmcraft/crates/engine/src/narration.rs:453`). Za potpunu izolaciju koristi se env.
- Auto-save sačuvanog projekta ide u `Auto-Save` pored projekta (`filmcraft/docs/project-files.md:127-128`).
- Oporavak se uključuje i isključuje sa `--recover` i `--no-recover` (`filmcraft/apps/filmcraft/src/args.rs:14-15`).

**Format**
- Jedan JSON objekat po liniji sa string poljem `method`. `id` i `params` su opcioni, prazne linije se preskaču (`filmcraft/docs/control-protocol.md:9-11`; `filmcraft/apps/filmcraft/src/control_server.rs:93-112`).
- Primer (`filmcraft/docs/control-protocol.md:19-22`):
  ```json
  {"id": 1, "method": "engine.execute", "params": {"command": "sequence.addEdit", "params": {"seconds": 3}}}
  {"id": 1, "ok": true, "result": {"cuts": 2}}
  ```
- Greška je `{"id":…,"ok":false,"error":"<tekst>"}`, bez numeričkih kodova (`filmcraft/crates/ui-egui/src/control.rs:60-65`; `filmcraft/docs/agents.md:148`).
- Tekstovi grešaka:
  - iz engine-a: ``unknown command `x` ``, ``command `x` is not available right now: …``, ``invalid parameters for `x`: …``, `no active sequence` (`filmcraft/crates/engine/src/lib.rs:80-94`);
  - nepoznata metoda: ``unknown method `m` `` (`filmcraft/crates/ui-egui/src/control.rs:469`).
- Linija koja nije zahtev (nije JSON, niz je, objekat bez `method`, neispravan UTF-8, HTTP) dobija grešku „… closing the connection“ i **veza se zatvara** (`filmcraft/apps/filmcraft/src/control_server.rs:93-110`, `:141-165`; `filmcraft/docs/control-protocol.md:9-15`).

**Ograničenja veze**
- Najviše 16 istovremenih veza. Sedamnaesta dobija `{"ok":false,"error":"too many control connections"}` bez `id` i zatvara se (`filmcraft/apps/filmcraft/src/control_server.rs:23`, `:42-45`).
- Neaktivne veze se **ne zatvaraju**; nema read timeout-a, a test kaže „Idle connections are accepted in order and held open“ (`filmcraft/apps/filmcraft/src/control_server.rs:71-79`, `:279-280`).
- Rok za odgovor je 60 s, posle čega stiže `{"ok":false,"error":"timeout"}` (`filmcraft/apps/filmcraft/src/control_server.rs:77`). Zahtev je već predat UI niti i može se izvršiti naknadno.
- Linija najviše 4 MiB, duža daje grešku i zatvara vezu (`filmcraft/apps/filmcraft/src/control_server.rs:19-21`, `:131-133`).
- Element kojeg još nema pokušava se ponovo do 3 s (`filmcraft/crates/ui-egui/src/lib.rs:1480`, `:1488-1495`).
- `ui.screenshot` vraća grešku posle 10 s bez prikazanog frejma (`filmcraft/crates/ui-egui/src/lib.rs:236-239`, `:1500-1502`; `filmcraft/docs/control-protocol.md:40`).
- Odgovori stižu redom kojim su zahtevi stigli (`filmcraft/apps/filmcraft/src/control_server.rs:141-160`).

**Metode** (dispečer: `filmcraft/crates/ui-egui/src/control.rs:102-470`; tabela: `filmcraft/docs/control-protocol.md:26-43`)

| metoda | grupa | opis | izvor (`filmcraft/crates/ui-egui/src/control.rs`) |
|---|---|---|---|
| `engine.commands` | čitanje | registar komandi | `:111-114` |
| `ui.menu.list` | čitanje | stablo menija sa omogućenošću | `:115` |
| `ui.inspect` | čitanje | stanje UI-ja (alat, workspace, playback, `dialog`, `input`, selekcija…) | `:116`, `:490-517` |
| `ui.elements {prefix?}` | čitanje | elementi: id, label, rect | `:118-125` |
| `ui.timeline.hit {x,y,modifiers?}`, `ui.timeline.locate {clip,edge?}` | čitanje | hit-test i položaj klipa | `:402-415` |
| `perf.stats` | čitanje | brojači performansi | `:117` |
| `engine.execute`, `ui.menu.invoke` `{command\|id, params}` | izmena | bilo koja engine ili UI komanda | `:103-110` |
| `ui.set {…}` | UI | alat, workspace, mode, tema, timeline, monitori, dijalozi, izvoz, paneli… | `:126-305` |
| `ui.panel.show`, `ui.panel.close {panel}` | UI | paneli | `:306-316` |
| `ui.click`, `ui.move {id\|x,y,button?,count?,modifiers?}` | UI | sintetički pokazivač | `:317-340` |
| `ui.drag {from,to,steps?,modifiers?}` | UI | prevlačenje | `:341-360` |
| `ui.scroll {id\|x,y,dx,dy}` | UI | točkić | `:361-384` |
| `ui.key {key}`, `ui.type {text}` | UI | tastatura | `:385-401` |
| `ui.playback {action: play\|stop\|toggle, speed?}` | UI | reprodukcija | `:416-423` |
| `ui.screenshot {path?,panel?}` | UI | PNG; bez `path` ide u `$TMPDIR/filmcraft-screenshot.png` | `:424-430`, `:545` |
| `ui.resize {width,height}`, `ui.focus {}\|{id}` | UI | veličina prozora, fokus | `:431-462` |
| — | poslovi | posebnih metoda **nema**; preko `engine.execute`: `jobs.list`, `jobs.cancel {job}`, `file.exportMedia {…,wait}`, `export.queue.*` | `filmcraft/crates/engine/src/commands.rs:1292-1299`; `filmcraft/crates/engine/src/export_tools.rs:1082-1097` |
| `app.quit {}` | ostalo | gasi bez pitanja | `:463-468` |

### Komande za dokumente (preko `engine.execute`)

| radnja | ID i glavni parametri | izvor |
|---|---|---|
| otvaranje | `file.open {"path"}` (Cmd+O) → `{path, schemaVersion, migrated, missingMedia}` | `filmcraft/crates/engine/src/commands.rs:1200-1203`, `:3878-3897` |
| novi dokument | `file.newProject {"name"}`; `file.openDemoProject {}`; `file.newProjectFromTemplate {"template":name\|path, "name"?}` (u kodu proverava i `force`) | `filmcraft/crates/engine/src/commands.rs:844-872`; `filmcraft/crates/engine/src/project_tools.rs:94`, `:662-673` |
| nova sekvenca | `file.newSequence {"name","width"=1920,"height"=1080,"fps"=23.976,"sampleRate","video"=3,"audio"=3,…}`; `file.newSequenceFromClip {"items"?}`; `file.newBin {"name","parent"?}` | `filmcraft/crates/engine/src/commands.rs:873-946`; `filmcraft/crates/engine/src/clip_ops.rs:61` |
| uvoz | `file.import {"paths":[…],"bin"?,"imageSequence"?,"replace"?}` (Cmd+I); `file.importImageSequence {"path","bin"?}`; `file.importFromMediaBrowser {"paths"?}`; `file.importAaf {"path"}`; `captions.import {"path","name"?}` | `filmcraft/crates/engine/src/commands.rs:1017-1129`, `:1177`; `filmcraft/crates/engine/src/project_tools.rs:95-123`; `filmcraft/crates/engine/src/captions.rs:491` |
| postavljanje | `timeline.place` (`track`/`audioTrack`) | `filmcraft/docs/agents.md:164-168` |
| izvoz (mediji) | `file.exportMedia {"path","preset"?,"settings"?,"format","range":"entire\|inOut\|workArea\|custom","startSeconds","endSeconds","wait"=false,…}` → `{job, path}`. Formati: `h264`, `hevc`, `prores`, `dnxhr`, `apv`, `mjpeg`, `mxf-op1a`, `mxf-opatom`, `png`, `tiff`, `bmp`, `jpg`, `tga`, `dpx`, `exr`, `gif`, `wav`, `aiff`, `aac` | `filmcraft/crates/engine/src/commands.rs:1283-1291` |
| izvoz (red, brzo) | `export.queue.add {…,"path","start"?,"wait"?}`; `export.queue.start`, `stop`, `cancel`, `retry`, `remove`, `move`, `clear`, `list`; `export.quick {"preset"?,"path"?}` | `filmcraft/crates/engine/src/export_tools.rs:1080-1097` |
| izvoz (frejm) | `file.exportFrame {"path"?,"format":"png\|jpeg\|tiff\|bmp","depth"?,"target"?,"time"?}` | `filmcraft/crates/engine/src/keyboard.rs:798-805` |
| izvoz (interchange) | `file.exportInterchange {"format":"edl\|xml\|fcpxml\|otio\|aaf\|omf","path"}`; `file.exportEdl`, `file.exportFcp7Xml`, `file.exportFcpxml`, `file.exportOtio` `{path}`; `file.exportAaf {path,…}`; `file.exportOmf {path,…}`; `file.exportAle {path}`; `file.exportSelectionProject {path}`; `captions.export {path,format?}`; `markers.exportCsv {path}`; `file.exportGraphicsTemplate`; `file.projectManager {destination,mode,…,overwrite=false}` | `filmcraft/crates/engine/src/commands.rs:1130-1176`, `:2049-2057`; `filmcraft/crates/engine/src/project_tools.rs:124-133`; `filmcraft/crates/engine/src/captions.rs:498-506`; `filmcraft/crates/engine/src/graphic_templates.rs:1154`; `filmcraft/crates/engine/src/project_manager.rs:361` |
| čuvanje | `file.save {"path"?}` (Cmd+S); `file.saveAs {"path"}` (preuzima putanju); `file.saveCopy {"path"}`; `file.saveAll {}`; `file.saveAsTemplate {"name"?,"path"?}` | `filmcraft/crates/engine/src/commands.rs:1178-1189`; `filmcraft/crates/engine/src/clip_ops.rs:81`; `filmcraft/crates/engine/src/project_tools.rs:92` |
| zatvaranje | `file.closeProject {"force"?}`; `file.closeAllProjects {"force"?}`; `file.close {"item"?}` i `sequence.close` zatvaraju **sekvencu** | `filmcraft/crates/engine/src/clip_ops.rs:80`, `:824-839`; `filmcraft/crates/engine/src/project_tools.rs:87-91` |
| gašenje | metoda `app.quit` (bez pitanja); komanda `app.quit` (Cmd+Q, pita ako ima izmena) | `filmcraft/crates/ui-egui/src/control.rs:463-468`; `filmcraft/crates/ui-egui/src/panels/keyboard.rs:132`, `:216-219` |
| oporavak | `file.recoveryList`, `file.recover {"id"?}`, `file.discardRecovery {"id"?,"all"?}`, `file.autoSaveNow` | `filmcraft/crates/engine/src/commands.rs:1204-1234`; `filmcraft/docs/project-files.md:185-195` |

### Rizične radnje

**Gašenje**
- Kontrolna **metoda** `app.quit` gasi bez pitanja. Nesačuvano ostaje u recovery žurnalu sa oznakom `cleanExit` (`filmcraft/crates/ui-egui/src/control.rs:463-468`; `filmcraft/docs/project-files.md:157-159`).
- **Komanda** `app.quit` preko `engine.execute` šalje Close. Kad ima izmena, otvara dijalog Save / Don't Save / Cancel sa id-jevima `quit.save`, `quit.dontSave` i `quit.cancel` (`filmcraft/crates/ui-egui/src/panels/keyboard.rs:216-219`; `filmcraft/crates/ui-egui/src/panels/clip_dialogs.rs:61`, `:110-118`, `:540-560`; `filmcraft/docs/control-protocol.md:41`).

**Zatvaranje bez čuvanja**
- `file.closeProject {"force": true}` i `file.closeAllProjects {"force": true}` odbacuju izmene. Bez `force` vraćaju grešku „the project has unsaved changes…“ (`filmcraft/crates/engine/src/clip_ops.rs:824-827`; `filmcraft/crates/engine/src/project_tools.rs:88`).
- **Bez ikakve provere** projekat zamenjuju `file.open`, `file.newProject`, `file.openDemoProject`, `file.import {"replace": true}` i `file.revert` sa nepraznim parametrima (`filmcraft/crates/engine/src/commands.rs:844-872`, `:1026-1029`, `:1190-1203`). UI proverava izmene samo za revert, closeProject i quit (`filmcraft/crates/ui-egui/src/menus.rs:512`; `filmcraft/crates/ui-egui/src/panels/clip_dialogs.rs:95`, `:112`).
- `file.newProjectFromTemplate` sa izmenama odbija bez `force` (`filmcraft/crates/engine/src/project_tools.rs:671-673`).

**Pisanje preko postojećeg fajla**
- `file.save` i `file.saveAs` upisuju atomski i **ne pitaju** (`filmcraft/crates/engine/src/commands.rs:3814-3845`; `filmcraft/docs/project-files.md:88-99`). Prvo čuvanje preko starije šeme pravi kopiju `<ime> (schema vN backup).fcproj` (`filmcraft/crates/engine/src/commands.rs:3826-3835`).
- `file.exportMedia` nema `overwrite` i ne proverava postoji li fajl (`filmcraft/crates/engine/src/export_tools.rs:393-408`):
  - ekstenzija koja ne odgovara formatu dobija novu (`out.mp4` u APV-u postaje `out.mp4.mov`, `filmcraft/crates/engine/src/export_tools.rs:360-374`);
  - putanja do foldera daje `<folder>/<ime sekvence>.<ext>` (`filmcraft/crates/engine/src/export_tools.rs:396`).
- `file.exportFrame` bez `path` bira slobodno ime `<ime>.StillNNN.<ext>`, a sa `path` prepisuje (`filmcraft/crates/engine/src/keyboard.rs:620-631`).
- Jedini `overwrite` parametri:
  - `file.projectManager`, podrazumevano `false`; inače greška „already exists“ (`filmcraft/crates/engine/src/project_manager.rs:197-198`);
  - `export.presets.save`, podrazumevano `true` (`filmcraft/crates/engine/src/export_tools.rs:1070`).

**Brisanje**
- `media.makeOffline {"deleteFiles": true}` briše medijske fajlove (`filmcraft/crates/engine/src/relink.rs:702-706`; `filmcraft/docs/project-files.md:260-262`).
- Briše i sledeće:
  - `mediaCache.clean {"all"?}` (`filmcraft/crates/engine/src/settings.rs:1562`);
  - `file.discardRecovery` (`filmcraft/crates/engine/src/commands.rs:1205-1225`);
  - otkazan izvoz briše delimični izlaz (`filmcraft/docs/agents.md:120-122`);
  - `presets.delete` (`filmcraft/crates/engine/src/presets.rs:422`) i `export.presets.delete` (`filmcraft/crates/engine/src/export_tools.rs:1075`);
  - `graphics.template.remove` (`filmcraft/crates/engine/src/graphic_templates.rs:1163`) i `lut.remove` (`filmcraft/crates/engine/src/color.rs:59`);
  - `transcript.delete` (`filmcraft/crates/engine/src/transcript.rs:456`) i `prefs.reset` (`filmcraft/crates/engine/src/commands.rs:1271`).

**Plug-in-ovi**
- **Nema**, podešavanja kažu „No plugins are installed“ (`filmcraft/crates/engine/src/settings.rs:1076-1082`; `filmcraft/docs/project-files.md:232`).
- Srodne radnje:
  - `graphics.template.install {"path": ….fcgt}` (`filmcraft/crates/engine/src/graphic_templates.rs:1155-1161`);
  - preuzimanja `transcript.downloadModel` i `tts.downloadVoices` (`filmcraft/crates/engine/src/transcript.rs:460`; `filmcraft/crates/engine/src/narration.rs:531`).

**Ostalo**
- Komande sa praznim parametrima u živoj aplikaciji otvaraju dijaloge (videti Napomene).

### `filmcraft-cli mcp`

**Režimi** (`filmcraft/apps/filmcraft-cli/src/main.rs:466-480`; `filmcraft/docs/agents.md:10-19`)
- Headless je podrazumevan: `mcp`, `mcp --demo` ili `mcp --project p.fcproj`, uz opcioni `--data-dir`, koji u CLI-ju utiče samo na presete izvoza (`filmcraft/apps/filmcraft-cli/src/main.rs:154-157`).
- Bridge: `mcp --bridge 127.0.0.1:<port>`.
- **`--connect` ne postoji**; druge opcije daju grešku upotrebe i izlazni kod 2 (`filmcraft/apps/filmcraft-cli/src/main.rs:467-469`).
- Podrazumevane adrese nema. Adresa mora biti loopback: `127.0.0.1`, `localhost`, `[::1]` ili `::1` (`filmcraft/crates/automation/src/bridge.rs:25-31`). `.mcp.json` koristi `127.0.0.1:9876` (`filmcraft/.mcp.json:3-6`).
- Bridge klijent: rok 5 s za konekciju i 90 s za čitanje, jedan ponovni pokušaj povezivanja (`filmcraft/crates/automation/src/bridge.rs:72-110`).
- Izvoz sa `wait: true` ide kao posao i proverava se svakih 250 ms (`filmcraft/crates/automation/src/bridge.rs:13-14`, `:41-67`).

**Ostale podkomande** (`filmcraft/apps/filmcraft-cli/src/main.rs:63-117`)
- `exec <id> [k=v…|'{json}']`, `run <script.jsonl|->` (sa `--keep-going`), `commands [filter] [--json]`, `describe <id>`, `inspect [project|sequence]`, `import <file>…`.
- `export <out> [--preset|--format|--range|--start --end|--settings|--scale|--quality|--no-audio|--queue|--gpu-rendering]` i `export --list-presets`.
- `render --seconds S --out f.png`, `probe`, `bench-decode`, `help` i `--version`.
- Globalne opcije: `--project`, `--demo`, `--save`, `--save-as`, `--bridge`, `--data-dir`, `--compact`.
- Izlazni kodovi: 0 za uspeh, 1 za neuspelu komandu, 2 za grešku upotrebe.

**Alati** (`filmcraft/crates/automation/src/server.rs:304-549`; `filmcraft/docs/agents.md:57-77`)

| alat | režim | opis | anotacija |
|---|---|---|---|
| `command_list {filter?,enabled_only?}` | oba | sve komande | readOnly |
| `command_run {id,params?}` | oba | pokreće komandu; izvoz sa `wait` šalje napredak i može se otkazati | destructive |
| `command_batch {steps,stop_on_error?}` | oba | više komandi redom | destructive |
| `doc_inspect` | oba | projekat i aktivna sekvenca | readOnly |
| `render_preview`, `render_frame {seconds?,max_side?}` | oba | PNG frejma; uz bridge snimak Program monitora | readOnly |
| `project_inspect`, `sequence_inspect` | oba | stablo projekta, sekvenca | readOnly |
| `media_import {paths,bin?,image_sequence?}` | oba | uvoz (`file.import`) | nije destructive |
| `ui_inspect`, `ui_elements {prefix?}`, `ui_screenshot {panel?,max_side?}` | bridge | stanje UI-ja, elementi, snimak | readOnly |
| `ui_click`, `ui_drag`, `ui_key`, `ui_type` | bridge | sintetički unos | destructive |
| `ui_control {method,params?}` | bridge | bilo koja metoda kanala | destructive |

- Resursi: `filmcraft://document` i `filmcraft://commands` (`filmcraft/crates/automation/src/server.rs:589-591`, `:632-671`).
- Nepoznat argument daje JSON-RPC `-32602`, a linija koja nije JSON `-32700` (`filmcraft/crates/automation/src/server.rs:234`, `:609-616`; `filmcraft/docs/agents.md:93-99`).
- `ui_*` alati u headless režimu vraćaju grešku sa uputstvom (`filmcraft/crates/automation/src/server.rs:294-300`).

### Izdanja

- `filmcraft-<v>-macos-universal.dmg`, `filmcraft-cli-<v>-macos-universal.zip` i `SHA256SUMS.txt` (`filmcraft/docs/releasing.md:26`, `:47`, `:166-167`; `filmcraft/README.md:349-353`; šabloni u `filmcraft/packaging/macos/package.sh:4-5`, `:43-44`).
- Zip sadrži folder `filmcraft-cli-<v>-macos-universal/` sa `filmcraft-cli`, README-om i licencama (`filmcraft/packaging/macos/package.sh:156-163`; `filmcraft/packaging/env.sh:49-55`).
- DMG volumen se zove `FilmCraft`, bez verzije (`filmcraft/packaging/macos/package.sh:142`).
- Druge platforme: `filmcraft-<v>-windows-*.msi` i `-portable.zip`, `filmcraft-<v>-linux-*.{AppImage,deb,rpm,tar.gz,flatpak}` i `filmcraft-web-<v>.zip` (`filmcraft/docs/releasing.md:45-57`).
- `filmcraft/.github/workflows/release.yml:23` samo poziva spoljni `storytold/craft-common-actions/.github/workflows/release.yml@main`. Imena asset-a zato ne mogu da se provere u ovom repou; navedena su po `releasing.md` i `package.sh`.

### Napomene

**Prazni parametri otvaraju dijaloge.** `engine.execute` ide kroz `menus::invoke` (`filmcraft/crates/ui-egui/src/control.rs:103-106`), pa komanda bez parametara pokreće UI tok:
- `file.open`, `file.import`, `file.saveAs`, `file.saveCopy` i `file.save` bez putanje otvaraju **sinhroni nativni dijalog**. On blokira UI nit, a odgovor može da istekne posle 60 s (`filmcraft/crates/ui-egui/src/menus.rs:548-559`; `filmcraft/apps/filmcraft/src/main.rs:206-265`).
- `file.newSequence {}`, `file.revert {}` (uz izmene), `file.recover {}` i `file.closeProject {}` (uz izmene) otvaraju egui dijalog (`filmcraft/crates/ui-egui/src/menus.rs:493`, `:512`, `:529`; `filmcraft/crates/ui-egui/src/panels/clip_dialogs.rs:95-108`).
- `file.exportMedia` bez `path` samo prebacuje u Export mode (`filmcraft/crates/ui-egui/src/menus.rs:438-441`).
- Zato uvek treba slati eksplicitne parametre. Headless (CLI, MCP) dijaloge nema.

**Start**
- Bez projekta se otvara demo ili ono što kaže podešavanje At Startup (`filmcraft/apps/filmcraft/src/main.rs:7-8`, `:160-181`; `filmcraft/apps/filmcraft/src/args.rs:52`). Za čist start koristi se `--empty`.
- Argumenti `.fcproj` idu na `file.open`, a ostali fajlovi na `file.import` (`filmcraft/apps/filmcraft/src/main.rs:160-185`).
- Recovery dijalog na startu može da prekrije UI. Izbegava se sa `--no-recover` ili praznim `FILMCRAFT_DATA_DIR`; otvoreni dijalog se vidi u `ui.inspect` → `dialog` (`filmcraft/apps/filmcraft/src/args.rs:14-15`; `filmcraft/crates/ui-egui/src/control.rs:515`).
- Neuspeo bind ne menja izlazni kod (`filmcraft/apps/filmcraft/src/control_server.rs:27-33`). Spremnost se proverava povezivanjem i pozivom `ui.inspect`.

**Razlike između dokumentacije i koda** (važi kod)
- `ui.menu.invoke` je u dokumentaciji `{command, params}`, a u doc-komentaru `{id}`; kod prihvata oba (`filmcraft/docs/control-protocol.md:28`; `filmcraft/crates/ui-egui/src/control.rs:7`, `:104`).
- `mcp --bridge` sa `--project` ili `--demo` ih **tiho ignoriše**, dok ih ostale podkomande odbijaju (`filmcraft/apps/filmcraft-cli/src/main.rs:148-150`, `:470-471`).
- `file.newProjectFromTemplate` u opisu nema `force`, a proverava ga (`filmcraft/crates/engine/src/project_tools.rs:94`, `:671`).

**Ostalo**
- Headless CLI/MCP ne pokreće auto-save i ne čita `preferences.json` (`filmcraft/apps/filmcraft-cli/src/main.rs:153-165`; `filmcraft/crates/engine/src/lib.rs:536-552`).
- Vreme je u tikovima, 254 016 000 000 po sekundi. Komande primaju i `seconds`, `frame` ili `timecode` (`filmcraft/docs/control-protocol.md:171`).
## Provera

- Repoi su samo čitani alatima koji ne menjaju fajlove (`cat`, `sed -n`, `grep`, `git grep`, `git log`, `git ls-files`). Ni u jednom repou nije pokretan `cargo` ni build, nisu pravljene grane i nije menjan nijedan fajl.
- Instalirane aplikacije u `/Applications` su samo pročitane (`plutil -p … Info.plist`, `ls Contents/MacOS`) i nisu pokretane.
- `git -C ~/Desktop/experiments/<app> status --porcelain` je prazan za svih šest repoa pre i posle izrade dokumenta (vectorcraft, photocraft, lightcraft, designcraft, effectcraft, filmcraft).
