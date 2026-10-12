---
schema_version: 1
id: 5d433ab8-85f4-4668-bb67-f7577e5eb1ee
slug: mapiranje-rezima-na-flagove-za-claude-i-codex
title: Mapiranje režima na flagove za Claude i Codex
order: 1
status: done
current_iteration: 1
unit_base: 9061440fe3578a2f7e36d81ad99373479409b00b
git_base: 9061440fe3578a2f7e36d81ad99373479409b00b
acceptance:
  - >-
    Tabelarni testovi pokrivaju 4 režima × 2 agenta × (novo pokretanje /
    nastavak sesije)
  - >-
    `dangerous` daje `--dangerously-skip-permissions` za Claude i
    `--dangerously-bypass-approvals-and-sandbox` za Codex
  - >-
    Standard za Claude dozvoljava samo `Read`, `Glob`, `Grep`, `Edit`/`Write` u
    `~/Orkestar` (apsolutna putanja) i `mcp__orkestar` — bez Bash-a
  - >-
    Test (preskače se ako CLI nije u PATH-u) potvrđuje preko `--help`
    instaliranih verzija da svi korišćeni flagovi postoje;
    `PermissionMode::label_sr()` za dangerous vraća tačno „Dangerously skip
    permissions“
priority: high
tags:
  - faza-2
  - dozvole
estimate: null
depends_on: []
checks: []
---

## Context
Agenti u Orkestru ne rade sa kodom nego upravljaju aplikacijama preko MCP alata, pa im u standard režimu ne treba shell. Instalirane verzije: Claude Code 2.1.296, Codex 0.162.1.

## What to do
1. `orkestar-proto`: `PermissionMode::label_sr()`, `description_sr()`, `is_dangerous()`.
2. `orkestar-agents::permissions::permission_args(agent, mode, &PermissionArgsOpts { workspace_dir, is_resume }) -> Vec<String>`:
   - Claude: read → `--permission-mode plan`; standard → `--permission-mode acceptEdits --permission-prompts none --allowedTools Read Glob Grep Edit(//<abs>/Orkestar/**) Write(//<abs>/Orkestar/**) mcp__orkestar`; auto → `--permission-mode auto`; dangerous → `--dangerously-skip-permissions`.
   - Codex (novo): read → `--sandbox read-only`; standard → `--sandbox workspace-write`; auto → `--sandbox workspace-write --approve-for-me`; dangerous → `--dangerously-bypass-approvals-and-sandbox`.
   - Codex (nastavak): read/standard/auto → `-c sandbox_mode="read-only"` odnosno `"workspace-write"`; dangerous → `--dangerously-bypass-approvals-and-sandbox`.

## Details
Svako pravilo ide kao zaseban argument; prompt ide preko stdin-a. Ako `--permission-mode auto` nije dostupan na nekom planu, CLI vraća grešku — adapter je prosleđuje.

## Out of scope
Šta je dozvoljeno u aplikacijama (sledeći task).
