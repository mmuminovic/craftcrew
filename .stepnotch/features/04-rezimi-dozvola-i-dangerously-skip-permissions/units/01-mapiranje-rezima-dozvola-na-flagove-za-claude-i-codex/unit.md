---
schema_version: 1
id: 1431cf69-9e9e-4b11-942a-42321447aa76
slug: mapiranje-rezima-dozvola-na-flagove-za-claude-i-codex
title: Mapiranje režima dozvola na flagove za Claude i Codex
order: 1
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    Tabelarni testovi pokrivaju 4 režima × 2 agenta × (novo pokretanje /
    nastavak sesije)
  - >-
    `dangerous` daje `--dangerously-skip-permissions` za Claude i
    `--dangerously-bypass-approvals-and-sandbox` za Codex
  - >-
    Test (preskače se ako CLI nije instaliran) potvrđuje preko `claude --help`,
    `codex exec --help` i `codex exec resume --help` da svi korišćeni flagovi
    postoje u instaliranim verzijama
  - >-
    Oznake režima na srpskom, a dangerous režim ima tačnu oznaku „Dangerously
    skip permissions“
priority: high
tags:
  - faza-1
  - dozvole
estimate: null
depends_on: []
checks: []
---

## Context
Ista apstrakcija režima mora da se prevede u tačne flagove oba CLI-ja. Instalirane verzije: Claude Code 2.1.296, Codex 0.162.1.

## What to do
U `src/agents/permissions.ts` (fajl već ima tipove `PermissionMode`, `AgentKind`):
1. `PERMISSION_LABELS`: read → „Samo čitanje“, standard → „Standardno“, auto → „Automatski“, dangerous → „Dangerously skip permissions“; plus kratki opisi.
2. `permissionArgs(agent, mode, { allowedTools, disallowedTools?, isResume })`:
   - Claude: read → `--permission-mode plan`; standard → `--permission-mode acceptEdits --permission-prompts none --allowedTools <svako pravilo kao poseban argv element>`; auto → `--permission-mode auto`; dangerous → `--dangerously-skip-permissions`. `disallowedTools` → `--disallowedTools …`.
   - Codex (novo): read → `--sandbox read-only`; standard → `--sandbox workspace-write`; auto → `--sandbox workspace-write --approve-for-me`; dangerous → `--dangerously-bypass-approvals-and-sandbox`.
   - Codex (nastavak, `codex exec resume` nema `--sandbox`): read/standard/auto → `-c sandbox_mode="read-only"` odnosno `"workspace-write"`; dangerous → `--dangerously-bypass-approvals-and-sandbox`.
3. `isDangerous(mode)`.

## Details
- Pravila kao `Bash(cargo check:*)` sadrže razmak — prosleđuj svako kao zaseban argv element; prompt ide preko stdin-a, pa varijadni `--allowedTools` ne "pojede" ništa.
- Ako `--permission-mode auto` nije dostupan na nekom planu, CLI će vratiti grešku — adapter je samo prosleđuje.

## Out of scope
Izbor/prioritet režima i CLI opcije (sledeći task).
