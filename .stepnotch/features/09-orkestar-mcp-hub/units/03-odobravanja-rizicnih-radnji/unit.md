---
schema_version: 1
id: bf8f88c7-0d77-41a0-b3f4-af978a98780d
slug: odobravanja-rizicnih-radnji
title: Odobravanja rizičnih radnji
order: 3
status: done
current_iteration: 1
unit_base: c7e0427c922108808f036ed82b1b66f251e2884f
git_base: c7e0427c922108808f036ed82b1b66f251e2884f
acceptance:
  - >-
    `NeedsApproval` zaustavlja poziv alata, pravi red u `approvals`, šalje push
    `Approval` i stavlja zadatak u `WaitingApproval`
  - >-
    Odgovor `dozvoli` / `odbij` / `uvek za ovaj zadatak` nastavlja poziv; posle
    `approval_timeout_s` poziv se odbija sa porukom agentu
  - >-
    `ork run` u terminalu pita direktno („PhotoCraft želi: zatvori dokument bez
    čuvanja. Dozvoli? [d/n/u]“); za zadatke bez terminala postoje `ork
    approvals` i `ork approve <id> [--deny|--always]`
  - Svako odobrenje i odbijanje je u audit-u
priority: normal
tags:
  - faza-2
  - mcp
  - dozvole
estimate: null
depends_on: []
checks: []
---

## Context
U standard režimu agent radi slobodno u aplikacijama, ali rizične radnje (gašenje, zatvaranje bez čuvanja, snimanje preko fajla, brisanje) traže korisnikovu potvrdu.

## What to do
1. Daemon: red odobrenja, blokiranje poziva hub-a dok ne stigne odluka ili istekne vreme.
2. IPC metode `approvals.list`, `approvals.decide`; push ka svim klijentima.
3. CLI: interaktivno pitanje u `ork run` (ako je TTY) + komande iz kriterijuma.

## Details
„Uvek za ovaj zadatak“ važi za istu vrstu radnje u istoj aplikaciji, samo do kraja zadatka.

## Out of scope
Kartice odobrenja u desktop aplikaciji (Faza 3).
