---
schema_version: 1
id: 536262f6-bceb-45d6-ba81-7821b57d846c
slug: uzivo-prikaz-recepta
title: Uživo prikaz recepta
order: 2
status: done
current_iteration: 1
unit_base: 555837d590f0d595dc37f8332c0c41bfa5ec28b7
git_base: 555837d590f0d595dc37f8332c0c41bfa5ec28b7
acceptance:
  - >-
    Graf koraka (sopstveno crtanje preko `egui::Painter`, slojeviti raspored) sa
    bojama stanja koje se menjaju uživo; klik vodi na zadatak koraka
  - >-
    Za „bolji od dva“ panel sa odlukom sudije i dugmadima „Izaberi A“ / „Izaberi
    B“
  - '`egui_kittest` test + pregledan snimak'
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
Pregled toka kombinacija u realnom vremenu, kao u skici (LightCraft → PhotoCraft → DesignCraft).

## What to do
Ekran izvršavanja recepta: graf + bočni panel sa detaljima koraka.

## Details
Čvorovi: aplikacija, šta radi, režim (crveni okvir za dangerous), stanje.

## Out of scope
Uređivanje recepta u grafu.
