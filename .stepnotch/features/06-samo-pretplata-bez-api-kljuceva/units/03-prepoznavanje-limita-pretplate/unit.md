---
schema_version: 1
id: 714ac331-dc34-49c8-aea7-454ce0cd98de
slug: prepoznavanje-limita-pretplate
title: Prepoznavanje limita pretplate
order: 3
status: done
current_iteration: 1
unit_base: fa30c5ed06e0ee33a753f3765f3e0711a5f702be
git_base: fa30c5ed06e0ee33a753f3765f3e0711a5f702be
acceptance:
  - >-
    Fixture sa Claude porukom o dostignutom limitu daje `LimitReached` sa
    ispravnim `resets_at_ms` kad je vreme poznato
  - Fixture sa Codex porukom o usage limitu daje `LimitReached`
  - 'Obične greške (greška alata, max turns) se NE prepoznaju kao limit'
  - >-
    `LimitTracker::is_limited(agent)` je true do vremena resetovanja (ili 30 min
    ako vreme nije poznato)
priority: normal
tags:
  - faza-2
  - pretplata
estimate: null
depends_on: []
checks: []
---

## Context
Na pretplati postoje limiti korišćenja (npr. 5-satni prozor). Kad jedan agent udari u limit, njegovi zadaci čekaju, a drugi agent nastavlja.

## What to do
1. `orkestar-agents::limits::detect_limit(agent, text) -> Option<LimitInfo>` — lako proširiv niz obrazaca:
   - Claude: `Claude AI usage limit reached|<unix epoch>`, „usage limit reached“, „5-hour limit reached … resets <vreme>“, „limit will reset at …“.
   - Codex: „You've hit your usage limit“, `usage_limit_reached`, „rate limit“ sa „try again in …“ / `resets_at`.
2. `LimitTracker` (`Mutex<HashMap<AgentKind, i64>>`).
3. Fixture-i u `crates/testkit/fixtures/limits/`.

## Details
Tekst poruka se menja između verzija CLI-ja — obrasci su na jednom mestu; nepoznata greška ostaje obična greška.

## Out of scope
Integracija u red zadataka.
