---
schema_version: 1
iteration: 1
intent: initial
summary: orkestar-core::policy — decide(mode, app, poziv, razvrstavanje) → Allow / NeedsApproval / Deny sa razlogom, uslovi parametara, provera putanja, batch koraci i režim po aplikaciji
created_at: 2026-10-12T14:28:02Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Klik po koordinatama (ui.click {x,y}) i taster (ui.key) se ne mogu proveriti: to su izmene, pa agent u standard/auto režimu može kliknuti „Don't Save“ u dijalogu. LightCraft dugmad preko ui.clickWidget {id} se proveravaju. Rešenje bi bilo da hub posle ui.inspect zna šta je na tim koordinatama; to je za MCP hub."
  - "Čuvanje bez putanje (file.save u mestu) ostaje rizično, jer se ne zna gde piše. U standard režimu to znači odobrenje za svako čuvanje korisnikovog dokumenta, a u auto odbijanje. Ako je to previše strogo, hub može da pročita putanju dokumenta (document.inspect) i pošalje je politici."
  - "Postojanje fajla se proverava u trenutku odluke (TOCTOU): fajl napravljen između odluke i izvršenja se ne vidi. Za pisanje unutar ~/Orkestar to ne menja ništa."
  - "Policy::decide prima Option<&Classification>: Some iz sačuvanog spiska komandi (capabilities), None kad ga spisak nema. Komanda koje nema u spisku se u read režimu odbija; u ostalim režimima se razvrstava po imenu (orkestar_craft::capabilities::classify). Metoda kontrolnog kanala (nije engine.execute/ui.menu.invoke) bez razvrstavanja uvek se razvrstava po imenu."
  - "„Always for task“ i sam MCP hub su kasniji unit-i: policy ništa ne pamti između poziva."
  - "orkestar-core sada zavisi od orkestar-craft (L2 → L1, dozvoljeno po slojevima) zbog razvrstavanja po imenu (koraci batch-a, nepoznate komande)."
---

## Šta je urađeno

### `orkestar-core::policy`
- `Policy::new(workspace).decide(mode, app, &AppCall { method, params }, Option<&Classification>) -> Decision`. Rezultat je `Allow`, `NeedsApproval { reason }` ili `Deny { reason }`, a razlog je na srpskom, npr. „DesignCraft: `file.saveAs` piše preko postojećeg fajla (/…/Desktop/postoji.svg već postoji van /…/Orkestar)“.
- `AppCall::command()` iz `engine.execute`/`ui.menu.invoke` izvlači `command` i `params`; ostale metode (`ui.inspect`, `app.quit`, `app.save`, `ui.screenshot`, …) se odlučuju po svom imenu.
- `Classification` se pravi iz `CommandInfo` (sačuvan spisak) ili iz `capabilities::Class`.
- Tabela (ARHITEKTURA › Režimi dozvola):
  - read: prolazi samo čitanje; izmene, rizične i nepoznate komande se odbijaju;
  - standard: čitanje i izmene prolaze, rizično traži odobrenje;
  - auto: rizično se odbija;
  - dangerous: sve prolazi, bez provere.
- **Uslovi parametara** (`PARAM_RULES`, iz APLIKACIJE › Rizične radnje). Komanda rizična samo uz parametar bez njega postaje izmena: `file.revert {confirmed}`, FilmCraft `force`/`replace`/`deleteFiles`/`overwrite`, LightCraft `mode:"move"`, PhotoCraft `reset`. PhotoCraft i LightCraft `ui.screenshot`/`ui.render` bez `path` ostaju čitanje. Pozivi koji postaju rizični samo zbog parametara su VectorCraft `ui.dialog.set {field:"discard", value:true}` i LightCraft `ui.clickWidget {id:"button:quitAnyway"}`.
- **Putanje** (`PATH_KEYS`, `OUTPUT_KEYS`, `FOLDER_KEYS`): postojeći fajl van `~/Orkestar` je rizično pisanje preko fajla. Provera radi posle normalizacije `..` i razrešavanja simboličkih linkova (link iz `~/Orkestar` napolje je napolju). Pisanje u `~/Orkestar` ili nov fajl je izmena. Kad su sve putanje proverene i bezopasne, komanda razvrstana kao „pisanje preko fajla“ postaje izmena (snimak ostaje čitanje). Kad se putanja ne može proveriti (nema je, relativna je, `$1.path`), razvrstavanje se ne menja. Izlazni ključevi (`out`, `dest`, …) se proveravaju kod svake komande, a `path` samo kod komandi koje pišu, pa `file.open {path}` ostaje izmena.
- **Batch:** `command.batch {commands:[…]}` i `steps:[…]` se odlučuju korak po korak, važi najstroža odluka. Tako se pokriva i VectorCraft `file.close` u batch-u, koji zatvara bez pitanja.
- **Režim po aplikaciji:** `effective_mode(task, app, &config)` daje režim zadatka za sve aplikacije; bez njega važi `[apps.<app>].default_permission`, pa globalni `default_permission`.
- Odluke se ne keširaju.

### Dokumentacija
- `docs/APLIKACIJE.md` › „Kako politika dozvola gleda parametre“: liste ključeva, uslovi, batch i ograničenje za klik po koordinatama.

## Testovi
- `crates/core/tests/policy.rs` (privremeni `~/Orkestar` i spoljni folder sa postojećim fajlom):
  - tabela od 47 poziva × 4 režima; svaki red ima očekivanje za read/standard/auto/dangerous. Pokriva čitanje, izmene, nepoznate komande, gašenje, zatvaranje bez čuvanja (i preko dijaloga ili dugmeta), pisanje preko fajla (van i unutar `~/Orkestar`, nov fajl, `..`, relativnu putanju, bez putanje, `out`, folder sa `conflict`), brisanje, plug-in-ove i kod, batch;
  - razlozi na srpskom;
  - simbolički link iz radnog prostora napolje;
  - `effective_mode` (zadatak, aplikacija, globalno).
- Unit testovi u `policy.rs`: normalizacija i razrešavanje putanja, koje putanje komanda piše, oba oblika batch-a.
- `cargo xtask ci` prolazi ceo.
