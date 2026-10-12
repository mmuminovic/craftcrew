---
schema_version: 1
id: 69e3111a-719e-47b3-97eb-39c54eb001fd
slug: sqlite-skladiste-rusqlite-i-migracije
title: SQLite skladište (rusqlite) i migracije
order: 3
status: done
current_iteration: 1
unit_base: 18145e61c9c291da68057d0979db1bce345c2c15
git_base: 18145e61c9c291da68057d0979db1bce345c2c15
acceptance:
  - Migracije su idempotentne (dvostruko pokretanje ne pravi grešku)
  - >-
    CRUD testovi za apps, capabilities, tasks, events, approvals, audit i
    updates prolaze nad privremenom bazom
  - Upis 10.000 događaja u jednoj transakciji traje ispod 1 s
  - >-
    Bazu bezbedno koristi više niti (test sa 4 niti koje istovremeno upisuju
    događaje)
priority: normal
tags:
  - faza-1
  - osnova
estimate: null
depends_on: []
checks: []
---

## Context
Stanje aplikacija, zadaci, događaji iz agenata, odobrenja i audit log (npr. svako pokretanje u „Dangerously skip permissions“ režimu ili instalacija nove verzije) trajno se čuvaju, da bi CLI i desktop aplikacija videli istu istoriju.

## What to do
1. `orkestar-core::db`: `Db` omotač oko `rusqlite::Connection` u `Mutex`-u, `journal_mode=WAL`, `foreign_keys=ON`, `busy_timeout`.
2. `schema_migrations` + numerisane migracije u kodu.
3. Migracija 1:
   - `apps(name PK, path, version, cli_version, control_port, last_seen)`
   - `capabilities(app, version, commands_json, tools_json, fetched_at, PRIMARY KEY(app, version))`
   - `tasks(id TEXT PK, batch_id, kind, mode, apps_json, agent, permission, permission_source, prompt, state, session_id, workdir, parent_task_id, created_at, started_at, finished_at, final_text, error, usage_json)`; `kind` ∈ agent|app_command|transfer|recipe_step
   - `events(id INTEGER PRIMARY KEY AUTOINCREMENT, task_id, ts, type, payload_json)` + indeks `(task_id, id)`
   - `approvals(id, task_id, app, action, params_json, reason, decision, created_at, decided_at)`
   - `audit(id, ts, action, task_id, details_json)`
   - `updates(id, app, from_version, to_version, ts, result, details_json)`
4. Tipizovane funkcije po tabeli u `orkestar-core::repo`.
5. ID zadatka: 6 znakova `[a-z0-9]`; `resolve_task_id(prefix)` (greška ako prefiks nije jedinstven).

## Details
Vreme je unix milisekunde (`i64`). `TaskState` je u `orkestar-proto`.

## Out of scope
Runner i daemon.
