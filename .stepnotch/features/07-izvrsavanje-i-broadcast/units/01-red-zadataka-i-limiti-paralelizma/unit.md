---
schema_version: 1
id: 8ef96c1f-5c04-4bbc-b67a-d5aef9a0838a
slug: red-zadataka-i-limiti-paralelizma
title: Red zadataka i limiti paralelizma
order: 1
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    Sa lažnim binarima: 5 zadataka uz `global=2` — nikad više od 2 istovremeno;
    `perProject` i `perAgent` se poštuju
  - >-
    Kad jedan agent dobije `limit_reached`, njegovi zadaci prelaze u stanje
    `limited` i čekaju, a drugi agent nastavlja; posle resetovanja se sami
    nastavljaju
  - >-
    Pre starta se zove `assertSubscription(agent)`; neuspeh obara zadatak sa
    porukom o prijavi
  - >-
    Zadaci zatečeni u `running`/`checking` pri startu procesa prelaze u `failed`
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
`src/core/runner.ts` + `src/core/queue.ts`:
1. `TaskRunner.enqueue(spec)` → red u `tasks` (`queued`); `spec = { projectName, agent, prompt, permission?, inPlace?, maxTurns?, model?, readDirs?, batchId?, kind?, parentTaskId?, depth? }`.
2. Planer: bira `queued` zadatke po limitima iz `config.concurrency` i `LimitTracker`-u.
3. Start: `assertSubscription` → worktree (ili in-place) → `resolvePermission` (eksplicitno > projekat > globalno) → `recordDangerousRun` ako treba → `runAdapter` sa `allowedTools` = `standardAllowedTools` + `extraAllowedTools` projekta i `appendSystemPrompt` = uvod („Radiš u projektu <ime> u izolovanom worktree-u. Ne menjaj fajlove van ovog foldera. Na kraju napiši kratak sažetak izmena.“).
4. Događaje upisuj u `events` i emituj na `EventEmitter` magistralu (`taskEvents`) za CLI/server.
5. Kraj: autocommit → `checking` (provera iz sledećeg taska) → `needs_review` ili `failed`; čuvaj `session_id`.
6. `cancel(taskId)`, `cancelAll()`; oporavak posle pada.

## Details
U Fazi 1 runner živi u CLI procesu; u Fazi 2 se seli u server (`ork serve`) bez promene API-ja klase.

## Out of scope
CLI prikaz (`ork run`).
