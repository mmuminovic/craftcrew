---
schema_version: 1
id: 761b0393-7f53-474a-9c38-478296b8ca46
slug: trait-agentadapter-i-runner-procesa
title: Trait AgentAdapter i runner procesa
order: 1
status: done
current_iteration: 1
unit_base: 6ddf82d428701fd36866773f8568208c73e202cc
git_base: 6ddf82d428701fd36866773f8568208c73e202cc
acceptance:
  - >-
    `AgentEvent` i `TaskState` su u `orkestar-proto` tačno kao u
    `docs/ARHITEKTURA.md`; `AgentRunOptions`, `CommandSpec`, `AgentAdapter`,
    `LineParser`, `AgentRun`, `AgentResult` u `orkestar-agents`
  - >-
    Runner je testiran procesom koji emituje JSON linije, jednu neispravnu
    liniju i izlazni kod
  - >-
    `cancel()` gasi celu grupu procesa (SIGINT → posle 5 s SIGTERM → posle 10 s
    SIGKILL) preko `rustix`, pokriveno testom
  - Čitanje izlaza ne pretpostavlja UTF-8 i ne može da izazove panic
priority: normal
tags:
  - faza-2
  - agenti
estimate: null
depends_on: []
checks: []
---

## Context
Claude i Codex adapteri dele isti životni ciklus: pokreni proces, čitaj stdout liniju po liniju, parsiraj JSON, emituj događaje, prati stderr, omogući prekid.

## What to do
1. `orkestar-agents::adapter`:
   - `AgentRunOptions { cwd, prompt, permission, extra_dirs, resume_session_id, max_turns, model, mcp_config_path, append_system_prompt_file, output_schema }`
   - `CommandSpec { bin, args, stdin }`
   - `trait AgentAdapter { fn kind(&self) -> AgentKind; fn build_command(&self, opts: &AgentRunOptions) -> CommandSpec; fn new_parser(&self) -> Box<dyn LineParser>; }`
   - `trait LineParser: Send { fn parse_line(&mut self, line: &str) -> Vec<AgentEvent>; }`
2. `run::run_adapter(adapter, opts) -> Result<AgentRun, RunError>`: prompt na stdin, nit za stdout (`read_until` + `from_utf8_lossy`), nit za stderr (prsten od 200 linija), događaji kroz `mpsc`, `LimitReached` preko `detect_limit`.
3. `get_adapter(kind)`.

## Details
`build_command` je čista funkcija (bez I/O). Neispravne linije idu u `log::debug!`.

## Out of scope
Konkretno parsiranje.
