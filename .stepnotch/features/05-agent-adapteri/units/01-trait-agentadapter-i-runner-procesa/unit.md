---
schema_version: 1
id: d42d3923-2a73-4635-9636-8cccc76ce932
slug: trait-agentadapter-i-runner-procesa
title: Trait AgentAdapter i runner procesa
order: 1
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    `AgentEvent`, `FileChangeKind`, `TaskState` su u `orkestar-proto`;
    `AgentRunOptions`, `CommandSpec`, `AgentAdapter`, `LineParser`, `AgentRun`,
    `AgentResult` u `orkestar-agents`
  - >-
    Runner je testiran procesom koji emituje JSON linije, jednu neispravnu
    liniju i izlazni kod
  - >-
    `cancel()` gasi celu grupu procesa (SIGINT → posle 5 s SIGTERM → posle 10 s
    SIGKILL) preko `rustix`, pokriveno testom
  - >-
    Nijedna putanja u runneru ne može da izazove panic (clippy prolazi; čitanje
    izlaza ne pretpostavlja UTF-8)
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
1. `orkestar-proto`: `AgentEvent` i `FileChangeKind` tačno kao u `docs/ARHITEKTURA.md` (serde, `#[serde(tag = "type")]`).
2. `orkestar-agents::adapter`:
   - `AgentRunOptions { cwd, prompt, permission, read_dirs, write_dirs, resume_session_id, max_turns, model, allowed_tools, disallowed_tools, append_system_prompt_file, output_schema }`
   - `CommandSpec { bin, args, stdin }`
   - `trait AgentAdapter { fn kind(&self) -> AgentKind; fn build_command(&self, opts: &AgentRunOptions) -> CommandSpec; fn new_parser(&self) -> Box<dyn LineParser>; }`
   - `trait LineParser: Send { fn parse_line(&mut self, line: &str) -> Vec<AgentEvent>; }`
3. `orkestar-agents::run::run_adapter(adapter, opts) -> Result<AgentRun, RunError>`: `spawn_agent_process`, prompt na stdin, nit za stdout (`BufRead::read_until` + `String::from_utf8_lossy`), nit za stderr (prsten od 200 linija), događaji kroz `std::sync::mpsc`, `LimitReached` iz parsera ili iz stderr-a preko `detect_limit`. `AgentRun { events: Receiver<AgentEvent>, handle: RunHandle /* cancel() */, join() -> AgentResult }`.
4. `get_adapter(kind)`.

## Details
`build_command` mora biti čista funkcija (bez I/O) da bi se argv lako testirao. Neispravne linije idu u `log::debug!`.

## Out of scope
Konkretno parsiranje Claude/Codex izlaza (posebni taskovi).
