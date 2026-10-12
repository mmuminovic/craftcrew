---
schema_version: 1
id: 40816c3c-8168-49ac-8a31-401d9d633780
slug: ork-sync-prenos-izmene-zavrsenog-zadatka-u-druge-projekte
title: 'ork sync: prenos izmene završenog zadatka u druge projekte'
order: 4
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - Patch završenog zadatka se čuva u `~/.orkestar/patches/<id>.patch`
  - >-
    Ako `git apply --check` prolazi u odredištu, patch se primenjuje direktno
    (bez agenta), osim uz `--always-agent`
  - >-
    U suprotnom se pravi port zadatak po odredištu sa patch-om, originalnim
    promptom i sažetkom
  - Svi zadaci jednog sync-a su u istoj seriji
priority: normal
tags:
  - faza-3
  - prenos
estimate: null
depends_on: []
checks: []
---

## Context
Kad se bug popravi u jednom projektu (npr. konverzija boja u `color`), isti popravak često treba u ostalih 5.

## What to do
`ork sync <task_id> --to <selektor> [--agent …] [--always-agent] [PermissionArgs]` po kriterijumima. Prompt: „Primeni ekvivalentnu izmenu u ovom projektu; prilagodi imena i API.“ IPC metoda `sync`.

## Details
Izvorni zadatak mora biti `NeedsReview` ili `Merged`.

## Out of scope
UI.
