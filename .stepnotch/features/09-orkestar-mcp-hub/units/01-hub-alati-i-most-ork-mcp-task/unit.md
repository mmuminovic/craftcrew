---
schema_version: 1
id: 1b5ae562-4ec4-46e0-9942-4b4d320bda66
slug: hub-alati-i-most-ork-mcp-task
title: Hub alati i most ork mcp --task
order: 1
status: done
current_iteration: 1
unit_base: 4cb97c1d1a9befdbd115dd6ebfa16cbab3b2e95f
git_base: 4cb97c1d1a9befdbd115dd6ebfa16cbab3b2e95f
acceptance:
  - >-
    `crates/mcp` (`orkestar-mcp`) ima JSON-RPC 2.0 stdio server sa `initialize`
    (verzije protokola kao vectorcraft-mcp), `tools/list`, `tools/call`;
    proptest za nasumične/neispravne poruke (bez panic-a)
  - >-
    Alati `apps_list`, `app_commands`, `app_execute`, `app_call`, `app_inspect`,
    `app_screenshot` (PNG u folder zadatka + MCP image sadržaj), `app_ui` (klik,
    taster, meni) i `workspace_info` rade protiv `fake-craft` (test MCP
    klijentom preko stdio)
  - >-
    Poziv aplikacije van zadatka vraća grešku; svaki poziv prolazi kroz politiku
    dozvola i postaje događaj zadatka
  - >-
    Ako aplikacija zadatka ne radi, hub je pokreće sa kanalom; ako radi bez
    kanala, vraća agentu jasnu poruku i pravi zahtev za odobrenje ponovnog
    pokretanja
priority: high
tags:
  - faza-2
  - mcp
estimate: null
depends_on: []
checks: []
---

## Context
Jedan ulaz za agente znači jedno mesto za dozvole, odobrenja, audit i razlike među aplikacijama (portovi, token).

## What to do
1. `crates/mcp`: protokol i stdio server (prouči `vectorcraft/crates/mcp/src/{server,tools}.rs`, samo čitanje).
2. `ork mcp --task <id>`: prosleđuje `tools/list` i `tools/call` daemon-u (IPC `hub.list`, `hub.call`).
3. `orkestar-core::hub`: alati iz kriterijuma (opisi na engleskom zbog modela, sa napomenom da se `app_commands` zove pre rada); `app_execute` → `engine.execute`; `app_call` → bilo koja metoda kanala; `policy::decide` za svaki poziv; `NeedsApproval` → odobrenje (poseban task; do tada odbij sa razlogom).
4. Događaji: `ToolCall`/`ToolResult`/`Screenshot` u stream zadatka.

## Details
Snimci idu u `~/Orkestar/zadaci/<id>/snimci/NN-<app>.png`.

## Out of scope
Zvanični MCP i odobrenja (sledeći taskovi).
