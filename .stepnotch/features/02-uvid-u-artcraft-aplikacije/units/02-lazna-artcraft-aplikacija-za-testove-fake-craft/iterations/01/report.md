---
schema_version: 1
iteration: 1
intent: initial
summary: fake-craft u orkestar-testkit (kontrolni kanal po docs/APLIKACIJE.md, auth, ograničenja, JSONL log, mcp podkomanda), spawn_fake_craft, make_fake_app_bundle i fixture-i engine.commands za svih 6 aplikacija; 18 integracionih testova
created_at: 2026-10-12T11:37:04Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Neaktivna veza se u fake-u zatvara posle `FAKE_IDLE_MS` (podrazumevano 30 s) za sve aplikacije, kako unit traži. Prave aplikacije to rade samo kod PhotoCraft-a; ostalih pet neaktivne veze drže otvorene (`docs/APLIKACIJE.md` › Ograničenja veze). Za verno ponašanje tih pet testovi mogu da pošalju `FAKE_IDLE_MS=0`."
  - "PhotoCraft-ov filter komandi (`authorize_desktop_engine_command`, npr. odbijanje `file.open` kroz `engine.execute`) i provera automation roots se ne emuliraju: fake prima `--automation-read-root/--automation-write-root`, ali ih samo prijavljuje u `ui.inspect` → `args`."
  - "`engine.execute` ne proverava parametre po šemi iz fixture-a; samo komande sa `save`/`export`/`render` i `path` stvarno pišu fajl, a `open`/`save`/`new`/`close` menjaju stanje dokumenta."
---

## Šta je urađeno

### Binar `fake-craft` (`crates/testkit/src/fake_craft/`, `src/bin/fake-craft.rs`)

**Pokretanje**
- Komanda je `fake-craft --app <ime> [--control <port>] [--control-token-file <putanja>] [--version <v>] [FAJL…]`.
- Port se uzima i iz `<APP>_CONTROL_PORT`, kao kod pravih aplikacija; flag ima prednost. `0` bira slobodan port.
- Spremnost se javlja istom linijom na stderr kao kod pravih aplikacija: `<app>: control server listening on 127.0.0.1:<port>`.
- Ako je port zauzet, fake ispiše `… failed to bind …` i radi dalje bez kanala; bez porta takođe radi bez kanala.
- `--version V` postavlja verziju. Goli `--version` ispisuje `<app> <v>` kao prava aplikacija.
- Fake prima i flagove za izolaciju koje prave aplikacije koriste (`--library`, `--no-demo`, `--automation-*-root`, …). Nepoznata opcija daje grešku na srpskom i izlazni kod 2.

**Protokol** (`docs/APLIKACIJE.md` › Zajednički protokol)
- JSON linije `{"id","method","params"}` → `{"id","ok","result"|"error"}`.
- Metode: `auth`, `engine.commands` (sa `filter`/`enabledOnly`), `engine.execute` (i aliasi `ui.menu.invoke`/`command`), `ui.inspect`, `ui.screenshot`, `ui.click`/`ui.move`/`ui.key`/`ui.type`/`ui.text` i `app.quit` (odgovori, pa ugasi proces).
- Greške: ``unknown method `x` ``, ``unknown command `x` ``, ``missing `command` ``. Veza posle njih ostaje otvorena.

**Stanje „dokumenta“ u memoriji**
- Čuva listu izvršenih komandi, putanju, `dirty`, UI događaje i broj snimaka; sve se vidi u `ui.inspect`.
- `open*`, `*save*`, `*.new*` i `*close*` menjaju putanju i `dirty`.
- Komande sa `save`/`export`/`render` i `path` stvarno pišu fajl: mali PNG za `.png`, inače tekst.

**`ui.screenshot`**
- Pravi pravi PNG 8×6 kroz sopstveni PNG i base64 enkoder (`src/png.rs`, bez novih zavisnosti).
- Sa `path` piše fajl, a bez njega vraća `{base64, mime, width, height}`.

**Autentikacija**
- Uključena je za PhotoCraft i za svaku aplikaciju kojoj je dat token fajl.
- Fajl se čita, ili se pravi (0600) kao kod PhotoCraft-a.
- Prvi zahtev na svakoj vezi mora biti `auth`; token se prima bez obzira na velika i mala slova. Inače stiže `authentication required` i veza se zatvara.

**Ograničenja po aplikaciji** (`Profile`)
- Najviše 16 veza; kod PhotoCraft-a sedamnaesta dobija `connection limit reached`, kod ostalih `too many control connections`.
- Neaktivna veza se zatvara bez poruke posle `FAKE_IDLE_MS` (podrazumevano 30000, `0` znači nikad).
- Predugačka linija daje grešku i zatvara vezu. Granica je 4 MiB bez novog reda, a kod PhotoCraft-a 1 MiB sa novim redom, kako stoji u dokumentu.
- Neispravna linija (nije JSON, nije objekat, nema `method`, nije UTF-8) daje grešku „…; closing the connection“ bez `id` i zatvara vezu. PhotoCraft na loš JSON odgovara `bad JSON: …` sa `id: null` i ostavlja vezu otvorenu, kao prava aplikacija.

**`FAKE_CRAFT_LOG`**: JSONL sa svakim zahtevom (`{ts_ms, conn, request}`) i svakom neispravnom linijom (`{ts_ms, conn, invalid, error}`).

**`fake-craft mcp --connect <port|host:port> [--app] [--control-token-file]`**
- MCP server na stdio (JSON-RPC 2.0) koji radi kao `<app>-cli mcp --connect`: `initialize`, `ping`, `tools/list` i `tools/call`.
- Četiri alata: `command_list`, `command_run`, `ui_inspect` i `ui_screenshot` (vraća sliku). Svaki poziv ide kroz kontrolni kanal, sa `auth` kad postoji token.
- Greške: `-32700`, `-32601` i `-32602`. Notifikacije ne dobijaju odgovor.

### Pomoćne funkcije (`orkestar_testkit`)
- `fake_craft_bin()` gradi binar `escargot`-om jednom po test procesu (`OnceLock`).
- `spawn_fake_craft(app)`, odnosno `FakeCraftConfig::new(app).version(..).idle_ms(..).token(..).arg(..).spawn()`, vraća ručku `FakeCraft`:
  - `port()` i `addr()`;
  - `token()` i `token_file()`;
  - `dir()` (privremeni folder);
  - `log()`, `requests()` i `executed()` (svi primljeni zahtevi iz JSONL loga);
  - `stderr()`, `wait_exit()` i `kill()`; `Drop` gasi proces.
- `make_fake_app_bundle(dir, app, version)` pravi `<App>.app`:
  - `Contents/Info.plist` sa ključevima pravih paketa: `CFBundleExecutable`, `CFBundleIdentifier` = `ai.storyteller.<app>`, `CFBundleShortVersionString`, …;
  - izvršni `Contents/MacOS/<App>` (0755), koji radi `exec fake-craft --app <app> --version <v> "$@"`.
- `fixture_commands(app)` i `TestkitError` (poruke na srpskom).
- U `orkestar-proto` je dodat `CraftApp::display_name()` („VectorCraft“ …), jer po njemu se zovu paket i izvršni fajl.

### Fixture-i (`crates/testkit/fixtures/craft/<app>/commands.json`)
- Za svaku aplikaciju 10–12 **pravih** komandi. Svaka ima otvaranje ili uvoz i izvoz ili čuvanje.
- Oblik je kao kod pravog `engine.commands`: `{id, label, menu, shortcut, params, enabled}`, a UI komande imaju i `ui: true`.
- Labele, meniji, prečice i šeme parametara izvučeni su iz registara komandi u ArtCraft repoima, uz samo čitanje.
- `fixtures/craft/README.md` daje izvor (`fajl:red`) za svaku komandu. Za dve LightCraft UI komande parametri su preuzeti iz `docs/APLIKACIJE.md`, jer UI tabela nema opis parametara.

## Testovi
- **Unit testovi u lib-u (16):**
  - PNG (struktura, CRC32 i Adler-32 sa poznatim vrednostima, više stored blokova) i base64 (vektori iz RFC 4648);
  - parsiranje argumenata i env-a, profili, fixture-i, tokeni;
  - MCP handshake i greške;
  - `Info.plist` i shell quoting.
- **Integracioni `crates/testkit/tests/fake_craft.rs` (18), kroz pravi binar:**
  - `ui.inspect`, `engine.commands` i `engine.execute`, uključujući greške; svih 6 aplikacija vraća svoj fixture;
  - otvaranje, čuvanje i izvoz pišu fajlove; snimak ekrana je PNG 8×6, a bez `path` dolazi kao base64;
  - PhotoCraft `auth`: bez tokena i sa pogrešnim tokenom veza se zatvara, a token velikim slovima prolazi; token fajl uključuje `auth` i za EffectCraft;
  - neispravne linije zatvaraju vezu; prazne linije se preskaču; PhotoCraft na loš JSON ostaje otvoren;
  - linija od 4 MiB prolazi, a 4 MiB + 1 zatvara vezu; PhotoCraft-ova granica je 1 MiB;
  - neaktivna veza se zatvara, a aktivna ostaje;
  - 16 veza, sedamnaesta se odbija, a posle zatvaranja jedne mesto se oslobađa; PhotoCraft-ova poruka za ograničenje;
  - log i `executed()`;
  - `app.quit` gasi proces;
  - zauzet port ostavlja aplikaciju da radi bez kanala;
  - lažni paket: `Info.plist` pročitan `plist` crate-om, izvršni fajl, `--version` i pokretanje preko `VECTORCRAFT_CONTROL_PORT=0`;
  - `mcp` prosleđuje alate aplikaciji i autentikuje se token fajlom.
- Integracioni testovi su pokrenuti 7 puta zaredom bez greške; posle njih ne ostaje nijedan `fake-craft` proces.
- `cargo xtask ci` prolazi. ArtCraft repoi su samo čitani i `git status` je čist u svih šest.
