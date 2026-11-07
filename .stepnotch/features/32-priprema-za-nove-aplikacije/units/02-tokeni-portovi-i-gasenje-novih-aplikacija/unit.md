---
schema_version: 1
id: cee2afe5-e39c-440c-9e65-6e129cb606dc
slug: tokeni-portovi-i-gasenje-novih-aplikacija
title: 'Tokeni, portovi, MCP adresa i gašenje novih vrsta aplikacija'
order: 2
status: done
current_iteration: 1
unit_base: de04828c8fca8268658656f09558bdd2b0f76756
git_base: de04828c8fca8268658656f09558bdd2b0f76756
acceptance:
  - >-
    `TokenStyle` pokriva i: auth-first sa tokenom iz env-a (bez fajl-flaga),
    token u svakom zahtjevu pod drugim imenom polja (`key`), i token koji
    aplikacija sama napiše u fajl koji CraftCrew čita (putanja zavisi od porta i
    od `HOME`/profila); `manage.rs`, `control.rs`, `probe.rs` i
    `daemon/src/official.rs` rade za svaki stil
  - >-
    `port_env` je `Option` (aplikacija bez env-a za port dobija samo `--control
    <port>`; `launchctl setenv` i provjera naslijeđenog env-a je preskaču)
  - >-
    MCP: oblik adrese (`127.0.0.1:<port>` ili goli port) i dodatni argumenti po
    aplikaciji su u katalogu; `mcp_args` ih koristi; headless čitanje alata
    (`daemon/src/probe.rs`) može dobiti dodatni flag (npr. `--headless`)
  - >-
    `Quit` ima varijante za komandu sa zadatim id-jem (`engine.execute {command:
    <id>}`), za `ui.menu.invoke {id}` i za metodu drugog imena; postojeće
    ponašanje osam aplikacija je nepromijenjeno
  - >-
    Katalog može dati dodatne env varijable pri pokretanju (npr. isključena
    provjera ažuriranja); `fake-craft` podržava sve nove stilove tokena i
    testovi ih pokrivaju (spajanje, odbijen token, nema tokena)
  - '`cargo xtask ci` prolazi'
priority: high
tags:
  - apps
  - control-channel
estimate: null
depends_on: []
checks:
  - cargo xtask ci
---

## Context
Nove aplikacije (činjenice u `.stepnotch/research/<app>/facts.md` § 2) ne staju u današnje enume:
- **GridCraft**: auth-first (`auth {token}` prvi red), token **samo** iz `GRIDCRAFT_CONTROL_TOKEN` (ili
  `--control-token`); nema `--control-token-file` — taj flag bi otvorio kao radnu svesku. Odbijanje bez `id`.
- **TextureCraft**: auth-first u 10 s, token iz `TEXTURECRAFT_CONTROL_TOKEN`; **nema env-a za port** (samo `--control`).
- **MaterialCraft**: auth-first, `MATERIALCRAFT_CONTROL_TOKEN`; nema env-a za port; `mcp --bridge` prima
  **samo goli port**.
- **CADCraft**: token u svakom zahtjevu (`"token"`), ali ga **aplikacija pravi** i piše u
  `$XDG_RUNTIME_DIR/cadcraft-control-<port>.token`, inače `$HOME/.cache/cadcraft-control-<port>.token`;
  nijedan env ga ne zadaje; `mcp --connect` traži `HOST:PORT` i token čita iz istog fajla;
  gašenje koje pita: `engine.execute {"command":"ui.quit"}` (metoda `app.quit` ne pita).
- **WordCraft**: aplikacija pravi ključ i piše ga u `<WORDCRAFT_PROFILE_DIR ili ~/Library/Application
  Support/WordCraft>/control-key.local-<port>`; šalje se kao top-level `"key"` u svakom zahtjevu (ili
  `{"method":"auth","key":…}`); `wordcraft-cli mcp --connect 127.0.0.1:<port>` (host obavezan) čita isti fajl
  (mora imati isti `WORDCRAFT_PROFILE_DIR`); `app.quit` **odbija** dok ima nesačuvanih (`force` briše) → ponaša
  se kao `MethodIfClean`.
- **SolidCraft**: token u svakom zahtjevu, `SOLIDCRAFT_CONTROL_TOKEN` (≥ 32 znaka) — kao FilmCraft
  (`EveryRequest`); `mcp --connect` traži `HOST:PORT`; headless `mcp` mora dobiti `--headless`, inače se sam
  spoji na pokrenutu aplikaciju; pri pokretanju korisno `SOLIDCRAFT_UPDATE_CHECK=0`, `SOLIDCRAFT_MANAGED_BY=CraftCrew`.
- **TextureCraft/MaterialCraft**: nema metode `app.quit`; gašenje koje pita je `ui.menu.invoke {"id":"ui.quit"}`.
- **PdfCraft**: poseban slučaj (kontrolni *fajl*, JSON-RPC) — unit 4 ovog featurea, ne ovdje.
- Više aplikacija nepoznat argument otvara kao fajl (DeckCraft, GridCraft, WordCraft, SolidCraft) ili izlazi sa
  kodom 2 (CADCraft, TextureCraft, MaterialCraft): CraftCrew smije da im da samo flagove koje razumiju, i
  `--control` uvijek kao dva argumenta (`--control 7984`, nikad `--control=`).

## What to do
1. `crates/craft/src/catalog.rs`: proširiti `TokenStyle` (npr. `AuthFirst { file_flag: bool }` ili nove
   varijante `AuthFirstEnv`, `AppFile { field, path }`), polje imena (`"token"`/`"key"`), `port_env:
   Option<&str>`, `mcp_addr` (HostPort/Port), `mcp_headless_args: &[&str]`, `launch_env: &[(&str, &str)]`,
   `Quit::Command(&'static str)`, `Quit::Menu(&'static str)`, `Quit::Method(&'static str)` — dizajn po izboru, ali
   jedan jasan opis po aplikaciji u katalogu. Za app-file token dodati funkciju koja za dati port i env (HOME,
   XDG_RUNTIME_DIR, profil) vraća putanju fajla; CraftCrew čita token iz fajla nakon što kanal počne da odgovara
   (`wait_for_channel` u `manage.rs`), i ponovo ako je aplikacija restartovana.
2. `crates/craft/src/manage.rs` (pokretanje oko 180–240, gašenje oko 300, env oko 480–505), `control.rs`
   (`connect`/`exchange` oko 214–260), `crates/craft/src/probe.rs`, `crates/daemon/src/official.rs`
   (`mcp_args`, `mcp_envs`), `crates/daemon/src/probe.rs` (headless env/args), status/skeniranje gdje se
   čita `port_env` (`launchctl setenv`, `docs/APPS.md` › The channel when an app is opened from the Dock).
3. `crates/testkit/src/fake_craft/`: opcije za nove stilove (auth sa env tokenom, `key` polje, token koji
   fake piše u fajl za port, odbijanje bez `id`), da se gornje grane testiraju.
4. `docs/APPS.md` › Common protocol / How CraftCrew launches and quits apps: kratko opisati nove varijante (bez
   imena novih aplikacija ako ih još nema u katalogu, ili sa „used by …“).

## Details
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
- Postojećih osam aplikacija mora raditi tačno kao do sada (postojeći testovi `manage`, `control`, `official`).
- Token iz fajla aplikacije: nikad ga ne logovati; čitati sa `std::fs::read_to_string` i `trim`.

## Out of scope
Dijalekt `command.run` (unit 3), PdfCraft (unit 4), unosi novih aplikacija (featurei 33–34).
