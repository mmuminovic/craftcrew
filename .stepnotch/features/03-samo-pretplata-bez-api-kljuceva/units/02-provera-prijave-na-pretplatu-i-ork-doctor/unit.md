---
schema_version: 1
id: f2695db7-46d6-4dcd-869e-b34072decbba
slug: provera-prijave-na-pretplatu-i-ork-doctor
title: Provera prijave na pretplatu i ork doctor
order: 2
status: pending
current_iteration: 0
unit_base: null
git_base: null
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
    `ork doctor` na ovoj mašini pokazuje Claude: claude.ai i Codex: ChatGPT,
    verzije, sccache i slobodan disk
priority: high
tags:
  - faza-1
  - pretplata
estimate: null
depends_on: []
checks: []
---

## Context
Pre svakog pokretanja agenta mora se potvrditi da će rad ići preko pretplate. Na ovoj mašini su trenutno oba prijavljena preko pretplate (Claude `authMethod: "claude.ai"`, Codex „Logged in using ChatGPT“).

## What to do
1. `orkestar-agents::auth`:
   - `check_claude_auth()`: `claude auth status --json` kroz `spawn_agent_process`, parsiraj JSON. Nije ok → „Claude Code nije prijavljen preko pretplate. Pokreni `claude auth login` i izaberi Claude.ai nalog (Pro/Max).“
   - `check_codex_auth()`: `codex login status`; „ChatGPT“ u izlazu = ok; API ključ → „Codex koristi API ključ. Pokreni `codex logout` pa `codex login` i izaberi ChatGPT.“
   - `assert_subscription(agent)` sa kešom od 5 minuta.
2. `orkestar-testkit`: binar `fake-agent` (ponaša se kao `claude` ili `codex` po imenu kojim je pozvan) sa `--version`, `auth status --json` i `login status` po env `FAKE_AUTH=subscription|api|none`; funkcija `fake_bin_dir()` gradi binar jednom preko `escargot` i pravi symlink-ove `claude` i `codex` u privremenom folderu koji test stavlja na početak PATH-a. Kasniji task ga proširuje reprodukcijom fixture-a.
3. `ork doctor [--json]`: verzije `claude`, `codex`, `git`, `rustc`; status prijave oba agenta; `sccache` (ako ga nema: savet `brew install sccache`); slobodan prostor (`rustix::fs::statvfs`) za `~/.orkestar` i svaki `project_roots`; upozorenje ako tekući shell ima API promenljive (biće uklonjene iz agent procesa).

## Details
`--json` izlaz kasnije koristi desktop aplikacija.

## Out of scope
Limiti pretplate (sledeći task).
