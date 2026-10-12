---
schema_version: 1
iteration: 1
intent: initial
summary: Ekran Aplikacije po skici — kartice za svih 6 aplikacija u mreži (3 kolone), stanje sa portom, zadatak koji radi sa poslednjim linijama toka, sličica poslednjeg snimka, dugmad Pokreni/Zaustavi/Ponovo pokreni sa kanalom (uz potvrdu)/Instaliraj <verzija> (plan pa potvrda) preko IPC-a; daemon sada šalje Push::App posle start/stop/restart/install; orkestar --demo za pregled preko ui.screenshot
created_at: 2026-10-12T17:55:13Z
criteria_met: [1, 2, 3]
follow_ups:
  - "Tok zadatka na kartici počinje od povezivanja prozora; daemon nema IPC metodu za ranije događaje zadatka. Kad se doda (npr. tasks.events), kartica može da prikaže i ono pre povezivanja."
  - "„Instaliraj <verzija>“ uzima verziju iz keša ažuriranja (doctor → updates). Sa praznim kešom (nov ORKESTAR_HOME) dugme je samo „Instaliraj“; prepare ionako nalazi najnovije izdanje. Ekran Ažuriranja (updates.list --refresh) će puniti keš."
  - "Promene aplikacija koje Orkestar nije napravio (korisnik zatvori ili otvori aplikaciju) prozor vidi preko apps.list na svakih 10 s bez push-a; daemon nema watcher za to."
  - "Pravo pokretanje i instalacija sa instaliranim VectorCraft/PhotoCraft nisu probani iz prozora (pravilo: prave aplikacije samo u smoke-u). Ceo tok je pokriven kittest testom sa lažnim daemon-om i postojećim testovima daemon-a sa lažnim aplikacijama."
  - "Usput: formatiranje linija toka (tool_line) i oznake stanja zadatka preseljeni su iz ork run u orkestar-proto::text (TaskState::label_sr), da CLI i prozor pišu isto."
---

## Šta je urađeno

### Ekran Aplikacije (`crates/ui-egui/src/apps_screen.rs`)
- **Mreža:** 3 kolone na širokom prozoru (2 i 1 na užem). Kartice u redu su iste visine; visina se meri iz prethodnog frame-a, a ostatak se popunjava prostorom ispod sadržaja.
- **Kartica:**
  - oznaka (Vc, Ph, Lt, Ds, Fx, Fm), ime, „verzija · folder“ (npr. „0.9.0 · /Applications“);
  - stanje: „Radi sa kanalom · :7979“, „Otvorena bez kanala“, „Ne radi“, „Nije instalirana“, a za PhotoCraft i „Kanal bez tokena“ ili „Token odbijen“;
  - problem instalacije, ako postoji.
- **Instalirana aplikacija:**
  - sličica poslednjeg snimka popunjava polje (izrez iz sredine), sa putanjom u tooltip-u;
  - zadatak koji radi: bedž agenta u boji Claude/Codex, režim (dangerous crveno), stanje i poslednje 4 linije toka. Alati se prikazuju bez imena aplikacije („→ engine.execute …“), tekst agenta i greške crveno.
- **Neinstalirana aplikacija:** isprekidan okvir, „nije instalirana · port :7980“, napomena o zvaničnom izdanju i dugme „Instaliraj <verzija>“.
- **Dugmad po stanju:**
  - Pokreni (`apps.start`);
  - Zaustavi (`apps.stop`, regularan Quit);
  - Ponovo pokreni sa kanalom: prvo modal sa upozorenjem o nesačuvanim izmenama, tek onda `apps.restart {confirmed: true}`;
  - Instaliraj: `updates.prepare`, zatim modal sa koracima i upozorenjima plana, pa „Potvrdi instalaciju“ (`updates.apply`).
  Dok daemon radi, kartica ima spinner i tekst („Pokrećem…“), a posle zeleni ili crveni rezultat.

### Podaci
- **`state.rs`:** `AppOp` (metoda i parametri, tekst dok traje, poruka po završetku), `Dialog`, tokovi po zadatku (do 40 linija, iz `Push::Event`), `shots` po aplikaciji (iz `AgentEvent::Screenshot`), `busy`, `app_results` i `updates` iz doctor-a.
- **`link.rs`:**
  - `app_op` radi na sopstvenoj vezi sa 15 min timeout-a (prepare preuzima DMG), pa posle akcije ponovo traži `apps.list`;
  - pri povezivanju za svaku aplikaciju traži najnoviji `snimci/NN-<app>.png` u folderu njenog poslednjeg zadatka;
  - kad nema push-eva 10 s, ponovo traži `apps.list`.
- **`thumbs.rs`:** PNG se dekodira (png crate, sve vrste boja) i umanjuje na najviše 640 px u pozadinskoj niti. Rezultat je `egui::Image` iz teksture.
- **Daemon** (`methods.rs`): `push_app` šalje `Push::App` posle `apps.start/stop/restart` i `updates.apply`, i kad ne uspeju. To vidi i prozor kad runner pokrene aplikaciju za zadatak. Test je dopunjen u `apps/ork/tests/apps.rs`.
- **`orkestar-proto::text`:** `tool_line` i `TaskState::label_sr`, zajednički za `ork run` i prozor.

### Pregled (`--demo`)
`orkestar --demo` prikazuje stanje iz skice bez daemon-a: VectorCraft i PhotoCraft rade sa kanalom, Claude standardno i Codex dangerous sa tokom, četiri neinstalirane aplikacije sa verzijama, a snimci su nacrtani u memoriji. Akcije samo javljaju „primer stanja: ništa se ne pokreće“.

## Provera
- **`ui.screenshot`** (`--demo --control 7990`): ekran se poklapa sa skicom.
  - Gornja traka ima bedževe i SKIP PERMISSIONS · 1.
  - Prvi red: kartice VectorCraft i PhotoCraft sa sličicom, agentom, režimom, tokom i dugmetom „Zaustavi“, pa isprekidana LightCraft.
  - Drugi red: DesignCraft, EffectCraft i FilmCraft sa „Instaliraj 0.6.0/0.8.0/0.6.0“.
- **Pregled sa pravim daemon-om:** privremeni dom, ništa kliknuto. Pravi VectorCraft 0.9.0 i PhotoCraft 0.7.0 imaju „Ne radi“ i „Pokreni“, a ostale „Instaliraj“.
- **Usput ispravljeno:**
  - negativna visina (egui panic u debug-u na prvom frame-u);
  - `right_to_left` u `horizontal_wrapped`, koji je razvlačio kartice;
  - `set_min_height`, koji je dupliral visinu reda.
- **kittest, `tests/apps_screen.rs`:**
  - demo: svih 6 kartica, verzija i folder, stanja sa portom, agent, režim, linije toka, dva „Zaustavi“, tri „Instaliraj 0.6.0“ i jedno 0.8.0;
  - lažni daemon preko pravog `DaemonLink`-a: sličica iz `02-vectorcraft.png` u folderu zadatka, sva četiri stanja, Pokreni, i restart (bez zahteva pre potvrde, Otkaži, pa potvrda sa `confirmed: true`);
  - takođe: Zaustavi, instalacija (plan, koraci, upozorenje, pa apply) i push-evi zadatka (tok, snimak, dangerous).
- **Unit testovi:** PNG dekodiranje i umanjenje, demo stanje, `tool_line` u proto-u.
- `cargo xtask ci`: sve provere su prošle.
