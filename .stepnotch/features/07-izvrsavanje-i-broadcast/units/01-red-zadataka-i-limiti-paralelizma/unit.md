---
schema_version: 1
id: 75b04198-acaf-4fe1-8f64-b450cbdec12a
slug: red-zadataka-i-limiti-paralelizma
title: Red zadataka i limiti paralelizma
order: 1
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    Sa `fake-agent`: 5 zadataka uz `global = 2` — nikad više od 2 istovremeno;
    `per_project` i limiti po agentu se poštuju
  - >-
    Kad jedan agent dobije `LimitReached`, njegovi zadaci prelaze u `Limited` i
    čekaju, a drugi agent nastavlja; posle resetovanja se sami nastavljaju
  - >-
    Pre starta se zove `assert_subscription(agent)`; neuspeh obara zadatak sa
    porukom o prijavi
  - >-
    Zadaci zatečeni u `Running`/`Checking` pri startu procesa prelaze u `Failed`
    („prekinuto“), a worktree ostaje radi nastavka
priority: normal
tags:
  - faza-1
  - cli
estimate: null
depends_on: []
checks: []
---

## Context
Srce izvršavanja: od specifikacije zadatka do rezultata, sa poštovanjem limita pretplate i paralelizma.

## What to do
`orkestar-core::runner` + `orkestar-core::queue`:
1. `TaskRunner::enqueue(TaskSpec)` → red u `tasks` (`Queued`); `TaskSpec { project, agent, prompt, permission, in_place, max_turns, model, read_dirs, batch_id, kind, parent_task_id, depth }`.
2. Planer (sopstvena nit): bira `Queued` zadatke po limitima iz config-a i `LimitTracker`-u.
3. Start (nit po zadatku): `assert_subscription` → worktree (ili in-place) → `resolve_permission` → `record_dangerous_run` ako treba → `run_adapter` sa `allowed_tools` = `standard_allowed_tools` + `extra_allowed_tools` projekta i pravilima iz `claude_rules_for`.
4. Događaje upisuj u `events` i šalji na `EventBus` (lista `mpsc::Sender`-a pretplatnika; mrtvi pretplatnici se uklanjaju).
5. Kraj: autocommit → `Checking` (provera iz posebnog taska) → `NeedsReview` ili `Failed`; čuvaj `session_id`.
6. `cancel(task_id)`, `cancel_all()`; oporavak posle pada.

## Details
U Fazi 1 runner živi u CLI procesu; u Fazi 2 ga drži `ork daemon` bez promene API-ja.

## Out of scope
CLI prikaz (`ork run`).
