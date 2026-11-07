---
schema_version: 1
id: 52a5b3c8-98a9-4f55-a19f-ad87376431a4
slug: deckcraft
title: DeckCraft u CraftCrew-u
order: 1
status: done
current_iteration: 1
unit_base: fd4d78d68f6030e733f9149a96ea5f67561ad052
git_base: fd4d78d68f6030e733f9149a96ea5f67561ad052
acceptance:
  - >-
    `CraftApp::DeckCraft` (`deckcraft`, „DeckCraft“, grupa Documents) u proto i
    svuda gdje se aplikacije nabrajaju (UI slova i boja, demo, CLI pomoć,
    CraftCrew MCP `APPS`, tekst huba, šablon konfiguracije, recepti i
    `recipes/schema.json`)
  - >-
    Katalog: vrijednosti iz „Details“ ovog unita (provjerene u
    `.stepnotch/research/deckcraft/facts.md` § 2), uključujući port, token, MCP
    i gašenje; `docs/APPS.md` › Summary table i ostale tabele imaju red za
    DeckCraft
  - >-
    Adapter za prenos bez AI-ja (novi dokument, otvaranje, izvoz, uvoz/umetanje,
    sačuvaj kao) sa komandama iz „Details“; test protiv `fake-craft`; komanda
    koje nema u instaliranoj verziji daje `Plan::Unsupported`, ne grešku
  - >-
    Rizične komande DeckCraft-a (gašenje, zatvaranje bez čuvanja, pisanje preko
    fajla, brisanje, kod/makroi, sve što izlazi van računara) su u
    `capabilities.rs` i u `docs/APPS.md` › Risky actions; testovi `kind()`
  - >-
    Fixture-i: `crates/testkit/fixtures/craft/deckcraft/commands.json` (iz
    stvarnog spiska 0.16.0), headless lista, release
    `crates/testkit/fixtures/releases/deckcraft.json`; `fake-craft` glumi
    DeckCraft uključujući njegov token/dijalekt
  - >-
    `docs/APPS.md` poglavlje `## DeckCraft` sa izvorima; README, GUIDE i
    ARCHITECTURE nabrajaju DeckCraft
  - '`cargo xtask ci` prolazi'
priority: normal
tags:
  - apps
  - deckcraft
estimate: null
depends_on: []
checks:
  - cargo xtask ci
---

## Context
DeckCraft 0.16.0 (prezentacije, klon PowerPointa) postaje aplikacija CraftCrew-a, isto kao SoundCraft (commitovi „SoundCraft kao osma aplikacija“ `2316cc5` i
„prenos bez AI-ja i rizične komande“ `b8aa53e` — `git show --stat` kao vodič kroz sva mjesta). Sve činjenice, sa izvorima
`deckcraft/<path>@v0.16.0:<line>`, su u `.stepnotch/research/deckcraft/facts.md`; sirovi spisak komandi u
`.stepnotch/research/deckcraft/commands.json`, MCP alati u `.stepnotch/research/deckcraft/tools.json`. Mehanizmi za tokene, portove,
dijalekt i headless rad su iz featurea 32 — ovdje se samo koriste.

## What to do
1. `crates/proto/src/lib.rs`: varijanta `CraftApp::DeckCraft` (`"deckcraft"`, `display_name` „DeckCraft“, `group()` → Documents); test round-trip.
2. `crates/craft/src/catalog.rs`: unos (vrijednosti ispod; niz `CATALOG` raste), `owner: "storytold"`.
3. `crates/craft/src/adapters.rs`: adapter (tabela u doc komentaru na vrhu fajla dobija red), `METHODS`, `export_formats`;
   `crates/craft/tests/adapters.rs` red po red protiv `fake-craft`.
4. `crates/craft/src/capabilities.rs`: rizične komande (lista `DECKCRAFT`, tabela u `docs/APPS.md` › Risky actions),
   `headless_list` (tool `list_commands`, niz od 331 komande); test `kind(...)` za bar 4 rizične i 1 običnu komandu.
5. Testkit: `crates/testkit/fixtures/craft/deckcraft/commands.json` — skraćen ali stvaran spisak iz
   `.stepnotch/research/deckcraft/commands.json` (sve komande koje adapter i testovi koriste + reprezentativan uzorak,
   ~60–150), red u `crates/testkit/fixtures/craft/README.md`, podrazumijevana verzija 0.16.0 u `fake_craft/mod.rs`,
   headless fixture (`craftcrew_testkit::fixture_headless_commands`) i release fixture
   `crates/testkit/fixtures/releases/deckcraft.json` iz stvarnog odgovora
   `https://api.github.com/repos/storytold/deckcraft/releases/latest` (skraćen kao ostali), red u `crates/testkit/src/releases.rs`.
6. Sva mjesta koja nabrajaju aplikacije (vodič: `git grep -n -i soundcraft -- crates apps recipes docs README.md`): UI slova
   (`crates/ui-egui/src/apps_screen.rs::mark`, `kit.rs::app_letters`) i boja (`theme.rs`), demo (`demo.rs`), CraftCrew MCP
   `APPS` (`apps/craftcrew/src/mcp_control.rs`), tekst huba (`crates/core/src/hub.rs`), šablon konfiguracije
   (`crates/core/src/config.rs`), recepti (`crates/recipes/src/model.rs`) i `cargo xtask recipe-schema` →
   `recipes/schema.json`, policy (`crates/core/src/policy.rs`), probe (`crates/daemon/src/probe.rs`), `official.rs`.
7. `docs/APPS.md`: poglavlje `## DeckCraft` (oblik kao SoundCraft/FigCraft: uvod, Package, Control channel, Document commands,
   Risky actions, `deckcraft-cli mcp`, Releases, Notes — sa izvorima iz `.stepnotch/research/deckcraft/facts.md`), redovi u
   Summary table, Packages and releases, Connection limits, Risky actions, How the permission policy…, Fonts (kratko,
   § 8 fact sheeta); `README.md`, `docs/GUIDE.md`, `docs/ARCHITECTURE.md` (spisak aplikacija).
8. Headless provjera: preuzeti `deckcraft-cli` zip iz izdanja 0.16.0 u privremeni folder, pokrenuti `--help` i headless listu
   (`tool `list_commands`, niz od 331 komande`) sa `HOME` i profilom u privremenom folderu, i uporediti sa fixture-om; u izvještaj upisati broj komandi.

## Details
**Katalog** (provjeriti protiv fact sheeta prije pisanja):
- `DeckCraft.app`, `ai.storyteller.deckcraft`, izvršni `DeckCraft`, CLI `deckcraft-cli` (zaseban zip).
- `--control PORT` / `DECKCRAFT_CONTROL_PORT`; podrazumijevani port CraftCrew-a **7984** (dokumentacija 7979 = VectorCraft,
  README 7990 = CraftCrew-ov kontrolni port). Port uvijek kao dva argumenta (`--control=` tiho ne pali kanal; nepoznat
  argument otvara kao fajl).
- Bez tokena; bez automation roots na kanalu (samo headless `mcp`); profil: nema env-a — staviti `DECKCRAFT_CONFIG_DIR` kao
  FigCraft (izolacija preko `HOME`), korisni `DECKCRAFT_NO_PREFS`, `DECKCRAFT_NO_RECOVERY`, `DECKCRAFT_NO_AUDIO` za headless.
- MCP `--connect` (PORT ili HOST:PORT); `Quit::Os` (metoda `app.quit` ne pita); jobs false; screenshot_focus false;
  closes_idle true (10 min).

**Prenos bez AI-ja:**
- novi `file.new {size:[w,h]}` (pt; 1920×1080 px → 960×540 pt) + `file.properties {title}`; otvori `file.open {path}`;
- izvoz `file.export {path, format}`: `pdf`, `pptx`, `png`, `jpeg`, `gif`, `outline` (txt), `rtf`, `deckcraft` (slike svih
  slajdova: `all:true` → `<stem>1.png…`);
- uvoz `insert.picture {path}` (PNG, JPEG, GIF, WebP, BMP, TIFF, SVG), `insert.video`/`insert.audio` po ekstenziji,
  `slide.reuse {path}` za `.pptx`/`.deckcraft`;
- sačuvaj kao `file.saveAs {path}` sa `.deckcraft` (NE `.pdf`: `file.save` u `.pdf` prebaci putanju dokumenta na PDF);
- `file.save`/`saveAs` bez `path` otvara sistemski prozor i blokira kanal 60 s — adapter uvijek daje putanju.

**Rizične komande:**
- gašenje: metoda `app.quit` (ne pita); zatvaranje bez čuvanja: `file.close` (ne pita), `file.new`/`file.open` preko izmijenjenog;
- pisanje preko fajla: svaki `file.save*`, `file.export`, `file.saveTemplate` (nema `overwrite`);
- ostalo iz § 6 fact sheeta (preferencije, fontovi `font.add`, makroi/akcije ako postoje, mreža).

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
