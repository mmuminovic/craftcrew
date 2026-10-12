---
schema_version: 1
id: 4dbf6fbf-c295-4cf9-913f-828c12695b6b
slug: sqlite-skladiste-i-migracije
title: SQLite skladište i migracije
order: 3
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - Migracije su idempotentne (dvostruko pokretanje ne pravi grešku)
  - 'CRUD testovi za projects, tasks, events, audit prolaze nad privremenom bazom'
  - Upis 10.000 događaja u jednoj transakciji traje ispod 1 s
  - 'CLI izlaz ne prikazuje ExperimentalWarning za `node:sqlite`'
priority: normal
tags:
  - faza-1
  - osnova
estimate: null
depends_on: []
checks: []
---

## Context
Zadaci, događaji iz agenata i audit log (npr. svako pokretanje u „Dangerously skip permissions“ režimu) se trajno čuvaju da bi CLI, server i UI videli istu istoriju i da bi zadaci mogli da se nastave.

## What to do
1. `src/core/db.ts`: `openDb()` preko `node:sqlite` (`DatabaseSync`), fajl `dbPath`, `PRAGMA journal_mode=WAL`, `foreign_keys=ON`.
2. Tabela `schema_migrations` + niz numerisanih migracija u kodu; `migrate()` pokreće samo nove.
3. Migracija 1 — tabele:
   - `projects(id, name UNIQUE, path UNIQUE, info_json, tags_json, created_at, updated_at)`
   - `tasks(id TEXT PK, batch_id, kind ('agent'|'copy'|'port'|'sync'|'review'|'recipe_step'), project_id, agent, permission, permission_source, prompt, state, in_place INT, worktree_path, branch, base_commit, session_id, parent_task_id, depth INT, created_at, started_at, finished_at, final_text, error, check_status, check_log, usage_json)`
   - `events(id INTEGER PK AUTOINCREMENT, task_id, ts, type, payload_json)` + indeks `(task_id, id)`
   - `audit(id, ts, action, task_id, details_json)`
4. Tipizovane repo funkcije u `src/core/repo/*.ts` (insert/update/get/list sa filterima).
5. ID zadatka: 6 znakova `[a-z0-9]`, jedinstven; funkcija `resolveTaskId(prefix)` za skraćeni unos.

## Details
- `node:sqlite` u Node 24 ispisuje ExperimentalWarning — utišaj samo to upozorenje (filtriraj `process.emitWarning` za SQLite), ne sva upozorenja.
- Kasniji taskovi dodaju svoje migracije (transfers, recipe_runs…); ne pravi ih unapred.

## Out of scope
Logika reda zadataka i runnera.
