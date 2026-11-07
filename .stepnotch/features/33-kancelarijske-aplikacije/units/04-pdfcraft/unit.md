---
schema_version: 1
id: 076606e3-9e26-40f3-9679-6386046f7289
slug: pdfcraft
title: PdfCraft u CraftCrew-u
order: 4
status: done
current_iteration: 1
unit_base: f3496f0df7cbf13746dc121c44147f6acdcbeef0
git_base: f3496f0df7cbf13746dc121c44147f6acdcbeef0
acceptance:
  - >-
    `CraftApp::PdfCraft` (`pdfcraft`, „PdfCraft“, grupa Documents) u proto i
    svuda gdje se aplikacije nabrajaju (UI slova i boja, demo, CLI pomoć,
    CraftCrew MCP `APPS`, tekst huba, šablon konfiguracije, recepti i
    `recipes/schema.json`)
  - >-
    Katalog: vrijednosti iz „Details“ ovog unita (provjerene u
    `.stepnotch/research/pdfcraft/facts.md` § 2), uključujući port, token, MCP i
    gašenje; `docs/APPS.md` › Summary table i ostale tabele imaju red za
    PdfCraft
  - >-
    Adapter za prenos bez AI-ja (novi dokument, otvaranje, izvoz, uvoz/umetanje,
    sačuvaj kao) sa komandama iz „Details“; test protiv `fake-craft`; komanda
    koje nema u instaliranoj verziji daje `Plan::Unsupported`, ne grešku
  - >-
    Rizične komande PdfCraft-a (gašenje, zatvaranje bez čuvanja, pisanje preko
    fajla, brisanje, kod/makroi, sve što izlazi van računara) su u
    `capabilities.rs` i u `docs/APPS.md` › Risky actions; testovi `kind()`
  - >-
    Fixture-i: `crates/testkit/fixtures/craft/pdfcraft/commands.json` (iz
    stvarnog spiska 0.19.0), headless lista, release
    `crates/testkit/fixtures/releases/pdfcraft.json`; `fake-craft` glumi
    PdfCraft uključujući njegov token/dijalekt
  - >-
    `docs/APPS.md` poglavlje `## PdfCraft` sa izvorima; README, GUIDE i
    ARCHITECTURE nabrajaju PdfCraft
  - '`cargo xtask ci` prolazi'
priority: normal
tags:
  - apps
  - pdfcraft
  - headless
estimate: null
depends_on: []
checks:
  - cargo xtask ci
---

## Context
PdfCraft 0.19.0 (PDF čitač i uređivač, klon Acrobata) postaje aplikacija CraftCrew-a, isto kao SoundCraft (commitovi „SoundCraft kao osma aplikacija“ `2316cc5` i
„prenos bez AI-ja i rizične komande“ `b8aa53e` — `git show --stat` kao vodič kroz sva mjesta). Sve činjenice, sa izvorima
`pdfcraft/<path>@v0.19.0:<line>`, su u `.stepnotch/research/pdfcraft/facts.md`; sirovi spisak komandi u
`.stepnotch/research/pdfcraft/commands.json`, MCP alati u `.stepnotch/research/pdfcraft/tools.json`. Mehanizmi za tokene, portove,
dijalekt i headless rad su iz featurea 32 — ovdje se samo koriste.

## What to do
1. `crates/proto/src/lib.rs`: varijanta `CraftApp::PdfCraft` (`"pdfcraft"`, `display_name` „PdfCraft“, `group()` → Documents); test round-trip.
2. `crates/craft/src/catalog.rs`: unos (vrijednosti ispod; niz `CATALOG` raste), `owner: "storytold"`.
3. `crates/craft/src/adapters.rs`: adapter (tabela u doc komentaru na vrhu fajla dobija red), `METHODS`, `export_formats`;
   `crates/craft/tests/adapters.rs` red po red protiv `fake-craft`.
4. `crates/craft/src/capabilities.rs`: rizične komande (lista `PDFCRAFT`, tabela u `docs/APPS.md` › Risky actions),
   `headless_list` (MCP tool `command_list` (216 komandi, 73 imaju headless alat); `tools/list` daje 195 alata); test `kind(...)` za bar 4 rizične i 1 običnu komandu.
5. Testkit: `crates/testkit/fixtures/craft/pdfcraft/commands.json` — skraćen ali stvaran spisak iz
   `.stepnotch/research/pdfcraft/commands.json` (sve komande koje adapter i testovi koriste + reprezentativan uzorak,
   ~60–150), red u `crates/testkit/fixtures/craft/README.md`, podrazumijevana verzija 0.19.0 u `fake_craft/mod.rs`,
   headless fixture (`craftcrew_testkit::fixture_headless_commands`) i release fixture
   `crates/testkit/fixtures/releases/pdfcraft.json` iz stvarnog odgovora
   `https://api.github.com/repos/storytold/pdfcraft/releases/latest` (skraćen kao ostali), red u `crates/testkit/src/releases.rs`.
6. Sva mjesta koja nabrajaju aplikacije (vodič: `git grep -n -i soundcraft -- crates apps recipes docs README.md`): UI slova
   (`crates/ui-egui/src/apps_screen.rs::mark`, `kit.rs::app_letters`) i boja (`theme.rs`), demo (`demo.rs`), CraftCrew MCP
   `APPS` (`apps/craftcrew/src/mcp_control.rs`), tekst huba (`crates/core/src/hub.rs`), šablon konfiguracije
   (`crates/core/src/config.rs`), recepti (`crates/recipes/src/model.rs`) i `cargo xtask recipe-schema` →
   `recipes/schema.json`, policy (`crates/core/src/policy.rs`), probe (`crates/daemon/src/probe.rs`), `official.rs`.
7. `docs/APPS.md`: poglavlje `## PdfCraft` (oblik kao SoundCraft/FigCraft: uvod, Package, Control channel, Document commands,
   Risky actions, `pdfcraft-cli mcp`, Releases, Notes — sa izvorima iz `.stepnotch/research/pdfcraft/facts.md`), redovi u
   Summary table, Packages and releases, Connection limits, Risky actions, How the permission policy…, Fonts (kratko,
   § 8 fact sheeta); `README.md`, `docs/GUIDE.md`, `docs/ARCHITECTURE.md` (spisak aplikacija).
8. Headless provjera: preuzeti `pdfcraft-cli` zip iz izdanja 0.19.0 u privremeni folder, pokrenuti `--help` i headless listu
   (`MCP tool `command_list` (216 komandi, 73 imaju headless alat); `tools/list` daje 195 alata`) sa `HOME` i profilom u privremenom folderu, i uporediti sa fixture-om; u izvještaj upisati broj komandi.

## Details
**Katalog** (provjeriti protiv fact sheeta prije pisanja):
- `PdfCraft.app`, `ai.storyteller.pdfcraft`, izvršni `PdfCraft`, CLI `pdfcraft-cli` (zaseban zip). Ranije PrintCraft.
- **`work: Headless`** (feature 32 unit 4): agent radi kroz `pdfcraft-cli mcp --automation-read-root … --automation-write-root …`
  po zadatku; desktop kanal (`--control <file>`, JSON-RPC 2.0, samo `ui.*`, port i token u fajlu) CraftCrew ne koristi za
  agente. Polja koja za Headless nemaju smisla (port, token) popuniti neutralno uz komentar; profil: nema env-a (izolacija preko
  `HOME`; `portable.txt` se ne koristi).
- Gašenje desktop prozora nije posao CraftCrew-a (ne pokreće ga); ako je otvoren ručno, prikazati „running without channel“.
- OCR: CLI zip nema OCR modele (`ocr_status` kaže da nije dostupno osim ako `PDFCRAFT_MODELS` pokazuje na modele aplikacije) —
  postaviti `PDFCRAFT_MODELS` na `PdfCraft.app/Contents/Resources/...` ako postoji (provjeriti u fact sheetu § 7/10), inače Notes.

**Prenos bez AI-ja:**
- Plan dobija novi oblik poziva: **alat headless MCP servera** (npr. `Call::Tool { name, args }`), jer PdfCraft nema komande na kanalu;
- novi `doc_create {from:"blank"}`; otvori `doc_open {path}`; izvoz `doc_export_images {doc, folder, format:"png"|"jpeg"|"tiff", dpi}`
  i `doc_export_office {doc, path}` (`.docx`, `.pptx`, `.html`, `.rtf`, `.md`); uvoz `page_insert_file {doc, path, at}` (PDF),
  `page_add_image {doc, page, path, rect?}` (slika), `doc_combine {paths, out}`; sačuvaj kao `doc_save {doc, path}`;
- prenos INTO PdfCraft (npr. DeckCraft → PDF → PdfCraft) = izvoz PDF-a iz izvorne aplikacije u folder zadatka pa `doc_open`;
  prenos FROM PdfCraft = `doc_save`/izvoz u folder zadatka pa otvaranje u odredišnoj aplikaciji.

**Rizične komande:**
- pisanje preko fajla: `doc_save {path}` i svi izvozi (bez `overwrite`; atomično preko cilja) — § 6;
- odbacivanje: `doc_close {discard_changes:true}`; trajno uklanjanje sadržaja: redakcija (`redact_*`), `doc_sanitize`,
  `flatten`, brisanje stranica — zapisati kao rizično (nepovratno u sačuvanom fajlu);
- zaštita/šifrovanje/potpis (`security_*`, `sign_*`): rizično (lozinke, sertifikati); štampa `doc_print`; mreža (ako postoji u § 6);
- tekst: novi tekst samo zapadnoevropski znakovi u Helvetici/Times/Courier (`ć`, `š` ne prolaze) — u `docs/APPS.md` › Fonts i Notes.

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
