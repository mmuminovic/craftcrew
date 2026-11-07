---
schema_version: 1
id: b6187787-763f-47b2-8e41-2629c477e11a
slug: materialcraft
title: MaterialCraft u CraftCrew-u
order: 4
status: done
current_iteration: 2
unit_base: 00baedb98119ef7308911863745428ccc21c92de
git_base: 00baedb98119ef7308911863745428ccc21c92de
acceptance:
  - >-
    `CraftApp::MaterialCraft` (`materialcraft`, „MaterialCraft“, grupa ThreeD) u
    proto i svuda gdje se aplikacije nabrajaju (UI slova i boja, demo, CLI
    pomoć, CraftCrew MCP `APPS`, tekst huba, šablon konfiguracije, recepti i
    `recipes/schema.json`)
  - >-
    Katalog: vrijednosti iz „Details“ ovog unita (provjerene u
    `.stepnotch/research/materialcraft/facts.md` § 2), uključujući port, token,
    MCP i gašenje; `docs/APPS.md` › Summary table i ostale tabele imaju red za
    MaterialCraft
  - >-
    Adapter za prenos bez AI-ja (novi dokument, otvaranje, izvoz, uvoz/umetanje,
    sačuvaj kao) sa komandama iz „Details“; test protiv `fake-craft`; komanda
    koje nema u instaliranoj verziji daje `Plan::Unsupported`, ne grešku
  - >-
    Rizične komande MaterialCraft-a (gašenje, zatvaranje bez čuvanja, pisanje
    preko fajla, brisanje, kod/makroi, sve što izlazi van računara) su u
    `capabilities.rs` i u `docs/APPS.md` › Risky actions; testovi `kind()`
  - >-
    Fixture-i: `crates/testkit/fixtures/craft/materialcraft/commands.json` (iz
    stvarnog spiska 0.2.0), headless lista, release
    `crates/testkit/fixtures/releases/materialcraft.json`; `fake-craft` glumi
    MaterialCraft uključujući njegov token/dijalekt
  - >-
    `docs/APPS.md` poglavlje `## MaterialCraft` sa izvorima; README, GUIDE i
    ARCHITECTURE nabrajaju MaterialCraft
  - '`cargo xtask ci` prolazi'
priority: normal
tags:
  - apps
  - materialcraft
estimate: null
depends_on: []
checks:
  - cargo xtask ci
---

## Context
MaterialCraft 0.2.0 (proceduralni materijali na čvorovima, klon Substance Designera) postaje aplikacija CraftCrew-a, isto kao SoundCraft (commitovi „SoundCraft kao osma aplikacija“ `2316cc5` i
„prenos bez AI-ja i rizične komande“ `b8aa53e` — `git show --stat` kao vodič kroz sva mjesta). Sve činjenice, sa izvorima
`materialcraft/<path>@v0.2.0:<line>`, su u `.stepnotch/research/materialcraft/facts.md`; sirovi spisak komandi u
`.stepnotch/research/materialcraft/commands.json`, MCP alati u `.stepnotch/research/materialcraft/tools.json`. Mehanizmi za tokene, portove,
dijalekt i headless rad su iz featurea 32 — ovdje se samo koriste.

## What to do
1. `crates/proto/src/lib.rs`: varijanta `CraftApp::MaterialCraft` (`"materialcraft"`, `display_name` „MaterialCraft“, `group()` → ThreeD); test round-trip.
2. `crates/craft/src/catalog.rs`: unos (vrijednosti ispod; niz `CATALOG` raste), `owner: "storytold"`.
3. `crates/craft/src/adapters.rs`: adapter (tabela u doc komentaru na vrhu fajla dobija red), `METHODS`, `export_formats`;
   `crates/craft/tests/adapters.rs` red po red protiv `fake-craft`.
4. `crates/craft/src/capabilities.rs`: rizične komande (lista `MATERIALCRAFT`, tabela u `docs/APPS.md` › Risky actions),
   `headless_list` (MCP tool `command_list`, niz od 86 komandi (`materialcraft-cli commands` daje isti JSON, `--json` je greška)); test `kind(...)` za bar 4 rizične i 1 običnu komandu.
5. Testkit: `crates/testkit/fixtures/craft/materialcraft/commands.json` — skraćen ali stvaran spisak iz
   `.stepnotch/research/materialcraft/commands.json` (sve komande koje adapter i testovi koriste + reprezentativan uzorak,
   ~60–150), red u `crates/testkit/fixtures/craft/README.md`, podrazumijevana verzija 0.2.0 u `fake_craft/mod.rs`,
   headless fixture (`craftcrew_testkit::fixture_headless_commands`) i release fixture
   `crates/testkit/fixtures/releases/materialcraft.json` iz stvarnog odgovora
   `https://api.github.com/repos/storytold/materialcraft/releases/latest` (skraćen kao ostali), red u `crates/testkit/src/releases.rs`.
6. Sva mjesta koja nabrajaju aplikacije (vodič: `git grep -n -i soundcraft -- crates apps recipes docs README.md`): UI slova
   (`crates/ui-egui/src/apps_screen.rs::mark`, `kit.rs::app_letters`) i boja (`theme.rs`), demo (`demo.rs`), CraftCrew MCP
   `APPS` (`apps/craftcrew/src/mcp_control.rs`), tekst huba (`crates/core/src/hub.rs`), šablon konfiguracije
   (`crates/core/src/config.rs`), recepti (`crates/recipes/src/model.rs`) i `cargo xtask recipe-schema` →
   `recipes/schema.json`, policy (`crates/core/src/policy.rs`), probe (`crates/daemon/src/probe.rs`), `official.rs`.
7. `docs/APPS.md`: poglavlje `## MaterialCraft` (oblik kao SoundCraft/FigCraft: uvod, Package, Control channel, Document commands,
   Risky actions, `materialcraft-cli mcp`, Releases, Notes — sa izvorima iz `.stepnotch/research/materialcraft/facts.md`), redovi u
   Summary table, Packages and releases, Connection limits, Risky actions, How the permission policy…, Fonts (kratko,
   § 8 fact sheeta); `README.md`, `docs/GUIDE.md`, `docs/ARCHITECTURE.md` (spisak aplikacija).
8. Headless provjera: preuzeti `materialcraft-cli` zip iz izdanja 0.2.0 u privremeni folder, pokrenuti `--help` i headless listu
   (`MCP tool `command_list`, niz od 86 komandi (`materialcraft-cli commands` daje isti JSON, `--json` je greška)`) sa `HOME` i profilom u privremenom folderu, i uporediti sa fixture-om; u izvještaj upisati broj komandi.

## Details
**Katalog** (provjeriti protiv fact sheeta prije pisanja):
- `MaterialCraft.app`, `ai.storyteller.materialcraft`, izvršni `MaterialCraft`, CLI `materialcraft-cli` (zaseban zip).
- **Dijalekt `CommandRun`**; `--control <port>` bez env-a za port (`--control=` odbijen); port CraftCrew-a **7988** (README 7878 = PhotoCraft).
- Token: auth-first, `MATERIALCRAFT_CONTROL_TOKEN`; bez env-a piše `$TMPDIR/materialcraft-control-<port>.token`.
- Bez automation roots na kanalu; profil: nema env-a — `MATERIALCRAFT_NO_PREFS=1` + `HOME` (autosave `~/Documents/MaterialCraft/autosave`;
  „Send to TextureCraft“ piše u `~/Documents/TextureCraft/library`).
- MCP `--bridge <port>` **samo goli port** (`127.0.0.1:<port>` pada); premošćen MCP odbija svaki prenos fajlova; gašenje
  `ui.menu.invoke {"id":"ui.quit"}` (pita); jobs false; screenshot bez parametara; closes_idle true (600 s).

**Prenos bez AI-ja:**
- novi `file.newPackage` + `file.new {template:"pbr"}`; otvori `file.open {path}`; izvoz `file.export {dir, format}` (folder mapa:
  PNG/…); uvoz `file.importBitmap {path}`; sačuvaj kao `file.saveAs {path}` (`.sbs`).

**Rizične komande:**
- pisanje preko fajla: čuvanje i izvozi (tiho); „Send to TextureCraft“ piše van foldera zadatka (u biblioteku TextureCraft-a);
- odbacivanje: otvaranje/novi bez pitanja kroz `command.run`; ostalo iz § 6.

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
