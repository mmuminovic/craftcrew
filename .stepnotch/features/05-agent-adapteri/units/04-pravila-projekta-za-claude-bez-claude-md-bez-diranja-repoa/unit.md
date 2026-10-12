---
schema_version: 1
id: ced2d99c-e7cb-42b4-9e27-7a95f77bea1b
slug: pravila-projekta-za-claude-bez-claude-md-bez-diranja-repoa
title: Pravila projekta za Claude bez CLAUDE.md (bez diranja repoa)
order: 4
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    Za projekat sa AGENTS.md a bez CLAUDE.md, Claude zadatak dobija
    `--append-system-prompt-file` sa fajlom koji sadrži uvod Orkestra i ceo
    AGENTS.md
  - >-
    Ciljni repo se ne menja (test proverava `git status` i da nije napravljen
    CLAUDE.md)
  - >-
    `ork projects list` ima kolonu „Pravila za Claude“: `CLAUDE.md` | `AGENTS.md
    (ubrizgano)` | `nema`
  - >-
    Utvrđeno je (i zapisano u komentaru) da li instalirani Claude Code već sam
    čita AGENTS.md; ako čita, ubrizgavanje se preskače
priority: normal
tags:
  - faza-1
  - agenti
estimate: null
depends_on: []
checks: []
---

## Context
Codex sam čita `AGENTS.md`, a Claude Code čita `CLAUDE.md`. `photocraft` ima `AGENTS.md` ali nema `CLAUDE.md`, pa Claude tamo ne bi video pravila projekta. Korisnik ne želi da se ciljni repoi diraju, pa Orkestar pravila prosleđuje sam.

## What to do
1. `orkestar-core::rules::claude_rules_for(project) -> ClaudeRules { Native, InjectAgentsMd(PathBuf), None }`.
2. Za svaki Claude zadatak napravi `~/.orkestar/prompts/<task_id>.md`: uvod Orkestra („Radiš u projektu <ime> u izolovanom worktree-u. Ne menjaj fajlove van ovog foldera. Na kraju napiši kratak sažetak izmena.“) + za `InjectAgentsMd` sekciju „Pravila projekta (iz AGENTS.md):“ sa sadržajem fajla iz worktree-a; putanja ide u `AgentRunOptions.append_system_prompt_file`.
3. Proveri da li Claude Code sam čita AGENTS.md: prvo `claude --help` i dokumentacija; ako nije jasno, jedan jeftin test u privremenom repou (AGENTS.md sa „Kodna reč je ZEBRA“, read režim, pitanje „Koja je kodna reč?“).
4. Kolona u `ork projects list`.

## Details
Za Codex se ništa ne ubrizgava (sam čita AGENTS.md); uvod Orkestra se Codexu dodaje na početak prompta (u Codex adapteru).

## Out of scope
Bilo kakvo pisanje u ciljne repoe.
