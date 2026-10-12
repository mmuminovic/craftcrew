---
schema_version: 1
id: 61a3bcb7-5832-4dce-9816-c43f9b02f4fe
slug: ork-mcp-alati-za-citanje-projekti-fajlovi-pretraga-zadaci
title: 'ork mcp: alati za čitanje (projekti, fajlovi, pretraga, zadaci)'
order: 1
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    Alati `list_projects`, `project_info`, `read_file`, `list_dir`, `search`,
    `list_tasks`, `task_status`, `task_diff` rade (test sa JSON-RPC klijentom
    nad stdio)
  - >-
    `read_file`/`list_dir` blokiraju izlazak iz projekta (`..`, simbolički
    linkovi) i fajlove veće od 200 KB
  - 'Ako daemon ne radi, `ork mcp` ga pokreće u pozadini'
  - >-
    Protokol ima proptest za nasumične/neispravne poruke (bez panic-a), po uzoru
    na `vectorcraft/crates/mcp/tests/protocol_props.rs`
priority: normal
tags:
  - faza-3
  - mcp
estimate: null
depends_on: []
checks: []
---

## Context
Prvi deo MCP huba: pristup svim projektima bez menjanja ičega.

## What to do
1. `crates/mcp` (`orkestar-mcp`): JSON-RPC 2.0 preko stdio (`initialize`, `tools/list`, `tools/call`, obaveštenja), verzija protokola ista kao u vectorcraft-mcp — prouči `vectorcraft/crates/mcp/src/{server,tools}.rs` (samo čitanje).
2. `ork mcp` → IPC klijent ka daemonu.
3. Alati po kriterijumima (opisi alata na engleskom zbog modela).

## Details
`read_file(project, path, start_line?, end_line?)`; `search` ide na IPC metodu `search`.

## Out of scope
Alati koji pokreću zadatke.
