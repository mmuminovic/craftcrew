---
schema_version: 1
id: 2a573fa3-d5a6-401a-b8ee-2e6b88c1de05
slug: wordcraft
title: WordCraft u CraftCrew-u
order: 3
status: done
current_iteration: 1
unit_base: 120cac5d46a8f0b3bce5e4aa26688b05e56bc73f
git_base: 120cac5d46a8f0b3bce5e4aa26688b05e56bc73f
acceptance:
  - >-
    `CraftApp::WordCraft` (`wordcraft`, „WordCraft“, grupa Documents) u proto i
    svuda gdje se aplikacije nabrajaju (UI slova i boja, demo, CLI pomoć,
    CraftCrew MCP `APPS`, tekst huba, šablon konfiguracije, recepti i
    `recipes/schema.json`)
  - >-
    Katalog: vrijednosti iz „Details“ ovog unita (provjerene u
    `.stepnotch/research/wordcraft/facts.md` § 2), uključujući port, token, MCP
    i gašenje; `docs/APPS.md` › Summary table i ostale tabele imaju red za
    WordCraft
  - >-
    Adapter za prenos bez AI-ja (novi dokument, otvaranje, izvoz, uvoz/umetanje,
    sačuvaj kao) sa komandama iz „Details“; test protiv `fake-craft`; komanda
    koje nema u instaliranoj verziji daje `Plan::Unsupported`, ne grešku
  - >-
    Rizične komande WordCraft-a (gašenje, zatvaranje bez čuvanja, pisanje preko
    fajla, brisanje, kod/makroi, sve što izlazi van računara) su u
    `capabilities.rs` i u `docs/APPS.md` › Risky actions; testovi `kind()`
  - >-
    Fixture-i: `crates/testkit/fixtures/craft/wordcraft/commands.json` (iz
    stvarnog spiska 0.16.0), headless lista, release
    `crates/testkit/fixtures/releases/wordcraft.json`; `fake-craft` glumi
    WordCraft uključujući njegov token/dijalekt
  - >-
    `docs/APPS.md` poglavlje `## WordCraft` sa izvorima; README, GUIDE i
    ARCHITECTURE nabrajaju WordCraft
  - '`cargo xtask ci` prolazi'
priority: normal
tags:
  - apps
  - wordcraft
estimate: null
depends_on: []
checks:
  - cargo xtask ci
---

## Context
WordCraft 0.16.0 (tekstualni dokumenti, klon Worda) postaje aplikacija CraftCrew-a, isto kao SoundCraft (commitovi „SoundCraft kao osma aplikacija“ `2316cc5` i
„prenos bez AI-ja i rizične komande“ `b8aa53e` — `git show --stat` kao vodič kroz sva mjesta). Sve činjenice, sa izvorima
`wordcraft/<path>@v0.16.0:<line>`, su u `.stepnotch/research/wordcraft/facts.md`; sirovi spisak komandi u
`.stepnotch/research/wordcraft/commands.json`, MCP alati u `.stepnotch/research/wordcraft/tools.json`. Mehanizmi za tokene, portove,
dijalekt i headless rad su iz featurea 32 — ovdje se samo koriste.

## What to do
1. `crates/proto/src/lib.rs`: varijanta `CraftApp::WordCraft` (`"wordcraft"`, `display_name` „WordCraft“, `group()` → Documents); test round-trip.
2. `crates/craft/src/catalog.rs`: unos (vrijednosti ispod; niz `CATALOG` raste), `owner: "storytold"`.
3. `crates/craft/src/adapters.rs`: adapter (tabela u doc komentaru na vrhu fajla dobija red), `METHODS`, `export_formats`;
   `crates/craft/tests/adapters.rs` red po red protiv `fake-craft`.
4. `crates/craft/src/capabilities.rs`: rizične komande (lista `WORDCRAFT`, tabela u `docs/APPS.md` › Risky actions),
   `headless_list` (`wordcraft-cli commands --json` ili tool `list_commands`, 656 komandi; polje `location` koristi ` › ` kao separator menija); test `kind(...)` za bar 4 rizične i 1 običnu komandu.
5. Testkit: `crates/testkit/fixtures/craft/wordcraft/commands.json` — skraćen ali stvaran spisak iz
   `.stepnotch/research/wordcraft/commands.json` (sve komande koje adapter i testovi koriste + reprezentativan uzorak,
   ~60–150), red u `crates/testkit/fixtures/craft/README.md`, podrazumijevana verzija 0.16.0 u `fake_craft/mod.rs`,
   headless fixture (`craftcrew_testkit::fixture_headless_commands`) i release fixture
   `crates/testkit/fixtures/releases/wordcraft.json` iz stvarnog odgovora
   `https://api.github.com/repos/storytold/wordcraft/releases/latest` (skraćen kao ostali), red u `crates/testkit/src/releases.rs`.
6. Sva mjesta koja nabrajaju aplikacije (vodič: `git grep -n -i soundcraft -- crates apps recipes docs README.md`): UI slova
   (`crates/ui-egui/src/apps_screen.rs::mark`, `kit.rs::app_letters`) i boja (`theme.rs`), demo (`demo.rs`), CraftCrew MCP
   `APPS` (`apps/craftcrew/src/mcp_control.rs`), tekst huba (`crates/core/src/hub.rs`), šablon konfiguracije
   (`crates/core/src/config.rs`), recepti (`crates/recipes/src/model.rs`) i `cargo xtask recipe-schema` →
   `recipes/schema.json`, policy (`crates/core/src/policy.rs`), probe (`crates/daemon/src/probe.rs`), `official.rs`.
7. `docs/APPS.md`: poglavlje `## WordCraft` (oblik kao SoundCraft/FigCraft: uvod, Package, Control channel, Document commands,
   Risky actions, `wordcraft-cli mcp`, Releases, Notes — sa izvorima iz `.stepnotch/research/wordcraft/facts.md`), redovi u
   Summary table, Packages and releases, Connection limits, Risky actions, How the permission policy…, Fonts (kratko,
   § 8 fact sheeta); `README.md`, `docs/GUIDE.md`, `docs/ARCHITECTURE.md` (spisak aplikacija).
8. Headless provjera: preuzeti `wordcraft-cli` zip iz izdanja 0.16.0 u privremeni folder, pokrenuti `--help` i headless listu
   (``wordcraft-cli commands --json` ili tool `list_commands`, 656 komandi; polje `location` koristi ` › ` kao separator menija`) sa `HOME` i profilom u privremenom folderu, i uporediti sa fixture-om; u izvještaj upisati broj komandi.

## Details
**Katalog** (provjeriti protiv fact sheeta prije pisanja):
- `WordCraft.app`, `ai.storyteller.wordcraft`, izvršni `WordCraft`, CLI `wordcraft-cli` (zaseban zip).
- `--control <port>` / `WORDCRAFT_CONTROL_PORT`; port CraftCrew-a **7986** (dokumentacija 7981 = DesignCraft). Loš port → exit 2.
- Ključ: aplikacija ga pravi i piše u `<profil>/control-key.local-<port>` (profil = `WORDCRAFT_PROFILE_DIR`, inače
  `~/Library/Application Support/WordCraft`); top-level `"key"` u svakom zahtjevu; `wordcraft-cli mcp --connect` čita isti fajl
  (isti `WORDCRAFT_PROFILE_DIR` u env-u) ili `WORDCRAFT_CONTROL_KEY`.
- `profile_env` `WORDCRAFT_PROFILE_DIR`; bez automation roots na kanalu; MCP `--connect 127.0.0.1:<port>` (host obavezan);
  `app.quit` odbija dok ima nesačuvanih → `MethodIfClean`/„refuses when dirty“; jobs false; screenshot_focus false;
  closes_idle true (30 s do prvog ovlaštenog zahtjeva). Nepoznat argument = fajl za otvaranje.

**Prenos bez AI-ja:**
- novi `file.new {template:"blank"}`; otvori `file.open {path}` (docx, doc, odt, rtf, html, md, txt…);
- izvoz `file.exportPdf {path}`, `file.exportPng {path, page, scale}`, `file.saveAs {path}` za docx/odt/rtf/html/md/txt
  (kopija kad nije nativni format); nema EPUB/PPTX/XLSX/SVG/JPEG;
- uvoz `insert.picture {path}` (PNG, JPEG, GIF, WebP, BMP, TIFF, WMF, EMF; **bez SVG**), `insert.textFromFile {path}`;
- sačuvaj kao `file.saveAs {path}` sa `.docx`; `file.save` bez putanje na neimenovanom dokumentu otvara dijalog.

**Rizične komande:**
- gašenje `app.quit {force:true}`; zatvaranje `file.close {force:true}`, `file.closeDocument {force:true}`, `ui.saveChanges {answer:"dontSave"}`;
- pisanje preko fajla: `file.save {path}`, `file.saveAs`, `file.exportPdf`, `file.exportPng`, `file.printPdf`, `file.saveTemplate`…;
- brisanje/premještanje: `file.rename {name}` (preimenuje fajl na disku), `font.remove`, `proof.remove…`; `font.add` instalira font;
- mreža: `proof.installPack`, `ui.checkForUpdates`; štampa `ui.printSubmit`; preferencije `file.options`, `file.setAuthor`, … (§ 6).

- Pravila iz `AGENTS.md`: kod ArtCraft aplikacija se ne mijenja; bez API-ja; bez `unwrap`/`expect`/
  `panic!`/`unreachable!` u isporučenom kodu (`?`, `let … else`, `.get()`); `unsafe` zabranjen; sav kod,
  komentari, UI i CLI tekst na engleskom; UI (`craftcrew-ui-egui`) zavisi samo od `craftcrew-proto` i
  `craftcrew-ipc`; `mv`/`cp` su interaktivni aliasi — `/bin/mv -f`, `/bin/cp -f`.
- Testovi ne koriste pretplatu i ne diraju prave aplikacije: `fake-agent`, `fake-craft` iz
  `craftcrew-testkit`, `CRAFTCREW_HOME`/`CRAFTCREW_WORKSPACE` u privremenim folderima. GUI aplikacije iz
  `/Applications` se u ovom unitu **ne pokreću**; smije se pokrenuti samo zvanični `<app>-cli` headless sa
  `HOME` i profilom u privremenom folderu.
- Repoi aplikacija se samo čitaju (plitki klon na tagu izdanja u privremeni folder, npr.
  `git clone --depth 1 --branch v<ver> https://github.com/<owner>/<app>`); nikad `cargo` u njima.
- Na kraju `cargo xtask ci` mora proći (ovaj Mac). Grana `new-artcraft-apps`; commit i push radi
  StepNotch (autoCommit/autoPush).

## Out of scope
Skillovi i recepti (feature 36), grupisanje u UI-ju (feature 35). Druge nove aplikacije (svaka ima svoj unit).
