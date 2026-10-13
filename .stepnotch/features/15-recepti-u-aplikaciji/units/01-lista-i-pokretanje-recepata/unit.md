---
schema_version: 1
id: 7a9ad6ff-61e0-433a-bea8-5b080e8cfc33
slug: lista-i-pokretanje-recepata
title: Lista i pokretanje recepata
order: 1
status: done
current_iteration: 1
unit_base: 633616540a458bb89f661e6e3dd54968ecc41f1e
git_base: 633616540a458bb89f661e6e3dd54968ecc41f1e
acceptance:
  - >-
    Lista ugrađenih i korisničkih recepata sa opisom i potrebnim aplikacijama
    (neinstalirane istaknute); forma za promenljive
  - >-
    `PermissionSelect` za ceo recept + tabela koraka u kojoj se režim (uklj.
    Dangerously skip permissions) menja po koraku
  - >-
    „Probaj bez pokretanja“ (dry-run) i editor korisničkih recepata (monospace
    `TextEdit`) sa greškama validacije
priority: normal
tags:
  - faza-4
  - recepti
  - ui
estimate: null
depends_on: []
checks: []
---

## Context
Recepti dostupni bez terminala.

## What to do
IPC metode (`recipes.list`, `recipes.run`, `recipes.validate`, `recipes.save`) + ekran „Recepti“.

## Details
Korisnički recepti se čuvaju u `~/.orkestar/recipes/`; pre čuvanja daemon ih validira i vraća greške sa redom i kolonom.

## Out of scope
Grafički prikaz izvršavanja.
