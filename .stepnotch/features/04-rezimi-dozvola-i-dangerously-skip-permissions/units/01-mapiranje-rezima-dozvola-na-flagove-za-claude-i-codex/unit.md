---
schema_version: 1
id: fe3f57bc-63b8-4f29-a5de-222d48ac934d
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
    Test (preskače se ako CLI nije u PATH-u) potvrđuje preko `claude --help`,
    `codex exec --help` i `codex exec resume --help` da svi korišćeni flagovi
    postoje u instaliranim verzijama
  - >-
    `PermissionMode::label_sr()` vraća srpske oznake, a za dangerous tačno
    „Dangerously skip permissions“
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
1. `orkestar-proto`: `PermissionMode::label_sr()` (read → „Samo čitanje“, standard → „Standardno“, auto → „Automatski“, dangerous → „Dangerously skip permissions“), `description_sr()`, `is_dangerous()` — u proto da bi ih UI koristio bez zavisnosti od agents.
2. `orkestar-agents::permissions::permission_args(agent, mode, &PermissionArgsOpts { allowed_tools, disallowed_tools, is_resume }) -> Vec<String>`:
   - Claude: read → `--permission-mode plan`; standard → `--permission-mode acceptEdits --permission-prompts none --allowedTools <svako pravilo kao poseban argument>`; auto → `--permission-mode auto`; dangerous → `--dangerously-skip-permissions`; `disallowed_tools` → `--disallowedTools …`.
   - Codex (novo): read → `--sandbox read-only`; standard → `--sandbox workspace-write`; auto → `--sandbox workspace-write --approve-for-me`; dangerous → `--dangerously-bypass-approvals-and-sandbox`.
   - Codex (nastavak, `codex exec resume` nema `--sandbox`): read/standard/auto → `-c sandbox_mode="read-only"` odnosno `"workspace-write"`; dangerous → `--dangerously-bypass-approvals-and-sandbox`.

## Details
Pravila kao `Bash(cargo check:*)` sadrže razmak — svako ide kao zaseban argument; prompt ide preko stdin-a, pa varijadni `--allowedTools` ne „pojede“ ništa. Ako `--permission-mode auto` nije dostupan na nekom planu, CLI će vratiti grešku — adapter je samo prosleđuje.

## Out of scope
Izbor/prioritet režima i CLI opcije (sledeći task).
