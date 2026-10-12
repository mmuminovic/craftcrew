---
schema_version: 1
id: 5b655bc6-51cb-4fe3-9191-d92608cb4cb2
slug: ork-mcp-install-registracija-u-claude-code-i-codex
title: 'ork mcp install: registracija u Claude Code i Codex'
order: 3
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    `ork mcp install` izvršava `claude mcp add --scope user orkestar --
    <apsolutna putanja do ork> mcp` i `codex mcp add orkestar -- <apsolutna
    putanja do ork> mcp`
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
Jednom registrovan, Orkestar je dostupan u svakoj Claude Code i Codex sesiji. Menjaju se samo korisnička podešavanja CLI-jeva, ne ciljni repoi.

## What to do
1. Proveri sintaksu u instaliranim verzijama: `claude mcp add --help` (`claude mcp add [opcije] <ime> <komanda> [args...]`, stdio sa `--`), `codex mcp add --help` (`codex mcp add <IME> -- <KOMANDA>...`).
2. Putanja: `std::env::current_exe()`; preporuka u poruci da se prvo uradi `cargo install --path apps/ork` (stabilna putanja `~/.cargo/bin/ork`).
3. install/uninstall/status (`claude mcp get orkestar`, `codex mcp list`).

## Details
U testovima argv proverava `fake-agent`.

## Out of scope
Odobravanje alata iz aplikacije.
