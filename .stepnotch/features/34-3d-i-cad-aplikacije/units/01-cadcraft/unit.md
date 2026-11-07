---
schema_version: 1
id: 0ae6476d-7394-47e9-b6f5-3692335053c9
slug: cadcraft
title: CADCraft u CraftCrew-u
order: 1
status: done
current_iteration: 1
unit_base: 49a03c88549b5c079b2f4e550a674b88e41e8911
git_base: 49a03c88549b5c079b2f4e550a674b88e41e8911
acceptance:
  - >-
    `CraftApp::CADCraft` (`cadcraft`, „CADCraft“, grupa ThreeD) u proto i svuda
    gdje se aplikacije nabrajaju (UI slova i boja, demo, CLI pomoć, CraftCrew
    MCP `APPS`, tekst huba, šablon konfiguracije, recepti i
    `recipes/schema.json`)
  - >-
    Katalog: vrijednosti iz „Details“ ovog unita (provjerene u
    `.stepnotch/research/cadcraft/facts.md` § 2), uključujući port, token, MCP i
    gašenje; `docs/APPS.md` › Summary table i ostale tabele imaju red za
    CADCraft
  - >-
    Adapter za prenos bez AI-ja (novi dokument, otvaranje, izvoz, uvoz/umetanje,
    sačuvaj kao) sa komandama iz „Details“; test protiv `fake-craft`; komanda
    koje nema u instaliranoj verziji daje `Plan::Unsupported`, ne grešku
  - >-
    Rizične komande CADCraft-a (gašenje, zatvaranje bez čuvanja, pisanje preko
    fajla, brisanje, kod/makroi, sve što izlazi van računara) su u
    `capabilities.rs` i u `docs/APPS.md` › Risky actions; testovi `kind()`
  - >-
    Fixture-i: `crates/testkit/fixtures/craft/cadcraft/commands.json` (iz
    stvarnog spiska 0.18.0), headless lista, release
    `crates/testkit/fixtures/releases/cadcraft.json`; `fake-craft` glumi
    CADCraft uključujući njegov token/dijalekt
  - >-
    `docs/APPS.md` poglavlje `## CADCraft` sa izvorima; README, GUIDE i
    ARCHITECTURE nabrajaju CADCraft
  - '`cargo xtask ci` prolazi'
priority: normal
tags:
  - apps
  - cadcraft
estimate: null
depends_on: []
checks:
  - cargo xtask ci
---

## Context
CADCraft 0.18.0 (2D CAD i tehničko crtanje, klon AutoCAD-a) postaje aplikacija CraftCrew-a, isto kao SoundCraft (commitovi „SoundCraft kao osma aplikacija“ `2316cc5` i
„prenos bez AI-ja i rizične komande“ `b8aa53e` — `git show --stat` kao vodič kroz sva mjesta). Sve činjenice, sa izvorima
`cadcraft/<path>@v0.18.0:<line>`, su u `.stepnotch/research/cadcraft/facts.md`; sirovi spisak komandi u
`.stepnotch/research/cadcraft/commands.json`, MCP alati u `.stepnotch/research/cadcraft/tools.json`. Mehanizmi za tokene, portove,
dijalekt i headless rad su iz featurea 32 — ovdje se samo koriste.

## What to do
1. `crates/proto/src/lib.rs`: varijanta `CraftApp::CADCraft` (`"cadcraft"`, `display_name` „CADCraft“, `group()` → ThreeD); test round-trip.
2. `crates/craft/src/catalog.rs`: unos (vrijednosti ispod; niz `CATALOG` raste), `owner: "storytold"`.
3. `crates/craft/src/adapters.rs`: adapter (tabela u doc komentaru na vrhu fajla dobija red), `METHODS`, `export_formats`;
   `crates/craft/tests/adapters.rs` red po red protiv `fake-craft`.
4. `crates/craft/src/capabilities.rs`: rizične komande (lista `CADCRAFT`, tabela u `docs/APPS.md` › Risky actions),
   `headless_list` (`cadcraft-cli commands` (JSON niz, bez `--json`) = tool `list_commands`, 457 komandi (aplikacija dodaje 59 `ui.*`)); test `kind(...)` za bar 4 rizične i 1 običnu komandu.
5. Testkit: `crates/testkit/fixtures/craft/cadcraft/commands.json` — skraćen ali stvaran spisak iz
   `.stepnotch/research/cadcraft/commands.json` (sve komande koje adapter i testovi koriste + reprezentativan uzorak,
   ~60–150), red u `crates/testkit/fixtures/craft/README.md`, podrazumijevana verzija 0.18.0 u `fake_craft/mod.rs`,
   headless fixture (`craftcrew_testkit::fixture_headless_commands`) i release fixture
   `crates/testkit/fixtures/releases/cadcraft.json` iz stvarnog odgovora
   `https://api.github.com/repos/storytold/cadcraft/releases/latest` (skraćen kao ostali), red u `crates/testkit/src/releases.rs`.
6. Sva mjesta koja nabrajaju aplikacije (vodič: `git grep -n -i soundcraft -- crates apps recipes docs README.md`): UI slova
   (`crates/ui-egui/src/apps_screen.rs::mark`, `kit.rs::app_letters`) i boja (`theme.rs`), demo (`demo.rs`), CraftCrew MCP
   `APPS` (`apps/craftcrew/src/mcp_control.rs`), tekst huba (`crates/core/src/hub.rs`), šablon konfiguracije
   (`crates/core/src/config.rs`), recepti (`crates/recipes/src/model.rs`) i `cargo xtask recipe-schema` →
   `recipes/schema.json`, policy (`crates/core/src/policy.rs`), probe (`crates/daemon/src/probe.rs`), `official.rs`.
7. `docs/APPS.md`: poglavlje `## CADCraft` (oblik kao SoundCraft/FigCraft: uvod, Package, Control channel, Document commands,
   Risky actions, `cadcraft-cli mcp`, Releases, Notes — sa izvorima iz `.stepnotch/research/cadcraft/facts.md`), redovi u
   Summary table, Packages and releases, Connection limits, Risky actions, How the permission policy…, Fonts (kratko,
   § 8 fact sheeta); `README.md`, `docs/GUIDE.md`, `docs/ARCHITECTURE.md` (spisak aplikacija).
8. Headless provjera: preuzeti `cadcraft-cli` zip iz izdanja 0.18.0 u privremeni folder, pokrenuti `--help` i headless listu
   (``cadcraft-cli commands` (JSON niz, bez `--json`) = tool `list_commands`, 457 komandi (aplikacija dodaje 59 `ui.*`)`) sa `HOME` i profilom u privremenom folderu, i uporediti sa fixture-om; u izvještaj upisati broj komandi.

## Details
**Katalog** (provjeriti protiv fact sheeta prije pisanja):
- `CADCraft.app` (**„CAD“ velikim slovima**; `display_name` „CADCraft“, id `cadcraft` — pravilo imena u testu mora da prođe:
  bundle = `{display}.app`, izvršni = display, bundle id `ai.storyteller.cadcraft`), CLI `cadcraft-cli` (zaseban zip).
- `--control PORT` / `CADCRAFT_CONTROL_PORT`; port CraftCrew-a **7983**; nepoznata opcija → exit 2.
- Token: aplikacija ga pravi i piše u `$XDG_RUNTIME_DIR/cadcraft-control-<port>.token`, inače `$HOME/.cache/cadcraft-control-<port>.token`
  (0600); šalje se kao top-level `"token"` u svakom zahtjevu; odbijanje `unauthorized` **sa** `id`, veza se zatvara.
- Bez automation roots (ni headless) — politika CraftCrew-a mora sama da pazi na putanje (`docs/APPS.md` › How the permission
  policy looks at parameters); profil `CADCRAFT_CONFIG_DIR` (prazan = bez autosave i bez provjere ažuriranja; za headless probe
  koristiti prazno ili privremeni folder).
- MCP `--connect 127.0.0.1:<port>` (host obavezan); gašenje koje pita: `engine.execute {"command":"ui.quit"}` (metoda `app.quit`
  baca izmjene); jobs false; screenshot_focus false; closes_idle true (10 min).

**Prenos bez AI-ja:**
- novi: `new {metric:true}` ili kako se komanda tačno zove (§ 5; bez `metric` crtež je u inčima); otvori `open {path}` (DWG/DXF/…);
- izvoz: PDF/SVG/PNG/DXF iz § 5 (render sa `background:"white"`, podrazumijevana pozadina je tamna); **nema JPEG-a**;
- uvoz/umetanje: slika ili blok/xref iz § 5; sačuvaj kao: nativni format iz § 5 (DWG/DXF; DXF čuva `.bak`).

**Rizične komande:**
- gašenje: metoda `app.quit` (ne pita); `close`/`closeall` kroz `engine.execute` bacaju izmjene;
- pisanje preko fajla: svako čuvanje i izvoz (tiho; DXF pravi `.bak`);
- kod: AutoLISP (`docs/autolisp.md`: `(load …)`, `appload`, skripte `.scr`) — rizično (izvršava kod/komande); `plottermanager`/
  `stylesmanager` brisanje (nije provjereno šta briše — označiti rizično); štampa/plot na uređaj; mreža (provjera ažuriranja).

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
