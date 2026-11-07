---
schema_version: 1
id: 8cdca39d-4809-4144-b3df-2745f2afe24e
slug: gridcraft
title: GridCraft u CraftCrew-u
order: 2
status: done
current_iteration: 1
unit_base: 0660a8aecfb08ef7ad098f04fc1f2404310b04ba
git_base: 0660a8aecfb08ef7ad098f04fc1f2404310b04ba
acceptance:
  - >-
    `CraftApp::GridCraft` (`gridcraft`, „GridCraft“, grupa Documents) u proto i
    svuda gdje se aplikacije nabrajaju (UI slova i boja, demo, CLI pomoć,
    CraftCrew MCP `APPS`, tekst huba, šablon konfiguracije, recepti i
    `recipes/schema.json`)
  - >-
    Katalog: vrijednosti iz „Details“ ovog unita (provjerene u
    `.stepnotch/research/gridcraft/facts.md` § 2), uključujući port, token, MCP
    i gašenje; `docs/APPS.md` › Summary table i ostale tabele imaju red za
    GridCraft
  - >-
    Adapter za prenos bez AI-ja (novi dokument, otvaranje, izvoz, uvoz/umetanje,
    sačuvaj kao) sa komandama iz „Details“; test protiv `fake-craft`; komanda
    koje nema u instaliranoj verziji daje `Plan::Unsupported`, ne grešku
  - >-
    Rizične komande GridCraft-a (gašenje, zatvaranje bez čuvanja, pisanje preko
    fajla, brisanje, kod/makroi, sve što izlazi van računara) su u
    `capabilities.rs` i u `docs/APPS.md` › Risky actions; testovi `kind()`
  - >-
    Fixture-i: `crates/testkit/fixtures/craft/gridcraft/commands.json` (iz
    stvarnog spiska 0.17.0), headless lista, release
    `crates/testkit/fixtures/releases/gridcraft.json`; `fake-craft` glumi
    GridCraft uključujući njegov token/dijalekt
  - >-
    `docs/APPS.md` poglavlje `## GridCraft` sa izvorima; README, GUIDE i
    ARCHITECTURE nabrajaju GridCraft
  - '`cargo xtask ci` prolazi'
priority: normal
tags:
  - apps
  - gridcraft
estimate: null
depends_on: []
checks:
  - cargo xtask ci
---

## Context
GridCraft 0.17.0 (tabele, klon Excela) postaje aplikacija CraftCrew-a, isto kao SoundCraft (commitovi „SoundCraft kao osma aplikacija“ `2316cc5` i
„prenos bez AI-ja i rizične komande“ `b8aa53e` — `git show --stat` kao vodič kroz sva mjesta). Sve činjenice, sa izvorima
`gridcraft/<path>@v0.17.0:<line>`, su u `.stepnotch/research/gridcraft/facts.md`; sirovi spisak komandi u
`.stepnotch/research/gridcraft/commands.json`, MCP alati u `.stepnotch/research/gridcraft/tools.json`. Mehanizmi za tokene, portove,
dijalekt i headless rad su iz featurea 32 — ovdje se samo koriste.

## What to do
1. `crates/proto/src/lib.rs`: varijanta `CraftApp::GridCraft` (`"gridcraft"`, `display_name` „GridCraft“, `group()` → Documents); test round-trip.
2. `crates/craft/src/catalog.rs`: unos (vrijednosti ispod; niz `CATALOG` raste), `owner: "storytold"`.
3. `crates/craft/src/adapters.rs`: adapter (tabela u doc komentaru na vrhu fajla dobija red), `METHODS`, `export_formats`;
   `crates/craft/tests/adapters.rs` red po red protiv `fake-craft`.
4. `crates/craft/src/capabilities.rs`: rizične komande (lista `GRIDCRAFT`, tabela u `docs/APPS.md` › Risky actions),
   `headless_list` (tool `list_commands`, 385 komandi); test `kind(...)` za bar 4 rizične i 1 običnu komandu.
5. Testkit: `crates/testkit/fixtures/craft/gridcraft/commands.json` — skraćen ali stvaran spisak iz
   `.stepnotch/research/gridcraft/commands.json` (sve komande koje adapter i testovi koriste + reprezentativan uzorak,
   ~60–150), red u `crates/testkit/fixtures/craft/README.md`, podrazumijevana verzija 0.17.0 u `fake_craft/mod.rs`,
   headless fixture (`craftcrew_testkit::fixture_headless_commands`) i release fixture
   `crates/testkit/fixtures/releases/gridcraft.json` iz stvarnog odgovora
   `https://api.github.com/repos/storytold/gridcraft/releases/latest` (skraćen kao ostali), red u `crates/testkit/src/releases.rs`.
6. Sva mjesta koja nabrajaju aplikacije (vodič: `git grep -n -i soundcraft -- crates apps recipes docs README.md`): UI slova
   (`crates/ui-egui/src/apps_screen.rs::mark`, `kit.rs::app_letters`) i boja (`theme.rs`), demo (`demo.rs`), CraftCrew MCP
   `APPS` (`apps/craftcrew/src/mcp_control.rs`), tekst huba (`crates/core/src/hub.rs`), šablon konfiguracije
   (`crates/core/src/config.rs`), recepti (`crates/recipes/src/model.rs`) i `cargo xtask recipe-schema` →
   `recipes/schema.json`, policy (`crates/core/src/policy.rs`), probe (`crates/daemon/src/probe.rs`), `official.rs`.
7. `docs/APPS.md`: poglavlje `## GridCraft` (oblik kao SoundCraft/FigCraft: uvod, Package, Control channel, Document commands,
   Risky actions, `gridcraft-cli mcp`, Releases, Notes — sa izvorima iz `.stepnotch/research/gridcraft/facts.md`), redovi u
   Summary table, Packages and releases, Connection limits, Risky actions, How the permission policy…, Fonts (kratko,
   § 8 fact sheeta); `README.md`, `docs/GUIDE.md`, `docs/ARCHITECTURE.md` (spisak aplikacija).
8. Headless provjera: preuzeti `gridcraft-cli` zip iz izdanja 0.17.0 u privremeni folder, pokrenuti `--help` i headless listu
   (`tool `list_commands`, 385 komandi`) sa `HOME` i profilom u privremenom folderu, i uporediti sa fixture-om; u izvještaj upisati broj komandi.

## Details
**Katalog** (provjeriti protiv fact sheeta prije pisanja):
- `GridCraft.app`, `ai.storyteller.gridcraft`, izvršni `GridCraft`, CLI `gridcraft-cli` (zaseban zip).
- `--control <port>` / `GRIDCRAFT_CONTROL_PORT`; port CraftCrew-a **7985** (dokumentacija 7979 = VectorCraft).
- Token: auth-first, **samo iz env-a** `GRIDCRAFT_CONTROL_TOKEN` (≥ 16 znakova), za aplikaciju i za `gridcraft-cli mcp`;
  nikad `--control-token-file` (otvorio bi ga kao radnu svesku); odbijanje bez `id`, 10 s za auth.
- Bez automation roots; profil: nema env-a (izolacija preko `HOME`; `GRIDCRAFT_NO_PREFS`); `profile_env` kao placeholder
  `GRIDCRAFT_CONFIG_DIR` po uzoru na FigCraft ili `Option` ako je feature 32 to omogućio.
- MCP `--connect PORT|HOST:PORT` (ponavlja neuspio poziv jednom — spora komanda može da se izvrši dvaput; zapisati u Notes);
  `Quit::MethodIfClean` (`ui.inspect` → `documents[].dirty`); jobs false; screenshot_focus false; closes_idle false.
- Svaki start provjerava ažuriranja preko mreže (nema env-a da se isključi) — Notes.

**Prenos bez AI-ja:**
- novi `file.new`; otvori `file.open {path}` (ili metoda `app.open`);
- izvoz: `file.exportPdf {path, sheets:"all"}`, `file.exportCsv {path}`, `file.exportHtml {path}`, `file.saveAs {path}` za
  `.tsv`/`.json`; **nema PNG/JPEG/SVG izvoza** (ni grafikona) — `export_formats` ih ne nudi;
- uvoz `insert.picture {path, at}` (PNG/JPEG), `data.getData {path}` (CSV/TSV/JSON → tabela na novom listu);
- sačuvaj kao `file.saveAs {path}` sa `.xlsx`.

**Rizične komande:**
- gašenje: metoda `app.quit` (ne pita, nema recovery kopije); zatvaranje: `file.close {force:true}`, `window.close {force:true}`;
- pisanje preko fajla: `file.save {path}`, `file.saveAs`, `file.exportPdf/Csv/Html {path}`, `file.print {path}`, metoda
  `app.save`, `ui.screenshot {path}` (nema `overwrite` nigdje);
- makroi i skripte: `macro.run`, `automate.runScript`, `control.press` i ostalo iz § 6 (sandbox za fajlove); mreža:
  `data.fromWeb`/`webservice` ako postoje u § 6; štampa.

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
