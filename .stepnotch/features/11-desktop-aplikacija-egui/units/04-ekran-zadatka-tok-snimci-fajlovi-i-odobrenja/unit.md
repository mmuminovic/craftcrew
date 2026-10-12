---
schema_version: 1
id: 5963de95-b839-4946-b202-ec35a20bcb8d
slug: ekran-zadatka-tok-snimci-fajlovi-i-odobrenja
title: 'Ekran zadatka: tok, snimci, fajlovi i odobrenja'
order: 4
status: done
current_iteration: 1
unit_base: 5fcf0c2e41050b4e92a3e7dd5481da421547194e
git_base: 5fcf0c2e41050b4e92a3e7dd5481da421547194e
acceptance:
  - >-
    Tok rada grupisan po aplikaciji (tekst agenta + pozivi alata, mogu se
    skupiti), galerija snimaka (uvećanje na klik), fajlovi iz foldera zadatka
    (Otvori u Finder-u)
  - >-
    Kartice odobrenja (Dozvoli / Odbij / Uvek za ovaj zadatak) sa opisom radnje,
    aplikacijom i parametrima
  - >-
    Dugmad Nastavi (sa promptom) i Otkaži; stanje se osvežava uživo; završni
    tekst kao markdown
priority: normal
tags:
  - faza-3
  - ui
estimate: null
depends_on: []
checks: []
---

## Context
Ovde korisnik prati rad agenta i odobrava rizične radnje.

## What to do
1. Ekran zadatka; zaglavlje: aplikacije, agent, bedž režima, stanje, trajanje.
2. Markdown preko `egui_commonmark` (verzija kompatibilna sa egui 0.36 — proveri; ako je nema, običan tekst).
3. IPC: `approvals.decide`, `continue`, `cancel`.

## Details
Bedž dangerous režima je crven i uvek vidljiv.

## Out of scope
Prenos fajlova (Faza 4).
