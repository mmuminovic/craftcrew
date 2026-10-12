---
schema_version: 1
id: dc1d2021-6953-424d-885c-1671397c3406
slug: interfejs-agentadapter-i-genericki-runner-procesa
title: Interfejs AgentAdapter i generički runner procesa
order: 1
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    Tipovi `AgentEvent`, `AgentRunOptions`, `AgentRun`, `AgentResult`,
    `AgentAdapter` su izvezeni iz `src/agents/adapter.ts`
  - >-
    Generički runner je testiran lažnom skriptom koja emituje JSON linije, jednu
    neispravnu liniju i izlazni kod
  - >-
    `cancel()` gasi celu grupu procesa (SIGINT → posle 5 s SIGTERM → posle 10 s
    SIGKILL), pokriveno testom
priority: normal
tags:
  - faza-1
  - agenti
estimate: null
depends_on: []
checks: []
---

## Context
Claude i Codex adapteri dele isti životni ciklus: pokreni proces, čitaj stdout liniju po liniju, parsiraj JSON, emituj događaje, prati stderr, omogući prekid.

## What to do
1. `src/agents/adapter.ts`:
   - `AgentRunOptions { cwd; prompt; permission; readDirs?; writeDirs?; resumeSessionId?; maxTurns?; model?; allowedTools?; disallowedTools?; appendSystemPrompt?; outputSchema?; signal? }`
   - `AgentRun { events: AsyncIterable<AgentEvent>; done: Promise<AgentResult>; cancel(): Promise<void> }`
   - `AgentResult { ok; sessionId?; finalText?; usage?; limited?: { resetsAt? }; stderrTail }`
   - `AgentAdapter { kind; buildCommand(opts): { bin; args; stdin }; createParser(): (line) => AgentEvent[] }`
2. `src/agents/run-process.ts` → `runAdapter(adapter, opts)`: `spawnAgentProcess`, prompt na stdin, `readline` nad stdout-om, neispravne linije idu u debug log, stderr rep (200 linija), `limit_reached` iz parsera ili iz stderr-a (preko `detectLimit`), `AbortSignal`.
3. `getAdapter(kind)` registar.

## Details
`buildCommand` mora biti čista funkcija (bez I/O) da bi se argv lako testirao.

## Out of scope
Konkretno parsiranje Claude/Codex izlaza (posebni taskovi).
