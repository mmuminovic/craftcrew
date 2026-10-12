---
schema_version: 1
id: a508d298-ba66-407f-996d-77dd3be35ef7
slug: registar-mcp-servera-aplikacija
title: Registar MCP servera aplikacija
order: 1
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    `docs/APLIKACIJE-MCP.md` opisuje za designcraft, lightcraft i vectorcraft:
    ime binara, kako se pokreće MCP (flag/headless), transport (stdio/SSE/HTTP),
    port i listu alata
  - Konfiguracija `apps` u config-u ima otkrivene podrazumevane vrednosti
  - >-
    `ork apps list|status|start|stop` rade; bar jedna aplikacija je ručno
    pokrenuta u headless režimu i proverena
priority: normal
tags:
  - faza-3
  - mcp
  - rust
estimate: null
depends_on: []
checks: []
---

## Context
Pre proksija treba tačno znati kako se svaki MCP server aplikacije pokreće.

## What to do
1. Istraži (samo čitanje — NE menjaj te repoe) `crates/mcp/src/{lib,server,headless,backend}.rs` i `apps/` u sva tri projekta.
2. Config: `apps: { <ime>: { project, transport: "stdio" | "sse" | "http", command?, args?, url?, build? } }`.
3. `ork apps …`; `start` po potrebi gradi binar u glavnom checkout-u projekta (ne u worktree-u), uz proveru slobodnog diska.

## Details
Rezultate istraživanja zapiši u dokument pre koda.

## Out of scope
Proksi alati.
