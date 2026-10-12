---
schema_version: 1
iteration: 1
intent: initial
summary: Db (rusqlite u Mutex-u, WAL, foreign_keys, busy_timeout), numerisane migracije i migracija 1 sa 7 tabela, tipizovani repo po tabeli, ID-jevi zadataka i resolve_task_id; cargo xtask ci prolazi
created_at: 2026-10-12T11:04:48Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Audit je samo za dopisivanje (trigeri odbijaju UPDATE/DELETE), pa nema brisanja ni čišćenja starih zapisa; ako zatreba, to je nova migracija."
  - "Kolone `permission_source` (tasks), `type` (events), `action` (audit) i `result` (updates) su za sada tekst; tipovi za njih (npr. `PermissionSource`, `AgentEvent`) dolaze sa taskovima koji ih uvode."
  - "Nema `Db` konstruktora iz `Paths` (`ensure_home` + `db_file`); daemon će ga napraviti kad otvara bazu."
---

## Šta je urađeno

### `orkestar-proto`
Dodati `TaskState` (`queued`, `running`, `waiting_approval`, `done`, `failed`, `limited`,
`cancelled`, sa `is_terminal()`), `TaskKind` (`agent`, `app_command`, `transfer`,
`recipe_step`) i `ApprovalDecision` (`approved`, `denied`, `always`, `timed_out`), istim
makroom kao ostali (serde/`Display`/`FromStr`/`NAMES`).

### `orkestar-core::db`
- `Db { path, conn: Mutex<Connection> }`, `Send + Sync` (deli se kao `Arc<Db>`).
  `Db::open(path)`: `busy_timeout` 10 s, `journal_mode=WAL` (proverava se odgovor),
  `synchronous=NORMAL` (bezbedno uz WAL, brže), `foreign_keys=ON`, pa migracije.
- `with(|conn| …)` i `transaction(|tx| …)` — transakcija je `BEGIN IMMEDIATE`, pa više
  konekcija (daemon + CLI) ne puca na nadogradnji zaključavanja; neuspeh → rollback.
  Zatrovan mutex se ne smatra greškom (SQLite sam vraća nedovršenu transakciju).
- Migracije: `schema_migrations(version, applied_at)` i `MIGRATIONS: &[(u32, &str)]`
  (numerisane, SQL u `crates/core/src/migrations/001_initial.sql` preko `include_str!`).
  Provera verzije i primena su u jednoj write transakciji, pa je dvostruko pokretanje (i
  istovremeno otvaranje iz više procesa) bezbedno. Baza novija od koda → greška „ažuriraj
  Orkestar“.
- Pronađena i ispravljena trka: kad više konekcija istovremeno otvara NOVU bazu, prelazak u
  WAL vraća „database is locked“ bez busy handler-a. `enable_wal` sada sam ponavlja do
  `busy_timeout`. Test sa 8 konekcija prošao 30/30 puta (pre ispravke ~1/3 padalo).
- `DbError` (thiserror, srpske poruke), `now_ms()`.

### Migracija 1
Tabele tačno iz taska: `apps`, `capabilities` (PK `(app, version)`), `tasks` (`CHECK` za
`kind`), `events` (`AUTOINCREMENT` + indeks `(task_id, id)`), `approvals`, `audit`, `updates`.
Dodatno: indeksi za česte upite; `events`/`approvals` → `tasks` sa `ON DELETE CASCADE`;
`parent_task_id` → `ON DELETE SET NULL`; `audit.task_id` bez FK (zapis nadživi zadatak);
trigeri koji odbijaju izmenu i brisanje u `audit`. Vreme je svuda unix ms (`i64`).

### `orkestar-core::repo` (funkcije uzimaju `&Connection`, rade i u transakciji)
- `apps`: `upsert_app`, `get_app`, `list_apps`, `delete_app` (`AppRecord`).
- `capabilities`: `put_capabilities` (upsert), `get_capabilities`, `list_capabilities`,
  `delete_capabilities`.
- `tasks`: `insert_task(NewTask) -> Task` (ID + `Queued` + `created_at`), `get_task`,
  `list_tasks(TaskFilter)` (stanje, batch, roditelj, limit; najnoviji prvi),
  `set_task_state` (prvi `Running` postavlja `started_at`, završno stanje `finished_at`),
  `set_task_session`, `finish_task(TaskOutcome)`, `delete_task`, `resolve_task_id`.
- `events`: `insert_event` (payload bilo šta `Serialize`), `list_events(task, after_id,
  limit)`, `count_events`, `delete_events`.
- `approvals`: `insert_approval`, `get_approval`, `pending_approvals`, `list_approvals`,
  `decide_approval` (važi samo prva odluka), `delete_approval`.
- `audit`: `insert_audit`, `list_audit(action, limit)` — bez izmene/brisanja (namerno).
- `updates`: `insert_update`, `get_update`, `list_updates(app, limit)`, `set_update_result`.
- ID zadatka: 6 znakova `[a-z0-9]` (RandomState seed iz OS-a + vreme + brojač); sudar
  primarnog ključa → novi ID (do 16 pokušaja). `resolve_task_id(prefix)`: bez obzira na
  velika/mala slova, preko opsega na PK indeksu; nema → „nema zadatka“, više →
  „„ab“ odgovara za više zadataka (abc123, abd456); upiši još znakova“, neispravni znakovi →
  greška.

## Kriterijumi
1. `migrations_are_idempotent` (migrate 2×, ponovno otvaranje, broj redova u
   `schema_migrations`) i `many_connections_open_a_new_database_at_once` (8 konekcija).
2. CRUD testovi za svih 7 tabela nad privremenom bazom (`tempfile`), uključujući kaskadno
   brisanje, filtere, i da audit odbija UPDATE/DELETE.
3. `ten_thousand_events_in_one_transaction_under_a_second`: ceo test ~60 ms u debug build-u.
4. `four_threads_write_events_at_once`: 4 niti dele jedan `Arc<Db>` i još 4 niti otvaraju
   svoju konekciju na isti fajl (kao daemon i CLI) i istovremeno upisuju; proverava se broj,
   jedinstveni ID-jevi i redosled po niti. Ponovljeno više puta bez greške.

`cargo xtask ci` prolazi (proto 4, core 45, ork 8, xtask 11 testova).
