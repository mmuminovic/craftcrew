---
schema_version: 1
id: 3151146e-0f14-480a-bb59-912c3ee3aa89
slug: prepoznavanje-limita-pretplate
title: Prepoznavanje limita pretplate
order: 3
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    Fixture sa Claude porukom o dostignutom limitu daje `LimitReached` sa
    ispravnim `resets_at_ms` kad je vreme poznato
  - Fixture sa Codex porukom o usage limitu daje `LimitReached`
  - 'Obične greške (npr. greška alata, max turns) se NE prepoznaju kao limit'
  - >-
    `LimitTracker::is_limited(agent)` je true do vremena resetovanja (ili 30 min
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
1. `orkestar-agents::limits::detect_limit(agent, text) -> Option<LimitInfo>` — niz lako proširivih obrazaca:
   - Claude: `Claude AI usage limit reached|<unix epoch>`, „usage limit reached“, „5-hour limit reached … resets <vreme>“, „limit will reset at …“.
   - Codex: „You've hit your usage limit“, `usage_limit_reached`, „rate limit“ sa „try again in …“ / `resets_at`.
2. `LimitTracker` (`Mutex<HashMap<AgentKind, i64>>`): `mark_limited`, `is_limited`, `limited_until`.
3. Fixture-i u `crates/testkit/fixtures/limits/`.

## Details
Tačan tekst poruka se menja između verzija CLI-ja — zato su obrasci na jednom mestu. Nepoznata greška ostaje obična greška. Za regex koristi `regex` crate (dodaj u workspace) ili ručno parsiranje.

## Out of scope
Integracija u red zadataka (task „Red zadataka i limiti paralelizma“).
