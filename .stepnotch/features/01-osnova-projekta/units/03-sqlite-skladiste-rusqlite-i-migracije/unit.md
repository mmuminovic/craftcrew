---
schema_version: 1
id: 30473402-3d91-49fb-9735-ab8fea07456f
slug: sqlite-skladiste-rusqlite-i-migracije
title: SQLite skladište (rusqlite) i migracije
order: 3
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - Migracije su idempotentne (dvostruko pokretanje ne pravi grešku)
  - >-
    CRUD testovi za projects, tasks, events i audit prolaze nad privremenom
    bazom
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
Zadaci, događaji iz agenata i audit log (npr. svako pokretanje u „Dangerously skip permissions“ režimu) se trajno čuvaju da bi CLI, daemon i aplikacija videli istu istoriju i da bi se zadaci mogli nastaviti.

## What to do
1. `orkestar-core::db`: `Db` omotač oko `rusqlite::Connection` u `Mutex`-u (ili posebna nit za upis), `journal_mode=WAL`, `foreign_keys=ON`, `busy_timeout`.
2. Tabela `schema_migrations` + niz numerisanih migracija u kodu; `migrate()` pokreće samo nove.
3. Migracija 1:
   - `projects(id, name UNIQUE, path UNIQUE, info_json, tags_json, created_at, updated_at)`
   - `tasks(id TEXT PK, batch_id, kind, project_id, agent, permission, permission_source, prompt, state, in_place, worktree_path, branch, base_commit, session_id, parent_task_id, depth, created_at, started_at, finished_at, final_text, error, check_status, check_log, usage_json)`; `kind` ∈ agent|copy|port|sync|review|recipe_step
   - `events(id INTEGER PRIMARY KEY AUTOINCREMENT, task_id, ts, type, payload_json)` + indeks `(task_id, id)`
   - `audit(id, ts, action, task_id, details_json)`
4. Tipizovane funkcije po tabeli (insert/update/get/list sa filterima) u `orkestar-core::repo`.
5. ID zadatka: 6 znakova `[a-z0-9]`, jedinstven; `resolve_task_id(prefix)` za skraćeni unos (greška ako prefiks nije jedinstven).

## Details
Vreme je unix milisekunde (`i64`). Tipovi stanja (`TaskState`) su u `orkestar-proto`. Kasniji taskovi dodaju svoje migracije; ne pravi ih unapred.

## Out of scope
Red zadataka i runner.
