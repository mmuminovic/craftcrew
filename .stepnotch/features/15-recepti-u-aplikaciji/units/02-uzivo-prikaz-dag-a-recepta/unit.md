---
schema_version: 1
id: abf5ba1c-c374-4032-9c9a-31ffcc3166ac
slug: uzivo-prikaz-dag-a-recepta
title: Uživo prikaz DAG-a recepta
order: 2
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    Graf koraka (sopstveno crtanje preko `egui::Painter`, slojeviti raspored) sa
    bojama stanja koje se menjaju uživo; klik vodi na ekran zadatka koraka
  - >-
    Za „bolji od dva“ panel sa odlukom sudije i dugmadima „Spoji A“, „Spoji B“,
    „Spoji oba po planu“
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
Pregled toka kombinacija u realnom vremenu.

## What to do
1. Ekran izvršavanja recepta: graf + bočni panel sa detaljima izabranog koraka (tok, izlaz).
2. Panel odluke za „bolji od dva“ koji poziva izbor pobednika.

## Details
Čvorovi: id koraka, agent/projekat, režim (crveni okvir za dangerous), stanje; ivice iz `needs`; `foreach` koraci kao grupa podčvorova po projektu. Pokrij `egui_kittest` testom i pregledaj snimak preko `ui.screenshot`.

## Out of scope
Uređivanje recepta u grafu.
