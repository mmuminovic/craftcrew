---
schema_version: 1
id: c786301f-9b07-49fc-aeb0-54824931963d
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
    `mcp.allowMerge` uključen
  - >-
    `ask_agent(agent, project, question)` sinhrono vraća završni tekst
    (podrazumevano `read`, timeout 10 min)
  - >-
    Zahtev za `dangerous` iz MCP-a se prihvata samo ako je `mcp.allowDangerous`
    uključen u podešavanjima (korisnik ga može uključiti u UI-ju)
  - Dubina pozivanja (`ORKESTAR_DEPTH`) je ograničena na `mcp.maxDepth`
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
2. Podrazumevani režim za MCP zadatke = `mcp.defaultPermission`.
3. Opcija `mcp.allowDangerous` u UI-ju (ekran Podešavanja → MCP).

## Details
Ograničenje dubine sprečava beskonačno umnožavanje agenata.

## Out of scope
Registracija u CLI-jevima.
