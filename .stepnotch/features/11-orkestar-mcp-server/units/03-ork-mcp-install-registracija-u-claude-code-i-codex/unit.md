---
schema_version: 1
id: 468c68a6-3639-47fb-b0fc-b2a18571ded2
slug: ork-mcp-install-registracija-u-claude-code-i-codex
title: 'ork mcp install: registracija u Claude Code i Codex'
order: 3
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    `ork mcp install` izvršava `claude mcp add --scope user orkestar -- <node>
    <dist/cli/index.js> mcp` i `codex mcp add orkestar -- <node>
    <dist/cli/index.js> mcp` (apsolutne putanje)
  - Komanda je idempotentna; `ork mcp uninstall` i `ork mcp status` rade
  - >-
    Ručna provera posle instalacije (`claude mcp list`, `codex mcp list`) je
    zapisana u README
priority: normal
tags:
  - faza-3
  - mcp
estimate: null
depends_on: []
checks: []
---

## Context
Jednom registrovan, Orkestar je dostupan u svakoj Claude Code i Codex sesiji.

## What to do
1. Proveri sintaksu u instaliranim verzijama: `claude mcp add --help` (`claude mcp add [opcije] <ime> <komanda> [args...]`, stdio sa `--`), `codex mcp add --help` (`codex mcp add <IME> -- <KOMANDA>...`).
2. Implementiraj install/uninstall/status (`claude mcp get orkestar`, `codex mcp list`).

## Details
U testovima argv proveravaju lažni binari.

## Out of scope
Odobravanje alata iz UI-ja.
