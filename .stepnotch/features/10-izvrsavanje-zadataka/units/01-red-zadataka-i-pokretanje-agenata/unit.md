---
schema_version: 1
id: bdbbcd69-ba4d-44fb-b674-669aa2707f80
slug: red-zadataka-i-pokretanje-agenata
title: Red zadataka i pokretanje agenata
order: 1
status: done
current_iteration: 1
unit_base: 6247ce11cd24de3dead88e240f6cafa2ff783743
git_base: 6247ce11cd24de3dead88e240f6cafa2ff783743
acceptance:
  - >-
    Sa `fake-agent` i `fake-craft`: poštuju se `global`, `per_app = 1` i limiti
    po agentu (zadatak čeka dok je njegova aplikacija zauzeta)
  - >-
    Pre starta: `assert_subscription`, aplikacije zadatka rade sa kanalom
    (pokretanje ili zahtev za odobrenje restarta), folder zadatka sa uputstvom i
    MCP konfiguracijom
  - >-
    Kad agent dobije `LimitReached`, njegovi zadaci prelaze u `Limited` i sami
    se nastavljaju posle resetovanja, a drugi agent radi dalje
  - >-
    Zadaci zatečeni u `Running` pri startu daemon-a prelaze u `Failed`
    („prekinuto“), uz mogućnost nastavka sesije
priority: high
tags:
  - faza-2
  - izvrsavanje
estimate: null
depends_on: []
checks: []
---

## Context
Srce izvršavanja: od prompta do rezultata, uz limite pretplate i zaključavanje aplikacija.

## What to do
1. `orkestar-core::runner` u daemon-u: `enqueue(TaskSpec { mode, apps, agent, prompt, permission, max_turns, model, batch_id, parent })`, planer (sopstvena nit), nit po zadatku.
2. Folder `~/Orkestar/zadaci/<id>/` (+ `snimci/`); uputstvo za agenta iz šablona `crates/core/src/prompts/agent.md` (`include_str!`, srpski): upravljaš zvaničnim ArtCraft aplikacijama preko alata `orkestar`; prvo `apps_list` i `app_commands`; posle važnih izmena `app_screenshot` i proveri rezultat; ne gasi aplikacije i ne zatvaraj dokumente bez čuvanja; fajlove za prebacivanje stavljaj u `~/Orkestar/razmena`; na kraju kratak sažetak.
3. Događaji → `events` + push; kraj → `Done`/`Failed`; `cancel`, `cancel_all`.

## Details
Za Claude uputstvo ide kroz `--append-system-prompt-file`, za Codex na početak prompta.

## Out of scope
CLI prikaz.
