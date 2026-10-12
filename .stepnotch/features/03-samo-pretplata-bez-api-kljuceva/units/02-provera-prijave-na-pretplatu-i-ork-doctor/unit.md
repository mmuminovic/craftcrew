---
schema_version: 1
id: 53fc682b-38eb-414f-bb13-6c81f31dffb2
slug: provera-prijave-na-pretplatu-i-ork-doctor
title: Provera prijave na pretplatu i ork doctor
order: 2
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    `checkClaudeAuth` je ok samo kad `claude auth status --json` vrati
    `loggedIn: true` i `authMethod: "claude.ai"`
  - >-
    `checkCodexAuth` je ok samo kad `codex login status` prijavi prijavu preko
    ChatGPT-a
  - >-
    Testovi koriste lažne binare (`test/fake-bin`) za stanja: pretplata, API
    ključ, neprijavljen — za oba agenta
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
1. `src/agents/auth.ts`:
   - `checkClaudeAuth()`: `claude auth status --json` (kroz `buildAgentEnv`), parsiraj JSON. Nije ok → poruka: „Claude Code nije prijavljen preko pretplate. Pokreni `claude auth login` i izaberi Claude.ai nalog (Pro/Max).“
   - `checkCodexAuth()`: `codex login status`; „ChatGPT“ u izlazu = ok; API ključ → „Codex koristi API ključ. Pokreni `codex logout` pa `codex login` i izaberi ChatGPT.“
   - `assertSubscription(agent)` sa kešom od 5 minuta.
2. Lažni binari: ako `test/fake-bin/` nema `claude` i `codex`, napravi ih kao Node skripte koje za `auth status --json` / `login status` / `--version` vraćaju izlaz po env `FAKE_AUTH=subscription|api|none`. Kasniji task ih proširuje reprodukcijom fixture-a. Helper `withFakeBins()` za vitest ubacuje folder na početak PATH-a.
3. `ork doctor`: verzije `claude`, `codex`, `git`, `node`; status prijave oba agenta; da li postoji `sccache` (ako ne: savet `brew install sccache`); slobodan prostor na disku za `~/.orkestar` i za svaki `projectRoots` (`fs.statfs`); upozorenje ako tekući shell ima API promenljive (biće uklonjene iz agent procesa).

## Details
`ork doctor --json` za UI (Faza 2).

## Out of scope
Limiti pretplate (sledeći task).
