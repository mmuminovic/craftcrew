---
schema_version: 1
id: 2a66def7-5639-467b-8ace-37ca52a5552d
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
    `list_tasks`, `task_status`, `task_diff` rade preko MCP SDK klijenta u testu
  - >-
    `read_file`/`list_dir` blokiraju izlazak iz projekta (`..`, simbolički
    linkovi) i fajlove veće od 200 KB
  - 'Ako server ne radi, `ork mcp` ga pokreće u pozadini'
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
1. Zavisnost `@modelcontextprotocol/sdk`.
2. `ork mcp` (stdio) → poziva lokalni server preko `server.json` tokena.
3. Alati po kriterijumima (opisi alata na engleskom zbog modela).

## Details
`read_file(project, path, startLine?, endLine?)`; `search` koristi `src/core/search.ts`.

## Out of scope
Alati koji pokreću zadatke.
