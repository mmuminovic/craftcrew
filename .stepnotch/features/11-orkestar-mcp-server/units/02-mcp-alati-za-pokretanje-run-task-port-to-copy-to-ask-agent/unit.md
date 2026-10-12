---
schema_version: 1
id: d87f2118-3c5b-48ee-af91-56bb787a3539
slug: mcp-alati-za-pokretanje-run-task-port-to-copy-to-ask-agent
title: 'MCP alati za pokretanje: run_task, port_to, copy_to, ask_agent'
order: 2
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    `run_task`, `port_to`, `copy_to`, `continue_task` prave zadatke u
    worktree-ovima i nikad ne diraju main; `merge` nije izložen osim ako je
    `mcp.allow_merge` uključen
  - >-
    `ask_agent(agent, project, question)` sinhrono vraća završni tekst
    (podrazumevano `read`, timeout 10 min)
  - >-
    Zahtev za `dangerous` iz MCP-a se prihvata samo ako je `mcp.allow_dangerous`
    uključen (korisnik ga uključuje u Podešavanjima)
  - Dubina pozivanja (`ORKESTAR_DEPTH`) je ograničena na `mcp.max_depth`
priority: normal
tags:
  - faza-3
  - mcp
  - dozvole
estimate: null
depends_on: []
checks: []
---

## Context
Agenti mogu da delegiraju posao drugim agentima i projektima — „Claude pita Codex“.

## What to do
1. Alati po kriterijumima; zadaci dobijaju `depth` = roditeljska dubina + 1, a agent procesi env `ORKESTAR_DEPTH`.
2. Podrazumevani režim za MCP zadatke = `mcp.default_permission`.
3. Sekcija „MCP“ u ekranu Podešavanja (`allow_dangerous`, `allow_merge`, `max_depth`).

## Details
Ograničenje dubine sprečava beskonačno umnožavanje agenata.

## Out of scope
Registracija u CLI-jevima.
