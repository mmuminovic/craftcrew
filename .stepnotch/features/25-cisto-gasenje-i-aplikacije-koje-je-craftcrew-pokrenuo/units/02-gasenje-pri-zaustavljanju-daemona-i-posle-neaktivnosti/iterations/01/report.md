---
schema_version: 1
iteration: 1
intent: initial
summary: '[apps_lifecycle] (quit_on_daemon_stop, idle_quit_minutes): daemon gasi aplikacije koje je pokrenuo pri zaustavljanju i posle neaktivnosti; Podešavanja i testovi'
created_at: 2026-10-19T14:00:00Z
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - 'Desktop aplikacija nije menjana. Kad je zatvoriš, ona već poziva `craftcrew daemon --stop` (`apps/craftcrew-app/src/main.rs` › `on_exit`, samo ako je ona pokrenula daemon), pa ide istim putem; ako daemon nastavlja da radi, ništa se ne gasi. Kod zatvaranja prozora to nije posebno testirano, testiran je samo `daemon --stop`.'
  - 'Hub pozivi bez taska (npr. `craftcrew app <app> call …` iz terminala) se ne računaju kao aktivnost. Neaktivnost meri taskove (u redu, aktivne, na odobrenju), poslove (transfer, recept) i pokretanje aplikacije. Ručni poziv preko CLI-ja ne odlaže gašenje.'
  - 'Dodate su dve promenljive samo za testove: `CRAFTCREW_IDLE_QUIT_MS` (zamenjuje `idle_quit_minutes`) i `CRAFTCREW_STOP_TIMEOUT_MS` (zamenjuje `STOP_TIMEOUT` od 30 s u daemonu). Obe su opisane u ARCHITECTURE.md.'
---

## Šta je urađeno

**Konfiguracija** (`crates/core/src/config.rs`):
- `AppsLifecycle { quit_on_daemon_stop: true, idle_quit_minutes: 0 }` u `Config` i odeljak
  `[apps_lifecycle]` u `DEFAULT_TOML`, sa komentarima;
- `config set` proverava vrednosti: `quit_on_daemon_stop` je Bool, `idle_quit_minutes` je ceo broj
  od 0 do u32::MAX, a `-5` i `soon` su greške;
- testovi `apps_lifecycle_settings` i `invalid_values_are_refused_and_file_stays`.

**Daemon**:
- `started::stop_started` sada pita sve aplikacije istovremeno (`thread::scope`), pa čeka najviše
  `STOP_TIMEOUT` ukupno, bez obzira koliko ih ima. Aplikacija koja i dalje pita ostaje otvorena:
  ishod je `still_running`, upisuje se u log (`warn`) i audit, i nikad se ne ubija.
- `quit_on_daemon_stop` se izvršava u `run` posle `server.run`, kad scheduler zaustavi taskove,
  ako je uključeno i ako ima zapisa.
- `quit_when_idle` radi na svaki tick scheduler-a (500 ms):
  - posao u runner-u (taskovi, poslovi) poziva `touch`, isto kao i `remember` (pokrenuta
    aplikacija);
  - kad prođe granica, proverava se baza (Queued, Running ili WaitingApproval taskovi), pa sledi
    `stop_started(false)`;
  - granica je `idle_quit_minutes` ili `CRAFTCREW_IDLE_QUIT_MS`, a 0 znači nikad.
- Runner je dobio `touch`, `idle_for` i `busy`.
- `craftcrew daemon --stop` čeka `HELLO_TIMEOUT + APPS_QUIT_TIMEOUT`
  (`craftcrew_daemon::APPS_QUIT_TIMEOUT`).

**Podešavanja** (sekcija „Per app“, na vrhu): „Apps CraftCrew started“ sa prekidačem „Quit them
when CraftCrew stops“ i poljem „Quit when idle“ (minuti, 0: never).

**Testovi**:
- `apps/craftcrew/tests/apps_lifecycle.rs`:
  - `stopping_the_daemon_quits_what_it_started`: podrazumevano `daemon --stop` gasi VectorCraft
    koji je pokrenuo CraftCrew, a LightCraft koji je korisnik otvorio ostaje (audit `stopped`). Sa
    `false` VectorCraft ostaje. Sa izmenjenim dokumentom (fake-craft pita pri `app.quit`)
    VectorCraft ostaje živ, daemon se zaustavi za manje od 10 s (`CRAFTCREW_STOP_TIMEOUT_MS=1500`),
    a audit daje `still_running` i log „started by CraftCrew … still open“.
  - `idle_apps_are_quit_and_the_next_task_starts_them_again`: sa `CRAFTCREW_IDLE_QUIT_MS=1500`
    aplikacija se gasi posle neaktivnosti. Task (Running) preko hub-a (`app_commands`) je ponovo
    pokreće i ona ostaje upaljena dok task radi; posle `Done` ponovo se gasi.
- `apps/craftcrew/tests/apps.rs::only_the_apps_craftcrew_started_are_quit` sada pre restarta
  daemona isključuje `quit_on_daemon_stop`, jer proverava da zapis preživljava restart.
- `crates/ui-egui/tests/settings_screen.rs`: klik na prekidač čuva `false`, a prevlačenje broja
  minuta čuva novu vrednost.

**Dokumentacija**: `docs/ARCHITECTURE.md` (Apps CraftCrew started: `[apps_lifecycle]`, tok
zaustavljanja i neaktivnosti, test promenljive) i `docs/GUIDE.md` (opis daemona i tabela
podešavanja).
