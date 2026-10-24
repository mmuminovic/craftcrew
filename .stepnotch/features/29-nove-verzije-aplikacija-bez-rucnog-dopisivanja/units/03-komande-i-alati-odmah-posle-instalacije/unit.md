---
schema_version: 1
id: 546da535-11fe-43eb-9ab2-169cb267eec9
slug: komande-i-alati-odmah-posle-instalacije
title: >-
  Komande i MCP alati nove verzije odmah posle instalacije (headless, preko
  <app>-cli)
order: 3
status: done
current_iteration: 1
unit_base: c7b621bbeca7cb2875b22e5e2df1b788998b0167
git_base: c7b621bbeca7cb2875b22e5e2df1b788998b0167
acceptance:
  - >-
    Posle uspješnog `install`, `update`, `rollback` i `build` (daemon
    `install::apply`) CraftCrew za novu verziju, ako je još nema u
    `capabilities`, pokrene `<app>-cli` te verzije bez prozora aplikacije i
    sačuva listu komandi i MCP alate (`tools/list`, s klasifikacijom kao u
    `official.rs::classified`) pod tom verzijom
  - >-
    Svaki red u `capabilities` zna odakle mu lista: nova kolona `source`
    (`"app"` = `engine.commands` iz pokrenute aplikacije, `"cli"` = headless iz
    `<app>-cli`), migracija `015_*.sql`; postojeći redovi dobijaju `"app"`
  - >-
    Lista sa `source = "cli"` se pri prvoj konekciji na aplikaciju te verzije
    (`commands::on_connect`, `after_start`) zamjenjuje punim `engine.commands`
    (`source = "app"`), a MCP alati ostaju; lista sa `"app"` se nikad ne
    zamjenjuje headless listom
  - >-
    Povlačenje radi za svih 8 aplikacija; za svaku je u kodu zapisano kojim
    putem (`commands --json`, `commands` koji već daje JSON, ili MCP alat
    `list_commands`/`command_list`) i u kom obliku stiže, a
    `capabilities::parse` čita rezultat kao `CommandInfo` (test s fixture-ima iz
    `crates/testkit/fixtures/craft/` za svaki oblik)
  - >-
    Headless pokretanje ne dira pokrenutu aplikaciju ni korisnikov profil:
    VectorCraft dobija `--headless` (inače se sam spaja na 127.0.0.1:7979), env
    za profil (`*_CONFIG_DIR`, `FILMCRAFT_DATA_DIR`) i `HOME` pokazuju na
    privremeni folder pod `~/.craftcrew/cache/`, a proces se uvijek završi (rok
    npr. 60 s, pa kill)
  - >-
    Neuspjeh povlačenja nikad ne obara instalaciju: `InstallDone.warnings`
    dobija rečenicu („the command list of VectorCraft 0.16.0 was not read: …; it
    is read when the app first runs with its channel“) i log `warn`
  - >-
    Ako je instalacija aplikaciju ponovo pokrenula s kanalom (`done.restarted`),
    CraftCrew napravi kratku provjeru kanala (konekcija, PhotoCraft `auth`,
    `ui.inspect`) i rezultat upiše u `InstallDone` (novo polje, npr.
    `channel_check: Option<String>`) i u audit zapis instalacije; neuspjeh je
    upozorenje, ne greška
  - >-
    Testovi s `fake-craft` / lažnim `<app>-cli` iz `craftcrew-testkit`, sa
    `CRAFTCREW_HOME` i `CRAFTCREW_WORKSPACE` u privremenim folderima; nijedan
    test ne pokreće prave aplikacije ni CLI-je iz `/Applications` ili
    `~/.craftcrew/bin`
  - >-
    `docs/APPS.md` § How CraftCrew knows what each version can do i § How
    CraftCrew forwards the official MCP opisuju novi tok
  - '`cargo xtask ci` i `cargo xtask check-windows` prolaze'
priority: normal
tags:
  - craft
  - capabilities
  - updates
estimate: null
depends_on: []
checks: []
---

## Context
CraftCrew ne drži ručno pisanu listu komandi: čita je iz aplikacije i čuva po (aplikacija,
verzija) u tabeli `capabilities` (`crates/core/src/migrations/001_initial.sql`;
`app, version, commands_json, tools_json, fetched_at`). Danas se lista čita **samo iz pokrenute
aplikacije s kanalom** (`crates/daemon/src/commands.rs`: `on_connect` na svakoj novoj konekciji,
`after_start` posle `apps start|restart`), a MCP alati tek kad hub pokrene `<app>-cli mcp`
(`crates/daemon/src/official.rs`: `known_tools`, `ask_tools`, `put_tools`).

Posljedica: posle ažuriranja 24. 10. 2026. za LightCraft 0.13.0, DesignCraft 0.12.0, EffectCraft
0.16.0, FilmCraft 0.12.0 i SoundCraft 0.12.1 u bazi nema ni liste ni alata dok korisnik ne pokrene
aplikaciju kroz CraftCrew, pa ni „šta je novo“ (jedinica 04) ne može da se pokaže odmah. Feature:
nove verzije bez ručnog dopisivanja — svaka nova verzija treba da bude „poznata“ čim se instalira.

`<app>-cli` iz istog izdanja CraftCrew već instalira uz aplikaciju (`~/.craftcrew/bin/<app>/<version>/`,
`current` symlink; `InstallDone.cli_path`). Ručno je provjereno (24. 10. 2026., instalirane verzije):

| app | headless lista | broj (CLI / app `engine.commands`) |
|---|---|---|
| VectorCraft 0.16.0 | `vectorcraft-cli commands --json` → niz `{id,label,menu,params,shortcut,enabled}` | 802 / 1121 (UI komande fale) |
| PhotoCraft 0.15.1 | `photocraft-cli commands --json` → `{…, disabledReason, needsDocument}` | 935 / 935 |
| LightCraft 0.13.0 | `lightcraft-cli commands --json` → `{…, disabled_reason}` | 371 / ? |
| DesignCraft 0.12.0 | `designcraft-cli commands` (već JSON; `--json` ne postoji, vraća prazan izlaz) | ? |
| EffectCraft 0.16.0 | `effectcraft-cli commands --json` → bez `params` | 731 / ? |
| FilmCraft 0.12.0 | `filmcraft-cli commands --json` → `{…, defaultShortcut, shortcuts}` | 701 / ? |
| FigCraft 0.10.0 | `figcraft-cli commands --json` → `{…, undoable}` | 569 / 569 |
| SoundCraft 0.12.1 | `soundcraft-cli commands` daje samo tekstualnu tabelu (480 redova); MCP alat `list_commands` | ? / 546 (0.11.0) |

Svi CLI-ji imaju i MCP alat `list_commands` ili `command_list`. Headless lista nema komande koje
postoje samo u prozoru (`ui: true`), zato je ona privremena dok se aplikacija ne poveže.

## What to do
1. **Migracija** `crates/core/src/migrations/015_capabilities_source.sql`: kolona `source TEXT NOT
   NULL DEFAULT 'app'`. `Capabilities` u `crates/core/src/repo/capabilities.rs` dobija `source`
   (enum ili `&'static str`), `put_capabilities`/`get_capabilities`/`list_capabilities` ga čuvaju.
2. **Headless povlačenje** u `crates/craft` (npr. `capabilities::fetch_headless(app, cli: &Path,
   scratch: &Path) -> Result<(Value /*commands*/, Vec<Value> /*tools*/), String>`):
   - pokreni `<cli> mcp` sa argumentima iz `official::headless_args` (VectorCraft `--headless`;
     PhotoCraft/EffectCraft/SoundCraft folderi za čitanje/pisanje = `scratch`) — tu funkciju
     premjesti/izloži tako da je i `craft` i `daemon` koriste, bez dupliranja;
   - MCP `initialize` → `notifications/initialized` → `tools/list` → za listu komandi pozovi alat
     `list_commands`/`command_list` ili, gdje je pouzdanije, posebno pokreni `<cli> commands
     [--json]` (zapiši u kodu tabelu „aplikacija → način“ i oblik izlaza);
   - postojeći MCP klijent za službene servere (`OfficialServer`/`process.list_tools()` u
     `official.rs`) koristi ponovo ako ide; ne piši drugi JSON-RPC klijent ako postojeći odgovara;
   - env: `HOME`, `VECTORCRAFT_CONFIG_DIR`, `PHOTOCRAFT_CONFIG_DIR`, `LIGHTCRAFT_CONFIG_DIR`,
     `DESIGNCRAFT_CONFIG_DIR`, `EFFECTCRAFT_CONFIG_DIR`, `SOUNDCRAFT_CONFIG_DIR`,
     `FILMCRAFT_DATA_DIR` → podfolderi `scratch`-a (`~/.craftcrew/cache/headless-probe/<app>-<v>/`,
     obriši posle); FigCraft nema env za profil (`catalog.rs` ga navodi pogrešno kao
     `FIGCRAFT_CONFIG_DIR` — provjeri, ne mijenjaj bez razloga), zato `HOME`;
   - bez API ključeva u env-u (isto čišćenje kao za agente nije potrebno, ali ne prosljeđuj ništa
     ekstra); rok 60 s, pa `kill`; stderr u log.
3. **Parsiranje**: `capabilities::parse(app, raw)` mora čitati sve oblike iz tabele (i tekstualni
   SoundCraft ako se ide tim putem — bolje MCP `list_commands`). Normalizuj u isti oblik kao
   `engine.commands` prije čuvanja, da `diff` i `classify` rade isto.
4. **Uključivanje u instalaciju**: u `crates/daemon/src/install.rs::apply`, posle uspjeha i upisa
   `AppRecord`, za `planned.to_version`: ako `capabilities` nema red → headless povlačenje →
   `put_capabilities(source="cli")` + alati s klasifikacijom (`official::classified`). Ako postoji red
   sa `source="app"`, ne diraj ga; ako postoji sa `"cli"`, dovoljno je ostaviti ga. Greška →
   `done.warnings`. Uradi to izvan `apps_lock` ako je dugo, ili prihvati da instalacija traje
   nekoliko sekundi duže (zapiši odluku).
5. **Zamjena pri prvoj konekciji**: `commands::on_connect` i `after_start` danas preskaču verziju
   koja ima red; neka preskaču samo `source="app"`, a `"cli"` zamijene punim `engine.commands`
   (`store` već čuva postojeće `tools`).
6. **Provjera kanala posle instalacije**: ako `done.restarted`, preko `app_calls::with_client_quietly`
   (ili istog puta kao `after_start`) uradi `ui.inspect` (PhotoCraft prvo `auth` — klijent to radi
   sam). Rezultat (`"ok"` ili tekst greške) u novo polje `InstallDone.channel_check:
   Option<String>` (`crates/proto/src/ipc.rs`, `#[serde(default)]` zbog starih zapisa) i u
   `details.done` audit zapisa. To je ujedno i trenutak kad `after_start` pročita pun
   `engine.commands`.
7. **Prikaz**: CLI (`craftcrew update`/`install`/`rollback` izlaz) i ekran Ažuriranja
   (`crates/ui-egui/src/updates_screen.rs`, `result`) pokazuju upozorenja i rezultat provjere kanala
   jednom rečenicom.
8. **Testovi**: lažni `<app>-cli` (proširi `fake-craft` ili dodaj binarni u `craftcrew-testkit` koji
   odgovara na `mcp` i `commands --json` iz fixture-a); test toka `install::apply` → red sa
   `source="cli"`; test zamjene na `on_connect`; test da neuspjeh CLI-ja daje upozorenje, a
   instalacija uspijeva; test `parse` za svaki oblik.
9. `docs/APPS.md` § How CraftCrew knows what each version can do (novi korak „after install“,
   kolona `source`) i § How CraftCrew forwards the official MCP (alati se znaju i bez pokretanja).

## Details
- Ne pokreći prave aplikacije ni CLI-je u testovima (`AGENTS.md`). Ručno smiješ pokrenuti
  `~/.craftcrew/bin/<app>/current/<app>-cli commands --json` i headless `mcp` (bez prozora) da
  potvrdiš oblike — to ne dira aplikacije; VectorCraft obavezno s `--headless`.
- Lokalni repozitoriji `~/Desktop/experiments/*craft` su stari i samo za čitanje; ne pull-uj ih.
- Bez `unwrap`/`expect`/`panic!` izvan testova; procese ubijaj i na grešci (guard).
- Windows/Linux: `<app>-cli` je u portable paketu (`bin/<app>-cli`, `<app>-cli.exe`); putanja dolazi
  iz istog mjesta kao danas za hub (`official::cli`). `cargo xtask check-windows` mora proći.

## Out of scope
- Poređenje s prethodnom verzijom, obavještenje i odobrenje za nepregledane komande (jedinica 04).
- Otpornost klijenta na zatvaranje neaktivnih konekcija (jedinica 01).
- Izmjena razvrstavanja komandi (jedinice 02 i 04).
