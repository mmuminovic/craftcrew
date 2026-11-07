---
schema_version: 1
id: 5f3bc957-f045-4bc3-a03f-6f5848b8713f
slug: solidcraft
title: SolidCraft u CraftCrew-u
order: 2
status: done
current_iteration: 1
unit_base: 2b6522bdbb554f398226e12d55357762031356fe
git_base: 2b6522bdbb554f398226e12d55357762031356fe
acceptance:
  - >-
    `CraftApp::SolidCraft` (`solidcraft`, „SolidCraft“, grupa ThreeD) u proto i
    svuda gdje se aplikacije nabrajaju (UI slova i boja, demo, CLI pomoć,
    CraftCrew MCP `APPS`, tekst huba, šablon konfiguracije, recepti i
    `recipes/schema.json`)
  - >-
    Katalog: vrijednosti iz „Details“ ovog unita (provjerene u
    `.stepnotch/research/solidcraft/facts.md` § 2), uključujući port, token, MCP
    i gašenje; `docs/APPS.md` › Summary table i ostale tabele imaju red za
    SolidCraft
  - >-
    Adapter za prenos bez AI-ja (novi dokument, otvaranje, izvoz, uvoz/umetanje,
    sačuvaj kao) sa komandama iz „Details“; test protiv `fake-craft`; komanda
    koje nema u instaliranoj verziji daje `Plan::Unsupported`, ne grešku
  - >-
    Rizične komande SolidCraft-a (gašenje, zatvaranje bez čuvanja, pisanje preko
    fajla, brisanje, kod/makroi, sve što izlazi van računara) su u
    `capabilities.rs` i u `docs/APPS.md` › Risky actions; testovi `kind()`
  - >-
    Fixture-i: `crates/testkit/fixtures/craft/solidcraft/commands.json` (iz
    stvarnog spiska 0.30.1), headless lista, release
    `crates/testkit/fixtures/releases/solidcraft.json`; `fake-craft` glumi
    SolidCraft uključujući njegov token/dijalekt
  - >-
    `docs/APPS.md` poglavlje `## SolidCraft` sa izvorima; README, GUIDE i
    ARCHITECTURE nabrajaju SolidCraft
  - '`cargo xtask ci` prolazi'
priority: normal
tags:
  - apps
  - solidcraft
  - community
estimate: null
depends_on: []
checks:
  - cargo xtask ci
---

## Context
SolidCraft 0.30.1 (parametarski 3D CAD, Tangency Labs) postaje aplikacija CraftCrew-a, isto kao SoundCraft (commitovi „SoundCraft kao osma aplikacija“ `2316cc5` i
„prenos bez AI-ja i rizične komande“ `b8aa53e` — `git show --stat` kao vodič kroz sva mjesta). Sve činjenice, sa izvorima
`solidcraft/<path>@v0.30.1:<line>`, su u `.stepnotch/research/solidcraft/facts.md`; sirovi spisak komandi u
`.stepnotch/research/solidcraft/commands.json`, MCP alati u `.stepnotch/research/solidcraft/tools.json`. Mehanizmi za tokene, portove,
dijalekt i headless rad su iz featurea 32 — ovdje se samo koriste.

## What to do
1. `crates/proto/src/lib.rs`: varijanta `CraftApp::SolidCraft` (`"solidcraft"`, `display_name` „SolidCraft“, `group()` → ThreeD); test round-trip.
2. `crates/craft/src/catalog.rs`: unos (vrijednosti ispod; niz `CATALOG` raste), `owner: "tangency-labs"`.
3. `crates/craft/src/adapters.rs`: adapter (tabela u doc komentaru na vrhu fajla dobija red), `METHODS`, `export_formats`;
   `crates/craft/tests/adapters.rs` red po red protiv `fake-craft`.
4. `crates/craft/src/capabilities.rs`: rizične komande (lista `SOLIDCRAFT`, tabela u `docs/APPS.md` › Risky actions),
   `headless_list` (MCP tool `list_commands` ili `solidcraft-cli commands` (provjeriti JSON), 570 komandi; headless MCP mora dobiti `--headless`); test `kind(...)` za bar 4 rizične i 1 običnu komandu.
5. Testkit: `crates/testkit/fixtures/craft/solidcraft/commands.json` — skraćen ali stvaran spisak iz
   `.stepnotch/research/solidcraft/commands.json` (sve komande koje adapter i testovi koriste + reprezentativan uzorak,
   ~60–150), red u `crates/testkit/fixtures/craft/README.md`, podrazumijevana verzija 0.30.1 u `fake_craft/mod.rs`,
   headless fixture (`craftcrew_testkit::fixture_headless_commands`) i release fixture
   `crates/testkit/fixtures/releases/solidcraft.json` iz stvarnog odgovora
   `https://api.github.com/repos/tangency-labs/solidcraft/releases/latest` (skraćen kao ostali), red u `crates/testkit/src/releases.rs`.
6. Sva mjesta koja nabrajaju aplikacije (vodič: `git grep -n -i soundcraft -- crates apps recipes docs README.md`): UI slova
   (`crates/ui-egui/src/apps_screen.rs::mark`, `kit.rs::app_letters`) i boja (`theme.rs`), demo (`demo.rs`), CraftCrew MCP
   `APPS` (`apps/craftcrew/src/mcp_control.rs`), tekst huba (`crates/core/src/hub.rs`), šablon konfiguracije
   (`crates/core/src/config.rs`), recepti (`crates/recipes/src/model.rs`) i `cargo xtask recipe-schema` →
   `recipes/schema.json`, policy (`crates/core/src/policy.rs`), probe (`crates/daemon/src/probe.rs`), `official.rs`.
7. `docs/APPS.md`: poglavlje `## SolidCraft` (oblik kao SoundCraft/FigCraft: uvod, Package, Control channel, Document commands,
   Risky actions, `solidcraft-cli mcp`, Releases, Notes — sa izvorima iz `.stepnotch/research/solidcraft/facts.md`), redovi u
   Summary table, Packages and releases, Connection limits, Risky actions, How the permission policy…, Fonts (kratko,
   § 8 fact sheeta); `README.md`, `docs/GUIDE.md`, `docs/ARCHITECTURE.md` (spisak aplikacija).
8. Headless provjera: preuzeti `solidcraft-cli` zip iz izdanja 0.30.1 u privremeni folder, pokrenuti `--help` i headless listu
   (`MCP tool `list_commands` ili `solidcraft-cli commands` (provjeriti JSON), 570 komandi; headless MCP mora dobiti `--headless``) sa `HOME` i profilom u privremenom folderu, i uporediti sa fixture-om; u izvještaj upisati broj komandi.

## Details
**Katalog** (provjeriti protiv fact sheeta prije pisanja):
- **Aplikacija zajednice**: `owner: "tangency-labs"` (izdanja `api.github.com/repos/tangency-labs/solidcraft/releases/latest`;
  stabilna izdanja su `v0.30.1` bez prefiksa, `v0.40.0-rc.*` su prerelease i preskaču se); bundle `SolidCraft.app`, bundle id
  **`io.tangencylabs.solidcraft`** (raniji `ai.storyteller.solidcraft`, `ai.storyteller.solvecraft` — discover ih smije prihvatiti
  kao isti program uz upozorenje), izvršni `SolidCraft`, CLI `solidcraft-cli` **u `.app`-u** (`Contents/MacOS/solidcraft-cli`) i u
  zasebnom zipu `solidcraft-cli-<v>-macos-universal.zip` — CraftCrew treba da nađe i onaj u paketu (scan.cli). Potpisuje drugi tim
  (`G5QA5U5X2S`, Brennen Herbruck) — ako CraftCrew provjerava tim potpisa, dozvoliti ga za ovu aplikaciju.
- `--control PORT` / `SOLIDCRAFT_CONTROL_PORT`; port CraftCrew-a **7989** (bez flaga aplikacija ionako otvara 27878–27893).
- Token: `EveryRequest`, `SOLIDCRAFT_CONTROL_TOKEN` (≥ 32 znaka), za aplikaciju i CLI; odbijanje bez `id`; 5 s do tokena.
- Pri pokretanju: `SOLIDCRAFT_UPDATE_CHECK=0`, `SOLIDCRAFT_MANAGED_BY=CraftCrew`; profil `SOLIDCRAFT_SETTINGS_DIR` (mora biti
  apsolutna putanja), uz `SOLIDCRAFT_RECOVERY_DIR`, `SOLIDCRAFT_CONTROL_DIR` za headless probe.
- MCP `--connect 127.0.0.1:<port>`; headless `mcp --headless` (inače se sam spoji); `Quit::Method` (`app.quit` pita; `force` ne);
  jobs false (dugi zahtjevi: `control.pending`); screenshot_focus false; closes_idle false.
- Upozorenje u Notes: macOS aplikacija pravi symlink `solidcraft-cli` u `/opt/homebrew/bin` ili `/usr/local/bin` ako je folder
  upisiv, i bez `--control` dopisuje se u korisnikove AI klijent konfiguracije — CraftCrew je uvijek pokreće sa `--control`.

**Prenos bez AI-ja:**
- novi `file.new` (zamjenjuje otvoren tab — § 5), otvori `file.open {path}` (`.sc`, STEP…), izvoz `file.export*` (STL, 3MF, OBJ,
  STEP, DXF; slika: `render.*` ili `snapshot`), uvoz/umetanje iz § 5 (STEP/mesh), sačuvaj kao `file.save_as {path}` (`.sc`, pravi `.bak`);
  **nema PDF/SVG izvoza**.

**Rizične komande:**
- pisanje preko fajla: `file.export*`, `file.save_as` (tiho); `render.export`/`library.export` traže `overwrite`;
- **van računara**: `file.open_in_easyprint` (šalje model na Printables), `file.send_to_slicer` (pokreće drugi program),
  `ui.agent_chat` (agenti/API) — uvijek odobrenje;
- gašenje `app.quit {force:true}`; zatvaranje bez čuvanja iz § 6; plug-inovi `plugins/` i skripte iz § 6.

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
