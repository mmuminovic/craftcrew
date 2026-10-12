---
schema_version: 1
id: d3f5365a-2ddf-431b-a89d-e0a7f9fa9ba7
slug: ork-transfer-bez-ai-i-uz-agenta
title: ork transfer (bez AI i uz agenta)
order: 2
status: done
current_iteration: 1
unit_base: 6da7c25d9d37efe68fbe421ac389faa61df179ba
git_base: 6da7c25d9d37efe68fbe421ac389faa61df179ba
acceptance:
  - >-
    `ork transfer photocraft vectorcraft --format png --as place` izvozi aktivni
    dokument PhotoCraft-a u `~/Orkestar/razmena/` i postavlja ga u aktivni
    VectorCraft dokument; zadatak `kind = transfer` sa događajima i snimkom
    odredišta
  - >-
    `--as open` otvara fajl kao novi dokument; `--with-agent` (ili nepodržana
    radnja) pokreće agent zadatak „jedan agent za sve“ za obe aplikacije sa
    uputstvom za prenos i proverom snimcima
  - >-
    Hub alat `transfer(from_app, to_app, format, as)` dostupan agentima;
    politika dozvola važi (snimanje preko postojećeg fajla = rizično)
  - >-
    Ručno: PhotoCraft → VectorCraft na pravim aplikacijama, u novim dokumentima,
    zapisano u `docs/SMOKE.md`
priority: high
tags:
  - faza-4
  - prenos
estimate: null
depends_on: []
checks: []
---

## Context
„Prebacivanje fajlova sa jednog na drugi projekat“ — između aplikacija.

## What to do
1. `orkestar-core::transfer` preko adaptera; imena fajlova bez sudara (`<dokument>-<vreme>.<format>`).
2. CLI, IPC metoda i hub alat.

## Details
Ne briši fajlove iz `razmena/`; čišćenje je posebna komanda `ork razmena clean --older-than <dani>` uz potvrdu.

## Out of scope
UI.
