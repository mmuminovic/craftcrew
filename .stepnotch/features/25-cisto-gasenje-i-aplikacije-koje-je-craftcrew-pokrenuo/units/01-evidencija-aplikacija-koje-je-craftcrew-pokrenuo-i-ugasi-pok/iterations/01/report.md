---
schema_version: 1
iteration: 1
intent: initial
summary: Tabela started_apps, AppStatus.started_by_craftcrew, apps.stop_started (CLI --started, dugme na ekranu Aplikacije), audit app_stop
created_at: 2026-10-19T13:00:00Z
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - 'Zapis se ne briše u samom `manage::stop` (craft je L1 i nema bazu), nego u daemonu posle uspešnog `apps.stop` i `apps.stop_started`. Gašenje tokom instalacije ne briše zapis: ako se aplikacija ponovo pokrene, zapis dobija novi pid, a ako se ne pokrene, zapis otpada pri sledećem čitanju (pid više ne radi).'
---

## Šta je urađeno

**Baza**: migracija `013_started_apps.sql` (`app` PK, `pid`, `port`, `started_at`) i repo
`crates/core/src/repo/started_apps.rs` (`put_started_app`, `list_started_apps`,
`delete_started_app`) sa unit testom. Test šeme je dobio `started_apps`.

**Proto**: `AppStatus.started_by_craftcrew` (serde default), `StopOutcome { Stopped,
StillRunning, Failed }` i `StartedStopped { app, pid, outcome, message }`.

**Daemon** (`crates/daemon/src/started.rs`):
- `remember`: `start_app` upisuje zapis kad stvarno pokrene aplikaciju (`!attached`). To važi i za
  hub, jer ide kroz `start_app`.
- `mark`: zapis važi samo ako je `status.pid` (proces koji izvršava fajl aplikacije, iz
  `find_running`) isti kao zapisani pid. Inače se briše i loguje. Poziva se u `apps.list`
  (`scan_apps`), `apps.status` i pri svakom `Push::App` (`app_status`).
- `forget` posle uspešnog `apps.stop`.
- `apps.restart` i instalacija koja ponovo pokrene aplikaciju čuvaju zapis sa novim pid-om samo
  ako je aplikacija i ranije bila CraftCrew-ova.
- `apps.stop_started {force?}` redom čisto gasi (`manage::stop`) svaki važeći zapis. Za svaku
  aplikaciju upisuje u audit `app_stop` (`reason: started_by_craftcrew`, `outcome`, `pid`,
  `force`), šalje push i vraća `[StartedStopped]`.

**CLI**:
- `craftcrew apps stop --started [--force]` (APP i `--started` se isključuju; jedno od njih je
  obavezno), a izlaz je po aplikaciji („VectorCraft quit (pid N)“ / „No app started by CraftCrew
  is running.“). Ako neka aplikacija ostane otvorena, izlazni kod je greška.
- `craftcrew apps` prikazuje „running: yes (pid N, started by CraftCrew)“.

**UI** (samo proto i ipc):
- na kartici je oznaka „started by CraftCrew“;
- u zaglavlju je dugme „Quit apps CraftCrew started“, aktivno samo kad postoji takva aplikacija
  i kad je daemon povezan;
- `Action::StopStarted` poziva `apps.stop_started`, a obaveštenje kaže „Quit: …“ / „Still open
  (they may be asking about unsaved changes): …“ / „Not quit: …“.

**Testovi**:
- `apps/craftcrew/tests/apps.rs::only_the_apps_craftcrew_started_are_quit` (pravi daemon,
  fake-craft):
  - VectorCraft pokreće CraftCrew i zapisuje ga; LightCraft je otvoren „ručno“ i CraftCrew se
    samo zakačio, pa nema zapisa;
  - zapis preživljava `daemon --stop`;
  - zapis sa pid-om `/bin/sleep` (recikliran pid) se ignoriše i briše;
  - `apps stop --started` gasi samo VectorCraft, dok LightCraft i `sleep` rade dalje;
  - audit `app_stop` je upisan, drugi poziv kaže da nema šta da se ugasi, a `apps stop
    vectorcraft` briše zapis.
- `crates/ui-egui/tests/apps_screen.rs`: dugme je isključeno dok nema aplikacija koje je
  CraftCrew pokrenuo; posle push-a se pojavljuje oznaka, dugme se uključuje, klik šalje
  `apps.stop_started {}` i prikazuje obaveštenje, a posle gašenja oznaka nestaje.
- core: `started_apps_are_kept_one_per_app`, testovi šeme i migracija.
- daemon: spisak metoda sadrži `apps.stop_started`.

**Dokumentacija**: `docs/APPS.md` › How CraftCrew launches and quits apps › Apps CraftCrew
started i `docs/ARCHITECTURE.md` (tabela, metoda, tip).
