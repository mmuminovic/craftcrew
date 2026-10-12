---
schema_version: 1
id: 983ef118-cccd-46b3-94bf-974de3f8958c
slug: provera-prijave-na-pretplatu-i-ork-doctor
title: Provera prijave na pretplatu i ork doctor
order: 2
status: done
current_iteration: 1
unit_base: 9f46bffaae3ac1710af189aa9f387dce4bceebda
git_base: 9f46bffaae3ac1710af189aa9f387dce4bceebda
acceptance:
  - >-
    `check_claude_auth` je ok samo kad `claude auth status --json` vrati
    `loggedIn: true` i `authMethod: "claude.ai"`
  - >-
    `check_codex_auth` je ok samo kad `codex login status` prijavi prijavu preko
    ChatGPT-a
  - >-
    Testovi koriste `fake-agent` za stanja: pretplata, API ključ, neprijavljen —
    za oba agenta
  - >-
    `ork doctor` na ovoj mašini pokazuje Claude: claude.ai, Codex: ChatGPT,
    verzije, stanje svih 6 aplikacija (instalirana, radi, kanal, CLI) i dostupna
    ažuriranja
priority: high
tags:
  - faza-2
  - pretplata
estimate: null
depends_on: []
checks: []
---

## Context
Pre svakog pokretanja agenta mora se potvrditi da rad ide preko pretplate. Trenutno su oba prijavljena preko pretplate (Claude `authMethod: "claude.ai"`, Codex „Logged in using ChatGPT“).

## What to do
1. `orkestar-agents::auth`: `check_claude_auth()`, `check_codex_auth()` sa porukama: „Claude Code nije prijavljen preko pretplate. Pokreni `claude auth login` i izaberi Claude.ai nalog (Pro/Max).“ / „Codex koristi API ključ. Pokreni `codex logout` pa `codex login` i izaberi ChatGPT.“; `assert_subscription(agent)` sa kešom od 5 minuta.
2. `orkestar-testkit`: binar `fake-agent` (ponaša se kao `claude` ili `codex` po imenu kojim je pozvan) sa `--version`, `auth status --json`, `login status` po env `FAKE_AUTH=subscription|api|none`; `fake_bin_dir()` pravi symlink-ove `claude` i `codex` u privremenom folderu za PATH.
3. `ork doctor [--json]` kroz daemon: agenti + aplikacije (iz `apps.list`) + ažuriranja (iz keša) + upozorenje ako tekući shell ima API promenljive.

## Details
`--json` izlaz koristi desktop aplikacija.

## Out of scope
Limiti pretplate.
