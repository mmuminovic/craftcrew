---
schema_version: 1
id: 09005727-45e9-4369-a051-a4da76bbae26
slug: texturecraft
title: TextureCraft u CraftCrew-u
order: 3
status: done
current_iteration: 1
unit_base: e113a9cf70e6283827050c5cdf89e485b919a205
git_base: e113a9cf70e6283827050c5cdf89e485b919a205
acceptance:
  - >-
    `CraftApp::TextureCraft` (`texturecraft`, „TextureCraft“, grupa ThreeD) u
    proto i svuda gdje se aplikacije nabrajaju (UI slova i boja, demo, CLI
    pomoć, CraftCrew MCP `APPS`, tekst huba, šablon konfiguracije, recepti i
    `recipes/schema.json`)
  - >-
    Katalog: vrijednosti iz „Details“ ovog unita (provjerene u
    `.stepnotch/research/texturecraft/facts.md` § 2), uključujući port, token,
    MCP i gašenje; `docs/APPS.md` › Summary table i ostale tabele imaju red za
    TextureCraft
  - >-
    Adapter za prenos bez AI-ja (novi dokument, otvaranje, izvoz, uvoz/umetanje,
    sačuvaj kao) sa komandama iz „Details“; test protiv `fake-craft`; komanda
    koje nema u instaliranoj verziji daje `Plan::Unsupported`, ne grešku
  - >-
    Rizične komande TextureCraft-a (gašenje, zatvaranje bez čuvanja, pisanje
    preko fajla, brisanje, kod/makroi, sve što izlazi van računara) su u
    `capabilities.rs` i u `docs/APPS.md` › Risky actions; testovi `kind()`
  - >-
    Fixture-i: `crates/testkit/fixtures/craft/texturecraft/commands.json` (iz
    stvarnog spiska 0.4.0), headless lista, release
    `crates/testkit/fixtures/releases/texturecraft.json`; `fake-craft` glumi
    TextureCraft uključujući njegov token/dijalekt
  - >-
    `docs/APPS.md` poglavlje `## TextureCraft` sa izvorima; README, GUIDE i
    ARCHITECTURE nabrajaju TextureCraft
  - '`cargo xtask ci` prolazi'
priority: normal
tags:
  - apps
  - texturecraft
estimate: null
depends_on: []
checks:
  - cargo xtask ci
---

## Context
TextureCraft 0.4.0 (bojenje tekstura na 3D modelu, klon Substance Paintera) postaje aplikacija CraftCrew-a, isto kao SoundCraft (commitovi „SoundCraft kao osma aplikacija“ `2316cc5` i
„prenos bez AI-ja i rizične komande“ `b8aa53e` — `git show --stat` kao vodič kroz sva mjesta). Sve činjenice, sa izvorima
`texturecraft/<path>@v0.4.0:<line>`, su u `.stepnotch/research/texturecraft/facts.md`; sirovi spisak komandi u
`.stepnotch/research/texturecraft/commands.json`, MCP alati u `.stepnotch/research/texturecraft/tools.json`. Mehanizmi za tokene, portove,
dijalekt i headless rad su iz featurea 32 — ovdje se samo koriste.

## What to do
1. `crates/proto/src/lib.rs`: varijanta `CraftApp::TextureCraft` (`"texturecraft"`, `display_name` „TextureCraft“, `group()` → ThreeD); test round-trip.
2. `crates/craft/src/catalog.rs`: unos (vrijednosti ispod; niz `CATALOG` raste), `owner: "storytold"`.
3. `crates/craft/src/adapters.rs`: adapter (tabela u doc komentaru na vrhu fajla dobija red), `METHODS`, `export_formats`;
   `crates/craft/tests/adapters.rs` red po red protiv `fake-craft`.
4. `crates/craft/src/capabilities.rs`: rizične komande (lista `TEXTURECRAFT`, tabela u `docs/APPS.md` › Risky actions),
   `headless_list` (MCP tool `command_list`, 172 komande `{enabled, id, label, menu:[..], params, shortcut}`); test `kind(...)` za bar 4 rizične i 1 običnu komandu.
5. Testkit: `crates/testkit/fixtures/craft/texturecraft/commands.json` — skraćen ali stvaran spisak iz
   `.stepnotch/research/texturecraft/commands.json` (sve komande koje adapter i testovi koriste + reprezentativan uzorak,
   ~60–150), red u `crates/testkit/fixtures/craft/README.md`, podrazumijevana verzija 0.4.0 u `fake_craft/mod.rs`,
   headless fixture (`craftcrew_testkit::fixture_headless_commands`) i release fixture
   `crates/testkit/fixtures/releases/texturecraft.json` iz stvarnog odgovora
   `https://api.github.com/repos/storytold/texturecraft/releases/latest` (skraćen kao ostali), red u `crates/testkit/src/releases.rs`.
6. Sva mjesta koja nabrajaju aplikacije (vodič: `git grep -n -i soundcraft -- crates apps recipes docs README.md`): UI slova
   (`crates/ui-egui/src/apps_screen.rs::mark`, `kit.rs::app_letters`) i boja (`theme.rs`), demo (`demo.rs`), CraftCrew MCP
   `APPS` (`apps/craftcrew/src/mcp_control.rs`), tekst huba (`crates/core/src/hub.rs`), šablon konfiguracije
   (`crates/core/src/config.rs`), recepti (`crates/recipes/src/model.rs`) i `cargo xtask recipe-schema` →
   `recipes/schema.json`, policy (`crates/core/src/policy.rs`), probe (`crates/daemon/src/probe.rs`), `official.rs`.
7. `docs/APPS.md`: poglavlje `## TextureCraft` (oblik kao SoundCraft/FigCraft: uvod, Package, Control channel, Document commands,
   Risky actions, `texturecraft-cli mcp`, Releases, Notes — sa izvorima iz `.stepnotch/research/texturecraft/facts.md`), redovi u
   Summary table, Packages and releases, Connection limits, Risky actions, How the permission policy…, Fonts (kratko,
   § 8 fact sheeta); `README.md`, `docs/GUIDE.md`, `docs/ARCHITECTURE.md` (spisak aplikacija).
8. Headless provjera: preuzeti `texturecraft-cli` zip iz izdanja 0.4.0 u privremeni folder, pokrenuti `--help` i headless listu
   (`MCP tool `command_list`, 172 komande `{enabled, id, label, menu:[..], params, shortcut}``) sa `HOME` i profilom u privremenom folderu, i uporediti sa fixture-om; u izvještaj upisati broj komandi.

## Details
**Katalog** (provjeriti protiv fact sheeta prije pisanja):
- `TextureCraft.app`, `ai.storyteller.texturecraft`, izvršni `TextureCraft`, CLI `texturecraft-cli` (zaseban zip). Instaliran je
  na ovom Macu (0.4.0) — **ne pokretati**.
- **Dijalekt `CommandRun`** (feature 32 unit 3); `--control <port>` **bez env-a za port** (`port_env: None`); port CraftCrew-a **7987**
  (dokumentacija 7878 = PhotoCraft); nepoznata opcija → exit 2.
- Token: auth-first u 10 s, `TEXTURECRAFT_CONTROL_TOKEN` (aplikacija i CLI); bez env-a piše `$TMPDIR/texturecraft-control-<port>.token`.
- Bez automation roots na kanalu (headless `mcp --read-root/--write-root`); profil: nema env-a — `TEXTURECRAFT_NO_PREFS` + `HOME`
  (podaci u `~/Documents/TextureCraft`).
- MCP `--bridge <port>` (+ `--token`); gašenje: nema `app.quit` — `ui.menu.invoke {"id":"ui.quit"}` (pita); jobs false (bake
  sinhrono, rok 120 s); screenshot bez parametara, samo base64; closes_idle true (10 min).

**Prenos bez AI-ja:**
- novi `project.new` (ili `file.new {mesh}` iz mesh fajla); otvori `file.open {path}` (`.tcraft`);
- izvoz `file.exportTextures {dir, preset, format}` (folder mapa), `file.exportMesh {path, format: glb|usdz|obj|usda|usdc}`;
- uvoz `resource.import {path}` (slike); sačuvaj kao `file.saveAs {path}` (`.tcraft`).

**Rizične komande:**
- pisanje preko fajla: čuvanje i izvozi (tiho);
- odbacivanje: `file.open`, `file.close`, `project.new`, `project.sample` kroz `command.run` (ne pitaju);
- dijalozi kroz `ui.menu.invoke` za otvaranje fajlova blokiraju kanal — samo komande sa putanjom;
- slojevi materijala pokreću `materialcraft-cli` kao poseban proces (§ 6) — označiti.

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
