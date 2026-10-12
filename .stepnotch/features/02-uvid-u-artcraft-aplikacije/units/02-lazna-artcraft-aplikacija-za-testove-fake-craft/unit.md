---
schema_version: 1
id: 5e374c4d-9751-4eb7-81ff-b22d263384a5
slug: lazna-artcraft-aplikacija-za-testove-fake-craft
title: Lažna ArtCraft aplikacija za testove (fake-craft)
order: 2
status: done
current_iteration: 1
unit_base: 1d82fdcdccb40d6a62a83c69d7a067c34613789a
git_base: 1d82fdcdccb40d6a62a83c69d7a067c34613789a
acceptance:
  - >-
    Binar `fake-craft` u `orkestar-testkit` emulira kontrolni kanal po
    `docs/APLIKACIJE.md`: JSON linije, `auth` sa tokenom, `engine.commands`,
    `engine.execute`, `ui.inspect`, `ui.screenshot` (pravi mali PNG), greška i
    zatvaranje veze na neispravnu liniju, zatvaranje neaktivne veze
  - >-
    `spawn_fake_craft(app)` vraća port i ručku; svi primljeni zahtevi se beleže
    radi provera u testovima
  - >-
    `make_fake_app_bundle(dir, app, version)` pravi `<App>.app` sa `Info.plist`
    i izvršnim fajlom koji pokreće `fake-craft`
  - Postoje fixture-i sa primerima `engine.commands` za svih 6 aplikacija
priority: normal
tags:
  - faza-1
  - aplikacije
  - testovi
estimate: null
depends_on: []
checks: []
---

## Context
Testovi Orkestra ne smeju da pokreću niti menjaju prave aplikacije u `/Applications`. `fake-craft` se ponaša kao ArtCraft aplikacija na nivou kontrolnog kanala, a lažni `.app` paketi služe za testove otkrivanja, pokretanja i instalacije.

## What to do
1. `orkestar-testkit`: binar `fake-craft --app <ime> --control <port> [--control-token-file <putanja>] [--version <v>]`; stanje „dokumenta“ u memoriji (lista izvršenih komandi); odgovori u formatu iz `docs/APLIKACIJE.md` za tu aplikaciju.
2. Ponašanje: maks. 16 konekcija, neaktivna veza se zatvara posle `FAKE_IDLE_MS` (podrazumevano 30000), red duži od 4 MiB → greška i zatvaranje; `FAKE_CRAFT_LOG` = JSONL svih zahteva.
3. Fixture-i `crates/testkit/fixtures/craft/<app>/commands.json` (desetak realnih komandi po aplikaciji iz dokumentacije, uklj. izvoz i otvaranje).
4. Pomoćne funkcije `spawn_fake_craft`, `make_fake_app_bundle` (binar gradi `escargot` jednom po test procesu).

## Details
`fake-craft` ima i podkomandu `mcp` koja se ponaša kao `<app>-cli mcp --connect` (nekoliko alata), za testove prosleđivanja zvaničnog MCP-a u Fazi 2.

## Out of scope
Klijent kontrolnog kanala (Faza 1, poseban task).
