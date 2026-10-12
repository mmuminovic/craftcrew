---
schema_version: 1
id: b7dad9aa-e365-4b98-a5c4-41834138f36e
slug: prepoznavanje-limita-pretplate
title: Prepoznavanje limita pretplate
order: 3
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    Fixture sa Claude porukom o dostignutom limitu daje `limit_reached` sa
    ispravnim `resetsAt` kad je vreme poznato
  - Fixture sa Codex porukom o usage limitu daje `limit_reached`
  - 'Obične greške (npr. greška alata, max turns) se NE prepoznaju kao limit'
  - >-
    `LimitTracker.isLimited(agent)` je true do vremena resetovanja (ili 30 min
    ako vreme nije poznato)
priority: normal
tags:
  - faza-1
  - pretplata
estimate: null
depends_on: []
checks: []
---

## Context
Na pretplati postoje limiti korišćenja (npr. 5-satni prozor). Kad jedan agent udari u limit, njegovi zadaci treba da čekaju, a drugi agent da nastavi — umesto da svi zadaci padnu.

## What to do
1. `src/agents/limits.ts`: `detectLimit(agent, text | event)` → `{ resetsAt?: string, raw }` ili `null`. Obrasci (lako proširivi niz regex-a):
   - Claude: `Claude AI usage limit reached|<unix epoch>`, „usage limit reached“, „5-hour limit reached … resets <vreme>“, „limit will reset at …“.
   - Codex: „You've hit your usage limit“, `usage_limit_reached`, „rate limit“ sa „try again in …“ / `resets_at`.
2. `LimitTracker`: `markLimited(agent, resetsAt?)`, `isLimited(agent)`, `limitedUntil(agent)`, događaj kad se limit oslobodi.
3. Fixture-i za testove u `test/fixtures/limits/`.

## Details
Tačan tekst poruka se menja između verzija CLI-ja — zato su obrasci na jednom mestu. Ne pogađaj: nepoznata greška ostaje obična greška.

## Out of scope
Integracija u red zadataka (task „Red zadataka i limiti paralelizma“ koristi `LimitTracker`).
