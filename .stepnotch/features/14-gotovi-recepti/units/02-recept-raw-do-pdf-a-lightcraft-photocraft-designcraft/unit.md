---
schema_version: 1
id: 29e56499-a934-4718-a579-fd34ddd9fe33
slug: recept-raw-do-pdf-a-lightcraft-photocraft-designcraft
title: 'Recept: RAW do PDF-a (LightCraft → PhotoCraft → DesignCraft)'
order: 2
status: done
current_iteration: 1
unit_base: d1b44d79d82642d9fceed541756f4a8129918600
git_base: d1b44d79d82642d9fceed541756f4a8129918600
acceptance:
  - >-
    `recipes/raw-do-pdf.toml`: LightCraft (otvori RAW, razvij, izvezi JPG) →
    prenos → PhotoCraft (retuš, izvezi PNG) → prenos → DesignCraft (novi
    dokument, postavi sliku, izvezi PDF)
  - >-
    Koraci koriste adaptere gde postoje, a agenta za kreativni deo (razvijanje,
    retuš, prelom)
  - >-
    Sa lažnim aplikacijama prolazi; ručni test zapisan u `docs/SMOKE.md`
    (korisnik prvo instalira LightCraft i DesignCraft)
priority: normal
tags:
  - faza-4
  - recepti
estimate: null
depends_on: []
checks: []
---

## Context
Primer kombinacije kroz tri aplikacije iz skice.

## What to do
1. Recept sa promenljivim `vars.raw` (ulazni RAW fajl) i `vars.out` (PDF).
2. Koraci: `razvij` (agent, LightCraft) → `u-photocraft` (transfer JPG) → `retus` (agent, PhotoCraft) → `u-designcraft` (transfer PNG, `as = "place"`) → `prelom` (agent, DesignCraft) → `pdf` (app: izvoz PDF).

## Details
Kreativni koraci su agent zadaci u jednoj aplikaciji (`mode = per_app` sa jednom aplikacijom), a prenos između njih ide preko adaptera bez AI. Režim dozvola se može zadati po koraku.

## Out of scope
Instalacija aplikacija (korisnik ih instalira iz Orkestra ili ručno).
